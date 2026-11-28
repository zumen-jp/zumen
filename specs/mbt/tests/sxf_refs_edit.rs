//! `specs/sxf_refs_edit.qnt` のトレースを SXF（SFC・P21・4 スレッド並列開き）の `SxfLive` と
//! 従来経路（`SxfFile::apply` + `Sxf::write`）の双方へリプレイし、
//! SXF 固有のレイヤ契約（`visible == printable`・非凍結・`$$SXF_dummy` 拒否・連番 ID・削除不可）、
//! 用紙空間要素の参照整合・空間選択・P21 インスタンス番号一意性・原本保持・`undo` / `redo`・
//! 1 バイト単位の保存等価性を検証する MBT。

use std::collections::BTreeSet;

use quint_connect::*;
use serde::Deserialize;
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits, Ref};
use zumen_drawing::{
    Affine, Changes, Color, ColorCode, ColorSystem, Drawing2D, Edit, Element, Hash, Inherit, Layer,
    LayerId, LayerState, PaperPoint, Placed, Restyle, Seen, Shape, SheetId, id,
};
use zumen_sdk::{Apply, Codec, Lift};
use zumen_sxf::{Mode, Sxf, SxfFile, SxfLive};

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

const UNKNOWN_SFC_FEATURE: &[u8] =
    b"/*SXF3\n#999 = custom_sxf_unknown(\\'keep_exact\\',77)\nSXF3*/";
const KEEP_SFC_COMMENT: &[u8] = b"/* keep-sxf-refs-mbt */";

/// 2 枚のレイヤ（#10 "L1", #11 "L2"）と用紙上の線分 2 本（#50, #51）および未知フィーチャを持つ初期 SFC。
const INITIAL_SFC_BYTES: &[u8] = b"ISO-10303-21;\n\
HEADER;\n\
FILE_SCHEMA(('ASSOCIATIVE_DRAUGHTING'));\n\
ENDSEC;\n\
DATA;\n\
/* keep-sxf-refs-mbt */\n\
/*SXF3\n#10 = layer_feature('L1','1')\nSXF3*/\n\
/*SXF3\n#11 = layer_feature('L2','1')\nSXF3*/\n\
/*SXF3\n#999 = custom_sxf_unknown(\\'keep_exact\\',77)\nSXF3*/\n\
/*SXF3\n#50 = line_feature('1','1','1','1','0','0','5','0')\nSXF3*/\n\
/*SXF3\n#51 = line_feature('2','2','1','1','10','10','15','10')\nSXF3*/\n\
/*SXF3\n#60 = drawing_sheet_feature('S','3','1','0','0')\nSXF3*/\n\
ENDSEC;\n\
END-ISO-10303-21;\n";

/// 初期 SFC と同じ 2 レイヤ（L1, L2）・既定義色 2 本（black=1, red=2）の最小 P21。
const INITIAL_P21_BYTES: &[u8] = b"ISO-10303-21;\n\
HEADER;\n\
FILE_DESCRIPTION(('SCADEC level2 AP202_mode'),'2;1');\n\
FILE_SCHEMA(('ASSOCIATIVE_DRAUGHTING'));\n\
ENDSEC;\n\
DATA;\n\
#5=CARTESIAN_POINT(' ',(0.,0.));\n\
#6=CARTESIAN_POINT(' ',(0.,0.));\n\
#10=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.));\n\
#20=DRAUGHTING_PRE_DEFINED_COLOUR('black');\n\
#21=DRAUGHTING_PRE_DEFINED_COLOUR('red');\n\
#30=DRAUGHTING_PRE_DEFINED_CURVE_FONT('continuous');\n\
#40=LENGTH_MEASURE_WITH_UNIT(POSITIVE_LENGTH_MEASURE(0.25),#10);\n\
#60=CURVE_STYLE(' ',#30,#40,#20);\n\
#61=CURVE_STYLE(' ',#30,#40,#21);\n\
#70=PRESENTATION_STYLE_ASSIGNMENT((#60));\n\
#71=PRESENTATION_STYLE_ASSIGNMENT((#61));\n\
#100=CARTESIAN_POINT(' ',(0.,0.));\n\
#110=CARTESIAN_POINT(' ',(5.,0.));\n\
#120=DIRECTION(' ',(1.,0.));\n\
#130=VECTOR(' ',#120,5.);\n\
#140=LINE(' ',#100,#130);\n\
#150=TRIMMED_CURVE(' ',#140,(#100),(#110),.T.,.CARTESIAN.);\n\
#160=ANNOTATION_CURVE_OCCURRENCE(' ',(#70),#150);\n\
#200=CARTESIAN_POINT(' ',(10.,10.));\n\
#210=CARTESIAN_POINT(' ',(15.,10.));\n\
#220=DIRECTION(' ',(1.,0.));\n\
#230=VECTOR(' ',#220,5.);\n\
#240=LINE(' ',#200,#230);\n\
#250=TRIMMED_CURVE(' ',#240,(#200),(#210),.T.,.CARTESIAN.);\n\
#260=ANNOTATION_CURVE_OCCURRENCE(' ',(#71),#250);\n\
#900=PRESENTATION_LAYER_ASSIGNMENT('L1',' ',(#5,#160));\n\
#910=PRESENTATION_LAYER_ASSIGNMENT('L2',' ',(#6,#260));\n\
#950=DRAWING_SHEET_REVISION('A3_horizontal',(#160,#260),' ',' ');\n\
ENDSEC;\n\
END-ISO-10303-21;\n";

