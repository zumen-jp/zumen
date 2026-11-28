//! 表示の 13 列（版 1）または 20 列（版 2）を、64 要素の塊で送るバイナリの形式（`docs/live.md`、#878・#952）。
//!
//! 整数と浮動小数点のビット列を little endian で置く。変更追跡は消さないため、書き出し・送信の失敗後も
//! 同じ差分を取り出せる。受信側の反映が済んだ版を確認してから、呼び出し側が [`Display::clear_dirty`] する。
//! 文書の版、行の ID、画層・文字・記号の定義は、この表示の列とは別に同期する。
//! 版 2 は塗りつぶし三角形（ハッチング・寸法矢印等）の 3 列と実字形インスタンスの 4 列を加えた 20 列を運び、
//! 共有字形の輪郭・塗りつぶし定義は [`encode_glyph_shapes`]・[`parse_glyph_shapes`] で増分同期する。

use core::fmt;
use core::ops::Range;

use zumen_base::{Cx, Kind, Stop};

use crate::{DIRTY_BLOCK, DirtyColumn, Display, GlyphShape, Paged};

/// 1 パケットと、受信後の全列の合計バイト数の上限（1 GiB）。要求の予算は別に共有する。
pub const MAX_PACKET_BYTES: usize = 1 << 30;
/// 版 1 の列数（線分・円弧・文字・挿入の 13 列）
pub const COLUMNS_V1: usize = 13;
/// 版 2 の列数（版 1 の 13 列に塗りつぶし三角形 3 列と実字形インスタンス 4 列を加えた 20 列）
pub const COLUMNS_V2: usize = 20;
const HEADER: usize = 16;
const COLUMN_HEADER: usize = 16;
const BLOCK_HEADER: usize = 8;
const GLYPH_SHAPES_HEADER: usize = 16;
const WIDTHS: [u32; COLUMNS_V1] = [8, 1, 2, 7, 1, 2, 8, 1, 2, 9, 3, 1, 2];
const WIDTHS_EXT: [u32; COLUMNS_V2 - COLUMNS_V1] = [12, 1, 2, 8, 1, 1, 2];
const WIDTHS_V2: [u32; COLUMNS_V2] = [8, 1, 2, 7, 1, 2, 8, 1, 2, 9, 3, 1, 2, 12, 1, 2, 8, 1, 1, 2];

/// 表示の列。パケット内の順番と番号は固定する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Column {
    /// 線分の座標（f32 × 8）
    Segments,
    /// 線分の持ち主（u32）
    SegmentOwner,
    /// 線分の画層と色（u32 × 2）
    SegmentStyle,
    /// 円弧の座標と角（f32 × 7）
    Arcs,
    /// 円弧の持ち主（u32）
    ArcOwner,
    /// 円弧の画層と色（u32 × 2）
    ArcStyle,
    /// 文字の位置と姿勢（f32 × 8）
    Texts,
    /// 文字の持ち主（u32）
    TextOwner,
    /// 文字の画層と色（u32 × 2）
    TextStyle,
    /// 挿入の位置と尺度（f32 × 9）
    Instances,
    /// 挿入の定義番号・列数・行数（u32 × 3）
    InstanceRef,
    /// 挿入の持ち主（u32）
    InstanceOwner,
    /// 挿入の画層と色（u32 × 2）
    InstanceStyle,
    /// 塗りつぶし三角形の座標（f32 × 12、版 2）
    Triangles,
    /// 塗りつぶし三角形の持ち主（u32、版 2）
    TriangleOwner,
    /// 塗りつぶし三角形の画層と色（u32 × 2、版 2）
    TriangleStyle,
    /// 実字形インスタンスの変換（f32 × 8、版 2）
    Glyphs,
    /// 実字形インスタンスの字形番号（u32、版 2）
    GlyphRef,
    /// 実字形インスタンスの持ち主（u32、版 2）
    GlyphOwner,
    /// 実字形インスタンスの画層と色（u32 × 2、版 2）
    GlyphStyle,
}

const COLUMNS: [Column; COLUMNS_V1] = [
    Column::Segments,
    Column::SegmentOwner,
    Column::SegmentStyle,
    Column::Arcs,
    Column::ArcOwner,
    Column::ArcStyle,
    Column::Texts,
    Column::TextOwner,
    Column::TextStyle,
    Column::Instances,
    Column::InstanceRef,
    Column::InstanceOwner,
    Column::InstanceStyle,
];

const COLUMNS_EXT: [Column; COLUMNS_V2 - COLUMNS_V1] = [
    Column::Triangles,
    Column::TriangleOwner,
    Column::TriangleStyle,
    Column::Glyphs,
    Column::GlyphRef,
    Column::GlyphOwner,
    Column::GlyphStyle,
];

