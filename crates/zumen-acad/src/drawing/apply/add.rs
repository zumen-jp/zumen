//! 図面モデルの実寸の空間と用紙の要素を、表の新しい図形として足す（決定 0155）。実寸の空間の要素は
//! モデル空間に、用紙の要素は、その用紙のほかの図形と同じ所（今のレイアウトのペーパー空間か、ほかの
//! レイアウトのペーパー空間のブロック）に足す。
//!
//! 足す図形は、レイヤ・線種・文字スタイル・ブロックを名前で指す。指す定義が図面になければ足さない。
//! R13 以降の DXF は、最初の図形にも DXF Reference の並びでサブクラスマーカー（100）を書く。ハンドルは、表のどのハンドル
//! よりも大きく、ヘッダーの HANDSEED より小さくない値から順に付ける。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::{Encoder, Frame, contents, nonnegative, positive, real, turned};
use crate::db::{AcadDb, Data, Object, Origin, Section, Value};
use crate::drawing::{BLOCK, Charset, Home, mtext};
use zumen_base::Ref;
use zumen_drawing::{
    Attribute, ColorSystem, Drawing2D, Edge, Element, Fit, Flow, FormattedText, HeightMeaning,
    Horizontal, Inherit, LayerId, Leader, LineTypeId, LineWeight, Placement, PointLook, Polyline,
    Rotation, Shape, Style, Symbol, Text, Vertical,
};

mod hatch;
pub(super) mod symbol;

/// 足す図形
pub(crate) struct Record {
    pub(crate) kind: &'static [u8],
    /// ハンドルと所有者の後の値
    pub(crate) values: Vec<Value>,
    /// 置き場所
    pub(crate) home: Home,
    /// 図形の後に続き、図形が所有するレコード（ATTRIB と SEQEND）。種類と、ハンドルと所有者の後の値
    pub(crate) followers: Vec<(&'static [u8], Vec<Value>)>,
    /// 足した図形をリアクター（102 `{ACAD_REACTORS` の 330）として書く、注記の MTEXT のハンドル（決定 0191）
    pub(crate) annotation: Option<u64>,
}

impl Record {
    /// 主の図形と、続く ATTRIB・SEQEND のレコードの数。
    pub(crate) fn count(&self) -> u64 {
        (self.followers.len() as u64).saturating_add(1)
    }
}

/// 書き戻す先
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Target {
    /// DXF。HANDSEED は表の `$HANDSEED` にある
    Dxf,
    /// DWG と、ヘッダーの HANDSEED。DWG に足す図形は、まだ線の太さと RGB の色を持てない（決定 0079）
    Dwg(Option<u64>),
}

/// 足す図形のレコードを組むための、表の決まり
pub(crate) struct Born {
    /// モデル空間のブロックのレコードのハンドル。ブロックのレコードを持たない図面なら `None`
    owner: Option<u64>,
    /// 図形がサブクラスマーカー（100）を持つ表か
    markers: bool,
    /// バージョン（`$ACADVER`）。なければ空
    version: Vec<u8>,
    /// 文字の値の符号化（決定 0192）
    encoder: Encoder,
    target: Target,
    /// 表（LAYER・LTYPE・STYLE・BLOCK_RECORD・DIMSTYLE）ごとの、定義の名前。小文字にした名前から引く
    names: Arc<BTreeMap<&'static [u8], BTreeMap<String, String>>>,
    /// レイヤと線種の名前
    layers: BTreeMap<LayerId, String>,
    line_types: BTreeMap<LineTypeId, String>,
    /// 図面モデルに定義のあるブロック。BLOCK_RECORD の表がない古い DXF も、BLOCKS の定義で確かめる
    blocks: Arc<BTreeMap<String, String>>,
    /// 最初に付けるハンドル。表がハンドルを持たなければ `None`
    next: Option<u64>,
    /// ENDBLK を持つブロックのレコードのハンドル。BLOCKS の所に足す図形は、その ENDBLK の前に置く
    ends: BTreeSet<u64>,
    /// 引出線の注記にできる MTEXT。出所から引く（決定 0185）
    annotations: BTreeMap<Ref, Annotation>,
}

/// 引出線の注記にできる MTEXT
struct Annotation {
    handle: u64,
    /// 所有者のブロックのレコード
    owner: Option<u64>,
    /// 文字の高さ（40）と、枠の幅（41）
    height: f64,
    width: f64,
}

/// 名前で指す定義の表
pub(in crate::drawing) const NAMED_TABLES: [&[u8]; 5] =
    [b"LAYER", b"LTYPE", b"STYLE", b"BLOCK_RECORD", b"DIMSTYLE"];

impl Born {
    pub(super) fn new(db: &AcadDb, drawing: &Drawing2D, charset: Charset, target: Target) -> Self {
        let name = |object: &Object| match object.first(2) {
            Some(Data::Text(name)) => charset.decode(name),
            _ => None,
        };
        let mut names: BTreeMap<&'static [u8], BTreeMap<String, String>> = BTreeMap::new();
        let mut owner = None;
        for object in db.objects() {
            let Some(table) = NAMED_TABLES.iter().find(|table| object.kind == **table) else {
                continue;
            };
            let Some(name) = name(object) else {
                continue;
            };
            if *table == b"BLOCK_RECORD" && name.eq_ignore_ascii_case("*Model_Space") {
                owner = object.handle();
            }
            names
                .entry(table)
                .or_default()
                .insert(name.to_lowercase(), name);
        }
        let version = match db.variable(b"$ACADVER").and_then(<[Value]>::first) {
            Some(Value {
                data: Data::Text(text),
                ..
            }) => text.trim_ascii().to_vec(),
            _ => Vec::new(),
        };
        // R13 以降の DXF は、モデル空間に図形がなくてもサブクラスマーカーが要る。
        let markers = (target == Target::Dxf && version.as_slice() >= b"AC1012")
            || db
                .objects()
                .iter()
                .filter(|object| object.section == Section::Entities)
                .any(|object| object.values.iter().any(|value| value.code == 100));
        let seed = handle_seed(db, target);
        let next = next_handle(db, seed);
        let ends = db
            .objects()
            .iter()
            .filter(|object| object.kind == b"ENDBLK")
            .filter_map(Object::owner)
            .collect();
        let annotations = db
            .objects()
            .iter()
            .filter(|object| object.kind == b"MTEXT")
            .filter_map(|object| {
                let real = |code| match object.first(code) {
                    Some(Data::Real(value)) => Some(*value),
                    _ => None,
                };
                let annotation = Annotation {
                    handle: object.handle()?,
                    owner: object.owner(),
                    height: real(40)?,
                    width: real(41).unwrap_or(0.0),
                };
                Some((crate::drawing::source(object), annotation))
            })
            .collect();
        let mut layers: BTreeMap<LayerId, String> = drawing
            .layers
            .iter()
            .map(|layer| (layer.id, layer.name.clone()))
            .collect();
        if !layers.values().any(|name| name.eq_ignore_ascii_case("0")) {
            let zero = LayerId(
                layers
                    .keys()
                    .next_back()
                    .map_or(0, |id| id.0.saturating_add(1)),
            );
            layers.insert(zero, "0".to_owned());
        }
        Born {
            ends,
            annotations,
            owner,
            markers,
            version,
            encoder: Encoder::new(charset),
            target,
            names: Arc::new(names),
            layers,
            line_types: drawing
                .line_types
                .iter()
                .map(|line_type| (line_type.id, line_type.name.clone()))
                .collect(),
            blocks: Arc::new(
                drawing
                    .symbols
                    .iter()
                    .filter(|symbol| symbol.key.namespace == BLOCK)
                    .map(|symbol| (symbol.key.name.to_lowercase(), symbol.key.name.clone()))
                    .collect(),
            ),
            next,
        }
    }

