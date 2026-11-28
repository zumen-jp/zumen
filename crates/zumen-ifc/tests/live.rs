//! IFC 常駐文書エンジン（[`IfcLive`]）の統合テスト（#878）。
#![cfg(feature = "building")]

use std::path::{Path, PathBuf};

use zumen_base::{Budget, CancelToken, Code, Cx, Diagnostics, Kind, Limit, Limits, Stop};
use zumen_building::{Building, ElementRef, Hash};
#[cfg(feature = "ids")]
use zumen_ids::Lookup;
use zumen_ifc::{
    Edit, Ifc, IfcFile, IfcLive, IfcZip, NewElement, NewLiteral, NewMaterial, NewPlacement,
    NewSpace, NewType, NewValue, RootAttribute, SpaceKind, Target, TextEncoding, apply,
};
#[cfg(feature = "ids")]
use zumen_ifc::{Express, IdsLookup};
use zumen_sdk::{Codec, Error, Lift};

#[cfg(test)]
fn gid(n: u32) -> String {
    format!("{n:0>22}")
}

#[cfg(test)]
fn with_cx<T>(f: impl FnOnce(&mut Cx) -> T) -> (T, Diagnostics) {
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let out = f(&mut Cx::new(&mut budget, &mut diag, &cancel));
    (out, diag)
}

#[cfg(test)]
fn read_file(src: &[u8]) -> IfcFile {
    with_cx(|cx| Ifc::read(src, cx)).0.unwrap()
}

#[cfg(test)]
fn lift_building(src: &[u8]) -> Building {
    let file = read_file(src);
    with_cx(|cx| file.lift(cx)).0.unwrap()
}

#[cfg(test)]
fn element_hashes(building: &Building) -> Vec<Option<Hash>> {
    let mut out = Vec::with_capacity(building.elements().len());
    for idx in 0..building.elements().len() {
        let elem = ElementRef(idx as u32);
        let h = with_cx(|cx| Hash::element_checked(building, elem, cx))
            .0
            .unwrap();
        out.push(h);
    }
    out
}

#[cfg(test)]
fn rich_sample_ifc() -> String {
    let lines = [
        format!(
            "#1=IFCPROJECT('{}',#2,'Main Project',$,$,$,$,$,#10);",
            gid(1)
        ),
        "#2=IFCOWNERHISTORY($,$,$,.ADDED.,$,$,$,0);".to_owned(),
        "#10=IFCUNITASSIGNMENT((#11,#12));".to_owned(),
        "#11=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);".to_owned(),
        "#12=IFCSIUNIT(*,.AREAUNIT.,$,.SQUARE_METRE.);".to_owned(),
        "#13=IFCSIUNIT(*,.VOLUMEUNIT.,$,.CUBIC_METRE.);".to_owned(),
        format!(
            "#15=IFCBUILDING('{}',#2,'Tower',$,$,$,$,$,.ELEMENT.,0.,$,$);",
            gid(15)
        ),
        format!(
            "#20=IFCBUILDINGSTOREY('{}',#2,'1F',$,$,$,$,$,.ELEMENT.,3000.);",
            gid(20)
        ),
        format!("#21=IFCRELAGGREGATES('{}',#2,$,$,#15,(#20));", gid(21)),
        format!(
            "#25=IFCRELCONTAINEDINSPATIALSTRUCTURE('{}',#2,$,$,(#30,#31,#32,#33),#20);",
            gid(25)
        ),
        format!(
            "#30=IFCWALL('{}',#2,'Wall A',$,$,$,$,$,.STANDARD.);",
            gid(30)
        ),
        format!("#31=IFCWALL('{}',#2,'Wall B',$,$,$,$,$,$);", gid(31)),
        format!(
            "#32=IFCDOOR('{}',#2,'Door 1',$,$,$,$,$,$,$,$,$,$);",
            gid(32)
        ),
        format!("#33=IFCSLAB('{}',#2,'Slab 1',$,$,$,$,$,.FLOOR.);", gid(33)),
        format!(
            "#34=IFCDOORTYPE('{}',#2,'DoorType A',$,$,(#60),$,$,$,.DOOR.,$,$,$);",
            gid(34)
        ),
        "#40=IFCPROPERTYSINGLEVALUE('FireRating',$,IFCLABEL('EI30'),$);".to_owned(),
        "#41=IFCPROPERTYSINGLEVALUE('IsExternal',$,IFCBOOLEAN(.F.),$);".to_owned(),
        "#44=IFCPROPERTYSINGLEVALUE('NetArea',$,IFCAREAMEASURE(12.5),#12);".to_owned(),
        format!(
            "#42=IFCPROPERTYSET('{}',#2,'Pset_WallCommon',$,(#40,#41,#44));",
            gid(42)
        ),
        format!(
            "#43=IFCRELDEFINESBYPROPERTIES('{}',#2,$,$,(#30,#31),#42);",
            gid(43)
        ),
        "#50=IFCPROPERTYSINGLEVALUE('FireRating',$,IFCLABEL('EI60'),$);".to_owned(),
        format!(
            "#51=IFCPROPERTYSET('{}',#2,'Pset_DoorCommon',$,(#50));",
            gid(51)
        ),
        format!(
            "#52=IFCRELDEFINESBYPROPERTIES('{}',#2,$,$,(#32),#51);",
            gid(52)
        ),
        // #50 を別のセット #55 とも共有させ、共有プロパティ単体の写し作成を検証する
        format!(
            "#55=IFCPROPERTYSET('{}',#2,'Pset_SharedPropHolder',$,(#50));",
            gid(55)
        ),
        format!(
            "#56=IFCRELDEFINESBYPROPERTIES('{}',#2,$,$,(#31),#55);",
            gid(56)
        ),
        "#59=IFCPROPERTYSINGLEVALUE('Reference',$,IFCIDENTIFIER('D1'),$);".to_owned(),
        format!(
            "#60=IFCPROPERTYSET('{}',#2,'Pset_DoorTypeCommon',$,(#59));",
            gid(60)
        ),
        "#70=IFCMATERIAL('Concrete',$,$);".to_owned(),
        format!(
            "#75=IFCRELASSOCIATESMATERIAL('{}',#2,$,$,(#30,#31),#70);",
            gid(75)
        ),
        "#81=IFCQUANTITYVOLUME('NetVolume',$,#13,4.25,'w*h*t');".to_owned(),
        format!(
            "#80=IFCELEMENTQUANTITY('{}',#2,'Qto_WallBaseQuantities',$,'BaseQuantities',(#81));",
            gid(80)
        ),
        format!(
            "#82=IFCRELDEFINESBYPROPERTIES('{}',#2,$,$,(#30),#80);",
            gid(82)
        ),
    ];
    format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');\nFILE_NAME('rich.ifc','2026-01-01T00:00:00',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n{}\nENDSEC;\nEND-ISO-10303-21;\n",
        lines.join("\n")
    )
}

#[cfg(test)]
fn prop_edit(element: u64, set: &str, name: &str, type_name: &str, literal: NewLiteral) -> Edit {
    Edit::Property {
        element,
        set: set.to_owned(),
        name: name.to_owned(),
        value: NewValue {
            type_name: type_name.to_owned(),
            literal,
        },
    }
}

#[cfg(test)]
fn collect_ifc_samples(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_ifc_samples(&path, out);
        } else if path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|ext| {
                ext.eq_ignore_ascii_case("ifc") || ext.eq_ignore_ascii_case("ifczip")
            })
        {
            out.push(path);
        }
    }
}