#[cfg(any(test, kani))]
const COLUMNS_ALL: [Column; COLUMNS_V2] = [
    Column::Segments,
    Column::SegmentOwner,
    Column::SegmentStyle,
    Column::Arcs,
    Column::ArcOwner,
    Column::ArcStyle,
    Column::Texts,
    Column::TextOwner,
    Column::TextStyle,
    Column::Instances,
    Column::InstanceRef,
    Column::InstanceOwner,
    Column::InstanceStyle,
    Column::Triangles,
    Column::TriangleOwner,
    Column::TriangleStyle,
    Column::Glyphs,
    Column::GlyphRef,
    Column::GlyphOwner,
    Column::GlyphStyle,
];

/// 通信の形か上限が合わない、または共有する予算・中断で止まった。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// ヘッダー・列・範囲・長さが契約と違う。ハード上限の超過も含む。
    Invalid,
    /// 共有する予算か中断で止まった。
    Stopped(Stop),
}

impl From<Stop> for Error {
    fn from(stop: Stop) -> Self {
        Self::Stopped(stop)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid => out.write_str("表示のパケットの形か長さが契約と違う"),
            Self::Stopped(stop) => write!(out, "表示のパケットの処理が止まった: {stop:?}"),
        }
    }
}

impl std::error::Error for Error {}

trait Word: Copy {
    fn word(self) -> u32;
}
impl Word for u32 {
    fn word(self) -> u32 {
        self
    }
}
impl Word for f32 {
    fn word(self) -> u32 {
        self.to_bits()
    }
}

trait Row {
    const WIDTH: usize;
    fn write(&self, out: &mut Vec<u8>);
}
impl Row for u32 {
    const WIDTH: usize = 1;
    fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }
}
impl<T: Word, const N: usize> Row for [T; N] {
    const WIDTH: usize = N;
    fn write(&self, out: &mut Vec<u8>) {
        for value in self {
            out.extend_from_slice(&value.word().to_le_bytes());
        }
    }
}

