//! `specs/ifc_graph_edit.qnt` のトレースを `IfcLive`（IFC-SPF および ifcZIP）と
//! 従来経路 `zumen_ifc::apply` の双方へリプレイし、
//! 共有 `IfcPropertySet` の CoW 分離・他要素非巻き添え・新規 Pset 追加・`IfcRoot` 属性変更・
//! 失敗/予算停止での完全ロールバック・`undo` / `redo`・保存バイト列一致を検証する MBT。

use std::collections::{BTreeMap, BTreeSet};

use quint_connect::*;
use serde::Deserialize;
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits};
use zumen_building::{Building, Literal, Property};
use zumen_ifc::{Edit, Ifc, IfcLive, NewLiteral, NewValue, RootAttribute, apply as ifc_apply};
use zumen_sdk::{Codec, Lift};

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

const UNKNOWN_IFC_ENTITY: &[u8] = b"#999=IFCCUSTOMUNKNOWN('keep_ifc_graph_mbt',42,(1.,2.));";
const KEEP_IFC_COMMENT: &[u8] = b"/* keep-ifc-graph-mbt */";

/// 3 つの `IFCDOOR`（#80, #81, #82）が 1 つの共有 `IfcPropertySet`（#200 `Pset_DoorCommon`）を
/// 1 本の `IfcRelDefinesByProperties`（#210）で共有する初期 IFC4 ファイル。
const INITIAL_IFC_SPF: &[u8] = b"ISO-10303-21;\n\
HEADER;\n\
FILE_DESCRIPTION((''),'2;1');\n\
FILE_NAME('','',(''),(''),'','','');\n\
FILE_SCHEMA(('IFC4'));\n\
ENDSEC;\n\
DATA;\n\
/* keep-ifc-graph-mbt */\n\
#1=IFCPROJECT('0000000000000000000001',$,'Project',$,$,$,$,$,#10);\n\
#10=IFCUNITASSIGNMENT((#11));\n\
#11=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n\
#34=IFCBUILDINGSTOREY('0000000000000000000034',$,'1F',$,$,$,$,$,.ELEMENT.,0.);\n\
#40=IFCRELAGGREGATES('0000000000000000000040',$,$,$,#1,(#34));\n\
#60=IFCRELCONTAINEDINSPATIALSTRUCTURE('0000000000000000000060',$,$,$,(#80,#81,#82),#34);\n\
#80=IFCDOOR('0000000000000000000080',$,'N0',$,$,$,$,'D0',2100.,$,.DOOR.,$,$);\n\
#81=IFCDOOR('0000000000000000000081',$,'N0',$,$,$,$,'D1',2100.,$,.DOOR.,$,$);\n\
#82=IFCDOOR('0000000000000000000082',$,'N0',$,$,$,$,'D2',2100.,$,.DOOR.,$,$);\n\
#201=IFCPROPERTYSINGLEVALUE('FireRating',$,IFCLABEL('10'),$);\n\
#202=IFCPROPERTYSINGLEVALUE('Acoustic',$,IFCLABEL('10'),$);\n\
#200=IFCPROPERTYSET('0000000000000000000200',$,'Pset_DoorCommon',$,(#201,#202));\n\
#210=IFCRELDEFINESBYPROPERTIES('0000000000000000000210',$,$,$,(#80,#81,#82),#200);\n\
#999=IFCCUSTOMUNKNOWN('keep_ifc_graph_mbt',42,(1.,2.));\n\
ENDSEC;\n\
END-ISO-10303-21;\n";

const DOOR_INSTANCES: [u64; 3] = [80, 81, 82];

fn name_for_ver(ver: i64) -> Option<String> {
    Some(format!("N{ver}"))
}

fn desc_for_ver(ver: i64) -> Option<String> {
    if ver == 0 {
        None
    } else {
        Some(format!("Desc-{ver}"))
    }
}

fn read_prop_int(props: &[Property], prop_name: &str) -> Option<i64> {
    for p in props {
        if p.name == prop_name
            && let Some(tv) = &p.value
            && let Literal::Text(s) = &tv.value
        {
            return Some(s.parse::<i64>().expect("int text property"));
        }
    }
    None
}

