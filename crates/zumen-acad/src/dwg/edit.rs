//! DWG の変更（決定 0028）。R2000 から R2018 までのオブジェクトを扱う（決定 0071・0083）。ヘッダーの変数も R2018 まで扱う（決定 0084）。
//!
//! 変えたオブジェクトは、元のファイルの後ろに足し、オブジェクトのマップを作り直してその後ろに置く。
//! ヘッダーのセクションの記録のマップの位置と大きさと、ヘッダーの CRC を直す。ほかのバイトは元のまま残す。
//! 除いたオブジェクトは、マップから除く。元のバイトは残る（決定 0051）。
//!
//! 足したオブジェクトは、変えたオブジェクトと同じく後ろに足し、マップに加える。ヘッダーの変数の HANDSEED は、
//! 大きさ（バイト）が変わらないときだけ、その場で書き換えてセクションの CRC を直す（決定 0052）。
//!
//! ヘッダーの変数の PDMODE・PDSIZE を書く幅が変わり、ヘッダーのセクションの大きさが変われば、R2000 は書き直したセクションを
//! ファイルの後ろに足し、セクションの記録の位置と大きさと、ヘッダーの CRC を直す。元のセクションのバイトは残る。R2004 からは、
//! 展開したヘッダーのセクションの中で置き換える（決定 0193）。
//!
//! R2004 は、展開した `AcDb:AcDbObjects` のセクションの後ろにオブジェクトを足し、`AcDb:Handles` のセクションを
//! 作り直して、コンテナーのセクションを置き換える（決定 0071）。コンテナーは、書くときに組み直す（決定 0070）。

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use zumen_base::{Cx, Diagnostic, Kind, codes};
use zumen_sdk::{Error, Transact, Transaction};

use super::bits::{Bits, crc16, modular_char, push_modular_char, push_modular_short};
use super::header::{self, Values, grow_handle_seed, handle_seed, set_handle_seed, set_values};
use super::{
    DwgFile, Entry, LOCATOR_SIZE, LOCATORS_START, OBJECT_CRC_SEED, OBJECT_MAP_NUMBER,
    R2004_SECTIONS, Release, header_crc_mask, invalid, stopped,
};

/// オブジェクトのマップの 1 つのセクションの、データの大きさの上限。サンプルの DWG のセクションは、
/// これを超えない（推定）
pub(super) const MAP_SECTION_LIMIT: usize = 2032;

/// 補助のヘッダー（ODS 5.4.1 の 27 章）の始まりの 3 バイト
const AUX_MAGIC: [u8; 3] = [0xFF, 0x77, 0x01];

/// R2004 からのコンテナーの、補助のヘッダーのセクションの名前
pub(super) const AUX_HEADER: &[u8] = b"AcDb:AuxHeader";

/// R2000 の、補助のヘッダーを指すセクションの記録の番号。ODS 5.4.1 の 3.2.6 は 6 つ目の記録の意味を
/// 不明とするが、サンプルではどれも補助のヘッダーを指す（推定、#739）
pub(super) const AUX_NUMBER: u8 = 5;

/// 補助のヘッダーの、HANDSEED の写し（RL）の位置（ODS 5.4.1 の 27 章、#739）。R2018 からは、保守の
/// バージョンの 3 つのフィールドが RS から RL に広がるので、6 バイト後ろにある（サンプルから推定）。
/// 補助のヘッダーの形でなければ `None`
fn aux_seed_at(aux: &[u8], release: Release) -> Option<usize> {
    let at = if release >= Release::R2018 { 85 } else { 79 };
    (aux.get(..AUX_MAGIC.len())? == AUX_MAGIC && aux.len() >= at + 4).then_some(at)
}

/// 補助のヘッダーの HANDSEED の写しを `value` にする。写しは、0x7FFFFFFF より小さければその値、そうでなければ
/// -1。補助のヘッダーの形でなければ `None`
pub(super) fn set_aux_handle_seed(aux: &mut [u8], release: Release, value: u64) -> Option<()> {
    let at = aux_seed_at(aux, release)?;
    let copy = u32::try_from(value)
        .ok()
        .filter(|&value| value < 0x7FFF_FFFF)
        .unwrap_or(u32::MAX);
    aux.get_mut(at..at + 4)?
        .copy_from_slice(&copy.to_le_bytes());
    Some(())
}