    /// 1 オブジェクトの追加・スタイル変更のために、必要な名前の表だけから作る
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn single(
        owner: Option<u64>,
        markers: bool,
        version: Vec<u8>,
        charset: Charset,
        target: Target,
        names: Arc<BTreeMap<&'static [u8], BTreeMap<String, String>>>,
        layers: BTreeMap<LayerId, String>,
        line_types: BTreeMap<LineTypeId, String>,
        blocks: Arc<BTreeMap<String, String>>,
        next: Option<u64>,
    ) -> Self {
        Born {
            owner,
            markers,
            version,
            encoder: Encoder::new(charset),
            target,
            names,
            layers,
            line_types,
            blocks,
            next,
            ends: BTreeSet::new(),
            annotations: BTreeMap::new(),
        }
    }

    /// `BLOCKS` セクションに `ENDBLK` を持つブロックのレコードのハンドル集合を設定する
    pub(crate) fn with_ends(mut self, ends: BTreeSet<u64>) -> Self {
        self.ends = ends;
        self
    }

    /// 表の `table` の、名前 `name` の定義を指す値。名前は大文字と小文字を区別せずに引き、定義の名前を書く。
    /// 定義がなければ `None`。DXF で定義がないときは名前だけで指すが、文字スタイルと寸法スタイルは既定の
    /// Standard に限る
    pub(super) fn named(&self, code: i16, table: &[u8], name: &str) -> Option<Value> {
        let name = match self.names.get(table) {
            Some(names) => names.get(&name.to_lowercase())?,
            None if self.target == Target::Dxf
                && ((table != b"STYLE" && table != b"DIMSTYLE")
                    || name.eq_ignore_ascii_case("Standard")) =>
            {
                name
            }
            None => return None,
        };
        self.string(code, name)
    }

    /// 文字の値。2007 より前のバージョンは、コード・ページで符号化する。表せない文字があれば `None`（決定 0192）
    fn string(&self, code: i16, value: &str) -> Option<Value> {
        Some(Value {
            code,
            data: Data::Text(self.encoder.encode(value)?),
        })
    }

    /// 書き戻す文字の符号化
    pub(crate) fn encoder(&self) -> &Encoder {
        &self.encoder
    }

    pub(super) fn version(&self) -> &[u8] {
        &self.version
    }

    /// DXF か DWG のバージョンが `release` 以後か
    pub(crate) fn since(&self, release: &[u8]) -> bool {
        self.version.as_slice() >= release
    }

    /// モデル空間の図形の置き場所
    /// 次に足すレコードのハンドル。ハンドルを持たない図面なら `None`
    pub(crate) fn next_handle(&self) -> Option<u64> {
        self.next
    }

    pub(crate) fn model(&self) -> Home {
        Home {
            owner: self.owner,
            blocks: false,
            paper: false,
        }
    }

    /// 要素を、座標の対応 `frame` で `home` に足す図形。表せない要素なら `None`
    pub(crate) fn record<P: Copy>(
        &self,
        element: &Element<P>,
        frame: &impl Frame<P>,
        home: Home,
        index: u64,
    ) -> Option<Record> {
        self.build(element, frame, home, index, false)
    }

    /// 同じ変更の一覧で新しく作るブロック（まだ ENDBLK を持たない）の中に要素を足す図形
    pub(in crate::drawing::apply) fn record_in_new_block<P: Copy>(
        &self,
        element: &Element<P>,
        frame: &impl Frame<P>,
        home: Home,
        index: u64,
    ) -> Option<Record> {
        self.build(element, frame, home, index, true)
    }

    /// `home` が BLOCKS の所なら、所有者のブロックが ENDBLK を持つか
    pub(in crate::drawing::apply) fn home_ready(&self, home: Home) -> bool {
        !home.blocks || home.owner.is_some_and(|owner| self.ends.contains(&owner))
    }

    /// サブクラスマーカー（100）を書く表か
    pub(in crate::drawing::apply) fn has_markers(&self) -> bool {
        self.markers
    }

