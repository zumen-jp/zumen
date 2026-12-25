//! 2D の幾何（L3、決定 0018）。曲線を弦の誤差で折れ線にし、線種の列を線と間に展開する（決定 0172）。
//! [`topology`] は、許容差より細かい整数格子で線分・円・円弧の交点と、トリム・延長を求める。
//!
//! 点は `[x, y]`、角度は度で反時計回り（線形の区間の [`along`] はラジアン）。三角関数は、どの環境でも同じ値になる `libm` で求める（決定 0007）。
//! 1 つの曲線で作る点の数は [`MAX_STEPS`]（スプラインは、それとノットの区間の数）で抑える。使う側は、作った点を
//! 予算の `segments` で数える。膨らみを持つ折れ線は区間ごとに抑えるので、[`polyline_points`] で作る前に数える。
//! 作る点の数に比例しない手間（クロソイドの原点からの刻みと、スプラインの点の計算）は、[`clothoid_work`] と
//! [`try_spline_with_work`] で、計算する前に予算の `work` に数える。
//!
//! # 安定性と互換方針
//!
//! この crate は `zumen`・`zumen-cli` の内部実装の依存として公開している。
//! 直接依存する Rust API は安定化の対象外であり、マイナーバージョン間で互換性なく変更することがある。
//! Rust からは `zumen`（プラグインは `zumen-sdk`・`zumen-abi`）を使う。

use std::f64::consts::PI;

pub mod measure;
pub mod topology;

/// 1 つの曲線で作る区間の数の上限
pub const MAX_STEPS: usize = 1 << 16;

/// 折れ線にするスプラインの次数の上限。点を 1 つ求める手間は次数の 2 乗に比例するので、超えたものは
/// 折れ線にしない（#756）
pub const MAX_DEGREE: u32 = 32;

/// 点
pub type Xy = [f64; 2];

fn radians(degrees: f64) -> f64 {
    degrees * (PI / 180.0)
}

fn distance(a: Xy, b: Xy) -> f64 {
    libm::hypot(b[0] - a[0], b[1] - a[1])
}

/// 円弧の始まりと終わりの角度（度）から、たどる角度（度）を求める。反時計回りなら正。始まりと終わりが
/// 同じ向きか、差が 360 以上なら、一周とする
pub fn sweep(start: f64, end: f64, counterclockwise: bool) -> f64 {
    if !(start.is_finite() && end.is_finite()) {
        return 0.0;
    }
    if (end - start).abs() >= 360.0 {
        return if counterclockwise { 360.0 } else { -360.0 };
    }
    let turn = if counterclockwise {
        (end - start).rem_euclid(360.0)
    } else {
        (start - end).rem_euclid(360.0)
    };
    let turn = if turn == 0.0 { 360.0 } else { turn };
    if counterclockwise { turn } else { -turn }
}

/// 半径 `radius` の円を、弦の誤差 `tolerance` 以下で `sweep` ラジアンだけたどる区間の数
fn arc_steps(radius: f64, sweep: f64, tolerance: f64) -> usize {
    let sweep = sweep.abs();
    if !(radius.is_finite() && sweep.is_finite() && radius > 0.0 && sweep > 0.0) {
        return 1;
    }
    // 弦の誤差は r(1 − cos(δ/2))。誤差が半径以上なら、4 分の 1 周ずつにする
    let step = if tolerance.is_finite() && tolerance > 0.0 && tolerance < radius {
        2.0 * libm::acos(1.0 - tolerance / radius)
    } else {
        PI / 2.0
    };
    let step = step.clamp(f64::MIN_POSITIVE, PI / 2.0);
    let steps = libm::ceil(sweep / step);
    if steps.is_finite() && steps >= 1.0 {
        // 上限の内側に収めてから、整数にする
        (steps.min(MAX_STEPS as f64)) as usize
    } else {
        MAX_STEPS
    }
}

/// 円弧を折れ線にし、始点から終点までの点を `out` に足す。`start` と `sweep` は度
pub fn arc(center: Xy, radius: f64, start: f64, sweep: f64, tolerance: f64, out: &mut Vec<Xy>) {
    let steps = arc_steps(radius, radians(sweep), tolerance);
    let a0 = radians(start);
    let da = radians(sweep) / steps as f64;
    out.reserve(steps + 1);
    for i in 0..=steps {
        let a = a0 + da * i as f64;
        out.push([
            center[0] + radius * libm::cos(a),
            center[1] + radius * libm::sin(a),
        ]);
    }
}

/// 楕円弧を折れ線にし、点を `out` に足す。`major` は長軸の端の点、`ratio` は短軸の長軸に対する比。
/// `start` と `sweep` は、楕円を円に引き延ばしたときの角度（度）
pub fn ellipse(
    center: Xy,
    major: Xy,
    ratio: f64,
    start: f64,
    sweep: f64,
    tolerance: f64,
    out: &mut Vec<Xy>,
) {
    let u = [major[0] - center[0], major[1] - center[1]];
    let v = [-u[1] * ratio, u[0] * ratio];
    let a = libm::hypot(u[0], u[1]);
    let b = a * ratio.abs();
    // いちばん曲がる所の曲率半径 b²/a で区間を決める
    let radius = if a > 0.0 { b * b / a } else { 0.0 };
    let steps = arc_steps(radius, radians(sweep), tolerance);
    let t0 = radians(start);
    let dt = radians(sweep) / steps as f64;
    out.reserve(steps + 1);
    for i in 0..=steps {
        let t = t0 + dt * i as f64;
        let (c, s) = (libm::cos(t), libm::sin(t));
        out.push([
            center[0] + u[0] * c + v[0] * s,
            center[1] + u[1] * c + v[1] * s,
        ]);
    }
}

/// 膨らみ `bulge`（中心角の 1/4 の正接、正なら反時計回り）で結んだ `from` から `to` までを折れ線にし、
/// `from` の次から `to` までの点を `out` に足す
pub fn bulge(from: Xy, to: Xy, bulge: f64, tolerance: f64, out: &mut Vec<Xy>) {
    let Some((chord, angle, radius)) = bulge_arc(from, to, bulge) else {
        out.push(to);
        return;
    };
    let half = angle / 2.0;
    // 中心は、弦の中点から左の法線の向きへ (d/2)/tan(θ/2)
    let h = chord / 2.0 / libm::tan(half);
    let [dx, dy] = [(to[0] - from[0]) / chord, (to[1] - from[1]) / chord];
    let center = [
        (from[0] + to[0]) / 2.0 - dy * h,
        (from[1] + to[1]) / 2.0 + dx * h,
    ];
    let start = libm::atan2(from[1] - center[1], from[0] - center[0]);
    let steps = arc_steps(radius, angle, tolerance);
    let da = angle / steps as f64;
    out.reserve(steps);
    for i in 1..steps {
        let a = start + da * i as f64;
        out.push([
            center[0] + radius * libm::cos(a),
            center[1] + radius * libm::sin(a),
        ]);
    }
    out.push(to);
}

/// 膨らみ `bulge` で `from` から `to` まで結ぶ円弧の、弦の長さ・中心角（ラジアン）・半径。弦で結ぶなら `None`
fn bulge_arc(from: Xy, to: Xy, bulge: f64) -> Option<(f64, f64, f64)> {
    let chord = distance(from, to);
    if bulge == 0.0 || !bulge.is_finite() || chord == 0.0 || !chord.is_finite() {
        return None;
    }
    let angle = 4.0 * libm::atan(bulge);
    let radius = (chord / 2.0 / libm::sin(angle / 2.0)).abs();
    Some((chord, angle, radius))
}

/// [`bulge`] が `out` に足す点の数
fn bulge_points(from: Xy, to: Xy, bulge: f64, tolerance: f64) -> u64 {
    match bulge_arc(from, to, bulge) {
        Some((_, angle, radius)) => arc_steps(radius, angle, tolerance) as u64,
        None => 1,
    }
}

/// [`polyline`] が作る点の数。膨らみのある区間ごとに [`MAX_STEPS`] 区間まで点を作り、1 つの折れ線の点の数は
/// 頂点の数に比例して増えるので、使う側が、作る前に予算の `segments` で数える（#756）
pub fn polyline_points(vertices: &[(Xy, f64)], closed: bool, tolerance: f64) -> u64 {
    let Some(&(first, _)) = vertices.first() else {
        return 0;
    };
    let mut count: u64 = 1;
    for pair in vertices.windows(2) {
        if let [(from, b), (to, _)] = pair {
            count = count.saturating_add(bulge_points(*from, *to, *b, tolerance));
        }
    }
    if closed
        && vertices.len() > 1
        && let Some(&(last, b)) = vertices.last()
    {
        count = count.saturating_add(bulge_points(last, first, b, tolerance));
    }
    count
}

/// 膨らみを持つ頂点の列を折れ線にする。`closed` なら終点から始点へも結び、始点を最後に繰り返す
pub fn polyline(vertices: &[(Xy, f64)], closed: bool, tolerance: f64) -> Vec<Xy> {
    let mut out = Vec::with_capacity(vertices.len() + usize::from(closed));
    let Some(&(first, _)) = vertices.first() else {
        return out;
    };
    out.push(first);
    for pair in vertices.windows(2) {
        if let [(from, b), (to, _)] = pair {
            bulge(*from, *to, *b, tolerance, &mut out);
        }
    }
    if closed
        && vertices.len() > 1
        && let Some(&(last, b)) = vertices.last()
    {
        bulge(last, first, b, tolerance, &mut out);
    }
    out
}

