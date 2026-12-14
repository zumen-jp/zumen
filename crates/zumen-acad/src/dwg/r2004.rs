//! R2004 のコンテナー（ODS 5.4.1 の 4「R2004 DWG FILE FORMAT ORGANIZATION」）。
//!
//! ファイルのヘッダーの後ろに、暗号化したヘッダーがある。そこからページのマップとセクションのマップを読み、
//! セクションの名前ごとに、ページを展開してつなげたバイト列を作る（決定 0026）。
//! 書くときは、ページを並べ直して番号を振り直し、2 つのマップとヘッダーを作り直す（決定 0070）。

use core::ops::Range;
use std::borrow::Cow;

use zumen_base::crc::crc32;
use zumen_base::{Cx, Diagnostic, Kind, Ref, SpecRef, codes};
use zumen_sdk::Error;

use super::edit::put;
use super::{le32, stopped_at};

const R2004: SpecRef = SpecRef {
    spec: "ods_dwg_5_4_1",
    section: "4 R2004 DWG FILE FORMAT ORGANIZATION",
};

/// 暗号化したヘッダーの位置と大きさ
const HEADER: Range<usize> = 0x80..0x80 + 0x6C;

/// 暗号化したヘッダーの初めのマーカー
const HEADER_MAGIC: &[u8; 12] = b"AcFssFcAJMB\0";

/// ページの位置を数え始める所
const PAGES_START: u64 = 0x100;

/// ページのマップのページの型
const PAGE_MAP_TYPE: u32 = 0x4163_0E3B;

/// セクションのマップのページの型
const SECTION_MAP_TYPE: u32 = 0x4163_003B;

/// セクションのデータのページの型
const DATA_PAGE_TYPE: u32 = 0x4163_043B;

/// データのページのヘッダーを隠す値。ページの位置と排他的論理和をとって使う
const DATA_PAGE_MASK: u32 = 0x4164_536B;

/// マップのページのヘッダーの大きさ
const SYSTEM_PAGE_HEADER: usize = 0x14;

/// データのページのヘッダーの大きさ
const DATA_PAGE_HEADER: usize = 0x20;

/// セクションのマップの 1 つのセクションの、ページの並びの前の大きさ
const DESCRIPTION_SIZE: usize = 0x60;

/// セクションのマップの 1 つのページの大きさ
const DESCRIPTION_PAGE_SIZE: usize = 0x10;

/// セクションのマップの、セクションの説明の前の大きさ
const SECTION_MAP_HEAD: usize = 20;

/// マップのページの終わりに置く、空のページのヘッダー
const EMPTY_PAGE: [u8; SYSTEM_PAGE_HEADER] = [
    0x3B, 0x0E, 0x63, 0x41, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0,
];

/// 読んだ R2004 のコンテナー
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Container {
    /// 戻した暗号化したヘッダー
    header: [u8; 0x6C],
    /// セクションのマップの、セクションの説明の前のバイト列
    map_head: [u8; SECTION_MAP_HEAD],
    sections: Vec<Section>,
}

/// セクションの説明と、ページを展開してつなげたバイト列
#[derive(Clone, Debug, PartialEq, Eq)]
struct Section {
    /// セクションのマップの説明（大きさ・ページの数・名前など）
    description: [u8; DESCRIPTION_SIZE],
    name: Vec<u8>,
    /// 暗号化したセクションは読まないので `None`
    data: Option<Vec<u8>>,
    /// ページの位置と、セクションの中の位置
    pages: Vec<(u64, u64)>,
    /// 先頭から `max_size` 刻みで連続し、CRC 正常かつ後続ページから上書きされていないページ数。
    /// `save_compact` の無再圧縮ページ流用で使う
    full_prefix_pages: usize,
    /// `data` を置き換えたか
    replaced: bool,
}