    /// [`Born::record`]。`new_block` なら、所有者は同じ変更の一覧で足すブロックのレコードで、まだ ENDBLK を
    /// 持たない（[`symbol`]）
    fn build<P: Copy>(
        &self,
        element: &Element<P>,
        frame: &impl Frame<P>,
        home: Home,
        index: u64,
        new_block: bool,
    ) -> Option<Record> {
        // 足す図形のハンドルと、その次の HANDSEED を、飽和させずに付けられることを先に確かめる。
        let count = match &element.shape {
            Shape::Symbol(symbol) if !symbol.attributes.is_empty() => {
                (symbol.attributes.len() as u64).checked_add(2)?
            }
            _ => 1,
        };
        self.next?.checked_add(index)?.checked_add(count)?;
        // BLOCKS の所に足す図形は、所有者のブロックの ENDBLK の前に置く。DWG は、その図形に 67 を持たない
        if home.blocks && !new_block && !home.owner.is_some_and(|owner| self.ends.contains(&owner))
        {
            return None;
        }
        let paper = home.paper && !(home.blocks && self.dwg());
        let mut values = self.entity(element.layer, &element.style, paper)?;
        let mut followers = Vec::new();
        let mut annotation = None;
        let kind = match &element.shape {
            Shape::Line { start, end } | Shape::Curve(Edge::Line { start, end }) => {
                values.push(text(100, "AcDbLine"));
                point(&mut values, frame, 10, start)?;
                point(&mut values, frame, 11, end)?;
                b"LINE".as_slice()
            }
            Shape::Circle { center, radius } => {
                values.push(text(100, "AcDbCircle"));
                point(&mut values, frame, 10, center)?;
                values.push(real(40, positive(frame, radius)?)?);
                b"CIRCLE"
            }
            Shape::Curve(Edge::Arc {
                center,
                radius,
                start,
                end,
                counterclockwise,
            }) => {
                let (start, end) = turned(*start, *end, *counterclockwise);
                values.push(text(100, "AcDbCircle"));
                point(&mut values, frame, 10, center)?;
                values.push(real(40, positive(frame, radius)?)?);
                values.push(text(100, "AcDbArc"));
                values.push(real(50, start)?);
                values.push(real(51, end)?);
                b"ARC"
            }
            Shape::Curve(Edge::Elliptic {
                center,
                major,
                ratio,
                start,
                end,
                counterclockwise,
            }) => {
                if !self.version.is_empty() && !self.since(b"AC1012") {
                    return None;
                }
                let (start, end) = turned(*start, *end, *counterclockwise);
                let [x, y] = frame.point(center)?;
                let [end_x, end_y] = frame.point(major)?;
                let axis = [end_x - x, end_y - y];
                if axis == [0.0, 0.0] || !(*ratio > 0.0 && *ratio <= 1.0) {
                    return None;
                }
                values.push(text(100, "AcDbEllipse"));
                point(&mut values, frame, 10, center)?;
                values.extend([real(11, axis[0])?, real(21, axis[1])?, real(31, 0.0)?]);
                values.push(real(40, *ratio)?);
                values.push(real(41, start.to_radians())?);
                values.push(real(42, end.to_radians())?);
                b"ELLIPSE"
            }
            Shape::Curve(Edge::Spline(spline)) => {
                if !self.version.is_empty() && !self.since(b"AC1012") {
                    return None;
                }
                values.push(text(100, "AcDbSpline"));
                // フラグ（70）には、ノットの取り方があれば、フィット点で決まること（1024）とそのビットも立てる
                let flags = super::spline_flags(8, spline) | super::knot_flags(spline);
                // フィット点で決まるものは、制御点を書かず、読む側が求め直す。フィット許容差がなければ、
                // AutoCAD の既定の値とする
                if super::fitted(spline) {
                    let defined = super::fit_values(frame, spline)?;
                    values.push(int(70, flags));
                    values.push(int(71, i64::from(spline.degree)));
                    values.extend([int(72, 0), int(73, 0)]);
                    values.push(int(74, i64::try_from(spline.fit.len()).ok()?));
                    values.push(real(44, spline.fit_tolerance.unwrap_or(1e-10))?);
                    values.extend(defined);
                } else {
                    if !super::controlled(spline) {
                        return None;
                    }
                    let defined = super::spline_values(frame, spline)?;
                    // 平面のフラグ（8）を立てる
                    values.push(int(70, flags));
                    values.push(int(71, i64::from(spline.degree)));
                    values.push(int(72, i64::try_from(spline.knots.len()).ok()?));
                    values.push(int(73, i64::try_from(spline.control.len()).ok()?));
                    values.push(int(74, 0));
                    // DXF Reference「SPLINE」: ノットと制御点の許容差の既定値。DWG はどちらも持つ
                    values.extend([real(42, 1e-7)?, real(43, 1e-7)?]);
                    if let Some(tolerance) = spline.fit_tolerance {
                        values.push(real(44, tolerance)?);
                    }
                    values.extend(defined);
                }
                b"SPLINE"
            }
            Shape::Polyline(line) => {
                if !self.version.is_empty() && !self.since(b"AC1014") {
                    return None;
                }
                values.push(text(100, "AcDbPolyline"));
                lwpolyline(&mut values, frame, line)?;
                b"LWPOLYLINE"
            }
            Shape::Hatch(hatch) => {
                self.hatching(&mut values, frame, hatch)?;
                b"HATCH"
            }
            Shape::Text(lettering) => {
                let vertical = self.lettering(&mut values, frame, lettering, "dxf.TEXT.40")?;
                values.push(text(100, "AcDbText"));
                if vertical != 0 {
                    values.push(int(73, vertical));
                }
                b"TEXT"
            }
            Shape::Formatted(text) => {
                self.formatting(&mut values, frame, text)?;
                b"MTEXT"
            }
            Shape::Symbol(symbol) => {
                followers = self.placing(&mut values, frame, symbol, element.layer, home)?;
                b"INSERT"
            }
            Shape::Leader(leader) => {
                annotation = self.leading(&mut values, frame, leader, home)?;
                b"LEADER"
            }
            // POINT（DXF Reference「POINT」）。見え方は文書の点の表し方に従うので、既定義のマーカーの点と作図の補助の
            // 点は足さない。X 軸の角度（50）は 0 でなければ書く（決定 0183）
            Shape::Point(dot) => {
                if dot.look != PointLook::Document || dot.construction {
                    return None;
                }
                values.push(text(100, "AcDbPoint"));
                point(&mut values, frame, 10, &dot.position)?;
                if dot.rotation != 0.0 {
                    values.push(real(50, dot.rotation)?);
                }
                b"POINT"
            }
            _ => return None,
        };
        if !self.markers {
            values.retain(|value| value.code != 100);
        }
        if !self.markers {
            for (_, values) in &mut followers {
                values.retain(|value| value.code != 100);
            }
        }
        Some(Record {
            kind,
            values,
            home,
            followers,
            annotation,
        })
    }