/// `t` を含むノットの区間 [k_s, k_{s+1}) の番号 s を、制御点 `n` 個の定義域の中で探す。ノットは減らないので、
/// `t` 以下のノットは前にまとまる。先頭から順に探すと、点ごとに制御点の数だけ手間がかかるので、二分探索で
/// 探す（#756）
fn span_of(degree: usize, knots: &[f64], n: usize, t: f64) -> Option<usize> {
    Some(degree + knots.get(degree + 1..n)?.partition_point(|k| *k <= t))
}

/// 有理か非有理の B スプラインの、パラメーター `t` の点。de Boor の方法で求める
fn de_boor(degree: usize, knots: &[f64], control: &[[f64; 3]], t: f64) -> Option<Xy> {
    let span = span_of(degree, knots, control.len(), t)?;
    let mut d: Vec<[f64; 3]> = (0..=degree)
        .map(|j| control.get(j + span - degree).copied())
        .collect::<Option<_>>()?;
    for r in 1..=degree {
        for j in (r..=degree).rev() {
            let i = j + span - degree;
            let left = *knots.get(i)?;
            let right = *knots.get(i + degree + 1 - r)?;
            let alpha = if right > left {
                (t - left) / (right - left)
            } else {
                0.0
            };
            let (prev, cur) = (*d.get(j - 1)?, *d.get(j)?);
            *d.get_mut(j)? = [
                (1.0 - alpha) * prev[0] + alpha * cur[0],
                (1.0 - alpha) * prev[1] + alpha * cur[1],
                (1.0 - alpha) * prev[2] + alpha * cur[2],
            ];
        }
    }
    let [x, y, w] = *d.get(degree)?;
    (w != 0.0 && w.is_finite()).then_some([x / w, y / w])
}

/// 点 `p` と、`a` から `b` への線分の距離
fn deviation(p: Xy, a: Xy, b: Xy) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = libm::hypot(dx, dy);
    if length == 0.0 {
        return distance(p, a);
    }
    ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / length
}

/// 制御点とノットで決まるスプラインを折れ線にする。定義が合わないか、次数が [`MAX_DEGREE`] を超えれば `None`。
/// 点を求める手間を予算に数えるなら、[`try_spline_with_work`] を使う
pub fn spline(
    degree: u32,
    knots: &[f64],
    control: &[Xy],
    weights: &[f64],
    tolerance: f64,
) -> Option<Vec<Xy>> {
    spline_with_work(degree, knots, control, weights, tolerance).0
}

/// [`spline`] と同じく折れ線にし、準備と座標の評価に使った作業量も返す。
/// 作業量の測定に使う。予算で中断する場合は [`try_spline_with_work`] を使う。
/// 折れ線にできなくても、それまでの作業量を返す。
pub fn spline_with_work(
    degree: u32,
    knots: &[f64],
    control: &[Xy],
    weights: &[f64],
    tolerance: f64,
) -> (Option<Vec<Xy>>, u64) {
    let mut work = 0_u64;
    let out = flatten_spline(degree, knots, control, weights, tolerance, &mut |amount| {
        work = work.saturating_add(amount);
        Some(())
    });
    (out, work)
}

/// [`spline`] と同じく折れ線にし、準備と座標の評価の前に `check` で作業量を数える。
/// `check` が失敗したら直ちに中断し、部分的な折れ線を返さない。
/// 定義が合わない場合の `Ok(None)` と、予算などによる `Err` を区別する。
pub fn try_spline_with_work<E>(
    degree: u32,
    knots: &[f64],
    control: &[Xy],
    weights: &[f64],
    tolerance: f64,
    mut check: impl FnMut(u64) -> Result<(), E>,
) -> Result<Option<Vec<Xy>>, E> {
    let mut error = None;
    let out = flatten_spline(
        degree,
        knots,
        control,
        weights,
        tolerance,
        &mut |amount| match check(amount) {
            Ok(()) => Some(()),
            Err(found) => {
                error = Some(found);
                None
            }
        },
    );
    match error {
        Some(error) => Err(error),
        None => Ok(out),
    }
}

fn flatten_spline(
    degree: u32,
    knots: &[f64],
    control: &[Xy],
    weights: &[f64],
    tolerance: f64,
    check: &mut impl FnMut(u64) -> Option<()>,
) -> Option<Vec<Xy>> {
    if degree > MAX_DEGREE {
        return None;
    }
    let degree = usize::try_from(degree).ok()?;
    let n = control.len();
    check(
        (knots.len() as u64)
            .saturating_mul(2)
            .saturating_add((n as u64).saturating_mul(2)),
    )?;
    if degree == 0
        || n <= degree
        || Some(knots.len()) != n.checked_add(degree + 1)
        || !(weights.is_empty() || weights.len() == n)
        || knots
            .windows(2)
            .any(|w| matches!(w, [a, b] if a.partial_cmp(b).is_none_or(|o| o.is_gt())))
        || knots.iter().any(|k| !k.is_finite())
    {
        return None;
    }
    let homogeneous: Vec<[f64; 3]> = control
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let w = weights.get(i).copied().unwrap_or(1.0);
            [p[0] * w, p[1] * w, w]
        })
        .collect();
    let (lo, hi) = (*knots.get(degree)?, *knots.get(n)?);
    if lo.partial_cmp(&hi) != Some(std::cmp::Ordering::Less) {
        return None;
    }
    let depth = u64::from(usize::BITS - n.leading_zeros());
    let each = ((degree + 1) as u64).pow(2) * 16 + depth + 16;
    let mut eval = |t: f64| {
        check(each)?;
        de_boor(degree, knots, &homogeneous, t.min(hi))
    };
    let mut out = vec![eval(lo)?];
    // ノットの区間ごとに、中点の弦からのずれが許容差に入るまで 2 つに分ける
    let mut stack: Vec<(f64, f64, Xy, Xy, u32)> = Vec::new();
    for span in degree..n {
        let (a, b) = (*knots.get(span)?, *knots.get(span + 1)?);
        let (a, b) = (a.max(lo), b.min(hi));
        if a.partial_cmp(&b) != Some(std::cmp::Ordering::Less) {
            continue;
        }
        stack.push((a, b, eval(a)?, eval(b)?, 0));
        while let Some((t0, t1, p0, p1, depth)) = stack.pop() {
            let mid = (t0 + t1) / 2.0;
            let pm = eval(mid)?;
            let q1 = eval((t0 + mid) / 2.0)?;
            let q3 = eval((mid + t1) / 2.0)?;
            let flat = deviation(pm, p0, p1) <= tolerance
                && deviation(q1, p0, p1) <= tolerance
                && deviation(q3, p0, p1) <= tolerance;
            if (flat && depth >= 1) || depth >= 16 || out.len() >= MAX_STEPS {
                out.push(p1);
            } else {
                // 後に積んだものから取り出すので、後ろの半分を先に積む
                stack.push((mid, t1, pm, p1, depth + 1));
                stack.push((t0, mid, p0, pm, depth + 1));
            }
        }
    }
    Some(out)
}

/// クロソイドの、原点からの長さ `s` での接線の向き（ラジアン）
fn clothoid_angle(angle: f64, a2: f64, turn: f64, s: f64) -> f64 {
    angle + turn * s * s / (2.0 * a2)
}

/// クロソイドの `s0` から `s1` までの変位を、Simpson の公式で求める
fn clothoid_step(angle: f64, a2: f64, turn: f64, s0: f64, s1: f64) -> Xy {
    const PARTS: usize = 8;
    let h = (s1 - s0) / PARTS as f64;
    let (mut x, mut y) = (0.0, 0.0);
    for i in 0..=PARTS {
        let w = match i {
            0 | PARTS => 1.0,
            i if i % 2 == 1 => 4.0,
            _ => 2.0,
        };
        let phi = clothoid_angle(angle, a2, turn, s0 + h * i as f64);
        x += w * libm::cos(phi);
        y += w * libm::sin(phi);
    }
    [x * h / 3.0, y * h / 3.0]
}

/// クロソイドを折れ線にするときの、原点から区間の初めまでを積む刻みの数と、区間の刻みの数。値が使えなければ
/// `None`
fn clothoid_steps(parameter: f64, start: f64, end: f64, tolerance: f64) -> Option<(usize, usize)> {
    let a2 = parameter * parameter;
    if !(a2 > 0.0 && a2.is_finite() && start.is_finite() && end.is_finite()) {
        return None;
    }
    // 弦の誤差は h²κ/8。いちばん曲がる所の曲率 κ = |s|/A² で刻みを決める
    let curvature = start.abs().max(end.abs()) / a2;
    let step = if curvature > 0.0 && tolerance > 0.0 {
        libm::sqrt(8.0 * tolerance / curvature)
    } else {
        (end - start).abs()
    };
    let steps = libm::ceil((end - start).abs() / step.max(f64::MIN_POSITIVE));
    let steps = if steps.is_finite() {
        steps.clamp(1.0, MAX_STEPS as f64) as usize
    } else {
        MAX_STEPS
    };
    // 原点から始まりまでを、同じ刻みで積み上げる
    let lead = libm::ceil(start.abs() / step.max(f64::MIN_POSITIVE));
    let lead = if lead.is_finite() {
        lead.clamp(1.0, MAX_STEPS as f64) as usize
    } else {
        MAX_STEPS
    };
    Some((lead, steps))
}

/// [`clothoid`] を 1 回呼ぶ作業量。各評価の三角関数と積和を含めて数える。作る点の数と別に、原点から区間の初めまでを
/// [`MAX_STEPS`] 回まで刻んで積むので、使う側が、呼ぶ前に予算の作業に数える（#753）
pub fn clothoid_work(parameter: f64, start: f64, end: f64, tolerance: f64) -> u64 {
    match clothoid_steps(parameter, start, end, tolerance) {
        Some((lead, steps)) => (lead as u64 + steps as u64) * 9 * 64 + 1,
        None => 1,
    }
}