fn blocks(
    dirty: &DirtyColumn,
    rows: usize,
    full: bool,
    cx: &mut Cx<'_>,
    mut visit: impl FnMut(Range<usize>, &mut Cx<'_>) -> Result<(), Stop>,
) -> Result<(), Stop> {
    if full {
        for start in (0..rows).step_by(DIRTY_BLOCK) {
            cx.check(Kind::Work, 1)?;
            visit(start..start.saturating_add(DIRTY_BLOCK).min(rows), cx)?;
        }
        Ok(())
    } else {
        dirty.visit_blocks_with_cx(rows, cx, visit)
    }
}

#[derive(Clone, Copy, Default)]
struct Plan {
    rows: u32,
    count: u32,
    bytes: u64,
}

struct Encoder<'a, 'b> {
    out: Option<&'a mut Vec<u8>>,
    plans: &'a mut [Plan],
    full: bool,
    cx: &'a mut Cx<'b>,
}

impl Encoder<'_, '_> {
    fn column<T: Row>(
        &mut self,
        id: Column,
        values: &Paged<T>,
        dirty: &DirtyColumn,
    ) -> Result<(), Error> {
        self.cx.check(Kind::Work, 1)?;
        let plan = self.plans.get_mut(id as usize).ok_or(Error::Invalid)?;
        if let Some(out) = &mut self.out {
            for value in [id as u32, T::WIDTH as u32, plan.rows, plan.count] {
                out.extend_from_slice(&value.to_le_bytes());
            }
            blocks(dirty, values.len(), self.full, self.cx, |range, cx| {
                cx.check(Kind::Records, 1)?;
                cx.check(Kind::Work, (range.len() * T::WIDTH) as u64)?;
                out.extend_from_slice(&(range.start as u32).to_le_bytes());
                out.extend_from_slice(&(range.len() as u32).to_le_bytes());
                if let Some(rows) = values.page_slice(range.start, range.end) {
                    for row in rows {
                        row.write(out);
                    }
                }
                Ok(())
            })?;
        } else {
            plan.rows = u32::try_from(values.len()).map_err(|_| Error::Invalid)?;
            plan.bytes = COLUMN_HEADER as u64;
            blocks(dirty, values.len(), self.full, self.cx, |range, _| {
                plan.count += 1;
                plan.bytes += (BLOCK_HEADER + range.len() * T::WIDTH * 4) as u64;
                Ok(())
            })?;
        }
        Ok(())
    }

    fn display_base(&mut self, d: &Display) -> Result<(), Error> {
        self.column(Column::Segments, &d.segments, &d.dirty.segments)?;
        self.column(
            Column::SegmentOwner,
            &d.segment_owner,
            &d.dirty.segment_owner,
        )?;
        self.column(
            Column::SegmentStyle,
            &d.segment_style,
            &d.dirty.segment_style,
        )?;
        self.column(Column::Arcs, &d.arcs, &d.dirty.arcs)?;
        self.column(Column::ArcOwner, &d.arc_owner, &d.dirty.arc_owner)?;
        self.column(Column::ArcStyle, &d.arc_style, &d.dirty.arc_style)?;
        self.column(Column::Texts, &d.texts, &d.dirty.texts)?;
        self.column(Column::TextOwner, &d.text_owner, &d.dirty.text_owner)?;
        self.column(Column::TextStyle, &d.text_style, &d.dirty.text_style)?;
        self.column(Column::Instances, &d.instances, &d.dirty.instances)?;
        self.column(Column::InstanceRef, &d.instance_ref, &d.dirty.instance_ref)?;
        self.column(
            Column::InstanceOwner,
            &d.instance_owner,
            &d.dirty.instance_owner,
        )?;
        self.column(
            Column::InstanceStyle,
            &d.instance_style,
            &d.dirty.instance_style,
        )
    }

    fn display_extended(&mut self, d: &Display) -> Result<(), Error> {
        self.display_base(d)?;
        self.column(Column::Triangles, &d.triangles, &d.dirty.triangles)?;
        self.column(
            Column::TriangleOwner,
            &d.triangle_owner,
            &d.dirty.triangle_owner,
        )?;
        self.column(
            Column::TriangleStyle,
            &d.triangle_style,
            &d.dirty.triangle_style,
        )?;
        self.column(Column::Glyphs, &d.glyphs, &d.dirty.glyphs)?;
        self.column(Column::GlyphRef, &d.glyph_ref, &d.dirty.glyph_ref)?;
        self.column(Column::GlyphOwner, &d.glyph_owner, &d.dirty.glyph_owner)?;
        self.column(Column::GlyphStyle, &d.glyph_style, &d.dirty.glyph_style)
    }
}

fn valid_lengths(rows: &[u32; COLUMNS_V1]) -> bool {
    let [s0, s1, s2, a0, a1, a2, t0, t1, t2, i0, i1, i2, i3] = *rows;
    let [
        ws0,
        ws1,
        ws2,
        wa0,
        wa1,
        wa2,
        wt0,
        wt1,
        wt2,
        wi0,
        wi1,
        wi2,
        wi3,
    ] = WIDTHS;
    s0 == s1
        && s0 == s2
        && a0 == a1
        && a0 == a2
        && t0 == t1
        && t0 == t2
        && i0 == i1
        && i0 == i2
        && i0 == i3
        && (u64::from(s0) * u64::from(ws0 + ws1 + ws2)
            + u64::from(a0) * u64::from(wa0 + wa1 + wa2)
            + u64::from(t0) * u64::from(wt0 + wt1 + wt2)
            + u64::from(i0) * u64::from(wi0 + wi1 + wi2 + wi3))
            * 4
            <= MAX_PACKET_BYTES as u64
}

fn valid_lengths_v2(rows: &[u32; COLUMNS_V2]) -> bool {
    let [
        s0,
        s1,
        s2,
        a0,
        a1,
        a2,
        t0,
        t1,
        t2,
        i0,
        i1,
        i2,
        i3,
        tr0,
        tr1,
        tr2,
        g0,
        g1,
        g2,
        g3,
    ] = *rows;
    let [
        ws0,
        ws1,
        ws2,
        wa0,
        wa1,
        wa2,
        wt0,
        wt1,
        wt2,
        wi0,
        wi1,
        wi2,
        wi3,
        wtr0,
        wtr1,
        wtr2,
        wg0,
        wg1,
        wg2,
        wg3,
    ] = WIDTHS_V2;
    s0 == s1
        && s0 == s2
        && a0 == a1
        && a0 == a2
        && t0 == t1
        && t0 == t2
        && i0 == i1
        && i0 == i2
        && i0 == i3
        && tr0 == tr1
        && tr0 == tr2
        && g0 == g1
        && g0 == g2
        && g0 == g3
        && (u64::from(s0) * u64::from(ws0 + ws1 + ws2)
            + u64::from(a0) * u64::from(wa0 + wa1 + wa2)
            + u64::from(t0) * u64::from(wt0 + wt1 + wt2)
            + u64::from(i0) * u64::from(wi0 + wi1 + wi2 + wi3)
            + u64::from(tr0) * u64::from(wtr0 + wtr1 + wtr2)
            + u64::from(g0) * u64::from(wg0 + wg1 + wg2 + wg3))
            * 4
            <= MAX_PACKET_BYTES as u64
}

/// 版 1（基本 13 列）の全列または変更した塊を、予算検査後に 1 つのパケットへ写す。成功・失敗とも変更追跡を保つ。
pub fn encode(display: &Display, full: bool, cx: &mut Cx<'_>) -> Result<Vec<u8>, Error> {
    let mut plans = [Plan::default(); COLUMNS_V1];
    Encoder {
        out: None,
        plans: &mut plans,
        full,
        cx,
    }
    .display_base(display)?;
    let bytes = plans.iter().fold(HEADER as u64, |n, p| n + p.bytes);
    if bytes > MAX_PACKET_BYTES as u64 || !valid_lengths(&plans.map(|p| p.rows)) {
        return Err(Error::Invalid);
    }
    cx.check(Kind::DecodedBytes, bytes)?;
    let mut out = Vec::with_capacity(bytes as usize);
    out.extend_from_slice(b"ZLDP");
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&u16::from(full).to_le_bytes());
    out.extend_from_slice(&(bytes as u32).to_le_bytes());
    out.extend_from_slice(&(COLUMNS_V1 as u32).to_le_bytes());
    Encoder {
        out: Some(&mut out),
        plans: &mut plans,
        full,
        cx,
    }
    .display_base(display)?;
    Ok(out)
}