    /// LEADER（DXF Reference「LEADER」）の値（決定 0177・0185）。DXF Reference の並びで書く。鉤の線を持たず
    /// （75 = 0）、X 軸の向き（211）は (1, 0, 0)、ずれ（212・213）は 0 とする。注記がなければ 73 = 3 とし、注記の
    /// 大きさ（40・41）は 1 とする。注記は、同じブロックのレコードが持つ MTEXT だけを指し（73 = 0、340）、注記の
    /// 大きさはその文字の高さ（40）と枠の幅（41）とする（推定。AutoCAD は開くときに求め直す）。注記の MTEXT の
    /// ハンドルを返し、[`Born::push`] がその MTEXT にリアクター（102 `{ACAD_REACTORS`）を書く（決定 0191）。矢印（71）
    /// は、DXF では寸法スタイルに従うなら書かない。DWG の LEADER は矢印のフラグを必ず持つので、寸法スタイルに従う
    /// 矢印は DWG に足さない。LEADER を持たない R12 の DXF にも足さない
    fn leading<P>(
        &self,
        values: &mut Vec<Value>,
        frame: &impl Frame<P>,
        leader: &Leader<P>,
        home: Home,
    ) -> Option<Option<u64>> {
        if !self.version.is_empty() && !self.since(b"AC1012") {
            return None;
        }
        if leader.path.len() < 2 || (self.dwg() && leader.arrow.is_none()) {
            return None;
        }
        let annotation = match &leader.annotation {
            Some(source) => {
                let found = self.annotations.get(source)?;
                (found.owner.is_some() && found.owner == home.owner).then_some(found)?;
                Some(found)
            }
            None => None,
        };
        values.push(text(100, "AcDbLeader"));
        values.push(self.named(3, b"DIMSTYLE", &leader.style)?);
        if let Some(arrow) = leader.arrow {
            values.push(int(71, i64::from(arrow)));
        }
        values.push(int(72, i64::from(leader.spline)));
        let (kind, height, width) =
            annotation.map_or((3, 1.0, 1.0), |found| (0, found.height, found.width));
        values.extend([int(73, kind), int(74, 1), int(75, 0)]);
        values.extend([real(40, height)?, real(41, width)?]);
        values.push(int(76, i64::try_from(leader.path.len()).ok()?));
        for at in &leader.path {
            point(values, frame, 10, at)?;
        }
        if let Some(found) = annotation {
            values.push(Value {
                code: 340,
                data: Data::Handle(found.handle),
            });
        }
        values.extend([real(211, 1.0)?, real(221, 0.0)?, real(231, 0.0)?]);
        values.extend([real(212, 0.0)?, real(222, 0.0)?, real(232, 0.0)?]);
        values.extend([real(213, 0.0)?, real(223, 0.0)?, real(233, 0.0)?]);
        Some(annotation.map(|found| found.handle))
    }

    /// DWG に書き戻すか
    fn dwg(&self) -> bool {
        matches!(self.target, Target::Dwg(_))
    }

    /// 図形に共通の値（DXF Reference「Common Group Codes for Entities」）。サブクラスマーカー・ペーパー空間のフラグ（`paper`
    /// なら 67 = 1）・レイヤ・線種・色・線幅・線種の倍率
    pub(super) fn entity(&self, layer: LayerId, style: &Style, paper: bool) -> Option<Vec<Value>> {
        let mut values = vec![text(100, "AcDbEntity")];
        if paper {
            values.push(int(67, 1));
        }
        values.push(self.layer_value(layer)?);
        values.extend(self.style_values(style, &[6, 62, 420, 430, 370, 48, 440], false)?);
        Some(values)
    }

    /// 指定されたレイヤだけを検証する
    pub(super) fn layer_value(&self, layer: LayerId) -> Option<Value> {
        let layer = self.layers.get(&layer)?;
        self.named(8, b"LAYER", layer)
    }

    /// 表の文字に明示する、既存の実線の線種。
    pub(super) fn continuous_line_type(&self) -> Option<LineTypeId> {
        self.line_types
            .iter()
            .find_map(|(id, name)| name.eq_ignore_ascii_case("Continuous").then_some(*id))
    }

    /// 線種を名前で指す値（`code`）。表に定義がなければ `None`
    pub(crate) fn line_type_value(&self, code: i16, line_type: LineTypeId) -> Option<Value> {
        let name = self.line_types.get(&line_type)?;
        self.named(code, b"LTYPE", name)
    }

    /// 書き戻す先
    pub(crate) fn target(&self) -> Target {
        self.target
    }

    /// 文字の値。2007 より前のバージョンのコード・ページで表せない文字を書くなら `None`
    pub(crate) fn text_value(&self, code: i16, value: &str) -> Option<Value> {
        self.string(code, value)
    }

    /// DXF のバージョンが `release` 以後か。DWG なら真
    pub(crate) fn dxf_since(&self, release: &[u8]) -> bool {
        self.target != Target::Dxf || self.since(release)
    }

    /// 指定されたフィールドだけを検証し、共通の値にする。`existing` は今ある図形のスタイルの変更か。DWG は、既存の図形の線幅と RGB のほか、
    /// R2010 以降に追加する図形の ByBlock の線幅と透過性を書ける。
    pub(super) fn style_values(
        &self,
        style: &Style,
        changed: &[i16],
        existing: bool,
    ) -> Option<Vec<Value>> {
        let writes = self.target == Target::Dxf || existing;
        let added_dwg = !existing && matches!(self.target, Target::Dwg(_)) && self.since(b"AC1024");
        let mut values = Vec::new();
        if changed.contains(&6) {
            match style.line_type {
                Inherit::Layer => {}
                Inherit::Block => values.push(text(6, "ByBlock")),
                Inherit::Own(id) => {
                    let name = self.line_types.get(&id)?;
                    values.push(self.named(6, b"LTYPE", name)?);
                }
            }
        }
        if changed.contains(&62) {
            let mut rgb = None;
            match style.color {
                Inherit::Layer => {}
                Inherit::Block => values.push(int(62, 0)),
                Inherit::Own(color) => {
                    match color.code {
                        Some(code)
                            if code.system == ColorSystem::Aci
                                && (1..=255).contains(&code.value) =>
                        {
                            values.push(int(62, i64::from(code.value)));
                        }
                        Some(_) => return None,
                        None if color.rgb.is_none() => return None,
                        None => {}
                    }
                    rgb = color.rgb;
                }
            }
            if let Some([r, g, b]) = rgb {
                if !(writes && self.since(b"AC1018")) {
                    return None;
                }
                values.push(int(420, i64::from(u32::from_be_bytes([0, r, g, b]))));
            }
        }
        if changed.contains(&370) {
            match style.line_weight {
                None | Some(Inherit::Layer) => {}
                Some(Inherit::Block) if added_dwg => values.push(int(370, -2)),
                Some(weight) if writes && self.since(b"AC1015") => {
                    values.push(int(370, line_weight(weight)?));
                }
                Some(_) => return None,
            }
        }
        if changed.contains(&48) && style.line_type_scale != 1.0 {
            values.push(real(48, nonzero_positive(style.line_type_scale)?)?);
        }
        // 新規表の表示部品は、R2010 からの図形色の透過性（440）に ByBlock を書く。
        if changed.contains(&440) && style.transparency != Inherit::Layer {
            if added_dwg && style.transparency == Inherit::Block {
                values.push(int(440, 0x0100_0000));
            } else {
                return None;
            }
        }
        // 元の順に合わせ、色の RGB を線種の倍率の後に並べる
        if let Some(position) = values.iter().position(|value| value.code == 420) {
            let rgb = values.remove(position);
            values.push(rgb);
        }
        Some(values)
    }