#[test]
fn multi_step_edits_save_building_hash_and_undo_redo_parity() {
    let initial_text = rich_sample_ifc();
    let initial_bytes = initial_text.as_bytes().to_vec();

    let mut live = with_cx(|cx| IfcLive::open(&initial_bytes, cx)).0.unwrap();
    assert!(live.is_clean());
    assert!(!live.is_zip());
    assert_eq!(live.schema(), b"IFC4");
    assert_eq!(live.state_id(), 0);

    let initial_building = lift_building(&initial_bytes);
    assert_eq!(live.building(), &initial_building);
    assert_eq!(with_cx(|cx| live.save_spf(cx)).0.unwrap(), initial_bytes);

    let steps: Vec<(Vec<Edit>, &[u8])> = vec![
        // Step 1: 専用セット内の共有 IfcPropertySingleValue (#50) の写し作成と更新
        (
            vec![prop_edit(
                32,
                "Pset_DoorCommon",
                "FireRating",
                "IfcLabel",
                NewLiteral::Text("EI90".to_owned()),
            )],
            b"seed-step-1",
        ),
        // Step 2: 共有セット (#42) の写し作成（兄弟 #31 の RelationSource.position が 1 -> 0 に詰まる）
        (
            vec![prop_edit(
                30,
                "Pset_WallCommon",
                "FireRating",
                "IfcLabel",
                NewLiteral::Text("EI120".to_owned()),
            )],
            b"seed-step-2",
        ),
        // Step 3: 新規セットと複数型（Text / Real+単位 / Integer / Boolean / Logical）の追加
        (
            vec![
                prop_edit(
                    33,
                    "Pset_SlabCommon",
                    "Reference",
                    "IfcIdentifier",
                    NewLiteral::Text("SL-01".to_owned()),
                ),
                prop_edit(
                    33,
                    "Pset_SlabCommon",
                    "Thickness",
                    "IfcPositiveLengthMeasure",
                    NewLiteral::Real(220.0),
                ),
                prop_edit(
                    33,
                    "Pset_SlabCommon",
                    "Count",
                    "IfcInteger",
                    NewLiteral::Integer(4),
                ),
                prop_edit(
                    33,
                    "Pset_SlabCommon",
                    "LoadBearing",
                    "IfcBoolean",
                    NewLiteral::Boolean(true),
                ),
                prop_edit(
                    33,
                    "Pset_SlabCommon",
                    "Combustible",
                    "IfcLogical",
                    NewLiteral::Logical(None),
                ),
            ],
            b"seed-step-3",
        ),
        // Step 4: 型要素 (#34, IfcDoorType) の既存セット変更と新規セット追加
        (
            vec![
                prop_edit(
                    34,
                    "Pset_DoorTypeCommon",
                    "Reference",
                    "IfcIdentifier",
                    NewLiteral::Text("D2".to_owned()),
                ),
                prop_edit(
                    34,
                    "Pset_DoorTypeExtra",
                    "AcousticRating",
                    "IfcLabel",
                    NewLiteral::Text("STC-45".to_owned()),
                ),
            ],
            b"seed-step-4",
        ),
        // Step 5: Attribute 変更（IfcProject 名・IfcBuildingStorey の Level 名・非 ASCII と絵文字・Name 削除による Identity 消去）
        (
            vec![
                Edit::Attribute {
                    element: 1,
                    attribute: RootAttribute::Name,
                    value: Some("プロジェクト改".to_owned()),
                },
                Edit::Attribute {
                    element: 20,
                    attribute: RootAttribute::Name,
                    value: Some("1階ロビー".to_owned()),
                },
                Edit::Attribute {
                    element: 30,
                    attribute: RootAttribute::Name,
                    value: Some("外壁 'A' \\ 🧱".to_owned()),
                },
                Edit::Attribute {
                    element: 30,
                    attribute: RootAttribute::Description,
                    value: Some("耐火壁".to_owned()),
                },
                Edit::Attribute {
                    element: 31,
                    attribute: RootAttribute::Name,
                    value: None,
                },
            ],
            b"seed-step-5",
        ),
        // Step 6: L1 で直接 IfcPropertySet (#42) と IfcElementQuantity (#80) の Name を書き換え
        (
            vec![
                Edit::Attribute {
                    element: 42,
                    attribute: RootAttribute::Name,
                    value: Some("Pset_WallCommon_B".to_owned()),
                },
                Edit::Attribute {
                    element: 80,
                    attribute: RootAttribute::Name,
                    value: Some("Qto_WallBase_Renamed".to_owned()),
                },
            ],
            b"seed-step-6",
        ),
        // Step 7: 前の段階で新設したセット（#30 の Pset_WallCommon と #33 の Pset_SlabCommon）の再編集
        (
            vec![
                prop_edit(
                    30,
                    "Pset_WallCommon",
                    "ThermalTransmittance",
                    "IfcReal",
                    NewLiteral::Real(0.35),
                ),
                prop_edit(
                    33,
                    "Pset_SlabCommon",
                    "Thickness",
                    "IfcPositiveLengthMeasure",
                    NewLiteral::Real(250.0),
                ),
            ],
            b"seed-step-7",
        ),
    ];

    let mut snapshots: Vec<(Vec<u8>, Building, Vec<Option<Hash>>)> = vec![(
        initial_bytes.clone(),
        initial_building.clone(),
        element_hashes(&initial_building),
    )];

    let mut seq_bytes = initial_bytes;
    for (step_idx, (edits, seed)) in steps.iter().enumerate() {
        let seq_file = read_file(&seq_bytes);
        let seq_applied = with_cx(|cx| apply(&seq_file, edits, seed, cx)).0.unwrap();
        seq_bytes = seq_applied.bytes;

        let live_changed = with_cx(|cx| live.apply(edits, seed, cx)).0.unwrap();
        assert_eq!(
            live_changed,
            seq_applied.changed,
            "step {} changed count mismatch",
            step_idx + 1
        );
        assert!(!live.take_dirty_element_spans().is_empty());

        let saved = with_cx(|cx| live.save_spf(cx)).0.unwrap();
        assert_eq!(saved, seq_bytes, "step {} SPF byte mismatch", step_idx + 1);

        let expected_building = lift_building(&seq_bytes);
        assert_eq!(
            live.building(),
            &expected_building,
            "step {} Building mismatch",
            step_idx + 1
        );
        let expected_hashes = element_hashes(&expected_building);
        assert_eq!(
            element_hashes(live.building()),
            expected_hashes,
            "step {} element hash mismatch",
            step_idx + 1
        );

        snapshots.push((seq_bytes.clone(), expected_building, expected_hashes));
    }

    assert_eq!(live.undo_len(), steps.len());
    assert_eq!(live.redo_len(), 0);

    // 全段を 1 段ずつ取り消し、各段のバイト列・Building・ハッシュ一致を確かめる
    for rev_idx in (0..steps.len()).rev() {
        assert!(with_cx(|cx| live.undo(cx)).0.unwrap());
        let (exp_bytes, exp_building, exp_hashes) = &snapshots[rev_idx];
        assert_eq!(
            &with_cx(|cx| live.save_spf(cx)).0.unwrap(),
            exp_bytes,
            "undo to step {rev_idx} byte mismatch"
        );
        assert_eq!(
            live.building(),
            exp_building,
            "undo to step {rev_idx} Building mismatch"
        );
        assert_eq!(&element_hashes(live.building()), exp_hashes);
    }
    assert!(live.is_clean());
    assert!(!with_cx(|cx| live.undo(cx)).0.unwrap());

    // 全段を 1 段ずつやり直し、各段のバイト列・Building・ハッシュ一致を確かめる
    for (fwd_idx, (exp_bytes, exp_building, exp_hashes)) in snapshots.iter().enumerate().skip(1) {
        assert!(with_cx(|cx| live.redo(cx)).0.unwrap());
        assert_eq!(
            &with_cx(|cx| live.save_spf(cx)).0.unwrap(),
            exp_bytes,
            "redo to step {fwd_idx} byte mismatch"
        );
        assert_eq!(
            live.building(),
            exp_building,
            "redo to step {fwd_idx} Building mismatch"
        );
        assert_eq!(&element_hashes(live.building()), exp_hashes);
    }
    assert!(!with_cx(|cx| live.redo(cx)).0.unwrap());
}

#[test]
fn ifczip_roundtrip_edit_and_undo_restores_exact_archive_bytes() {
    let spf = rich_sample_ifc();
    let mut zip_bytes = zumen_zip::write(&[("nested/model.ifc", spf.as_bytes())]).unwrap();
    // 元の ZIP の末尾コメント領域の違いも未編集・取り消し後にそのまま戻ることを確かめる
    let archive_check = with_cx(|cx| IfcZip::read(&zip_bytes, cx)).0.unwrap();
    assert_eq!(archive_check.name(), "nested/model.ifc");

    let mut live = with_cx(|cx| IfcLive::open(&zip_bytes, cx)).0.unwrap();
    assert!(live.is_zip());
    assert_eq!(live.zip_entry(), Some("nested/model.ifc"));
    assert!(live.is_clean());
    assert_eq!(with_cx(|cx| live.save(cx)).0.unwrap(), zip_bytes);

    let edits = [prop_edit(
        32,
        "Pset_DoorCommon",
        "FireRating",
        "IfcLabel",
        NewLiteral::Text("EI120".to_owned()),
    )];
    let _ = with_cx(|cx| live.apply(&edits, b"zip-seed", cx)).0.unwrap();
    assert!(!live.is_clean());

    let edited_zip = with_cx(|cx| live.save(cx)).0.unwrap();
    assert_ne!(edited_zip, zip_bytes);
    let reopened = with_cx(|cx| IfcZip::read(&edited_zip, cx)).0.unwrap();
    assert_eq!(reopened.name(), "nested/model.ifc");

    let orig_file = read_file(spf.as_bytes());
    let expected_spf = with_cx(|cx| apply(&orig_file, &edits, b"zip-seed", cx))
        .0
        .unwrap()
        .bytes;
    let mut reopened_spf = Vec::new();
    with_cx(|cx| Ifc::write(reopened.ifc(), &mut reopened_spf, cx))
        .0
        .unwrap();
    assert_eq!(reopened_spf, expected_spf);

    assert!(with_cx(|cx| live.undo(cx)).0.unwrap());
    assert!(live.is_clean());
    let restored_zip = with_cx(|cx| live.save(cx)).0.unwrap();
    assert_eq!(restored_zip, zip_bytes);
    zip_bytes.clear();
}

#[test]
fn crlf_and_duplicate_id_byte_for_byte_parity() {
    let crlf_src = concat!(
        "ISO-10303-21;\r\n",
        "HEADER;\r\n",
        "FILE_DESCRIPTION(('ViewDefinition [x]'),'2;1');\r\n",
        "FILE_NAME('dup.ifc','2026-01-01T00:00:00',(''),(''),'','','');\r\n",
        "FILE_SCHEMA(('IFC4'));\r\n",
        "ENDSEC;\r\n",
        "DATA;\r\n",
        "/* leading comment */\r\n",
        "#1=IFCPROJECT('0000000000000000000001',#2,'Proj',$,$,$,$,$,$);\r\n",
        "#2=IFCOWNERHISTORY($,$,$,.ADDED.,$,$,$,0);\r\n",
        "#30=IFCWALL( '0000000000000000000030' , #2 , 'First' , $ , $ , $ , $ , $ , $ );\r\n",
        "/* duplicate #30 kept verbatim */\r\n",
        "#30=IFCWALL( '0000000000000000000030' , #2 , 'Duplicate' , $ , $ , $ , $ , $ , $ );\r\n",
        "ENDSEC;\r\n",
        "END-ISO-10303-21;\r\n",
    );

    let file = read_file(crlf_src.as_bytes());
    let mut live = with_cx(|cx| IfcLive::open(crlf_src.as_bytes(), cx))
        .0
        .unwrap();

    let edits = [
        Edit::Attribute {
            element: 30,
            attribute: RootAttribute::Name,
            value: Some("UpdatedFirst".to_owned()),
        },
        prop_edit(
            30,
            "Pset_WallCommon",
            "Reference",
            "IfcIdentifier",
            NewLiteral::Text("W-1".to_owned()),
        ),
    ];

    let expected = with_cx(|cx| apply(&file, &edits, b"crlf", cx))
        .0
        .unwrap()
        .bytes;
    let _ = with_cx(|cx| live.apply(&edits, b"crlf", cx)).0.unwrap();
    let got = with_cx(|cx| live.save_spf(cx)).0.unwrap();
    assert_eq!(got, expected);

    assert!(with_cx(|cx| live.undo(cx)).0.unwrap());
    assert_eq!(
        with_cx(|cx| live.save_spf(cx)).0.unwrap(),
        crlf_src.as_bytes()
    );
}

