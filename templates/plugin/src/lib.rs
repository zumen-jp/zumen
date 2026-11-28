//! zumen の外部のプラグインのひな形（決定 0017・0243・#946）。
//!
//! 形式は、このひな形のために決めた公開の形式「zumen の線分の一覧」（`zumen_lines`）。1 行目が `ZUMEN-LINES 1`
//! で、続く行に、線分の始点と終点の X・Y（mm）を空白で区切って書く。空の行は飛ばす。
//!
//! ```text
//! ZUMEN-LINES 1
//! 0 0 1000 0
//! 1000 0 1000 500
//! ```
//!
//! プラグインの形式を持つリポジトリは、このひな形を写し、コーデック・lift・apply・lower と台帳を自分の形式に
//! 変える。束ね方は次の 3 つで、どれもこの crate の [`PLUGINS`] をレジストリに登録する。
//!
//! - Rust: この crate を依存に足し、[`zumen_abi1::install`] に [`PLUGINS`] を渡してからセッションを作る。
//! - wasm: この crate を `wasm32-unknown-unknown` に向けて作ると、プラグインの形式だけを持つモジュールになる
//!   （決定 0247）。コアのモジュールと同じ API の関数に `zm_plugin_init` を足して出し、op は capabilities・open・
//!   close・describe・lift に加えて、書き戻しフックを登録していれば apply・convert・convert_estimate も持つ。読んだ
//!   図面は lift で図面モデルのバイナリにしてコアの図面のモジュールへ渡せ、逆に図面のモジュールから lift した図面モデルの
//!   バイナリを開いて convert・convert_estimate でプラグイン形式へ書き出せる。JavaScript のラッパーは、読み込んだときに
//!   `zm_plugin_init` を呼ぶ。
//! - ネイティブで呼ぶ言語: この crate の実行ファイル（`src/main.rs`）が「コアとプラグイン」の CLI になる。各言語
//!   からは、その CLI を `process` の形で使う。

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use zumen_abi1::Plugin;
use zumen_base::{
    ByteRange, Code, Cx, Diagnostic, Kind, Param, ParamType, Ref, Severity, codes as base_codes,
};
use zumen_drawing::{
    Affine, Applied, Axes, Changes, Drawing2D, Edit, Element, Hash, Inherit, Layer, LayerId,
    ModelPoint, ModelSpace, Placed, Shape, SpaceId, Style, Unit, id,
};
use zumen_sdk::conversion::{self, ConversionFidelity, Report};
use zumen_sdk::{
    Apply, Codec, Error, FileModel, Lift, Lower, Lowered, RecordInfo, Registration, Rights,
    Signature,
};

/// レジストリに登録するプラグイン（読み取り・`apply`・`Lower`/`convert`/`convert_estimate` 対応）
pub static PLUGINS: &[Plugin] = &[Plugin::of::<Lines>(Registration::of::<Lines>(
    Rights::Public,
    "zumen_lines",
    true,
    1,
))
.with_apply::<Lines>()
.with_lower::<Lines>()];

/// このプラグインの診断の code。名前は形式のキーで始める（決定 0017）。文言は `catalog.ja.json` にある
pub mod codes {
    use super::*;

    /// 1 行目が `ZUMEN-LINES 1` でない
    pub const FILE_INVALID: Code =
        Code::plugin("zumen_lines.file.invalid", Severity::Error, None, &[], &[]);

    /// 4 つの数として読めない行。その行は飛ばす
    pub const LINE_INVALID: Code = Code::plugin(
        "zumen_lines.line.invalid",
        Severity::Warning,
        None,
        &[Param::plugin("line", ParamType::UInt)],
        &[],
    );
}

const HEADER: &[u8] = b"ZUMEN-LINES 1";

/// コーデック
#[derive(Clone, Copy, Debug)]
pub struct Lines;

/// 読んだファイル。元の行（ヘッダー・空行・不正な行・線分の行）を保持し、変えていない行は元のバイトのまま書く
#[derive(Clone, Debug, PartialEq)]
pub struct LinesFile {
    /// 元のバイト列
    src: Vec<u8>,
    /// 行の並び。元の未変更行と変更・追加した線分行を持つ
    rows: Vec<Row>,
    /// 有効な線分の一覧
    pub lines: Vec<Line>,
}

