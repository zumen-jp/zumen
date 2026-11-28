//! `specs/acad_edit.qnt` のトレースを DXF（ASCII）および DWG（R2018）の `AcadLive` と
//! 従来経路（`DxfFile::apply`・`DwgFile::apply`）の双方へリプレイし、
//! 画層保護・改名連動・使用中削除拒否・ハンドル一意性と `$HANDSEED` 上界・
//! `save` / `save_compact` / `undo` / `redo` の完全等価性を検証する MBT。

use std::collections::BTreeSet;
use std::sync::OnceLock;

use quint_connect::*;
use serde::Deserialize;
use zumen_acad::{AcadDb, AcadLive, Data, Dwg, DwgFile, Dxf, DxfFile};
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits, Ref};
use zumen_drawing::{
    Affine, Changes, Color, ColorCode, ColorSystem, Drawing2D, Edit, Element, Hash, Inherit, Layer,
    LayerId, LayerState, LayerStyle, LineTypeId, ModelPoint, Placed, Restyle, Seen, Shape, Style,
    id,
};
use zumen_sdk::{Apply, Codec, Lift};

fn run_cx<T>(limits: Limits, f: impl FnOnce(&mut Cx<'_>) -> T) -> T {
    let mut budget = Budget::new(limits);
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    f(&mut cx)
}

fn fresh_cx<T>(f: impl FnOnce(&mut Cx<'_>) -> T) -> T {
    run_cx(Limits::default(), f)
}

/// 初期 ASCII DXF: `$HANDSEED=64`（10 進 100）、画層 `"0"` (0x0A)・`"L1"` (0x0B)、線分 2 本 (0x14, 0x15)。
const INITIAL_DXF_BYTES: &[u8] = b"\
  0\nSECTION\n  2\nHEADER\n\
  9\n$ACADVER\n  1\nAC1015\n\
  9\n$HANDSEED\n  5\n64\n\
  9\n$INSUNITS\n 70\n4\n\
  9\n$CLAYER\n  8\n0\n\
  0\nENDSEC\n\
  0\nSECTION\n  2\nTABLES\n\
  0\nTABLE\n  2\nLTYPE\n 70\n1\n\
  0\nLTYPE\n  5\n5\n100\nAcDbSymbolTableRecord\n100\nAcDbLinetypeTableRecord\n  2\nContinuous\n 70\n0\n  3\nSolid line\n 72\n65\n 73\n0\n 40\n0.0\n\
  0\nENDTAB\n\
  0\nTABLE\n  2\nLAYER\n 70\n2\n\
  0\nLAYER\n  5\nA\n100\nAcDbSymbolTableRecord\n100\nAcDbLayerTableRecord\n  2\n0\n 70\n0\n 62\n7\n  6\nContinuous\n\
  0\nLAYER\n  5\nB\n100\nAcDbSymbolTableRecord\n100\nAcDbLayerTableRecord\n  2\nMBT_L1\n 70\n0\n 62\n7\n  6\nContinuous\n\
  0\nENDTAB\n\
  0\nENDSEC\n\
  0\nSECTION\n  2\nENTITIES\n\
  0\nLINE\n  5\n14\n100\nAcDbEntity\n  8\n0\n100\nAcDbLine\n 10\n0.0\n 20\n0.0\n 30\n0.0\n 11\n5.0\n 21\n0.0\n 31\n0.0\n\
  0\nLINE\n  5\n15\n100\nAcDbEntity\n  8\nMBT_L1\n100\nAcDbLine\n 10\n10.0\n 20\n10.0\n 30\n0.0\n 11\n15.0\n 21\n10.0\n 31\n0.0\n\
  0\nENDSEC\n  0\nEOF\n";

const SAMPLE_DWG_R2018: &[u8] = include_bytes!("../../../samples/dwg/zumen-layout-r2018.dwg");

fn parse_handseed(db: &AcadDb) -> Option<u64> {
    let vals = db.variable(b"$HANDSEED")?;
    for v in vals {
        match &v.data {
            Data::Handle(h) => return Some(*h),
            Data::Text(bytes) => {
                let s = std::str::from_utf8(bytes).expect("utf8 handseed").trim();
                return Some(u64::from_str_radix(s, 16).expect("hex handseed"));
            }
            _ => {}
        }
    }
    None
}

/// 再読した `AcadDb` について、全オブジェクトのハンドル一意性と（`$HANDSEED` がある場合）`< $HANDSEED` を検証する。
fn assert_db_handles_and_seed(db: &AcadDb, label: &str) -> Option<u64> {
    let seed = parse_handseed(db);
    let mut seen = BTreeSet::new();
    for obj in db.objects() {
        if let Some(h) = obj.handle()
            && h > 0
        {
            assert!(
                seen.insert(h),
                "{label}: オブジェクトハンドル {h:X} が重複した"
            );
            if let Some(seed_val) = seed {
                assert!(
                    h < seed_val,
                    "{label}: オブジェクトハンドル {h:X} が $HANDSEED ({seed_val:X}) 以上になった"
                );
            }
        }
    }
    seed
}

fn find_continuous_line_type(model: &Drawing2D) -> LineTypeId {
    model
        .line_types
        .iter()
        .find(|lt| lt.name.eq_ignore_ascii_case("Continuous"))
        .or_else(|| model.line_types.first())
        .expect("Continuous 線種が存在する")
        .id
}

fn make_layer_from_model(model: &Drawing2D, name: &str, frozen: bool, visible: bool) -> Layer {
    let base = model
        .layers
        .iter()
        .find(|l| l.name == "0")
        .or_else(|| model.layers.first())
        .expect("layer 0 exists");
    let mut layer = base.clone();
    layer.id = LayerId(0);
    layer.name = name.to_owned();
    layer.description = None;
    layer.source = Ref::default();
    if let Some(ref mut st) = layer.state {
        st.frozen = frozen;
        st.visible = visible;
    } else {
        layer.state = Some(LayerState {
            visible,
            printable: true,
            editable: true,
            frozen,
        });
    }
    if let Some(ref mut sty) = layer.style {
        sty.transparency = None;
    } else {
        let lt = find_continuous_line_type(model);
        layer.style = Some(LayerStyle {
            color: Some(Color {
                code: Some(ColorCode {
                    system: ColorSystem::Aci,
                    value: 7,
                }),
                rgb: None,
            }),
            line_type: Some(lt),
            line_weight: None,
            transparency: None,
        });
    }
    layer
}

fn find_layer_by_id<'a>(model: &'a Drawing2D, target_id: &str) -> Option<&'a Layer> {
    model.layers.iter().find(|l| id::layer(l) == target_id)
}