/// `save_compact` でコンテナー内のセクションに適用する更新内容
#[derive(Clone, Copy)]
pub(super) enum CompactSection<'a> {
    /// セクション全体を新しいバイト列で置き換える（`AcDb:Handles`・`AcDb:Header`・`AcDb:AuxHeader`）
    Replace(&'a [u8]),
    /// 既存セクション末尾へ `appended` を追記し、未変更の先頭フルページを無再圧縮で流用する
    Append(&'a [u8]),
}

impl Container {
    pub(super) fn snapshot(&self, cx: &mut Cx<'_>) -> Result<Self, Error> {
        use crate::snapshot::{bytes, check};
        let mut sections = Vec::new();
        for section in &self.sections {
            check(cx)?;
            let name = bytes(&section.name, cx)?;
            let data = section
                .data
                .as_deref()
                .map(|data| bytes(data, cx))
                .transpose()?;
            let mut pages = Vec::new();
            for page in &section.pages {
                check(cx)?;
                pages.push(*page);
            }
            sections.push(Section {
                description: section.description,
                name,
                data,
                pages,
                full_prefix_pages: section.full_prefix_pages,
                replaced: section.replaced,
            });
        }
        Ok(Self {
            header: self.header,
            map_head: self.map_head,
            sections,
        })
    }

    /// 名前（`AcDb:Header`）のセクション
    pub(super) fn section(&self, name: &[u8]) -> Option<&[u8]> {
        self.sections
            .iter()
            .find(|section| section.name == name)
            .and_then(|section| section.data.as_deref())
    }

    /// 名前のセクションを置き換える。読めたセクションがなければ `None`
    pub(super) fn replace(&mut self, name: &[u8], data: Vec<u8>) -> Option<()> {
        let section = self
            .sections
            .iter_mut()
            .find(|section| section.name == name && section.data.is_some())?;
        section.data = Some(data);
        section.full_prefix_pages = 0;
        section.replaced = true;
        Some(())
    }

    /// 置き換えたセクションがあるか
    pub(super) fn replaced(&self) -> bool {
        self.sections.iter().any(|section| section.replaced)
    }
}

/// ページのマップの 1 つのページ
#[derive(Clone, Copy, Debug)]
struct Page {
    number: i32,
    address: u64,
    size: u32,
}

/// コンテナーを読む。ヘッダーとページの CRC が合わないときは `dwg.crc.invalid` を返して読み続ける
pub(super) fn read(src: &[u8], cx: &mut Cx) -> Result<Container, Error> {
    let header = header(src, cx)?;
    let page_map_at = u64::from_le_bytes(header[0x54..0x5C].try_into().unwrap_or_default());
    let section_map_id = field(&header, 0x5C);
    let pages = page_map(src, page_map_at.saturating_add(PAGES_START), cx)?;
    let section_map_at = pages
        .iter()
        .find(|page| i64::from(page.number) == i64::from(section_map_id))
        .map(|page| page.address)
        .ok_or_else(|| invalid(cx, "section map", HEADER))?;
    let (map, map_span) = system_page(src, section_map_at, SECTION_MAP_TYPE, "section map", cx)?;
    let sections = section_map(src, &map, map_span, &pages, cx)?;
    let mut map_head = [0; SECTION_MAP_HEAD];
    map_head.copy_from_slice(
        map.get(..SECTION_MAP_HEAD)
            .unwrap_or(&[0; SECTION_MAP_HEAD]),
    );
    Ok(Container {
        header,
        map_head,
        sections,
    })
}

/// 暗号化したヘッダーを戻し、初めのマーカーと CRC を確かめる
fn header(src: &[u8], cx: &mut Cx) -> Result<[u8; 0x6C], Error> {
    let bytes = src
        .get(HEADER)
        .ok_or_else(|| invalid(cx, "r2004 header", 0..src.len()))?;
    let mut header = [0; 0x6C];
    header.copy_from_slice(bytes);
    let header = crypt(&header);
    if !header.starts_with(HEADER_MAGIC) {
        return Err(invalid(cx, "r2004 header", HEADER));
    }
    let mut zeroed = header;
    zeroed[0x68..].fill(0);
    if crc32(&zeroed) != field(&header, 0x68) {
        cx.report(crc_invalid("r2004 header", HEADER));
    }
    Ok(header)
}

/// ヘッダーを暗号化する、または戻す。乱数の列と排他的論理和をとる
fn crypt(bytes: &[u8; 0x6C]) -> [u8; 0x6C] {
    let mut out = [0; 0x6C];
    let mut seed: u32 = 1;
    for (out, byte) in out.iter_mut().zip(bytes) {
        seed = seed.wrapping_mul(0x343FD).wrapping_add(0x0026_9EC3);
        *out = byte ^ (seed >> 16) as u8;
    }
    out
}

/// ページのマップを読む。ページの位置は、`0x100` からページの大きさを足していく
fn page_map(src: &[u8], at: u64, cx: &mut Cx) -> Result<Vec<Page>, Error> {
    let (map, span) = system_page(src, at, PAGE_MAP_TYPE, "page map", cx)?;
    let count = map.len() / 8;
    cx.check(Kind::Records, count as u64)
        .map_err(|stop| stopped_at(cx, stop, Ref::at_bytes(span.start as u64, span.end as u64)))?;
    let mut pages = Vec::with_capacity(count);
    let mut address = PAGES_START;
    let mut pos = 0;
    while pos < map.len() {
        let (Some(number), Some(size)) = (le32(&map, pos), le32(&map, pos + 4)) else {
            return Err(invalid(cx, "page map", page_range(at)));
        };
        let number = number as i32;
        pos += 8;
        // 負の番号は空いたページで、親と左右のページと 0 の 4 つの値が続く
        if number < 0 {
            pos += 16;
        }
        pages.push(Page {
            number,
            address,
            size,
        });
        address = address.saturating_add(u64::from(size));
    }
    Ok(pages)
}

/// マップのページのヘッダーを確かめ、データを展開する
fn system_page(
    src: &[u8],
    at: u64,
    kind: u32,
    part: &str,
    cx: &mut Cx,
) -> Result<(Vec<u8>, Range<usize>), Error> {
    let start = usize::try_from(at).unwrap_or(usize::MAX);
    let head = start
        .checked_add(SYSTEM_PAGE_HEADER)
        .and_then(|end| src.get(start..end))
        .ok_or_else(|| invalid(cx, part, page_range(at)))?;
    let [page_type, decompressed, compressed, compression, checksum] =
        core::array::from_fn(|i| le32(head, i * 4).unwrap_or_default());
    if page_type != kind || compression != 2 {
        return Err(invalid(cx, part, page_range(at)));
    }
    let data_start = start + SYSTEM_PAGE_HEADER;
    let data = usize::try_from(compressed)
        .ok()
        .and_then(|size| data_start.checked_add(size))
        .and_then(|end| src.get(data_start..end))
        .ok_or_else(|| invalid(cx, part, page_range(at)))?;
    let span = start..data_start + data.len();
    let mut zeroed = [0; SYSTEM_PAGE_HEADER];
    zeroed.copy_from_slice(head);
    zeroed[16..].fill(0);
    if adler(adler(0, &zeroed), data) != checksum {
        cx.report(crc_invalid(part, span.clone()));
    }
    let size = usize::try_from(decompressed).unwrap_or(usize::MAX);
    cx.check(Kind::DecodedBytes, size as u64)
        .map_err(|stop| stopped_at(cx, stop, Ref::at_bytes(span.start as u64, span.end as u64)))?;
    let out = decompress(data, size)
        .filter(|out| out.len() == size)
        .ok_or_else(|| invalid(cx, part, span.clone()))?;
    Ok((out, span))
}

/// セクションのマップを読み、セクションごとにページを展開してつなげる。暗号化したセクションは読まない
fn section_map(
    src: &[u8],
    map: &[u8],
    map_span: Range<usize>,
    pages: &[Page],
    cx: &mut Cx,
) -> Result<Vec<Section>, Error> {
    let count = le32(map, 0).ok_or_else(|| invalid(cx, "section map", HEADER))?;
    cx.check(Kind::Records, u64::from(count)).map_err(|stop| {
        stopped_at(
            cx,
            stop,
            Ref::at_bytes(map_span.start as u64, map_span.end as u64),
        )
    })?;
    let mut sections = Vec::new();
    let mut pos: usize = 20;
    for _ in 0..count {
        let description: [u8; DESCRIPTION_SIZE] = pos
            .checked_add(DESCRIPTION_SIZE)
            .and_then(|end| map.get(pos..end))
            .and_then(|bytes| bytes.try_into().ok())
            .ok_or_else(|| invalid(cx, "section map", HEADER))?;
        let size = le64(&description, 0).unwrap_or_default();
        let [page_count, max_size, _, compressed, _, encrypted] =
            core::array::from_fn(|i| le32(&description, 8 + i * 4).unwrap_or_default());
        let name = description.get(0x20..).unwrap_or_default();
        let name: Vec<u8> = name.iter().copied().take_while(|&b| b != 0).collect();
        pos += DESCRIPTION_SIZE;
        let list = usize::try_from(page_count)
            .ok()
            .and_then(|n| n.checked_mul(DESCRIPTION_PAGE_SIZE))
            .and_then(|len| pos.checked_add(len))
            .and_then(|end| map.get(pos..end))
            .ok_or_else(|| invalid(cx, "section map", HEADER))?;
        pos += list.len();
        let mut places = Vec::with_capacity(list.len() / DESCRIPTION_PAGE_SIZE);
        let mut section_span = None;
        for entry in list.as_chunks::<DESCRIPTION_PAGE_SIZE>().0 {
            let number = le32(entry, 0).unwrap_or_default() as i32;
            let offset = le64(entry, 8).unwrap_or_default();
            let page = pages
                .iter()
                .find(|page| page.number == number)
                .ok_or_else(|| invalid(cx, "section map", HEADER))?;
            if section_span.is_none() {
                let end = page.address.saturating_add(u64::from(page.size));
                section_span = Some(if end > page.address {
                    page.address..end
                } else {
                    let fallback = page_range(page.address);
                    fallback.start as u64..fallback.end as u64
                });
            }
            places.push((page.address, offset));
        }
        let mut section = Section {
            description,
            name,
            data: None,
            pages: places,
            full_prefix_pages: 0,
            replaced: false,
        };
        if encrypted != 0 {
            sections.push(section);
            continue;
        }
        let size = usize::try_from(size).unwrap_or(usize::MAX);
        let at_span = section_span.unwrap_or(map_span.start as u64..map_span.end as u64);
        cx.check(Kind::DecodedBytes, size as u64)
            .map_err(|stop| stopped_at(cx, stop, Ref::at_bytes(at_span.start, at_span.end)))?;
        let mut data = vec![0; size];
        let max_size_usize = usize::try_from(max_size).ok().filter(|&s| s > 0);
        let mut full_prefix_pages = 0usize;
        let mut prefix_open = max_size_usize.is_some();
        // 上で数えた `data` のうち、ページで埋めた所の終わり
        let mut covered = 0usize;
        for (idx, &(address, offset)) in section.pages.iter().enumerate() {
            let offset = usize::try_from(offset)
                .ok()
                .filter(|&offset| offset <= size)
                .ok_or_else(|| invalid(cx, "data page", page_range(address)))?;
            let at = page_range(address);
            let at = Ref::at_bytes(at.start as u64, at.end as u64);
            // 圧縮したページは展開する前に、展開してよい大きさで数える
            if compressed == 2 {
                let produced = usize::try_from(max_size).unwrap_or(usize::MAX);
                cx.check(
                    Kind::DecodedBytes,
                    page_charge(produced, offset, size, &mut covered),
                )
                .map_err(|stop| stopped_at(cx, stop, at.clone()))?;
            }
            let (page, crc_ok) = data_page(src, address, compressed == 2, max_size, cx)?;
            if compressed != 2 {
                cx.check(
                    Kind::DecodedBytes,
                    page_charge(page.len(), offset, size, &mut covered),
                )
                .map_err(|stop| stopped_at(cx, stop, at))?;
            }
            let len = page.len().min(size - offset);
            if let (Some(to), Some(from)) = (data.get_mut(offset..offset + len), page.get(..len)) {
                to.copy_from_slice(from);
            }
            if let Some(ms) = max_size_usize {
                if prefix_open
                    && crc_ok
                    && page.len() == ms
                    && idx.checked_mul(ms) == Some(offset)
                    && offset.checked_add(ms).is_some_and(|end| end <= size)
                {
                    full_prefix_pages += 1;
                } else {
                    prefix_open = false;
                    let prefix_bytes = full_prefix_pages.saturating_mul(ms);
                    if offset < prefix_bytes {
                        full_prefix_pages = offset / ms;
                    }
                }
            }
        }
        section.full_prefix_pages = full_prefix_pages;
        section.data = Some(data);
        sections.push(section);
    }
    Ok(sections)
}

/// ページが作る `produced` バイトのうち、`data` の `size` として数えていない分。`data` の `offset` から
/// 埋める所のうち、`covered` より後ろの所は `size` で数えてあるので引き、`covered` を進める。
/// ページが `offset` の順に並ばないときは多めに数えるが、少なく数えることはない
fn page_charge(produced: usize, offset: usize, size: usize, covered: &mut usize) -> u64 {
    let end = offset.saturating_add(produced).min(size);
    let fresh = end.saturating_sub(offset.max(*covered));
    *covered = (*covered).max(end);
    produced.saturating_sub(fresh) as u64
}

/// データのページのヘッダーを戻して型を確かめ、データを展開する。圧縮していないページは `src` を借りる。
/// 2 つ目の値は CRC が一致したか
fn data_page<'a>(
    src: &'a [u8],
    at: u64,
    compressed: bool,
    max_size: u32,
    cx: &mut Cx,
) -> Result<(Cow<'a, [u8]>, bool), Error> {
    let start = usize::try_from(at).unwrap_or(usize::MAX);
    let head = start
        .checked_add(DATA_PAGE_HEADER)
        .and_then(|end| src.get(start..end))
        .ok_or_else(|| invalid(cx, "data page", page_range(at)))?;
    let mask = DATA_PAGE_MASK ^ at as u32;
    let field = |i: usize| le32(head, i * 4).unwrap_or_default() ^ mask;
    let data_start = start + DATA_PAGE_HEADER;
    let data = usize::try_from(field(2))
        .ok()
        .filter(|_| field(0) == DATA_PAGE_TYPE)
        .and_then(|size| data_start.checked_add(size))
        .and_then(|end| src.get(data_start..end))
        .ok_or_else(|| invalid(cx, "data page", page_range(at)))?;
    // データの検査の値は 0 を種に、ヘッダーの検査の値はデータの検査の値を種に、ヘッダーの検査の値を 0 にした
    // 戻したヘッダーから求める
    let mut plain = [0; DATA_PAGE_HEADER];
    for (i, out) in plain.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        *out = field(i).to_le_bytes();
    }
    plain[24..28].fill(0);
    let checksum = adler(0, data);
    let crc_ok = checksum == field(7) && adler(checksum, &plain) == field(6);
    if !crc_ok {
        cx.report(crc_invalid("data page", start..data_start + data.len()));
    }
    if !compressed {
        return Ok((Cow::Borrowed(data), crc_ok));
    }
    let size = usize::try_from(max_size).unwrap_or(usize::MAX);
    let unpacked = decompress(data, size)
        .ok_or_else(|| invalid(cx, "data page", start..data_start + data.len()))?;
    Ok((Cow::Owned(unpacked), crc_ok))
}

/// ODS の 4 の圧縮（LZ77 の変形）を展開する。展開した大きさが `limit` を超えるか、データが壊れていれば `None`
fn decompress(src: &[u8], limit: usize) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut pos = 0;
    let literal = literal_length(src, &mut pos)?;
    copy_literal(src, &mut pos, literal, &mut out, limit)?;
    while let Some(&op) = src.get(pos) {
        pos += 1;
        let (count, offset, literal) = match op {
            0x11 => break,
            0x10 | 0x12..=0x1F => {
                let count = if op == 0x10 {
                    long_count(src, &mut pos)?.checked_add(9)?
                } else {
                    usize::from(op & 0x0F) + 2
                };
                let (offset, literal) = two_byte_offset(src, &mut pos)?;
                (count, offset + 0x3FFF, literal)
            }
            0x20..=0x3F => {
                let count = if op == 0x20 {
                    long_count(src, &mut pos)?.checked_add(0x21)?
                } else {
                    usize::from(op) - 0x1E
                };
                let (offset, literal) = two_byte_offset(src, &mut pos)?;
                (count, offset, literal)
            }
            0x40..=0xFF => {
                let next = *src.get(pos)?;
                pos += 1;
                let offset = (usize::from(next) << 2) | usize::from((op & 0x0C) >> 2);
                (usize::from(op >> 4) - 1, offset, usize::from(op & 0x03))
            }
            _ => return None,
        };
        let from = out.len().checked_sub(offset + 1)?;
        if out.len().checked_add(count)? > limit {
            return None;
        }
        for i in 0..count {
            let byte = *out.get(from + i)?;
            out.push(byte);
        }
        let literal = if literal == 0 {
            literal_length(src, &mut pos)?
        } else {
            literal
        };
        copy_literal(src, &mut pos, literal, &mut out, limit)?;
    }
    Some(out)
}