/// ファイル内の 1 行
#[derive(Clone, Debug, PartialEq)]
enum Row {
    /// 元のバイト列の 1 行（ヘッダー・空行・不正な行。改行を含むそのままの範囲）
    Raw { raw: ByteRange },
    /// 有効な線分の行
    Line {
        points: [f64; 4],
        /// 1 から数えた行番号（新規追加は 0）
        line: u64,
        /// 改行を除いた元の行のバイト範囲。変更・追加したら `None`
        body: Option<ByteRange>,
        /// 改行を含む元の行のバイト範囲。変更・追加したら `None`
        raw: Option<ByteRange>,
    },
}

/// 線分の行
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    /// 始点と終点の X・Y（mm）
    pub points: [f64; 4],
    /// 1 から数えた行の番号（新規追加は 0）
    pub line: u64,
    /// 行のバイト範囲（変更・追加した行は `0..0`）
    pub bytes: ByteRange,
}

fn check(cx: &mut Cx, kind: Kind, amount: u64) -> Result<(), Error> {
    cx.check(kind, amount).map_err(|stop| {
        cx.report(stop.to_diagnostic());
        Error::Stopped(stop)
    })
}

fn report_stop(cx: &mut Cx, error: Error) -> Error {
    if let Error::Stopped(stop) = error {
        let diag = stop.to_diagnostic();
        if !cx.diag.iter().any(|item| item.code() == diag.code()) {
            cx.report(diag);
        }
    }
    error
}

fn slice(src: &[u8], range: ByteRange) -> Option<&[u8]> {
    let start = usize::try_from(range.start).ok()?;
    let end = usize::try_from(range.end).ok()?;
    src.get(start..end)
}

fn clean_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

fn format_line(points: [f64; 4]) -> String {
    let mut text = String::new();
    let [x1, y1, x2, y2] = points.map(clean_zero);
    let _ = writeln!(text, "{x1} {y1} {x2} {y2}");
    text
}

impl Codec for Lines {
    type File = LinesFile;

    const FORMAT: &'static str = "zumen_lines";

    const SIGNATURES: &'static [Signature] = &[Signature::Lines { lines: &[HEADER] }];

    fn read(src: &[u8], cx: &mut Cx) -> Result<LinesFile, Error> {
        check(cx, Kind::InputBytes, src.len() as u64)?;
        check(cx, Kind::Work, 1)?;
        let mut raw_rows: Vec<(usize, usize, usize)> = Vec::new();
        let mut pos = 0_usize;
        while pos < src.len() {
            let start = pos;
            let rel = src
                .get(pos..)
                .and_then(|rest| rest.iter().position(|&byte| byte == b'\n'));
            let (body_end, raw_end) = match rel {
                Some(offset) => (pos + offset, pos + offset + 1),
                None => (src.len(), src.len()),
            };
            raw_rows.push((start, body_end, raw_end));
            pos = raw_end;
        }
        let Some(&(first_start, first_body_end, first_raw_end)) = raw_rows.first() else {
            cx.report(Diagnostic::new(codes::FILE_INVALID));
            return Err(Error::Invalid);
        };
        let header_row = src.get(first_start..first_body_end).unwrap_or(&[]);
        if header_row.trim_ascii() != HEADER {
            cx.report(Diagnostic::new(codes::FILE_INVALID));
            return Err(Error::Invalid);
        }
        check(cx, Kind::DecodedBytes, src.len() as u64)?;
        let mut rows = Vec::with_capacity(raw_rows.len());
        rows.push(Row::Raw {
            raw: ByteRange {
                start: first_start as u64,
                end: first_raw_end as u64,
            },
        });
        let mut lines = Vec::new();
        for (index, &(start, body_end, raw_end)) in raw_rows.iter().skip(1).enumerate() {
            let line = index as u64 + 2;
            let body_range = ByteRange {
                start: start as u64,
                end: body_end as u64,
            };
            let raw_range = ByteRange {
                start: start as u64,
                end: raw_end as u64,
            };
            let body = src.get(start..body_end).unwrap_or(&[]);
            if body.trim_ascii().is_empty() {
                rows.push(Row::Raw { raw: raw_range });
                continue;
            }
            check(cx, Kind::Records, 1)?;
            check(cx, Kind::Work, 1)?;
            match numbers(body) {
                Some(points) => {
                    rows.push(Row::Line {
                        points,
                        line,
                        body: Some(body_range),
                        raw: Some(raw_range),
                    });
                    lines.push(Line {
                        points,
                        line,
                        bytes: body_range,
                    });
                }
                None => {
                    cx.report(
                        Diagnostic::new(codes::LINE_INVALID)
                            .with("line", line)
                            .at(Ref::at_bytes(body_range.start, body_range.end)),
                    );
                    rows.push(Row::Raw { raw: raw_range });
                }
            }
        }
        Ok(LinesFile {
            src: src.to_vec(),
            rows,
            lines,
        })
    }