/// DWG の変更をためるトランザクション。[`Transaction::commit`] で、まとめて確かめてから反映する。
/// 変更の操作が失敗したら、そのトランザクションは確定できない。オブジェクトは、
/// [`zumen_sdk::FileModel::record`] と同じ番号で名指しする
#[derive(Debug)]
pub struct DwgTxn<'a> {
    file: &'a mut DwgFile,
    staged: BTreeMap<usize, Vec<u8>>,
    removed: BTreeSet<usize>,
    added: Vec<(u64, Vec<u8>)>,
    existing_handles: Option<BTreeSet<u64>>,
    added_handles: BTreeSet<u64>,
    seed: Option<u64>,
    values: Values,
    rejected: Option<Diagnostic>,
}

impl DwgTxn<'_> {
    fn check_editable(&mut self) -> Result<(), Error> {
        if self.file.release == Release::R2007 {
            return Err(
                self.reject(Diagnostic::new(codes::DWG_EDIT_UNSUPPORTED).with("version", "AC1021"))
            );
        }
        Ok(())
    }

    /// `record` 番目のオブジェクトのデータ（大きさ（MS）の後から CRC の前まで）を置き換える。
    /// 型（BS）を読めないデータは受け付けない
    pub fn set_data(&mut self, record: usize, data: &[u8]) -> Result<(), Error> {
        self.check_editable()?;
        if record >= self.file.entries.len() {
            return Err(self
                .reject(Diagnostic::new(codes::DWG_OBJECT_MISSING).with("record", record as u64)));
        }
        if type_code(data, self.file.release).is_none() {
            return Err(
                self.reject(Diagnostic::new(codes::DWG_DATA_INVALID).with("record", record as u64))
            );
        }
        self.staged.insert(record, data.to_vec());
        Ok(())
    }

    /// `record` 番目のオブジェクトを除く。置き換えたデータも捨てる。確定の後は、後ろのオブジェクトの番号が
    /// 詰まる。ほかのオブジェクトが指すハンドルは直さない
    pub fn remove(&mut self, record: usize) -> Result<(), Error> {
        self.check_editable()?;
        if record >= self.file.entries.len() {
            return Err(self
                .reject(Diagnostic::new(codes::DWG_OBJECT_MISSING).with("record", record as u64)));
        }
        self.staged.remove(&record);
        self.removed.insert(record);
        Ok(())
    }

    /// ハンドル `handle` のオブジェクトを、データ `data`（大きさ（MS）の後から CRC の前まで）で足す。
    /// 確定の後は、今のオブジェクトの後ろの番号になる。ほかのオブジェクトと同じハンドルと、型（BS）を
    /// 読めないデータは受け付けない
    pub fn add(&mut self, handle: u64, data: &[u8]) -> Result<(), Error> {
        self.check_editable()?;
        let existing = self
            .existing_handles
            .get_or_insert_with(|| self.file.entries.iter().map(|entry| entry.handle).collect());
        let taken = existing.contains(&handle) || self.added_handles.contains(&handle);
        if taken {
            return Err(
                self.reject(Diagnostic::new(codes::DWG_CHANGE_UNSUPPORTED).with("kind", "handle"))
            );
        }
        if type_code(data, self.file.release).is_none() {
            let record = self.file.entries.len() + self.added.len();
            return Err(
                self.reject(Diagnostic::new(codes::DWG_DATA_INVALID).with("record", record as u64))
            );
        }
        self.added_handles.insert(handle);
        self.added.push((handle, data.to_vec()));
        Ok(())
    }

    /// ヘッダーの変数の HANDSEED を `seed` にする。大きさ（バイト）が変わる値なら、確定のときにヘッダーの変数の
    /// セクションを伸ばすか縮めて書き直す（#701）
    pub fn set_handle_seed(&mut self, seed: u64) -> Result<(), Error> {
        self.check_editable()?;
        self.seed = Some(seed);
        Ok(())
    }

    /// ヘッダーの変数の INSUNITS を `units` にする（決定 0069）。大きさ（バイト）が変わる値なら、確定のときに
    /// 失敗する
    pub fn set_units(&mut self, units: i16) -> Result<(), Error> {
        self.check_editable()?;
        self.values.units = Some(units);
        Ok(())
    }

    /// ヘッダーの変数の、用紙空間の PLIMMIN と PLIMMAX（X・Y の順）を `limits` にする（決定 0069）
    pub fn set_paper_limits(&mut self, limits: [f64; 4]) -> Result<(), Error> {
        self.check_editable()?;
        self.values.limits = Some(limits);
        Ok(())
    }

    /// ヘッダーの変数の PDMODE（点の表し方）を `mode` にする（決定 0190）。書く幅が変われば、ヘッダーのセクションの大きさを
    /// 変える（決定 0193）
    pub fn set_point_mode(&mut self, mode: i16) -> Result<(), Error> {
        self.check_editable()?;
        self.values.point_mode = Some(mode);
        Ok(())
    }

    /// ヘッダーの変数の PDSIZE（点の大きさ）を `size` にする（決定 0190）。書く幅が変われば、ヘッダーのセクションの大きさを
    /// 変える（決定 0193）
    pub fn set_point_size(&mut self, size: f64) -> Result<(), Error> {
        self.check_editable()?;
        self.values.point_size = Some(size);
        Ok(())
    }

    /// 最初の失敗を、確定のときに診断として返すために覚える
    pub(super) fn reject(&mut self, diagnostic: Diagnostic) -> Error {
        self.rejected.get_or_insert(diagnostic);
        Error::Rejected
    }
}