/// 版 2（塗りつぶし三角形と実字形を含む全 20 列）の全列または変更した塊を、予算検査後に 1 つのパケットへ写す。
/// 成功・失敗とも変更追跡を保つ。
pub fn encode_v2(display: &Display, full: bool, cx: &mut Cx<'_>) -> Result<Vec<u8>, Error> {
    let mut plans = [Plan::default(); COLUMNS_V2];
    Encoder {
        out: None,
        plans: &mut plans,
        full,
        cx,
    }
    .display_extended(display)?;
    let bytes = plans.iter().fold(HEADER as u64, |n, p| n + p.bytes);
    if bytes > MAX_PACKET_BYTES as u64 || !valid_lengths_v2(&plans.map(|p| p.rows)) {
        return Err(Error::Invalid);
    }
    cx.check(Kind::DecodedBytes, bytes)?;
    let mut out = Vec::with_capacity(bytes as usize);
    out.extend_from_slice(b"ZLDP");
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&u16::from(full).to_le_bytes());
    out.extend_from_slice(&(bytes as u32).to_le_bytes());
    out.extend_from_slice(&(COLUMNS_V2 as u32).to_le_bytes());
    Encoder {
        out: Some(&mut out),
        plans: &mut plans,
        full,
        cx,
    }
    .display_extended(display)?;
    Ok(out)
}

/// `from` 以降に追加された共有字形定義 [`Display::glyph_shapes`] を 1 つのパケットへ写す。
/// ヘッダーは `ZLGS`・版 `u16 = 1`・予約 `u16 = 0`・開始番号 `u32`・件数 `u32` の 16 バイト。
pub fn encode_glyph_shapes(
    display: &Display,
    from: usize,
    cx: &mut Cx<'_>,
) -> Result<Vec<u8>, Error> {
    if from > display.glyph_shapes.len() {
        return Err(Error::Invalid);
    }
    let start = u32::try_from(from).map_err(|_| Error::Invalid)?;
    let tail = display.glyph_shapes.get(from..).ok_or(Error::Invalid)?;
    let count = u32::try_from(tail.len()).map_err(|_| Error::Invalid)?;
    let mut bytes = GLYPH_SHAPES_HEADER as u64;
    for shape in tail {
        cx.check(Kind::Work, 1)?;
        let contours = u32::try_from(shape.contours.len()).map_err(|_| Error::Invalid)?;
        let triangles = u32::try_from(shape.triangles.len()).map_err(|_| Error::Invalid)?;
        // 1 字形ヘッダー: flags(u32) + bounds(4 * f32) + contour_count(u32) + tri_count(u32) = 28 バイト
        bytes = bytes.saturating_add(28);
        for contour in &shape.contours {
            cx.check(Kind::Work, 1)?;
            let pts = u32::try_from(contour.len()).map_err(|_| Error::Invalid)?;
            bytes = bytes
                .saturating_add(4)
                .saturating_add(u64::from(pts).saturating_mul(8));
        }
        bytes = bytes.saturating_add(u64::from(triangles).saturating_mul(24));
        let _ = contours;
        if bytes > MAX_PACKET_BYTES as u64 {
            return Err(Error::Invalid);
        }
    }
    cx.check(Kind::DecodedBytes, bytes)?;
    let mut out = Vec::with_capacity(bytes as usize);
    out.extend_from_slice(b"ZLGS");
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&start.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    for shape in tail {
        cx.check(Kind::Records, 1)?;
        let mut flags = 0u32;
        if shape.closed {
            flags |= 1;
        }
        let bounds = match shape.bounds {
            Some(b) => {
                flags |= 2;
                b
            }
            None => [0.0; 4],
        };
        out.extend_from_slice(&flags.to_le_bytes());
        for v in bounds {
            out.extend_from_slice(&v.to_bits().to_le_bytes());
        }
        out.extend_from_slice(&(shape.contours.len() as u32).to_le_bytes());
        out.extend_from_slice(&(shape.triangles.len() as u32).to_le_bytes());
        for contour in &shape.contours {
            cx.check(Kind::Work, (contour.len() as u64).max(1))?;
            out.extend_from_slice(&(contour.len() as u32).to_le_bytes());
            for &[x, y] in contour {
                out.extend_from_slice(&x.to_bits().to_le_bytes());
                out.extend_from_slice(&y.to_bits().to_le_bytes());
            }
        }
        cx.check(Kind::Work, shape.triangles.len() as u64)?;
        for tri in &shape.triangles {
            for &v in tri {
                out.extend_from_slice(&v.to_bits().to_le_bytes());
            }
        }
    }
    Ok(out)
}