/// [`clothoid`] が作る点の数。作業量とは別に、点数と確保するバイト数の予算に使う。
/// 定義が合わない場合は 0。
pub fn clothoid_point_count(parameter: f64, start: f64, end: f64, tolerance: f64) -> u64 {
    clothoid_steps(parameter, start, end, tolerance).map_or(0, |(_, steps)| steps as u64 + 1)
}

/// クロソイドを折れ線にする。`angle` は原点での接線の向き（度）、`parameter` は A、`start` と `end` は
/// 原点からの長さ
pub fn clothoid(
    origin: Xy,
    parameter: f64,
    angle: f64,
    counterclockwise: bool,
    start: f64,
    end: f64,
    tolerance: f64,
) -> Vec<Xy> {
    let a2 = parameter * parameter;
    let angle = radians(angle);
    let turn = if counterclockwise { 1.0 } else { -1.0 };
    let Some((lead, steps)) = clothoid_steps(parameter, start, end, tolerance) else {
        return Vec::new();
    };
    let mut point = origin;
    for i in 0..lead {
        let s0 = start * i as f64 / lead as f64;
        let s1 = start * (i + 1) as f64 / lead as f64;
        let [dx, dy] = clothoid_step(angle, a2, turn, s0, s1);
        point = [point[0] + dx, point[1] + dy];
    }
    let mut out = Vec::with_capacity(steps + 1);
    out.push(point);
    let ds = (end - start) / steps as f64;
    for i in 0..steps {
        let s0 = start + ds * i as f64;
        let [dx, dy] = clothoid_step(angle, a2, turn, s0, s0 + ds);
        point = [point[0] + dx, point[1] + dy];
        out.push(point);
    }
    out
}

/// 原点の形のクロソイド（決定 0123）。向きと曲率の正の向きは [`along`] と同じ
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClothoidOrigin {
    /// 原点（曲率が 0 の所）
    pub origin: Xy,
    /// パラメーター A
    pub parameter: f64,
    /// 原点での接線の向き（ラジアン）
    pub angle: f64,
    /// 原点から進むにつれ、正の向きへ曲がる
    pub positive: bool,
    /// 区間の初めの、原点からの長さ（符号つき）
    pub start: f64,
    /// 区間の終わりの、原点からの長さ（符号つき）
    pub end: f64,
}

/// 原点から区間の初め（原点からの長さ `t1`）までを積む刻みの数。[`MAX_STEPS`] で抑える
fn origin_parts(t1: f64, a2: f64) -> usize {
    let parts = libm::ceil(t1.abs() / (libm::sqrt(a2) / 4.0)).clamp(1.0, MAX_STEPS as f64);
    if parts.is_finite() { parts as usize } else { 1 }
}

/// [`clothoid_origin`] を 1 回呼ぶ手間（向きの式を求める回数の上限）。使う側が、呼ぶ前に予算の作業に数える（#727）
pub fn clothoid_origin_work(curvatures: [f64; 2], length: f64) -> u64 {
    let [k1, k2] = curvatures;
    let change = k2 - k1;
    if !(change.is_finite() && change != 0.0 && length.is_finite() && length > 0.0) {
        return 1;
    }
    let a2 = length / change.abs();
    let t1 = change.signum() * k1 * a2;
    // 刻みごとに、シンプソンの公式で 9 回
    origin_parts(t1, a2) as u64 * 9 + 1
}

/// 線形のクロソイドの区間（決定 0230）を、原点の形（決定 0123）に直す。区間は [`along`] と同じく、初めの点・
/// 初めの向き・初めと終わりの曲率・長さで決める。曲率が変わらないか、値が使えなければ `None`
pub fn clothoid_origin(
    start: Xy,
    direction: f64,
    curvatures: [f64; 2],
    length: f64,
) -> Option<ClothoidOrigin> {
    let [k1, k2] = curvatures;
    let change = k2 - k1;
    if !(change.is_finite() && change != 0.0 && length.is_finite() && length > 0.0) {
        return None;
    }
    // 曲率は、原点からの長さ t で turn·t/A²
    let turn = change.signum();
    let a2 = length / change.abs();
    let t1 = turn * k1 * a2;
    let angle = direction - turn * t1 * t1 / (2.0 * a2);
    // 原点から区間の初めまでの変位を、刻んで積む
    let parts = origin_parts(t1, a2);
    let (mut x, mut y) = (0.0, 0.0);
    for i in 0..parts {
        let s0 = t1 * i as f64 / parts as f64;
        let s1 = t1 * (i + 1) as f64 / parts as f64;
        let [dx, dy] = clothoid_step(angle, a2, turn, s0, s1);
        x += dx;
        y += dy;
    }
    let origin = [start[0] - x, start[1] - y];
    (origin[0].is_finite() && origin[1].is_finite() && angle.is_finite()).then_some(
        ClothoidOrigin {
            origin,
            parameter: libm::sqrt(a2),
            angle,
            positive: turn > 0.0,
            start: t1,
            end: t1 + length,
        },
    )
}

/// 緩和曲線の曲率の変わり方（決定 0230）。区間の初めからの長さの割合 t（0〜1）で、初めの曲率から終わりの
/// 曲率へ、`t` の関数の割合だけ移る
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ramp {
    /// クロソイド。割合は t
    Clothoid,
    /// ブロス曲線。割合は 3t² − 2t³
    Bloss,
    /// コサイン曲線（コサイン逓減曲線）。割合は (1 − cos πt) / 2
    Cosine,
    /// サイン半波長逓減曲線。割合は t − sin 2πt / 2π
    SineHalfWave,
    /// ヘルマート曲線。割合は、t が 1/2 までは 2t²、その後は 1 − 2(1 − t)²
    Helmert,
    /// ウィーン曲線（Wiener Bogen）の 7 次の式。割合は 35t⁴ − 84t⁵ + 70t⁶ − 20t⁷。重心の高さとカントによる項は
    /// 持たない
    Viennese,
    /// 3 次放物線。初めの接線を x 軸として y = x³ / 6RX（X は終わりの点の x）と書く曲線で、曲率は t の式で
    /// 書けないので、[`along`] が別に解く。直線の側の端の曲率は 0 にする
    CubicParabola,
}

impl Ramp {
    /// 割合を 0 から t まで積んだ値。t = 1 で、どれも 1/2 になる
    fn integral(self, t: f64) -> f64 {
        match self {
            Ramp::Clothoid => t * t / 2.0,
            Ramp::Bloss => t * t * t - t * t * t * t / 2.0,
            Ramp::Cosine => (t - libm::sin(PI * t) / PI) / 2.0,
            Ramp::SineHalfWave => t * t / 2.0 + (libm::cos(2.0 * PI * t) - 1.0) / (4.0 * PI * PI),
            Ramp::Helmert if t <= 0.5 => 2.0 * t * t * t / 3.0,
            Ramp::Helmert => t - 0.5 + 2.0 * (1.0 - t) * (1.0 - t) * (1.0 - t) / 3.0,
            Ramp::Viennese => {
                let t4 = t * t * t * t;
                t4 * t * (7.0 - 14.0 * t + 10.0 * t * t - 2.5 * t * t * t)
            }
            // along が別に解くので使わない。近い値として、クロソイドと同じにする
            Ramp::CubicParabola => t * t / 2.0,
        }
    }
}

/// 線形の区間（決定 0230）の、初めから長さ `s` の点と接線の向き。区間は、初めの点・初めの向き・長さ
/// `length`・初めと終わりの曲率で決める。`ramp` がなければ曲率は一定（直線と円弧）で、あれば緩和曲線とする。
///
/// 向きはラジアンで、点の 1 つ目の成分の軸から 2 つ目の成分の軸へ回る向きを正とする。曲率も、その向きへ
/// 曲がるものを正とする。地図の点（northing・easting）を渡せば、向きは北から時計回りの方向角になる。
/// 緩和曲線の点は、向きの式をシンプソンの公式で積んで求める。3 次放物線は、曲線の長さが `length` になる X を
/// 求めてから、長さ `s` の所の x を求める
pub fn along(
    start: Xy,
    direction: f64,
    curvatures: [f64; 2],
    length: f64,
    ramp: Option<Ramp>,
    s: f64,
) -> (Xy, f64) {
    let [k1, k2] = curvatures;
    let Some(ramp) = ramp.filter(|_| length > 0.0 && k1 != k2) else {
        let angle = direction + k1 * s;
        let point = if k1 == 0.0 {
            [
                start[0] + s * libm::cos(direction),
                start[1] + s * libm::sin(direction),
            ]
        } else {
            [
                start[0] + (libm::sin(angle) - libm::sin(direction)) / k1,
                start[1] - (libm::cos(angle) - libm::cos(direction)) / k1,
            ]
        };
        return (point, angle);
    };
    if ramp == Ramp::CubicParabola {
        return cubic_parabola(start, direction, curvatures, length, s);
    }
    let angle = |u: f64| direction + k1 * u + (k2 - k1) * length * ramp.integral(u / length);
    let steps = along_steps([k1, k2], s);
    let h = s / steps as f64;
    let (mut x, mut y) = (0.0, 0.0);
    for i in 0..=steps {
        let w = match i {
            0 => 1.0,
            i if i == steps => 1.0,
            i if i % 2 == 1 => 4.0,
            _ => 2.0,
        };
        let phi = angle(h * i as f64);
        x += w * libm::cos(phi);
        y += w * libm::sin(phi);
    }
    ([start[0] + x * h / 3.0, start[1] + y * h / 3.0], angle(s))
}