    /// TEXT と ATTRIB（DXF Reference「TEXT」「ATTRIB」）の、文字のサブクラス（AcDbText）の値。高さの意味が `meaning`
    /// のものに限る。位置合わせが左の基準線でなければ、11 を基点とし、10 も同じ点にする。10 は位置合わせから
    /// 決まる点で、読み直すときに使わず、AutoCAD は図面を開き直すと決め直す。垂直の位置合わせ（TEXT は 73、
    /// ATTRIB は 74）は、後のサブクラスに書くので、値を返す
    fn lettering<P>(
        &self,
        values: &mut Vec<Value>,
        frame: &impl Frame<P>,
        lettering: &Text<P>,
        meaning: &'static str,
    ) -> Option<i64> {
        if lettering.height.meaning != HeightMeaning::Declared(meaning.into()) {
            return None;
        }
        let style = self.named(7, b"STYLE", &lettering.style)?;
        let content = &lettering.content;
        // DXF の値は 1 行なので、改行は書けない
        if content.contains(['\n', '\r']) {
            return None;
        }
        let width = nonzero_positive(lettering.width_factor)?;
        let (first, second, horizontal, vertical) = match &lettering.placement {
            Placement::Anchor {
                point,
                horizontal,
                vertical,
            } => {
                let horizontal = match horizontal {
                    Horizontal::Left => 0,
                    Horizontal::Center => 1,
                    Horizontal::Right => 2,
                    Horizontal::Middle => 4,
                };
                let vertical = match vertical {
                    Vertical::Baseline => 0,
                    Vertical::Bottom => 1,
                    Vertical::Middle => 2,
                    Vertical::Top => 3,
                };
                let aligned = (horizontal, vertical) != (0, 0);
                (point, aligned.then_some(point), horizontal, vertical)
            }
            Placement::Between { first, second, fit } => {
                let horizontal = match fit {
                    Fit::Aligned => 3,
                    Fit::Fit => 5,
                };
                (first, Some(second), horizontal, 0)
            }
        };
        values.push(text(100, "AcDbText"));
        point(values, frame, 10, first)?;
        values.push(real(40, positive(frame, &lettering.height.value)?)?);
        values.push(self.string(1, content)?);
        if lettering.rotation != 0.0 {
            values.push(real(50, lettering.rotation)?);
        }
        if width != 1.0 {
            values.push(real(41, width)?);
        }
        if lettering.oblique != 0.0 {
            values.push(real(51, lettering.oblique)?);
        }
        values.push(style);
        let flags = i64::from(lettering.backward) * 2 + i64::from(lettering.upside_down) * 4;
        if flags != 0 {
            values.push(int(71, flags));
        }
        if horizontal != 0 {
            values.push(int(72, horizontal));
        }
        if let Some(second) = second {
            point(values, frame, 11, second)?;
        }
        Some(vertical)
    }

    /// MTEXT（DXF Reference「MTEXT」）の値。高さの意味が MTEXT の高さ（`dxf.MTEXT.40`）で、背景を持たず、
    /// 区間が内容を解釈し直した区間と合うものに限る。向きは、DXF では元の形（50 の度か、11・21 の向き）で、
    /// DWG では 11・21 の向きで書く。DWG に足す MTEXT は角度（50）を持てないので、0 でない角度の MTEXT は DWG に
    /// 足さない。DWG から読む MTEXT は、どれも向きを持つ。
    /// 枠の高さ（46）は、DWG には R2010 からだけ書き、R2010 からは、なくても 0 を書く
    fn formatting<P>(
        &self,
        values: &mut Vec<Value>,
        frame: &impl Frame<P>,
        lettering: &FormattedText<P>,
    ) -> Option<()> {
        if !self.version.is_empty() && !self.since(b"AC1012") {
            return None;
        }
        if lettering.height.meaning != HeightMeaning::Declared("dxf.MTEXT.40".into())
            || lettering.background.is_some()
            || lettering.spans != mtext::spans(&lettering.content, &|value| frame.lifted(value))
        {
            return None;
        }
        let dwg = self.dwg();
        let style = self.named(7, b"STYLE", &lettering.style)?;
        let row = match lettering.vertical {
            Vertical::Top => 0,
            Vertical::Middle => 1,
            Vertical::Bottom => 2,
            Vertical::Baseline => return None,
        };
        let column = match lettering.horizontal {
            Horizontal::Left => 1,
            Horizontal::Center => 2,
            Horizontal::Right => 3,
            Horizontal::Middle => return None,
        };
        let flow = match lettering.flow {
            Flow::LeftToRight => 1,
            Flow::TopToBottom => 3,
            Flow::ByStyle => 5,
        };
        let spacing = nonzero_positive(lettering.line_spacing.factor)?;
        if !(0.25..=4.0).contains(&spacing) {
            return None;
        }
        values.push(text(100, "AcDbMText"));
        point(values, frame, 10, &lettering.point)?;
        values.push(real(40, positive(frame, &lettering.height.value)?)?);
        let width = match &lettering.width {
            Some(width) => positive(frame, width)?,
            None => 0.0,
        };
        values.push(real(41, width)?);
        // R2010 からの DWG は、枠の高さを必ず持ち、内容に合わせるなら 0 とする
        let since_r2010 = self.since(b"AC1024");
        match &lettering.frame_height {
            Some(_) if dwg && !since_r2010 => return None,
            Some(height) => values.push(real(46, positive(frame, height)?)?),
            None if dwg && since_r2010 => values.push(real(46, 0.0)?),
            None => {}
        }
        values.push(int(71, row * 3 + column));
        values.push(int(72, flow));
        values.push(text(1, ""));
        contents(values, &lettering.content, &self.encoder)?;
        values.push(style);
        let direction = match lettering.rotation {
            Rotation::Direction(direction) => Some(direction),
            // 角度を向きにするには三角関数が要るので、DWG には 0 の角度だけを、X 軸の向きとして書く
            Rotation::Angle(angle) if dwg => {
                if angle != 0.0 {
                    return None;
                }
                Some([1.0, 0.0])
            }
            Rotation::Angle(angle) => {
                if angle != 0.0 {
                    // ファイルの 50 は度（#882）
                    values.push(real(50, angle)?);
                }
                None
            }
        };
        if let Some([x, y]) = direction {
            if [x, y] == [0.0, 0.0] {
                return None;
            }
            values.extend([real(11, x)?, real(21, y)?, real(31, 0.0)?]);
        }
        values.push(int(73, if lettering.line_spacing.exact { 2 } else { 1 }));
        values.push(real(44, spacing)?);
        Some(())
    }