/// [`encode_glyph_shapes`] で書いた共有字形定義パケットを検証して復元する。戻り値は `(開始番号, 字形列)`。
pub fn parse_glyph_shapes(bytes: &[u8], cx: &mut Cx<'_>) -> Result<(u32, Vec<GlyphShape>), Error> {
    cx.check(Kind::InputBytes, bytes.len() as u64)?;
    if bytes.len() > MAX_PACKET_BYTES {
        return Err(Error::Invalid);
    }
    let mut input = bytes;
    if take(&mut input, 8)? != b"ZLGS\x01\0\0\0" {
        return Err(Error::Invalid);
    }
    let start = take_u32(&mut input)?;
    let count = take_u32(&mut input)? as usize;
    if count > input.len() / 28 {
        return Err(Error::Invalid);
    }
    cx.check(Kind::DecodedBytes, (count as u64).saturating_mul(64))?;
    let mut shapes = Vec::with_capacity(count);
    for _ in 0..count {
        cx.check(Kind::Records, 1)?;
        cx.check(Kind::Work, 1)?;
        let flags = take_u32(&mut input)?;
        if flags & !3 != 0 {
            return Err(Error::Invalid);
        }
        let closed = (flags & 1) != 0;
        let has_bounds = (flags & 2) != 0;
        let mut raw_bounds = [0.0f32; 4];
        for slot in &mut raw_bounds {
            *slot = f32::from_bits(take_u32(&mut input)?);
        }
        let bounds = if has_bounds {
            Some(raw_bounds)
        } else {
            if raw_bounds.iter().any(|v| v.to_bits() != 0) {
                return Err(Error::Invalid);
            }
            None
        };
        let contour_count = take_u32(&mut input)? as usize;
        let triangle_count = take_u32(&mut input)? as usize;
        if contour_count > input.len() / 4 {
            return Err(Error::Invalid);
        }
        cx.check(
            Kind::DecodedBytes,
            (contour_count as u64).saturating_mul(24),
        )?;
        let mut contours = Vec::with_capacity(contour_count);
        for _ in 0..contour_count {
            let pt_count = take_u32(&mut input)? as usize;
            if pt_count > input.len() / 8 {
                return Err(Error::Invalid);
            }
            cx.check(Kind::Work, (pt_count as u64).max(1))?;
            cx.check(Kind::DecodedBytes, (pt_count as u64).saturating_mul(8))?;
            let mut contour = Vec::with_capacity(pt_count);
            for _ in 0..pt_count {
                let x = f32::from_bits(take_u32(&mut input)?);
                let y = f32::from_bits(take_u32(&mut input)?);
                contour.push([x, y]);
            }
            contours.push(contour);
        }
        if triangle_count > input.len() / 24 {
            return Err(Error::Invalid);
        }
        cx.check(Kind::Work, triangle_count as u64)?;
        cx.check(
            Kind::DecodedBytes,
            (triangle_count as u64).saturating_mul(24),
        )?;
        let mut triangles = Vec::with_capacity(triangle_count);
        for _ in 0..triangle_count {
            let mut tri = [0.0f32; 6];
            for slot in &mut tri {
                *slot = f32::from_bits(take_u32(&mut input)?);
            }
            triangles.push(tri);
        }
        shapes.push(GlyphShape {
            contours,
            triangles,
            closed,
            bounds,
        });
    }
    if !input.is_empty() {
        return Err(Error::Invalid);
    }
    Ok((start, shapes))
}

/// 検証済みの 1 列。値は元のパケットを借り、確保しない。
#[derive(Clone, Copy, Debug)]
pub struct PacketColumn<'a> {
    kind: Column,
    rows: u32,
    stride: u32,
    bytes: &'a [u8],
}

impl<'a> PacketColumn<'a> {
    /// 列の種類。
    pub const fn kind(&self) -> Column {
        self.kind
    }
    /// 反映後の要素数。塊がなくても、縮んだ長さを反映する。
    pub const fn rows(&self) -> u32 {
        self.rows
    }
    /// 1 要素のバイト数。
    pub const fn stride(&self) -> u32 {
        self.stride
    }
    /// 64 要素以下の塊を昇順に借りる。検証は [`Packet::parse`] で済ませる。
    pub fn blocks(&self) -> Blocks<'a> {
        Blocks {
            bytes: self.bytes,
            stride: self.stride,
        }
    }
}

/// 検証済みの 1 塊。数値は little endian のビット列。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block<'a> {
    /// 列の先頭からの要素番号（64 の倍数）
    pub start: u32,
    /// 要素数（1 から 64。64 未満は列の末尾だけ）
    pub rows: u32,
    /// 要素数と列の stride の積と同じ長さの値
    pub bytes: &'a [u8],
}

/// 検証済みの塊を順に借りる反復子。
pub struct Blocks<'a> {
    bytes: &'a [u8],
    stride: u32,
}