/// 緩和曲線の、長さ `s` までを積む刻みの数。1 つの刻みで向きが変わる量を 0.01 ラジアンより小さくする。刻みの
/// 数は偶数にし、[`MAX_STEPS`] で抑える
fn along_steps([k1, k2]: [f64; 2], s: f64) -> usize {
    let turn = s.abs() * k1.abs().max(k2.abs());
    let steps = libm::ceil(turn / 0.01).max(32.0);
    if steps.is_finite() {
        (steps as usize).min(MAX_STEPS) & !1
    } else {
        MAX_STEPS
    }
}

/// [`along`] を 1 回呼ぶ手間（向きの式か、3 次放物線の積む式を求める回数の上限）。使う側が、呼ぶ前に予算の
/// 作業に数える（#727）。直線と円弧は 1、緩和曲線は刻みの数 + 2（積む点と終わりの向き。[`MAX_STEPS`] + 2 まで）、
/// 3 次放物線は反復の上限（終わりの X に 64 回で 1 回に 65 回、点ごとに 64 回を 2 点までで 1 回に 66 回）
pub fn along_work(curvatures: [f64; 2], length: f64, ramp: Option<Ramp>, s: f64) -> u64 {
    let [k1, k2] = curvatures;
    let Some(ramp) = ramp.filter(|_| length > 0.0 && k1 != k2) else {
        return 1;
    };
    if ramp == Ramp::CubicParabola {
        return if (k1 == 0.0) != (k2 == 0.0) {
            64 * 65 + 2 * 64 * 66 + 2
        } else {
            1
        };
    }
    along_steps([k1, k2], s) as u64 + 2
}

/// シンプソンの公式で、`f` を 0 から `end` まで積む。刻みの数は 64
fn simpson(end: f64, f: impl Fn(f64) -> f64) -> f64 {
    const STEPS: usize = 64;
    let h = end / STEPS as f64;
    let mut sum = 0.0;
    for i in 0..=STEPS {
        let w = match i {
            0 | STEPS => 1.0,
            i if i % 2 == 1 => 4.0,
            _ => 2.0,
        };
        sum += w * f(h * i as f64);
    }
    sum * h / 3.0
}

/// 3 次放物線の点と向き。直線の側から曲がる向き（初めの曲率が 0）を基本の形とし、逆の向きは、基本の形を
/// 終わりからたどる。両端の曲率が 0 でなければ、曲率を一定とする
fn cubic_parabola(start: Xy, direction: f64, [k1, k2]: [f64; 2], length: f64, s: f64) -> (Xy, f64) {
    let (k, reverse) = match (k1 == 0.0, k2 == 0.0) {
        (true, false) => (k2, false),
        // 逆にたどると、曲がる向きの符号も変わる
        (false, true) => (-k1, true),
        _ => return along(start, direction, [k1, k1], length, None, s),
    };
    // 基本の形の x を、曲線の長さ length の終わりの X と、長さ σ の所の x に解く。傾きは x² k / 2X
    let slope = |x: f64, end: f64| x * x * k / (2.0 * end);
    let arc = |x: f64, end: f64| simpson(x, |u| libm::hypot(1.0, slope(u, end)));
    let mut end = length;
    for _ in 0..64 {
        let next = end * length / arc(end, end);
        if !next.is_finite() || next <= 0.0 {
            break;
        }
        let done = (next - end).abs() <= 1e-13 * length;
        end = next;
        if done {
            break;
        }
    }
    let at = |sigma: f64| {
        let mut x = sigma.clamp(0.0, length).min(end);
        for _ in 0..64 {
            let step = (arc(x, end) - sigma) / libm::hypot(1.0, slope(x, end));
            x -= step;
            if step.is_nan() || step.abs() <= 1e-13 * length {
                break;
            }
        }
        let point = [x, x * x * x * k / (6.0 * end)];
        (point, libm::atan(slope(x, end)))
    };
    let rotate = |[x, y]: Xy, angle: f64| {
        let (sin, cos) = (libm::sin(angle), libm::cos(angle));
        [x * cos - y * sin, x * sin + y * cos]
    };
    let (point, angle) = if reverse {
        // 基本の形の終わりを初めの点に重ね、向きを逆にする
        let (last, last_angle) = at(length);
        let (here, here_angle) = at(length - s);
        let turn = direction - last_angle - PI;
        let offset = rotate([here[0] - last[0], here[1] - last[1]], turn);
        (offset, turn + here_angle + PI)
    } else {
        let (here, here_angle) = at(s);
        (rotate(here, direction), direction + here_angle)
    };
    ([start[0] + point[0], start[1] + point[1]], angle)
}

/// 折れ線の長さ
pub fn length(points: &[Xy]) -> f64 {
    points
        .windows(2)
        .map(|w| match w {
            [a, b] => distance(*a, *b),
            _ => 0.0,
        })
        .sum()
}

/// 線種の列の 1 周の長さ（線と間と点の長さの絶対値の和）
pub fn period(pattern: &[f64]) -> f64 {
    pattern.iter().map(|v| v.abs()).sum()
}

/// 両端を同じ長さの線または点にそろえたときの、端の長さと間を入れる回数
#[derive(Clone, Copy, Debug)]
pub struct DashFit {
    first: f64,
    repeats: u64,
    /// 先頭が点（長さ 0）で前後が間の線種なら真。余りを最初と最後の間へ等分し、両端に点を置く
    dot_ends: bool,
    gap_pad: f64,
}

/// 元の経路の長さに線種を合わせる。切り抜きの後の長さを使わない。
pub fn fit_dashes(length: f64, pattern: &[f64]) -> Option<DashFit> {
    let dash = *pattern.first()?;
    let period = period(pattern);
    if !length.is_finite() || length < 0.0 || dash < 0.0 || !period.is_finite() || period <= 0.0 {
        return None;
    }
    let ratio = length / period;
    if !ratio.is_finite() {
        return None;
    }
    // 浮動小数の丸めで length / period が切り上がっても、length - count * period と整合させる。
    let mut count = libm::floor(ratio);
    let mut rem = length - count * period;
    if rem < 0.0 {
        if count > 0.0 {
            count -= 1.0;
            rem = (length - count * period).max(0.0);
        } else {
            rem = 0.0;
        }
    } else if rem >= period {
        count += 1.0;
        rem = (length - count * period).max(0.0);
    }
    let repeats = if count >= u64::MAX as f64 {
        u64::MAX
    } else {
        count as u64
    };
    let dot_ends = dash == 0.0
        && pattern.get(1).is_some_and(|v| *v < 0.0)
        && pattern.last().is_some_and(|v| *v < 0.0);
    let (first, gap_pad) = if dot_ends {
        (0.0, rem * 0.5)
    } else {
        ((rem + dash) * 0.5, 0.0)
    };
    Some(DashFit {
        first,
        repeats,
        dot_ends,
        gap_pad,
    })
}

/// 線種の列（正は線、負は間、0 は点）で、折れ線を線に分ける。点は、同じ点を 2 つ持つ線にする。
/// 列は折れ線の始点から当て、頂点をまたいで続ける。1 周の長さが 0 なら、元の折れ線を 1 本で返す
pub fn dashes(points: &[Xy], pattern: &[f64]) -> Vec<Vec<Xy>> {
    dashes_with_fit(points, pattern, None)
}

/// 端をそろえるときは、実線始まりなら 1 周に満たない経路を実線にし両端に余りを等分する。
/// 点始まりなら両端に点を置き、余りを最初と最後の間へ等分する。
pub fn dashes_with_fit(points: &[Xy], pattern: &[f64], fit: Option<DashFit>) -> Vec<Vec<Xy>> {
    let total = period(pattern);
    if pattern.is_empty()
        || total.is_nan()
        || total <= 0.0
        || !total.is_finite()
        || points.len() < 2
    {
        return vec![points.to_vec()];
    }
    if let Some(fit) = fit
        && fit.repeats == 0
    {
        if fit.dot_ends
            && let (Some(&first), Some(&last)) = (points.first(), points.last())
        {
            return if first == last {
                vec![vec![first, first]]
            } else {
                vec![vec![first, first], vec![last, last]]
            };
        }
        return vec![points.to_vec()];
    }
    let mut out = Vec::new();
    let mut current: Option<Vec<Xy>> = None;
    let mut index = 0;
    let mut left = fit.map_or_else(|| pattern.first().map_or(0.0, |v| v.abs()), |fit| fit.first);
    let mut repeats = fit.map(|fit| fit.repeats);
    let dot_ends = fit.is_some_and(|fit| fit.dot_ends);
    let gap_pad = fit.map_or(0.0, |fit| fit.gap_pad);
    let mut first_gap = dot_ends;
    let last_index = pattern.len() - 1;
    let mut drawing = pattern.first().is_some_and(|v| *v >= 0.0);
    if drawing {
        current = points.first().map(|p| vec![*p]);
    }
    for pair in points.windows(2) {
        let [a, b] = pair else { continue };
        let segment = distance(*a, *b);
        let mut at = 0.0;
        let along = |t: f64| {
            if segment > 0.0 {
                let f = t / segment;
                [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]
            } else {
                *a
            }
        };
        loop {
            if left > segment - at {
                left -= segment - at;
                if let Some(line) = current.as_mut() {
                    line.push(*b);
                }
                break;
            }
            at += left;
            let p = along(at);
            if let Some(mut line) = current.take() {
                line.push(p);
                out.push(line);
            }
            index = (index + 1) % pattern.len();
            let value = pattern.get(index).copied().unwrap_or(0.0);
            left = value.abs();
            drawing = value >= 0.0;
            if dot_ends {
                if index == 0
                    && let Some(rem) = repeats.as_mut()
                {
                    *rem = rem.saturating_sub(1);
                }
                if repeats == Some(1) && index == last_index {
                    left = f64::INFINITY;
                } else if first_gap && index == 1 {
                    left += gap_pad;
                    first_gap = false;
                }
            } else if index == 0
                && let Some(rem) = repeats.as_mut()
            {
                *rem = rem.saturating_sub(1);
                if *rem == 0 {
                    left = f64::INFINITY;
                }
            }
            if drawing {
                current = Some(vec![p]);
            }
        }
    }
    if dot_ends {
        if let Some(&last) = points.last() {
            out.push(vec![last, last]);
        }
    } else if let Some(line) = current
        && line.len() > 1
    {
        out.push(line);
    }
    out
}