/// セットとプロパティの名前を、開いたファイルの文字コードの指定で比べる。CP932 で読むファイルでは、
/// エスケープで書いた日本語の名前のセットとプロパティを書き換え、従来どおり読むファイルでは新しいセットを足す。
/// どちらも今までの経路（[`apply`]）とバイト列が一致し、2 回目の変更も一致する
#[test]
fn set_and_property_names_follow_the_text_encoding_like_apply() {
    // 「テスト」の CP932 のエスケープ。`\X\83` が手がかりになる
    let name = r"\X\83\X\65\X\83\X\58\X\83\X\67";
    let src = format!(
        concat!(
            "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('','',(''),(''),'','','');\n",
            "FILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n",
            "#1=IFCPROJECT('{p}',#2,'P',$,$,$,$,$,$);\n",
            "#2=IFCOWNERHISTORY($,$,$,.ADDED.,$,$,$,0);\n",
            "#30=IFCWALL('{w}',#2,'W',$,$,$,$,$,.NOTDEFINED.);\n",
            "#40=IFCPROPERTYSINGLEVALUE('{n}',$,IFCLABEL('A'),$);\n",
            "#41=IFCPROPERTYSET('{s}',#2,'{n}',$,(#40));\n",
            "#42=IFCRELDEFINESBYPROPERTIES('{r}',#2,$,$,(#30),#41);\n",
            "ENDSEC;\nEND-ISO-10303-21;\n"
        ),
        p = gid(1),
        w = gid(30),
        s = gid(41),
        r = gid(42),
        n = name,
    );
    let edits = [prop_edit(
        30,
        "テスト",
        "テスト",
        "IfcLabel",
        NewLiteral::Text("B".to_owned()),
    )];
    let again = [prop_edit(
        30,
        "テスト",
        "テスト",
        "IfcLabel",
        NewLiteral::Text("C".to_owned()),
    )];
    for (encoding, shift_jis) in [
        (zumen_ifc::TextEncoding::Auto, true),
        (zumen_ifc::TextEncoding::ShiftJis, true),
        (zumen_ifc::TextEncoding::Iso8859_1, false),
    ] {
        let mut file = read_file(src.as_bytes());
        file.set_text_encoding(encoding);
        let mut live = with_cx(|cx| IfcLive::from_file(file.clone(), 1, cx))
            .0
            .unwrap();
        assert_eq!(live.text_encoding(), encoding);
        assert_eq!(live.reads_shift_jis(), shift_jis);

        let expected = with_cx(|cx| apply(&file, &edits, b"seed", cx)).0.unwrap();
        let changed = with_cx(|cx| live.apply(&edits, b"seed", cx)).0.unwrap();
        assert_eq!(changed, expected.changed, "{encoding:?}");
        let saved = with_cx(|cx| live.save_spf(cx)).0.unwrap();
        assert_eq!(saved, expected.bytes, "{encoding:?}");
        // CP932 で読むなら、元のプロパティを書き換えるだけで、インスタンスを足さない
        assert_eq!(saved.len() < src.len() + 40, shift_jis, "{encoding:?}");

        // 書き戻したファイルを読み直して当てた 2 回目とも一致する
        let mut reread = read_file(&expected.bytes);
        reread.set_text_encoding(encoding);
        let second = with_cx(|cx| apply(&reread, &again, b"seed-2", cx))
            .0
            .unwrap();
        with_cx(|cx| live.apply(&again, b"seed-2", cx)).0.unwrap();
        assert_eq!(
            with_cx(|cx| live.save_spf(cx)).0.unwrap(),
            second.bytes,
            "{encoding:?}"
        );
        // 履歴を空にしても、常駐する状態は変えない
        assert!(live.can_undo());
        live.clear_history();
        assert!(!live.can_undo());
        assert_eq!(
            with_cx(|cx| live.save_spf(cx)).0.unwrap(),
            second.bytes,
            "{encoding:?}"
        );
    }
}

#[cfg(feature = "ids")]
#[test]
fn live_ids_lookup_matches_file_ids_lookup_before_after_edit_and_undo() {
    let express_src = "SCHEMA IFC4;\n\
        TYPE IfcLabel = STRING; END_TYPE;\n\
        TYPE IfcReal = REAL; END_TYPE;\n\
        TYPE IfcLengthMeasure = REAL; END_TYPE;\n\
        ENTITY IfcRoot ABSTRACT;\n\
          GlobalId : IfcLabel;\n\
          OwnerHistory : OPTIONAL IfcRoot;\n\
          Name : OPTIONAL IfcLabel;\n\
          Description : OPTIONAL IfcLabel;\n\
        END_ENTITY;\n\
        ENTITY IfcProject SUBTYPE OF (IfcRoot);\n\
          A, B, C, D, E : OPTIONAL IfcLabel;\n\
        END_ENTITY;\n\
        ENTITY IfcDoor SUBTYPE OF (IfcRoot);\n\
          F, G, H, Tag : OPTIONAL IfcLabel;\n\
          OverallHeight : OPTIONAL IfcLengthMeasure;\n\
          I, J, K, L : OPTIONAL IfcLabel;\n\
        END_ENTITY;\n\
        END_SCHEMA;\n";
    let ifc_src = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\n\
        FILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n\
        #1=IFCPROJECT('0000000000000000000001',#2,'Project',$,$,$,$,$,#10);\n\
        #2=IFCOWNERHISTORY($,$,$,.ADDED.,$,$,$,0);\n\
        #10=IFCUNITASSIGNMENT((#11));\n\
        #11=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n\
        #80=IFCDOOR('0000000000000000000080',#2,'Door-A',$,$,$,$,'D-1',2100.,$,.DOOR.,$,$);\n\
        #81=IFCDOOR('0000000000000000000081',#2,'Door-B',$,$,$,$,'D-2',2000.,$,.DOOR.,$,$);\n\
        ENDSEC;\nEND-ISO-10303-21;\n";

    let schema = with_cx(|cx| Express::read(express_src.as_bytes(), cx))
        .0
        .unwrap();
    let mut live = with_cx(|cx| IfcLive::open(ifc_src.as_bytes(), cx))
        .0
        .unwrap();

    let compare_lookup = |live: &IfcLive| {
        let saved = with_cx(|cx| live.save_spf(cx)).0.unwrap();
        let file = read_file(&saved);
        let file_building = lift_building(&saved);

        let mut live_budget = Budget::new(Limits::default());
        let mut live_diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let mut live_cx = Cx::new(&mut live_budget, &mut live_diag, &cancel);
        let live_lookup = live.ids_lookup(Some(&schema));
        let mut live_attrs = Vec::new();
        for i in 0..live.building().elements().len() {
            live_attrs.push(
                live_lookup
                    .attributes(live.building(), ElementRef(i as u32), &mut live_cx)
                    .unwrap(),
            );
        }

        let mut file_budget = Budget::new(Limits::default());
        let mut file_diag = Diagnostics::new();
        let mut file_cx = Cx::new(&mut file_budget, &mut file_diag, &cancel);
        let file_lookup = IdsLookup::new(&file, Some(&schema));
        let mut file_attrs = Vec::new();
        for i in 0..file_building.elements().len() {
            file_attrs.push(
                file_lookup
                    .attributes(&file_building, ElementRef(i as u32), &mut file_cx)
                    .unwrap(),
            );
        }

        assert_eq!(live_attrs, file_attrs);
        assert_eq!(live_budget.used(Kind::Work), file_budget.used(Kind::Work));
        for missing in [
            zumen_ids::Missing::Classification,
            zumen_ids::Missing::MaterialNames,
            zumen_ids::Missing::PropertyKinds,
        ] {
            assert_eq!(live_lookup.missing(missing), file_lookup.missing(missing));
        }
    };

    compare_lookup(&live);

    let edits = [
        Edit::Attribute {
            element: 80,
            attribute: RootAttribute::Name,
            value: Some("Door-A-Renamed".to_owned()),
        },
        Edit::Attribute {
            element: 80,
            attribute: RootAttribute::Description,
            value: Some("Entrance Door".to_owned()),
        },
        prop_edit(
            80,
            "Pset_DoorCommon",
            "FireRating",
            "IfcLabel",
            NewLiteral::Text("EI60".to_owned()),
        ),
    ];
    let _ = with_cx(|cx| live.apply(&edits, b"ids-seed", cx)).0.unwrap();
    compare_lookup(&live);

    assert!(with_cx(|cx| live.undo(cx)).0.unwrap());
    compare_lookup(&live);
}

#[test]
fn public_ifc_samples_open_threads_edit_undo_redo_parity() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let samples_dir = manifest_dir.join("../../samples/ifc");
    let mut paths = Vec::new();
    collect_ifc_samples(&samples_dir, &mut paths);
    assert!(!paths.is_empty(), "samples/ifc must contain sample files");

    for path in paths {
        let bytes = std::fs::read(&path).unwrap();
        let mut live_1 = with_cx(|cx| IfcLive::open_with_threads(&bytes, 1, cx))
            .0
            .unwrap();
        let live_4 = with_cx(|cx| IfcLive::open_with_threads(&bytes, 4, cx))
            .0
            .unwrap();

        assert_eq!(
            live_1.building(),
            live_4.building(),
            "1-thread vs 4-thread Building mismatch on {}",
            path.display()
        );
        let clean_1 = with_cx(|cx| live_1.save(cx)).0.unwrap();
        let clean_4 = with_cx(|cx| live_4.save(cx)).0.unwrap();
        assert_eq!(clean_1, bytes, "clean save mismatch on {}", path.display());
        assert_eq!(
            clean_4,
            bytes,
            "4-thread clean save mismatch on {}",
            path.display()
        );

        let target_inst = live_1
            .building()
            .elements()
            .iter()
            .enumerate()
            .find_map(|(idx, el)| {
                let eref = ElementRef(idx as u32);
                let cls = live_1.building().components.class.get(eref)?;
                if cls.name == "IfcMaterial" || cls.name == "IfcGridAxis" {
                    return None;
                }
                el.source().instance
            });
        let Some(inst) = target_inst else {
            continue;
        };
        assert!(live_1.element_by_instance(inst).is_some());

        let edits = [
            Edit::Attribute {
                element: inst,
                attribute: RootAttribute::Description,
                value: Some("LiveEdited".to_owned()),
            },
            prop_edit(
                inst,
                "Pset_ZumenLiveTest",
                "Checked",
                "IfcBoolean",
                NewLiteral::Boolean(true),
            ),
        ];

        let base_file = read_file(&bytes);
        let seq = with_cx(|cx| apply(&base_file, &edits, b"sample-seed", cx))
            .0
            .unwrap();
        let changed = with_cx(|cx| live_1.apply(&edits, b"sample-seed", cx))
            .0
            .unwrap();
        assert_eq!(
            changed,
            seq.changed,
            "changed mismatch on {}",
            path.display()
        );

        let saved_spf = with_cx(|cx| live_1.save_spf(cx)).0.unwrap();
        assert_eq!(saved_spf, seq.bytes, "SPF mismatch on {}", path.display());
        assert_eq!(
            live_1.building(),
            &lift_building(&seq.bytes),
            "Building mismatch after edit on {}",
            path.display()
        );

        assert!(with_cx(|cx| live_1.undo(cx)).0.unwrap());
        assert!(live_1.is_clean());
        assert_eq!(
            with_cx(|cx| live_1.save(cx)).0.unwrap(),
            bytes,
            "undo save mismatch on {}",
            path.display()
        );
        assert_eq!(
            live_1.building(),
            live_4.building(),
            "undo Building mismatch on {}",
            path.display()
        );

        assert!(with_cx(|cx| live_1.redo(cx)).0.unwrap());
        assert_eq!(
            with_cx(|cx| live_1.save_spf(cx)).0.unwrap(),
            seq.bytes,
            "redo SPF mismatch on {}",
            path.display()
        );
    }
}