impl Transaction for DwgTxn<'_> {
    fn commit(self, cx: &mut Cx) -> Result<(), Error> {
        if let Some(diagnostic) = self.rejected {
            cx.report(diagnostic);
            return Err(Error::Rejected);
        }
        if self.staged.is_empty()
            && self.removed.is_empty()
            && self.added.is_empty()
            && self.seed.is_none()
            && !self.values.any()
        {
            return Ok(());
        }
        // 予算を先にすべて確かめ、反映の途中では止めない
        let work = self.staged.len() + self.added.len() + self.file.entries.len();
        cx.check(Kind::Work, work as u64)
            .map_err(|stop| stopped(cx, stop))?;
        let file = self.file;
        // R2000 はファイル全体、R2004 は展開したオブジェクトのセクションの後ろに足す
        let mut container = file.container.clone();
        let mut src = match &container {
            Some(container) => container
                .section(R2004_SECTIONS[3])
                .unwrap_or_default()
                .to_vec(),
            None => file.src.clone(),
        };
        let objects_changed = !self.staged.is_empty() || !self.added.is_empty();
        let mut entries = file.entries.clone();
        // R2004 のヘッダーの変数は、展開したヘッダーのセクションを書き換えて置き換える（決定 0078）
        let mut head = container
            .as_ref()
            .and_then(|container| container.section(R2004_SECTIONS[0]))
            .map(<[u8]>::to_vec);
        let header_changed = self.seed.is_some() || self.values.any();
        let (header_src, header) = match head.as_mut() {
            Some(head) => (head, Some(0)),
            None => (
                &mut src,
                file.locators
                    .iter()
                    .find(|l| l.number == header::NUMBER && l.size > 0)
                    .map(|l| l.seeker as usize),
            ),
        };
        let release = file.release;
        let rewritten = rewrite_header(header_src, header, release, self.seed, self.values, cx)?;
        // 大きさが変わったヘッダーのセクション。R2000 は、ファイルの後ろに置いてセクションの記録を直す（決定 0193）
        let mut moved_header = None;
        if let Some((span, section)) = rewritten {
            if section.len() == span.len() {
                put(header_src, span.start, &section).ok_or(Error::Rejected)?;
            } else if container.is_some() {
                // R2004 からは、展開したセクションの中で置き換える。コンテナーは書くときに組み直す（決定 0070）
                header_src.splice(span, section);
            } else {
                moved_header = Some(section);
            }
        }
        // 補助のヘッダーの HANDSEED の写しも合わせる。補助のヘッダーの形でなければ、元のまま残す（#739）
        let aux = match (self.seed, &container) {
            (Some(value), Some(container)) => container.section(AUX_HEADER).and_then(|aux| {
                let mut aux = aux.to_vec();
                set_aux_handle_seed(&mut aux, release, value).map(|()| aux)
            }),
            (Some(value), None) => {
                // R2000 は、ファイルの中の補助のヘッダーをその場で書き換える。ファイルのヘッダーか、ほかのセクションの
                // 記録の範囲と重なれば、書き換えない
                let span = |l: &super::Locator| {
                    l.seeker as usize..(l.seeker as usize).saturating_add(l.size as usize)
                };
                let head_end = LOCATORS_START + file.locators.len() * LOCATOR_SIZE + 2 + 16;
                if let Some(range) = file
                    .locators
                    .iter()
                    .find(|l| l.number == AUX_NUMBER)
                    .map(span)
                    .filter(|range| {
                        range.start >= head_end
                            && file.locators.iter().all(|l| {
                                let other = span(l);
                                l.number == AUX_NUMBER
                                    || l.size == 0
                                    || other.end <= range.start
                                    || range.end <= other.start
                            })
                    })
                    && let Some(aux) = src.get_mut(range)
                {
                    let _ = set_aux_handle_seed(aux, release, value);
                }
                None
            }
            (None, _) => None,
        };
        for (record, data) in self.staged {
            let Some(entry) = entries.get_mut(record) else {
                return Err(Error::Rejected);
            };
            *entry = push_object(&mut src, entry.handle, &data, release).ok_or(Error::Rejected)?;
        }
        for (handle, data) in self.added {
            entries.push(push_object(&mut src, handle, &data, release).ok_or(Error::Rejected)?);
        }
        let entries: Vec<_> = entries
            .into_iter()
            .enumerate()
            .filter(|(record, _)| !self.removed.contains(record))
            .map(|(_, entry)| entry)
            .collect();
        if let Some(mut container) = container.take() {
            let mut map = Vec::new();
            push_object_map(&mut map, &entries);
            if objects_changed {
                container
                    .replace(R2004_SECTIONS[3], src)
                    .ok_or_else(|| invalid(cx, "section", 0..6))?;
            }
            if let Some(head) = head.filter(|_| header_changed) {
                container
                    .replace(R2004_SECTIONS[0], head)
                    .ok_or_else(|| invalid(cx, "section", 0..6))?;
            }
            container
                .replace(R2004_SECTIONS[2], map)
                .ok_or_else(|| invalid(cx, "section", 0..6))?;
            if let Some(aux) = aux {
                container
                    .replace(AUX_HEADER, aux)
                    .ok_or_else(|| invalid(cx, "section", 0..6))?;
            }
            file.container = Some(container);
            file.entries = entries;
            return Ok(());
        }
        let mut locators = file.locators.clone();
        if let Some(section) = moved_header {
            let at = src.len();
            src.extend_from_slice(&section);
            let (Ok(seeker), Ok(size)) = (u32::try_from(at), u32::try_from(section.len())) else {
                return Err(invalid(cx, "header variables", at..src.len()));
            };
            set_locator(&mut src, &mut locators, header::NUMBER, seeker, size)
                .ok_or_else(|| invalid(cx, "header", 0..at))?;
        }
        let map = src.len();
        push_object_map(&mut src, &entries);
        let size = src.len() - map;
        let at = src.len();
        let (Ok(seeker), Ok(size)) = (u32::try_from(map), u32::try_from(size)) else {
            return Err(invalid(cx, "object-map", map..at));
        };
        if !locators.iter().any(|l| l.number == OBJECT_MAP_NUMBER) {
            return Err(invalid(cx, "object-map", 0..at));
        }
        set_locator(&mut src, &mut locators, OBJECT_MAP_NUMBER, seeker, size)
            .ok_or_else(|| invalid(cx, "header", 0..at))?;
        file.src = src;
        file.entries = entries;
        file.locators = locators;
        Ok(())
    }
}