/// 続くリテラルの長さ。次のバイトの上の 4 ビットが 0 でなければ、長さは 0 で、バイトは読まない
fn literal_length(src: &[u8], pos: &mut usize) -> Option<usize> {
    let first = *src.get(*pos)?;
    if first & 0xF0 != 0 {
        return Some(0);
    }
    *pos += 1;
    if first != 0 {
        return Some(usize::from(first) + 3);
    }
    let mut total: usize = 0x0F;
    loop {
        let byte = *src.get(*pos)?;
        *pos += 1;
        if byte != 0 {
            return total.checked_add(usize::from(byte) + 3);
        }
        total = total.checked_add(0xFF)?;
    }
}

/// 長い数（`0x10`・`0x20` の後）。0 のバイトごとに `0xFF` を足す
fn long_count(src: &[u8], pos: &mut usize) -> Option<usize> {
    let first = *src.get(*pos)?;
    *pos += 1;
    if first != 0 {
        return Some(usize::from(first));
    }
    let mut total: usize = 0xFF;
    loop {
        let byte = *src.get(*pos)?;
        *pos += 1;
        if byte != 0 {
            return total.checked_add(usize::from(byte));
        }
        total = total.checked_add(0xFF)?;
    }
}

/// 2 バイトの距離と、続くリテラルの長さ（下の 2 ビット）
fn two_byte_offset(src: &[u8], pos: &mut usize) -> Option<(usize, usize)> {
    let first = *src.get(*pos)?;
    let second = *src.get(*pos + 1)?;
    *pos += 2;
    let offset = usize::from(first >> 2) | (usize::from(second) << 6);
    Some((offset, usize::from(first & 0x03)))
}

fn copy_literal(
    src: &[u8],
    pos: &mut usize,
    len: usize,
    out: &mut Vec<u8>,
    limit: usize,
) -> Option<()> {
    let bytes = src.get(*pos..pos.checked_add(len)?)?;
    if out.len().checked_add(len)? > limit {
        return None;
    }
    out.extend_from_slice(bytes);
    *pos += len;
    Some(())
}

/// 一致を探す距離の上限。2 バイトの距離（`0x20`〜`0x3F`）で書ける所まで
const WINDOW: usize = 0x4000;

/// 一致を探すときにたどる鎖の長さ
const CHAIN: usize = 32;

/// ODS の 4 の圧縮で縮める。初めの 4 バイトはリテラルにして、その後は距離 `WINDOW` までの一致を、
/// 3 バイトのハッシュの鎖で探す。`src` は 4 バイト以上とする
fn compress(src: &[u8]) -> Vec<u8> {
    let mut chains = Chains::new(src.len());
    // 初めのリテラルの長さと、一致（長さ・距離）とその後ろのリテラルの長さの並び
    let mut first = 0;
    let mut matches: Vec<(usize, usize, usize)> = Vec::new();
    let mut pos = 0;
    while pos < src.len() {
        let best = if pos >= 4 {
            chains.longest(src, pos)
        } else {
            (0, 0)
        };
        chains.insert(src, pos);
        if best.0 < 3 {
            match matches.last_mut() {
                Some(last) => last.2 += 1,
                None => first += 1,
            }
            pos += 1;
            continue;
        }
        for at in pos + 1..pos + best.0 {
            chains.insert(src, at);
        }
        matches.push((best.0, best.1, 0));
        pos += best.0;
    }
    let mut out = Vec::with_capacity(src.len() / 2);
    push_literal_length(&mut out, first);
    let mut rest = src;
    let (literal, tail) = rest.split_at(first);
    out.extend_from_slice(literal);
    rest = tail;
    for (count, distance, literal) in matches {
        let offset = distance - 1;
        let bits = if (1..=3).contains(&literal) {
            literal as u8
        } else {
            0
        };
        if count <= 14 && offset <= 0x3FF {
            out.push(((count as u8 + 1) << 4) | ((offset as u8 & 0x03) << 2) | bits);
            out.push((offset >> 2) as u8);
        } else {
            if count <= 33 {
                out.push(0x1E + count as u8);
            } else {
                out.push(0x20);
                push_long_count(&mut out, count - 0x21);
            }
            out.push(((offset as u8 & 0x3F) << 2) | bits);
            out.push((offset >> 6) as u8);
        }
        if literal > 3 {
            push_literal_length(&mut out, literal);
        }
        let (bytes, tail) = rest.get(count..).unwrap_or_default().split_at(literal);
        out.extend_from_slice(bytes);
        rest = tail;
    }
    // 終わりのマーカーの後ろに 0 を 2 バイト置く。AutoCAD の書くストリームはどれもそうで、ないと AutoCAD 2027 は
    // 図面を開かない（#345 で確かめた）
    out.extend_from_slice(&[0x11, 0, 0]);
    out
}

/// 3 バイトのハッシュごとの、前に出た位置の鎖。位置は `u32` で持つ（ページの大きさは `u32` に収まる）
struct Chains {
    head: Vec<u32>,
    prev: Vec<u32>,
}

impl Chains {
    const BITS: u32 = 13;

    fn new(len: usize) -> Self {
        Self {
            head: vec![u32::MAX; 1 << Self::BITS],
            prev: vec![u32::MAX; len],
        }
    }

    /// `u32` の位置を `usize` に戻す。鎖の終わり（`u32::MAX`）は `usize::MAX`
    fn position(value: u32) -> usize {
        if value == u32::MAX {
            usize::MAX
        } else {
            value as usize
        }
    }

    fn hash(src: &[u8], at: usize) -> Option<usize> {
        let &[a, b, c] = src.get(at..at.checked_add(3)?)? else {
            return None;
        };
        let key = u32::from_le_bytes([a, b, c, 0]);
        Some((key.wrapping_mul(0x9E37_79B1) >> (32 - Self::BITS)) as usize)
    }

    fn insert(&mut self, src: &[u8], at: usize) {
        let Some(key) = Self::hash(src, at) else {
            return;
        };
        let Ok(here) = u32::try_from(at) else {
            return;
        };
        if let (Some(head), Some(prev)) = (self.head.get_mut(key), self.prev.get_mut(at)) {
            *prev = *head;
            *head = here;
        }
    }

    /// `at` から始まる一番長い一致の長さと距離
    fn longest(&self, src: &[u8], at: usize) -> (usize, usize) {
        let mut best = (0, 0);
        let Some(key) = Self::hash(src, at) else {
            return best;
        };
        let here = src.get(at..).unwrap_or_default();
        let mut candidate = Self::position(self.head.get(key).copied().unwrap_or(u32::MAX));
        for _ in 0..CHAIN {
            if candidate == usize::MAX || at - candidate > WINDOW {
                break;
            }
            let there = src.get(candidate..).unwrap_or_default();
            let len = there.iter().zip(here).take_while(|(a, b)| a == b).count();
            if len > best.0 {
                best = (len, at - candidate);
            }
            candidate = Self::position(self.prev.get(candidate).copied().unwrap_or(u32::MAX));
        }
        best
    }
}

/// リテラルの長さ（4 以上）を書く。`literal_length` の逆
fn push_literal_length(out: &mut Vec<u8>, len: usize) {
    if len - 3 <= 0x0F {
        out.push((len - 3) as u8);
        return;
    }
    out.push(0);
    push_rest(out, len - 3 - 0x0F);
}

/// 長い数（1 以上）を書く。`long_count` の逆
fn push_long_count(out: &mut Vec<u8>, count: usize) {
    if count <= 0xFF {
        out.push(count as u8);
        return;
    }
    out.push(0);
    push_rest(out, count - 0xFF);
}

/// 0 のバイトごとに `0xFF` を足し、最後に残り（1 以上）を書く
fn push_rest(out: &mut Vec<u8>, mut rest: usize) {
    while rest > 0xFF {
        out.push(0);
        rest -= 0xFF;
    }
    out.push(rest as u8);
}

/// `save_compact` 向けの高速な ODS-4 圧縮器。1 スロットの 16 KiB ハッシュ表をページ間で再利用し、
/// 1 パスで直接出力する
struct FastCompressor {
    table: Vec<u32>,
}

impl FastCompressor {
    const BITS: u32 = 12;

    fn new() -> Self {
        Self {
            table: vec![u32::MAX; 1 << Self::BITS],
        }
    }

    fn hash3(src: &[u8], at: usize) -> Option<usize> {
        let &[a, b, c] = src.get(at..at.checked_add(3)?)? else {
            return None;
        };
        let key = u32::from_le_bytes([a, b, c, 0]);
        Some((key.wrapping_mul(0x9E37_79B1) >> (32 - Self::BITS)) as usize)
    }

    fn match_len(src: &[u8], cand: usize, pos: usize) -> usize {
        let mut len = 3usize;
        if pos - cand >= 8 {
            while let (Some(a), Some(b)) = (
                src.get(cand + len..cand + len + 8),
                src.get(pos + len..pos + len + 8),
            ) {
                if let (Ok(a), Ok(b)) = (<[u8; 8]>::try_from(a), <[u8; 8]>::try_from(b)) {
                    let diff = u64::from_le_bytes(a) ^ u64::from_le_bytes(b);
                    if diff != 0 {
                        len += (diff.trailing_zeros() / 8) as usize;
                        return len;
                    }
                    len += 8;
                } else {
                    break;
                }
            }
        }
        while let (Some(&a), Some(&b)) = (src.get(cand + len), src.get(pos + len)) {
            if a != b {
                break;
            }
            len += 1;
        }
        len
    }