/// フィット点の間の媒介変数の取り方
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spacing {
    /// 隣の点との距離に比例させる
    Chord,
    /// 隣の点との距離の平方根に比例させる
    SquareRoot,
    /// 等しい間隔にする
    Uniform,
}

/// 3 次の B スプラインの、`t` での 4 つの基底関数の値（`span` は `knots[span] <= t < knots[span + 1]`）。
/// The NURBS Book（Piegl・Tiller）の A2.2 の形
fn basis(knots: &[f64], span: usize, t: f64) -> Option<[f64; 4]> {
    let mut n = [1.0, 0.0, 0.0, 0.0];
    let mut left = [0.0; 4];
    let mut right = [0.0; 4];
    for j in 1..4 {
        *left.get_mut(j)? = t - *knots.get(span + 1 - j)?;
        *right.get_mut(j)? = *knots.get(span + j)? - t;
        let mut saved = 0.0;
        for r in 0..j {
            let denominator = *right.get(r + 1)? + *left.get(j - r)?;
            let temp = if denominator == 0.0 {
                0.0
            } else {
                *n.get(r)? / denominator
            };
            *n.get_mut(r)? = saved + *right.get(r + 1)? * temp;
            saved = *left.get(j - r)? * temp;
        }
        *n.get_mut(j)? = saved;
    }
    Some(n)
}

/// フィット点を通る 3 次のスプラインの、ノットと制御点。The NURBS Book の 9.2.4 の、両端の接線を与える
/// 補間による。媒介変数は 0〜1 にそろえ、ノットは内側の点の媒介変数にする。接線（向き）の長さは、点を結ぶ
/// 弦の長さの和にする。接線がなければ、端の 3 点を通る 2 次式の接線にする（2 点なら弦）。閉じるなら、
/// 終わりに始めの点を足し、接線がなければ両端に、始めの点の前後の点を通る 2 次式の接線を使う。
/// 点が 2 つ未満か、続く 2 点が重なるか、値が有限でなければ `None`
pub fn interpolate(
    points: &[Xy],
    start: Option<Xy>,
    end: Option<Xy>,
    spacing: Spacing,
    closed: bool,
) -> Option<(Vec<f64>, Vec<Xy>)> {
    interpolate_cubic(points, start, end, spacing, closed, false)
}

/// 弦長を媒介変数にした自然 3 次スプライン。両端の 2 階微分を 0 にする。
pub fn natural_cubic(points: &[Xy]) -> Option<(Vec<f64>, Vec<Xy>)> {
    interpolate_cubic(points, None, None, Spacing::Chord, false, true)
}

fn interpolate_cubic(
    points: &[Xy],
    start: Option<Xy>,
    end: Option<Xy>,
    spacing: Spacing,
    closed: bool,
    natural: bool,
) -> Option<(Vec<f64>, Vec<Xy>)> {
    let mut q = points.to_vec();
    if closed && q.len() >= 3 && q.first() != q.last() {
        q.push(*q.first()?);
    }
    if q.len() < 2 || q.iter().any(|p| !(p[0].is_finite() && p[1].is_finite())) {
        return None;
    }
    let n = q.len() - 1;
    let mut chord = 0.0;
    let mut steps = Vec::with_capacity(n);
    for w in q.windows(2) {
        let [a, b] = w else { continue };
        let d = distance(*a, *b);
        if d <= 0.0 {
            return None;
        }
        chord += d;
        steps.push(match spacing {
            Spacing::Chord => d,
            Spacing::SquareRoot => libm::sqrt(d),
            Spacing::Uniform => 1.0,
        });
    }
    let total: f64 = steps.iter().sum();
    if !(total.is_finite() && total > 0.0 && chord.is_finite()) {
        return None;
    }
    let mut u = Vec::with_capacity(n + 1);
    let mut walked = 0.0;
    u.push(0.0);
    for step in &steps {
        walked += step;
        u.push(walked / total);
    }
    *u.last_mut()? = 1.0;
    let scaled = |t: Xy| {
        let l = libm::hypot(t[0], t[1]);
        (l > 0.0 && l.is_finite()).then(|| [t[0] / l * chord, t[1] / l * chord])
    };
    // 3 点 a・b・c を媒介変数の差 h0・h1 で通る 2 次式の、a・b・c での接線
    let quadratic = |a: Xy, b: Xy, c: Xy, h0: f64, h1: f64, at: usize| {
        let (ka, kb, kc) = match at {
            0 => (
                -(2.0 * h0 + h1) / (h0 * (h0 + h1)),
                (h0 + h1) / (h0 * h1),
                -h0 / (h1 * (h0 + h1)),
            ),
            1 => (
                -h1 / (h0 * (h0 + h1)),
                (h1 - h0) / (h0 * h1),
                h0 / (h1 * (h0 + h1)),
            ),
            _ => (
                h1 / (h0 * (h0 + h1)),
                -(h0 + h1) / (h0 * h1),
                (2.0 * h1 + h0) / (h1 * (h0 + h1)),
            ),
        };
        [
            ka * a[0] + kb * b[0] + kc * c[0],
            ka * a[1] + kb * b[1] + kc * c[1],
        ]
    };
    let first = *q.first()?;
    let last = *q.last()?;
    let seam = if closed && n >= 3 {
        let (before, after) = (*q.get(n - 1)?, *q.get(1)?);
        Some(quadratic(
            before,
            first,
            after,
            1.0 - *u.get(n - 1)?,
            *u.get(1)?,
            1,
        ))
    } else {
        None
    };
    let estimate = |at_start: bool| -> Option<Xy> {
        if let Some(seam) = seam {
            return Some(seam);
        }
        if n == 1 {
            return Some([last[0] - first[0], last[1] - first[1]]);
        }
        if at_start {
            let (h0, h1) = (*u.get(1)?, *u.get(2)? - *u.get(1)?);
            Some(quadratic(first, *q.get(1)?, *q.get(2)?, h0, h1, 0))
        } else {
            let h0 = *u.get(n - 1)? - *u.get(n - 2)?;
            let h1 = 1.0 - *u.get(n - 1)?;
            Some(quadratic(*q.get(n - 2)?, *q.get(n - 1)?, last, h0, h1, 2))
        }
    };
    let mut knots = vec![0.0; 4];
    knots.extend(u.get(1..n)?.iter().copied());
    knots.extend([1.0; 4]);
    // 接線を指定すると端から 2 番目の制御点は固定される。自然境界なら、端点と隣の未知の
    // 制御点の内分にする。この比では端の 2 つの 1 階導関数の制御点が重なる。
    let (mut p1, mut pn, start_ratio, end_ratio) = if natural && n >= 2 {
        let h0 = *u.get(1)?;
        let hn = 1.0 - *u.get(n - 1)?;
        (
            first,
            last,
            h0 / (h0 + *u.get(2)?),
            hn / (hn + (1.0 - *u.get(n - 2)?)),
        )
    } else {
        let d0 = match start.and_then(scaled) {
            Some(d) => d,
            None => estimate(true)?,
        };
        let dn = match end.and_then(scaled) {
            Some(d) => d,
            None => estimate(false)?,
        };
        let a = *u.get(1)? / 3.0;
        let b = (1.0 - *u.get(n - 1)?) / 3.0;
        (
            [first[0] + d0[0] * a, first[1] + d0[1] * a],
            [last[0] - dn[0] * b, last[1] - dn[1] * b],
            0.0,
            0.0,
        )
    };
    // 内側の点 Q1〜Q(n-1) を通す、P2〜Pn の三重対角の連立方程式（Thomas の方法）
    let m = n - 1;
    let mut lower = Vec::with_capacity(m);
    let mut diagonal = Vec::with_capacity(m);
    let mut upper = Vec::with_capacity(m);
    let mut rhs: Vec<Xy> = Vec::with_capacity(m);
    for k in 1..n {
        let [na, mut nb, nc, _] = basis(&knots, k + 3, *u.get(k)?)?;
        let mut r = *q.get(k)?;
        if k == 1 {
            nb += na * start_ratio;
            let a = na * (1.0 - start_ratio);
            r = [r[0] - a * p1[0], r[1] - a * p1[1]];
        }
        if k == n - 1 {
            nb += nc * end_ratio;
            let c = nc * (1.0 - end_ratio);
            r = [r[0] - c * pn[0], r[1] - c * pn[1]];
        }
        lower.push(na);
        diagonal.push(nb);
        upper.push(nc);
        rhs.push(r);
    }
    for i in 1..m {
        let w = *lower.get(i)? / *diagonal.get(i - 1)?;
        *diagonal.get_mut(i)? -= w * *upper.get(i - 1)?;
        let prev = *rhs.get(i - 1)?;
        let r = rhs.get_mut(i)?;
        *r = [r[0] - w * prev[0], r[1] - w * prev[1]];
    }
    let mut inner = vec![[0.0; 2]; m];
    for i in (0..m).rev() {
        let next = inner.get(i + 1).copied().unwrap_or([0.0; 2]);
        let c = if i + 1 < m { *upper.get(i)? } else { 0.0 };
        let r = *rhs.get(i)?;
        let d = *diagonal.get(i)?;
        *inner.get_mut(i)? = [(r[0] - c * next[0]) / d, (r[1] - c * next[1]) / d];
    }
    if natural && n >= 2 {
        let between =
            |a: Xy, b: Xy, ratio: f64| [a[0] + ratio * (b[0] - a[0]), a[1] + ratio * (b[1] - a[1])];
        p1 = between(first, *inner.first()?, start_ratio);
        pn = between(last, *inner.last()?, end_ratio);
    }
    let mut control = vec![first, p1];
    control.extend(inner);
    control.push(pn);
    control.push(last);
    control
        .iter()
        .all(|p| p[0].is_finite() && p[1].is_finite())
        .then_some((knots, control))
}

