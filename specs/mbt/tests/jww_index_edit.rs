//! `specs/jww_index_edit.qnt` のトレースを `JwwLive` と従来経路（`JwwFile::apply` + `Jww::write`）の
//! 双方へリプレイし、ハンドルなしレコード番号・`RankBitset` 順位 ID・削除シフト・空間選択・
//! `undo` / `redo`・保存バイト列の完全等価性を検証する MBT。

use std::sync::OnceLock;

use quint_connect::*;
use serde::Deserialize;
use zumen_abi1::{Session, Status};
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits, Ref};
use zumen_drawing::{
    Affine, Changes, Color, ColorCode, ColorSystem, Drawing2D, Edit, Element, Hash, Inherit,
    ModelPoint, Placed, Restyle, Seen, Shape, SpaceId, id,
};
use zumen_jww::{Jww, JwwFile, JwwLive};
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

/// 3 本の線分（始点 X = 0, 10, 20、長さ 5、異なる Y 座標）を持つ最小 JWW バイト列を 1 度だけ生成する。
fn initial_jww_bytes() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    BYTES.get_or_init(|| {
        let dxf =
            b"0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n\
                    0\nSECTION\n2\nENTITIES\n\
                    0\nLINE\n5\n21\n8\n0\n10\n0.0\n20\n0.0\n11\n5.0\n21\n0.0\n\
                    0\nLINE\n5\n22\n8\n0\n10\n10.0\n20\n10.0\n11\n15.0\n21\n10.0\n\
                    0\nLINE\n5\n23\n8\n0\n10\n20.0\n20\n20.0\n11\n25.0\n21\n20.0\n\
                    0\nENDSEC\n0\nEOF\n";
        let mut sess = Session::new(b"").expect("session");
        sess.push(b"src.dxf", dxf).expect("push");
        let cancel = CancelToken::new();
        assert_eq!(
            sess.call(br#"{"v":1,"op":"open","input":"src.dxf"}"#, &cancel)
                .status,
            Status::Ok
        );
        assert_eq!(
            sess.call(
                br#"{"v":1,"op":"convert","doc":"src.dxf","format":"jww","to":"init.jww"}"#,
                &cancel
            )
            .status,
            Status::Ok
        );
        let raw = sess.take(0).expect("jww blob");
        // 全 3 線分の初期ペン番号を 1 に統一する
        let mut file = fresh_cx(|cx| Jww::read(&raw, cx)).expect("read init jww");
        let model = fresh_cx(|cx| file.lift(cx)).expect("lift init jww");
        let space = &model.spaces[0];
        let place = id::space(space.id);
        let mut namer = id::Namer::new(&place);
        let edits: Vec<Edit> = space
            .elements
            .iter()
            .enumerate()
            .map(|(idx, el)| Edit::Restyle {
                target: Seen {
                    id: namer.next(idx, el),
                    hash: Hash::element(el),
                },
                style: Restyle {
                    color: Some(Inherit::Own(Color {
                        code: Some(ColorCode {
                            system: ColorSystem::Jww,
                            value: 1,
                        }),
                        rgb: None,
                    })),
                    ..Restyle::default()
                },
            })
            .collect();
        fresh_cx(|cx| {
            file.apply(
                &Changes {
                    edits,
                    document: None,
                },
                cx,
            )
        })
        .expect("normalize pen=1");
        let mut out = Vec::new();
        fresh_cx(|cx| Jww::write(&file, &mut out, cx)).expect("write normalized jww");
        out
    })
}

fn write_jww_file(file: &JwwFile) -> Vec<u8> {
    let mut out = Vec::new();
    fresh_cx(|cx| Jww::write(file, &mut out, cx)).expect("Jww::write");
    out
}

type ModelElemEntry<'a> = (String, Hash, &'a Element<ModelPoint>);

fn space_elements_with_ids(
    model: &Drawing2D,
    default_space: SpaceId,
) -> (SpaceId, Vec<ModelElemEntry<'_>>) {
    let Some(space) = model.spaces.first() else {
        return (default_space, Vec::new());
    };
    let place = id::space(space.id);
    let mut namer = id::Namer::new(&place);
    let items = space
        .elements
        .iter()
        .enumerate()
        .map(|(i, el)| (namer.next(i, el), Hash::element(el), el))
        .collect();
    (space.id, items)
}