    /// `src`（4 バイト以上）を ODS-4 形式で `out` へ圧縮する
    fn compress(&mut self, src: &[u8], out: &mut Vec<u8>) {
        out.clear();
        if src.len() < 4 {
            return;
        }
        self.table.fill(u32::MAX);
        for at in 0..4usize.min(src.len().saturating_sub(2)) {
            if let (Some(h), Ok(pos32)) = (Self::hash3(src, at), u32::try_from(at))
                && let Some(slot) = self.table.get_mut(h)
            {
                *slot = pos32;
            }
        }
        let mut pending: Option<(usize, usize)> = None;
        let mut lit_start: usize = 0;
        let mut pos: usize = 4;
        while pos + 3 <= src.len() {
            let mut matched = None;
            if let Some(h) = Self::hash3(src, pos)
                && let Some(slot) = self.table.get_mut(h)
            {
                let cand = *slot;
                if let Ok(pos32) = u32::try_from(pos) {
                    *slot = pos32;
                }
                if cand != u32::MAX {
                    let c = cand as usize;
                    let dist = pos - c;
                    if dist <= WINDOW
                        && src
                            .get(c..c + 3)
                            .is_some_and(|a| src.get(pos..pos + 3) == Some(a))
                    {
                        matched = Some((Self::match_len(src, c, pos), dist));
                    }
                }
            }
            if let Some((len, dist)) = matched {
                emit_pending(out, src, pending, lit_start, pos - lit_start);
                pending = Some((len, dist));
                let next_pos = pos + len;
                if next_pos + 3 <= src.len()
                    && let Some(tail_pos) = next_pos.checked_sub(2)
                    && let (Some(h), Ok(tail32)) =
                        (Self::hash3(src, tail_pos), u32::try_from(tail_pos))
                    && let Some(slot) = self.table.get_mut(h)
                {
                    *slot = tail32;
                }
                pos = next_pos;
                lit_start = pos;
                continue;
            }
            pos += 1;
        }
        emit_pending(out, src, pending, lit_start, src.len() - lit_start);
        // 終わりのマーカーの後ろに 0 を 2 バイト置く（AutoCAD 2027 互換、#345）
        out.extend_from_slice(&[0x11, 0, 0]);
    }
}

fn emit_pending(
    out: &mut Vec<u8>,
    src: &[u8],
    pending: Option<(usize, usize)>,
    lit_start: usize,
    lit_len: usize,
) {
    let literals = src.get(lit_start..lit_start + lit_len).unwrap_or_default();
    let Some((count, distance)) = pending else {
        if lit_len >= 4 {
            push_literal_length(out, lit_len);
            out.extend_from_slice(literals);
        }
        return;
    };
    let offset = distance - 1;
    let bits = if (1..=3).contains(&lit_len) {
        lit_len as u8
    } else {
        0
    };
    if count <= 14 && offset <= 0x3FF {
        out.push(((count as u8 + 1) << 4) | ((offset as u8 & 0x03) << 2) | bits);
        out.push((offset >> 2) as u8);
    } else {
        if count <= 33 {
            out.push(0x1E + count as u8);
        } else {
            out.push(0x20);
            push_long_count(out, count - 0x21);
        }
        out.push(((offset as u8 & 0x3F) << 2) | bits);
        out.push((offset >> 6) as u8);
    }
    if lit_len > 3 {
        push_literal_length(out, lit_len);
    }
    out.extend_from_slice(literals);
}

/// `compress` が 1 バイトあたりに使う作業領域の上限として数えるバイト数。鎖（`u32`）、一致の並び
/// （3 バイト以上ごとに 1 件）、出力、埋めたページの確保（伸ばすときの余りを含む）を足した値より大きく取る。
/// 環境によらず同じ値で数える
const COMPRESS_WORK_PER_BYTE: u64 = 32;

/// 1 ページの書き出しで、データのほかに足すバイト数の上限（ヘッダーと 0x20 への切り上げ）
const PAGE_OVERHEAD: u64 = 0x40;

/// `write` がページごとに持つ並びのバイト数の上限
const PAGE_BOOKKEEPING: u64 = 0x80;

/// `compress` の出力の大きさの上限。縮まない列では、短い一致とリテラルの長さで入力より少し大きくなる
fn compressed_bound(len: u64) -> u64 {
    len.saturating_add(len / 4).saturating_add(0x10)
}

/// `write` の費用。1 つ目は確保するバイト数の上限で、出力（写すページ・新しいページ・マップ）と、
/// 1 つずつ作って捨てる作業領域（圧縮の作業領域と埋めたページ）のうちいちばん大きいものを足す。
/// 2 つ目は書くページの数。どちらも組み直す前に、入力とコンテナーの値だけから決める
pub(super) fn write_cost(src: &[u8], container: &Container) -> (u64, u64) {
    let mut out = PAGES_START;
    let mut peak = 0u64;
    let mut pages = 0u64;
    for section in &container.sections {
        if !section.replaced {
            pages = pages.saturating_add(section.pages.len() as u64);
            for &(address, _) in &section.pages {
                let size = copied_data_page_size(src, address).map_or(0, u64::from);
                out = out.saturating_add(size);
            }
            continue;
        }
        let [max_size, _, compressed] =
            core::array::from_fn(|i| le32(&section.description, 12 + i * 4).unwrap_or_default());
        let max_size = u64::from(max_size);
        let len = section.data.as_ref().map_or(0, |data| data.len() as u64);
        if max_size == 0 || len == 0 {
            continue;
        }
        let count = len.div_ceil(max_size);
        pages = pages.saturating_add(count);
        let page = if compressed == 2 {
            compressed_bound(max_size)
        } else {
            max_size
        };
        out = out.saturating_add(count.saturating_mul(page.saturating_add(PAGE_OVERHEAD)));
        peak = peak.max(max_size.saturating_mul(COMPRESS_WORK_PER_BYTE));
    }
    // セクションのマップ（記述と、ページごとに 16 バイト）と、ページのマップ（ページごとに 8 バイト）。
    // どちらも圧縮して書く
    let section_map = (SECTION_MAP_HEAD as u64)
        .saturating_add((container.sections.len() as u64).saturating_mul(DESCRIPTION_SIZE as u64))
        .saturating_add(pages.saturating_mul(16));
    let page_map = pages.saturating_add(2).saturating_mul(8);
    for map in [section_map, page_map] {
        out = out.saturating_add(compressed_bound(map).saturating_add(PAGE_OVERHEAD));
        peak = peak.max(map.saturating_mul(COMPRESS_WORK_PER_BYTE));
    }
    // ページごとの並び（順・マップ・セクションごとのページ・動いた位置）は、合わせて 1 ページ 0x80 バイトまで
    let bytes = out
        .saturating_add(pages.saturating_mul(PAGE_BOOKKEEPING))
        .saturating_add(SYSTEM_PAGE_HEADER as u64)
        .saturating_add(0x100)
        .saturating_add(peak);
    (bytes, pages)
}