    /// INSERT（DXF Reference「INSERT」）の値と、続く ATTRIB と SEQEND。格子を持つ記号は、列と行の数（70・71）と
    /// 間隔（44・45）を書く（DWG では MINSERT になる）。切り抜きを持つ記号と、空間のブロックは足さない。属性を持てば、属性が続くフラグ（66 = 1）を書き、属性ごとの ATTRIB と、記号のレイヤの
    /// SEQEND を続ける
    fn placing<P>(
        &self,
        values: &mut Vec<Value>,
        frame: &impl Frame<P>,
        symbol: &Symbol<P>,
        layer: LayerId,
        home: Home,
    ) -> Option<Vec<(&'static [u8], Vec<Value>)>> {
        let name = &symbol.key.name;
        let space = name.to_lowercase();
        if symbol.key.namespace != BLOCK
            || symbol.clip.is_some()
            || space.starts_with("*model_space")
            || space.starts_with("*paper_space")
        {
            return None;
        }
        let name = self.blocks.get(&space)?;
        // 格子を持つ INSERT のサブクラスは、AutoCAD が書く DXF と同じく AcDbMInsertBlock とする。AcDbBlockReference の
        // ままだと、AutoCAD 2027 は DXF の列と行（70・71・44・45）を読まず、格子のない配置にする（#683）
        let class = match symbol.grid {
            Some(_) => "AcDbMInsertBlock",
            None => "AcDbBlockReference",
        };
        values.push(text(100, class));
        let attributed = !symbol.attributes.is_empty();
        if attributed {
            values.push(int(66, 1));
        }
        values.push(self.named(2, b"BLOCK_RECORD", name)?);
        point(values, frame, 10, &symbol.position)?;
        let [x, y] = symbol.scale;
        for (code, scale) in [(41, x), (42, y)] {
            if !(scale.is_finite() && scale != 0.0) {
                return None;
            }
            if scale != 1.0 {
                values.push(real(code, scale)?);
            }
        }
        if symbol.rotation != 0.0 {
            values.push(real(50, symbol.rotation)?);
        }
        if let Some(grid) = &symbol.grid {
            // 読み直すと、0 は不正、1×1 は格子なしになる。
            if grid.columns == 0 || grid.rows == 0 || (grid.columns, grid.rows) == (1, 1) {
                return None;
            }
            for (code, count) in [(70, grid.columns), (71, grid.rows)] {
                values.push(int(code, i64::from(i16::try_from(count).ok()?)));
            }
            for (code, spacing) in [(44, &grid.column_spacing), (45, &grid.row_spacing)] {
                values.push(real(code, frame.length(spacing)?)?);
            }
        }
        let mut followers = Vec::new();
        if attributed {
            // DWG の ATTRIB と SEQEND は、所有者を INSERT とし、ペーパー空間のフラグを持たない
            let paper = home.paper && !self.dwg();
            for attribute in &symbol.attributes {
                followers.push((
                    b"ATTRIB".as_slice(),
                    self.attribute(frame, attribute, paper)?,
                ));
            }
            let by_layer = Style {
                color: Inherit::Layer,
                line_type: Inherit::Layer,
                line_type_scale: 1.0,
                line_weight: None,
                transparency: Inherit::Layer,
            };
            followers.push((b"SEQEND", self.entity(layer, &by_layer, paper)?));
        }
        Some(followers)
    }

    /// ATTRIB（DXF Reference「ATTRIB」）の値。高さの意味が属性の高さ（`dxf.ATTRIB.40`）で、複数行の値を持たない
    /// ものに限る。R2010 からの DWG には、属性のバージョン（280）をタグの前に、位置を固定するか（280）を終わりに、どちらも
    /// 0 として書く（決定 0093）
    fn attribute<P>(
        &self,
        frame: &impl Frame<P>,
        attribute: &Attribute<P>,
        paper: bool,
    ) -> Option<Vec<Value>> {
        if attribute.formatted.is_some() {
            return None;
        }
        let mut values = self.entity(attribute.layer, &attribute.style, paper)?;
        let vertical = self.lettering(&mut values, frame, &attribute.text, "dxf.ATTRIB.40")?;
        values.push(text(100, "AcDbAttribute"));
        let versions = self.dwg() && self.since(b"AC1024");
        if versions {
            values.push(int(280, 0));
        }
        values.push(self.string(2, &attribute.tag)?);
        values.push(int(70, i64::from(attribute.hidden)));
        if vertical != 0 {
            values.push(int(74, vertical));
        }
        if versions {
            values.push(int(280, 0));
        }
        Some(values)
    }

    /// 部品の図形を置く既定の画層（`0`）
    pub(super) fn layer_zero(&self) -> Option<LayerId> {
        let (&id, _) = self
            .layers
            .iter()
            .find(|(_, name)| name.eq_ignore_ascii_case("0"))?;
        self.layer_value(id).map(|_| id)
    }

    /// 名前のブロック定義が図面にあるか
    pub(super) fn has_block(&self, name: &str) -> bool {
        let lower = name.to_lowercase();
        self.blocks.contains_key(&lower)
            && self
                .names
                .get(b"BLOCK_RECORD".as_slice())
                .is_none_or(|names| names.contains_key(&lower))
    }

    /// 名前の文字スタイルが図面にあるか（DXF で表がないときは `Standard` も可）
    pub(super) fn has_text_style(&self, name: &str) -> bool {
        self.named(7, b"STYLE", name).is_some()
    }

    /// 塗った四角形・三角形（SOLID、DXF Reference「SOLID」）。矢印の塗りつぶしに使う
    pub(super) fn solid(
        &self,
        layer: LayerId,
        style: &Style,
        corners: [[f64; 2]; 4],
        home: Home,
        index: u64,
        new_block: bool,
    ) -> Option<Record> {
        self.next?.checked_add(index)?.checked_add(1)?;
        if home.blocks && !new_block && !home.owner.is_some_and(|owner| self.ends.contains(&owner))
        {
            return None;
        }
        let paper = home.paper && !(home.blocks && self.dwg());
        let mut values = self.entity(layer, style, paper)?;
        values.push(text(100, "AcDbTrace"));
        for (i, [x, y]) in corners.into_iter().enumerate() {
            let code = 10 + i16::try_from(i).ok()?;
            values.extend([real(code, x)?, real(code + 10, y)?, real(code + 20, 0.0)?]);
        }
        if !self.markers {
            values.retain(|value| value.code != 100);
        }
        Some(Record {
            kind: b"SOLID",
            values,
            home,
            followers: Vec::new(),
            annotation: None,
        })
    }

    /// DXF の BLOCKS への挿入は、終端の検索と挿入後の索引の作り直しが表の数に比例する。
    /// 表が増える分を含めた上限を先に数え、呼ぶ側が変更前に予算を確かめる。
    pub(super) fn insertion_work(
        &self,
        added: &[Record],
        rebuilt: &[Record],
        existing: usize,
    ) -> u64 {
        if self.target != Target::Dxf {
            return 0;
        }
        let total = added
            .iter()
            .chain(rebuilt)
            .fold(0u64, |count, record| count.saturating_add(record.count()));
        let blocked = added
            .iter()
            .chain(rebuilt)
            .filter(|record| record.home.blocks)
            .fold(0u64, |count, record| count.saturating_add(record.count()));
        blocked
            .saturating_mul(2)
            .saturating_mul((existing as u64).saturating_add(total))
    }