fn assert_step_instances_unique_and_unknown_intact(spf: &[u8]) {
    assert!(
        spf.windows(UNKNOWN_IFC_ENTITY.len())
            .any(|w| w == UNKNOWN_IFC_ENTITY),
        "未知エンティティ #999 の原本バイトが変化した"
    );
    assert!(
        spf.windows(KEEP_IFC_COMMENT.len())
            .any(|w| w == KEEP_IFC_COMMENT),
        "コメントの原本バイトが変化した"
    );
    let reread = fresh_cx(|cx| Ifc::read(spf, cx)).expect("reread saved IFC");
    let mut ids = BTreeSet::new();
    for rec in reread.records() {
        if let Some(id) = rec.id() {
            assert!(ids.insert(id), "STEP インスタンス番号 #{id} が重複した");
        }
    }
}

// ── Quint 射影状態 ──

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct PsetRecSnap {
    fire_rating: i64,
    acoustic: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct DoorRecSnap {
    name_ver: i64,
    desc_ver: i64,
    pset_id: i64,
    custom_val: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Snap {
    doors: Vec<DoorRecSnap>,
    psets: BTreeMap<i64, PsetRecSnap>,
    next_pset_id: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct IfcGraphState {
    doors: Vec<DoorRecSnap>,
    psets: BTreeMap<i64, PsetRecSnap>,
    next_pset_id: i64,
    undo_stack: Vec<Snap>,
    redo_stack: Vec<Snap>,
    last_cow_split: bool,
    last_ok: bool,
}

// ── MBT ドライバー ──

struct IfcGraphDriver {
    zipped: bool,
    live: IfcLive,
    oracle_bytes: Vec<u8>,
    oracle_undo: Vec<Vec<u8>>,
    oracle_redo: Vec<Vec<u8>>,
    doors: Vec<DoorRecSnap>,
    psets: BTreeMap<i64, PsetRecSnap>,
    next_pset_id: i64,
    undo_stack: Vec<Snap>,
    redo_stack: Vec<Snap>,
    last_cow_split: bool,
    last_ok: bool,
    seed_seq: u64,
}

impl IfcGraphDriver {
    fn new(zipped: bool) -> Self {
        let init_bytes = if zipped {
            zumen_zip::write(&[("model.ifc", INITIAL_IFC_SPF)]).expect("zip init ifc")
        } else {
            INITIAL_IFC_SPF.to_vec()
        };
        let live = fresh_cx(|cx| IfcLive::open(&init_bytes, cx)).expect("open IfcLive");
        Self {
            zipped,
            live,
            oracle_bytes: INITIAL_IFC_SPF.to_vec(),
            oracle_undo: Vec::new(),
            oracle_redo: Vec::new(),
            doors: Vec::new(),
            psets: BTreeMap::new(),
            next_pset_id: 1,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_cow_split: false,
            last_ok: true,
            seed_seq: 0,
        }
    }

    fn snap_now(&self) -> Snap {
        Snap {
            doors: self.doors.clone(),
            psets: self.psets.clone(),
            next_pset_id: self.next_pset_id,
        }
    }

    fn sharers_of(&self, pid: i64) -> usize {
        self.doors.iter().filter(|d| d.pset_id == pid).count()
    }

    fn next_seed(&mut self) -> Vec<u8> {
        self.seed_seq += 1;
        format!("ifc-mbt-seed-{}", self.seed_seq).into_bytes()
    }

    fn apply_both(&mut self, edits: &[Edit]) {
        let seed = self.next_seed();
        let prev_oracle = self.oracle_bytes.clone();
        let oracle_file = fresh_cx(|cx| Ifc::read(&self.oracle_bytes, cx)).expect("read oracle");
        let oracle_res =
            fresh_cx(|cx| ifc_apply(&oracle_file, edits, &seed, cx)).expect("oracle ifc_apply");
        let live_changed =
            fresh_cx(|cx| self.live.apply(edits, &seed, cx)).expect("live ifc apply");
        assert_eq!(
            live_changed, oracle_res.changed,
            "IfcLive::apply と zumen_ifc::apply の変更インスタンス数が不一致"
        );
        self.oracle_undo.push(prev_oracle);
        self.oracle_redo.clear();
        self.oracle_bytes = oracle_res.bytes;
    }

    fn assert_invariants(&self) {
        // 1. IfcLive::building() と従来経路 IfcFile::lift() の完全一致
        let oracle_file = fresh_cx(|cx| Ifc::read(&self.oracle_bytes, cx)).expect("read oracle");
        let oracle_building: Building = fresh_cx(|cx| oracle_file.lift(cx)).expect("lift oracle");
        assert_eq!(
            self.live.building(),
            &oracle_building,
            "IfcLive::building と従来経路 lift が不一致"
        );

        // 2. IfcLive::save_spf() と従来経路バイト列の 1 バイト一致
        let saved_spf = fresh_cx(|cx| self.live.save_spf(cx)).expect("save_spf");
        assert_eq!(
            saved_spf, self.oracle_bytes,
            "IfcLive::save_spf と従来経路 zumen_ifc::apply の出力バイト列が不一致"
        );
        assert_step_instances_unique_and_unknown_intact(&saved_spf);

        // 3. ifcZIP の場合は save() が有効な ZIP で中身が saved_spf と 1 バイト一致する
        if self.zipped {
            let saved_zip = fresh_cx(|cx| self.live.save(cx)).expect("save ifczip");
            let extracted = fresh_cx(|cx| {
                let archive = zumen_zip::read(&saved_zip, cx)?;
                let entry = archive.find("model.ifc").expect("model.ifc in zip");
                archive.extract(entry, cx)
            })
            .expect("extract ifczip");
            assert_eq!(extracted, saved_spf, "ifcZIP 展開結果が save_spf と不一致");
        }

        // 4. 履歴長の一致
        assert_eq!(self.live.undo_len(), self.undo_stack.len());
        assert_eq!(self.live.redo_len(), self.redo_stack.len());

        // 5. 全 3 要素の Name / Description / Pset_DoorCommon / Pset_Custom がモデルと完全一致（非巻き添え検証）
        let b = self.live.building();
        for (i, &inst) in DOOR_INSTANCES.iter().enumerate() {
            let eref = self
                .live
                .element_by_instance(inst)
                .unwrap_or_else(|| panic!("IFCDOOR #{inst} の ElementRef が見つからない"));
            let identity = b
                .components
                .identity
                .get(eref)
                .unwrap_or_else(|| panic!("IFCDOOR #{inst} の Identity がない"));
            let props = b
                .components
                .properties
                .get(eref)
                .unwrap_or_else(|| panic!("IFCDOOR #{inst} の Properties がない"));
            let expected = &self.doors[i];
            assert_eq!(
                identity.name,
                name_for_ver(expected.name_ver),
                "要素 #{inst} の Name 不一致"
            );
            assert_eq!(
                identity.description,
                desc_for_ver(expected.desc_ver),
                "要素 #{inst} の Description 不一致"
            );

            let pset_common = props
                .sets
                .iter()
                .find(|s| s.name == "Pset_DoorCommon")
                .unwrap_or_else(|| panic!("要素 #{inst} に Pset_DoorCommon がない"));
            let exp_pset = self
                .psets
                .get(&expected.pset_id)
                .expect("expected pset exists");
            assert_eq!(
                read_prop_int(&pset_common.properties, "FireRating"),
                Some(exp_pset.fire_rating),
                "要素 #{inst} の FireRating 不一致（共有 CoW 巻き添えの可能性）"
            );
            assert_eq!(
                read_prop_int(&pset_common.properties, "Acoustic"),
                Some(exp_pset.acoustic),
                "要素 #{inst} の Acoustic 不一致（共有 CoW 巻き添えの可能性）"
            );

            let pset_custom = props.sets.iter().find(|s| s.name == "Pset_Custom");
            if expected.custom_val == 0 {
                assert!(
                    pset_custom.is_none(),
                    "要素 #{inst} に未作成のはずの Pset_Custom が存在する"
                );
            } else {
                let s = pset_custom.unwrap_or_else(|| panic!("要素 #{inst} に Pset_Custom がない"));
                assert_eq!(
                    read_prop_int(&s.properties, "TagCode"),
                    Some(expected.custom_val),
                    "要素 #{inst} の Pset_Custom.TagCode 不一致"
                );
            }
        }
    }

    fn init(&mut self) {
        let init_bytes = if self.zipped {
            zumen_zip::write(&[("model.ifc", INITIAL_IFC_SPF)]).expect("zip init ifc")
        } else {
            INITIAL_IFC_SPF.to_vec()
        };
        self.live = fresh_cx(|cx| IfcLive::open(&init_bytes, cx)).expect("open IfcLive");
        self.oracle_bytes = INITIAL_IFC_SPF.to_vec();
        self.oracle_undo.clear();
        self.oracle_redo.clear();
        self.doors = vec![
            DoorRecSnap {
                name_ver: 0,
                desc_ver: 0,
                pset_id: 0,
                custom_val: 0,
            };
            3
        ];
        self.psets.clear();
        self.psets.insert(
            0,
            PsetRecSnap {
                fire_rating: 10,
                acoustic: 10,
            },
        );
        self.next_pset_id = 1;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.last_cow_split = false;
        self.last_ok = true;
        self.seed_seq = 0;
        self.assert_invariants();
    }

    fn edit_shared_prop(&mut self, e: i64, prop_kind: i64, new_val: i64) {
        let idx = e as usize;
        let inst = DOOR_INSTANCES[idx];
        let prop_name = if prop_kind == 0 {
            "FireRating"
        } else {
            "Acoustic"
        };
        let edit = Edit::Property {
            element: inst,
            set: "Pset_DoorCommon".to_owned(),
            name: prop_name.to_owned(),
            value: NewValue {
                type_name: "IfcLabel".to_owned(),
                literal: NewLiteral::Text(new_val.to_string()),
            },
        };

        let pid = self.doors[idx].pset_id;
        let shared = self.sharers_of(pid) > 1;
        let mut updated_pset = self.psets.get(&pid).expect("pset").clone();
        if prop_kind == 0 {
            updated_pset.fire_rating = new_val;
        } else {
            updated_pset.acoustic = new_val;
        }

        // 共有中なら CoW 分離で Pset_DoorCommon のインスタンス数が増えることも実ファイルで確認
        let psets_before = count_pset_door_common(&self.oracle_bytes);
        self.apply_both(&[edit]);
        let psets_after = count_pset_door_common(&self.oracle_bytes);
        if shared {
            assert_eq!(
                psets_after,
                psets_before + 1,
                "共有 Pset の書き換えで CoW 複製インスタンスが増えなかった"
            );
        } else {
            assert_eq!(
                psets_after, psets_before,
                "単独所有 Pset の書き換えで不要な Pset 複製が起きた"
            );
        }

        self.undo_stack.push(self.snap_now());
        self.redo_stack.clear();
        if shared {
            let new_pid = self.next_pset_id;
            self.next_pset_id += 1;
            self.doors[idx].pset_id = new_pid;
            self.psets.insert(new_pid, updated_pset);
            self.last_cow_split = true;
        } else {
            self.psets.insert(pid, updated_pset);
            self.last_cow_split = false;
        }
        self.last_ok = true;
        self.assert_invariants();
    }

    fn edit_custom_prop(&mut self, e: i64, new_val: i64) {
        let idx = e as usize;
        let inst = DOOR_INSTANCES[idx];
        let edit = Edit::Property {
            element: inst,
            set: "Pset_Custom".to_owned(),
            name: "TagCode".to_owned(),
            value: NewValue {
                type_name: "IfcLabel".to_owned(),
                literal: NewLiteral::Text(new_val.to_string()),
            },
        };
        self.apply_both(&[edit]);
        self.undo_stack.push(self.snap_now());
        self.redo_stack.clear();
        self.doors[idx].custom_val = new_val;
        self.last_cow_split = false;
        self.last_ok = true;
        self.assert_invariants();
    }

    fn edit_root_attr(&mut self, e: i64, attr_kind: i64, ver: i64) {
        let idx = e as usize;
        let inst = DOOR_INSTANCES[idx];
        let edit = if attr_kind == 0 {
            Edit::Attribute {
                element: inst,
                attribute: RootAttribute::Name,
                value: name_for_ver(ver),
            }
        } else {
            Edit::Attribute {
                element: inst,
                attribute: RootAttribute::Description,
                value: desc_for_ver(ver),
            }
        };
        self.apply_both(&[edit]);
        self.undo_stack.push(self.snap_now());
        self.redo_stack.clear();
        if attr_kind == 0 {
            self.doors[idx].name_ver = ver;
        } else {
            self.doors[idx].desc_ver = ver;
        }
        self.last_cow_split = false;
        self.last_ok = true;
        self.assert_invariants();
    }

    fn fail_apply(&mut self, fail_mode: i64) {
        let before_spf = fresh_cx(|cx| self.live.save_spf(cx)).expect("save before fail");
        let seed = b"ifc-fail-seed";
        let res = if fail_mode == 0 {
            // 存在しないインスタンス番号 (#99999)
            let edit = Edit::Attribute {
                element: 99999,
                attribute: RootAttribute::Name,
                value: Some("Ghost".to_owned()),
            };
            fresh_cx(|cx| self.live.apply(&[edit], seed, cx))
        } else {
            // 作業量 0 予算での変更
            let edit = Edit::Attribute {
                element: DOOR_INSTANCES[0],
                attribute: RootAttribute::Description,
                value: Some("BudgetFail".to_owned()),
            };
            let limits = Limits::default().with(Kind::Work, Limit::Finite(0));
            run_cx(limits, |cx| self.live.apply(&[edit], seed, cx))
        };
        assert!(res.is_err(), "fail_apply({fail_mode}) が成功した");
        assert_eq!(
            fresh_cx(|cx| self.live.save_spf(cx)).expect("save after fail"),
            before_spf
        );
        self.last_cow_split = false;
        self.last_ok = false;
        self.assert_invariants();
    }

    fn do_undo(&mut self) {
        let undone = fresh_cx(|cx| self.live.undo(cx)).expect("live undo");
        if undone {
            let prev_bytes = self.oracle_undo.pop().expect("oracle_undo");
            let cur_bytes = std::mem::replace(&mut self.oracle_bytes, prev_bytes);
            self.oracle_redo.push(cur_bytes);

            let prev_snap = self.undo_stack.pop().expect("undo_stack");
            let cur_snap = self.snap_now();
            self.doors = prev_snap.doors;
            self.psets = prev_snap.psets;
            self.next_pset_id = prev_snap.next_pset_id;
            self.redo_stack.push(cur_snap);
        } else {
            assert!(self.undo_stack.is_empty());
        }
        self.last_cow_split = false;
        self.last_ok = undone;
        self.assert_invariants();
    }

    fn do_redo(&mut self) {
        let redone = fresh_cx(|cx| self.live.redo(cx)).expect("live redo");
        if redone {
            let next_bytes = self.oracle_redo.pop().expect("oracle_redo");
            let cur_bytes = std::mem::replace(&mut self.oracle_bytes, next_bytes);
            self.oracle_undo.push(cur_bytes);

            let next_snap = self.redo_stack.pop().expect("redo_stack");
            let cur_snap = self.snap_now();
            self.doors = next_snap.doors;
            self.psets = next_snap.psets;
            self.next_pset_id = next_snap.next_pset_id;
            self.undo_stack.push(cur_snap);
        } else {
            assert!(self.redo_stack.is_empty());
        }
        self.last_cow_split = false;
        self.last_ok = redone;
        self.assert_invariants();
    }
}

fn count_pset_door_common(spf: &[u8]) -> usize {
    let file = fresh_cx(|cx| Ifc::read(spf, cx)).expect("read spf for count");
    file.records()
        .iter()
        .filter(|rec| {
            let raw = &spf[rec.span()];
            raw.windows(b"IFCPROPERTYSET(".len())
                .any(|w| w == b"IFCPROPERTYSET(")
                && raw
                    .windows(b"'Pset_DoorCommon'".len())
                    .any(|w| w == b"'Pset_DoorCommon'")
        })
        .count()
}

impl State<IfcGraphDriver> for IfcGraphState {
    fn from_driver(driver: &IfcGraphDriver) -> Result<Self> {
        Ok(Self {
            doors: driver.doors.clone(),
            psets: driver.psets.clone(),
            next_pset_id: driver.next_pset_id,
            undo_stack: driver.undo_stack.clone(),
            redo_stack: driver.redo_stack.clone(),
            last_cow_split: driver.last_cow_split,
            last_ok: driver.last_ok,
        })
    }
}

impl Driver for IfcGraphDriver {
    type State = IfcGraphState;

    fn step(&mut self, step: &Step) -> Result {
        switch!(step {
            init => self.init(),
            edit_shared_prop(e, prop_kind, new_val) => self.edit_shared_prop(e, prop_kind, new_val),
            edit_custom_prop(e, new_val) => self.edit_custom_prop(e, new_val),
            edit_root_attr(e, attr_kind, ver) => self.edit_root_attr(e, attr_kind, ver),
            fail_apply(fail_mode) => self.fail_apply(fail_mode),
            do_undo => self.do_undo(),
            do_redo => self.do_redo(),
        })
    }
}

#[quint_run(
    spec = "../ifc_graph_edit.qnt",
    max_samples = 20,
    max_steps = 25,
    seed = "2026112931"
)]
fn mbt_ifc_graph_edit_spf() -> impl Driver {
    IfcGraphDriver::new(false)
}

#[quint_run(
    spec = "../ifc_graph_edit.qnt",
    max_samples = 10,
    max_steps = 20,
    seed = "2026112932"
)]
fn mbt_ifc_graph_edit_ifczip() -> impl Driver {
    IfcGraphDriver::new(true)
}