fn find_element_by_id<'a>(
    model: &'a Drawing2D,
    target_id: &str,
) -> Option<(Hash, &'a Element<ModelPoint>)> {
    let space = &model.spaces[0];
    let place = id::space(space.id);
    let mut namer = id::Namer::new(&place);
    for (idx, el) in space.elements.iter().enumerate() {
        if namer.next(idx, el) == target_id {
            return Some((Hash::element(el), el));
        }
    }
    None
}

// ── 形式バックエンド抽象化（DXF / DWG） ──

struct InitialAcadSetup {
    bytes: Vec<u8>,
    layer0_id: String,
    layer1_id: String,
    elem0_id: String,
    elem1_id: String,
}

trait AcadBackend {
    type OracleFile: Clone;

    fn label() -> &'static str;
    fn initial_setup() -> &'static InitialAcadSetup;
    fn open_live(bytes: &[u8]) -> AcadLive;
    fn read_oracle(bytes: &[u8]) -> Self::OracleFile;
    fn apply_oracle(
        file: &mut Self::OracleFile,
        changes: &Changes,
        cx: &mut Cx<'_>,
    ) -> std::result::Result<Vec<zumen_drawing::Applied>, zumen_sdk::Error>;
    fn lift_oracle(file: &Self::OracleFile) -> Drawing2D;
    fn write_oracle(file: &Self::OracleFile) -> Vec<u8>;
    fn verify_saved(live: &AcadLive, oracle: &Self::OracleFile, model_handseed: i64);
}

struct DxfBackend;

impl AcadBackend for DxfBackend {
    type OracleFile = DxfFile;

    fn label() -> &'static str {
        "DXF"
    }

    fn initial_setup() -> &'static InitialAcadSetup {
        static SETUP: OnceLock<InitialAcadSetup> = OnceLock::new();
        SETUP.get_or_init(|| {
            let live = Self::open_live(INITIAL_DXF_BYTES);
            let model = fresh_cx(|cx| live.drawing(cx)).expect("init dxf drawing");
            let l0 = model
                .layers
                .iter()
                .find(|l| l.name == "0")
                .expect("layer 0");
            let l1 = model
                .layers
                .iter()
                .find(|l| l.name == "MBT_L1")
                .expect("layer MBT_L1");
            let space = &model.spaces[0];
            let place = id::space(space.id);
            let mut namer = id::Namer::new(&place);
            let e0 = namer.next(0, &space.elements[0]);
            let e1 = namer.next(1, &space.elements[1]);
            InitialAcadSetup {
                bytes: INITIAL_DXF_BYTES.to_vec(),
                layer0_id: id::layer(l0),
                layer1_id: id::layer(l1),
                elem0_id: e0,
                elem1_id: e1,
            }
        })
    }

    fn open_live(bytes: &[u8]) -> AcadLive {
        fresh_cx(|cx| AcadLive::open_dxf(bytes, cx)).expect("open_dxf")
    }

    fn read_oracle(bytes: &[u8]) -> Self::OracleFile {
        fresh_cx(|cx| Dxf::read(bytes, cx)).expect("Dxf::read")
    }

    fn apply_oracle(
        file: &mut Self::OracleFile,
        changes: &Changes,
        cx: &mut Cx<'_>,
    ) -> std::result::Result<Vec<zumen_drawing::Applied>, zumen_sdk::Error> {
        file.apply(changes, cx)
    }

    fn lift_oracle(file: &Self::OracleFile) -> Drawing2D {
        fresh_cx(|cx| file.lift(cx)).expect("DxfFile::lift")
    }

    fn write_oracle(file: &Self::OracleFile) -> Vec<u8> {
        let mut out = Vec::new();
        fresh_cx(|cx| Dxf::write(file, &mut out, cx)).expect("Dxf::write");
        out
    }

    fn verify_saved(live: &AcadLive, oracle: &Self::OracleFile, model_handseed: i64) {
        let live_saved = fresh_cx(|cx| live.save(cx)).expect("live.save");
        let oracle_saved = Self::write_oracle(oracle);
        assert_eq!(
            live_saved, oracle_saved,
            "DXF: AcadLive::save と DxfFile::write が 1 バイト不一致"
        );
        let reread_file = fresh_cx(|cx| Dxf::read(&live_saved, cx)).expect("reread dxf");
        let reread_db = fresh_cx(|cx| reread_file.objects(cx)).expect("dxf objects");
        let real_seed =
            assert_db_handles_and_seed(&reread_db, "DXF").expect("DXF に $HANDSEED が存在する");
        assert_eq!(
            real_seed, model_handseed as u64,
            "DXF: 実 $HANDSEED が Quint 仕様と不一致"
        );
        let reread_model = fresh_cx(|cx| reread_file.lift(cx)).expect("reread dxf lift");
        let live_model = fresh_cx(|cx| live.drawing(cx)).expect("live drawing");
        assert_eq!(reread_model, live_model, "DXF: 再読モデル不一致");
    }
}