impl<'a> Iterator for Blocks<'a> {
    type Item = Block<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        let start = take_u32(&mut self.bytes).ok()?;
        let rows = take_u32(&mut self.bytes).ok()?;
        let bytes = take(&mut self.bytes, (rows * self.stride) as usize).ok()?;
        Some(Block { start, rows, bytes })
    }
}

/// 全体を検証した表示のパケット。元のバイト列を借り、一時配列を確保しない。
#[derive(Debug)]
pub struct Packet<'a> {
    version: u16,
    full: bool,
    columns: [PacketColumn<'a>; COLUMNS_V1],
    extended: [PacketColumn<'a>; COLUMNS_V2 - COLUMNS_V1],
}

impl<'a> Packet<'a> {
    /// パケットの版（1 = 基本 13 列、2 = 塗りつぶし三角形・実字形を含む 20 列）。
    pub const fn version(&self) -> u16 {
        self.version
    }

    /// 全列を置き換えるパケットか。差分では、呼び出し側が前後の文書の版を照合する。
    pub const fn full(&self) -> bool {
        self.full
    }

    /// ヘッダー、各列の長さ（版 1 は 13 列・版 2 は 20 列）、塊の順序・範囲・終端をすべて確かめてから返す。
    pub fn parse(bytes: &'a [u8], cx: &mut Cx<'_>) -> Result<Self, Error> {
        cx.check(Kind::InputBytes, bytes.len() as u64)?;
        if bytes.len() > MAX_PACKET_BYTES {
            return Err(Error::Invalid);
        }
        let mut input = bytes;
        if take(&mut input, 4)? != b"ZLDP" {
            return Err(Error::Invalid);
        }
        let version = u16::from_le_bytes(
            *take(&mut input, 2)?
                .first_chunk::<2>()
                .ok_or(Error::Invalid)?,
        );
        let flags = take(&mut input, 2)?;
        let full = match flags {
            [0, 0] => false,
            [1, 0] => true,
            _ => return Err(Error::Invalid),
        };
        if take_u32(&mut input)? as usize != bytes.len() {
            return Err(Error::Invalid);
        }
        let column_count = take_u32(&mut input)?;
        match (version, column_count as usize) {
            (1, COLUMNS_V1) | (2, COLUMNS_V2) => {}
            _ => return Err(Error::Invalid),
        }
        let mut columns = [PacketColumn {
            kind: Column::Segments,
            rows: 0,
            stride: 0,
            bytes: &[],
        }; COLUMNS_V1];
        for ((column, kind), width) in columns.iter_mut().zip(COLUMNS).zip(WIDTHS) {
            *column = parse_column(&mut input, kind, width, full, cx)?;
        }
        let mut extended = [
            PacketColumn {
                kind: Column::Triangles,
                rows: 0,
                stride: WIDTHS_EXT[0] * 4,
                bytes: &[],
            },
            PacketColumn {
                kind: Column::TriangleOwner,
                rows: 0,
                stride: WIDTHS_EXT[1] * 4,
                bytes: &[],
            },
            PacketColumn {
                kind: Column::TriangleStyle,
                rows: 0,
                stride: WIDTHS_EXT[2] * 4,
                bytes: &[],
            },
            PacketColumn {
                kind: Column::Glyphs,
                rows: 0,
                stride: WIDTHS_EXT[3] * 4,
                bytes: &[],
            },
            PacketColumn {
                kind: Column::GlyphRef,
                rows: 0,
                stride: WIDTHS_EXT[4] * 4,
                bytes: &[],
            },
            PacketColumn {
                kind: Column::GlyphOwner,
                rows: 0,
                stride: WIDTHS_EXT[5] * 4,
                bytes: &[],
            },
            PacketColumn {
                kind: Column::GlyphStyle,
                rows: 0,
                stride: WIDTHS_EXT[6] * 4,
                bytes: &[],
            },
        ];
        if version == 2 {
            for ((column, kind), width) in extended.iter_mut().zip(COLUMNS_EXT).zip(WIDTHS_EXT) {
                *column = parse_column(&mut input, kind, width, full, cx)?;
            }
            let mut all_rows = [0u32; COLUMNS_V2];
            for (dst, col) in all_rows.iter_mut().zip(columns.iter().chain(&extended)) {
                *dst = col.rows;
            }
            if !input.is_empty() || !valid_lengths_v2(&all_rows) {
                return Err(Error::Invalid);
            }
        } else if !input.is_empty() || !valid_lengths(&columns.map(|c| c.rows)) {
            return Err(Error::Invalid);
        }
        Ok(Self {
            version,
            full,
            columns,
            extended,
        })
    }

    /// 固定順の基本 13 列を借りる。
    pub const fn columns(&self) -> &[PacketColumn<'a>; COLUMNS_V1] {
        &self.columns
    }

    /// 固定順の拡張 7 列（塗りつぶし三角形 3 列・実字形インスタンス 4 列）を借りる。
    /// 版 1 パケットでは要素数 0 の空列になる。
    pub const fn extended_columns(&self) -> &[PacketColumn<'a>; COLUMNS_V2 - COLUMNS_V1] {
        &self.extended
    }

    /// 版 2 の全 20 列を固定順で返す（版 1 パケットでは拡張 7 列が空になる）。
    pub const fn columns_v2(&self) -> [PacketColumn<'a>; COLUMNS_V2] {
        [
            self.columns[0],
            self.columns[1],
            self.columns[2],
            self.columns[3],
            self.columns[4],
            self.columns[5],
            self.columns[6],
            self.columns[7],
            self.columns[8],
            self.columns[9],
            self.columns[10],
            self.columns[11],
            self.columns[12],
            self.extended[0],
            self.extended[1],
            self.extended[2],
            self.extended[3],
            self.extended[4],
            self.extended[5],
            self.extended[6],
        ]
    }

    /// 列の種類を指定して借りる。
    pub const fn column(&self, kind: Column) -> PacketColumn<'a> {
        match kind {
            Column::Segments => self.columns[0],
            Column::SegmentOwner => self.columns[1],
            Column::SegmentStyle => self.columns[2],
            Column::Arcs => self.columns[3],
            Column::ArcOwner => self.columns[4],
            Column::ArcStyle => self.columns[5],
            Column::Texts => self.columns[6],
            Column::TextOwner => self.columns[7],
            Column::TextStyle => self.columns[8],
            Column::Instances => self.columns[9],
            Column::InstanceRef => self.columns[10],
            Column::InstanceOwner => self.columns[11],
            Column::InstanceStyle => self.columns[12],
            Column::Triangles => self.extended[0],
            Column::TriangleOwner => self.extended[1],
            Column::TriangleStyle => self.extended[2],
            Column::Glyphs => self.extended[3],
            Column::GlyphRef => self.extended[4],
            Column::GlyphOwner => self.extended[5],
            Column::GlyphStyle => self.extended[6],
        }
    }
}