impl DwgFile {
    /// 補助のヘッダーの HANDSEED の写し（RL、#739）。-1 は、HANDSEED が 0x7FFFFFFF より小さくないこと。
    /// 補助のヘッダーがないか、その形でなければ `None`
    pub fn aux_handle_seed(&self) -> Option<u32> {
        let aux = match &self.container {
            Some(container) => container.section(AUX_HEADER)?,
            None => {
                let locator = self.locators.iter().find(|l| l.number == AUX_NUMBER)?;
                let start = locator.seeker as usize;
                self.src
                    .get(start..start.checked_add(locator.size as usize)?)?
            }
        };
        let at = aux_seed_at(aux, self.release)?;
        Some(u32::from_le_bytes(aux.get(at..at + 4)?.try_into().ok()?))
    }
}

impl Transact for DwgFile {
    type Txn<'a> = DwgTxn<'a>;

    fn transaction(&mut self) -> DwgTxn<'_> {
        DwgTxn {
            file: self,
            staged: BTreeMap::new(),
            removed: BTreeSet::new(),
            added: Vec::new(),
            existing_handles: None,
            added_handles: BTreeSet::new(),
            seed: None,
            values: Values::default(),
            rejected: None,
        }
    }
}

/// ヘッダーを書き直す規則を、全体保存と出所の位置計算で共有する。
pub(super) type RewrittenHeader = (Range<usize>, Vec<u8>);