/// 点が輪の内側にあるか（偶奇の規則）。輪は閉じているものとする
pub fn inside(ring: &[Xy], p: Xy) -> bool {
    let mut odd = false;
    let count = ring.len();
    for i in 0..count {
        let (Some(a), Some(b)) = (ring.get(i), ring.get((i + 1) % count)) else {
            continue;
        };
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let x = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if p[0] < x {
                odd = !odd;
            }
        }
    }
    odd
}

/// 平行線の組の、輪に掛かる線の番号の範囲 `(最初, 最後)`。`k` 番目の線は、`base + k × offset` を通り、
/// 向き `angle`（度）に引く。線の間隔が 0 か、輪がなければ `None`
pub fn hatch_rows(rings: &[Vec<Xy>], angle: f64, base: Xy, offset: Xy) -> Option<(f64, f64)> {
    let r = radians(angle);
    let d = [libm::cos(r), libm::sin(r)];
    let spacing = d[0] * offset[1] - d[1] * offset[0];
    if !(spacing.is_finite() && spacing != 0.0) {
        return None;
    }
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for p in rings.iter().flatten() {
        let s = (d[0] * (p[1] - base[1]) - d[1] * (p[0] - base[0])) / spacing;
        lo = lo.min(s);
        hi = hi.max(s);
    }
    (lo.is_finite() && hi.is_finite()).then(|| (libm::ceil(lo), libm::floor(hi)))
}

/// 平行線の組の `k` 番目の線の、輪の内側（偶奇の規則）の部分を、線と間の列（正は線、負は間、0 は点）で
/// 分けた線。列は `base + k × offset` から測る。列が空なら実線
pub fn hatch_row(
    rings: &[Vec<Xy>],
    angle: f64,
    base: Xy,
    offset: Xy,
    k: f64,
    dashes: &[f64],
) -> Vec<Vec<Xy>> {
    let r = radians(angle);
    let d = [libm::cos(r), libm::sin(r)];
    let o = [base[0] + k * offset[0], base[1] + k * offset[1]];
    let side = |p: &Xy| d[0] * (p[1] - o[1]) - d[1] * (p[0] - o[0]);
    let along = |p: &Xy| d[0] * (p[0] - o[0]) + d[1] * (p[1] - o[1]);
    let mut cuts = Vec::new();
    for ring in rings {
        let count = ring.len();
        for i in 0..count {
            let (Some(a), Some(b)) = (ring.get(i), ring.get((i + 1) % count)) else {
                continue;
            };
            let (sa, sb) = (side(a), side(b));
            if (sa > 0.0) != (sb > 0.0) {
                let f = sa / (sa - sb);
                cuts.push(along(a) + (along(b) - along(a)) * f);
            }
        }
    }
    cuts.retain(|t| t.is_finite());
    cuts.sort_by(f64::total_cmp);
    let at = |t: f64| [o[0] + d[0] * t, o[1] + d[1] * t];
    let total = period(dashes);
    let mut out = Vec::new();
    for &[t0, t1] in cuts.as_chunks::<2>().0 {
        if dashes.is_empty() || !(total.is_finite() && total > 0.0) {
            out.push(vec![at(t0), at(t1)]);
            continue;
        }
        let mut pos = libm::floor(t0 / total) * total;
        let mut steps = 0;
        'walk: while pos <= t1 {
            for value in dashes {
                let end = pos + value.abs();
                if *value > 0.0 {
                    let (a, b) = (pos.max(t0), end.min(t1));
                    if a < b {
                        out.push(vec![at(a), at(b)]);
                    }
                } else if *value == 0.0 && pos >= t0 && pos <= t1 {
                    out.push(vec![at(pos), at(pos)]);
                }
                pos = end;
                steps += 1;
                if pos > t1 || steps >= MAX_STEPS {
                    break 'walk;
                }
            }
        }
    }
    out
}

/// 線種の列の `index` 番目の要素が始まる位置と、そこでの線の向き（度）。列は折れ線の始点から当て、頂点を
/// またいで続ける（[`dashes`] と同じ）。1 周の長さが 0 なら空
pub fn starts(points: &[Xy], pattern: &[f64], index: usize) -> Vec<(Xy, f64)> {
    starts_with_fit(points, pattern, index, None)
}

