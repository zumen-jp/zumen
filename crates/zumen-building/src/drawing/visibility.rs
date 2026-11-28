//! 格子上の投影領域と、面と線の深さの差で隠れる区間を求める。

use core::cmp::Ordering;
use zumen_base::Cx;
use zumen_geom2d::topology::{Point, Region, Segment, SegmentIntersection, segment_intersection};
use zumen_geom3d::Failure;

use super::{
    budget::{charge, push, reserve, topology, work},
    bvh::{Bounds, Bvh},
};

/// 元のメッシュ上での頂点の由来。同一部品の共有頂点・同一辺の切り口を証明する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct VertexOrigin(u32, u32);

impl VertexOrigin {
    pub const NONE: Self = Self(u32::MAX, u32::MAX);

    pub fn mesh(index: u32) -> Self {
        if index == u32::MAX {
            Self::NONE
        } else {
            Self(index, index)
        }
    }

    pub fn clip(a: u32, b: u32, near: bool) -> Self {
        if a == b || a == u32::MAX || b == u32::MAX {
            return Self::NONE;
        }
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        if near { Self(lo, hi) } else { Self(hi, lo) }
    }

    pub fn is_some(self) -> bool {
        self != Self::NONE
    }

    pub fn mesh_index(self) -> Option<u32> {
        (self.is_some() && self.0 == self.1).then_some(self.0)
    }