struct DwgBackend;

impl AcadBackend for DwgBackend {
    type OracleFile = DwgFile;

    fn label() -> &'static str {
        "DWG"
    }

    fn initial_setup() -> &'static InitialAcadSetup {
        static SETUP: OnceLock<InitialAcadSetup> = OnceLock::new();
        SETUP.get_or_init(|| {
            let mut file = fresh_cx(|cx| Dwg::read(SAMPLE_DWG_R2018, cx)).expect("read sample dwg");
            let model = fresh_cx(|cx| file.lift(cx)).expect("lift sample dwg");
            let l0 = model
                .layers
                .iter()
                .find(|l| l.name == "0")
                .expect("dwg layer 0");
            let l0_id = id::layer(l0);
            let l0_num = l0.id;
            let space_id = model.spaces[0].id;

            // 1. 画層 "MBT_L1" を追加
            let added_layer = fresh_cx(|cx| {
                file.apply(
                    &Changes {
                        edits: vec![Edit::AddLayer {
                            layer: Box::new(make_layer_from_model(&model, "MBT_L1", false, true)),
                        }],
                        document: None,
                    },
                    cx,
                )
            })
            .expect("add MBT_L1 in init dwg");
            let l1_id = added_layer[0].id.clone().expect("L1 id");

            // 2. "0" 上に線分 (x=0..5)、"L1" 上に線分 (x=10..15) を追加
            let model2 = fresh_cx(|cx| file.lift(cx)).expect("lift after L1");
            let l1_num = find_layer_by_id(&model2, &l1_id).expect("L1").id;
            let make_line = |layer: LayerId, x: f64, y: f64| Element {
                layer,
                style: Style {
                    color: Inherit::Layer,
                    line_type: Inherit::Layer,
                    line_type_scale: 1.0,
                    line_weight: None,
                    transparency: Inherit::Layer,
                },
                shape: Shape::Line {
                    start: ModelPoint {
                        space: space_id,
                        x,
                        y,
                    },
                    end: ModelPoint {
                        space: space_id,
                        x: x + 5.0,
                        y,
                    },
                },
                source: Ref::default(),
            };
            let added_lines = fresh_cx(|cx| {
                file.apply(
                    &Changes {
                        edits: vec![
                            Edit::Add {
                                place: id::space(space_id),
                                element: Box::new(Placed::Model(make_line(l0_num, 0.0, 0.0))),
                            },
                            Edit::Add {
                                place: id::space(space_id),
                                element: Box::new(Placed::Model(make_line(l1_num, 10.0, 10.0))),
                            },
                        ],
                        document: None,
                    },
                    cx,
                )
            })
            .expect("add init lines in dwg");
            let e0_id = added_lines[0].id.clone().expect("e0 id");
            let e1_id = added_lines[1].id.clone().expect("e1 id");

            let mut bytes = Vec::new();
            fresh_cx(|cx| Dwg::write(&file, &mut bytes, cx)).expect("write init dwg");
            InitialAcadSetup {
                bytes,
                layer0_id: l0_id,
                layer1_id: l1_id,
                elem0_id: e0_id,
                elem1_id: e1_id,
            }
        })
    }

    fn open_live(bytes: &[u8]) -> AcadLive {
        fresh_cx(|cx| AcadLive::open_dwg(bytes, cx)).expect("open_dwg")
    }

    fn read_oracle(bytes: &[u8]) -> Self::OracleFile {
        fresh_cx(|cx| Dwg::read(bytes, cx)).expect("Dwg::read")
    }

    fn apply_oracle(
        file: &mut Self::OracleFile,
        changes: &Changes,
        cx: &mut Cx<'_>,
    ) -> std::result::Result<Vec<zumen_drawing::Applied>, zumen_sdk::Error> {
        file.apply(changes, cx)
    }

    fn lift_oracle(file: &Self::OracleFile) -> Drawing2D {
        fresh_cx(|cx| file.lift(cx)).expect("DwgFile::lift")
    }

    fn write_oracle(file: &Self::OracleFile) -> Vec<u8> {
        let mut out = Vec::new();
        fresh_cx(|cx| Dwg::write(file, &mut out, cx)).expect("Dwg::write");
        out
    }

    fn verify_saved(live: &AcadLive, oracle: &Self::OracleFile, _model_handseed: i64) {
        let live_model = fresh_cx(|cx| live.drawing(cx)).expect("live drawing");

        // 1. 全体保存（save）が従来経路 Dwg::write とバイト単位で一致し、全ハンドル < $HANDSEED
        let live_saved = fresh_cx(|cx| live.save(cx)).expect("live.save");
        let oracle_saved = Self::write_oracle(oracle);
        assert_eq!(
            live_saved, oracle_saved,
            "DWG: AcadLive::save と DwgFile::write が 1 バイト不一致"
        );
        let reread_file = fresh_cx(|cx| Dwg::read(&live_saved, cx)).expect("reread dwg");
        let reread_db = fresh_cx(|cx| reread_file.objects(cx)).expect("dwg objects");
        let _ = assert_db_handles_and_seed(&reread_db, "DWG save");
        let reread_model = fresh_cx(|cx| reread_file.lift(cx)).expect("reread dwg lift");
        assert_eq!(reread_model, live_model, "DWG: save 再読モデル不一致");

        // 2. 追記・圧縮保存（save_compact）も再読して図面モデル（バイト位置を除く全意味情報）・ハンドル規則が完全一致する
        let compact_saved = fresh_cx(|cx| live.save_compact(cx)).expect("live.save_compact");
        let compact_file =
            fresh_cx(|cx| Dwg::read(&compact_saved, cx)).expect("reread compact dwg");
        let compact_db = fresh_cx(|cx| compact_file.objects(cx)).expect("compact dwg objects");
        let _ = assert_db_handles_and_seed(&compact_db, "DWG save_compact");
        let compact_model = fresh_cx(|cx| compact_file.lift(cx)).expect("compact dwg lift");
        assert_eq!(
            strip_byte_ranges(compact_model),
            strip_byte_ranges(live_model),
            "DWG: save_compact の再読モデルが AcadLive::drawing と不一致"
        );
    }
}