/// コンテナーを組み直して書く。ページは元の位置の順に並べ、番号を 1 から振り直す。
/// 置き換えていないセクションのページは `src` から写して、ヘッダーの隠しだけを新しい位置に合わせる。
/// 置き換えたセクションは、元の初めのページの所で、新しいページに分けて圧縮する。
/// セクションのマップ・ページのマップ・空のページのヘッダー・2 つめのヘッダーを、この順に終わりに置く
pub(super) fn write(src: &[u8], container: &Container) -> Option<Vec<u8>> {
    let mut out = src.get(..PAGES_START as usize)?.to_vec();
    let mut order = Vec::new();
    for (index, section) in container.sections.iter().enumerate() {
        if section.replaced {
            let first = section.pages.iter().map(|&(address, _)| address).min();
            order.push((first.unwrap_or(u64::MAX), index, None));
        } else {
            for (page, &(address, _)) in section.pages.iter().enumerate() {
                order.push((address, index, Some(page)));
            }
        }
    }
    order.sort_unstable();
    // ページのマップの並び（番号と大きさ）と、セクションごとの新しいページ（番号・データの大きさ・セクションの中の位置）
    let mut map: Vec<(u32, u32)> = Vec::new();
    let mut lists: Vec<Vec<(u32, u32, u64)>> = vec![Vec::new(); container.sections.len()];
    let mut moved = Vec::new();
    for (old, index, page) in order {
        let section = container.sections.get(index)?;
        let list = lists.get_mut(index)?;
        if let Some(page) = page {
            let (address, offset) = *section.pages.get(page)?;
            let new = out.len() as u64;
            let (size, data) = copy_data_page(src, address, &mut out)?;
            map.push((u32::try_from(map.len() + 1).ok()?, size));
            list.push((map.last()?.0, data, offset));
            moved.push((address, new));
            continue;
        }
        if old != u64::MAX {
            moved.push((old, out.len() as u64));
        }
        let [_, max_size, _, compressed, id] =
            core::array::from_fn(|i| le32(&section.description, 8 + i * 4).unwrap_or_default());
        let max_size = usize::try_from(max_size).ok().filter(|&size| size > 0)?;
        // 圧縮は 4 バイト以上の列を求める（`write_compact` と同じく断る）
        if compressed == 2 && max_size < 4 {
            return None;
        }
        for (part, chunk) in section.data.as_deref()?.chunks(max_size).enumerate() {
            let mut plain = chunk.to_vec();
            plain.resize(max_size, 0);
            let data = if compressed == 2 {
                compress(&plain)
            } else {
                plain
            };
            let offset = (part * max_size) as u64;
            let size = push_data_page(&mut out, id, offset, &data)?;
            map.push((u32::try_from(map.len() + 1).ok()?, size));
            list.push((map.last()?.0, u32::try_from(data.len()).ok()?, offset));
        }
    }
    let mut section_map = container.map_head.to_vec();
    for (section, list) in container.sections.iter().zip(&lists) {
        let mut description = section.description;
        let size = match (&section.data, section.replaced) {
            (Some(data), true) => data.len() as u64,
            _ => le64(&description, 0)?,
        };
        description[..8].copy_from_slice(&size.to_le_bytes());
        description[8..12].copy_from_slice(&u32::try_from(list.len()).ok()?.to_le_bytes());
        section_map.extend_from_slice(&description);
        for &(number, size, offset) in list {
            section_map.extend_from_slice(&number.to_le_bytes());
            section_map.extend_from_slice(&size.to_le_bytes());
            section_map.extend_from_slice(&offset.to_le_bytes());
        }
    }
    let section_map_id = u32::try_from(map.len() + 1).ok()?;
    let page = system_page_bytes(SECTION_MAP_TYPE, &section_map);
    let size = round_up(page.len());
    out.extend_from_slice(&page);
    out.resize(out.len() + size - page.len(), 0);
    map.push((section_map_id, u32::try_from(size).ok()?));
    // ページのマップの大きさは、自分のヘッダーと続く空のページのヘッダーを含めて 0x20 に切り上げる。
    // マップは自分の大きさを含むので、大きさが変わらなくなるまで作り直す
    let page_map_id = section_map_id + 1;
    let page_map_at = out.len();
    let mut page_size = 0x20;
    let mut page = Vec::new();
    for _ in 0..8 {
        let mut entries = Vec::with_capacity((map.len() + 1) * 8);
        for &(number, size) in map.iter().chain([&(page_map_id, page_size)]) {
            entries.extend_from_slice(&number.to_le_bytes());
            entries.extend_from_slice(&size.to_le_bytes());
        }
        page = system_page_bytes(PAGE_MAP_TYPE, &entries);
        let size = u32::try_from(round_up(page.len() + SYSTEM_PAGE_HEADER)).ok()?;
        if size == page_size {
            break;
        }
        page_size = size;
    }
    out.extend_from_slice(&page);
    out.extend_from_slice(&EMPTY_PAGE);
    let second = out.len() as u64;
    let mut header = container.header;
    let pages_start = PAGES_START;
    let page_map_at = page_map_at as u64;
    for (at, value) in [
        (0x28, page_map_id),
        (0x40, page_map_id),
        (0x50, page_map_id),
        (0x5C, section_map_id),
        (0x60, page_map_id),
        (0x68, 0),
    ] {
        put(&mut header, at, &value.to_le_bytes())?;
    }
    for (at, value) in [
        (0x2C, page_map_at + u64::from(page_size) - pages_start),
        (0x34, second),
        (0x54, page_map_at - pages_start),
    ] {
        put(&mut header, at, &value.to_le_bytes())?;
    }
    let crc = crc32(&header);
    put(&mut header, 0x68, &crc.to_le_bytes())?;
    let encrypted = crypt(&header);
    put(&mut out, HEADER.start, &encrypted)?;
    out.extend_from_slice(&encrypted);
    // ファイルのヘッダーの、要約とプレビューのデータの位置（ページのヘッダーの後ろ）を、動いたページに合わせる
    for at in [0x0D, 0x20] {
        let value = u64::from(le32(&out, at)?);
        let found = moved
            .iter()
            .find(|&&(old, _)| old + DATA_PAGE_HEADER as u64 == value);
        if let Some(&(_, new)) = found {
            let new = u32::try_from(new + DATA_PAGE_HEADER as u64).ok()?;
            put(&mut out, at, &new.to_le_bytes())?;
        }
    }
    Some(out)
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum PageAction {
    Copy(usize),
    Replace,
    AppendTail(usize),
}

/// 変更していないセクションと、`Append` 対象セクションの先頭フルページを無再圧縮で流用して
/// R2004〜R2018 コンテナーを書き出す（`save_compact` 用）。
/// `container` や展開済みセクション全体を複製せず、末尾ページと更新セクションだけを高速圧縮する。
pub(super) fn write_compact(
    src: &[u8],
    container: &Container,
    updates: &[(&[u8], CompactSection<'_>)],
    cx: &mut Cx<'_>,
) -> Result<Option<Vec<u8>>, Error> {
    cx.check(Kind::Work, 1)
        .map_err(|stop| super::stopped(cx, stop))?;
    let Some(header_prefix) = src.get(..PAGES_START as usize) else {
        return Ok(None);
    };
    let mut section_updates: Vec<Option<CompactSection<'_>>> = vec![None; container.sections.len()];
    for &(name, ref update) in updates {
        let Some(index) = container
            .sections
            .iter()
            .position(|section| section.name == name && section.data.is_some())
        else {
            return Ok(None);
        };
        let Some(slot) = section_updates.get_mut(index) else {
            return Ok(None);
        };
        *slot = Some(match *update {
            CompactSection::Replace(bytes) => CompactSection::Replace(bytes),
            CompactSection::Append(bytes) => CompactSection::Append(bytes),
        });
    }
    let mut order: Vec<(u64, usize, PageAction)> = Vec::new();
    for (index, section) in container.sections.iter().enumerate() {
        match section_updates.get(index).and_then(|u| u.as_ref()) {
            None => {
                for (page, &(address, _)) in section.pages.iter().enumerate() {
                    order.push((address, index, PageAction::Copy(page)));
                }
            }
            Some(CompactSection::Replace(_)) => {
                let first = section.pages.iter().map(|&(address, _)| address).min();
                order.push((first.unwrap_or(u64::MAX), index, PageAction::Replace));
            }
            Some(CompactSection::Append(_)) => {
                let reuse = section.full_prefix_pages.min(section.pages.len());
                for page in 0..reuse {
                    if let Some(&(address, _)) = section.pages.get(page) {
                        order.push((address, index, PageAction::Copy(page)));
                    }
                }
                let anchor = section
                    .pages
                    .get(reuse)
                    .map(|&(address, _)| address)
                    .or_else(|| {
                        section
                            .pages
                            .last()
                            .map(|&(address, _)| address.saturating_add(1))
                    })
                    .unwrap_or(u64::MAX);
                order.push((anchor, index, PageAction::AppendTail(reuse)));
            }
        }
    }
    order.sort_unstable();
    let mut copied_total: u64 = PAGES_START;
    for &(_, index, action) in &order {
        if let PageAction::Copy(page) = action {
            let Some(section) = container.sections.get(index) else {
                return Ok(None);
            };
            let Some(&(address, _)) = section.pages.get(page) else {
                return Ok(None);
            };
            let Some(page_size) = copied_data_page_size(src, address) else {
                return Ok(None);
            };
            let Some(next) = copied_total.checked_add(u64::from(page_size)) else {
                return Ok(None);
            };
            copied_total = next;
        }
    }
    cx.check(Kind::DecodedBytes, copied_total)
        .map_err(|stop| super::stopped(cx, stop))?;
    let Ok(initial_cap) = usize::try_from(copied_total) else {
        return Ok(None);
    };
    let mut out = Vec::with_capacity(initial_cap);
    out.extend_from_slice(header_prefix);

    let mut map: Vec<(u32, u32)> = Vec::with_capacity(order.len() + 16);
    let mut lists: Vec<Vec<(u32, u32, u64)>> = vec![Vec::new(); container.sections.len()];
    let mut moved: Vec<(u64, u64)> = Vec::new();
    let mut fast = FastCompressor::new();
    let mut plain = Vec::new();
    let mut packed = Vec::new();

    for (old, index, action) in order {
        let Some(section) = container.sections.get(index) else {
            return Ok(None);
        };
        let Some(list) = lists.get_mut(index) else {
            return Ok(None);
        };
        match action {
            PageAction::Copy(page) => {
                cx.check(Kind::Work, 1)
                    .map_err(|stop| super::stopped(cx, stop))?;
                let Some(&(address, offset)) = section.pages.get(page) else {
                    return Ok(None);
                };
                let new = out.len() as u64;
                let Some((size, data)) = copy_data_page(src, address, &mut out) else {
                    return Ok(None);
                };
                let Ok(page_num) = u32::try_from(map.len() + 1) else {
                    return Ok(None);
                };
                map.push((page_num, size));
                list.push((page_num, data, offset));
                moved.push((address, new));
            }
            PageAction::Replace => {
                if old != u64::MAX {
                    moved.push((old, out.len() as u64));
                }
                let Some(CompactSection::Replace(bytes)) =
                    section_updates.get(index).and_then(|u| u.as_ref())
                else {
                    return Ok(None);
                };
                let [_, max_size, _, compressed, id] = core::array::from_fn(|i| {
                    le32(&section.description, 8 + i * 4).unwrap_or_default()
                });
                let Some(max_size) = usize::try_from(max_size).ok().filter(|&s| s > 0) else {
                    return Ok(None);
                };
                if compressed == 2 && max_size < 4 {
                    return Ok(None);
                }
                for (part, chunk) in bytes.chunks(max_size).enumerate() {
                    cx.check(Kind::Work, 1)
                        .map_err(|stop| super::stopped(cx, stop))?;
                    plain.clear();
                    plain.extend_from_slice(chunk);
                    // ページを埋める分を確保の前に数える
                    cx.check(
                        Kind::DecodedBytes,
                        max_size.saturating_sub(plain.len()) as u64,
                    )
                    .map_err(|stop| super::stopped(cx, stop))?;
                    plain.resize(max_size, 0);
                    let data: &[u8] = if compressed == 2 {
                        fast.compress(&plain, &mut packed);
                        &packed
                    } else {
                        &plain
                    };
                    let page_bytes = round_up(DATA_PAGE_HEADER + data.len());
                    cx.check(Kind::DecodedBytes, page_bytes as u64)
                        .map_err(|stop| super::stopped(cx, stop))?;
                    let Some(offset_usize) = part.checked_mul(max_size) else {
                        return Ok(None);
                    };
                    let offset = offset_usize as u64;
                    let Some(size) = push_data_page(&mut out, id, offset, data) else {
                        return Ok(None);
                    };
                    let Ok(page_num) = u32::try_from(map.len() + 1) else {
                        return Ok(None);
                    };
                    map.push((page_num, size));
                    let Ok(data_len) = u32::try_from(data.len()) else {
                        return Ok(None);
                    };
                    list.push((page_num, data_len, offset));
                }
            }
            PageAction::AppendTail(reuse) => {
                if reuse == 0 && old != u64::MAX {
                    moved.push((old, out.len() as u64));
                }
                let Some(CompactSection::Append(appended)) =
                    section_updates.get(index).and_then(|u| u.as_ref())
                else {
                    return Ok(None);
                };
                let [_, max_size, _, compressed, id] = core::array::from_fn(|i| {
                    le32(&section.description, 8 + i * 4).unwrap_or_default()
                });
                let Some(max_size) = usize::try_from(max_size).ok().filter(|&s| s > 0) else {
                    return Ok(None);
                };
                if compressed == 2 && max_size < 4 {
                    return Ok(None);
                }
                let Some(orig) = section.data.as_deref() else {
                    return Ok(None);
                };
                let Some(prefix_bytes) = reuse.checked_mul(max_size) else {
                    return Ok(None);
                };
                let Some(tail) = orig.get(prefix_bytes..) else {
                    return Ok(None);
                };
                let Some(total_remaining) = tail.len().checked_add(appended.len()) else {
                    return Ok(None);
                };
                let mut part = reuse;
                let mut written = 0usize;
                while written < total_remaining {
                    cx.check(Kind::Work, 1)
                        .map_err(|stop| super::stopped(cx, stop))?;
                    let take = (total_remaining - written).min(max_size);
                    plain.clear();
                    if written < tail.len() {
                        let from_tail = (tail.len() - written).min(take);
                        let Some(slice) = tail.get(written..written + from_tail) else {
                            return Ok(None);
                        };
                        plain.extend_from_slice(slice);
                        let from_app = take - from_tail;
                        if from_app > 0 {
                            let Some(slice) = appended.get(..from_app) else {
                                return Ok(None);
                            };
                            plain.extend_from_slice(slice);
                        }
                    } else {
                        let app_off = written - tail.len();
                        let Some(slice) = appended.get(app_off..app_off + take) else {
                            return Ok(None);
                        };
                        plain.extend_from_slice(slice);
                    }
                    // ページを埋める分を確保の前に数える
                    cx.check(
                        Kind::DecodedBytes,
                        max_size.saturating_sub(plain.len()) as u64,
                    )
                    .map_err(|stop| super::stopped(cx, stop))?;
                    plain.resize(max_size, 0);
                    let data: &[u8] = if compressed == 2 {
                        fast.compress(&plain, &mut packed);
                        &packed
                    } else {
                        &plain
                    };
                    let page_bytes = round_up(DATA_PAGE_HEADER + data.len());
                    cx.check(Kind::DecodedBytes, page_bytes as u64)
                        .map_err(|stop| super::stopped(cx, stop))?;
                    let Some(offset_usize) = part.checked_mul(max_size) else {
                        return Ok(None);
                    };
                    let offset = offset_usize as u64;
                    let Some(size) = push_data_page(&mut out, id, offset, data) else {
                        return Ok(None);
                    };
                    let Ok(page_num) = u32::try_from(map.len() + 1) else {
                        return Ok(None);
                    };
                    map.push((page_num, size));
                    let Ok(data_len) = u32::try_from(data.len()) else {
                        return Ok(None);
                    };
                    list.push((page_num, data_len, offset));
                    written += take;
                    part += 1;
                }
            }
        }
    }

    cx.check(Kind::Work, container.sections.len() as u64 + 1)
        .map_err(|stop| super::stopped(cx, stop))?;
    let mut section_map = container.map_head.to_vec();
    for ((section, list), update) in container.sections.iter().zip(&lists).zip(&section_updates) {
        let mut description = section.description;
        let size = match update {
            Some(CompactSection::Replace(bytes)) => bytes.len() as u64,
            Some(CompactSection::Append(appended)) => {
                let Some(orig) = section.data.as_deref() else {
                    return Ok(None);
                };
                let Some(total) = orig.len().checked_add(appended.len()) else {
                    return Ok(None);
                };
                total as u64
            }
            None => {
                let Some(orig_size) = le64(&description, 0) else {
                    return Ok(None);
                };
                orig_size
            }
        };
        description[..8].copy_from_slice(&size.to_le_bytes());
        let Ok(page_count) = u32::try_from(list.len()) else {
            return Ok(None);
        };
        description[8..12].copy_from_slice(&page_count.to_le_bytes());
        section_map.extend_from_slice(&description);
        for &(number, size, offset) in list {
            section_map.extend_from_slice(&number.to_le_bytes());
            section_map.extend_from_slice(&size.to_le_bytes());
            section_map.extend_from_slice(&offset.to_le_bytes());
        }
    }
    let Ok(section_map_id) = u32::try_from(map.len() + 1) else {
        return Ok(None);
    };
    let page = system_page_bytes_fast(&mut fast, SECTION_MAP_TYPE, &section_map, &mut packed);
    let size = round_up(page.len());
    cx.check(Kind::DecodedBytes, size as u64)
        .map_err(|stop| super::stopped(cx, stop))?;
    out.extend_from_slice(&page);
    out.resize(out.len() + size - page.len(), 0);
    let Ok(sec_map_size) = u32::try_from(size) else {
        return Ok(None);
    };
    map.push((section_map_id, sec_map_size));

    let page_map_id = section_map_id + 1;
    let page_map_at = out.len();
    let mut page_size = 0x20;
    let mut page = Vec::new();
    let mut entries = Vec::with_capacity((map.len() + 1) * 8);
    for _ in 0..8 {
        cx.check(Kind::Work, 1)
            .map_err(|stop| super::stopped(cx, stop))?;
        entries.clear();
        for &(number, size) in map.iter().chain([&(page_map_id, page_size)]) {
            entries.extend_from_slice(&number.to_le_bytes());
            entries.extend_from_slice(&size.to_le_bytes());
        }
        page = system_page_bytes_fast(&mut fast, PAGE_MAP_TYPE, &entries, &mut packed);
        let Ok(size) = u32::try_from(round_up(page.len() + SYSTEM_PAGE_HEADER)) else {
            return Ok(None);
        };
        if size == page_size {
            break;
        }
        page_size = size;
    }
    let tail_bytes = (page.len() + EMPTY_PAGE.len() + container.header.len()) as u64;
    cx.check(Kind::DecodedBytes, tail_bytes)
        .map_err(|stop| super::stopped(cx, stop))?;
    out.extend_from_slice(&page);
    out.extend_from_slice(&EMPTY_PAGE);
    let second = out.len() as u64;
    let mut header = container.header;
    let pages_start = PAGES_START;
    let page_map_at = page_map_at as u64;
    for (at, value) in [
        (0x28, page_map_id),
        (0x40, page_map_id),
        (0x50, page_map_id),
        (0x5C, section_map_id),
        (0x60, page_map_id),
        (0x68, 0),
    ] {
        if put(&mut header, at, &value.to_le_bytes()).is_none() {
            return Ok(None);
        }
    }
    for (at, value) in [
        (0x2C, page_map_at + u64::from(page_size) - pages_start),
        (0x34, second),
        (0x54, page_map_at - pages_start),
    ] {
        if put(&mut header, at, &value.to_le_bytes()).is_none() {
            return Ok(None);
        }
    }
    let crc = crc32(&header);
    if put(&mut header, 0x68, &crc.to_le_bytes()).is_none() {
        return Ok(None);
    }
    let encrypted = crypt(&header);
    if put(&mut out, HEADER.start, &encrypted).is_none() {
        return Ok(None);
    }
    out.extend_from_slice(&encrypted);
    for at in [0x0D, 0x20] {
        let Some(raw) = le32(&out, at) else {
            return Ok(None);
        };
        let value = u64::from(raw);
        let found = moved
            .iter()
            .find(|&&(old, _)| old + DATA_PAGE_HEADER as u64 == value);
        if let Some(&(_, new)) = found {
            let Ok(new) = u32::try_from(new + DATA_PAGE_HEADER as u64) else {
                return Ok(None);
            };
            if put(&mut out, at, &new.to_le_bytes()).is_none() {
                return Ok(None);
            }
        }
    }
    cx.check(Kind::Work, 0)
        .map_err(|stop| super::stopped(cx, stop))?;
    Ok(Some(out))
}

fn copied_data_page_size(src: &[u8], at: u64) -> Option<u32> {
    let start = usize::try_from(at).ok()?;
    let head = src.get(start..start.checked_add(DATA_PAGE_HEADER)?)?;
    let old = DATA_PAGE_MASK ^ at as u32;
    let size = le32(head, 8)? ^ old;
    let data_start = start + DATA_PAGE_HEADER;
    let data_len = usize::try_from(size).ok()?;
    let _ = src.get(data_start..data_start.checked_add(data_len)?)?;
    u32::try_from(round_up(DATA_PAGE_HEADER + data_len)).ok()
}

/// データのページを `src` の `at` から `out` の終わりに写し、ヘッダーを新しい位置で隠し直す。
/// ページの大きさとデータの大きさを返す
fn copy_data_page(src: &[u8], at: u64, out: &mut Vec<u8>) -> Option<(u32, u32)> {
    let start = usize::try_from(at).ok()?;
    let head = src.get(start..start.checked_add(DATA_PAGE_HEADER)?)?;
    let old = DATA_PAGE_MASK ^ at as u32;
    let new = DATA_PAGE_MASK ^ out.len() as u32;
    let size = le32(head, 8)? ^ old;
    let data_start = start + DATA_PAGE_HEADER;
    let data = src.get(data_start..data_start.checked_add(usize::try_from(size).ok()?)?)?;
    let begin = out.len();
    for chunk in head.as_chunks::<4>().0 {
        out.extend_from_slice(&(u32::from_le_bytes(*chunk) ^ old ^ new).to_le_bytes());
    }
    out.extend_from_slice(data);
    let page = round_up(DATA_PAGE_HEADER + data.len());
    out.resize(begin + page, 0);
    Some((u32::try_from(page).ok()?, size))
}

/// データのページを `out` の終わりに書き、ページの大きさを返す。ヘッダーは書く位置で隠す
fn push_data_page(out: &mut Vec<u8>, id: u32, offset: u64, data: &[u8]) -> Option<u32> {
    let size = u32::try_from(data.len()).ok()?;
    let page = round_up(DATA_PAGE_HEADER + data.len());
    let checksum = adler(0, data);
    let mut fields = [
        DATA_PAGE_TYPE,
        id,
        size,
        u32::try_from(page).ok()?,
        u32::try_from(offset).ok()?,
        0,
        0,
        checksum,
    ];
    let mut plain = [0; DATA_PAGE_HEADER];
    for (out, field) in plain.as_chunks_mut::<4>().0.iter_mut().zip(fields) {
        *out = field.to_le_bytes();
    }
    fields[6] = adler(checksum, &plain);
    let mask = DATA_PAGE_MASK ^ out.len() as u32;
    let begin = out.len();
    for field in fields {
        out.extend_from_slice(&(field ^ mask).to_le_bytes());
    }
    out.extend_from_slice(data);
    out.resize(begin + page, 0);
    u32::try_from(page).ok()
}

/// マップのページ（ヘッダーと圧縮したデータ）を作る。後ろは埋めない
fn system_page_bytes(kind: u32, data: &[u8]) -> Vec<u8> {
    let compressed = compress(data);
    system_page_frame(kind, data.len() as u32, &compressed)
}

fn system_page_bytes_fast(
    fast: &mut FastCompressor,
    kind: u32,
    data: &[u8],
    packed: &mut Vec<u8>,
) -> Vec<u8> {
    fast.compress(data, packed);
    system_page_frame(kind, data.len() as u32, packed)
}

fn system_page_frame(kind: u32, plain_len: u32, compressed: &[u8]) -> Vec<u8> {
    let mut fields = [kind, plain_len, compressed.len() as u32, 2, 0];
    let mut head = [0u8; SYSTEM_PAGE_HEADER];
    for (out, field) in head.as_chunks_mut::<4>().0.iter_mut().zip(fields) {
        *out = field.to_le_bytes();
    }
    fields[4] = adler(adler(0, &head), compressed);
    let mut page = Vec::with_capacity(SYSTEM_PAGE_HEADER + compressed.len());
    for field in fields {
        page.extend_from_slice(&field.to_le_bytes());
    }
    page.extend_from_slice(compressed);
    page
}

/// ページの大きさは 0x20 の倍数に切り上げる
fn round_up(size: usize) -> usize {
    size.next_multiple_of(0x20)
}

/// マップとデータのページの検査の値。2 つの和を `0xFFF1` で割った余りを、`0x15B0` バイトごとにとる
fn adler(seed: u32, data: &[u8]) -> u32 {
    let mut low = seed & 0xFFFF;
    let mut high = seed >> 16;
    for chunk in data.chunks(0x15B0) {
        for &byte in chunk {
            low += u32::from(byte);
            high += low;
        }
        low %= 0xFFF1;
        high %= 0xFFF1;
    }
    (high << 16) | low
}

fn le64(src: &[u8], at: usize) -> Option<u64> {
    let bytes = src.get(at..at.checked_add(8)?)?;
    Some(u64::from_le_bytes(bytes.try_into().ok()?))
}

fn field(header: &[u8], at: usize) -> u32 {
    le32(header, at).unwrap_or_default()
}

fn page_range(at: u64) -> Range<usize> {
    let start = usize::try_from(at).unwrap_or(usize::MAX);
    start..start.saturating_add(SYSTEM_PAGE_HEADER)
}

fn crc_invalid(part: &str, at: Range<usize>) -> Diagnostic {
    Diagnostic::new(codes::DWG_CRC_INVALID)
        .with("part", part)
        .at(Ref::at_bytes(at.start as u64, at.end as u64))
        .cite(R2004)
}

pub(super) fn invalid(cx: &mut Cx, part: &str, at: Range<usize>) -> Error {
    cx.report(
        Diagnostic::new(codes::DWG_FILE_INVALID)
            .with("part", part)
            .at(Ref::at_bytes(at.start as u64, at.end as u64))
            .cite(R2004),
    );
    Error::Invalid
}

#[cfg(test)]
mod tests {
    use zumen_base::{Budget, CancelToken, Diagnostics};

    use super::*;

    fn read_all(src: &[u8]) -> (Container, Diagnostics) {
        let mut diag = Diagnostics::new();
        let mut budget = Budget::default();
        let container = read(
            src,
            &mut Cx::new(&mut budget, &mut diag, &CancelToken::new()),
        )
        .unwrap();
        (container, diag)
    }

    fn sections(container: &Container) -> Vec<(Vec<u8>, Option<Vec<u8>>)> {
        let list = container.sections.iter();
        list.map(|s| (s.name.clone(), s.data.clone())).collect()
    }

    fn description(name: &[u8], max_size: u32, compressed: u32, id: u32) -> [u8; DESCRIPTION_SIZE] {
        let mut description = [0; DESCRIPTION_SIZE];
        for (i, value) in [0, max_size, 1, compressed, id, 0].into_iter().enumerate() {
            description[8 + i * 4..12 + i * 4].copy_from_slice(&value.to_le_bytes());
        }
        description[0x20..0x20 + name.len()].copy_from_slice(name);
        description
    }

    fn section(name: &[u8], max_size: u32, compressed: u32, id: u32, data: Vec<u8>) -> Section {
        Section {
            description: description(name, max_size, compressed, id),
            name: name.to_vec(),
            data: Some(data),
            pages: Vec::new(),
            full_prefix_pages: 0,
            replaced: true,
        }
    }

    #[test]
    fn compressed_data_comes_back() {
        let mut text = Vec::new();
        let mut seed: u32 = 7;
        for i in 0..0x9000u32 {
            seed = seed.wrapping_mul(0x343FD).wrapping_add(0x0026_9EC3);
            // 乱れたバイト・繰り返し・0 の並びを混ぜる
            text.push(match i / 0x1000 {
                0 | 4 => (seed >> 16) as u8,
                1 | 5 => b"AcDb:Objects"[i as usize % 12],
                2 => 0,
                _ => (i % 251) as u8,
            });
        }
        for len in [4, 5, 19, 20, 300, 0x1000, 0x7400, text.len()] {
            let src = &text[..len];
            let packed = compress(src);
            assert_eq!(
                decompress(&packed, src.len()).as_deref(),
                Some(src),
                "{len}"
            );
        }
        let zeros = compress(&[0; 0x7400]);
        assert!(zeros.len() < 0x100, "{}", zeros.len());
        assert!(zeros.ends_with(&[0x11, 0, 0]));
    }

    #[test]
    fn rebuilt_containers_read_back() {
        let mut header = [0; 0x6C];
        header[..HEADER_MAGIC.len()].copy_from_slice(HEADER_MAGIC);
        let mut map_head = [0; SECTION_MAP_HEAD];
        for (i, value) in [3, 2, 0x7400, 0, 3].into_iter().enumerate() {
            map_head[i * 4..i * 4 + 4].copy_from_slice(&u32::to_le_bytes(value));
        }
        let objects: Vec<u8> = (0..0x9000u32).map(|i| (i % 253) as u8).collect();
        let mut container = Container {
            header,
            map_head,
            sections: vec![
                section(b"", 0x7400, 2, 0, Vec::new()),
                section(b"AcDb:SummaryInfo", 0x80, 1, 1, b"summary".to_vec()),
                section(b"AcDb:AcDbObjects", 0x7400, 2, 2, objects),
            ],
        };
        let mut src = vec![0; PAGES_START as usize];
        src[..6].copy_from_slice(b"AC1018");
        let first = write(&src, &container).unwrap();
        let (back, diag) = read_all(&first);
        assert!(diag.is_empty(), "{diag:?}");
        assert_eq!(sections(&back), sections(&container));
        assert_eq!(back.sections[2].pages.len(), 2);

        // 置き換えていないセクションは写し、置き換えたセクションだけを作り直す
        let mut edited = back;
        edited
            .replace(b"AcDb:SummaryInfo", b"changed summary".to_vec())
            .unwrap();
        assert!(edited.replace(b"AcDb:Missing", Vec::new()).is_none());
        let second = write(&first, &edited).unwrap();
        let (again, diag) = read_all(&second);
        assert!(diag.is_empty(), "{diag:?}");
        container.sections[1].data = Some(b"changed summary".to_vec());
        assert_eq!(sections(&again), sections(&container));
        assert_eq!(second.len(), first.len());
    }

    /// サンプル（公開サンプルの `samples/dwg` と `ZUMEN_SAMPLES` のフォルダー）の R2004 からの DWG を、そのままと、
    /// 読めたセクションをすべて置き換えて組み直す
    #[test]
    #[allow(
        clippy::disallowed_methods,
        reason = "環境変数を読むのはテストだけで、コアは読まない（AGENTS.md の図面と秘密）"
    )]
    fn sample_containers_are_rebuilt() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/dwg");
        let received = std::env::var_os("ZUMEN_SAMPLES").filter(|d| !d.is_empty());
        let dirs = Some(root)
            .filter(|dir| dir.is_dir())
            .into_iter()
            .chain(received.clone().map(std::path::PathBuf::from));
        let mut paths: Vec<_> = dirs
            .flat_map(|dir| std::fs::read_dir(dir).unwrap())
            .map(|entry| entry.unwrap().path())
            .collect();
        paths.sort();
        let mut seen = 0;
        for path in paths {
            let Ok(src) = std::fs::read(&path) else {
                continue;
            };
            if !matches!(
                src.get(..6),
                Some(b"AC1018" | b"AC1024" | b"AC1027" | b"AC1032")
            ) {
                continue;
            }
            seen += 1;
            let (container, diag) = read_all(&src);
            assert!(diag.is_empty(), "{path:?} {diag:?}");
            let copied = write(&src, &container).unwrap();
            let (back, diag) = read_all(&copied);
            assert!(diag.is_empty(), "{path:?} {diag:?}");
            assert_eq!(sections(&back), sections(&container), "{path:?}");
            assert_eq!(copied[..0x80], src[..0x80], "{path:?}");
            let mut all = container.clone();
            for (name, data) in sections(&container) {
                if let Some(data) = data {
                    all.replace(&name, data).unwrap();
                }
            }
            let rebuilt = write(&src, &all).unwrap();
            let (again, diag) = read_all(&rebuilt);
            assert!(diag.is_empty(), "{path:?} {diag:?}");
            assert_eq!(sections(&again), sections(&container), "{path:?}");
        }
        // 受け取った図面には R2004 からの DWG がある
        assert!(received.is_none() || seen > 0);
    }

    #[test]
    fn fast_compressor_roundtrips_all_patterns_and_lengths() {
        let mut text = Vec::new();
        let mut seed: u32 = 13;
        for i in 0..0xA000u32 {
            seed = seed.wrapping_mul(0x343FD).wrapping_add(0x0026_9EC3);
            text.push(match i / 0x1000 {
                0 | 5 => (seed >> 16) as u8,
                1 | 6 => b"AcDb:AcDbObjects"[i as usize % 16],
                2 => 0,
                3 => (i % 2) as u8,
                4 => (i % 7) as u8,
                _ => (i % 251) as u8,
            });
        }
        let mut fast = FastCompressor::new();
        let mut packed = Vec::new();
        for len in [
            4,
            5,
            18,
            19,
            20,
            33,
            34,
            288,
            289,
            300,
            0x1000,
            0x4000,
            0x7400,
            text.len(),
        ] {
            let src = &text[..len];
            fast.compress(src, &mut packed);
            assert!(
                packed.ends_with(&[0x11, 0, 0]),
                "missing EOF marker for {len}"
            );
            assert_eq!(
                decompress(&packed, src.len()).as_deref(),
                Some(src),
                "roundtrip mismatch for {len}"
            );
        }
        fast.compress(&[0; 0x7400], &mut packed);
        assert!(
            packed.len() < 0x100,
            "zero page did not compress: {}",
            packed.len()
        );
        assert_eq!(
            decompress(&packed, 0x7400).as_deref(),
            Some(&[0; 0x7400][..])
        );
    }

    #[test]
    fn write_compact_reuses_prefix_pages_and_respects_budget_and_crc() {
        use zumen_base::{Limit, Limits, Stop};

        let mut header = [0; 0x6C];
        header[..HEADER_MAGIC.len()].copy_from_slice(HEADER_MAGIC);
        let mut map_head = [0; SECTION_MAP_HEAD];
        for (i, value) in [3, 2, 0x7400, 0, 3].into_iter().enumerate() {
            map_head[i * 4..i * 4 + 4].copy_from_slice(&u32::to_le_bytes(value));
        }
        // 2 フルページ + 末尾半端ページ（2 * 0x7400 + 0x1234）
        let objects: Vec<u8> = (0..(2 * 0x7400 + 0x1234) as u32)
            .map(|i| ((i.wrapping_mul(31) ^ (i >> 7)) & 0xFF) as u8)
            .collect();
        let container = Container {
            header,
            map_head,
            sections: vec![
                section(b"", 0x7400, 2, 0, Vec::new()),
                section(b"AcDb:SummaryInfo", 0x80, 1, 1, b"summary".to_vec()),
                section(b"AcDb:AcDbObjects", 0x7400, 2, 2, objects.clone()),
            ],
        };
        let mut src = vec![0; PAGES_START as usize];
        src[..6].copy_from_slice(b"AC1032");
        let base_bytes = write(&src, &container).unwrap();
        let (parsed, diag) = read_all(&base_bytes);
        assert!(diag.is_empty(), "{diag:?}");
        assert_eq!(parsed.sections[2].pages.len(), 3);
        assert_eq!(parsed.sections[2].full_prefix_pages, 2);

        let appended: Vec<u8> = (0..0x2000u32).map(|i| (i % 199) as u8).collect();
        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let compact = write_compact(
            &base_bytes,
            &parsed,
            &[(b"AcDb:AcDbObjects", CompactSection::Append(&appended))],
            &mut Cx::new(&mut budget, &mut diag, &cancel),
        )
        .unwrap()
        .unwrap();
        assert!(diag.is_empty(), "{diag:?}");
        let (reloaded, diag) = read_all(&compact);
        assert!(diag.is_empty(), "{diag:?}");
        let mut expected = objects.clone();
        expected.extend_from_slice(&appended);
        assert_eq!(
            reloaded.section(b"AcDb:AcDbObjects"),
            Some(expected.as_slice())
        );
        assert_eq!(reloaded.section(b"AcDb:SummaryInfo"), Some(&b"summary"[..]));
        // 追記で 3 ページ目が満杯になり、再読時は full_prefix_pages == 2（末尾は 0x3234 < 0x7400）
        assert_eq!(reloaded.sections[2].full_prefix_pages, 2);

        // 先頭ページ 0 の CRC を意図的に壊した入力では、full_prefix_pages == 0 となり再符号化される
        let mut broken = base_bytes.clone();
        let page0_addr = parsed.sections[2].pages[0].0 as usize;
        broken[page0_addr + 28] ^= 0xFF;
        let (broken_parsed, broken_diag) = read_all(&broken);
        assert!(!broken_diag.is_empty());
        assert_eq!(broken_parsed.sections[2].full_prefix_pages, 0);
        let repaired = write_compact(
            &broken,
            &broken_parsed,
            &[(b"AcDb:AcDbObjects", CompactSection::Append(&appended))],
            &mut Cx::new(&mut Budget::default(), &mut Diagnostics::new(), &cancel),
        )
        .unwrap()
        .unwrap();
        let (repaired_back, repaired_diag) = read_all(&repaired);
        assert!(repaired_diag.is_empty(), "{repaired_diag:?}");
        assert_eq!(
            repaired_back.section(b"AcDb:AcDbObjects"),
            Some(expected.as_slice())
        );

        // 予算境界と中断の原子性
        for kind in [Kind::Work, Kind::DecodedBytes] {
            let needed = budget.used(kind);
            assert!(needed > 0);
            let mut tight = Budget::new(Limits::default().with(kind, Limit::Finite(needed - 1)));
            let mut d = Diagnostics::new();
            let err = write_compact(
                &base_bytes,
                &parsed,
                &[(b"AcDb:AcDbObjects", CompactSection::Append(&appended))],
                &mut Cx::new(&mut tight, &mut d, &cancel),
            );
            assert!(matches!(err, Err(Error::Stopped(_))));
            assert!(d.iter().any(|item| item.code() == kind.exceeded_code()));
        }
        cancel.cancel();
        let mut b = Budget::default();
        let mut d = Diagnostics::new();
        assert_eq!(
            write_compact(
                &base_bytes,
                &parsed,
                &[(b"AcDb:AcDbObjects", CompactSection::Append(&appended))],
                &mut Cx::new(&mut b, &mut d, &cancel),
            ),
            Err(Error::Stopped(Stop::Cancelled))
        );
        assert_eq!(b.used(Kind::Work), 0);
        assert_eq!(b.used(Kind::DecodedBytes), 0);
    }

    /// #966 の回帰。セクションのマップで同じ位置を指すページを並べると、ページの数だけ展開と写しが
    /// 繰り返されるが、セクションの大きさしか数えていなかった。ページごとに作る分を、展開する前に数える
    #[test]
    fn repeated_pages_are_counted_before_unpacking() {
        use zumen_base::{Limit, Limits, Stop};

        const PAGE: usize = 0x7400;
        const REPEAT: usize = 64;
        let mut header = [0; 0x6C];
        header[..HEADER_MAGIC.len()].copy_from_slice(HEADER_MAGIC);
        let mut map_head = [0; SECTION_MAP_HEAD];
        for (i, value) in [2, 2, PAGE as u32, 0, 2].into_iter().enumerate() {
            map_head[i * 4..i * 4 + 4].copy_from_slice(&u32::to_le_bytes(value));
        }
        let container = Container {
            header,
            map_head,
            sections: vec![
                section(b"", PAGE as u32, 2, 0, Vec::new()),
                section(b"AcDb:AcDbObjects", PAGE as u32, 2, 1, vec![0; PAGE]),
            ],
        };
        let mut src = vec![0; PAGES_START as usize];
        src[..6].copy_from_slice(b"AC1018");
        let plain = write(&src, &container).unwrap();
        let (mut repeated, diag) = read_all(&plain);
        assert!(diag.is_empty(), "{diag:?}");
        // 同じ位置（0）を指す 1 ページを `REPEAT` 回並べる。大きさは 1 ページのまま
        let page = repeated.sections[1].pages[0];
        repeated.sections[1].pages = vec![page; REPEAT];
        let crafted = write(&plain, &repeated).unwrap();
        // 展開した 0 は小さく縮むので、入力は展開した量よりずっと小さい
        assert!(crafted.len() < REPEAT * PAGE / 4, "{}", crafted.len());

        // 予算を使い切らなければ読める。数えた量は、展開するページの数に比例する
        let mut budget = Budget::default();
        let back = read(
            &crafted,
            &mut Cx::new(&mut budget, &mut Diagnostics::new(), &CancelToken::new()),
        )
        .unwrap();
        assert_eq!(back.section(b"AcDb:AcDbObjects"), Some(&[0; PAGE][..]));
        let used = budget.used(Kind::DecodedBytes);
        assert!(used >= (REPEAT * PAGE) as u64, "{used}");

        // セクションの大きさの数倍の予算では、すべてを展開する前に止まる
        let limit = (4 * PAGE) as u64;
        let mut tight =
            Budget::new(Limits::default().with(Kind::DecodedBytes, Limit::Finite(limit)));
        let mut diag = Diagnostics::new();
        let result = read(
            &crafted,
            &mut Cx::new(&mut tight, &mut diag, &CancelToken::new()),
        );
        assert!(
            matches!(result, Err(Error::Stopped(Stop::Exceeded(_)))),
            "{:?}",
            result.err()
        );
        assert!(tight.used(Kind::DecodedBytes) <= limit);
        let exceeded = Kind::DecodedBytes.exceeded_code();
        assert!(diag.iter().any(|item| item.code() == exceeded));
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    /// R2004 暗号化ヘッダー変換 `crypt` が任意の 108 バイト列に対して対合（2 回適用で恒等）であることを証明する。
    #[kani::proof]
    fn verify_r2004_crypt_is_involution() {
        let raw: [u8; 0x6C] = kani::any();
        let once = crypt(&raw);
        let twice = crypt(&once);
        assert_eq!(twice, raw);
    }

    /// R2004 LZ77 の長さ・距離・リテラルコピーの各復号器（`literal_length`・`long_count`・
    /// `two_byte_offset`・`copy_literal`）が任意の 6 バイト列でパニック・あふれを起こさないことを証明する。
    #[kani::proof]
    #[kani::unwind(8)]
    #[kani::solver(kissat)]
    fn verify_r2004_length_and_offset_decoders_never_panic() {
        let src: [u8; 6] = kani::any();
        let len: usize = kani::any();
        kani::assume(len <= 6);
        let slice = &src[..len];

        let mut p1 = 0usize;
        if let Some(lit) = literal_length(slice, &mut p1) {
            assert!(p1 <= len);
            let mut out = Vec::with_capacity(6);
            let limit: usize = kani::any();
            kani::assume(limit <= 6);
            if copy_literal(slice, &mut p1, lit, &mut out, limit).is_some() {
                assert!(p1 <= len);
                assert!(out.len() <= limit);
            }
        }

        let mut p2 = 0usize;
        if long_count(slice, &mut p2).is_some() {
            assert!(p2 <= len);
        }

        let mut p3 = 0usize;
        if let Some((offset, lit)) = two_byte_offset(slice, &mut p3) {
            assert!(p3 <= len);
            assert!(offset <= 0x3FFF);
            assert!(lit <= 3);
        }
    }
}