fn initial_p21_bytes() -> &'static [u8] {
    INITIAL_P21_BYTES
}

fn write_sxf_file(file: &SxfFile) -> Vec<u8> {
    let mut out = Vec::new();
    fresh_cx(|cx| Sxf::write(file, &mut out, cx)).expect("Sxf::write");
    out
}

fn find_paper_elem_by_id<'a>(
    model: &'a Drawing2D,
    target_id: &str,
) -> Option<(Hash, &'a Element<PaperPoint>)> {
    let sheet = &model.sheets[0];
    let place = id::sheet(sheet);
    let mut namer = id::Namer::new(&place);
    for (idx, el) in sheet.elements.iter().enumerate() {
        if namer.next(idx, el) == target_id {
            return Some((Hash::element(el), el));
        }
    }
    None
}

fn find_layer_by_num(model: &Drawing2D, id_num: u32) -> Option<&Layer> {
    model.layers.iter().find(|l| l.id == LayerId(id_num))
}

fn make_sxf_layer(name: &str, visible: bool, printable: bool, frozen: bool) -> Layer {
    Layer {
        id: LayerId(0),
        name: name.to_owned(),
        state: Some(LayerState {
            visible,
            printable,
            editable: true,
            frozen,
        }),
        style: None,
        follows_placement: false,
        description: None,
        source: Ref::default(),
    }
}

fn assert_p21_instances_unique(bytes: &[u8]) {
    let reread = fresh_cx(|cx| Sxf::read(bytes, cx)).expect("reread p21");
    assert_eq!(reread.mode(), Mode::P21);
    let mut ids = BTreeSet::new();
    for rec in reread.records() {
        if let Some(id) = rec.id() {
            assert!(ids.insert(id), "P21 インスタンス番号 #{id} が重複した");
        }
    }
}