/// 書き直すヘッダーの元の範囲と新しいバイト列を返す。
pub(super) fn rewrite_header(
    header_src: &mut [u8],
    header: Option<usize>,
    release: Release,
    seed_value: Option<u64>,
    values: Values,
    cx: &mut Cx<'_>,
) -> Result<Option<RewrittenHeader>, Error> {
    // 大きさが変わったヘッダーのセクション（元の範囲と、書き直したセクション）
    let mut rewritten: Option<(Range<usize>, Vec<u8>)> = None;
    let unreadable =
        |cx: &mut Cx<'_>, len: usize| invalid(cx, "header variables", header.unwrap_or(0)..len);
    if let Some(value) = seed_value {
        let Some(seed) = header.and_then(|start| handle_seed(header_src, start, release)) else {
            return Err(unreadable(cx, header_src.len()));
        };
        // HANDSEED の大きさ（バイト）が変われば、セクションを伸ばして書き直す（#701）
        if set_handle_seed(header_src, &seed, value).is_none() {
            rewritten = Some(
                grow_handle_seed(header_src, &seed, release, value)
                    .ok_or_else(|| unreadable(cx, header_src.len()))?,
            );
        }
    }
    if values.any() {
        let changed = match rewritten.take() {
            // 伸ばした HANDSEED のセクションの上で、ほかの変数を書き直す
            Some((span, section)) => {
                set_values(&section, 0, release, values).map(|(_, section)| (span, section))
            }
            None => header.and_then(|start| set_values(header_src, start, release, values)),
        };
        rewritten = Some(changed.ok_or_else(|| unreadable(cx, header_src.len()))?);
    }
    Ok(rewritten)
}

/// R2000 のファイルのヘッダーの、番号 `number` のセクションの記録の位置と大きさを書き直し、ヘッダーの CRC を直す
pub(super) fn set_locator(
    src: &mut [u8],
    locators: &mut [super::Locator],
    number: u8,
    seeker: u32,
    size: u32,
) -> Option<()> {
    let index = locators.iter().position(|l| l.number == number)?;
    let place = LOCATORS_START + index * LOCATOR_SIZE;
    let crc_at = LOCATORS_START + locators.len() * LOCATOR_SIZE;
    put(src, place + 1, &seeker.to_le_bytes())?;
    put(src, place + 5, &size.to_le_bytes())?;
    let crc = crc16(0, src.get(..crc_at)?) ^ header_crc_mask(locators.len());
    put(src, crc_at, &crc.to_le_bytes())?;
    let locator = locators.get_mut(index)?;
    locator.seeker = seeker;
    locator.size = size;
    Some(())
}

/// `at` から `bytes` を書き込む
pub(super) fn put(src: &mut [u8], at: usize, bytes: &[u8]) -> Option<()> {
    src.get_mut(at..at.checked_add(bytes.len())?)?
        .copy_from_slice(bytes);
    Some(())
}