    fn write(file: &LinesFile, out: &mut Vec<u8>, cx: &mut Cx) -> Result<(), Error> {
        check(cx, Kind::Work, 1)?;
        let mut staged = Vec::new();
        let has_header = matches!(file.rows.first(), Some(Row::Raw { .. }));
        if !has_header {
            let header_len = HEADER.len() as u64 + 1;
            check(cx, Kind::DecodedBytes, header_len)?;
            staged.extend_from_slice(HEADER);
            staged.push(b'\n');
        }
        for row in &file.rows {
            check(cx, Kind::Work, 1)?;
            match row {
                Row::Raw { raw } => {
                    let bytes = slice(&file.src, *raw).ok_or(Error::Invalid)?;
                    check(cx, Kind::DecodedBytes, bytes.len() as u64)?;
                    staged.extend_from_slice(bytes);
                }
                Row::Line { raw: Some(raw), .. } => {
                    let bytes = slice(&file.src, *raw).ok_or(Error::Invalid)?;
                    check(cx, Kind::DecodedBytes, bytes.len() as u64)?;
                    staged.extend_from_slice(bytes);
                }
                Row::Line {
                    points, raw: None, ..
                } => {
                    if !staged.is_empty() && !staged.ends_with(b"\n") {
                        check(cx, Kind::DecodedBytes, 1)?;
                        staged.push(b'\n');
                    }
                    let formatted = format_line(*points);
                    check(cx, Kind::DecodedBytes, formatted.len() as u64)?;
                    staged.extend_from_slice(formatted.as_bytes());
                }
            }
        }
        out.extend_from_slice(&staged);
        Ok(())
    }
}

/// 空白で区切った 4 つの有限の数
fn numbers(row: &[u8]) -> Option<[f64; 4]> {
    let text = core::str::from_utf8(row).ok()?;
    let mut values = text.split_ascii_whitespace().map(str::parse::<f64>);
    let mut out = [0.0; 4];
    for slot in &mut out {
        *slot = values.next()?.ok().filter(|value| value.is_finite())?;
    }
    values.next().is_none().then_some(out)
}

impl FileModel for LinesFile {
    fn record_count(&self) -> usize {
        self.lines.len()
    }

    fn record(&self, index: usize) -> Option<RecordInfo<'_>> {
        self.rows
            .iter()
            .filter_map(|row| match row {
                Row::Line { body, .. } => Some(RecordInfo {
                    kind: b"LINE",
                    bytes: *body,
                }),
                Row::Raw { .. } => None,
            })
            .nth(index)
    }
}

fn default_style() -> Style {
    Style {
        color: Inherit::Layer,
        line_type: Inherit::Layer,
        line_type_scale: 1.0,
        line_weight: Some(Inherit::Layer),
        transparency: Inherit::Layer,
    }
}

fn is_default_style(style: &Style) -> bool {
    style.color == Inherit::Layer
        && style.line_type == Inherit::Layer
        && style.line_type_scale == 1.0
        && matches!(style.line_weight, None | Some(Inherit::Layer))
        && style.transparency == Inherit::Layer
}