#[test]
fn refused_edits_and_cx_budget_or_cancel_leave_live_untouched() {
    let src = rich_sample_ifc();
    let bytes = src.as_bytes();
    let file = read_file(bytes);
    let mut live = with_cx(|cx| IfcLive::open(bytes, cx)).0.unwrap();
    let rev_before = live.revision();
    let building_before = live.building().clone();

    // 1. 妥当な変更と不当な変更が混ざったバッチは全体を拒否し、診断コードも一致する
    let bad_batch = [
        prop_edit(
            32,
            "Pset_DoorCommon",
            "FireRating",
            "IfcLabel",
            NewLiteral::Text("EI90".to_owned()),
        ),
        prop_edit(
            999_999,
            "Pset_WallCommon",
            "FireRating",
            "IfcLabel",
            NewLiteral::Text("X".to_owned()),
        ),
    ];
    let (seq_res, seq_diag) = with_cx(|cx| apply(&file, &bad_batch, b"s", cx));
    let (live_res, live_diag) = with_cx(|cx| live.apply(&bad_batch, b"s", cx));
    assert_eq!(seq_res.unwrap_err(), Error::Invalid);
    assert_eq!(live_res.unwrap_err(), Error::Invalid);
    let seq_codes: Vec<Code> = seq_diag.iter().map(|d| d.code()).collect();
    let live_codes: Vec<Code> = live_diag.iter().map(|d| d.code()).collect();
    assert_eq!(live_codes, seq_codes);
    assert_eq!(live.revision(), rev_before);
    assert_eq!(live.building(), &building_before);
    assert!(live.is_clean());

    // 2. 有限の Work 予算超過で止まっても状態は 1 ビットも変わらない
    let valid_batch = [
        prop_edit(
            30,
            "Pset_WallCommon",
            "FireRating",
            "IfcLabel",
            NewLiteral::Text("EI180".to_owned()),
        ),
        prop_edit(
            33,
            "Pset_SlabCommon",
            "Thickness",
            "IfcPositiveLengthMeasure",
            NewLiteral::Real(240.0),
        ),
    ];
    for max_work in [0u64, 1, 2, 4] {
        let mut budget = Budget::new(Limits::default().with(Kind::Work, Limit::Finite(max_work)));
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let res = live.apply(
            &valid_batch,
            b"w",
            &mut Cx::new(&mut budget, &mut diag, &cancel),
        );
        assert!(matches!(res, Err(Error::Stopped(Stop::Exceeded(_)))));
        assert_eq!(live.revision(), rev_before);
        assert_eq!(live.building(), &building_before);
        assert!(live.is_clean());
    }

    // 3. CancelToken による中断でも状態は変わらない
    {
        let mut budget = Budget::new(Limits::default());
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        cancel.cancel();
        let res = live.apply(
            &valid_batch,
            b"c",
            &mut Cx::new(&mut budget, &mut diag, &cancel),
        );
        assert_eq!(res, Err(Error::Stopped(Stop::Cancelled)));
        assert_eq!(live.revision(), rev_before);
        assert_eq!(live.building(), &building_before);
    }

    // 4. 正常適用後の undo でも、Work 予算 0 なら取り消されず現在の状態を保つ
    let _ = with_cx(|cx| live.apply(&valid_batch, b"ok", cx)).0.unwrap();
    let rev_after = live.revision();
    let building_after = live.building().clone();
    {
        let mut budget = Budget::new(Limits::default().with(Kind::Work, Limit::Finite(0)));
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let res = live.undo(&mut Cx::new(&mut budget, &mut diag, &cancel));
        assert!(matches!(res, Err(Error::Stopped(Stop::Exceeded(_)))));
        assert_eq!(live.revision(), rev_after);
        assert_eq!(live.building(), &building_after);
    }
    assert!(with_cx(|cx| live.undo(cx)).0.unwrap());
    assert_eq!(live.building(), &building_before);
    assert_eq!(with_cx(|cx| live.save_spf(cx)).0.unwrap(), bytes);
}

/// 階・壁・開口・扉・扉の型・室と、空間の包含・相対配置・開口（穴と充填）・型・プロパティの要素参照を持つ IFC
#[cfg(test)]
fn dep_fixture() -> String {
    let lines = [
        format!("#1=IFCPROJECT('{}',#2,'Proj',$,$,$,$,$,#10);", gid(1)),
        "#2=IFCOWNERHISTORY($,$,$,.ADDED.,$,$,$,0);".to_owned(),
        "#10=IFCUNITASSIGNMENT((#11));".to_owned(),
        "#11=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);".to_owned(),
        format!(
            "#20=IFCBUILDINGSTOREY('{}',#2,'1F',$,$,$,$,$,.ELEMENT.,0.);",
            gid(20)
        ),
        format!(
            "#30=IFCWALL('{}',#2,'HostWall',$,$,#90,$,$,.STANDARD.);",
            gid(30)
        ),
        format!(
            "#31=IFCOPENINGELEMENT('{}',#2,'Void1',$,$,#91,$,$,.OPENING.);",
            gid(31)
        ),
        format!(
            "#32=IFCDOOR('{}',#2,'Door1',$,$,#92,$,$,2000.,900.,$,$,$);",
            gid(32)
        ),
        format!(
            "#34=IFCDOORTYPE('{}',#2,'DoorTypeA',$,$,$,$,$,$,.DOOR.,.SINGLE_SWING_LEFT.,.F.,$);",
            gid(34)
        ),
        format!(
            "#35=IFCSPACE('{}',#2,'Room101',$,$,$,$,$,.ELEMENT.,.INTERNAL.,$);",
            gid(35)
        ),
        "#80=IFCCARTESIANPOINT((0.,0.,0.));".to_owned(),
        "#81=IFCAXIS2PLACEMENT3D(#80,$,$);".to_owned(),
        "#90=IFCLOCALPLACEMENT($,#81);".to_owned(),
        "#91=IFCLOCALPLACEMENT(#90,#81);".to_owned(),
        "#92=IFCLOCALPLACEMENT(#91,#81);".to_owned(),
        format!(
            "#100=IFCRELCONTAINEDINSPATIALSTRUCTURE('{}',#2,$,$,(#30,#32,#35),#20);",
            gid(100)
        ),
        format!("#101=IFCRELVOIDSELEMENT('{}',#2,$,$,#30,#31);", gid(101)),
        format!("#102=IFCRELFILLSELEMENT('{}',#2,$,$,#31,#32);", gid(102)),
        format!("#103=IFCRELDEFINESBYTYPE('{}',#2,$,$,(#32),#34);", gid(103)),
        // #35 (Room101) のプロパティから #30 (HostWall) を要素参照し、後で #32 (Door1) に書き換えて undo/redo を検証する
        "#110=IFCPROPERTYSINGLEVALUE('BoundingRef',$,#30,$);".to_owned(),
        format!(
            "#111=IFCPROPERTYSET('{}',#2,'Pset_CustomLink',$,(#110));",
            gid(111)
        ),
        format!(
            "#112=IFCRELDEFINESBYPROPERTIES('{}',#2,$,$,(#35),#111);",
            gid(112)
        ),
    ];
    format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');\nFILE_NAME('dep.ifc','2026-01-01T00:00:00',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n{}\nENDSEC;\nEND-ISO-10303-21;\n",
        lines.join("\n")
    )
}

#[test]
fn dep_graph_tracks_spatial_type_opening_material_and_property_element_refs() {
    let spf = dep_fixture();
    let mut live = with_cx(|cx| IfcLive::open(spf.as_bytes(), cx)).0.unwrap();

    let storey = live.element_by_instance(20).unwrap();
    let wall = live.element_by_instance(30).unwrap();
    let opening = live.element_by_instance(31).unwrap();
    let door = live.element_by_instance(32).unwrap();
    let door_type = live.element_by_instance(34).unwrap();
    let space = live.element_by_instance(35).unwrap();

    // 1. 階 (#20) の変更 -> 壁 (#30)・開口 (#31, 壁との相対配置経由)・扉 (#32)・室 (#35) に波及する
    let from_storey = with_cx(|cx| live.affected_elements(&[storey], cx))
        .0
        .unwrap();
    assert!(from_storey.contains(&wall));
    assert!(from_storey.contains(&opening));
    assert!(from_storey.contains(&door));
    assert!(from_storey.contains(&space));

    // 2. 型 (#34) の変更 -> 扉 (#32) に波及する
    let from_type = with_cx(|cx| live.affected_elements(&[door_type], cx))
        .0
        .unwrap();
    assert_eq!(from_type, vec![door]);

    // 3. 開口 (#31) の変更 -> 穴をあける壁 (#30) と充填する扉 (#32)、および壁を参照する室 (#35) に波及する
    let from_opening = with_cx(|cx| live.affected_elements(&[opening], cx))
        .0
        .unwrap();
    assert!(from_opening.contains(&wall));
    assert!(from_opening.contains(&door));
    assert!(from_opening.contains(&space));

    // 4. 室 (#35) の BoundingRef プロパティをスカラ文字列に書き換えると、壁 (#30) -> 室 (#35) のプロパティ依存辺が外れ、undo/redo で戻る
    let edit_prop = [prop_edit(
        35,
        "Pset_CustomLink",
        "BoundingRef",
        "IfcLabel",
        NewLiteral::Text("NONE".to_owned()),
    )];
    let _ = with_cx(|cx| live.apply(&edit_prop, b"dep", cx)).0.unwrap();
    let from_door_type_after = with_cx(|cx| live.affected_elements(&[door_type], cx))
        .0
        .unwrap();
    assert_eq!(from_door_type_after, vec![door]);
    let space_srcs_after = live.dep_graph().sources_of(zumen_live::RowId(space.0));
    assert!(!space_srcs_after.contains(&zumen_live::RowId(wall.0)));

    assert!(with_cx(|cx| live.undo(cx)).0.unwrap());
    let space_srcs_undo = live.dep_graph().sources_of(zumen_live::RowId(space.0));
    assert!(space_srcs_undo.contains(&zumen_live::RowId(wall.0)));

    assert!(with_cx(|cx| live.redo(cx)).0.unwrap());
    let space_srcs_redo = live.dep_graph().sources_of(zumen_live::RowId(space.0));
    assert!(!space_srcs_redo.contains(&zumen_live::RowId(wall.0)));
}