/// 端をそろえた線種で、文字や形を置く要素の始点と向き。端の位置は線の切り分けと同じ
pub fn starts_with_fit(
    points: &[Xy],
    pattern: &[f64],
    index: usize,
    fit: Option<DashFit>,
) -> Vec<(Xy, f64)> {
    let total = period(pattern);
    if !(total.is_finite() && total > 0.0) || index >= pattern.len() {
        return Vec::new();
    }
    let first: f64 = pattern.iter().take(index).map(|v| v.abs()).sum();
    let mut out = Vec::new();
    if fit.is_some_and(|fit| fit.repeats == 0) {
        return Vec::new();
    }
    let dot_ends = fit.is_some_and(|fit| fit.dot_ends);
    let shift = fit.map_or(0.0, |fit| {
        if fit.dot_ends {
            fit.gap_pad
        } else {
            fit.first - pattern.first().map_or(0.0, |dash| dash.abs())
        }
    });
    let anchor_zero = index == 0 || (dot_ends && index == 1);
    let mut next = if anchor_zero { 0.0 } else { first + shift };
    let limit = fit.map_or(MAX_STEPS, |fit| {
        let count = fit.repeats.saturating_add(u64::from(index == 0));
        usize::try_from(count).unwrap_or(MAX_STEPS).min(MAX_STEPS)
    });
    let mut walked = 0.0;
    for pair in points.windows(2) {
        let [a, b] = pair else { continue };
        let segment = distance(*a, *b);
        if segment <= 0.0 {
            continue;
        }
        let direction = libm::atan2(b[1] - a[1], b[0] - a[0]).to_degrees();
        while next <= walked + segment && out.len() < limit {
            let f = (next - walked) / segment;
            out.push((
                [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f],
                direction,
            ));
            next += total;
            if anchor_zero && out.len() == 1 {
                next += shift;
            }
        }
        walked += segment;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Xy, b: Xy) -> bool {
        (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9
    }

    #[test]
    fn sweeps_follow_the_direction() {
        assert_eq!(sweep(0.0, 90.0, true), 90.0);
        assert_eq!(sweep(0.0, 90.0, false), -270.0);
        assert_eq!(sweep(30.0, 30.0, true), 360.0);
        assert_eq!(sweep(0.0, 720.0, false), -360.0);
    }

    #[test]
    fn arcs_stay_within_the_tolerance() {
        let mut out = Vec::new();
        arc([0.0, 0.0], 10.0, 0.0, 90.0, 0.01, &mut out);
        assert!(close(out[0], [10.0, 0.0]));
        assert!(close(*out.last().unwrap(), [0.0, 10.0]));
        for w in out.windows(2) {
            let mid = [(w[0][0] + w[1][0]) / 2.0, (w[0][1] + w[1][1]) / 2.0];
            assert!(10.0 - libm::hypot(mid[0], mid[1]) <= 0.01 + 1e-12);
        }
        // 弦の誤差 0.01 なら、刻みは 2 acos(0.999) ≈ 5.1 度で、18 区間
        assert_eq!(out.len(), 19);
    }

    #[test]
    fn bulges_make_counterclockwise_half_circles() {
        let points = polyline(&[([0.0, 0.0], 1.0), ([2.0, 0.0], 0.0)], false, 0.001);
        assert!(close(points[0], [0.0, 0.0]));
        assert!(close(*points.last().unwrap(), [2.0, 0.0]));
        // 反時計回りの半円は、弦の下（右）を通る
        let lowest = points.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
        assert!((lowest + 1.0).abs() < 0.001);
    }

    #[test]
    fn clamped_quadratic_splines_hit_their_ends() {
        let points = spline(
            2,
            &[0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            &[[0.0, 0.0], [1.0, 2.0], [2.0, 0.0]],
            &[],
            0.001,
        )
        .unwrap();
        assert!(close(points[0], [0.0, 0.0]));
        assert!(close(*points.last().unwrap(), [2.0, 0.0]));
        // 頂点は (1, 1)
        let top = points.iter().map(|p| p[1]).fold(0.0, f64::max);
        assert!((top - 1.0).abs() < 0.002);
        assert!(spline(2, &[0.0, 1.0], &[[0.0, 0.0]; 3], &[], 0.1).is_none());
    }

    #[test]
    fn clothoids_start_straight_and_turn() {
        let points = clothoid([0.0, 0.0], 10.0, 0.0, true, 0.0, 10.0, 0.001);
        assert!(close(points[0], [0.0, 0.0]));
        let end = *points.last().unwrap();
        // 長さ 10・A 10 の終わりは、Fresnel 積分から (9.7529, 1.6371) ほど
        assert!((end[0] - 9.7529).abs() < 1e-3, "{end:?}");
        assert!((end[1] - 1.6371).abs() < 1e-3, "{end:?}");
    }

    /// 原点から離れた区間は、区間の刻みのほかに、原点から区間の初めまでの刻みを手間に数える（#753）
    #[test]
    fn clothoid_work_counts_the_steps_from_the_origin() {
        // A 50 の 35 m から 50 m まで。刻みは 2 m ほどなので、区間は 8 刻み、原点から区間の初めまでは 18 刻み
        let points = clothoid([0.0, 0.0], 50.0, 0.0, true, 35.0, 50.0, 0.01);
        assert_eq!(points.len(), 9);
        assert_eq!(
            clothoid_point_count(50.0, 35.0, 50.0, 0.01),
            points.len() as u64
        );
        assert_eq!(clothoid_work(50.0, 35.0, 50.0, 0.01), (18 + 8) * 9 * 64 + 1);
        // 原点から始まる区間は、区間の刻みのほかに 1 刻み
        let points = clothoid([0.0, 0.0], 10.0, 0.0, true, 0.0, 10.0, 0.001);
        assert_eq!(
            clothoid_point_count(10.0, 0.0, 10.0, 0.001),
            points.len() as u64
        );
        assert_eq!(
            clothoid_work(10.0, 0.0, 10.0, 0.001),
            (1 + points.len() as u64 - 1) * 9 * 64 + 1
        );
        assert_eq!(clothoid_work(0.0, 0.0, 10.0, 0.001), 1);
        assert_eq!(clothoid_point_count(0.0, 0.0, 10.0, 0.001), 0);
    }

    /// 作る前に求める点の数は、作った点の数と同じ。膨らみのある区間ごとに増える（#756）
    #[test]
    fn polyline_points_match_the_points() {
        let vertices = [
            ([0.0, 0.0], 1.0),
            ([2.0, 0.0], 0.0),
            ([2.0, 2.0], -0.5),
            ([0.0, 2.0], 0.0),
        ];
        for closed in [false, true] {
            for tolerance in [0.1, 1e-3, 1e-9] {
                assert_eq!(
                    polyline_points(&vertices, closed, tolerance),
                    polyline(&vertices, closed, tolerance).len() as u64
                );
            }
        }
        assert_eq!(polyline_points(&[], false, 0.1), 0);
    }

    /// 区間を二分探索で探しても、先頭から順に探したときと同じ区間になる（#756）
    #[test]
    fn spans_found_by_bisection_match_the_linear_search() {
        let knots = [0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0];
        let degree = 2;
        let n = knots.len() - degree - 1;
        for t in [-1.0, 0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0, f64::NAN] {
            let mut linear = degree;
            while linear + 1 < n && knots[linear + 1] <= t {
                linear += 1;
            }
            assert_eq!(span_of(degree, &knots, n, t), Some(linear), "{t}");
        }
    }

    /// 次数が上限を超えるスプラインは、点を求めずに `None` にする。手間は、点を求めた回数に比例する（#756）
    #[test]
    fn spline_work_counts_each_evaluation() {
        let straight = |degree: u32| {
            let n = degree as usize + 1;
            let control: Vec<Xy> = (0..n).map(|i| [i as f64, 0.0]).collect();
            let mut knots = vec![0.0; n];
            knots.extend(vec![1.0; n]);
            spline_with_work(degree, &knots, &control, &[], 0.1)
        };
        assert!(straight(MAX_DEGREE).0.is_some());
        assert_eq!(straight(MAX_DEGREE + 1), (None, 0));
        let (points, work) = spline_with_work(
            2,
            &[0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            &[[0.0, 0.0], [1.0, 2.0], [2.0, 0.0]],
            &[],
            0.001,
        );
        let points = points.unwrap().len() as u64;
        let preparation = 6 * 2 + 3 * 2;
        let each = 9 * 16 + 2 + 16;
        assert_eq!((work - preparation) % each, 0);
        let evaluations = (work - preparation) / each;
        assert!(evaluations >= points && evaluations <= 6 * points, "{work}");
    }

    #[test]
    fn spline_checks_work_and_preserves_the_result() {
        let knots = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        let control = [[0.0, 0.0], [1.0, 2.0], [2.0, 0.0]];
        let expected = spline_with_work(2, &knots, &control, &[], 0.001);
        let mut measured = 0_u64;
        let found = try_spline_with_work(2, &knots, &control, &[], 0.001, |amount| {
            measured += amount;
            Ok::<_, ()>(())
        });
        assert_eq!(found, Ok(expected.0));
        assert_eq!(measured, expected.1);

        let mut calls = 0;
        let cancelled = try_spline_with_work(2, &knots, &control, &[], 0.001, |_| {
            calls += 1;
            if calls == 3 { Err("cancelled") } else { Ok(()) }
        });
        assert_eq!(cancelled, Err("cancelled"));
        assert_eq!(calls, 3);
    }

    /// 次数 32 で 200 の制御点を持ち、座標が 1e6 ずつ振れるスプラインと、3 次で 40,000 の制御点を持つ
    /// スプラインは、許す誤差 1e-9 では点を求める作業が大きい。作業量の上限 2^20 では、作り切る前に止まり、
    /// 上限を超えて数えない（#762・#756）
    #[test]
    fn large_splines_stop_before_they_are_made() {
        let limit = 1_u64 << 20;
        for (degree, count) in [(MAX_DEGREE, 200_usize), (3, 40_000)] {
            let d = degree as usize;
            let knots: Vec<f64> = (0..count + d + 1)
                .map(|i| i.saturating_sub(d).min(count - d) as f64)
                .collect();
            let control: Vec<Xy> = (0..count)
                .map(|i| {
                    let x = i as f64 * 1e6;
                    [x, if i % 2 == 0 { 1e6 } else { -1e6 }]
                })
                .collect();
            let mut used = 0_u64;
            let found = try_spline_with_work(degree, &knots, &control, &[], 1e-9, |amount| {
                if used.saturating_add(amount) > limit {
                    return Err(());
                }
                used += amount;
                Ok(())
            });
            assert_eq!(found, Err(()), "{degree} {count}");
            assert!(used <= limit && used > limit / 2, "{degree} {count} {used}");
        }
    }

    /// 原点から遠い短いクロソイド（A 1 の 1000 m から 1000.0001 m）は、作る点が少なくても、原点から刻んで
    /// 積む作業が大きい。既定の作業量の上限 10^10 では、2,000 本より前に止まる（#762・#753）
    #[test]
    fn far_clothoids_are_heavy_enough_to_stop_early() {
        let work = clothoid_work(1.0, 1000.0, 1000.0001, 1e-6);
        assert!(clothoid_point_count(1.0, 1000.0, 1000.0001, 1e-6) <= 3);
        assert!(work.saturating_mul(2_000) > 10_000_000_000, "{work}");
    }

    #[test]
    fn fitted_dashes_divide_the_two_end_strokes_and_keep_each_gap() {
        let pattern = [150.0, -50.0];
        for (length, count, edge) in [
            (170.0, 1, 170.0),
            (199.0, 1, 199.0),
            (200.0, 2, 75.0),
            (201.0, 2, 75.5),
            (250.0, 2, 100.0),
            (5000.0, 26, 75.0),
            (5100.0, 26, 125.0),
            (5175.0, 26, 162.5),
        ] {
            for direction in [-1.0, 1.0] {
                let points = [[0.0, 0.0], [direction * length, 0.0]];
                let lines = dashes_with_fit(&points, &pattern, fit_dashes(length, &pattern));
                assert_eq!(lines.len(), count);
                let span = |index: usize| distance(lines[index][0], lines[index][1]);
                assert!((span(0) - edge).abs() < 1e-9);
                assert!((span(count - 1) - edge).abs() < 1e-9);
                for i in 1..count {
                    assert!((distance(lines[i - 1][1], lines[i][0]) - 50.0).abs() < 1e-9);
                }
            }
        }
        // 二進浮動小数の丸めで length / period が切り上がる境界でも両端の対称性と終端の実線を保つ。
        for (length, pat) in [
            (0.3_f64, [0.075, -0.025]),
            (0.6_f64, [0.15, -0.05]),
            (1.8_f64, [0.45, -0.15]),
            (3.0_f64, [0.75, -0.25]),
        ] {
            let points = [[0.0, 0.0], [length, 0.0]];
            let lines = dashes_with_fit(&points, &pat, fit_dashes(length, &pat));
            assert!(lines.len() >= 2, "{length} {pat:?}");
            let first = distance(lines[0][0], lines[0][1]);
            let last = distance(lines.last().unwrap()[0], lines.last().unwrap()[1]);
            assert!((first - last).abs() < 1e-12, "{length}: {first} vs {last}");
            assert!(close(lines[0][0], [0.0, 0.0]));
            assert!(close(*lines.last().unwrap().last().unwrap(), [length, 0.0]));
            for pair in lines.windows(2) {
                assert!(
                    (distance(pair[0][1], pair[1][0]) - pat[1].abs()).abs() < 1e-12,
                    "{length}"
                );
            }
        }
        // 複線種（長線・間・短線・間）でも両端を長線の長さでそろえる。
        let center = [150.0, -50.0, 25.0, -50.0];
        let lines = dashes_with_fit(
            &[[0.0, 0.0], [5000.0, 0.0]],
            &center,
            fit_dashes(5000.0, &center),
        );
        assert_eq!(lines.len(), 37);
        assert!((distance(lines[0][0], lines[0][1]) - 100.0).abs() < 1e-9);
        assert!((distance(lines[1][0], lines[1][1]) - 25.0).abs() < 1e-9);
        assert!((distance(lines[2][0], lines[2][1]) - 150.0).abs() < 1e-9);
        assert!((distance(lines[36][0], lines[36][1]) - 100.0).abs() < 1e-9);
    }

    #[test]
    fn fitted_dot_line_types_keep_dots_at_both_ends_and_pad_outer_gaps() {
        let dot = [0.0, -50.0];
        for (length, expected_gaps) in [
            (40.0, vec![40.0]),
            (50.0, vec![50.0]),
            (100.0, vec![50.0, 50.0]),
            (120.0, vec![60.0, 60.0]),
            (220.0, vec![60.0, 50.0, 50.0, 60.0]),
            (250.0, vec![50.0, 50.0, 50.0, 50.0, 50.0]),
        ] {
            let points = [[0.0, 0.0], [length, 0.0]];
            let dots = dashes_with_fit(&points, &dot, fit_dashes(length, &dot));
            assert_eq!(dots.len(), expected_gaps.len() + 1, "length={length}");
            for d in &dots {
                assert_eq!(d.len(), 2);
                assert!(close(d[0], d[1]), "dot should have zero length: {d:?}");
            }
            assert!(close(dots[0][0], [0.0, 0.0]));
            assert!(close(dots.last().unwrap()[0], [length, 0.0]));
            for (pair, expected) in dots.windows(2).zip(&expected_gaps) {
                let gap = distance(pair[0][0], pair[1][0]);
                assert!(
                    (gap - expected).abs() < 1e-9,
                    "length={length}: got {gap}, expected {expected}"
                );
            }
        }
    }

    #[test]
    fn dashes_continue_across_vertices() {
        let lines = dashes(
            &[[0.0, 0.0], [3.0, 0.0], [3.0, 3.0]],
            &[2.0, -1.0, 0.0, -1.0],
        );
        assert_eq!(
            lines,
            vec![
                vec![[0.0, 0.0], [2.0, 0.0]],
                vec![[3.0, 0.0], [3.0, 0.0]],
                vec![[3.0, 1.0], [3.0, 3.0]],
            ]
        );
        assert_eq!(dashes(&[[0.0, 0.0], [1.0, 0.0]], &[]).len(), 1);
    }

    #[test]
    fn interpolated_splines_pass_through_their_points() {
        let points = [[0.0, 0.0], [1.0, 1.0], [2.0, 0.0], [3.0, 1.0]];
        let (knots, control) = interpolate(&points, None, None, Spacing::Chord, false).unwrap();
        assert_eq!(control.len(), points.len() + 2);
        assert_eq!(knots.len(), control.len() + 4);
        let curve = spline(3, &knots, &control, &[], 1e-6).unwrap();
        for p in points {
            let nearest = curve
                .iter()
                .map(|c| libm::hypot(c[0] - p[0], c[1] - p[1]))
                .fold(f64::INFINITY, f64::min);
            assert!(nearest < 1e-3, "{p:?} {nearest}");
        }
        // 直線に並ぶ点は、直線になる
        let (k, c) = interpolate(
            &[[0.0, 0.0], [1.0, 0.0], [3.0, 0.0]],
            None,
            None,
            Spacing::Chord,
            false,
        )
        .unwrap();
        assert!(
            spline(3, &k, &c, &[], 1e-9)
                .unwrap()
                .iter()
                .all(|p| p[1].abs() < 1e-12)
        );
        // 接線を与えると、その向きで出る
        let (_, c) = interpolate(
            &[[0.0, 0.0], [1.0, 0.0]],
            Some([0.0, 1.0]),
            None,
            Spacing::Chord,
            false,
        )
        .unwrap();
        assert!(close(c[1], [0.0, 1.0 / 3.0]));
        assert!(
            interpolate(&[[0.0, 0.0], [0.0, 0.0]], None, None, Spacing::Chord, false).is_none()
        );
    }

    #[test]
    fn natural_cubic_matches_the_autocad_chord_parameters() {
        let fit = [[0.0, 0.0], [5.0, 2.0], [8.0, 5.0], [15.0, 2.0]];
        let (knots, control) = natural_cubic(&fit).unwrap();
        let homogeneous: Vec<_> = control.iter().map(|&[x, y]| [x, y, 1.0]).collect();
        for (t, expected) in [
            (0.25, [4.119458048941, 1.360895816395]),
            (0.50, [7.279395525500, 4.468682526075]),
            (0.75, [10.782236546328, 4.848869849106]),
        ] {
            let point = de_boor(3, &knots, &homogeneous, t).unwrap();
            assert!(distance(point, expected) < 1e-10);
        }
    }

    #[test]
    fn hatch_rows_keep_the_inside_of_rings() {
        let outer = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let hole = vec![[4.0, 4.0], [6.0, 4.0], [6.0, 6.0], [4.0, 6.0]];
        let rings = vec![outer, hole];
        let (lo, hi) = hatch_rows(&rings, 0.0, [0.0, 0.5], [0.0, 1.0]).unwrap();
        assert_eq!((lo, hi), (-0.0, 9.0));
        let row = hatch_row(&rings, 0.0, [0.0, 0.5], [0.0, 1.0], 4.0, &[]);
        assert_eq!(
            row,
            vec![vec![[0.0, 4.5], [4.0, 4.5]], vec![[6.0, 4.5], [10.0, 4.5]]]
        );
        let dashed = hatch_row(&rings, 0.0, [0.0, 0.5], [0.0, 1.0], 0.0, &[3.0, -2.0]);
        assert_eq!(dashed.len(), 2);
        assert_eq!(dashed[1], vec![[5.0, 0.5], [8.0, 0.5]]);
        assert!(hatch_rows(&rings, 0.0, [0.0, 0.0], [1.0, 0.0]).is_none());
        assert!(inside(&rings[0], [5.0, 5.0]));
        assert!(!inside(&rings[1], [1.0, 1.0]));
    }

    #[test]
    fn starts_repeat_along_the_line() {
        let found = starts(&[[0.0, 0.0], [5.0, 0.0], [5.0, 5.0]], &[2.0, -2.0], 1);
        let places: Vec<Xy> = found.iter().map(|(p, _)| *p).collect();
        assert_eq!(places, vec![[2.0, 0.0], [5.0, 1.0], [5.0, 5.0]]);
        assert_eq!(found[1].1, 90.0);
    }
    #[test]
    fn clothoid_segments_become_the_origin_form() {
        let near = |a: Xy, b: Xy| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6;
        for curvatures in [
            [1.0 / 400.0, 1.0 / 200.0],
            [1.0 / 200.0, 0.0],
            [-0.01, 0.002],
        ] {
            let (start, direction, length) = ([10.0, -5.0], 0.3, 50.0);
            let Some(form) = clothoid_origin(start, direction, curvatures, length) else {
                panic!("{curvatures:?}");
            };
            let points = clothoid(
                form.origin,
                form.parameter,
                form.angle.to_degrees(),
                form.positive,
                form.start,
                form.end,
                1e-4,
            );
            let (end, _) = along(
                start,
                direction,
                curvatures,
                length,
                Some(Ramp::Clothoid),
                length,
            );
            assert!(
                near(points.first().copied().unwrap_or_default(), start),
                "{curvatures:?}"
            );
            assert!(
                near(points.last().copied().unwrap_or_default(), end),
                "{curvatures:?}"
            );
        }
        assert_eq!(clothoid_origin([0.0, 0.0], 0.0, [0.01, 0.01], 10.0), None);
    }

    /// 区間の点を求める手間は、直線と円弧で 1、緩和曲線で刻みの数 + 2、3 次放物線で反復の上限（#727）
    #[test]
    fn along_work_follows_the_steps() {
        let clothoid = Some(Ramp::Clothoid);
        assert_eq!(along_work([0.0, 0.0], 10.0, None, 10.0), 1);
        assert_eq!(along_work([0.01, 0.01], 10.0, clothoid, 10.0), 1);
        // 向きが 0.5 ラジアン変わるので、0.01 ラジアンごとに 50 刻み
        assert_eq!(along_work([0.0, 0.05], 10.0, clothoid, 10.0), 52);
        // 刻みは 32 より少なくせず、上限で抑える
        assert_eq!(along_work([0.0, 0.001], 10.0, clothoid, 10.0), 34);
        assert_eq!(
            along_work([0.0, 100.0], 1000.0, clothoid, 1000.0),
            MAX_STEPS as u64 + 2
        );
        assert_eq!(
            along_work([0.0, f64::MAX], 1.0, clothoid, 1.0),
            MAX_STEPS as u64 + 2
        );
        let cubic = Some(Ramp::CubicParabola);
        assert_eq!(
            along_work([0.0, 0.01], 10.0, cubic, 5.0),
            64 * 65 + 2 * 64 * 66 + 2
        );
        assert_eq!(along_work([0.02, 0.01], 10.0, cubic, 5.0), 1);
        assert!(clothoid_origin_work([0.0, 0.01], 10.0) > 1);
        assert_eq!(clothoid_origin_work([0.01, 0.01], 10.0), 1);
    }
}