    /// 足す図形と、作り直した匿名ブロックの部品を表に足す。ハンドルを順に付け、所有者を置き場所のブロックの
    /// レコードにする。DXF の BLOCKS の所の図形は、所有者のブロックの ENDBLK の前に置く。DWG は、足した
    /// オブジェクトを表の終わりにだけ置け、所有者のブロックの図形の列には書き戻しがつなぐ（決定 0079）。
    /// `added` の図形ごとのハンドルを、足した順に返す。ハンドルを付けられない図面なら、どれも `None`
    pub(super) fn push(
        &self,
        db: &mut AcadDb,
        added: Vec<Record>,
        rebuilt: Vec<Record>,
    ) -> Vec<Option<u64>> {
        let added_len = added.len();
        let mut handles = Vec::with_capacity(added_len);
        let Some(mut next) = self.next else {
            return vec![None; added_len];
        };
        for (
            index,
            Record {
                kind,
                values,
                home,
                followers,
                annotation,
            },
        ) in added.into_iter().chain(rebuilt).enumerate()
        {
            // ATTRIB と SEQEND は、図形のすぐ後に置き、所有者を図形とする
            let parent = next;
            if index < added_len {
                handles.push(Some(parent));
            }
            let objects = std::iter::once((kind, home.owner, values)).chain(
                followers
                    .into_iter()
                    .map(|(kind, values)| (kind, Some(parent), values)),
            );
            for (kind, owner, own) in objects {
                let mut values = vec![Value {
                    code: 5,
                    data: Data::Handle(next),
                }];
                if let Some(owner) = owner {
                    values.push(Value {
                        code: 330,
                        data: Data::Handle(owner),
                    });
                }
                values.extend(own);
                // 足すブロックのレコードは表に置く（[`symbol`]）
                let record = kind == b"BLOCK_RECORD";
                let object = Object {
                    kind: kind.to_vec(),
                    section: if record {
                        Section::Tables
                    } else if home.blocks {
                        Section::Blocks
                    } else {
                        Section::Entities
                    },
                    values,
                    origin: Origin::New,
                };
                let end = match self.target {
                    Target::Dxf if record => super::layer::table_end(db, b"BLOCK_RECORD"),
                    // 足したブロックは、ENDBLK を足すまで BLOCKS の所の終わりに置く
                    Target::Dxf if home.blocks => db
                        .objects()
                        .iter()
                        .position(|object| object.kind == b"ENDBLK" && object.owner() == home.owner)
                        .or_else(|| symbol::blocks_end(db)),
                    _ => None,
                };
                match end {
                    Some(index) => db.insert(index, object),
                    None => db.push(object),
                }
                // record が、続く ATTRIB と SEQEND と次の HANDSEED まで加算できることを確かめている。
                next += 1;
            }
            // 注記の MTEXT に、足した図形をリアクターとして書く。AutoCAD は、注記を動かすと引出線も動かす（決定 0191）
            if let Some(note) = annotation
                && let Some(at) = db
                    .objects()
                    .iter()
                    .position(|object| object.kind == b"MTEXT" && object.handle() == Some(note))
                && let Some(object) = db.object_mut(at)
            {
                react(&mut object.values, parent);
            }
        }
        handles
    }
}

/// 値 `values` のリアクターの組（102 `{ACAD_REACTORS`・330・102 `}`）に、ハンドル `reactor` を足す。組がなければ、
/// ハンドル（5）の後に作る（DXF Reference「Common Group Codes for Entities」の並び。拡張辞書の組より前）
fn react(values: &mut Vec<Value>, reactor: u64) {
    let marker = |value: &Value, text: &[u8]| {
        value.code == 102 && matches!(&value.data, Data::Text(t) if t.as_slice() == text)
    };
    let entry = Value {
        code: 330,
        data: Data::Handle(reactor),
    };
    let close = values
        .iter()
        .position(|v| marker(v, b"{ACAD_REACTORS"))
        .and_then(|open| {
            values
                .iter()
                .skip(open)
                .position(|v| marker(v, b"}"))
                .map(|at| open + at)
        });
    match close {
        Some(close) => values.insert(close, entry),
        None => {
            let at = values
                .iter()
                .position(|v| v.code == 5)
                .map_or(0, |at| at + 1);
            values.splice(
                at..at,
                [
                    Value {
                        code: 102,
                        data: Data::Text(b"{ACAD_REACTORS".to_vec()),
                    },
                    entry,
                    Value {
                        code: 102,
                        data: Data::Text(b"}".to_vec()),
                    },
                ],
            );
        }
    }
}

/// 表のハンドルの種。DXF は `$HANDSEED`、DWG はヘッダーのもの
fn handle_seed(db: &AcadDb, target: Target) -> Option<u64> {
    match target {
        Target::Dwg(seed) => seed,
        Target::Dxf => db.variable(b"$HANDSEED").and_then(|values| {
            values.iter().find_map(|value| match value.data {
                Data::Handle(seed) if value.code == 5 => Some(seed),
                _ => None,
            })
        }),
    }
}

/// 次に付けるハンドル。種と、表の最大のハンドルの次の大きいほう。表がハンドルを持たなければ `None`
fn next_handle(db: &AcadDb, seed: Option<u64>) -> Option<u64> {
    let max = db.objects().iter().filter_map(Object::handle).max();
    next_handle_from(max, seed)
}

/// 最大のハンドル `max` と種 `seed` から、次に付けるハンドルを求める。どちらもなければ `None`
pub(crate) fn next_handle_from(max: Option<u64>, seed: Option<u64>) -> Option<u64> {
    match (seed, max) {
        (None, None) => None,
        (seed, max) => max
            .map_or(Some(1), |max| max.checked_add(1))
            .map(|next| seed.unwrap_or(0).max(next)),
    }
}

/// 足したものの後に、次に付けるハンドル
pub(super) fn next_free_handle(db: &AcadDb, target: Target) -> Option<u64> {
    next_handle(db, handle_seed(db, target))
}

/// 追加を組む作業量。要素ごとに 1、折れ線の頂点ごとに 1、文字の内容のバイトごとに 1 を数える。
/// 頂点の列や文字を複製する前に、呼ぶ側が上限を確かめる。
fn amount<P>(shape: &Shape<P>) -> u64 {
    let items = match shape {
        Shape::Polyline(line) => line.vertices.len(),
        Shape::Curve(Edge::Spline(spline)) => spline
            .control
            .len()
            .saturating_add(spline.knots.len())
            .saturating_add(spline.weights.len())
            .saturating_add(spline.fit.len()),
        Shape::Text(text) => text.content.len(),
        Shape::Formatted(text) => text.content.len(),
        Shape::Dimension(dimension) => {
            let content = match &dimension.label {
                zumen_drawing::Label::Override { content, .. } => content.len(),
                zumen_drawing::Label::Measurement | zumen_drawing::Label::Hidden => 0,
            };
            content
                .saturating_add(dimension.style.len())
                .saturating_add(dimension.block.as_ref().map_or(0, String::len))
        }
        Shape::Table(table) => table
            .row_heights
            .len()
            .saturating_add(table.column_widths.len())
            .saturating_add(table.cells.len()),
        Shape::Leader(leader) => leader.path.len().saturating_add(leader.style.len()),
        Shape::Symbol(symbol) => symbol
            .attributes
            .len()
            .saturating_add(usize::from(!symbol.attributes.is_empty())),
        Shape::Hatch(hatch) => hatch.loops.len().saturating_add(hatch.seeds.len()),
        _ => 0,
    };
    1u64.saturating_add(items as u64)
}

/// 要素と文字の処理量を、複製する前に確かめる。属性の数を先に数え、属性をたどるループにも上限を付ける。
pub(super) fn work<P>(
    shape: &Shape<P>,
    cx: &mut zumen_base::Cx,
    at: &zumen_base::Ref,
) -> Result<(), zumen_sdk::Error> {
    super::work(cx, amount(shape), at)?;
    if let Shape::Hatch(hatch) = shape {
        hatch::work(hatch, cx, at)?;
    }
    if let Shape::Symbol(symbol) = shape {
        for attribute in &symbol.attributes {
            let bytes =
                (attribute.tag.len() as u64).saturating_add(attribute.text.content.len() as u64);
            super::work(cx, bytes, at)?;
        }
    }
    if let Shape::Table(table) = shape {
        for cell in &table.cells {
            let bytes = match &cell.content {
                zumen_drawing::CellContent::Text { content, .. } => content.len() as u64,
                zumen_drawing::CellContent::Symbol(key) => {
                    (key.namespace.len() as u64).saturating_add(key.name.len() as u64)
                }
                zumen_drawing::CellContent::Empty => 0,
                _ => 0,
            };
            super::work(cx, 1u64.saturating_add(bytes), at)?;
        }
    }
    Ok(())
}

/// 足せない要素の診断に書く、形の種類
pub(super) fn kind_of<P>(shape: &Shape<P>) -> &'static str {
    match shape {
        Shape::Line { .. } | Shape::Curve(Edge::Line { .. }) => "LINE",
        Shape::Circle { .. } => "CIRCLE",
        Shape::Curve(Edge::Arc { .. }) => "ARC",
        Shape::Curve(Edge::Elliptic { .. }) => "ELLIPSE",
        Shape::Curve(Edge::Spline(_)) => "SPLINE",
        Shape::Curve(Edge::Clothoid { .. }) => "CLOTHOID",
        Shape::Polyline(_) => "LWPOLYLINE",
        Shape::Text(_) => "TEXT",
        Shape::Formatted(_) => "MTEXT",
        Shape::Dimension(_) => "DIMENSION",
        Shape::Leader(_) => "LEADER",
        Shape::Callout(_) => "MULTILEADER",
        Shape::Table(_) => "ACAD_TABLE",
        Shape::Underlay(_) => "UNDERLAY",
        Shape::Symbol(_) => "INSERT",
        Shape::Hatch(_) => "HATCH",
        Shape::Point(_) => "POINT",
        _ => "UNKNOWN",
    }
}