/// 要素ごとの依存先（影響を受ける要素）を、インスタンスの番号で並べる
#[cfg(test)]
fn dependency_edges(live: &IfcLive) -> Vec<(Option<u64>, Vec<Option<u64>>)> {
    let instance = |element: ElementRef| {
        live.building()
            .elements()
            .get(element.0 as usize)
            .and_then(|found| found.source().instance)
    };
    (0..live.building().elements().len())
        .map(|index| {
            let element = ElementRef(index as u32);
            let affected = with_cx(|cx| live.affected_elements(&[element], cx))
                .0
                .unwrap();
            (
                instance(element),
                affected.into_iter().map(instance).collect(),
            )
        })
        .collect()
}

/// 階・壁・開口・扉・型・室のそれぞれに、プロパティを足す・名前を変える・説明をなくす変更を当て、室の
/// プロパティの要素参照を文字列に変える。1 つずつ当てたときと続けて当てたときの両方で、結果・診断・保存・保持モデルを
/// 逐次 `apply` と照らし、依存辺は、変更・取り消し・やり直しのたびに、保存したバイト列を開き直したものと一致する
/// （1・4 スレッド）
#[test]
fn dependencies_follow_every_edit_like_reopening() {
    let input = dep_fixture().into_bytes();
    let reopened = |live: &IfcLive| {
        let saved = with_cx(|cx| live.save_spf(cx)).0.unwrap();
        dependency_edges(&with_cx(|cx| IfcLive::open(&saved, cx)).0.unwrap())
    };
    let edits = |element: u64| {
        let mut edits = vec![
            prop_edit(
                element,
                "Pset_Note",
                "Note",
                "IfcLabel",
                NewLiteral::Text("note".to_owned()),
            ),
            Edit::Attribute {
                element,
                attribute: RootAttribute::Name,
                value: Some("renamed".to_owned()),
            },
            Edit::Attribute {
                element,
                attribute: RootAttribute::Description,
                value: None,
            },
        ];
        if element == 35 {
            edits.push(prop_edit(
                35,
                "Pset_CustomLink",
                "BoundingRef",
                "IfcLabel",
                NewLiteral::Text("NONE".to_owned()),
            ));
        }
        edits
    };
    let check = |live: &mut IfcLive, edit: Edit| {
        let before = dependency_edges(live);
        assert_eq!(before, reopened(live));
        let saved = with_cx(|cx| live.save_spf(cx)).0.unwrap();
        let file = read_file(&saved);
        let change = [edit];
        let expected = with_cx(|cx| apply(&file, &change, b"dep", cx));
        let actual = with_cx(|cx| live.apply(&change, b"dep", cx));
        assert_eq!(actual.1.into_vec(), expected.1.into_vec(), "{change:?}");
        let expected = expected.0.unwrap();
        assert_eq!(actual.0.unwrap(), expected.changed);
        assert_eq!(with_cx(|cx| live.save_spf(cx)).0.unwrap(), expected.bytes);
        assert_eq!(live.building(), &lift_building(&expected.bytes));
        let after = dependency_edges(live);
        assert_eq!(after, reopened(live), "{change:?}");
        assert!(with_cx(|cx| live.undo(cx)).0.unwrap());
        assert_eq!(dependency_edges(live), before);
        assert!(with_cx(|cx| live.redo(cx)).0.unwrap());
        assert_eq!(dependency_edges(live), after);
        before != after
    };
    let instances = [20, 30, 31, 32, 34, 35];
    for threads in [1, 4] {
        let open = || {
            with_cx(|cx| IfcLive::open_with_threads(&input, threads, cx))
                .0
                .unwrap()
        };
        let mut changed = Vec::new();
        for element in instances {
            for (index, edit) in edits(element).into_iter().enumerate() {
                if check(&mut open(), edit) {
                    changed.push((element, index));
                }
            }
        }
        // 依存辺を変えるのは、室のプロパティの要素参照を文字列に変えたときだけ
        assert_eq!(changed, [(35, 3)]);
        let mut live = open();
        for element in instances {
            for edit in edits(element) {
                check(&mut live, edit);
            }
        }
    }
}

/// CP932 エスケープ（`\X\80`〜`\X\9F` 手がかり付き + 手がかりなしの半角片仮名）と
/// プロパティ・数量・定義済みプロパティ・壊れた参照（非文字診断用）を含む IFC4 サンプル
#[cfg(test)]
fn cp932_and_diagnostics_fixture() -> String {
    // 「壁」= 0x95 0xC7、「試験」= 0x8E 0x8E 0x8C 0xB1、「説明」= 0x90 0xE0 0x96 0xBE
    // 「枠」= 0x98 0x67、「数量」= 0x90 0x94 0x97 0xCA、「ｱｲ」= 0xB1 0xB2（手がかりなし）
    let wall_sjis = r"\X\95\X\C7";
    let test_sjis = r"\X\8E\X\8E\X\8C\X\B1";
    let desc_sjis = r"\X\90\X\E0\X\96\X\BE";
    let lining_sjis = r"\X\98\X\67";
    let qty_sjis = r"\X\90\X\94\X\97\X\CA";
    let kana_no_hint = r"\X\B1\X\B2";
    let lines = [
        format!(
            "#1=IFCPROJECT('{}',#2,'{test_sjis}',$,$,$,$,$,#10);",
            gid(1)
        ),
        "#2=IFCOWNERHISTORY($,$,$,.ADDED.,$,$,$,0);".to_owned(),
        "#10=IFCUNITASSIGNMENT((#11,#12));".to_owned(),
        "#11=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);".to_owned(),
        "#12=IFCSIUNIT(*,.VOLUMEUNIT.,$,.CUBIC_METRE.);".to_owned(),
        format!(
            "#15=IFCBUILDING('{}',#2,'Bldg',$,$,$,$,$,.ELEMENT.,0.,$,$);",
            gid(15)
        ),
        format!(
            "#20=IFCBUILDINGSTOREY('{}',#2,'{wall_sjis}1F',$,$,$,$,$,.ELEMENT.,0.);",
            gid(20)
        ),
        format!("#21=IFCRELAGGREGATES('{}',#2,$,$,#15,(#20));", gid(21)),
        format!(
            "#25=IFCRELCONTAINEDINSPATIALSTRUCTURE('{}',#2,$,$,(#30,#31,#32),#20);",
            gid(25)
        ),
        // #30: 手がかりあり（壁 + 説明）
        format!(
            "#30=IFCWALL('{}',#2,'{wall_sjis}','{desc_sjis}',$,$,$,$,.STANDARD.);",
            gid(30)
        ),
        // #31: 手がかりなしの 8 ビット文字列（Auto で手がかりが消えると CP932 → ISO-8859-1 に反転する）
        format!(
            "#31=IFCWALL('{}',#2,'{kana_no_hint}',$,$,$,$,$,.STANDARD.);",
            gid(31)
        ),
        // #32: 扉 + 定義済みプロパティ（IfcDoorLiningProperties）
        format!(
            "#32=IFCDOOR('{}',#2,'Door-1',$,$,$,$,$,2100.,900.,$,$,$);",
            gid(32)
        ),
        format!(
            "#34=IFCWALLTYPE('{}',#2,'WT-1',$,$,$,$,$,$,.STANDARD.);",
            gid(34)
        ),
        // CP932 名のプロパティセット・プロパティ・値・説明
        format!(
            "#40=IFCPROPERTYSINGLEVALUE('{test_sjis}','{desc_sjis}',IFCLABEL('{wall_sjis}'),$);"
        ),
        format!(
            "#41=IFCPROPERTYSET('{}',#2,'{test_sjis}','{desc_sjis}',(#40));",
            gid(41)
        ),
        format!(
            "#42=IFCRELDEFINESBYPROPERTIES('{}',#2,$,$,(#30),#41);",
            gid(42)
        ),
        // CP932 名の数量セット・算定方法・数量・算式
        format!("#50=IFCQUANTITYVOLUME('{qty_sjis}',$,#12,3.5,'{qty_sjis}*2');"),
        format!(
            "#51=IFCELEMENTQUANTITY('{}',#2,'{qty_sjis}',$,'{desc_sjis}',(#50));",
            gid(51)
        ),
        format!(
            "#52=IFCRELDEFINESBYPROPERTIES('{}',#2,$,$,(#30),#51);",
            gid(52)
        ),
        // CP932 名の定義済みプロパティセット（IfcDoorLiningProperties）
        format!(
            "#60=IFCDOORLININGPROPERTIES('{}',#2,'{lining_sjis}',$,50.,100.,$,$,$,$,$,$,$,$,$,$,$);",
            gid(60)
        ),
        format!(
            "#61=IFCRELDEFINESBYPROPERTIES('{}',#2,$,$,(#32),#60);",
            gid(61)
        ),
        // 既存材料（CP932 名で Edit::Material 再利用も試せる）
        format!("#70=IFCMATERIAL('{wall_sjis}',$,$);"),
        format!(
            "#71=IFCRELASSOCIATESMATERIAL('{}',#2,$,$,(#30),#70);",
            gid(71)
        ),
        // 変換診断（非文字診断）を発生させる未使用実体
        "#900=IFCDOCUMENTREFERENCE($,$,'orphan',$,$);".to_owned(),
    ];
    format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');\nFILE_NAME('sjis.ifc','2026-01-01T00:00:00',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n{}\nENDSEC;\nEND-ISO-10303-21;\n",
        lines.join("\n")
    )
}