/// バージョン `release` のハンドル `handle` のオブジェクトのデータ `data` を、大きさ（MS）と CRC を付けて `src` の
/// 後ろに足す。R2010 からは、大きさは、データの初めのハンドルのストリームの大きさ（MC）を除いたバイトの数
pub(super) fn push_object(
    src: &mut Vec<u8>,
    handle: u64,
    data: &[u8],
    release: Release,
) -> Option<Entry> {
    let entry = object_layout(src.len(), handle, data, release)?;
    let offset = src.len();
    push_modular_short(src, entry.data.len() as u64);
    src.extend_from_slice(data);
    let crc = crc16(OBJECT_CRC_SEED, src.get(offset..).unwrap_or_default());
    src.extend_from_slice(&crc.to_le_bytes());
    Some(entry)
}

/// オブジェクトを実際に書かず、書き出しと同じ長さとデータ位置を求める。
pub(super) fn object_layout(
    offset: usize,
    handle: u64,
    data: &[u8],
    release: Release,
) -> Option<Entry> {
    let type_code = type_code(data, release)?;
    let (skip, handles) = match handle_bits(data, release) {
        Some((skip, bits)) => (skip, Some(data.len().checked_sub(skip)? * 8 - bits)),
        None => (0, None),
    };
    let mut size = Vec::new();
    push_modular_short(&mut size, (data.len() - skip) as u64);
    let start = offset.checked_add(size.len())?.checked_add(skip)?;
    let end = start.checked_add(data.len() - skip)?;
    Some(Entry {
        handle,
        span: offset..end.checked_add(2)?,
        data: start..end,
        handles,
        type_code,
    })
}

/// バージョン `release` のデータの初めの型。R2010 からは、ハンドルのストリームの大きさ（MC）の後の BOT
pub(super) fn type_code(data: &[u8], release: Release) -> Option<u16> {
    let code = if release >= Release::R2010 {
        let (skip, _) = handle_bits(data, release)?;
        Bits::new(data.get(skip..)?).bot()
    } else {
        Bits::new(data).bs()
    };
    code.and_then(|code| u16::try_from(code).ok())
}

/// R2010 からのデータの初めの、ハンドルのストリームの大きさ（MC）のバイトの数と、その値（ビットの数）。MC を
/// 読めないか、ハンドルのストリームが残りのデータより大きければ `None`。R2004 までは `None`
fn handle_bits(data: &[u8], release: Release) -> Option<(usize, usize)> {
    if release < Release::R2010 {
        return None;
    }
    let mut skip = 0;
    let bits = usize::try_from(modular_char(data, &mut skip, false)?).ok()?;
    (bits <= data.len().checked_sub(skip)? * 8).then_some((skip, bits))
}

/// オブジェクトのマップを、ハンドルの順に書く。セクションごとに、ハンドルと位置の差分を 0 から数え、
/// 大きさ（上位のバイトから）と CRC（上位のバイトから）を付ける。大きさが 2 のセクションで終える
fn push_object_map(out: &mut Vec<u8>, entries: &[super::Entry]) {
    object_map_sections(entries, |body| push_map_section(out, body));
}

/// 保存時と同じ区切りと可変長符号で、マップの大きさだけを数える。
#[cfg(any(feature = "drawing", test))]
pub(super) fn object_map_len(entries: &[super::Entry]) -> Option<usize> {
    let mut len = Some(0_usize);
    object_map_sections(entries, |body| {
        len = len.and_then(|len| len.checked_add(body.len().checked_add(4)?));
    });
    len
}