fn line_element(index: usize, points: [f64; 4]) -> Element<ModelPoint> {
    let space = SpaceId(0);
    let [x1, y1, x2, y2] = points;
    Element {
        // 図形の ID は、レジストリがレコードの番号で作る（`space/0/r<番号>`。ID の規則のバージョン 1）
        source: Ref::at_record(index as u64),
        layer: LayerId(0),
        style: default_style(),
        shape: Shape::Line {
            start: ModelPoint {
                space,
                x: x1,
                y: y1,
            },
            end: ModelPoint {
                space,
                x: x2,
                y: y2,
            },
        },
    }
}

impl Lift<Drawing2D> for LinesFile {
    fn lift(&self, cx: &mut Cx) -> Result<Drawing2D, Error> {
        check(cx, Kind::Elements, self.lines.len() as u64)?;
        check(cx, Kind::Work, (self.lines.len() as u64).saturating_add(1))?;
        let space = SpaceId(0);
        let elements: Vec<Element<ModelPoint>> = self
            .lines
            .iter()
            .enumerate()
            .map(|(index, line)| line_element(index, line.points))
            .collect();
        Ok(Drawing2D {
            spaces: vec![ModelSpace {
                id: space,
                unit: Unit::Millimeter,
                axes: Axes::EastNorth,
                order: (0..elements.len()).collect(),
                elements,
            }],
            layers: vec![Layer {
                id: LayerId(0),
                name: "0".to_string(),
                state: None,
                style: None,
                follows_placement: false,
                source: Ref::default(),
                description: None,
            }],
            ..Drawing2D::default()
        })
    }
}

fn transform_points(points: [f64; 4], affine: Affine) -> Option<[f64; 4]> {
    let [a, b, c, d, e, f] = affine.m;
    let [x1, y1, x2, y2] = points;
    let out = [
        a * x1 + b * y1 + c,
        d * x1 + e * y1 + f,
        a * x2 + b * y2 + c,
        d * x2 + e * y2 + f,
    ];
    out.iter().all(|v| v.is_finite()).then_some(out)
}

fn extract_line(placed: &Placed) -> Option<[f64; 4]> {
    let Placed::Model(element) = placed else {
        return None;
    };
    if element.layer != LayerId(0) || !is_default_style(&element.style) {
        return None;
    }
    let Shape::Line { start, end } = element.shape else {
        return None;
    };
    if start.space != SpaceId(0) || end.space != SpaceId(0) {
        return None;
    }
    let points = [start.x, start.y, end.x, end.y];
    points.iter().all(|v| v.is_finite()).then_some(points)
}

fn unsupported_edit(edit: &str, kind: &str) -> Diagnostic {
    Diagnostic::new(base_codes::CHANGE_EDIT_UNSUPPORTED)
        .with("edit", edit)
        .with("kind", kind)
        .with("format", Lines::FORMAT)
}

enum EditOutcome {
    /// 既存の行番号を指す（置き換え・変換）
    Row(usize),
    /// 末尾に追加した順番（0 始まり）
    Added(usize),
    /// 削除
    Removed,
}

impl Apply<Changes> for LinesFile {
    type Output = Vec<Applied>;