/// ただ 1 箇所（#30 の Name）だけに `\X\80`〜`\X\9F` 手がかりを持ち、
/// 別の要素（#31）に手がかりなしの 8 ビット文字列を持つ IFC4（Auto 手がかり消失の厳密検証用）
#[cfg(test)]
fn single_hint_fixture() -> String {
    let lines = [
        format!("#1=IFCPROJECT('{}',#2,'Proj',$,$,$,$,$,#10);", gid(1)),
        "#2=IFCOWNERHISTORY($,$,$,.ADDED.,$,$,$,0);".to_owned(),
        "#10=IFCUNITASSIGNMENT((#11));".to_owned(),
        "#11=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);".to_owned(),
        format!(
            "#15=IFCBUILDING('{}',#2,'Bldg',$,$,$,$,$,.ELEMENT.,0.,$,$);",
            gid(15)
        ),
        format!(
            "#20=IFCBUILDINGSTOREY('{}',#2,'1F',$,$,$,$,$,.ELEMENT.,0.);",
            gid(20)
        ),
        format!("#21=IFCRELAGGREGATES('{}',#2,$,$,#15,(#20));", gid(21)),
        format!(
            "#25=IFCRELCONTAINEDINSPATIALSTRUCTURE('{}',#2,$,$,(#30,#31),#20);",
            gid(25)
        ),
        // 唯一の手がかり: 「壁」(\X\95\X\C7)
        format!(
            "#30=IFCWALL('{}',#2,'\\X\\95\\X\\C7',$,$,$,$,$,.STANDARD.);",
            gid(30)
        ),
        // 手がかりなし: CP932 なら「ｱｲ」、ISO-8859-1 なら「±²」
        format!(
            "#31=IFCWALL('{}',#2,'\\X\\B1\\X\\B2',$,$,$,$,$,.STANDARD.);",
            gid(31)
        ),
        // 非文字の変換診断も併存させる
        "#900=IFCDOCUMENTREFERENCE($,$,'orphan',$,$);".to_owned(),
    ];
    format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('single-hint.ifc','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n{}\nENDSEC;\nEND-ISO-10303-21;\n",
        lines.join("\n")
    )
}

#[cfg(test)]
fn lift_with_encoding(
    spf: &[u8],
    encoding: TextEncoding,
    geometry: bool,
) -> (Building, Vec<zumen_base::Diagnostic>) {
    let mut file = read_file(spf);
    file.set_text_encoding(encoding);
    let (res, diag) = with_cx(|cx| {
        if geometry {
            file.lift_geometry(cx)
        } else {
            file.lift(cx)
        }
    });
    (res.unwrap(), diag.into_vec())
}

#[cfg(test)]
fn assert_live_matches_reread(
    live: &IfcLive,
    expected_spf: &[u8],
    encoding: TextEncoding,
    geometry: bool,
    context: &str,
) {
    let actual_spf = with_cx(|cx| live.save_spf(cx)).0.unwrap();
    assert_eq!(actual_spf, expected_spf, "{context}: save_spf mismatch");

    let (expected_building, expected_diag) = lift_with_encoding(expected_spf, encoding, geometry);
    assert_eq!(
        live.building(),
        &expected_building,
        "{context}: building mismatch"
    );

    let (report_res, live_diag) = with_cx(|cx| live.report_lift_diagnostics(cx));
    report_res.unwrap();
    assert_eq!(
        live_diag.into_vec(),
        expected_diag,
        "{context}: lift diagnostics mismatch"
    );

    let mut reread_file = read_file(expected_spf);
    reread_file.set_text_encoding(encoding);
    assert_eq!(
        live.reads_shift_jis(),
        IfcLive::file_reads_shift_jis(&reread_file),
        "{context}: reads_shift_jis mismatch"
    );
    assert_eq!(live.text_encoding(), encoding, "{context}: text_encoding");

    let reopened = with_cx(|cx| {
        IfcLive::open_with_geometry_and_encoding(expected_spf, geometry, encoding, 1, cx)
    })
    .0
    .unwrap();
    assert_eq!(
        dependency_edges(live),
        dependency_edges(&reopened),
        "{context}: dep graph mismatch"
    );
}

/// `TextEncoding`（`Auto`・`Iso8859_1`・`ShiftJis`）を `IfcLive` のオープン・再取得・再編集・
/// `set_text_encoding`・`Auto` 手がかり消失・`LiveIdsLookup`・`undo`/`redo`・保存（SPF / ifcZIP）まで
/// 1・4 スレッドおよび形状有無で従来経路と完全照合する
#[test]
fn text_encoding_open_reread_edit_hint_removal_ids_and_undo_redo_parity() {
    let rich_src = cp932_and_diagnostics_fixture();
    let rich_zip = zumen_zip::write(&[("model/sjis.ifc", rich_src.as_bytes())]).unwrap();

    // 1. 全文字コード × スレッド数 × 形状有無 × SPF/ifcZIP で CP932 の属性・プロパティ・数量・定義済みプロパティを編集
    for (label, input_bytes) in [("spf", rich_src.as_bytes()), ("zip", rich_zip.as_slice())] {
        for encoding in [
            TextEncoding::Auto,
            TextEncoding::Iso8859_1,
            TextEncoding::ShiftJis,
        ] {
            for threads in [1usize, 4] {
                for geometry in [false, true] {
                    let mut live = with_cx(|cx| {
                        IfcLive::open_with_geometry_and_encoding(
                            input_bytes,
                            geometry,
                            encoding,
                            threads,
                            cx,
                        )
                    })
                    .0
                    .unwrap();
                    let mut current_spf = rich_src.as_bytes().to_vec();
                    let ctx = format!("{label}/{encoding:?}/t{threads}/g{geometry}");
                    assert_live_matches_reread(&live, &current_spf, encoding, geometry, &ctx);

                    let edits = [
                        // 1) CP932 の Name を編集しつつ CP932 の Description を保つ
                        Edit::Attribute {
                            element: 30,
                            attribute: RootAttribute::Name,
                            value: Some("外壁-改".to_owned()),
                        },
                        // 2) CP932 のプロパティセット名・プロパティ名で既存値を更新
                        prop_edit(
                            30,
                            "試験",
                            "試験",
                            "IfcLabel",
                            NewLiteral::Text("更新値".to_owned()),
                        ),
                        // 3) IfcProject.Name を CP932 の 8 ビット範囲になりうる文字で更新
                        Edit::Attribute {
                            element: 1,
                            attribute: RootAttribute::Name,
                            value: Some("\u{008A}\u{0077}".to_owned()),
                        },
                        // 4) 数量セット・定義済みプロパティセットの改名（slice_text 経由で再読される）
                        Edit::Attribute {
                            element: 51,
                            attribute: RootAttribute::Name,
                            value: Some("数量改".to_owned()),
                        },
                        Edit::Attribute {
                            element: 60,
                            attribute: RootAttribute::Name,
                            value: Some("枠仕様改".to_owned()),
                        },
                    ];

                    let mut base_file = read_file(&current_spf);
                    base_file.set_text_encoding(encoding);
                    let expected = with_cx(|cx| apply(&base_file, &edits, b"enc-seed", cx))
                        .0
                        .unwrap();
                    let changed = with_cx(|cx| live.apply(&edits, b"enc-seed", cx)).0.unwrap();
                    assert_eq!(changed, expected.changed, "{ctx}");
                    current_spf = expected.bytes;
                    assert_live_matches_reread(
                        &live,
                        &current_spf,
                        encoding,
                        geometry,
                        &format!("{ctx}/after-edit"),
                    );

                    // undo -> 元と一致、redo -> 編集後と一致
                    assert!(with_cx(|cx| live.undo(cx)).0.unwrap());
                    assert!(live.is_clean());
                    assert_eq!(
                        with_cx(|cx| live.save(cx)).0.unwrap(),
                        input_bytes,
                        "{ctx}/undo-clean-save"
                    );
                    assert_live_matches_reread(
                        &live,
                        rich_src.as_bytes(),
                        encoding,
                        geometry,
                        &format!("{ctx}/after-undo"),
                    );

                    assert!(with_cx(|cx| live.redo(cx)).0.unwrap());
                    assert_live_matches_reread(
                        &live,
                        &current_spf,
                        encoding,
                        geometry,
                        &format!("{ctx}/after-redo"),
                    );
                }
            }
        }
    }

    // 2. Auto で唯一の手がかりを削除すると reads_shift_jis が true -> false へ切り替わり、
    //    別要素の半角片仮名と変換診断全体（ifc.text.repaired 消失含む）が再読と一致し、undo/redo でも戻る
    let hint_src = single_hint_fixture();
    for geometry in [false, true] {
        for encoding in [
            TextEncoding::Auto,
            TextEncoding::Iso8859_1,
            TextEncoding::ShiftJis,
        ] {
            let mut live = with_cx(|cx| {
                IfcLive::open_with_geometry_and_encoding(
                    hint_src.as_bytes(),
                    geometry,
                    encoding,
                    1,
                    cx,
                )
            })
            .0
            .unwrap();
            let before_shift_jis = live.reads_shift_jis();
            assert_eq!(before_shift_jis, encoding != TextEncoding::Iso8859_1);

            let remove_hint = [Edit::Attribute {
                element: 30,
                attribute: RootAttribute::Name,
                value: Some("PlainWall".to_owned()),
            }];
            let mut base_file = read_file(hint_src.as_bytes());
            base_file.set_text_encoding(encoding);
            let expected = with_cx(|cx| apply(&base_file, &remove_hint, b"hint", cx))
                .0
                .unwrap();
            let changed = with_cx(|cx| live.apply(&remove_hint, b"hint", cx))
                .0
                .unwrap();
            assert_eq!(changed, expected.changed);
            assert_eq!(
                live.reads_shift_jis(),
                encoding == TextEncoding::ShiftJis,
                "{encoding:?}/g{geometry}"
            );
            let w31 = live.element_by_instance(31).unwrap();
            let w31_name = live
                .building()
                .components
                .identity
                .get(w31)
                .and_then(|id| id.name.as_deref());
            if encoding == TextEncoding::ShiftJis {
                assert_eq!(w31_name, Some("ｱｲ"));
            } else {
                assert_eq!(w31_name, Some("±²"));
            }
            assert_live_matches_reread(
                &live,
                &expected.bytes,
                encoding,
                geometry,
                &format!("single-hint/{encoding:?}/g{geometry}/after"),
            );

            // undo で手がかりと reads_shift_jis と ifc.text.repaired が完全復元される
            assert!(with_cx(|cx| live.undo(cx)).0.unwrap());
            assert_eq!(live.reads_shift_jis(), before_shift_jis);
            assert_live_matches_reread(
                &live,
                hint_src.as_bytes(),
                encoding,
                geometry,
                &format!("single-hint/{encoding:?}/g{geometry}/undo"),
            );

            // redo で再び反転する
            assert!(with_cx(|cx| live.redo(cx)).0.unwrap());
            assert_eq!(live.reads_shift_jis(), encoding == TextEncoding::ShiftJis);
            assert_live_matches_reread(
                &live,
                &expected.bytes,
                encoding,
                geometry,
                &format!("single-hint/{encoding:?}/g{geometry}/redo"),
            );
        }
    }

    // 3. set_text_encoding の切り替えが建物モデル・変換診断・clean zip 保存を正しく追従する
    let mut live =
        with_cx(|cx| IfcLive::open_with_text_encoding(&rich_zip, TextEncoding::Auto, 1, cx))
            .0
            .unwrap();
    for encoding in [
        TextEncoding::Iso8859_1,
        TextEncoding::ShiftJis,
        TextEncoding::Auto,
    ] {
        with_cx(|cx| live.set_text_encoding(encoding, cx))
            .0
            .unwrap();
        assert!(live.is_clean());
        assert_eq!(with_cx(|cx| live.save(cx)).0.unwrap(), rich_zip);
        assert_live_matches_reread(
            &live,
            rich_src.as_bytes(),
            encoding,
            false,
            &format!("switch/{encoding:?}"),
        );
    }

    // 4. LiveIdsLookup も TextEncoding に従って属性を返す
    #[cfg(feature = "ids")]
    {
        let express_src = "SCHEMA IFC4;\n\
            TYPE IfcLabel = STRING; END_TYPE;\n\
            ENTITY IfcRoot ABSTRACT;\n\
              GlobalId : IfcLabel;\n\
              OwnerHistory : OPTIONAL IfcRoot;\n\
              Name : OPTIONAL IfcLabel;\n\
              Description : OPTIONAL IfcLabel;\n\
            END_ENTITY;\n\
            ENTITY IfcWall SUBTYPE OF (IfcRoot);\n\
              A, B, C, D, E : OPTIONAL IfcLabel;\n\
            END_ENTITY;\n\
            END_SCHEMA;\n";
        let schema = with_cx(|cx| Express::read(express_src.as_bytes(), cx))
            .0
            .unwrap();
        for encoding in [
            TextEncoding::Auto,
            TextEncoding::Iso8859_1,
            TextEncoding::ShiftJis,
        ] {
            let mut live = with_cx(|cx| {
                IfcLive::open_with_text_encoding(rich_src.as_bytes(), encoding, 1, cx)
            })
            .0
            .unwrap();
            let check_ids = |live: &IfcLive| {
                let saved = with_cx(|cx| live.save_spf(cx)).0.unwrap();
                let mut file = read_file(&saved);
                file.set_text_encoding(encoding);
                let file_building = with_cx(|cx| file.lift(cx)).0.unwrap();
                let live_lookup = live.ids_lookup(Some(&schema));
                let file_lookup = IdsLookup::new(&file, Some(&schema));
                for idx in 0..live.building().elements().len() {
                    let eref = ElementRef(idx as u32);
                    let a = with_cx(|cx| live_lookup.attributes(live.building(), eref, cx))
                        .0
                        .unwrap();
                    let b = with_cx(|cx| file_lookup.attributes(&file_building, eref, cx))
                        .0
                        .unwrap();
                    assert_eq!(a, b, "LiveIdsLookup mismatch for {encoding:?} elem {idx}");
                }
            };
            check_ids(&live);
            with_cx(|cx| {
                live.apply(
                    &[Edit::Attribute {
                        element: 30,
                        attribute: RootAttribute::Name,
                        value: Some("壁改".to_owned()),
                    }],
                    b"ids-enc",
                    cx,
                )
            })
            .0
            .unwrap();
            check_ids(&live);
            assert!(with_cx(|cx| live.undo(cx)).0.unwrap());
            check_ids(&live);
        }
    }
}