    pub fn near_clip_edge(self) -> Option<[u32; 2]> {
        (self.is_some() && self.0 < self.1).then_some([self.0, self.1])
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Vertex {
    pub point: Point,
    pub depth: f64,
}

#[derive(Clone, Debug)]
pub(super) enum Surface {
    Triangle {
        vertices: [Vertex; 3],
        origins: [VertexOrigin; 3],
        source: Option<usize>,
    },
    /// 切り口の領域は深さ 0。穴を別の塗りつぶしにしない。
    Cap {
        region: Region,
        source: Option<usize>,
    },
}

impl Surface {
    fn bounds(&self) -> Option<Bounds> {
        match self {
            Self::Triangle { vertices, .. } => {
                Bounds::points(vertices.iter().map(|v| v.point.coordinates()))
            }
            Self::Cap { region, .. } => {
                Bounds::points(region.outer.iter().map(|v| v.coordinates()))
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Span {
    pub range: [f64; 2],
    pub hidden: bool,
}

pub(super) struct Split {
    pub spans: Vec<Span>,
    pub rounded: u64,
}

/// 256 bit の符号なし整数（リトルエンディアン）。格子上限 2^40 での有理数比較・内外判定に使う。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct U256([u64; 4]);

impl U256 {
    const ZERO: Self = Self([0; 4]);

    fn from_u128(value: u128) -> Self {
        Self([value as u64, (value >> 64) as u64, 0, 0])
    }

    fn is_zero(self) -> bool {
        self.0 == [0; 4]
    }

    fn msb(self) -> Option<u32> {
        let [l0, l1, l2, l3] = self.0;
        if l3 != 0 {
            Some(192 + 63 - l3.leading_zeros())
        } else if l2 != 0 {
            Some(128 + 63 - l2.leading_zeros())
        } else if l1 != 0 {
            Some(64 + 63 - l1.leading_zeros())
        } else if l0 != 0 {
            Some(63 - l0.leading_zeros())
        } else {
            None
        }
    }

    fn add(self, rhs: Self) -> Self {
        let [a0, a1, a2, a3] = self.0;
        let [b0, b1, b2, b3] = rhs.0;
        let (r0, c0) = a0.overflowing_add(b0);
        let (t1, c1a) = a1.overflowing_add(b1);
        let (r1, c1b) = t1.overflowing_add(u64::from(c0));
        let (t2, c2a) = a2.overflowing_add(b2);
        let (r2, c2b) = t2.overflowing_add(u64::from(c1a || c1b));
        let r3 = a3.wrapping_add(b3).wrapping_add(u64::from(c2a || c2b));
        Self([r0, r1, r2, r3])
    }

    fn sub(self, rhs: Self) -> Self {
        let [a0, a1, a2, a3] = self.0;
        let [b0, b1, b2, b3] = rhs.0;
        let (r0, c0) = a0.overflowing_sub(b0);
        let (t1, c1a) = a1.overflowing_sub(b1);
        let (r1, c1b) = t1.overflowing_sub(u64::from(c0));
        let (t2, c2a) = a2.overflowing_sub(b2);
        let (r2, c2b) = t2.overflowing_sub(u64::from(c1a || c1b));
        let r3 = a3.wrapping_sub(b3).wrapping_sub(u64::from(c2a || c2b));
        Self([r0, r1, r2, r3])
    }

    fn mul_u64(self, rhs: u64) -> Self {
        let [a0, a1, a2, a3] = self.0;
        let rhs = u128::from(rhs);
        let p0 = u128::from(a0) * rhs;
        let p1 = u128::from(a1) * rhs + (p0 >> 64);
        let p2 = u128::from(a2) * rhs + (p1 >> 64);
        let p3 = u128::from(a3) * rhs + (p2 >> 64);
        Self([p0 as u64, p1 as u64, p2 as u64, p3 as u64])
    }

    fn mul_u128(a: u128, b: u128) -> Self {
        let (a0, a1) = (a as u64 as u128, a >> 64);
        let (b0, b1) = (b as u64 as u128, b >> 64);
        let p00 = a0 * b0;
        let p01 = a0 * b1;
        let p10 = a1 * b0;
        let p11 = a1 * b1;
        let r0 = p00 as u64;
        let mid = (p00 >> 64) + (p01 as u64 as u128) + (p10 as u64 as u128);
        let r1 = mid as u64;
        let hi = (mid >> 64) + (p01 >> 64) + (p10 >> 64) + (p11 as u64 as u128);
        let r2 = hi as u64;
        let r3 = ((hi >> 64) + (p11 >> 64)) as u64;
        Self([r0, r1, r2, r3])
    }

    fn shl(self, shift: u32) -> Self {
        if shift >= 256 {
            return Self::ZERO;
        }
        let words = shift / 64;
        let bits = shift % 64;
        let [a0, a1, a2, a3] = self.0;
        let [w0, w1, w2, w3] = match words {
            0 => [a0, a1, a2, a3],
            1 => [0, a0, a1, a2],
            2 => [0, 0, a0, a1],
            _ => [0, 0, 0, a0],
        };
        if bits == 0 {
            Self([w0, w1, w2, w3])
        } else {
            let inv = 64 - bits;
            Self([
                w0 << bits,
                (w1 << bits) | (w0 >> inv),
                (w2 << bits) | (w1 >> inv),
                (w3 << bits) | (w2 >> inv),
            ])
        }
    }
}

impl Ord for U256 {
    fn cmp(&self, other: &Self) -> Ordering {
        let [a0, a1, a2, a3] = self.0;
        let [b0, b1, b2, b3] = other.0;
        a3.cmp(&b3)
            .then(a2.cmp(&b2))
            .then(a1.cmp(&b1))
            .then(a0.cmp(&b0))
    }
}

impl PartialOrd for U256 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct I256 {
    neg: bool,
    mag: U256,
}

impl I256 {
    fn from_mul(factor: i128, mag: U256) -> Self {
        let abs = factor.unsigned_abs() as u64;
        let product = mag.mul_u64(abs);
        Self {
            neg: factor < 0 && !product.is_zero(),
            mag: product,
        }
    }

    fn is_zero(self) -> bool {
        self.mag.is_zero()
    }

    fn is_neg(self) -> bool {
        self.neg && !self.mag.is_zero()
    }

    fn is_pos(self) -> bool {
        !self.neg && !self.mag.is_zero()
    }

    fn add(self, rhs: Self) -> Self {
        if self.neg == rhs.neg {
            let mag = self.mag.add(rhs.mag);
            Self {
                neg: self.neg && !mag.is_zero(),
                mag,
            }
        } else {
            match self.mag.cmp(&rhs.mag) {
                Ordering::Equal => Self::default(),
                Ordering::Greater => Self {
                    neg: self.neg,
                    mag: self.mag.sub(rhs.mag),
                },
                Ordering::Less => Self {
                    neg: rhs.neg,
                    mag: rhs.mag.sub(self.mag),
                },
            }
        }
    }

    fn sub(self, rhs: Self) -> Self {
        self.add(Self {
            neg: !rhs.neg && !rhs.mag.is_zero(),
            mag: rhs.mag,
        })
    }

    fn mul_i128(self, factor: i128) -> Self {
        let abs = factor.unsigned_abs() as u64;
        let mag = self.mag.mul_u64(abs);
        Self {
            neg: (self.neg ^ (factor < 0)) && !mag.is_zero(),
            mag,
        }
    }
}

/// `[0, 1]` 上の正確な有理パラメーター `num / den`（`0 <= num <= den`・`den > 0`）。
#[derive(Clone, Copy, Debug)]
pub(super) struct Rational {
    num: u128,
    den: u128,
}

impl Rational {
    const ZERO: Self = Self { num: 0, den: 1 };
    const ONE: Self = Self { num: 1, den: 1 };

    fn new(num: u128, den: u128) -> Self {
        Self { num, den }
    }

    /// 異符号（または片方が 0）の 2 つの外積 `x`・`y` から正確な交点パラメーターを求める。
    fn crossing(x: i128, y: i128) -> Self {
        let d = x - y;
        if d > 0 {
            Self {
                num: x as u128,
                den: d as u128,
            }
        } else {
            Self {
                num: (-x) as u128,
                den: (-d) as u128,
            }
        }
    }

    fn to_f64(self) -> f64 {
        if self.num == 0 {
            0.0
        } else if self.num == self.den {
            1.0
        } else {
            self.num as f64 / self.den as f64
        }
    }

    fn complement_f64(self) -> f64 {
        Self {
            num: self.den.saturating_sub(self.num),
            den: self.den,
        }
        .to_f64()
    }

    fn cmp_f64(self, value: f64) -> Ordering {
        if value.is_nan() {
            return if value.is_sign_negative() {
                Ordering::Greater
            } else {
                Ordering::Less
            };
        }
        if value <= 0.0 {
            if value < 0.0 || self.num > 0 {
                return Ordering::Greater;
            }
            return Ordering::Equal;
        }
        if value >= 1.0 {
            if value > 1.0 || self.num < self.den {
                return Ordering::Less;
            }
            return Ordering::Equal;
        }
        if self.num == 0 {
            return Ordering::Less;
        }
        let bits = value.to_bits();
        let exp_bits = ((bits >> 52) & 0x7ff) as i32;
        let frac = bits & ((1u64 << 52) - 1);
        let (mut mantissa, mut shift) = if exp_bits == 0 {
            (frac, 1074u32)
        } else {
            ((1u64 << 52) | frac, (1023 + 52 - exp_bits) as u32)
        };
        let tz = mantissa.trailing_zeros();
        mantissa >>= tz;
        shift -= tz;
        let rhs = U256::mul_u128(self.den, u128::from(mantissa));
        let lhs_msb = (u128::BITS - 1 - self.num.leading_zeros()) + shift;
        let Some(rhs_msb) = rhs.msb() else {
            return Ordering::Greater;
        };
        lhs_msb
            .cmp(&rhs_msb)
            .then_with(|| U256::from_u128(self.num).shl(shift).cmp(&rhs))
    }
}

impl PartialEq for Rational {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Rational {}

impl Ord for Rational {
    fn cmp(&self, other: &Self) -> Ordering {
        U256::mul_u128(self.num, other.den).cmp(&U256::mul_u128(other.num, self.den))
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// 隠れ区間の端点。2D の整数格子交点は厳密な有理数のまま比べ、共有境界での丸め割れを防ぐ。
#[derive(Clone, Copy, Debug)]
pub(super) enum Bound {
    Rational(Rational),
    Float(f64),
}

impl Bound {
    const ZERO: Self = Self::Rational(Rational::ZERO);
    const ONE: Self = Self::Rational(Rational::ONE);

    fn crossing(x: i128, y: i128) -> Self {
        Self::Rational(Rational::crossing(x, y))
    }

    fn to_f64(self) -> f64 {
        match self {
            Self::Rational(r) => r.to_f64(),
            Self::Float(v) => v,
        }
    }

    fn complement_f64(self) -> f64 {
        match self {
            Self::Rational(r) => r.complement_f64(),
            Self::Float(v) => 1.0 - v,
        }
    }
}

impl PartialEq for Bound {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Bound {}

impl Ord for Bound {
    fn cmp(&self, other: &Self) -> Ordering {
        let norm = |v: f64| if v == 0.0 { 0.0 } else { v };
        match (*self, *other) {
            (Self::Rational(a), Self::Rational(b)) => a.cmp(&b),
            (Self::Rational(a), Self::Float(b)) => a.cmp_f64(b),
            (Self::Float(a), Self::Rational(b)) => b.cmp_f64(a).reverse(),
            (Self::Float(a), Self::Float(b)) => norm(a).total_cmp(&norm(b)),
        }
    }
}

impl PartialOrd for Bound {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub(super) struct Visibility {
    surfaces: Vec<Surface>,
    index: Bvh,
    tolerance: f64,
}

impl Visibility {
    pub fn new(surfaces: Vec<Surface>, tolerance: f64, cx: &mut Cx<'_>) -> Result<Self, Failure> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(Failure::Invalid("drawing_tolerance"));
        }
        let mut boxes = Vec::new();
        reserve(&mut boxes, surfaces.len(), 32, cx)?;
        work(cx, surfaces.len() as u64)?;
        for surface in &surfaces {
            boxes.push(
                surface
                    .bounds()
                    .ok_or(Failure::Invalid("drawing_surface"))?,
            );
        }
        let index = Bvh::new(&boxes, cx)?;
        Ok(Self {
            surfaces,
            index,
            tolerance,
        })
    }

    pub fn split(
        &self,
        edge: [Vertex; 2],
        source: Option<usize>,
        origins: [VertexOrigin; 2],
        cx: &mut Cx<'_>,
    ) -> Result<Split, Failure> {
        let bounds = Bounds::points(edge.map(|v| v.point.coordinates()))
            .ok_or(Failure::Invalid("drawing_edge"))?;
        let mut hidden: Vec<[Bound; 2]> = Vec::new();
        let mut rounded = 0;
        self.index.visit(bounds, cx, |at, cx| {
            match self
                .surfaces
                .get(at)
                .ok_or(Failure::Invalid("drawing_index"))?
            {
                Surface::Triangle {
                    vertices,
                    origins: tri_origins,
                    source: tri_source,
                } => {
                    work(cx, 32)?;
                    if let Some(range) = triangle_interval(
                        edge,
                        source,
                        origins,
                        *vertices,
                        *tri_source,
                        *tri_origins,
                        self.tolerance,
                    )? {
                        push(&mut hidden, range, 96, cx)?;
                    }
                }
                Surface::Cap {
                    region,
                    source: cap_source,
                } => {
                    rounded += cap_intervals(
                        edge,
                        source,
                        region,
                        *cap_source,
                        self.tolerance,
                        &mut hidden,
                        cx,
                    )?;
                }
            }
            Ok(())
        })?;
        let n = hidden.len() as u64;
        work(cx, n.saturating_mul(65 - n.leading_zeros() as u64))?;
        hidden.sort_unstable_by(|a, b| a[0].cmp(&b[0]).then(a[1].cmp(&b[1])));
        let mut result = Vec::new();
        let mut end = Bound::ZERO;
        let mut begin: Option<Bound> = None;
        for [lo, hi] in hidden {
            if lo > end {
                if let Some(start) = begin.take() {
                    push(
                        &mut result,
                        Span {
                            range: [start.to_f64(), end.to_f64()],
                            hidden: true,
                        },
                        24,
                        cx,
                    )?;
                }
                push(
                    &mut result,
                    Span {
                        range: [end.to_f64(), lo.to_f64()],
                        hidden: false,
                    },
                    24,
                    cx,
                )?;
            }
            if begin.is_none() {
                begin = Some(lo);
            }
            if hi > end {
                end = hi;
            }
        }
        if let Some(start) = begin {
            push(
                &mut result,
                Span {
                    range: [start.to_f64(), end.to_f64()],
                    hidden: true,
                },
                24,
                cx,
            )?;
        }
        if end < Bound::ONE {
            push(
                &mut result,
                Span {
                    range: [end.to_f64(), 1.0],
                    hidden: false,
                },
                24,
                cx,
            )?;
        }
        Ok(Split {
            spans: result,
            rounded,
        })
    }
}

fn cross(a: Point, b: Point, p: Point) -> i128 {
    let [ax, ay] = a.coordinates();
    let [bx, by] = b.coordinates();
    let [px, py] = p.coordinates();
    i128::from(bx - ax) * i128::from(py - ay) - i128::from(by - ay) * i128::from(px - ax)
}

/// 線形な値が正の区間。端点の一致は区間の長さを持たない。
fn positive(lo: &mut Bound, hi: &mut Bound, a: f64, b: f64) -> bool {
    if a <= 0.0 && b <= 0.0 {
        return false;
    }
    let zero = || {
        let denominator = a - b;
        let value = if denominator.is_finite() {
            a / denominator
        } else {
            let scale = a.abs().max(b.abs());
            (a / scale) / (a / scale - b / scale)
        };
        Bound::Float(value)
    };
    if a < 0.0 {
        let z = zero();
        if z > *lo {
            *lo = z;
        }
    }
    if b < 0.0 {
        let z = zero();
        if z < *hi {
            *hi = z;
        }
    }
    *lo < *hi
}

fn triangle_interval(
    edge: [Vertex; 2],
    edge_source: Option<usize>,
    edge_origins: [VertexOrigin; 2],
    triangle: [Vertex; 3],
    tri_source: Option<usize>,
    tri_origins: [VertexOrigin; 3],
    tolerance: f64,
) -> Result<Option<[Bound; 2]>, Failure> {
    let [a, b, c] = triangle;
    let area = cross(a.point, b.point, c.point);
    if area == 0 {
        return Ok(None);
    }
    let sign = area.signum();
    let mut lo = Bound::ZERO;
    let mut hi = Bound::ONE;
    for (p, q) in [(a, b), (b, c), (c, a)] {
        let x = cross(p.point, q.point, edge[0].point) * sign;
        let y = cross(p.point, q.point, edge[1].point) * sign;
        if x < 0 && y < 0 {
            return Ok(None);
        }
        if x < 0 {
            lo = lo.max(Bound::crossing(x, y));
        }
        if y < 0 {
            hi = hi.min(Bound::crossing(x, y));
        }
        if lo >= hi {
            return Ok(None);
        }
    }
    let same = edge_source.is_some() && edge_source == tri_source;
    let shared_start = same && edge_origins[0].is_some() && tri_origins.contains(&edge_origins[0]);
    let shared_end = same && edge_origins[1].is_some() && tri_origins.contains(&edge_origins[1]);
    if shared_start && shared_end {
        // 辺そのものがこの三角形の 1 辺であり、自身の面で隠れない。
        return Ok(None);
    }
    // 整数の面積比で奥行きを補間する。面の向きが逆でも同じ値になる。
    let depth_diff = |v: Vertex| {
        let u = cross(c.point, a.point, v.point) as f64 / area as f64;
        let w = cross(a.point, b.point, v.point) as f64 / area as f64;
        a.depth + (b.depth - a.depth) * u + (c.depth - a.depth) * w - v.depth
    };
    // 同一部品の同一 3D 頂点を共有する端では、真の深度差は厳密に 0 である。
    // 残る区間で面が許容差より手前にあるなら、共有頂点から端まで全体が隠れる。
    if shared_start && lo == Bound::ZERO {
        let d1 = depth_diff(edge[1]);
        if !d1.is_finite() {
            return Err(Failure::Invalid("drawing_depth"));
        }
        return Ok((d1 > 0.0 && d1 * hi.to_f64() > tolerance).then_some([Bound::ZERO, hi]));
    }
    if shared_end && hi == Bound::ONE {
        let d0 = depth_diff(edge[0]);
        if !d0.is_finite() {
            return Err(Failure::Invalid("drawing_depth"));
        }
        return Ok((d0 > 0.0 && d0 * lo.complement_f64() > tolerance).then_some([lo, Bound::ONE]));
    }
    let [x, y] = edge.map(|v| depth_diff(v) - tolerance);
    if ![x, y].into_iter().all(f64::is_finite) {
        return Err(Failure::Invalid("drawing_depth"));
    }
    Ok(positive(&mut lo, &mut hi, x, y).then_some([lo, hi]))
}

fn parameter(edge: [Vertex; 2], point: Point) -> i64 {
    let a = edge[0].point.coordinates();
    let b = edge[1].point.coordinates();
    let p = point.coordinates();
    let (start, end, point) = if (b[1] - a[1]).abs() > (b[0] - a[0]).abs() {
        (a[1], b[1], p[1])
    } else {
        (a[0], b[0], p[0])
    };
    if end == start {
        0
    } else {
        ((point - start) * (end - start).signum()).clamp(0, (end - start).abs())
    }
}

// 交点パラメーターを格子へ丸めず、有理数の中点を 256 bit 整数で厳密に内外判定する。
// 格子の上限 2^40、外積 2^83、中点分母 2^167 から、向きの計算は 251 bit に収まる。
fn inside_rational(
    edge: [Vertex; 2],
    lo: Rational,
    hi: Rational,
    contour: &[Point],
) -> (bool, bool) {
    let den = U256::mul_u128(lo.den, hi.den).shl(1);
    let num = U256::mul_u128(lo.num, hi.den).add(U256::mul_u128(hi.num, lo.den));
    let [e0x, e0y] = edge[0].point.coordinates().map(i128::from);
    let [e1x, e1y] = edge[1].point.coordinates().map(i128::from);
    let edx_n = I256::from_mul(e1x - e0x, num);
    let edy_n = I256::from_mul(e1y - e0y, num);
    let mut winding = 0i64;
    for (&a, &b) in contour
        .iter()
        .zip(contour.iter().cycle().skip(1))
        .take(contour.len())
    {
        let [ax, ay] = a.coordinates().map(i128::from);
        let [bx, by] = b.coordinates().map(i128::from);
        let x_a = I256::from_mul(e0x - ax, den).add(edx_n);
        let y_a = I256::from_mul(e0y - ay, den).add(edy_n);
        let y_b = I256::from_mul(e0y - by, den).add(edy_n);
        let direction = y_a.mul_i128(bx - ax).sub(x_a.mul_i128(by - ay));
        if direction.is_zero() {
            let x_b = I256::from_mul(e0x - bx, den).add(edx_n);
            let in_x = x_a.is_zero() || x_b.is_zero() || (x_a.is_neg() != x_b.is_neg());
            let in_y = y_a.is_zero() || y_b.is_zero() || (y_a.is_neg() != y_b.is_neg());
            if in_x && in_y {
                return (true, true);
            }
        }
        if !y_a.is_neg() && y_b.is_neg() && direction.is_pos() {
            winding += 1;
        }
        if !y_b.is_neg() && y_a.is_neg() && direction.is_neg() {
            winding -= 1;
        }
    }
    (winding != 0, false)
}

fn cap_intervals(
    edge: [Vertex; 2],
    edge_source: Option<usize>,
    region: &Region,
    cap_source: Option<usize>,
    tolerance: f64,
    out: &mut Vec<[Bound; 2]>,
    cx: &mut Cx<'_>,
) -> Result<u64, Failure> {
    let count = region
        .holes
        .iter()
        .fold(region.outer.len(), |n, h| n.saturating_add(h.len())) as u64;
    // 交点と、その間の内外判定は、輪郭ごとの辺数から上限を先に数える。
    work(cx, count.saturating_mul(count).saturating_mul(8))?;
    let mut events = Vec::new();
    let length = parameter(edge, edge[1].point);
    if length == 0 {
        return Err(Failure::Invalid("drawing_edge"));
    }
    let length_u = length as u128;
    push(&mut events, Rational::ZERO, 32, cx)?;
    push(&mut events, Rational::ONE, 32, cx)?;
    let segment = Segment {
        start: edge[0].point,
        end: edge[1].point,
    };
    for contour in std::iter::once(&region.outer).chain(&region.holes) {
        for (&start, &end) in contour
            .iter()
            .zip(contour.iter().cycle().skip(1))
            .take(contour.len())
        {
            let intersection =
                segment_intersection(segment, Segment { start, end }, |c| charge(cx, c))
                    .map_err(topology)?;
            match intersection {
                SegmentIntersection::None => {}
                SegmentIntersection::Point(hit) => {
                    let x = cross(start, end, edge[0].point);
                    let y = cross(start, end, edge[1].point);
                    let event = if x != y {
                        Rational::crossing(x, y)
                    } else {
                        Rational::new(parameter(edge, hit.point) as u128, length_u)
                    };
                    push(&mut events, event, 32, cx)?;
                }
                SegmentIntersection::Overlap(line) => {
                    push(
                        &mut events,
                        Rational::new(parameter(edge, line.start) as u128, length_u),
                        32,
                        cx,
                    )?;
                    push(
                        &mut events,
                        Rational::new(parameter(edge, line.end) as u128, length_u),
                        32,
                        cx,
                    )?;
                }
            }
        }
    }
    events.sort_unstable();
    events.dedup();
    let same = edge_source.is_some() && edge_source == cap_source;
    for pair in events.windows(2) {
        work(cx, 0)?;
        let &[lo, hi] = pair else {
            return Err(Failure::Invalid("drawing_interval"));
        };
        let (in_outer, boundary) = inside_rational(edge, lo, hi, &region.outer);
        let in_hole = !boundary
            && region.holes.iter().any(|hole| {
                let (value, on_edge) = inside_rational(edge, lo, hi, hole);
                value && !on_edge
            });
        if !in_outer || in_hole {
            continue;
        }
        // 同一部品の切断面に接する端点は深さ 0 が厳密に一致する。
        if same && lo.num == 0 && edge[0].depth == 0.0 {
            if edge[1].depth < 0.0 && -edge[1].depth * hi.to_f64() > tolerance {
                push(out, [Bound::ZERO, Bound::Rational(hi)], 96, cx)?;
            }
            continue;
        }
        if same && hi.num == hi.den && edge[1].depth == 0.0 {
            if edge[0].depth < 0.0 && -edge[0].depth * lo.complement_f64() > tolerance {
                push(out, [Bound::Rational(lo), Bound::ONE], 96, cx)?;
            }
            continue;
        }
        let (mut b_lo, mut b_hi) = (Bound::Rational(lo), Bound::Rational(hi));
        if positive(
            &mut b_lo,
            &mut b_hi,
            -edge[0].depth - tolerance,
            -edge[1].depth - tolerance,
        ) {
            push(out, [b_lo, b_hi], 96, cx)?;
        }
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zumen_base::{Budget, CancelToken, Diagnostics};
    fn vertex(x: i64, y: i64, depth: f64) -> Vertex {
        Vertex {
            point: Point::new(x, y).unwrap(),
            depth,
        }
    }
    fn triangle(vertices: [Vertex; 3]) -> Surface {
        Surface::Triangle {
            vertices,
            origins: [VertexOrigin::NONE; 3],
            source: None,
        }
    }
    fn cap(region: Region) -> Surface {
        Surface::Cap {
            region,
            source: None,
        }
    }
    fn split(surfaces: Vec<Surface>, edge: [Vertex; 2]) -> Vec<Span> {
        split_with(surfaces, edge, None, [VertexOrigin::NONE; 2], 0.01)
    }
    fn split_with(
        surfaces: Vec<Surface>,
        edge: [Vertex; 2],
        source: Option<usize>,
        origins: [VertexOrigin; 2],
        tolerance: f64,
    ) -> Vec<Span> {
        let (mut budget, mut diag, cancel) =
            (Budget::default(), Diagnostics::new(), CancelToken::new());
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        Visibility::new(surfaces, tolerance, &mut cx)
            .unwrap()
            .split(edge, source, origins, &mut cx)
            .unwrap()
            .spans
    }
    #[test]
    fn touching_a_triangle_vertex_leaves_no_hidden_interval() {
        let surface = triangle([vertex(0, 0, 0.0), vertex(3, 0, 0.0), vertex(0, 3, 0.0)]);
        let spans = split(vec![surface], [vertex(-2, 2, -1.0), vertex(2, -2, -1.0)]);
        assert_eq!(
            spans,
            [Span {
                range: [0.0, 1.0],
                hidden: false
            }]
        );
    }

    #[test]
    fn a_sloped_surface_changes_visibility_at_the_depth_crossing() {
        let surface = triangle([vertex(0, 0, -2.0), vertex(10, 0, 0.0), vertex(0, 10, -2.0)]);
        let spans = split(vec![surface], [vertex(0, 0, -1.0), vertex(10, 0, -1.0)]);
        assert_eq!(spans.len(), 2);
        assert!(!spans[0].hidden && spans[1].hidden);
        assert!((spans[1].range[0] - 0.505).abs() < 1e-12);
    }
    #[test]
    fn a_nonzero_depth_crossing_has_a_span_even_when_both_ends_round_to_one_point() {
        use zumen_geom2d::topology::Grid;
        // 許容差 0.01 mm の格子間隔は 0.0025 mm。辺は 40 格子、奥行きは長さの 1/128 で交差する。
        let coarse = Grid::new([0.; 2], 0.01).unwrap();
        let finer = Grid::new([0.; 2], 0.001).unwrap();
        for offset in [0, 400_000_000, -400_000_000] {
            for slope in [1., -1., 0.01, -0.01] {
                let tri = [
                    vertex(offset, 0, 0.),
                    vertex(offset + 40, 0, 0.),
                    vertex(offset, 40, 0.),
                ];
                let edge = [
                    vertex(offset, 0, -0.01 - slope / 128.),
                    vertex(offset + 40, 0, -0.01 + slope * 127. / 128.),
                ];
                let spans = split(vec![triangle(tri)], edge);
                let [short, rest] = spans.as_slice() else {
                    panic!("可視性が切り替わる位置が必要")
                };
                assert_eq!(short.hidden, slope > 0.);
                assert_ne!(short.hidden, rest.hidden);
                assert_eq!(short.range[0], 0.);
                assert!((short.range[1] - 1. / 128.).abs() < 1e-12);
                let [a, b] = edge.map(|v| coarse.position(v.point).unwrap());
                let end = [a[0] + (b[0] - a[0]) * short.range[1], 0.];
                // 0.78125 µm は 0 ではない。丸めの格子を変えると端点を分けられる。
                assert!((end[0] - a[0] - 0.00078125).abs() < 1e-9);
                assert_eq!(
                    coarse.snap(a).unwrap().point,
                    coarse.snap(end).unwrap().point
                );
                assert_ne!(finer.snap(a).unwrap().point, finer.snap(end).unwrap().point);
            }
        }
    }

    #[test]
    fn a_cut_cap_keeps_its_hole_and_splits_both_sides() {
        let points = |p: &[[i64; 2]]| p.iter().map(|p| Point::new(p[0], p[1]).unwrap()).collect();
        let surface = cap(Region {
            outer: points(&[[0, 0], [10, 0], [10, 10], [0, 10]]),
            holes: vec![points(&[[4, 4], [4, 6], [6, 6], [6, 4]])],
        });
        let spans = split(vec![surface], [vertex(-2, 5, -1.0), vertex(12, 5, -1.0)]);
        assert_eq!(
            spans.iter().map(|s| s.hidden).collect::<Vec<_>>(),
            [false, true, false, true, false]
        );
        assert_eq!(spans[2].range, [6.0 / 14.0, 8.0 / 14.0]);
    }
    #[test]
    fn coplanar_edges_remain_visible_and_reversing_faces_changes_nothing() {
        let t = [vertex(0, 0, -1.0), vertex(10, 0, -1.0), vertex(0, 10, -1.0)];
        let edge = [vertex(0, 0, -1.0), vertex(10, 0, -1.0)];
        assert_eq!(
            split(vec![triangle(t)], edge),
            [Span {
                range: [0.0, 1.0],
                hidden: false
            }]
        );
        let behind = edge.map(|v| Vertex { depth: -2.0, ..v });
        assert_eq!(
            split(vec![triangle(t)], behind),
            split(vec![triangle([t[2], t[1], t[0]])], behind)
        );
    }

    #[test]
    fn a_hole_one_grid_unit_wide_keeps_an_interior() {
        let points = |p: &[[i64; 2]]| p.iter().map(|p| Point::new(p[0], p[1]).unwrap()).collect();
        let surface = cap(Region {
            outer: points(&[[0, 0], [10, 0], [10, 10], [0, 10]]),
            holes: vec![points(&[[4, 4], [4, 6], [5, 6], [5, 4]])],
        });
        for edge in [
            [vertex(0, 5, -1.0), vertex(10, 5, -1.0)],
            [vertex(10, 5, -1.0), vertex(0, 5, -1.0)],
        ] {
            let spans = split(vec![surface.clone()], edge);
            assert_eq!(
                spans.iter().map(|s| s.hidden).collect::<Vec<_>>(),
                [true, false, true]
            );
            assert!((spans[1].range[1] - spans[1].range[0] - 0.1).abs() < 1e-12);
        }
    }

    #[test]
    fn rational_and_bound_ordering_is_exact_and_transitive_across_large_coordinates() {
        let big_den = (1u128 << 70) + 3;
        let big_num = (1u128 << 69) + 1;
        let a = Bound::Rational(Rational::new(big_num, big_den));
        let b = Bound::Rational(Rational::new(big_num + 1, big_den));
        // 53 bit の f64 では同じ値へ丸められる 2 つの有理数も厳密に区別する。
        assert_eq!(a.to_f64(), b.to_f64());
        assert!(a < b);
        let c = Bound::Rational(Rational::new(big_num * 3, big_den * 3));
        assert_eq!(a, c);
        assert_eq!(Bound::ZERO, Bound::Float(0.0));
        assert_eq!(Bound::ZERO, Bound::Float(-0.0));
        assert_eq!(Bound::Float(-0.0), Bound::Float(0.0));
        assert_eq!(Bound::ONE, Bound::Float(1.0));
        assert!(Bound::Float(f64::from_bits(1)) > Bound::ZERO);
        assert!(Bound::Float(f64::from_bits(1)) < Bound::Rational(Rational::new(1, 1u128 << 80)));
        assert!(Bound::Float(-f64::NAN) < Bound::ZERO);
        assert!(Bound::ONE < Bound::Float(f64::NAN));
        let samples = [
            Bound::Float(-f64::NAN),
            Bound::Float(-1.0),
            Bound::ZERO,
            Bound::Float(-0.0),
            Bound::Float(0.0),
            Bound::Float(f64::from_bits(1)),
            Bound::Rational(Rational::new(1, 1u128 << 80)),
            Bound::Rational(Rational::new(1, 3)),
            Bound::Float(1.0 / 3.0),
            a,
            b,
            Bound::ONE,
            Bound::Float(1.0),
            Bound::Float(2.0),
            Bound::Float(f64::NAN),
        ];
        for x in samples {
            for y in samples {
                assert_eq!(x.cmp(&y), y.cmp(&x).reverse());
                for z in samples {
                    if x <= y && y <= z {
                        assert!(x <= z);
                    }
                }
            }
        }
    }

    #[test]
    fn shared_vertex_between_same_part_edge_and_triangle_leaves_no_spurious_visible_stub() {
        for origin in [VertexOrigin::mesh(7), VertexOrigin::clip(7, 9, true)] {
            for offset in [0, 400_000_000, -400_000_000] {
                for tolerance in [0.01, 0.001, 0.00001] {
                    for slope in [0.5, 5.0, 20.0] {
                        let tri = Surface::Triangle {
                            vertices: [
                                vertex(offset, 0, -200.0),
                                vertex(offset + 200, 0, -200.0 + slope),
                                vertex(offset, 200, -200.0 + slope),
                            ],
                            origins: [origin, VertexOrigin::mesh(8), VertexOrigin::mesh(9)],
                            source: Some(3),
                        };
                        let forward = [
                            vertex(offset, 0, -200.0),
                            vertex(offset + 200, 0, -200.0 - slope),
                        ];
                        let spans = split_with(
                            vec![tri.clone()],
                            forward,
                            Some(3),
                            [origin, VertexOrigin::mesh(10)],
                            tolerance,
                        );
                        assert_eq!(
                            spans,
                            [Span {
                                range: [0.0, 1.0],
                                hidden: true
                            }]
                        );
                        let backward = [forward[1], forward[0]];
                        let rev = split_with(
                            vec![tri.clone()],
                            backward,
                            Some(3),
                            [VertexOrigin::mesh(10), origin],
                            tolerance,
                        );
                        assert_eq!(
                            rev,
                            [Span {
                                range: [0.0, 1.0],
                                hidden: true
                            }]
                        );
                        // 異なる部品で同じ 2D 頂点に触れ、真の奥行き差が許容差をまたぐ場合は短い区間を消さない。
                        let other_part = [
                            vertex(offset, 0, -200.0 - tolerance / 2.0),
                            vertex(offset + 200, 0, -200.0 - slope),
                        ];
                        let distinct = split_with(
                            vec![tri],
                            other_part,
                            Some(4),
                            [origin, VertexOrigin::mesh(10)],
                            tolerance,
                        );
                        assert_eq!(distinct.len(), 2);
                        assert!(!distinct[0].hidden && distinct[1].hidden);
                    }
                }
            }
        }
    }

    #[test]
    fn same_part_triangle_edge_is_not_self_occluded() {
        let tri = Surface::Triangle {
            vertices: [
                vertex(0, 0, -10.0),
                vertex(100, 0, -10.0),
                vertex(0, 100, -10.0),
            ],
            origins: [
                VertexOrigin::mesh(0),
                VertexOrigin::mesh(1),
                VertexOrigin::mesh(2),
            ],
            source: Some(1),
        };
        let spans = split_with(
            vec![tri],
            [vertex(0, 0, -10.0), vertex(100, 0, -10.0)],
            Some(1),
            [VertexOrigin::mesh(0), VertexOrigin::mesh(1)],
            0.01,
        );
        assert_eq!(
            spans,
            [Span {
                range: [0.0, 1.0],
                hidden: false
            }]
        );
    }

    #[test]
    fn same_part_sloped_edge_from_cut_plane_under_cap_leaves_no_spurious_stub() {
        let points = |p: &[[i64; 2]]| p.iter().map(|p| Point::new(p[0], p[1]).unwrap()).collect();
        let region = Region {
            outer: points(&[[0, 0], [100, 0], [100, 100], [0, 100]]),
            holes: vec![],
        };
        let cap = Surface::Cap {
            region,
            source: Some(5),
        };
        let sloped = [vertex(0, 50, 0.0), vertex(100, 50, -50.0)];
        assert_eq!(
            split_with(
                vec![cap.clone()],
                sloped,
                Some(5),
                [VertexOrigin::NONE; 2],
                0.01
            ),
            [Span {
                range: [0.0, 1.0],
                hidden: true
            }]
        );
        assert_eq!(
            split_with(
                vec![cap.clone()],
                [sloped[1], sloped[0]],
                Some(5),
                [VertexOrigin::NONE; 2],
                0.01,
            ),
            [Span {
                range: [0.0, 1.0],
                hidden: true
            }]
        );
        // 切断面そのものの上にある水平辺は隠さない。
        assert_eq!(
            split_with(
                vec![cap],
                [vertex(0, 50, 0.0), vertex(100, 50, 0.0)],
                Some(5),
                [VertexOrigin::NONE; 2],
                0.01,
            ),
            [Span {
                range: [0.0, 1.0],
                hidden: false
            }]
        );
    }

    #[test]
    fn cap_and_triangle_sharing_diagonal_boundary_merge_without_rounding_gap() {
        let points = |p: &[[i64; 2]]| p.iter().map(|p| Point::new(p[0], p[1]).unwrap()).collect();
        for offset in [0, 400_000_000, -400_000_000] {
            // 境界線 (offset, 0)-(offset+3, 7) を y = 2 で横切る交点は x = offset + 6/7（格子に乗らない）。
            let cap = Surface::Cap {
                region: Region {
                    outer: points(&[
                        [offset, 0],
                        [offset + 3, 7],
                        [offset - 10, 7],
                        [offset - 10, 0],
                    ]),
                    holes: vec![],
                },
                source: Some(1),
            };
            let tri = Surface::Triangle {
                vertices: [
                    vertex(offset, 0, 0.0),
                    vertex(offset + 3, 7, 0.0),
                    vertex(offset + 10, 0, -1.0),
                ],
                origins: [VertexOrigin::NONE; 3],
                source: Some(1),
            };
            let edge = [vertex(offset - 5, 2, -5.0), vertex(offset + 5, 2, -5.0)];
            assert_eq!(
                split_with(vec![cap, tri], edge, Some(2), [VertexOrigin::NONE; 2], 0.01),
                [Span {
                    range: [0.0, 1.0],
                    hidden: true
                }]
            );
        }
    }
}