fn element_start_x_and_pen(el: &Element<ModelPoint>) -> (i64, i64) {
    let x = match &el.shape {
        Shape::Line { start, .. } => start.x.round() as i64,
        other => panic!("線分以外が現れた: {other:?}"),
    };
    let pen = match el.style.color {
        Inherit::Own(Color {
            code:
                Some(ColorCode {
                    system: ColorSystem::Jww,
                    value,
                }),
            ..
        }) => i64::from(value),
        other => panic!("JWW ペン色が取得できない: {other:?}"),
    };
    (x, pen)
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct ElemSnap {
    origin: String,
    alive: bool,
    x: i64,
    pen: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Snap {
    elems: Vec<ElemSnap>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct JwwIndexState {
    elems: Vec<ElemSnap>,
    undo_stack: Vec<Snap>,
    redo_stack: Vec<Snap>,
    last_shifted: bool,
    last_ok: bool,
}

struct JwwIndexDriver {
    threads: usize,
    live: JwwLive,
    oracle_file: JwwFile,
    oracle_undo: Vec<JwwFile>,
    oracle_redo: Vec<JwwFile>,
    base_space: SpaceId,
    template_element: Element<ModelPoint>,
    elems: Vec<ElemSnap>,
    undo_stack: Vec<Snap>,
    redo_stack: Vec<Snap>,
    last_shifted: bool,
    last_ok: bool,
    next_born_y: i64,
}

impl JwwIndexDriver {
    fn new(threads: usize) -> Self {
        let bytes = initial_jww_bytes();
        let live =
            fresh_cx(|cx| JwwLive::open_with_threads(bytes, threads, cx)).expect("open live");
        let oracle_file = fresh_cx(|cx| Jww::read(bytes, cx)).expect("read oracle");
        let init_model = fresh_cx(|cx| live.drawing(cx)).expect("init drawing");
        let base_space = init_model.spaces[0].id;
        let template_element = init_model.spaces[0].elements[0].clone();
        Self {
            threads,
            live,
            oracle_file,
            oracle_undo: Vec::new(),
            oracle_redo: Vec::new(),
            base_space,
            template_element,
            elems: Vec::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_shifted: false,
            last_ok: true,
            next_born_y: 30,
        }
    }

    fn slot_at_rank(&self, pos: usize) -> Option<usize> {
        let mut seen = 0usize;
        for (i, e) in self.elems.iter().enumerate() {
            if e.alive {
                if seen == pos {
                    return Some(i);
                }
                seen += 1;
            }
        }
        None
    }

    /// 毎ステップで `JwwLive` ↔ 従来経路 `JwwFile` の図面モデル・保存バイト・空間選択・順位 ID を全照合する。
    fn assert_invariants(&self) {
        let live_model = fresh_cx(|cx| self.live.drawing(cx)).expect("live.drawing");
        let oracle_model = fresh_cx(|cx| self.oracle_file.lift(cx)).expect("oracle.lift");
        assert_eq!(
            live_model, oracle_model,
            "JwwLive::drawing と従来経路 JwwFile::lift が不一致"
        );

        let live_saved = fresh_cx(|cx| self.live.save(cx)).expect("live.save");
        let oracle_saved = write_jww_file(&self.oracle_file);
        assert_eq!(
            live_saved, oracle_saved,
            "JwwLive::save と従来経路 Jww::write がバイト単位で不一致"
        );

        let reread_model = fresh_cx(|cx| {
            let f = Jww::read(&live_saved, cx)?;
            f.lift(cx)
        })
        .expect("re-read saved jww");
        assert_eq!(
            reread_model, live_model,
            "保存バイト列の再読モデルが JwwLive::drawing と不一致"
        );

        // Quint 仕様の生存要素列（rank 順）と Drawing2D 要素列の 1 対 1 一致
        let (space_id, items) = space_elements_with_ids(&live_model, self.base_space);
        let expected_alive: Vec<&ElemSnap> = self.elems.iter().filter(|e| e.alive).collect();
        assert_eq!(
            items.len(),
            expected_alive.len(),
            "生存要素数が Quint モデルと不一致"
        );
        for ((elem_id, _hash, el), expected) in items.iter().zip(expected_alive.iter()) {
            let (actual_x, actual_pen) = element_start_x_and_pen(el);
            assert_eq!(actual_x, expected.x, "要素 {elem_id} の X 座標が不一致");
            assert_eq!(
                actual_pen, expected.pen,
                "要素 {elem_id} のペン番号が不一致"
            );

            // 空間選択（SpatialGrid + RankBitset 正規 ID 変換）が現在の順位 ID を返すことを検証
            let Shape::Line { start, .. } = el.shape else {
                unreachable!()
            };
            let rect = [start.x - 0.5, start.y - 0.5, start.x + 0.5, start.y + 0.5];
            let hits = fresh_cx(|cx| self.live.select_in_space(space_id, rect, cx))
                .expect("select_in_space");
            assert!(
                hits.contains(elem_id),
                "select_in_space({rect:?}) が要素 {elem_id} を返さなかった: {hits:?}"
            );
        }
    }

    fn init(&mut self) {
        let bytes = initial_jww_bytes();
        self.live =
            fresh_cx(|cx| JwwLive::open_with_threads(bytes, self.threads, cx)).expect("open live");
        self.oracle_file = fresh_cx(|cx| Jww::read(bytes, cx)).expect("read oracle");
        self.oracle_undo.clear();
        self.oracle_redo.clear();
        self.elems = vec![
            ElemSnap {
                origin: "base".to_owned(),
                alive: true,
                x: 0,
                pen: 1,
            },
            ElemSnap {
                origin: "base".to_owned(),
                alive: true,
                x: 10,
                pen: 1,
            },
            ElemSnap {
                origin: "base".to_owned(),
                alive: true,
                x: 20,
                pen: 1,
            },
        ];
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.last_shifted = false;
        self.last_ok = true;
        self.next_born_y = 30;
        self.assert_invariants();
    }

    fn add_line(&mut self, new_x: i64, pen: i64) {
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let y = self.next_born_y as f64;
        self.next_born_y += 10;

        let mut new_el = self.template_element.clone();
        new_el.style.color = Inherit::Own(Color {
            code: Some(ColorCode {
                system: ColorSystem::Jww,
                value: pen as u32,
            }),
            rgb: None,
        });
        new_el.shape = Shape::Line {
            start: ModelPoint {
                space: self.base_space,
                x: new_x as f64,
                y,
            },
            end: ModelPoint {
                space: self.base_space,
                x: (new_x + 5) as f64,
                y,
            },
        };
        new_el.source = Ref::default();
        let changes = Changes {
            edits: vec![Edit::Add {
                place: id::space(self.base_space),
                element: Box::new(Placed::Model(new_el)),
            }],
            document: None,
        };

        let prev_file = self.oracle_file.clone();
        let before_ids: Vec<String> = space_elements_with_ids(&model, self.base_space)
            .1
            .into_iter()
            .map(|(id, _, _)| id)
            .collect();

        if before_ids.is_empty() {
            // 要素が 0 件になった空間では group_counts == 0 かつ active_classes 空のため
            // JwwLive と JwwFile の双方が Rejected で無変更になることを検証する
            let before_saved = fresh_cx(|cx| self.live.save(cx)).expect("save before empty add");
            let live_res = fresh_cx(|cx| self.live.apply(&changes, cx));
            let oracle_res = fresh_cx(|cx| self.oracle_file.apply(&changes, cx));
            assert!(
                live_res.is_err(),
                "空空間への JwwLive::apply(Add) が成功した"
            );
            assert!(
                oracle_res.is_err(),
                "空空間への JwwFile::apply(Add) が成功した"
            );
            assert_eq!(
                fresh_cx(|cx| self.live.save(cx)).expect("save after empty add"),
                before_saved
            );
            self.last_shifted = false;
            self.last_ok = false;
            self.assert_invariants();
            return;
        }

        let live_applied = fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live add");
        let oracle_applied =
            fresh_cx(|cx| self.oracle_file.apply(&changes, cx)).expect("oracle add");
        assert_eq!(live_applied, oracle_applied);

        let after_model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing after add");
        let after_ids: Vec<String> = space_elements_with_ids(&after_model, self.base_space)
            .1
            .into_iter()
            .map(|(id, _, _)| id)
            .collect();
        // 末尾追加では既存要素の順位 ID が 1 つも変わらないことを実測検証
        assert_eq!(&after_ids[..before_ids.len()], before_ids.as_slice());

        self.oracle_undo.push(prev_file);
        self.oracle_redo.clear();
        self.undo_stack.push(Snap {
            elems: self.elems.clone(),
        });
        self.redo_stack.clear();
        self.elems.push(ElemSnap {
            origin: "born".to_owned(),
            alive: true,
            x: new_x,
            pen,
        });
        self.last_shifted = false;
        self.last_ok = true;
        self.assert_invariants();
    }

    fn move_at(&mut self, pos: i64, dx: i64) {
        let pos_u = pos as usize;
        let slot = self.slot_at_rank(pos_u).expect("alive rank for move");
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let (_, items) = space_elements_with_ids(&model, self.base_space);
        let (target_id, target_hash, _) = &items[pos_u];
        let changes = Changes {
            edits: vec![Edit::Transform {
                target: Seen {
                    id: target_id.clone(),
                    hash: *target_hash,
                },
                transform: Affine::translation(dx as f64, 0.0),
            }],
            document: None,
        };

        let prev_file = self.oracle_file.clone();
        let live_applied = fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live move");
        let oracle_applied =
            fresh_cx(|cx| self.oracle_file.apply(&changes, cx)).expect("oracle move");
        assert_eq!(live_applied, oracle_applied);

        self.oracle_undo.push(prev_file);
        self.oracle_redo.clear();
        self.undo_stack.push(Snap {
            elems: self.elems.clone(),
        });
        self.redo_stack.clear();
        self.elems[slot].x += dx;
        self.last_shifted = false;
        self.last_ok = true;
        self.assert_invariants();
    }

    fn restyle_at(&mut self, pos: i64, pen: i64) {
        let pos_u = pos as usize;
        let slot = self.slot_at_rank(pos_u).expect("alive rank for restyle");
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let (_, items) = space_elements_with_ids(&model, self.base_space);
        let (target_id, target_hash, _) = &items[pos_u];
        let changes = Changes {
            edits: vec![Edit::Restyle {
                target: Seen {
                    id: target_id.clone(),
                    hash: *target_hash,
                },
                style: Restyle {
                    color: Some(Inherit::Own(Color {
                        code: Some(ColorCode {
                            system: ColorSystem::Jww,
                            value: pen as u32,
                        }),
                        rgb: None,
                    })),
                    ..Restyle::default()
                },
            }],
            document: None,
        };

        let prev_file = self.oracle_file.clone();
        let live_applied = fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live restyle");
        let oracle_applied =
            fresh_cx(|cx| self.oracle_file.apply(&changes, cx)).expect("oracle restyle");
        assert_eq!(live_applied, oracle_applied);

        self.oracle_undo.push(prev_file);
        self.oracle_redo.clear();
        self.undo_stack.push(Snap {
            elems: self.elems.clone(),
        });
        self.redo_stack.clear();
        self.elems[slot].pen = pen;
        self.last_shifted = false;
        self.last_ok = true;
        self.assert_invariants();
    }

    fn remove_at(&mut self, pos: i64) {
        let pos_u = pos as usize;
        let slot = self.slot_at_rank(pos_u).expect("alive rank for remove");
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let (_, items) = space_elements_with_ids(&model, self.base_space);
        let before_ids: Vec<String> = items.iter().map(|(id, _, _)| id.clone()).collect();
        let (target_id, target_hash, _) = &items[pos_u];
        let changes = Changes {
            edits: vec![Edit::Remove {
                target: Seen {
                    id: target_id.clone(),
                    hash: *target_hash,
                },
            }],
            document: None,
        };

        let prev_file = self.oracle_file.clone();
        let live_applied = fresh_cx(|cx| self.live.apply(&changes, cx)).expect("live remove");
        let oracle_applied =
            fresh_cx(|cx| self.oracle_file.apply(&changes, cx)).expect("oracle remove");
        assert_eq!(live_applied, oracle_applied);

        let after_model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing after remove");
        let after_ids: Vec<String> = space_elements_with_ids(&after_model, self.base_space)
            .1
            .into_iter()
            .map(|(id, _, _)| id)
            .collect();
        // 削除対象より後ろに残った要素の ID が 1 つでも前へ詰まったかを実測する
        let trailing_before = &before_ids[pos_u + 1..];
        let trailing_after = &after_ids[pos_u..];
        assert_eq!(trailing_before.len(), trailing_after.len());
        let shifted = trailing_before
            .iter()
            .zip(trailing_after.iter())
            .any(|(b, a)| b != a);

        self.oracle_undo.push(prev_file);
        self.oracle_redo.clear();
        self.undo_stack.push(Snap {
            elems: self.elems.clone(),
        });
        self.redo_stack.clear();
        self.elems[slot].alive = false;
        self.last_shifted = shifted;
        self.last_ok = true;
        self.assert_invariants();
    }

    fn fail_apply(&mut self, fail_mode: i64) {
        let before_saved = fresh_cx(|cx| self.live.save(cx)).expect("save before fail");
        let model = fresh_cx(|cx| self.live.drawing(cx)).expect("drawing");
        let (_, items) = space_elements_with_ids(&model, self.base_space);

        let res = if fail_mode == 0 {
            // 古いハッシュでの削除は必ず拒否される
            let target_id = items
                .first()
                .map_or_else(|| "space/0/r999".to_owned(), |(id, _, _)| id.clone());
            let changes = Changes {
                edits: vec![Edit::Remove {
                    target: Seen {
                        id: target_id,
                        hash: Hash::document(b"stale-hash"),
                    },
                }],
                document: None,
            };
            fresh_cx(|cx| self.live.apply(&changes, cx))
        } else {
            // 作業量 0 予算での変更は必ず停止する
            let changes = if let Some((id, hash, _)) = items.first() {
                Changes {
                    edits: vec![Edit::Transform {
                        target: Seen {
                            id: id.clone(),
                            hash: *hash,
                        },
                        transform: Affine::translation(1.0, 0.0),
                    }],
                    document: None,
                }
            } else {
                Changes {
                    edits: vec![Edit::Add {
                        place: id::space(self.base_space),
                        element: Box::new(Placed::Model(self.template_element.clone())),
                    }],
                    document: None,
                }
            };
            let limits = Limits::default().with(Kind::Work, Limit::Finite(0));
            run_cx(limits, |cx| self.live.apply(&changes, cx))
        };
        assert!(res.is_err(), "fail_apply({fail_mode}) が成功してしまった");
        let after_saved = fresh_cx(|cx| self.live.save(cx)).expect("save after fail");
        assert_eq!(
            after_saved, before_saved,
            "失敗した apply で保存バイトが変化した"
        );

        self.last_shifted = false;
        self.last_ok = false;
        self.assert_invariants();
    }

    fn do_undo(&mut self) {
        let undone = fresh_cx(|cx| self.live.undo(cx)).expect("live undo");
        if undone {
            let prev_file = self.oracle_undo.pop().expect("oracle undo non-empty");
            let cur_file = std::mem::replace(&mut self.oracle_file, prev_file);
            self.oracle_redo.push(cur_file);

            let prev_snap = self.undo_stack.pop().expect("undo_stack non-empty");
            let cur_elems = std::mem::replace(&mut self.elems, prev_snap.elems);
            self.redo_stack.push(Snap { elems: cur_elems });
        } else {
            assert!(self.undo_stack.is_empty());
        }
        self.last_shifted = false;
        self.last_ok = undone;
        self.assert_invariants();
    }

    fn do_redo(&mut self) {
        let redone = fresh_cx(|cx| self.live.redo(cx)).expect("live redo");
        if redone {
            let next_file = self.oracle_redo.pop().expect("oracle redo non-empty");
            let cur_file = std::mem::replace(&mut self.oracle_file, next_file);
            self.oracle_undo.push(cur_file);

            let next_snap = self.redo_stack.pop().expect("redo_stack non-empty");
            let cur_elems = std::mem::replace(&mut self.elems, next_snap.elems);
            self.undo_stack.push(Snap { elems: cur_elems });
        } else {
            assert!(self.redo_stack.is_empty());
        }
        self.last_shifted = false;
        self.last_ok = redone;
        self.assert_invariants();
    }
}

impl State<JwwIndexDriver> for JwwIndexState {
    fn from_driver(driver: &JwwIndexDriver) -> Result<Self> {
        Ok(Self {
            elems: driver.elems.clone(),
            undo_stack: driver.undo_stack.clone(),
            redo_stack: driver.redo_stack.clone(),
            last_shifted: driver.last_shifted,
            last_ok: driver.last_ok,
        })
    }
}

impl Driver for JwwIndexDriver {
    type State = JwwIndexState;

    fn step(&mut self, step: &Step) -> Result {
        switch!(step {
            init => self.init(),
            add_line(new_x, pen) => self.add_line(new_x, pen),
            move_at(pos, dx) => self.move_at(pos, dx),
            restyle_at(pos, pen) => self.restyle_at(pos, pen),
            remove_at(pos) => self.remove_at(pos),
            fail_apply(fail_mode) => self.fail_apply(fail_mode),
            do_undo => self.do_undo(),
            do_redo => self.do_redo(),
        })
    }
}

#[quint_run(
    spec = "../jww_index_edit.qnt",
    max_samples = 20,
    max_steps = 25,
    seed = "2026112911"
)]
fn mbt_jww_index_edit_single_thread() -> impl Driver {
    JwwIndexDriver::new(1)
}

#[quint_run(
    spec = "../jww_index_edit.qnt",
    max_samples = 12,
    max_steps = 25,
    seed = "2026112912"
)]
fn mbt_jww_index_edit_parallel_open() -> impl Driver {
    JwwIndexDriver::new(4)
}