/// 構造変更（階・要素追加・削除・包含変更）・参照変更・材料変更・型変更（`IfcWallType` 等）・
/// 属性/プロパティ変更を組み合わせた複合編集で、全文字コード × 1/4 スレッド × 形状有無において
/// 保持モデル・変換診断全体・依存辺・保存バイト列が従来経路と一致することを検証する
#[test]
fn compound_edits_structural_material_type_and_diagnostics_parity() {
    let base_src = cp932_and_diagnostics_fixture();
    let initial_spf = base_src.as_bytes().to_vec();

    let step1_structural = vec![
        // 新しい階（2F）を追加
        Edit::Space(NewSpace {
            kind: SpaceKind::Storey,
            name: Some("2階".to_owned()),
            parent: Target::Instance(15),
            placement: None,
            elevation: Some(3200.0),
            global_id: None,
        }),
        // 新しい壁タイプ（IfcWallType）を追加
        Edit::ElementType(NewType {
            class: "IfcWallType".to_owned(),
            predefined: Some("SHEAR".to_owned()),
            element_type: Some("RC200".to_owned()),
            name: Some("耐力壁タイプ".to_owned()),
            global_id: None,
        }),
        // 2階に新しい壁を追加
        Edit::Element(NewElement {
            class: "IfcWall".to_owned(),
            predefined: Some("STANDARD".to_owned()),
            name: Some("2階外壁".to_owned()),
            container: Some(Target::Added(0)),
            placement: Some(NewPlacement {
                relative_to: Some(Target::Added(0)),
                local: zumen_building::Transform::translation(0.0, 0.0, 0.0),
            }),
            global_id: None,
        }),
        // 追加した壁に新しい型と材料を割り当て
        Edit::Type {
            element: Target::Added(2),
            type_of: Some(Target::Added(1)),
        },
        Edit::Material {
            element: Target::Added(2),
            material: NewMaterial::Single("壁".to_owned()),
        },
        // 既存壁 #31 の型を既存 #34 に設定し、材料も割り当て
        Edit::Type {
            element: Target::Instance(31),
            type_of: Some(Target::Instance(34)),
        },
        Edit::Material {
            element: Target::Instance(31),
            material: NewMaterial::Single("Concrete-New".to_owned()),
        },
    ];

    let step2_props_and_attrs = vec![
        Edit::Attribute {
            element: 30,
            attribute: RootAttribute::Description,
            value: Some("複合編集後の説明".to_owned()),
        },
        prop_edit(
            30,
            "試験",
            "試験",
            "IfcLabel",
            NewLiteral::Text("複合更新".to_owned()),
        ),
        prop_edit(
            34,
            "Pset_WallTypeCommon",
            "Reference",
            "IfcIdentifier",
            NewLiteral::Text("WT-01".to_owned()),
        ),
        Edit::Attribute {
            element: 60,
            attribute: RootAttribute::Name,
            value: Some("建具枠".to_owned()),
        },
    ];

    let step3_recontain_retype_remove = vec![
        // 既存壁 #30 の型を解除し材料を変更
        Edit::Type {
            element: Target::Instance(31),
            type_of: None,
        },
        Edit::Material {
            element: Target::Instance(30),
            material: NewMaterial::Single("Steel".to_owned()),
        },
        // 既存扉 #32 を削除
        Edit::Remove {
            element: Target::Instance(32),
        },
    ];

    for encoding in [
        TextEncoding::Auto,
        TextEncoding::Iso8859_1,
        TextEncoding::ShiftJis,
    ] {
        for threads in [1usize, 4] {
            for geometry in [false, true] {
                let mut live = with_cx(|cx| {
                    IfcLive::open_with_geometry_and_encoding(
                        &initial_spf,
                        geometry,
                        encoding,
                        threads,
                        cx,
                    )
                })
                .0
                .unwrap();

                let mut history_spfs = vec![initial_spf.clone()];
                let steps: [(&str, &[Edit], &[u8]); 3] = [
                    ("step1-structural", &step1_structural, b"cmp-1"),
                    ("step2-prop-attr", &step2_props_and_attrs, b"cmp-2"),
                    (
                        "step3-retype-remove",
                        &step3_recontain_retype_remove,
                        b"cmp-3",
                    ),
                ];

                for (step_name, edits, seed) in steps {
                    let prev_spf = history_spfs.last().unwrap();
                    let mut file = read_file(prev_spf);
                    file.set_text_encoding(encoding);
                    let expected = with_cx(|cx| apply(&file, edits, seed, cx)).0.unwrap();
                    let changed = with_cx(|cx| live.apply(edits, seed, cx)).0.unwrap();
                    assert_eq!(
                        changed, expected.changed,
                        "{encoding:?}/t{threads}/g{geometry}/{step_name}"
                    );
                    assert_live_matches_reread(
                        &live,
                        &expected.bytes,
                        encoding,
                        geometry,
                        &format!("{encoding:?}/t{threads}/g{geometry}/{step_name}"),
                    );
                    history_spfs.push(expected.bytes);
                }

                // 全段 undo
                for step_idx in (0..steps.len()).rev() {
                    assert!(with_cx(|cx| live.undo(cx)).0.unwrap());
                    assert_live_matches_reread(
                        &live,
                        &history_spfs[step_idx],
                        encoding,
                        geometry,
                        &format!("{encoding:?}/t{threads}/g{geometry}/undo-{step_idx}"),
                    );
                }
                assert!(live.is_clean());
                assert!(!with_cx(|cx| live.undo(cx)).0.unwrap());

                // 全段 redo
                for (step_idx, expected_spf) in history_spfs
                    .iter()
                    .enumerate()
                    .take(steps.len() + 1)
                    .skip(1)
                {
                    assert!(with_cx(|cx| live.redo(cx)).0.unwrap());
                    assert_live_matches_reread(
                        &live,
                        expected_spf,
                        encoding,
                        geometry,
                        &format!("{encoding:?}/t{threads}/g{geometry}/redo-{step_idx}"),
                    );
                }
                assert!(!with_cx(|cx| live.redo(cx)).0.unwrap());
            }
        }
    }
}