fn parse_column<'a>(
    input: &mut &'a [u8],
    kind: Column,
    width: u32,
    full: bool,
    cx: &mut Cx<'_>,
) -> Result<PacketColumn<'a>, Error> {
    cx.check(Kind::Work, 1)?;
    if take_u32(input)? != kind as u32 || take_u32(input)? != width {
        return Err(Error::Invalid);
    }
    let rows = take_u32(input)?;
    let count = take_u32(input)?;
    if count > rows.div_ceil(DIRTY_BLOCK as u32)
        || (full && count != rows.div_ceil(DIRTY_BLOCK as u32))
    {
        return Err(Error::Invalid);
    }
    let start_bytes = *input;
    let mut end = 0;
    for _ in 0..count {
        cx.check(Kind::Records, 1)?;
        cx.check(Kind::Work, 1)?;
        let first = take_u32(input)?;
        let size = take_u32(input)?;
        if first >= rows
            || first % DIRTY_BLOCK as u32 != 0
            || first < end
            || (full && first != end)
            || size != (rows - first).min(DIRTY_BLOCK as u32)
        {
            return Err(Error::Invalid);
        }
        take(input, (size * width * 4) as usize)?;
        end = first + size;
    }
    let used = start_bytes.len() - input.len();
    Ok(PacketColumn {
        kind,
        rows,
        stride: width * 4,
        bytes: start_bytes.get(..used).ok_or(Error::Invalid)?,
    })
}

fn take<'a>(input: &mut &'a [u8], count: usize) -> Result<&'a [u8], Error> {
    let (head, tail) = input.split_at_checked(count).ok_or(Error::Invalid)?;
    *input = tail;
    Ok(head)
}

fn take_u32(input: &mut &[u8]) -> Result<u32, Error> {
    let word = take(input, 4)?.first_chunk::<4>().ok_or(Error::Invalid)?;
    Ok(u32::from_le_bytes(*word))
}

#[cfg(test)]
mod tests;

#[cfg(kani)]
mod kani_proofs {
    use super::*;
    use zumen_base::{Budget, CancelToken, Diagnostics, Limits};

    #[kani::proof]
    #[kani::solver(kissat)]
    fn verify_valid_lengths_enforces_group_equality_and_1gib_limit() {
        let rows: [u32; 13] = kani::any();
        let ok = valid_lengths(&rows);
        if ok {
            assert_eq!(rows[0], rows[1]);
            assert_eq!(rows[0], rows[2]);
            assert_eq!(rows[3], rows[4]);
            assert_eq!(rows[3], rows[5]);
            assert_eq!(rows[6], rows[7]);
            assert_eq!(rows[6], rows[8]);
            assert_eq!(rows[9], rows[10]);
            assert_eq!(rows[9], rows[11]);
            assert_eq!(rows[9], rows[12]);

            let seg_bytes = u64::from(rows[0]) * (8 + 1 + 2) * 4;
            let arc_bytes = u64::from(rows[3]) * (7 + 1 + 2) * 4;
            let txt_bytes = u64::from(rows[6]) * (8 + 1 + 2) * 4;
            let ins_bytes = u64::from(rows[9]) * (9 + 3 + 1 + 2) * 4;
            assert!(seg_bytes + arc_bytes + txt_bytes + ins_bytes <= MAX_PACKET_BYTES as u64);
        }
    }