fn strip_ref_bytes(r: &mut Ref) {
    let mut next = Ref::default();
    if let Some(id) = r.id() {
        next = next.with_id(id);
    }
    if let Some(rec) = r.record() {
        next = next.with_record(rec);
    }
    if let Some(key) = r.key() {
        next = next.with_key(key);
    }
    *r = next;
}

fn strip_byte_ranges(mut model: Drawing2D) -> Drawing2D {
    for space in &mut model.spaces {
        for el in &mut space.elements {
            strip_ref_bytes(&mut el.source);
        }
    }
    for sheet in &mut model.sheets {
        strip_ref_bytes(&mut sheet.source);
        for el in &mut sheet.elements {
            strip_ref_bytes(&mut el.source);
        }
        for view in &mut sheet.views {
            strip_ref_bytes(&mut view.source);
        }
    }
    for layer in &mut model.layers {
        strip_ref_bytes(&mut layer.source);
    }
    for lt in &mut model.line_types {
        strip_ref_bytes(&mut lt.source);
    }
    for ds in &mut model.dimension_styles {
        strip_ref_bytes(&mut ds.source);
    }
    for ts in &mut model.text_styles {
        strip_ref_bytes(&mut ts.source);
    }
    model
}

// ── Quint 射影状態 ──

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct LayerRecSnap {
    alive: bool,
    name: String,
    is_protected: bool,
    handle: i64,
    frozen: bool,
    visible: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct ElemRecSnap {
    alive: bool,
    handle: i64,
    layer_idx: i64,
    x: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Snap {
    layers: Vec<LayerRecSnap>,
    elems: Vec<ElemRecSnap>,
    handseed: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct AcadEditState {
    layers: Vec<LayerRecSnap>,
    elems: Vec<ElemRecSnap>,
    handseed: i64,
    undo_stack: Vec<Snap>,
    redo_stack: Vec<Snap>,
    last_ok: bool,
}

// ── 共通 MBT ドライバー ──

struct AcadEditDriver<B: AcadBackend> {
    live: AcadLive,
    oracle: B::OracleFile,
    oracle_undo: Vec<B::OracleFile>,
    oracle_redo: Vec<B::OracleFile>,
    /// 各論理レイヤの現在 ID（`id::layer`）
    layer_ids: Vec<String>,
    /// 各論理図形の現在 ID（`space/0/h...`）
    elem_ids: Vec<String>,
    layer_ids_undo: Vec<Vec<String>>,
    layer_ids_redo: Vec<Vec<String>>,
    elem_ids_undo: Vec<Vec<String>>,
    elem_ids_redo: Vec<Vec<String>>,
    layers: Vec<LayerRecSnap>,
    elems: Vec<ElemRecSnap>,
    handseed: i64,
    undo_stack: Vec<Snap>,
    redo_stack: Vec<Snap>,
    last_ok: bool,
    next_y: i64,
}

impl<B: AcadBackend> Default for AcadEditDriver<B> {
    fn default() -> Self {
        let setup = B::initial_setup();
        Self {
            live: B::open_live(&setup.bytes),
            oracle: B::read_oracle(&setup.bytes),
            oracle_undo: Vec::new(),
            oracle_redo: Vec::new(),
            layer_ids: Vec::new(),
            elem_ids: Vec::new(),
            layer_ids_undo: Vec::new(),
            layer_ids_redo: Vec::new(),
            elem_ids_undo: Vec::new(),
            elem_ids_redo: Vec::new(),
            layers: Vec::new(),
            elems: Vec::new(),
            handseed: 100,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_ok: true,
            next_y: 20,
        }
    }
}

impl<B: AcadBackend> AcadEditDriver<B> {
    fn snap_now(&self) -> Snap {
        Snap {
            layers: self.layers.clone(),
            elems: self.elems.clone(),
            handseed: self.handseed,
        }
    }

    fn push_undo(&mut self, prev_oracle: B::OracleFile) {
        self.oracle_undo.push(prev_oracle);
        self.oracle_redo.clear();
        self.layer_ids_undo.push(self.layer_ids.clone());
        self.layer_ids_redo.clear();
        self.elem_ids_undo.push(self.elem_ids.clone());
        self.elem_ids_redo.clear();
        self.undo_stack.push(self.snap_now());
        self.redo_stack.clear();
    }

    fn assert_invariants(&self) {
        let label = B::label();
        let live_model = fresh_cx(|cx| self.live.drawing(cx)).expect("live drawing");
        let oracle_model = B::lift_oracle(&self.oracle);
        assert_eq!(
            live_model, oracle_model,
            "{label}: AcadLive::drawing と従来経路 lift が不一致"
        );
        assert_eq!(self.live.undo_len(), self.undo_stack.len());
        assert_eq!(self.live.redo_len(), self.redo_stack.len());

        // 1. 各論理レイヤの生存・名前・凍結/可視状態が実図面と一致する
        for (idx, lrec) in self.layers.iter().enumerate() {
            let found = find_layer_by_id(&live_model, &self.layer_ids[idx]);
            if lrec.alive {
                let actual = found.unwrap_or_else(|| {
                    panic!(
                        "{label}: 生きたレイヤ {idx} ({}) が図面にない",
                        self.layer_ids[idx]
                    )
                });
                assert_eq!(actual.name, lrec.name, "{label}: レイヤ {idx} 名不一致");
                let st = actual.state.expect("layer state");
                assert_eq!(
                    st.frozen, lrec.frozen,
                    "{label}: レイヤ {idx} frozen 不一致"
                );
                assert_eq!(
                    st.visible, lrec.visible,
                    "{label}: レイヤ {idx} visible 不一致"
                );
            } else {
                assert!(
                    found.is_none(),
                    "{label}: 削除済みレイヤ {idx} ({}) が図面に残っている",
                    self.layer_ids[idx]
                );
            }
        }

        // 2. 各論理図形の生存・所属レイヤ名・X 座標が実図面と一致する
        for (idx, erec) in self.elems.iter().enumerate() {
            let found = find_element_by_id(&live_model, &self.elem_ids[idx]);
            if erec.alive {
                let (_, actual) = found.unwrap_or_else(|| {
                    panic!(
                        "{label}: 生きた図形 {idx} ({}) が図面にない",
                        self.elem_ids[idx]
                    )
                });
                let expected_layer = &self.layers[erec.layer_idx as usize];
                let actual_layer = live_model
                    .layers
                    .iter()
                    .find(|l| l.id == actual.layer)
                    .expect("要素の参照レイヤが図面に存在する");
                assert_eq!(
                    actual_layer.name, expected_layer.name,
                    "{label}: 図形 {idx} の参照レイヤ名が不一致"
                );
                let Shape::Line { start, .. } = actual.shape else {
                    panic!("{label}: 図形 {idx} が線分でない");
                };
                assert_eq!(
                    start.x.round() as i64,
                    erec.x,
                    "{label}: 図形 {idx} の X 座標が不一致"
                );
            } else {
                assert!(
                    found.is_none(),
                    "{label}: 削除済み図形 {idx} ({}) が図面に残っている",
                    self.elem_ids[idx]
                );
            }
        }

        // 3. save（DWG では save_compact も）と再読・$HANDSEED・ハンドル一意性を検証する
        B::verify_saved(&self.live, &self.oracle, self.handseed);
    }

    fn init(&mut self) {
        let setup = B::initial_setup();
        self.live = B::open_live(&setup.bytes);
        self.oracle = B::read_oracle(&setup.bytes);
        self.oracle_undo.clear();
        self.oracle_redo.clear();
        self.layer_ids = vec![setup.layer0_id.clone(), setup.layer1_id.clone()];
        self.elem_ids = vec![setup.elem0_id.clone(), setup.elem1_id.clone()];
        self.layer_ids_undo.clear();
        self.layer_ids_redo.clear();
        self.elem_ids_undo.clear();
        self.elem_ids_redo.clear();
        self.layers = vec![
            LayerRecSnap {
                alive: true,
                name: "0".to_owned(),
                is_protected: true,
                handle: 10,
                frozen: false,
                visible: true,
            },
            LayerRecSnap {
                alive: true,
                name: "MBT_L1".to_owned(),
                is_protected: false,
                handle: 11,
                frozen: false,
                visible: true,
            },
        ];
        self.elems = vec![
            ElemRecSnap {
                alive: true,
                handle: 20,
                layer_idx: 0,
                x: 0,
            },
            ElemRecSnap {
                alive: true,
                handle: 21,
                layer_idx: 1,
                x: 10,
            },
        ];
        self.handseed = 100;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.last_ok = true;
        self.next_y = 20;
        self.assert_invariants();
    }

    fn add_layer(&mut self, nm: String, frozen: bool, visible: bool) {
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let changes = Changes {
            edits: vec![Edit::AddLayer {
                layer: Box::new(make_layer_from_model(&model, &nm, frozen, visible)),
            }],
            document: None,
        };
        let bad = self.layers.iter().any(|l| l.alive && l.name == nm) || (frozen && visible);
        if bad {
            let before_saved = fresh_cx(|cx| self.live.save(cx)).expect("save before bad");
            assert!(
                fresh_cx(|cx| self.live.apply(&changes, cx)).is_err(),
                "{}: 不正な AddLayer({nm}, frozen={frozen}, visible={visible}) が成功した",
                B::label()
            );
            let mut oracle_clone = self.oracle.clone();
            assert!(fresh_cx(|cx| B::apply_oracle(&mut oracle_clone, &changes, cx)).is_err());
            assert_eq!(
                fresh_cx(|cx| self.live.save(cx)).expect("save after bad"),
                before_saved
            );
            self.last_ok = false;
        } else {
            let prev_oracle = self.oracle.clone();
            let live_applied =
                fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live add_layer");
            let oracle_applied = fresh_cx(|cx| B::apply_oracle(&mut self.oracle, &changes, cx))
                .expect("oracle add_layer");
            assert_eq!(live_applied, oracle_applied);
            let new_id = live_applied[0].id.clone().expect("added layer id");

            self.push_undo(prev_oracle);
            self.layer_ids.push(new_id);
            let assigned = self.handseed;
            self.handseed += 1;
            self.layers.push(LayerRecSnap {
                alive: true,
                name: nm,
                is_protected: false,
                handle: assigned,
                frozen,
                visible,
            });
            self.last_ok = true;
        }
        self.assert_invariants();
    }

    fn rename_layer(&mut self, lidx: i64, new_nm: String) {
        let lidx_u = lidx as usize;
        let valid = lidx_u < self.layers.len()
            && self.layers[lidx_u].alive
            && !(self.layers[lidx_u].is_protected && new_nm != self.layers[lidx_u].name)
            && !self
                .layers
                .iter()
                .enumerate()
                .any(|(i, l)| i != lidx_u && l.alive && l.name == new_nm);

        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let changes = if lidx_u < self.layer_ids.len()
            && let Some(existing) = find_layer_by_id(&model, &self.layer_ids[lidx_u])
        {
            let mut updated = existing.clone();
            updated.name = new_nm.clone();
            Changes {
                edits: vec![Edit::ReplaceLayer {
                    target: Seen {
                        id: id::layer(existing),
                        hash: Hash::layer(existing),
                    },
                    layer: Box::new(updated),
                }],
                document: None,
            }
        } else {
            Changes {
                edits: vec![Edit::ReplaceLayer {
                    target: Seen {
                        id: "layer/hDEAD".to_owned(),
                        hash: Hash::document(b"missing-layer"),
                    },
                    layer: Box::new(make_layer_from_model(&model, &new_nm, false, true)),
                }],
                document: None,
            }
        };

        if !valid {
            let before_saved = fresh_cx(|cx| self.live.save(cx)).expect("save before bad rename");
            assert!(
                fresh_cx(|cx| self.live.apply(&changes, cx)).is_err(),
                "{}: 不正な ReplaceLayer(lidx={lidx}, new_nm={new_nm}) が成功した",
                B::label()
            );
            let mut oracle_clone = self.oracle.clone();
            assert!(fresh_cx(|cx| B::apply_oracle(&mut oracle_clone, &changes, cx)).is_err());
            assert_eq!(
                fresh_cx(|cx| self.live.save(cx)).expect("save after bad rename"),
                before_saved
            );
            self.last_ok = false;
        } else {
            let prev_oracle = self.oracle.clone();
            let live_applied =
                fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live rename_layer");
            let oracle_applied = fresh_cx(|cx| B::apply_oracle(&mut self.oracle, &changes, cx))
                .expect("oracle rename_layer");
            assert_eq!(live_applied, oracle_applied);
            let updated_id = live_applied[0].id.clone().expect("renamed layer id");

            self.push_undo(prev_oracle);
            self.layer_ids[lidx_u] = updated_id;
            self.layers[lidx_u].name = new_nm;
            self.last_ok = true;
        }
        self.assert_invariants();
    }

    fn remove_layer(&mut self, lidx: i64) {
        let lidx_u = lidx as usize;
        let in_use = self.elems.iter().any(|e| e.alive && e.layer_idx == lidx);
        let valid = lidx_u < self.layers.len()
            && self.layers[lidx_u].alive
            && !self.layers[lidx_u].is_protected
            && !in_use;

        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let changes = if lidx_u < self.layer_ids.len()
            && let Some(existing) = find_layer_by_id(&model, &self.layer_ids[lidx_u])
        {
            Changes {
                edits: vec![Edit::RemoveLayer {
                    target: Seen {
                        id: id::layer(existing),
                        hash: Hash::layer(existing),
                    },
                }],
                document: None,
            }
        } else {
            Changes {
                edits: vec![Edit::RemoveLayer {
                    target: Seen {
                        id: "layer/hDEAD".to_owned(),
                        hash: Hash::document(b"missing-layer"),
                    },
                }],
                document: None,
            }
        };

        if !valid {
            let before_saved = fresh_cx(|cx| self.live.save(cx)).expect("save before bad remove");
            assert!(
                fresh_cx(|cx| self.live.apply(&changes, cx)).is_err(),
                "{}: 保護画層または使用中画層の削除(lidx={lidx})が成功した",
                B::label()
            );
            let mut oracle_clone = self.oracle.clone();
            assert!(fresh_cx(|cx| B::apply_oracle(&mut oracle_clone, &changes, cx)).is_err());
            assert_eq!(
                fresh_cx(|cx| self.live.save(cx)).expect("save after bad remove"),
                before_saved
            );
            self.last_ok = false;
        } else {
            let prev_oracle = self.oracle.clone();
            let live_applied =
                fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live remove_layer");
            let oracle_applied = fresh_cx(|cx| B::apply_oracle(&mut self.oracle, &changes, cx))
                .expect("oracle remove_layer");
            assert_eq!(live_applied, oracle_applied);

            self.push_undo(prev_oracle);
            self.layers[lidx_u].alive = false;
            self.last_ok = true;
        }
        self.assert_invariants();
    }

    fn add_line(&mut self, lidx: i64, new_x: i64) {
        let lidx_u = lidx as usize;
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let layer_num = find_layer_by_id(&model, &self.layer_ids[lidx_u])
            .expect("target layer alive")
            .id;
        let space_id = model.spaces[0].id;
        let y = self.next_y as f64;
        self.next_y += 10;

        let new_el = Element {
            layer: layer_num,
            style: Style {
                color: Inherit::Layer,
                line_type: Inherit::Layer,
                line_type_scale: 1.0,
                line_weight: None,
                transparency: Inherit::Layer,
            },
            shape: Shape::Line {
                start: ModelPoint {
                    space: space_id,
                    x: new_x as f64,
                    y,
                },
                end: ModelPoint {
                    space: space_id,
                    x: (new_x + 5) as f64,
                    y,
                },
            },
            source: Ref::default(),
        };
        let changes = Changes {
            edits: vec![Edit::Add {
                place: id::space(space_id),
                element: Box::new(Placed::Model(new_el)),
            }],
            document: None,
        };

        let prev_oracle = self.oracle.clone();
        let live_applied = fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live add_line");
        let oracle_applied = fresh_cx(|cx| B::apply_oracle(&mut self.oracle, &changes, cx))
            .expect("oracle add_line");
        assert_eq!(live_applied, oracle_applied);
        let new_id = live_applied[0].id.clone().expect("added line id");

        self.push_undo(prev_oracle);
        self.elem_ids.push(new_id);
        let assigned = self.handseed;
        self.handseed += 1;
        self.elems.push(ElemRecSnap {
            alive: true,
            handle: assigned,
            layer_idx: lidx,
            x: new_x,
        });
        self.last_ok = true;
        self.assert_invariants();
    }

    fn restyle_layer(&mut self, eidx: i64, lidx: i64) {
        let eidx_u = eidx as usize;
        let lidx_u = lidx as usize;
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let target_id = self.elem_ids[eidx_u].clone();
        let (target_hash, _) = find_element_by_id(&model, &target_id).expect("alive elem");
        let new_layer_id = find_layer_by_id(&model, &self.layer_ids[lidx_u])
            .expect("alive layer")
            .id;

        let changes = Changes {
            edits: vec![Edit::Restyle {
                target: Seen {
                    id: target_id,
                    hash: target_hash,
                },
                style: Restyle {
                    layer: Some(new_layer_id),
                    ..Restyle::default()
                },
            }],
            document: None,
        };

        let prev_oracle = self.oracle.clone();
        let live_applied = fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live restyle");
        let oracle_applied =
            fresh_cx(|cx| B::apply_oracle(&mut self.oracle, &changes, cx)).expect("oracle restyle");
        assert_eq!(live_applied, oracle_applied);

        self.push_undo(prev_oracle);
        self.elems[eidx_u].layer_idx = lidx;
        self.last_ok = true;
        self.assert_invariants();
    }

    fn move_line(&mut self, eidx: i64, dx: i64) {
        let eidx_u = eidx as usize;
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let target_id = self.elem_ids[eidx_u].clone();
        let (target_hash, _) = find_element_by_id(&model, &target_id).expect("alive elem");
        let changes = Changes {
            edits: vec![Edit::Transform {
                target: Seen {
                    id: target_id,
                    hash: target_hash,
                },
                transform: Affine::translation(dx as f64, 0.0),
            }],
            document: None,
        };

        let prev_oracle = self.oracle.clone();
        let live_applied = fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live move");
        let oracle_applied =
            fresh_cx(|cx| B::apply_oracle(&mut self.oracle, &changes, cx)).expect("oracle move");
        assert_eq!(live_applied, oracle_applied);

        self.push_undo(prev_oracle);
        self.elems[eidx_u].x += dx;
        self.last_ok = true;
        self.assert_invariants();
    }

    fn remove_line(&mut self, eidx: i64) {
        let eidx_u = eidx as usize;
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let target_id = self.elem_ids[eidx_u].clone();
        let (target_hash, _) = find_element_by_id(&model, &target_id).expect("alive elem");
        let changes = Changes {
            edits: vec![Edit::Remove {
                target: Seen {
                    id: target_id,
                    hash: target_hash,
                },
            }],
            document: None,
        };

        let prev_oracle = self.oracle.clone();
        let live_applied = fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live remove_line");
        let oracle_applied = fresh_cx(|cx| B::apply_oracle(&mut self.oracle, &changes, cx))
            .expect("oracle remove_line");
        assert_eq!(live_applied, oracle_applied);

        self.push_undo(prev_oracle);
        self.elems[eidx_u].alive = false;
        self.last_ok = true;
        self.assert_invariants();
    }

    fn fail_budget(&mut self) {
        let before_saved = fresh_cx(|cx| self.live.save(cx)).expect("save before budget fail");
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let changes = Changes {
            edits: vec![Edit::AddLayer {
                layer: Box::new(make_layer_from_model(&model, "BUDGET_TEST", false, true)),
            }],
            document: None,
        };
        let limits = Limits::default().with(Kind::Work, Limit::Finite(0));
        let res = run_cx(limits, |cx| self.live.apply(&changes, cx));
        assert!(res.is_err(), "{}: work=0 で apply が成功した", B::label());
        assert_eq!(
            fresh_cx(|cx| self.live.save(cx)).expect("save after budget fail"),
            before_saved
        );
        self.last_ok = false;
        self.assert_invariants();
    }

    fn do_undo(&mut self) {
        let undone = fresh_cx(|cx| self.live.undo(cx)).expect("live undo");
        if undone {
            let prev_oracle = self.oracle_undo.pop().expect("oracle_undo");
            let cur_oracle = std::mem::replace(&mut self.oracle, prev_oracle);
            self.oracle_redo.push(cur_oracle);

            let prev_lids = self.layer_ids_undo.pop().expect("layer_ids_undo");
            let cur_lids = std::mem::replace(&mut self.layer_ids, prev_lids);
            self.layer_ids_redo.push(cur_lids);

            let prev_eids = self.elem_ids_undo.pop().expect("elem_ids_undo");
            let cur_eids = std::mem::replace(&mut self.elem_ids, prev_eids);
            self.elem_ids_redo.push(cur_eids);

            let prev_snap = self.undo_stack.pop().expect("undo_stack");
            let cur_snap = self.snap_now();
            self.layers = prev_snap.layers;
            self.elems = prev_snap.elems;
            self.handseed = prev_snap.handseed;
            self.redo_stack.push(cur_snap);
        } else {
            assert!(self.undo_stack.is_empty());
        }
        self.last_ok = undone;
        self.assert_invariants();
    }

    fn do_redo(&mut self) {
        let redone = fresh_cx(|cx| self.live.redo(cx)).expect("live redo");
        if redone {
            let next_oracle = self.oracle_redo.pop().expect("oracle_redo");
            let cur_oracle = std::mem::replace(&mut self.oracle, next_oracle);
            self.oracle_undo.push(cur_oracle);

            let next_lids = self.layer_ids_redo.pop().expect("layer_ids_redo");
            let cur_lids = std::mem::replace(&mut self.layer_ids, next_lids);
            self.layer_ids_undo.push(cur_lids);

            let next_eids = self.elem_ids_redo.pop().expect("elem_ids_redo");
            let cur_eids = std::mem::replace(&mut self.elem_ids, next_eids);
            self.elem_ids_undo.push(cur_eids);

            let next_snap = self.redo_stack.pop().expect("redo_stack");
            let cur_snap = self.snap_now();
            self.layers = next_snap.layers;
            self.elems = next_snap.elems;
            self.handseed = next_snap.handseed;
            self.undo_stack.push(cur_snap);
        } else {
            assert!(self.redo_stack.is_empty());
        }
        self.last_ok = redone;
        self.assert_invariants();
    }
}

impl<B: AcadBackend> State<AcadEditDriver<B>> for AcadEditState {
    fn from_driver(driver: &AcadEditDriver<B>) -> Result<Self> {
        Ok(Self {
            layers: driver.layers.clone(),
            elems: driver.elems.clone(),
            handseed: driver.handseed,
            undo_stack: driver.undo_stack.clone(),
            redo_stack: driver.redo_stack.clone(),
            last_ok: driver.last_ok,
        })
    }
}

impl<B: AcadBackend> Driver for AcadEditDriver<B> {
    type State = AcadEditState;

    fn step(&mut self, step: &Step) -> Result {
        switch!(step {
            init => self.init(),
            add_layer(nm, frozen, visible) => self.add_layer(nm, frozen, visible),
            rename_layer(lidx, new_nm) => self.rename_layer(lidx, new_nm),
            remove_layer(lidx) => self.remove_layer(lidx),
            add_line(lidx, new_x) => self.add_line(lidx, new_x),
            restyle_layer(eidx, lidx) => self.restyle_layer(eidx, lidx),
            move_line(eidx, dx) => self.move_line(eidx, dx),
            remove_line(eidx) => self.remove_line(eidx),
            fail_budget => self.fail_budget(),
            do_undo => self.do_undo(),
            do_redo => self.do_redo(),
        })
    }
}

#[quint_run(
    spec = "../acad_edit.qnt",
    max_samples = 16,
    max_steps = 24,
    seed = "2026112921"
)]
fn mbt_acad_edit_dxf() -> impl Driver {
    AcadEditDriver::<DxfBackend>::default()
}

#[quint_run(
    spec = "../acad_edit.qnt",
    max_samples = 8,
    max_steps = 16,
    seed = "2026112922"
)]
fn mbt_acad_edit_dwg() -> impl Driver {
    AcadEditDriver::<DwgBackend>::default()
}