/// 文字コード切替・手がかり消失再構築・構造複合編集・診断報告における予算超過・中断の原子性を検証する
#[test]
fn budget_and_cancel_atomicity_for_encoding_diagnostics_and_compound_edits() {
    let hint_src = single_hint_fixture();
    let mut live = with_cx(|cx| {
        IfcLive::open_with_text_encoding(hint_src.as_bytes(), TextEncoding::Auto, 1, cx)
    })
    .0
    .unwrap();
    let before_spf = with_cx(|cx| live.save_spf(cx)).0.unwrap();
    let before_building = live.building().clone();
    let before_state = live.state_id();

    // 1. report_lift_diagnostics が予算不足・中断で止まったとき、途中まで診断を報告しない
    for limits in [
        Limits::default().with(Kind::Work, Limit::Finite(0)),
        Limits::default().with(Kind::DecodedBytes, Limit::Finite(0)),
    ] {
        let mut budget = Budget::new(limits);
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let res = live.report_lift_diagnostics(&mut Cx::new(&mut budget, &mut diag, &cancel));
        assert!(matches!(res, Err(Error::Stopped(Stop::Exceeded(_)))));
        assert!(
            diag.iter()
                .all(|d| d.code() != zumen_base::codes::IFC_TEXT_REPAIRED),
            "予算停止時に変換診断が途中まで報告された"
        );
    }
    {
        let mut budget = Budget::new(Limits::default());
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        cancel.cancel();
        let res = live.report_lift_diagnostics(&mut Cx::new(&mut budget, &mut diag, &cancel));
        assert_eq!(res, Err(Error::Stopped(Stop::Cancelled)));
        assert!(
            diag.iter()
                .all(|d| d.code() != zumen_base::codes::IFC_TEXT_REPAIRED)
        );
    }

    // 2. set_text_encoding が予算超過・中断で止まっても状態は一切変わらない
    for (limits, do_cancel) in [
        (Limits::default().with(Kind::Work, Limit::Finite(1)), false),
        (
            Limits::default().with(Kind::DecodedBytes, Limit::Finite(16)),
            false,
        ),
        (Limits::default(), true),
    ] {
        let mut budget = Budget::new(limits);
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        if do_cancel {
            cancel.cancel();
        }
        let res = live.set_text_encoding(
            TextEncoding::Iso8859_1,
            &mut Cx::new(&mut budget, &mut diag, &cancel),
        );
        assert!(matches!(res, Err(Error::Stopped(_))));
        assert_eq!(live.text_encoding(), TextEncoding::Auto);
        assert!(live.reads_shift_jis());
        assert_eq!(live.state_id(), before_state);
        assert_eq!(live.building(), &before_building);
        assert_eq!(with_cx(|cx| live.save_spf(cx)).0.unwrap(), before_spf);
    }

    // 3. 手がかり消失を伴う編集と構造変更が予算超過・中断で止まっても状態は一切変わらない
    let rebuild_edits = [
        Edit::Attribute {
            element: 30,
            attribute: RootAttribute::Name,
            value: Some("PlainWall".to_owned()),
        },
        Edit::Material {
            element: Target::Instance(30),
            material: NewMaterial::Single("Steel".to_owned()),
        },
    ];
    for (limits, do_cancel) in [
        (Limits::default().with(Kind::Work, Limit::Finite(10)), false),
        (
            Limits::default().with(Kind::DecodedBytes, Limit::Finite(64)),
            false,
        ),
        (
            Limits::default().with(Kind::Records, Limit::Finite(2)),
            false,
        ),
        (Limits::default(), true),
    ] {
        let mut budget = Budget::new(limits);
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        if do_cancel {
            cancel.cancel();
        }
        let res = live.apply(
            &rebuild_edits,
            b"stop-seed",
            &mut Cx::new(&mut budget, &mut diag, &cancel),
        );
        assert!(matches!(res, Err(Error::Stopped(_))));
        assert!(live.reads_shift_jis());
        assert_eq!(live.state_id(), before_state);
        assert_eq!(live.building(), &before_building);
        assert_eq!(with_cx(|cx| live.save_spf(cx)).0.unwrap(), before_spf);
    }

    // 4. 正常に手がかり消失＋材料変更を適用したあと、undo/redo の予算 0 停止でも状態不変
    with_cx(|cx| live.apply(&rebuild_edits, b"ok-seed", cx))
        .0
        .unwrap();
    let after_state = live.state_id();
    let after_building = live.building().clone();
    {
        let mut budget = Budget::new(Limits::default().with(Kind::Work, Limit::Finite(0)));
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let res = live.undo(&mut Cx::new(&mut budget, &mut diag, &cancel));
        assert!(matches!(res, Err(Error::Stopped(Stop::Exceeded(_)))));
        assert_eq!(live.state_id(), after_state);
        assert_eq!(live.building(), &after_building);
    }
    assert!(with_cx(|cx| live.undo(cx)).0.unwrap());
    assert_eq!(live.state_id(), before_state);
    assert!(live.reads_shift_jis());
    {
        let mut budget = Budget::new(Limits::default().with(Kind::Work, Limit::Finite(0)));
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let res = live.redo(&mut Cx::new(&mut budget, &mut diag, &cancel));
        assert!(matches!(res, Err(Error::Stopped(Stop::Exceeded(_)))));
        assert_eq!(live.state_id(), before_state);
        assert!(live.reads_shift_jis());
    }
    assert!(with_cx(|cx| live.redo(cx)).0.unwrap());
    assert_eq!(live.state_id(), after_state);
    assert!(!live.reads_shift_jis());
}

/// ネイティブ 1・4 スレッドと WASI（`wasm32-wasip1`）で、`IfcLive` の全 3 文字コード・手がかり消失・
/// 構造/材料/型複合編集・`undo`/`redo`・全変換診断の一致をバイト列比較する契約テスト。
/// 環境変数 `ZUMEN_IFC_LIVE_OUT` を指定すると比較用記録 `live-contract.txt` を出力する。
#[test]
fn wasi_live_encoding_and_compound_edits_contract() {
    use std::fmt::Write as _;

    let run_contract = |threads: usize| -> String {
        let mut out = String::new();
        let rich = cp932_and_diagnostics_fixture();
        let single = single_hint_fixture();
        for encoding in [
            TextEncoding::Auto,
            TextEncoding::Iso8859_1,
            TextEncoding::ShiftJis,
        ] {
            let mut live = with_cx(|cx| {
                IfcLive::open_with_text_encoding(rich.as_bytes(), encoding, threads, cx)
            })
            .0
            .unwrap();
            let steps: [Vec<Edit>; 2] = [
                vec![
                    Edit::Attribute {
                        element: 30,
                        attribute: RootAttribute::Name,
                        value: Some("外壁改".to_owned()),
                    },
                    prop_edit(
                        30,
                        "試験",
                        "試験",
                        "IfcLabel",
                        NewLiteral::Text("値改".to_owned()),
                    ),
                ],
                vec![
                    Edit::ElementType(NewType {
                        class: "IfcWallType".to_owned(),
                        predefined: Some("SHEAR".to_owned()),
                        element_type: None,
                        name: Some("型A".to_owned()),
                        global_id: None,
                    }),
                    Edit::Type {
                        element: Target::Instance(30),
                        type_of: Some(Target::Added(0)),
                    },
                    Edit::Material {
                        element: Target::Instance(30),
                        material: NewMaterial::Single("Steel".to_owned()),
                    },
                ],
            ];
            let record_state = |out: &mut String, tag: &str, live: &IfcLive| {
                let spf = with_cx(|cx| live.save_spf(cx)).0.unwrap();
                let (res, diag) = with_cx(|cx| live.report_lift_diagnostics(cx));
                res.unwrap();
                let hashes = element_hashes(live.building());
                let _ = writeln!(
                    out,
                    "[{encoding:?}/{tag}] sjis={} spf_len={} spf_hash={:?} elem_hashes={hashes:?} diag={:?}",
                    live.reads_shift_jis(),
                    spf.len(),
                    Hash::document(&spf),
                    diag.into_vec(),
                );
            };
            record_state(&mut out, "init", &live);
            for (idx, edits) in steps.iter().enumerate() {
                with_cx(|cx| live.apply(edits, b"wasi-seed", cx)).0.unwrap();
                record_state(&mut out, &format!("apply-{idx}"), &live);
            }
            assert!(with_cx(|cx| live.undo(cx)).0.unwrap());
            record_state(&mut out, "undo-1", &live);
            assert!(with_cx(|cx| live.undo(cx)).0.unwrap());
            record_state(&mut out, "undo-2", &live);
            assert!(with_cx(|cx| live.redo(cx)).0.unwrap());
            record_state(&mut out, "redo-1", &live);

            // Auto 手がかり消失も契約記録に含める
            let mut hint_live = with_cx(|cx| {
                IfcLive::open_with_text_encoding(single.as_bytes(), encoding, threads, cx)
            })
            .0
            .unwrap();
            with_cx(|cx| {
                hint_live.apply(
                    &[Edit::Attribute {
                        element: 30,
                        attribute: RootAttribute::Name,
                        value: Some("NoHint".to_owned()),
                    }],
                    b"wasi-hint",
                    cx,
                )
            })
            .0
            .unwrap();
            record_state(&mut out, "hint-removed", &hint_live);
        }
        out
    };

    let t1 = run_contract(1);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let t4 = run_contract(4);
        assert_eq!(t1, t4, "1-thread vs 4-thread IfcLive contract mismatch");
    }
    #[allow(
        clippy::disallowed_methods,
        reason = "WASI とネイティブの契約比較テスト出力先を受け取る"
    )]
    if let Ok(dir) = std::env::var("ZUMEN_IFC_LIVE_OUT") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(Path::new(&dir).join("live-contract.txt"), t1.as_bytes()).unwrap();
    }
}