/// LWPOLYLINE（DXF Reference「LWPOLYLINE」）の値。頂点の数（90）・閉じていること（70）・一定の幅（43）と、
/// 頂点ごとに 10・20、頂点ごとの幅（40・41）、0 でない膨らみ（42）を並べる
fn lwpolyline<P>(values: &mut Vec<Value>, frame: &impl Frame<P>, line: &Polyline<P>) -> Option<()> {
    let count = line.vertices.len();
    let widths = !line.vertex_widths.is_empty();
    if count == 0 || (widths && (line.vertex_widths.len() != count || line.width.is_some())) {
        return None;
    }
    values.push(int(90, i64::try_from(count).ok()?));
    values.push(int(70, super::polyline_flags(line)));
    if let Some(width) = &line.width {
        values.push(real(43, nonnegative(frame, width)?)?);
    }
    for (index, corner) in line.vertices.iter().enumerate() {
        let [x, y] = frame.point(&corner.point)?;
        values.extend([real(10, x)?, real(20, y)?]);
        if let Some([start, end]) = line.vertex_widths.get(index) {
            values.push(real(40, nonnegative(frame, start)?)?);
            values.push(real(41, nonnegative(frame, end)?)?);
        }
        if corner.bulge != 0.0 {
            values.push(real(42, corner.bulge)?);
        }
    }
    Some(())
}

/// 点の X・Y・Z（`code`、`code + 10`、`code + 20`）。Z は 0
fn point<P>(values: &mut Vec<Value>, frame: &impl Frame<P>, code: i16, at: &P) -> Option<()> {
    let [x, y] = frame.point(at)?;
    values.extend([real(code, x)?, real(code + 10, y)?, real(code + 20, 0.0)?]);
    Some(())
}

/// 0 より大きい有限の値
fn nonzero_positive(value: f64) -> Option<f64> {
    (value.is_finite() && value > 0.0).then_some(value)
}

/// 線幅（370）。-2 は ByBlock、-3 は文書の既定、0〜211 は 1/100 mm
pub(super) fn line_weight(weight: Inherit<LineWeight>) -> Option<i64> {
    match weight {
        Inherit::Layer => Some(-1),
        Inherit::Block => Some(-2),
        Inherit::Own(LineWeight::Default) => Some(-3),
        Inherit::Own(LineWeight::Width(width)) => {
            let hundredths = width.0 * 100.0;
            let rounded = hundredths.round();
            ((hundredths - rounded).abs() < 1e-9 && (0.0..=211.0).contains(&rounded))
                .then_some(rounded as i64)
        }
        Inherit::Own(_) => None,
    }
}

pub(super) fn text(code: i16, value: &str) -> Value {
    Value {
        code,
        data: Data::Text(value.as_bytes().to_vec()),
    }
}

pub(super) fn int(code: i16, value: i64) -> Value {
    Value {
        code,
        data: Data::Int(value),
    }
}