    #[kani::proof]
    #[kani::solver(kissat)]
    fn verify_valid_lengths_v2_enforces_group_equality_and_1gib_limit() {
        let rows: [u32; COLUMNS_V2] = kani::any();
        let ok = valid_lengths_v2(&rows);
        if ok {
            assert_eq!(rows[0], rows[1]);
            assert_eq!(rows[0], rows[2]);
            assert_eq!(rows[3], rows[4]);
            assert_eq!(rows[3], rows[5]);
            assert_eq!(rows[6], rows[7]);
            assert_eq!(rows[6], rows[8]);
            assert_eq!(rows[9], rows[10]);
            assert_eq!(rows[9], rows[11]);
            assert_eq!(rows[9], rows[12]);
            assert_eq!(rows[13], rows[14]);
            assert_eq!(rows[13], rows[15]);
            assert_eq!(rows[16], rows[17]);
            assert_eq!(rows[16], rows[18]);
            assert_eq!(rows[16], rows[19]);

            let seg_bytes = u64::from(rows[0]) * (8 + 1 + 2) * 4;
            let arc_bytes = u64::from(rows[3]) * (7 + 1 + 2) * 4;
            let txt_bytes = u64::from(rows[6]) * (8 + 1 + 2) * 4;
            let ins_bytes = u64::from(rows[9]) * (9 + 3 + 1 + 2) * 4;
            let tri_bytes = u64::from(rows[13]) * (12 + 1 + 2) * 4;
            let gly_bytes = u64::from(rows[16]) * (8 + 1 + 1 + 2) * 4;
            assert!(
                seg_bytes + arc_bytes + txt_bytes + ins_bytes + tri_bytes + gly_bytes
                    <= MAX_PACKET_BYTES as u64
            );
        }
    }

    #[kani::proof]
    #[kani::unwind(8)]
    fn verify_packet_parse_rejects_corrupt_header_without_panic() {
        // 16 バイトのパケットヘッダーと後続 4 バイトの任意バイト列（1 列目のヘッダー 16 バイトに満たない）
        let raw: [u8; 20] = kani::any();
        let mut budget = Budget::new(Limits::default());
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        assert!(Packet::parse(&raw, &mut cx).is_err());
    }

    #[kani::proof]
    #[kani::unwind(3)]
    #[kani::solver(kissat)]
    fn verify_parse_column_validates_blocks_without_panic() {
        let col_idx: usize = kani::any();
        kani::assume(col_idx < COLUMNS_ALL.len());
        let kind = COLUMNS_ALL[col_idx];
        let width = WIDTHS_V2[col_idx];
        let full: bool = kani::any();

        // 列ヘッダー 16 バイト＋ブロック部 20 バイト（最小 1 ブロック = 12 バイトのため最大 1 ブロック有効）
        let raw: [u8; 36] = kani::any();
        let mut input: &[u8] = &raw;
        let mut budget = Budget::new(Limits::default());
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);

        if let Ok(col) = parse_column(&mut input, kind, width, full, &mut cx) {
            assert_eq!(col.kind(), kind);
            assert_eq!(col.stride(), width * 4);
            let mut prev_end = 0u32;
            for block in col.blocks() {
                assert!(block.start < col.rows());
                assert_eq!(block.start % DIRTY_BLOCK as u32, 0);
                assert!(block.start >= prev_end);
                if full {
                    assert_eq!(block.start, prev_end);
                }
                assert_eq!(
                    block.rows,
                    (col.rows() - block.start).min(DIRTY_BLOCK as u32)
                );
                assert_eq!(block.bytes.len(), (block.rows * col.stride()) as usize);
                prev_end = block.start + block.rows;
            }
        }
    }

    #[kani::proof]
    #[kani::unwind(2)]
    fn verify_parse_column_empty_roundtrip() {
        let col_idx: usize = kani::any();
        kani::assume(col_idx < COLUMNS_ALL.len());
        let kind = COLUMNS_ALL[col_idx];
        let width = WIDTHS_V2[col_idx];
        let full: bool = kani::any();

        let mut raw = [0u8; 16];
        raw[0..4].copy_from_slice(&(kind as u32).to_le_bytes());
        raw[4..8].copy_from_slice(&width.to_le_bytes());
        let mut input: &[u8] = &raw;
        let mut budget = Budget::new(Limits::default());
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);

        let col = parse_column(&mut input, kind, width, full, &mut cx).unwrap();
        assert!(input.is_empty());
        assert_eq!(col.kind(), kind);
        assert_eq!(col.rows(), 0);
        assert_eq!(col.stride(), width * 4);
        assert_eq!(col.blocks().count(), 0);
    }
}