    fn apply(&mut self, changes: &Changes, cx: &mut Cx) -> Result<Vec<Applied>, Error> {
        check(cx, Kind::Work, 1)?;
        if let Some(expected) = changes.document {
            let untouched = !self.src.is_empty()
                && self.rows.iter().all(|row| match row {
                    Row::Raw { .. } => true,
                    Row::Line { raw, .. } => raw.is_some(),
                });
            let current = if untouched {
                Hash::document_checked(&self.src, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic());
                    Error::Stopped(stop)
                })?
            } else {
                let mut bytes = Vec::new();
                Lines::write(self, &mut bytes, cx)?;
                Hash::document_checked(&bytes, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic());
                    Error::Stopped(stop)
                })?
            };
            if current != expected {
                cx.report(Diagnostic::new(base_codes::CHANGE_DOCUMENT_STALE));
                return Err(Error::Rejected);
            }
        }

        // 現在の線分の公開 ID とハッシュの索引を作る
        let mut by_id: BTreeMap<String, (usize, usize, [f64; 4], Hash)> = BTreeMap::new();
        let mut line_index = 0_usize;
        for (row_index, row) in self.rows.iter().enumerate() {
            if let Row::Line { points, .. } = row {
                check(cx, Kind::Work, 1)?;
                check(cx, Kind::DecodedBytes, 64)?;
                let element = line_element(line_index, *points);
                let public_id = id::Namer::new("space/0").next(line_index, &element);
                let hash = Hash::element_checked(&element, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic());
                    Error::Stopped(stop)
                })?;
                by_id.insert(public_id, (line_index, row_index, *points, hash));
                line_index += 1;
            }
        }

        // すべての変更を先に検査し、1 つでも当てられなければ元の文書を変更せずに断る
        let mut replaced: BTreeMap<usize, [f64; 4]> = BTreeMap::new();
        let mut removed: BTreeSet<usize> = BTreeSet::new();
        let mut added: Vec<[f64; 4]> = Vec::new();
        let mut outcomes: Vec<EditOutcome> = Vec::with_capacity(changes.edits.len());
        let mut mutated_lines: BTreeSet<usize> = BTreeSet::new();
        let mut rejected = false;

        for edit in &changes.edits {
            check(cx, Kind::Work, 1)?;
            match edit {
                Edit::Replace { target, element } => {
                    let Some(&(idx, row_index, _, current_hash)) = by_id.get(&target.id) else {
                        cx.report(
                            Diagnostic::new(base_codes::CHANGE_ELEMENT_MISSING)
                                .with("id", target.id.as_str()),
                        );
                        rejected = true;
                        continue;
                    };
                    if current_hash != target.hash {
                        cx.report(
                            Diagnostic::new(base_codes::CHANGE_ELEMENT_STALE)
                                .with("id", target.id.as_str()),
                        );
                        rejected = true;
                        continue;
                    }
                    if !mutated_lines.insert(idx) {
                        cx.report(unsupported_edit("replace", "line"));
                        rejected = true;
                        continue;
                    }
                    let Some(points) = extract_line(element) else {
                        cx.report(unsupported_edit("replace", "element"));
                        rejected = true;
                        continue;
                    };
                    check(cx, Kind::DecodedBytes, 64)?;
                    replaced.insert(row_index, points);
                    outcomes.push(EditOutcome::Row(row_index));
                }
                Edit::Transform { target, transform } => {
                    let Some(&(idx, row_index, points, current_hash)) = by_id.get(&target.id)
                    else {
                        cx.report(
                            Diagnostic::new(base_codes::CHANGE_ELEMENT_MISSING)
                                .with("id", target.id.as_str()),
                        );
                        rejected = true;
                        continue;
                    };
                    if current_hash != target.hash {
                        cx.report(
                            Diagnostic::new(base_codes::CHANGE_ELEMENT_STALE)
                                .with("id", target.id.as_str()),
                        );
                        rejected = true;
                        continue;
                    }
                    if !mutated_lines.insert(idx) {
                        cx.report(unsupported_edit("transform", "line"));
                        rejected = true;
                        continue;
                    }
                    let Some(next) = transform_points(points, *transform) else {
                        cx.report(unsupported_edit("transform", "line"));
                        rejected = true;
                        continue;
                    };
                    check(cx, Kind::DecodedBytes, 64)?;
                    replaced.insert(row_index, next);
                    outcomes.push(EditOutcome::Row(row_index));
                }
                Edit::Copy { target, transform } => {
                    let Some(&(idx, _, points, current_hash)) = by_id.get(&target.id) else {
                        cx.report(
                            Diagnostic::new(base_codes::CHANGE_ELEMENT_MISSING)
                                .with("id", target.id.as_str()),
                        );
                        rejected = true;
                        continue;
                    };
                    if current_hash != target.hash {
                        cx.report(
                            Diagnostic::new(base_codes::CHANGE_ELEMENT_STALE)
                                .with("id", target.id.as_str()),
                        );
                        rejected = true;
                        continue;
                    }
                    if mutated_lines.contains(&idx) {
                        cx.report(unsupported_edit("copy", "line"));
                        rejected = true;
                        continue;
                    }
                    let Some(next) = transform_points(points, *transform) else {
                        cx.report(unsupported_edit("copy", "line"));
                        rejected = true;
                        continue;
                    };
                    check(cx, Kind::DecodedBytes, 64)?;
                    let add_index = added.len();
                    added.push(next);
                    outcomes.push(EditOutcome::Added(add_index));
                }
                Edit::Add { place, element } => {
                    if place != "space/0" {
                        cx.report(
                            Diagnostic::new(base_codes::CHANGE_ELEMENT_MISSING)
                                .with("id", place.as_str()),
                        );
                        rejected = true;
                        continue;
                    }
                    let Some(points) = extract_line(element) else {
                        cx.report(unsupported_edit("add", "element"));
                        rejected = true;
                        continue;
                    };
                    check(cx, Kind::DecodedBytes, 64)?;
                    let add_index = added.len();
                    added.push(points);
                    outcomes.push(EditOutcome::Added(add_index));
                }
                Edit::Remove { target } => {
                    let Some(&(idx, row_index, _, current_hash)) = by_id.get(&target.id) else {
                        cx.report(
                            Diagnostic::new(base_codes::CHANGE_ELEMENT_MISSING)
                                .with("id", target.id.as_str()),
                        );
                        rejected = true;
                        continue;
                    };
                    if current_hash != target.hash {
                        cx.report(
                            Diagnostic::new(base_codes::CHANGE_ELEMENT_STALE)
                                .with("id", target.id.as_str()),
                        );
                        rejected = true;
                        continue;
                    }
                    if !mutated_lines.insert(idx) {
                        cx.report(unsupported_edit("remove", "line"));
                        rejected = true;
                        continue;
                    }
                    removed.insert(row_index);
                    outcomes.push(EditOutcome::Removed);
                }
                other => {
                    cx.report(unsupported_edit(other.name(), "line"));
                    rejected = true;
                }
            }
        }

        if rejected {
            return Err(Error::Rejected);
        }

        // 新しい行の並びをステージングし、失敗しうる処理がすべて終わってから self へ反映する
        let row_budget = (self.rows.len().saturating_add(added.len()) as u64).saturating_mul(64);
        check(cx, Kind::DecodedBytes, row_budget)?;
        let mut next_rows = Vec::with_capacity(self.rows.len() + added.len());
        let mut next_lines = Vec::with_capacity(self.lines.len() + added.len());
        let mut row_to_new_line: BTreeMap<usize, usize> = BTreeMap::new();
        for (row_index, row) in self.rows.iter().enumerate() {
            check(cx, Kind::Work, 1)?;
            if removed.contains(&row_index) {
                continue;
            }
            if let Some(&new_points) = replaced.get(&row_index) {
                let new_idx = next_lines.len();
                row_to_new_line.insert(row_index, new_idx);
                next_rows.push(Row::Line {
                    points: new_points,
                    line: 0,
                    body: None,
                    raw: None,
                });
                next_lines.push(Line {
                    points: new_points,
                    line: 0,
                    bytes: ByteRange { start: 0, end: 0 },
                });
            } else {
                if let Row::Line {
                    points, line, body, ..
                } = row
                {
                    let new_idx = next_lines.len();
                    row_to_new_line.insert(row_index, new_idx);
                    next_lines.push(Line {
                        points: *points,
                        line: *line,
                        bytes: body.unwrap_or(ByteRange { start: 0, end: 0 }),
                    });
                }
                next_rows.push(row.clone());
            }
        }
        let added_base = next_lines.len();
        for points in added {
            check(cx, Kind::Work, 1)?;
            next_rows.push(Row::Line {
                points,
                line: 0,
                body: None,
                raw: None,
            });
            next_lines.push(Line {
                points,
                line: 0,
                bytes: ByteRange { start: 0, end: 0 },
            });
        }

        let mut applied = Vec::with_capacity(outcomes.len());
        for outcome in outcomes {
            check(cx, Kind::Work, 1)?;
            let target_idx = match outcome {
                EditOutcome::Row(row_index) => row_to_new_line.get(&row_index).copied(),
                EditOutcome::Added(offset) => Some(added_base + offset),
                EditOutcome::Removed => None,
            };
            match target_idx {
                Some(idx) => {
                    let line = next_lines.get(idx).ok_or(Error::Invalid)?;
                    let element = line_element(idx, line.points);
                    let hash = Hash::element_checked(&element, cx).map_err(|stop| {
                        cx.report(stop.to_diagnostic());
                        Error::Stopped(stop)
                    })?;
                    applied.push(Applied {
                        id: Some(format!("space/0/r{idx}")),
                        hash: Some(hash),
                    });
                }
                None => applied.push(Applied {
                    id: None,
                    hash: None,
                }),
            }
        }

        check(cx, Kind::Work, 1)?;
        self.rows = next_rows;
        self.lines = next_lines;
        Ok(applied)
    }
}