// ── Quint 射影状態 ──

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct SxfLayerSnap {
    id_num: i64,
    name: String,
    visible: bool,
    printable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct SxfElemSnap {
    alive: bool,
    layer_id: i64,
    x: i64,
    color: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Snap {
    layers: Vec<SxfLayerSnap>,
    elems: Vec<SxfElemSnap>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct SxfRefsState {
    layers: Vec<SxfLayerSnap>,
    elems: Vec<SxfElemSnap>,
    undo_stack: Vec<Snap>,
    redo_stack: Vec<Snap>,
    last_ok: bool,
}

// ── MBT ドライバー ──

struct SxfRefsDriver {
    mode: Mode,
    threads: usize,
    live: SxfLive,
    oracle: SxfFile,
    oracle_undo: Vec<SxfFile>,
    oracle_redo: Vec<SxfFile>,
    sheet_id: SheetId,
    sheet_place: String,
    template_line: Element<PaperPoint>,
    elem_ids: Vec<String>,
    elem_ids_undo: Vec<Vec<String>>,
    elem_ids_redo: Vec<Vec<String>>,
    layers: Vec<SxfLayerSnap>,
    elems: Vec<SxfElemSnap>,
    undo_stack: Vec<Snap>,
    redo_stack: Vec<Snap>,
    last_ok: bool,
    next_y: i64,
}

impl SxfRefsDriver {
    fn new(mode: Mode, threads: usize) -> Self {
        let bytes = match mode {
            Mode::Sfc => INITIAL_SFC_BYTES,
            Mode::P21 => initial_p21_bytes(),
        };
        let live =
            fresh_cx(|cx| SxfLive::open_with_threads(bytes, threads, cx)).expect("open live");
        let oracle = fresh_cx(|cx| Sxf::read(bytes, cx)).expect("read oracle");
        let model = fresh_cx(|cx| live.drawing(cx)).expect("init drawing");
        let sheet = &model.sheets[0];
        let sheet_place = id::sheet(sheet);
        let template_line = sheet.elements[0].clone();
        Self {
            mode,
            threads,
            live,
            oracle,
            oracle_undo: Vec::new(),
            oracle_redo: Vec::new(),
            sheet_id: sheet.id,
            sheet_place,
            template_line,
            elem_ids: Vec::new(),
            elem_ids_undo: Vec::new(),
            elem_ids_redo: Vec::new(),
            layers: Vec::new(),
            elems: Vec::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_ok: true,
            next_y: 20,
        }
    }

    fn snap_now(&self) -> Snap {
        Snap {
            layers: self.layers.clone(),
            elems: self.elems.clone(),
        }
    }

    fn push_undo(&mut self, prev_oracle: SxfFile) {
        self.oracle_undo.push(prev_oracle);
        self.oracle_redo.clear();
        self.elem_ids_undo.push(self.elem_ids.clone());
        self.elem_ids_redo.clear();
        self.undo_stack.push(self.snap_now());
        self.redo_stack.clear();
    }

    fn assert_invariants(&self) {
        // 1. SxfLive::drawing と従来経路 SxfFile::lift の完全一致
        let live_model = fresh_cx(|cx| self.live.drawing(cx)).expect("live drawing");
        let oracle_model = fresh_cx(|cx| self.oracle.lift(cx)).expect("oracle lift");
        assert_eq!(
            live_model, oracle_model,
            "{:?}: SxfLive::drawing と従来経路 lift が不一致",
            self.mode
        );

        // 2. SxfLive::save と従来経路 Sxf::write の 1 バイト一致
        let live_saved = fresh_cx(|cx| self.live.save(cx)).expect("live save");
        let oracle_saved = write_sxf_file(&self.oracle);
        assert_eq!(
            live_saved, oracle_saved,
            "{:?}: SxfLive::save と従来経路 Sxf::write が 1 バイト不一致",
            self.mode
        );

        // 3. モード固有の形式不変条件（SFC: 未知フィーチャ・コメント原本保持 / P21: STEP 番号一意性）
        match self.mode {
            Mode::Sfc => {
                assert!(
                    live_saved
                        .windows(UNKNOWN_SFC_FEATURE.len())
                        .any(|w| w == UNKNOWN_SFC_FEATURE),
                    "SFC: 未知フィーチャ #999 の原本バイトが変化した"
                );
                assert!(
                    live_saved
                        .windows(KEEP_SFC_COMMENT.len())
                        .any(|w| w == KEEP_SFC_COMMENT),
                    "SFC: コメントの原本バイトが変化した"
                );
            }
            Mode::P21 => {
                assert_p21_instances_unique(&live_saved);
            }
        }

        // 4. 保存バイトの再読モデル一致と履歴長一致
        let reread_model = fresh_cx(|cx| {
            let f = Sxf::read(&live_saved, cx)?;
            f.lift(cx)
        })
        .expect("reread saved sxf");
        assert_eq!(
            reread_model, live_model,
            "{:?}: 再読モデル不一致",
            self.mode
        );
        assert_eq!(self.live.undo_len(), self.undo_stack.len());
        assert_eq!(self.live.redo_len(), self.redo_stack.len());

        // 5. 全レイヤの連番 ID・名前・visible == printable がモデルと一致
        assert_eq!(live_model.layers.len(), self.layers.len());
        for expected in &self.layers {
            let actual = find_layer_by_num(&live_model, expected.id_num as u32)
                .unwrap_or_else(|| panic!("レイヤ {} が見つからない", expected.id_num));
            assert_eq!(actual.name, expected.name);
            let st = actual.state.expect("layer state");
            assert_eq!(st.visible, expected.visible);
            assert_eq!(st.printable, expected.printable);
            assert!(!st.frozen);
        }

        // 6. 全要素の生存件数・ID 一意性・所属レイヤ・X 座標・SXF 色番号および select_sheet 空間索引の一致
        let alive_count = self.elems.iter().filter(|e| e.alive).count();
        assert_eq!(
            live_model.sheets[0].elements.len(),
            alive_count,
            "{:?}: 用紙要素数が生存要素数と一致しない",
            self.mode
        );
        let mut alive_ids = BTreeSet::new();
        for (i, expected) in self.elems.iter().enumerate() {
            if expected.alive {
                let eid = &self.elem_ids[i];
                assert!(
                    alive_ids.insert(eid.as_str()),
                    "{:?}: 生存要素の正規 ID が重複している: {eid}",
                    self.mode
                );
                let (_, actual) = find_paper_elem_by_id(&live_model, eid).unwrap_or_else(|| {
                    panic!("{:?}: 生きた要素 {i} ({eid}) が図面にない", self.mode)
                });
                assert_eq!(actual.layer, LayerId(expected.layer_id as u32));
                let Shape::Line { start, .. } = actual.shape else {
                    panic!("線分以外が現れた");
                };
                assert_eq!(start.x.round() as i64, expected.x);
                let Inherit::Own(Color {
                    code:
                        Some(ColorCode {
                            system: ColorSystem::Sxf,
                            value,
                        }),
                    ..
                }) = actual.style.color
                else {
                    panic!("SXF 既定義色が取得できない: {:?}", actual.style.color);
                };
                assert_eq!(i64::from(value), expected.color);

                // select_sheet 空間索引が正規 ID を返すことを検証
                let rect = [start.x - 0.5, start.y - 0.5, start.x + 0.5, start.y + 0.5];
                let hit_ids: Vec<String> = self
                    .live
                    .select_sheet(rect)
                    .into_iter()
                    .filter_map(|rid| self.live.canonical_id(rid).map(str::to_owned))
                    .collect();
                assert!(
                    hit_ids.contains(eid),
                    "{:?}: select_sheet({rect:?}) が要素 {eid} を返さなかった: {hit_ids:?}",
                    self.mode
                );
            }
        }
        // 削除済み要素のうち、後続の追加でインスタンス番号が再利用されていないものは図面に存在しない
        for (i, expected) in self.elems.iter().enumerate() {
            if !expected.alive {
                let eid = &self.elem_ids[i];
                if !alive_ids.contains(eid.as_str()) {
                    assert!(
                        find_paper_elem_by_id(&live_model, eid).is_none(),
                        "{:?}: 削除済み要素 {i} ({eid}) が図面に残っている",
                        self.mode
                    );
                }
            }
        }
    }

    fn init(&mut self) {
        let bytes = match self.mode {
            Mode::Sfc => INITIAL_SFC_BYTES,
            Mode::P21 => initial_p21_bytes(),
        };
        self.live =
            fresh_cx(|cx| SxfLive::open_with_threads(bytes, self.threads, cx)).expect("open live");
        self.oracle = fresh_cx(|cx| Sxf::read(bytes, cx)).expect("read oracle");
        self.oracle_undo.clear();
        self.oracle_redo.clear();
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("init drawing");
        let sheet = &model.sheets[0];
        self.sheet_id = sheet.id;
        self.sheet_place = id::sheet(sheet);
        self.template_line = sheet.elements[0].clone();
        let mut namer = id::Namer::new(&self.sheet_place);
        self.elem_ids = vec![
            namer.next(0, &sheet.elements[0]),
            namer.next(1, &sheet.elements[1]),
        ];
        self.elem_ids_undo.clear();
        self.elem_ids_redo.clear();
        self.layers = vec![
            SxfLayerSnap {
                id_num: 1,
                name: "L1".to_owned(),
                visible: true,
                printable: true,
            },
            SxfLayerSnap {
                id_num: 2,
                name: "L2".to_owned(),
                visible: true,
                printable: true,
            },
        ];
        self.elems = vec![
            SxfElemSnap {
                alive: true,
                layer_id: 1,
                x: 0,
                color: 1,
            },
            SxfElemSnap {
                alive: true,
                layer_id: 2,
                x: 10,
                color: 2,
            },
        ];
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.last_ok = true;
        self.next_y = 20;
        self.assert_invariants();
    }

    fn add_layer(&mut self, nm: String, vis: bool, prt: bool, frozen: bool) {
        let ok = nm != "$$SXF_dummy_bad" && vis == prt && !frozen;
        let changes = Changes {
            edits: vec![Edit::AddLayer {
                layer: Box::new(make_sxf_layer(&nm, vis, prt, frozen)),
            }],
            document: None,
        };
        if !ok {
            let before_saved = fresh_cx(|cx| self.live.save(cx)).expect("save before bad");
            assert!(
                fresh_cx(|cx| self.live.apply(&changes, cx)).is_err(),
                "{:?}: SXF 制約違反の AddLayer({nm}, vis={vis}, prt={prt}, frozen={frozen}) が成功した",
                self.mode
            );
            let mut oracle_clone = self.oracle.clone();
            assert!(fresh_cx(|cx| oracle_clone.apply(&changes, cx)).is_err());
            assert_eq!(
                fresh_cx(|cx| self.live.save(cx)).expect("save after bad"),
                before_saved
            );
            self.last_ok = false;
        } else {
            let prev_oracle = self.oracle.clone();
            let live_applied =
                fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live add_layer");
            let oracle_applied =
                fresh_cx(|cx| self.oracle.apply(&changes, cx)).expect("oracle add_layer");
            assert_eq!(live_applied, oracle_applied);

            self.push_undo(prev_oracle);
            let next_id = (self.layers.len() + 1) as i64;
            self.layers.push(SxfLayerSnap {
                id_num: next_id,
                name: nm,
                visible: vis,
                printable: prt,
            });
            self.last_ok = true;
        }
        self.assert_invariants();
    }

    fn replace_layer(&mut self, lidx: i64, nm: String, vis: bool, prt: bool, frozen: bool) {
        let lidx_u = lidx as usize;
        let ok = nm != "$$SXF_dummy_bad" && vis == prt && !frozen;
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let existing =
            find_layer_by_num(&model, self.layers[lidx_u].id_num as u32).expect("existing layer");
        let changes = Changes {
            edits: vec![Edit::ReplaceLayer {
                target: Seen {
                    id: id::layer(existing),
                    hash: Hash::layer(existing),
                },
                layer: Box::new(make_sxf_layer(&nm, vis, prt, frozen)),
            }],
            document: None,
        };
        if !ok {
            let before_saved = fresh_cx(|cx| self.live.save(cx)).expect("save before bad replace");
            assert!(
                fresh_cx(|cx| self.live.apply(&changes, cx)).is_err(),
                "{:?}: SXF 制約違反の ReplaceLayer が成功した",
                self.mode
            );
            let mut oracle_clone = self.oracle.clone();
            assert!(fresh_cx(|cx| oracle_clone.apply(&changes, cx)).is_err());
            assert_eq!(
                fresh_cx(|cx| self.live.save(cx)).expect("save after bad replace"),
                before_saved
            );
            self.last_ok = false;
        } else {
            let prev_oracle = self.oracle.clone();
            let live_applied =
                fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live replace_layer");
            let oracle_applied =
                fresh_cx(|cx| self.oracle.apply(&changes, cx)).expect("oracle replace_layer");
            assert_eq!(live_applied, oracle_applied);

            self.push_undo(prev_oracle);
            self.layers[lidx_u].name = nm;
            self.layers[lidx_u].visible = vis;
            self.layers[lidx_u].printable = prt;
            self.last_ok = true;
        }
        self.assert_invariants();
    }

    fn fail_remove_layer(&mut self, lidx: i64) {
        let lidx_u = lidx as usize;
        let before_saved = fresh_cx(|cx| self.live.save(cx)).expect("save before remove_layer");
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let existing =
            find_layer_by_num(&model, self.layers[lidx_u].id_num as u32).expect("existing layer");
        let changes = Changes {
            edits: vec![Edit::RemoveLayer {
                target: Seen {
                    id: id::layer(existing),
                    hash: Hash::layer(existing),
                },
            }],
            document: None,
        };
        assert!(
            fresh_cx(|cx| self.live.apply(&changes, cx)).is_err(),
            "{:?}: 未対応のはずの RemoveLayer が成功した",
            self.mode
        );
        let mut oracle_clone = self.oracle.clone();
        assert!(fresh_cx(|cx| oracle_clone.apply(&changes, cx)).is_err());
        assert_eq!(
            fresh_cx(|cx| self.live.save(cx)).expect("save after remove_layer"),
            before_saved
        );
        self.last_ok = false;
        self.assert_invariants();
    }

    fn add_line(&mut self, lidx: i64, new_x: i64, col: i64) {
        let layer_id = self.layers[lidx as usize].id_num;
        let y = self.next_y as f64;
        self.next_y += 10;

        let mut new_el = self.template_line.clone();
        new_el.layer = LayerId(layer_id as u32);
        new_el.style.color = Inherit::Own(Color {
            code: Some(ColorCode {
                system: ColorSystem::Sxf,
                value: col as u32,
            }),
            rgb: None,
        });
        new_el.shape = Shape::Line {
            start: PaperPoint {
                sheet: self.sheet_id,
                x: new_x as f64,
                y,
            },
            end: PaperPoint {
                sheet: self.sheet_id,
                x: (new_x + 5) as f64,
                y,
            },
        };
        new_el.source = Ref::default();

        let changes = Changes {
            edits: vec![Edit::Add {
                place: self.sheet_place.clone(),
                element: Box::new(Placed::Paper(new_el)),
            }],
            document: None,
        };
        let prev_oracle = self.oracle.clone();
        let live_applied = fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live add_line");
        let oracle_applied =
            fresh_cx(|cx| self.oracle.apply(&changes, cx)).expect("oracle add_line");
        assert_eq!(live_applied, oracle_applied);
        let new_id = live_applied[0].id.clone().expect("added line id");

        self.push_undo(prev_oracle);
        self.elem_ids.push(new_id);
        self.elems.push(SxfElemSnap {
            alive: true,
            layer_id,
            x: new_x,
            color: col,
        });
        self.last_ok = true;
        self.assert_invariants();
    }

    fn restyle_line(&mut self, eidx: i64, lidx: i64, col: i64) {
        let eidx_u = eidx as usize;
        let layer_id = self.layers[lidx as usize].id_num;
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let target_id = self.elem_ids[eidx_u].clone();
        let (target_hash, _) = find_paper_elem_by_id(&model, &target_id).expect("alive elem");

        let changes = Changes {
            edits: vec![Edit::Restyle {
                target: Seen {
                    id: target_id,
                    hash: target_hash,
                },
                style: Restyle {
                    layer: Some(LayerId(layer_id as u32)),
                    color: Some(Inherit::Own(Color {
                        code: Some(ColorCode {
                            system: ColorSystem::Sxf,
                            value: col as u32,
                        }),
                        rgb: None,
                    })),
                    ..Restyle::default()
                },
            }],
            document: None,
        };
        let prev_oracle = self.oracle.clone();
        let live_applied = fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live restyle");
        let oracle_applied =
            fresh_cx(|cx| self.oracle.apply(&changes, cx)).expect("oracle restyle");
        assert_eq!(live_applied, oracle_applied);

        self.push_undo(prev_oracle);
        self.elems[eidx_u].layer_id = layer_id;
        self.elems[eidx_u].color = col;
        self.last_ok = true;
        self.assert_invariants();
    }

    fn move_line(&mut self, eidx: i64, dx: i64) {
        let eidx_u = eidx as usize;
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let target_id = self.elem_ids[eidx_u].clone();
        let (target_hash, _) = find_paper_elem_by_id(&model, &target_id).expect("alive elem");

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
        let oracle_applied = fresh_cx(|cx| self.oracle.apply(&changes, cx)).expect("oracle move");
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
        let (target_hash, _) = find_paper_elem_by_id(&model, &target_id).expect("alive elem");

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
        let live_applied = fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live remove");
        let oracle_applied = fresh_cx(|cx| self.oracle.apply(&changes, cx)).expect("oracle remove");
        assert_eq!(live_applied, oracle_applied);

        self.push_undo(prev_oracle);
        self.elems[eidx_u].alive = false;
        self.last_ok = true;
        self.assert_invariants();
    }

    fn fail_budget(&mut self) {
        let before_saved = fresh_cx(|cx| self.live.save(cx)).expect("save before budget fail");
        let changes = Changes {
            edits: vec![Edit::AddLayer {
                layer: Box::new(make_sxf_layer("BUDGET", true, true, false)),
            }],
            document: None,
        };
        let limits = Limits::default().with(Kind::Work, Limit::Finite(0));
        let res = run_cx(limits, |cx| self.live.apply(&changes, cx));
        assert!(res.is_err(), "{:?}: work=0 で apply が成功した", self.mode);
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

            let prev_eids = self.elem_ids_undo.pop().expect("elem_ids_undo");
            let cur_eids = std::mem::replace(&mut self.elem_ids, prev_eids);
            self.elem_ids_redo.push(cur_eids);

            let prev_snap = self.undo_stack.pop().expect("undo_stack");
            let cur_snap = self.snap_now();
            self.layers = prev_snap.layers;
            self.elems = prev_snap.elems;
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

            let next_eids = self.elem_ids_redo.pop().expect("elem_ids_redo");
            let cur_eids = std::mem::replace(&mut self.elem_ids, next_eids);
            self.elem_ids_undo.push(cur_eids);

            let next_snap = self.redo_stack.pop().expect("redo_stack");
            let cur_snap = self.snap_now();
            self.layers = next_snap.layers;
            self.elems = next_snap.elems;
            self.undo_stack.push(cur_snap);
        } else {
            assert!(self.redo_stack.is_empty());
        }
        self.last_ok = redone;
        self.assert_invariants();
    }
}

impl State<SxfRefsDriver> for SxfRefsState {
    fn from_driver(driver: &SxfRefsDriver) -> Result<Self> {
        Ok(Self {
            layers: driver.layers.clone(),
            elems: driver.elems.clone(),
            undo_stack: driver.undo_stack.clone(),
            redo_stack: driver.redo_stack.clone(),
            last_ok: driver.last_ok,
        })
    }
}

impl Driver for SxfRefsDriver {
    type State = SxfRefsState;

    fn step(&mut self, step: &Step) -> Result {
        switch!(step {
            init => self.init(),
            add_layer(nm, vis, prt, frozen) => self.add_layer(nm, vis, prt, frozen),
            replace_layer(lidx, nm, vis, prt, frozen) => self.replace_layer(lidx, nm, vis, prt, frozen),
            fail_remove_layer(lidx) => self.fail_remove_layer(lidx),
            add_line(lidx, new_x, col) => self.add_line(lidx, new_x, col),
            restyle_line(eidx, lidx, col) => self.restyle_line(eidx, lidx, col),
            move_line(eidx, dx) => self.move_line(eidx, dx),
            remove_line(eidx) => self.remove_line(eidx),
            fail_budget => self.fail_budget(),
            do_undo => self.do_undo(),
            do_redo => self.do_redo(),
        })
    }
}

#[quint_run(
    spec = "../sxf_refs_edit.qnt",
    max_samples = 16,
    max_steps = 24,
    seed = "2026112941"
)]
fn mbt_sxf_refs_edit_sfc() -> impl Driver {
    SxfRefsDriver::new(Mode::Sfc, 1)
}

#[quint_run(
    spec = "../sxf_refs_edit.qnt",
    max_samples = 16,
    max_steps = 24,
    seed = "2026112942"
)]
fn mbt_sxf_refs_edit_p21() -> impl Driver {
    SxfRefsDriver::new(Mode::P21, 1)
}

#[quint_run(
    spec = "../sxf_refs_edit.qnt",
    max_samples = 10,
    max_steps = 20,
    seed = "2026112943"
)]
fn mbt_sxf_refs_edit_sfc_parallel() -> impl Driver {
    SxfRefsDriver::new(Mode::Sfc, 4)
}