fn object_map_sections(entries: &[super::Entry], mut section: impl FnMut(&[u8])) {
    let mut order: Vec<_> = entries.iter().collect();
    order.sort_by_key(|entry| entry.handle);
    let mut body = Vec::with_capacity(MAP_SECTION_LIMIT);
    let mut pair = Vec::with_capacity(24);
    let (mut handle, mut location) = (0u64, 0i64);
    for entry in order {
        let offset = i64::try_from(entry.span.start).unwrap_or(i64::MAX);
        pair.clear();
        push_modular_char(&mut pair, (entry.handle - handle) as i64, false);
        push_modular_char(&mut pair, offset - location, true);
        if body.len() + pair.len() > MAP_SECTION_LIMIT {
            section(&body);
            body.clear();
            pair.clear();
            push_modular_char(&mut pair, entry.handle as i64, false);
            push_modular_char(&mut pair, offset, true);
        }
        body.extend_from_slice(&pair);
        (handle, location) = (entry.handle, offset);
    }
    if !body.is_empty() {
        section(&body);
    }
    section(&[]);
}

/// ハンドル昇順に並んだ `(handle, offset)` の列から、オブジェクト・マップを `out` へ直接書く（`save_compact` 用）
pub(super) fn push_object_map_sorted(
    out: &mut Vec<u8>,
    entries: impl IntoIterator<Item = (u64, usize)>,
) {
    let mut body = Vec::with_capacity(MAP_SECTION_LIMIT);
    let mut pair = Vec::with_capacity(24);
    let (mut handle, mut location) = (0u64, 0i64);
    for (entry_handle, span_start) in entries {
        let offset = i64::try_from(span_start).unwrap_or(i64::MAX);
        pair.clear();
        push_modular_char(&mut pair, (entry_handle - handle) as i64, false);
        push_modular_char(&mut pair, offset - location, true);
        if body.len() + pair.len() > MAP_SECTION_LIMIT {
            push_map_section(out, &body);
            body.clear();
            pair.clear();
            push_modular_char(&mut pair, entry_handle as i64, false);
            push_modular_char(&mut pair, offset, true);
        }
        body.extend_from_slice(&pair);
        (handle, location) = (entry_handle, offset);
    }
    if !body.is_empty() {
        push_map_section(out, &body);
    }
    push_map_section(out, &[]);
}

pub(super) fn push_map_section(out: &mut Vec<u8>, body: &[u8]) {
    let start = out.len();
    out.extend_from_slice(&((body.len() + 2) as u16).to_be_bytes());
    out.extend_from_slice(body);
    let crc = crc16(OBJECT_CRC_SEED, out.get(start..).unwrap_or_default());
    out.extend_from_slice(&crc.to_be_bytes());
}

#[cfg(test)]
mod tests {
    use super::{Release, set_aux_handle_seed};

    /// 補助のヘッダーの写しは、0x7FFFFFFF より小さければその値、そうでなければ -1 にし、
    /// 補助のヘッダーの形でないバイト列と短いバイト列は変えない（#739）
    #[test]
    fn aux_handle_seeds_follow_the_header() {
        let mut aux = vec![0; 123];
        aux[..3].copy_from_slice(&[0xFF, 0x77, 0x01]);
        let copy = |aux: &[u8], at: usize| aux.get(at..at + 4).map(<[u8]>::to_vec);
        assert_eq!(
            set_aux_handle_seed(&mut aux, Release::R2004, 0x7FFF_FFFE),
            Some(())
        );
        assert_eq!(copy(&aux, 79), Some(vec![0xFE, 0xFF, 0xFF, 0x7F]));
        assert_eq!(
            set_aux_handle_seed(&mut aux, Release::R2004, 0x7FFF_FFFF),
            Some(())
        );
        assert_eq!(copy(&aux, 79), Some(vec![0xFF; 4]));
        assert_eq!(
            set_aux_handle_seed(&mut aux, Release::R2000, 1 << 40),
            Some(())
        );
        assert_eq!(copy(&aux, 79), Some(vec![0xFF; 4]));
        // R2018 の写しは、6 バイト後ろにある。写しの終わりより短いバイト列は変えない
        aux.resize(129, 0);
        assert_eq!(set_aux_handle_seed(&mut aux[..88], Release::R2018, 5), None);
        assert_eq!(set_aux_handle_seed(&mut aux, Release::R2018, 5), Some(()));
        assert_eq!(copy(&aux, 85), Some(vec![5, 0, 0, 0]));
        let mut other = vec![0; 129];
        assert_eq!(set_aux_handle_seed(&mut other, Release::R2018, 5), None);
        assert_eq!(other, vec![0; 129]);
    }
}