fn shape_kind<P>(shape: &Shape<P>) -> &'static str {
    match shape {
        Shape::Line { .. } => "line",
        Shape::Circle { .. } => "circle",
        Shape::Curve(_) => "curve",
        Shape::Polyline(_) => "polyline",
        Shape::Text(_) => "text",
        Shape::Formatted(_) => "formatted_text",
        Shape::Dimension(_) => "dimension",
        Shape::Leader(_) => "leader",
        Shape::Callout(_) => "callout",
        Shape::Table(_) => "table",
        Shape::Underlay(_) => "underlay",
        Shape::Symbol(_) => "symbol",
        Shape::Hatch(_) => "hatch",
        Shape::Point(_) => "point",
    }
}

fn unit_scale_to_mm(unit: Unit) -> (f64, bool) {
    match unit {
        Unit::Millimeter => (1.0, false),
        Unit::Centimeter => (10.0, false),
        Unit::Meter => (1000.0, false),
        Unit::Inch => (25.4, false),
        Unit::Foot => (304.8, false),
        Unit::Unknown => (1.0, true),
    }
}

impl Lower<Drawing2D> for Lines {
    fn lower(
        model: &Drawing2D,
        detail_limit: u64,
        cx: &mut Cx,
    ) -> Result<Lowered<LinesFile>, Error> {
        check(cx, Kind::Work, 1)?;
        let mut report = Report::new(detail_limit);
        let header_len = HEADER.len() as u64 + 1;
        check(cx, Kind::DecodedBytes, header_len)?;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(HEADER);
        bytes.push(b'\n');
        let mut rows = vec![Row::Raw {
            raw: ByteRange {
                start: 0,
                end: bytes.len() as u64,
            },
        }];
        let mut lines = Vec::new();
        let mut written_elements = 0_u64;

        for space in &model.spaces {
            check(cx, Kind::Work, 1)?;
            let place = id::space(space.id);
            let mut namer = id::Namer::new(&place);
            let mut public_ids = Vec::with_capacity(space.elements.len());
            for (index, element) in space.elements.iter().enumerate() {
                check(cx, Kind::Work, 1)?;
                public_ids.push(namer.next(index, element));
            }
            let (scale, unknown_unit) = unit_scale_to_mm(space.unit);
            let order: Vec<usize> = if space.order.is_empty() {
                (0..space.elements.len()).collect()
            } else {
                space.order.clone()
            };
            for index in order {
                let Some(element) = space.elements.get(index) else {
                    continue;
                };
                check(cx, Kind::Work, 1)?;
                let source = match public_ids.get(index) {
                    Some(public_id) => element.source.clone().with_id(public_id.as_str()),
                    None => element.source.clone(),
                };
                match &element.shape {
                    Shape::Line { start, end } => {
                        let points = [
                            start.x * scale,
                            start.y * scale,
                            end.x * scale,
                            end.y * scale,
                        ];
                        if !points.iter().all(|v| v.is_finite()) {
                            conversion::note(
                                &mut report,
                                Lines::FORMAT,
                                "line",
                                ConversionFidelity::Dropped,
                                &source,
                                0,
                                &["non_finite"],
                                cx,
                            )
                            .map_err(|error| report_stop(cx, error))?;
                            continue;
                        }
                        let mut reasons: Vec<&'static str> = Vec::new();
                        let layer_name = model
                            .layer(element.layer)
                            .map(|layer| layer.name.as_str())
                            .unwrap_or("");
                        if layer_name != "0" {
                            reasons.push("layer");
                        }
                        if !is_default_style(&element.style) {
                            reasons.push("style");
                        }
                        if unknown_unit {
                            reasons.push("unknown_unit");
                        }
                        check(cx, Kind::Elements, 1)?;
                        let formatted = format_line(points);
                        check(cx, Kind::DecodedBytes, formatted.len() as u64)?;
                        let start_offset = bytes.len() as u64;
                        bytes.extend_from_slice(formatted.as_bytes());
                        let raw_end = bytes.len() as u64;
                        let body_end = raw_end.saturating_sub(1);
                        let line_number = written_elements.saturating_add(2);
                        let body_range = ByteRange {
                            start: start_offset,
                            end: body_end,
                        };
                        let raw_range = ByteRange {
                            start: start_offset,
                            end: raw_end,
                        };
                        rows.push(Row::Line {
                            points,
                            line: line_number,
                            body: Some(body_range),
                            raw: Some(raw_range),
                        });
                        lines.push(Line {
                            points,
                            line: line_number,
                            bytes: body_range,
                        });
                        written_elements = written_elements.saturating_add(1);
                        if reasons.is_empty() {
                            report
                                .record("line", ConversionFidelity::Equivalent, &source, 1, cx)
                                .map_err(|error| report_stop(cx, error))?;
                        } else {
                            let fidelity = if unknown_unit {
                                ConversionFidelity::Approximated
                            } else {
                                ConversionFidelity::Drawn
                            };
                            conversion::note(
                                &mut report,
                                Lines::FORMAT,
                                "line",
                                fidelity,
                                &source,
                                1,
                                &reasons,
                                cx,
                            )
                            .map_err(|error| report_stop(cx, error))?;
                        }
                    }
                    other => {
                        conversion::note(
                            &mut report,
                            Lines::FORMAT,
                            shape_kind(other),
                            ConversionFidelity::Dropped,
                            &source,
                            0,
                            &["unsupported_shape"],
                            cx,
                        )
                        .map_err(|error| report_stop(cx, error))?;
                    }
                }
            }
        }

        let mut sheets = id::SheetNamer::default();
        for sheet in &model.sheets {
            check(cx, Kind::Work, 1)?;
            let place = sheets.next(sheet);
            let mut namer = id::Namer::new(&place);
            for (index, element) in sheet.elements.iter().enumerate() {
                check(cx, Kind::Work, 1)?;
                let public_id = namer.next(index, element);
                let source = element.source.clone().with_id(public_id.as_str());
                conversion::note(
                    &mut report,
                    Lines::FORMAT,
                    shape_kind(&element.shape),
                    ConversionFidelity::Dropped,
                    &source,
                    0,
                    &["paper_space"],
                    cx,
                )
                .map_err(|error| report_stop(cx, error))?;
            }
        }

        check(cx, Kind::DecodedBytes, bytes.len() as u64)?;
        let report = report.finish(cx).map_err(|error| report_stop(cx, error))?;
        let file = LinesFile {
            src: bytes.clone(),
            rows,
            lines,
        };
        Ok(Lowered {
            file,
            bytes,
            elements: written_elements,
            report,
        })
    }
}

/// wasm のモジュールが出す、プラグインを登録する関数。JavaScript のラッパーが、読み込んだときに呼ぶ
// API の関数の名前で出すために no_mangle を使う。ワークスペースで禁じた unsafe を、この関数でだけ許す
#[cfg(target_family = "wasm")]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn zm_plugin_init() {
    let _ = zumen_abi1::install(PLUGINS);
}
