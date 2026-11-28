//! 書き込み対応の建物形式プラグインと、読み取り専用の図面形式プラグインを登録し、
//! `building_apply`・`convert_estimate`・`convert`・後方互換・予算と中断の原子性・テストキットを確かめる（#946）。
//! 登録はプロセスで 1 度だけなので、ほかのプラグインテストと別の実行ファイルにする。

#![cfg(all(feature = "drawing", feature = "bim"))]

use std::collections::{BTreeMap, BTreeSet};

use zumen_abi1::{BuildingChanges, Plugin, Session, Status, messages};
use zumen_base::{
    Budget, ByteRange, CancelToken, Cx, Diagnostic, Diagnostics, Kind, Ref, codes as base_codes,
};
use zumen_building::{Building, Class, Document, Hash as BuildingHash, Header, Id, Identity};
use zumen_drawing::{
    Axes, Drawing2D, Element, Inherit, Layer, LayerId, ModelPoint, ModelSpace, Shape, SpaceId,
    Style, Unit,
};
use zumen_json::Value;
use zumen_sdk::conversion::{self, ConversionFidelity, Report};
use zumen_sdk::{
    Apply, Codec, Error, FileModel, Lift, Lower, Lowered, RecordInfo, Registration, Rights,
    Signature, testkit,
};

const RO_HEADER: &[u8] = b"ZUMEN-RO-LINES 1";
const ROOMS_HEADER: &[u8] = b"ZUMEN-ROOMS-W 1";

static PLUGINS: &[Plugin] = &[
    // 読み取り専用プラグイン（書き戻しフック未登録）の後方互換確認用
    Plugin::of::<ReadOnlyLines>(Registration::of::<ReadOnlyLines>(
        Rights::Public,
        "zumen_ro_lines",
        false,
        1,
    )),
    // 書き戻し（building_apply・Lower/convert/convert_estimate）対応の建物形式プラグイン
    Plugin::building::<Rooms>(Registration::of::<Rooms>(
        Rights::Public,
        "zumen_rooms_w",
        false,
        1,
    ))
    .with_building_apply::<Rooms>()
    .with_building_lower::<Rooms>(),
];

// ── 読み取り専用の図面プラグイン ─────────────────────────────────────────

struct ReadOnlyLines;

struct ReadOnlyLinesFile {
    count: usize,
}

impl Codec for ReadOnlyLines {
    type File = ReadOnlyLinesFile;
    const FORMAT: &'static str = "zumen_ro_lines";
    const SIGNATURES: &'static [Signature] = &[Signature::Lines {
        lines: &[RO_HEADER],
    }];

    fn read(src: &[u8], cx: &mut Cx) -> Result<ReadOnlyLinesFile, Error> {
        cx.check(Kind::InputBytes, src.len() as u64)?;
        let text = core::str::from_utf8(src).map_err(|_| Error::Invalid)?;
        let count = text
            .lines()
            .skip(1)
            .filter(|line| !line.trim().is_empty())
            .count();
        Ok(ReadOnlyLinesFile { count })
    }

    fn write(_: &ReadOnlyLinesFile, _: &mut Vec<u8>, _: &mut Cx) -> Result<(), Error> {
        Err(Error::Unsupported)
    }
}

impl FileModel for ReadOnlyLinesFile {
    fn record_count(&self) -> usize {
        self.count
    }

    fn record(&self, index: usize) -> Option<RecordInfo<'_>> {
        (index < self.count).then_some(RecordInfo {
            kind: b"LINE",
            bytes: None,
        })
    }
}

impl Lift<Drawing2D> for ReadOnlyLinesFile {
    fn lift(&self, cx: &mut Cx) -> Result<Drawing2D, Error> {
        cx.check(Kind::Elements, self.count as u64)?;
        let space = SpaceId(0);
        let elements = (0..self.count)
            .map(|i| Element {
                source: Ref::at_record(i as u64),
                layer: LayerId(0),
                style: Style {
                    color: Inherit::Layer,
                    line_type: Inherit::Layer,
                    line_type_scale: 1.0,
                    line_weight: Some(Inherit::Layer),
                    transparency: Inherit::Layer,
                },
                shape: Shape::Line {
                    start: ModelPoint {
                        space,
                        x: 0.0,
                        y: i as f64,
                    },
                    end: ModelPoint {
                        space,
                        x: 10.0,
                        y: i as f64,
                    },
                },
            })
            .collect::<Vec<_>>();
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

// ── 書き戻し対応の建物形式プラグイン ─────────────────────────────────────

struct Rooms;

#[derive(Clone, Debug, PartialEq, Eq)]
struct RoomsFile {
    src: Vec<u8>,
    rows: Vec<RoomRow>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum RoomRow {
    Raw {
        raw: ByteRange,
    },
    Room {
        name: String,
        body: Option<ByteRange>,
        raw: Option<ByteRange>,
    },
}

fn slice(src: &[u8], range: ByteRange) -> Option<&[u8]> {
    let start = usize::try_from(range.start).ok()?;
    let end = usize::try_from(range.end).ok()?;
    src.get(start..end)
}

impl Codec for Rooms {
    type File = RoomsFile;
    const FORMAT: &'static str = "zumen_rooms_w";
    const SIGNATURES: &'static [Signature] = &[Signature::Lines {
        lines: &[ROOMS_HEADER],
    }];

    fn read(src: &[u8], cx: &mut Cx) -> Result<RoomsFile, Error> {
        cx.check(Kind::InputBytes, src.len() as u64)?;
        cx.check(Kind::Work, 1)?;
        let mut raw_rows = Vec::new();
        let mut pos = 0_usize;
        while pos < src.len() {
            let start = pos;
            let rel = src
                .get(pos..)
                .and_then(|rest| rest.iter().position(|&b| b == b'\n'));
            let (body_end, raw_end) = match rel {
                Some(offset) => (pos + offset, pos + offset + 1),
                None => (src.len(), src.len()),
            };
            raw_rows.push((start, body_end, raw_end));
            pos = raw_end;
        }
        let Some(&(first_start, first_body_end, first_raw_end)) = raw_rows.first() else {
            return Err(Error::Invalid);
        };
        if src
            .get(first_start..first_body_end)
            .unwrap_or(&[])
            .trim_ascii()
            != ROOMS_HEADER
        {
            return Err(Error::Invalid);
        }
        cx.check(Kind::DecodedBytes, src.len() as u64)?;
        let mut rows = vec![RoomRow::Raw {
            raw: ByteRange {
                start: first_start as u64,
                end: first_raw_end as u64,
            },
        }];
        for &(start, body_end, raw_end) in raw_rows.iter().skip(1) {
            let body_bytes = src.get(start..body_end).unwrap_or(&[]);
            let raw_range = ByteRange {
                start: start as u64,
                end: raw_end as u64,
            };
            let trimmed = body_bytes.trim_ascii();
            if trimmed.is_empty() || trimmed.starts_with(b"#") {
                rows.push(RoomRow::Raw { raw: raw_range });
                continue;
            }
            cx.check(Kind::Records, 1)?;
            cx.check(Kind::Work, 1)?;
            let name = core::str::from_utf8(trimmed).map_err(|_| Error::Invalid)?;
            rows.push(RoomRow::Room {
                name: name.to_owned(),
                body: Some(ByteRange {
                    start: start as u64,
                    end: body_end as u64,
                }),
                raw: Some(raw_range),
            });
        }
        Ok(RoomsFile {
            src: src.to_vec(),
            rows,
        })
    }

    fn write(file: &RoomsFile, out: &mut Vec<u8>, cx: &mut Cx) -> Result<(), Error> {
        cx.check(Kind::Work, 1)?;
        let mut staged = Vec::new();
        for row in &file.rows {
            cx.check(Kind::Work, 1)?;
            match row {
                RoomRow::Raw { raw } | RoomRow::Room { raw: Some(raw), .. } => {
                    let bytes = slice(&file.src, *raw).ok_or(Error::Invalid)?;
                    cx.check(Kind::DecodedBytes, bytes.len() as u64)?;
                    staged.extend_from_slice(bytes);
                }
                RoomRow::Room {
                    name, raw: None, ..
                } => {
                    if !staged.is_empty() && !staged.ends_with(b"\n") {
                        cx.check(Kind::DecodedBytes, 1)?;
                        staged.push(b'\n');
                    }
                    let line = format!("{name}\n");
                    cx.check(Kind::DecodedBytes, line.len() as u64)?;
                    staged.extend_from_slice(line.as_bytes());
                }
            }
        }
        out.extend_from_slice(&staged);
        Ok(())
    }
}

impl FileModel for RoomsFile {
    fn record_count(&self) -> usize {
        self.rows
            .iter()
            .filter(|row| matches!(row, RoomRow::Room { .. }))
            .count()
    }

    fn record(&self, index: usize) -> Option<RecordInfo<'_>> {
        self.rows
            .iter()
            .filter_map(|row| match row {
                RoomRow::Room { body, .. } => Some(RecordInfo {
                    kind: b"ROOM",
                    bytes: *body,
                }),
                RoomRow::Raw { .. } => None,
            })
            .nth(index)
    }
}

impl Lift<Building> for RoomsFile {
    fn lift(&self, cx: &mut Cx) -> Result<Building, Error> {
        cx.check(Kind::Work, 1)?;
        let mut building = Building::new(Document {
            header: Header {
                schemas: vec!["ZUMEN-ROOMS-W 1".to_owned()],
                ..Header::default()
            },
            ..Document::default()
        });
        let mut instance = 1_u64;
        for row in &self.rows {
            let RoomRow::Room { name, .. } = row else {
                continue;
            };
            cx.check(Kind::Elements, 1)?;
            cx.check(Kind::Work, 1)?;
            let Some(element) = building.push(None, instance, cx) else {
                continue;
            };
            building.components.class.insert(
                element,
                Class {
                    name: "IfcSpace".to_owned(),
                    predefined: None,
                    user_defined: None,
                    original: "ROOM".to_owned(),
                },
            );
            building.components.identity.insert(
                element,
                Identity {
                    name: Some(name.clone()),
                    ..Identity::default()
                },
            );
            instance += 1;
        }
        Ok(building)
    }
}

impl Apply<BuildingChanges> for RoomsFile {
    type Output = Vec<messages::Applied>;

    fn apply(&mut self, changes: &BuildingChanges, cx: &mut Cx) -> Result<Self::Output, Error> {
        cx.check(Kind::Work, 1)?;
        if let Some(expected) = changes.document {
            let mut current_bytes = Vec::new();
            Rooms::write(self, &mut current_bytes, cx)?;
            let current = BuildingHash::document_checked(&current_bytes, cx)?;
            if current != expected {
                cx.report(Diagnostic::new(base_codes::CHANGE_DOCUMENT_STALE));
                return Err(Error::Rejected);
            }
        }
        let current_building = self.lift(cx)?;
        let mut id_to_row: BTreeMap<String, (usize, BuildingHash)> = BTreeMap::new();
        let mut instance = 1_u64;
        for (row_index, row) in self.rows.iter().enumerate() {
            if matches!(row, RoomRow::Room { .. }) {
                cx.check(Kind::Work, 1)?;
                let id = Id::Instance(instance);
                let Some(element) = current_building.find(id) else {
                    return Err(Error::Invalid);
                };
                let Some(hash) = BuildingHash::element_checked(&current_building, element, cx)?
                else {
                    return Err(Error::Invalid);
                };
                id_to_row.insert(id.to_string(), (row_index, hash));
                instance += 1;
            }
        }

        let mut renamed: BTreeMap<usize, String> = BTreeMap::new();
        let mut touched: BTreeSet<usize> = BTreeSet::new();
        let mut targets: Vec<String> = Vec::with_capacity(changes.edits.len());
        let mut rejected = false;

        for edit in &changes.edits {
            cx.check(Kind::Work, 1)?;
            match edit {
                messages::BuildingEdit::Attribute(attr)
                    if attr.attribute == messages::BuildingAttribute::Name =>
                {
                    let Some(&(row_index, current_hash)) = id_to_row.get(&attr.id) else {
                        cx.report(
                            Diagnostic::new(base_codes::CHANGE_ELEMENT_MISSING)
                                .with("id", attr.id.as_str()),
                        );
                        rejected = true;
                        continue;
                    };
                    let Ok(expected_hash) = attr.hash.parse::<BuildingHash>() else {
                        cx.report(
                            Diagnostic::new(base_codes::CHANGE_ELEMENT_STALE)
                                .with("id", attr.id.as_str()),
                        );
                        rejected = true;
                        continue;
                    };
                    if expected_hash != current_hash {
                        cx.report(
                            Diagnostic::new(base_codes::CHANGE_ELEMENT_STALE)
                                .with("id", attr.id.as_str()),
                        );
                        rejected = true;
                        continue;
                    }
                    let Some(new_name) = attr
                        .value
                        .as_deref()
                        .map(str::trim)
                        .filter(|v| !v.is_empty() && !v.contains('\n') && !v.contains('\r'))
                    else {
                        cx.report(
                            Diagnostic::new(base_codes::CHANGE_EDIT_UNSUPPORTED)
                                .with("edit", "attribute")
                                .with("kind", "room")
                                .with("format", Rooms::FORMAT),
                        );
                        rejected = true;
                        continue;
                    };
                    if !touched.insert(row_index) {
                        cx.report(
                            Diagnostic::new(base_codes::CHANGE_EDIT_UNSUPPORTED)
                                .with("edit", "attribute")
                                .with("kind", "room")
                                .with("format", Rooms::FORMAT),
                        );
                        rejected = true;
                        continue;
                    }
                    renamed.insert(row_index, new_name.to_owned());
                    targets.push(attr.id.clone());
                }
                _ => {
                    cx.report(
                        Diagnostic::new(base_codes::CHANGE_EDIT_UNSUPPORTED)
                            .with("edit", "other")
                            .with("kind", "room")
                            .with("format", Rooms::FORMAT),
                    );
                    rejected = true;
                }
            }
        }
        if rejected {
            return Err(Error::Rejected);
        }

        let mut next_rows = self.rows.clone();
        for (row_index, new_name) in renamed {
            cx.check(Kind::Work, 1)?;
            if let Some(slot) = next_rows.get_mut(row_index) {
                *slot = RoomRow::Room {
                    name: new_name,
                    body: None,
                    raw: None,
                };
            }
        }
        let preview = RoomsFile {
            src: self.src.clone(),
            rows: next_rows.clone(),
        };
        let next_building = preview.lift(cx)?;
        let mut applied = Vec::with_capacity(targets.len());
        for target_id in targets {
            cx.check(Kind::Work, 1)?;
            let id: Id = target_id.parse().map_err(|()| Error::Invalid)?;
            let element = next_building.find(id).ok_or(Error::Invalid)?;
            let hash = BuildingHash::element_checked(&next_building, element, cx)?
                .ok_or(Error::Invalid)?;
            applied.push(messages::Applied {
                id: Some(target_id),
                hash: Some(hash.to_string()),
            });
        }
        cx.check(Kind::Work, 1)?;
        self.rows = next_rows;
        Ok(applied)
    }
}

impl Lower<Building> for Rooms {
    fn lower(
        model: &Building,
        detail_limit: u64,
        cx: &mut Cx,
    ) -> Result<Lowered<RoomsFile>, Error> {
        cx.check(Kind::Work, 1)?;
        let mut report = Report::new(detail_limit);
        let header_len = ROOMS_HEADER.len() as u64 + 1;
        cx.check(Kind::DecodedBytes, header_len)?;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(ROOMS_HEADER);
        bytes.push(b'\n');
        let mut rows = vec![RoomRow::Raw {
            raw: ByteRange {
                start: 0,
                end: bytes.len() as u64,
            },
        }];
        let mut written = 0_u64;

        for (element, class) in model.components.class.iter() {
            cx.check(Kind::Work, 1)?;
            let source = match model.id(element) {
                Some(id) => Ref::default().with_id(id.to_string()),
                None => Ref::default(),
            };
            if class.name == "IfcSpace"
                && let Some(name) = model
                    .components
                    .identity
                    .get(element)
                    .and_then(|identity| identity.name.as_deref())
                    .map(str::trim)
                    .filter(|name| !name.is_empty() && !name.contains('\n') && !name.contains('\r'))
            {
                cx.check(Kind::Elements, 1)?;
                let line = format!("{name}\n");
                cx.check(Kind::DecodedBytes, line.len() as u64)?;
                let start = bytes.len() as u64;
                bytes.extend_from_slice(line.as_bytes());
                let raw_end = bytes.len() as u64;
                let body_end = raw_end.saturating_sub(1);
                rows.push(RoomRow::Room {
                    name: name.to_owned(),
                    body: Some(ByteRange {
                        start,
                        end: body_end,
                    }),
                    raw: Some(ByteRange {
                        start,
                        end: raw_end,
                    }),
                });
                written = written.saturating_add(1);
                report.record("room", ConversionFidelity::Equivalent, &source, 1, cx)?;
                continue;
            }
            let kind: &'static str = match class.name.as_str() {
                "IfcProject" => "project",
                "IfcWall" => "wall",
                "IfcSpace" => "room",
                _ => "element",
            };
            conversion::note(
                &mut report,
                Rooms::FORMAT,
                kind,
                ConversionFidelity::Dropped,
                &source,
                0,
                &["unsupported_class"],
                cx,
            )?;
        }

        cx.check(Kind::DecodedBytes, bytes.len() as u64)?;
        let report = report.finish(cx)?;
        let file = RoomsFile {
            src: bytes.clone(),
            rows,
        };
        Ok(Lowered {
            file,
            bytes,
            elements: written,
            report,
        })
    }
}

#[cfg(test)]
fn call(session: &mut Session, request: &str) -> (Status, String) {
    let reply = session.call(request.as_bytes(), &CancelToken::new());
    (reply.status, String::from_utf8(reply.response).unwrap())
}

#[cfg(test)]
fn call_with_cancel(
    session: &mut Session,
    request: &str,
    cancel: &CancelToken,
) -> (Status, String) {
    let reply = session.call(request.as_bytes(), cancel);
    (reply.status, String::from_utf8(reply.response).unwrap())
}

#[cfg(test)]
fn parse_json(text: &str) -> Value {
    zumen_json::parse(text.as_bytes()).unwrap()
}

#[cfg(test)]
fn json_str<'a>(value: &'a Value, pointer: &str) -> &'a str {
    let Some(Value::String(text)) = value.pointer(pointer) else {
        panic!("文字列がない: {pointer}");
    };
    text.as_str()
}

#[cfg(test)]
fn json_u64(value: &Value, pointer: &str) -> u64 {
    let Some(Value::Number(num)) = value.pointer(pointer) else {
        panic!("数値がない: {pointer}");
    };
    num.as_str().parse::<u64>().unwrap()
}

#[cfg(test)]
fn json_u32(value: &Value, pointer: &str) -> u32 {
    u32::try_from(json_u64(value, pointer)).unwrap()
}

fn building_ids_from_bytes(src: &[u8]) -> Result<Vec<String>, String> {
    let (file, _) = testkit::read::<Rooms>(src);
    let file = file.map_err(|e| format!("読めない: {e:?}"))?;
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let building = file
        .lift(&mut Cx::new(&mut budget, &mut diag, &cancel))
        .map_err(|e| format!("lift できない: {e:?}"))?;
    Ok(building
        .components
        .class
        .iter()
        .filter_map(|(element, _)| building.id(element).map(|id| id.to_string()))
        .collect())
}

fn same_rooms(before: &Building, after: &Building) -> Result<(), String> {
    let names = |b: &Building| -> Vec<Option<String>> {
        b.components
            .class
            .iter()
            .map(|(el, _)| b.components.identity.get(el).and_then(|id| id.name.clone()))
            .collect()
    };
    let a = names(before);
    let b = names(after);
    if a != b {
        return Err(format!("室の並びが違う: {a:?} != {b:?}"));
    }
    Ok(())
}

const ROOMS_SAMPLE: &[u8] = b"ZUMEN-ROOMS-W 1\n# 1F\nOffice\n\nHall\n";
const ROOMS_CLEAN: &[u8] = b"ZUMEN-ROOMS-W 1\nOffice\nHall\n";
const IFC_SAMPLE: &[u8] = b"ISO-10303-21;\n\
HEADER;\n\
FILE_DESCRIPTION((''),'2;1');\n\
FILE_NAME('','',(''),(''),'','','');\n\
FILE_SCHEMA(('IFC4'));\n\
ENDSEC;\n\
DATA;\n\
#1=IFCPROJECT('0000000000000000000001',$,'Project',$,$,$,$,$,$);\n\
#2=IFCSPACE('0000000000000000000002',$,'Room A',$,$,$,$,$,$,$,$);\n\
#3=IFCWALL('0000000000000000000003',$,'Wall 1',$,$,$,$,$,$);\n\
#4=IFCSPACE('0000000000000000000004',$,'Room B',$,$,$,$,$,$,$,$);\n\
ENDSEC;\n\
END-ISO-10303-21;\n";

#[test]
fn writable_building_plugin_and_readonly_drawing_plugin_keep_all_contracts() {
    let _ = zumen_abi1::install(PLUGINS);
    let mut session = Session::new(b"").unwrap();

    // 1. capabilities: 読み取り専用図面プラグインは write=false、書き込み対応建物プラグインは write=true
    let (status, capabilities) = call(&mut session, r#"{"v": 1, "op": "capabilities"}"#);
    assert_eq!(status, Status::Ok, "{capabilities}");
    let caps = parse_json(&capabilities);
    let Some(Value::Array(formats)) = caps.pointer("/result/formats") else {
        panic!("formats がない: {capabilities}");
    };
    assert!(formats.iter().any(|f| {
        f.pointer("/id") == Some(&Value::String("zumen_ro_lines".to_string()))
            && f.pointer("/read") == Some(&Value::Bool(true))
            && f.pointer("/write") == Some(&Value::Bool(false))
    }));
    assert!(formats.iter().any(|f| {
        f.pointer("/id") == Some(&Value::String("zumen_rooms_w".to_string()))
            && f.pointer("/read") == Some(&Value::Bool(true))
            && f.pointer("/write") == Some(&Value::Bool(true))
    }));

    // 2. 読み取り専用の図面プラグインは従来どおり apply・convert を拒む
    session
        .push(b"ro.txt", b"ZUMEN-RO-LINES 1\nline1\n")
        .unwrap();
    let (status, open_ro) = call(&mut session, r#"{"v": 1, "op": "open", "input": "ro.txt"}"#);
    assert_eq!(status, Status::Ok, "{open_ro}");
    let (status, ro_ent) = call(
        &mut session,
        r#"{"v": 1, "op": "entities", "doc": "ro.txt", "fields": ["hash"]}"#,
    );
    assert_eq!(status, Status::Ok, "{ro_ent}");
    let ro_hash = json_str(&parse_json(&ro_ent), "/result/items/0/hash").to_string();
    let (status, ro_apply) = call(
        &mut session,
        &format!(
            r#"{{"v": 1, "op": "apply", "doc": "ro.txt", "edits": [{{"kind": "remove", "id": "space/0/r0", "hash": "{ro_hash}"}}]}}"#
        ),
    );
    assert_eq!(status, Status::Failed, "{ro_apply}");
    assert!(ro_apply.contains("call.document.unsupported"), "{ro_apply}");
    let (status, ro_conv) = call(
        &mut session,
        r#"{"v": 1, "op": "convert", "doc": "ro.txt", "format": "zumen_ro_lines", "to": "ro2.txt"}"#,
    );
    assert_eq!(status, Status::Failed, "{ro_conv}");
    assert!(ro_conv.contains("convert.format.unsupported"), "{ro_conv}");

    // 3. 建物プラグインの building_apply（原本のコメント行・空行を保ちつつ名前を書き換える）
    session.push(b"rooms.txt", ROOMS_SAMPLE).unwrap();
    let (status, open_rooms) = call(
        &mut session,
        r#"{"v": 1, "op": "open", "input": "rooms.txt"}"#,
    );
    assert_eq!(status, Status::Ok, "{open_rooms}");
    let (status, summary) = call(
        &mut session,
        r#"{"v": 1, "op": "building", "doc": "rooms.txt"}"#,
    );
    assert_eq!(status, Status::Ok, "{summary}");
    let original_doc_hash = json_str(&parse_json(&summary), "/result/hash").to_string();

    let (status, elements) = call(
        &mut session,
        r#"{"v": 1, "op": "building_elements", "doc": "rooms.txt", "components": ["class", "identity"]}"#,
    );
    assert_eq!(status, Status::Ok, "{elements}");
    let el_json = parse_json(&elements);
    assert_eq!(json_str(&el_json, "/result/elements/0/id"), "i1");
    let room1_hash = json_str(&el_json, "/result/elements/0/hash").to_string();

    let (status, applied) = call(
        &mut session,
        &format!(
            r#"{{"v": 1, "op": "building_apply", "doc": "rooms.txt", "hash": "{original_doc_hash}", "edits": [{{"kind": "attribute", "id": "i1", "hash": "{room1_hash}", "attribute": "name", "value": "Meeting"}}]}}"#
        ),
    );
    assert_eq!(status, Status::Ok, "{applied}");
    let applied_json = parse_json(&applied);
    assert_eq!(json_str(&applied_json, "/result/applied/0/id"), "i1");
    let room1_new_hash = json_str(&applied_json, "/result/applied/0/hash").to_string();
    assert_ne!(room1_new_hash, room1_hash);
    let edited_bytes = session
        .take(json_u32(&applied_json, "/blobs/0/id"))
        .unwrap();
    assert_eq!(edited_bytes, b"ZUMEN-ROOMS-W 1\n# 1F\nMeeting\n\nHall\n");

    // 再読した建物要素も更新済み
    let (status, after_elements) = call(
        &mut session,
        r#"{"v": 1, "op": "building_elements", "doc": "rooms.txt", "components": ["identity"]}"#,
    );
    assert_eq!(status, Status::Ok, "{after_elements}");
    assert!(after_elements.contains("Meeting"), "{after_elements}");
    assert!(after_elements.contains(&room1_new_hash), "{after_elements}");

    // 失敗・予算超過・中断では文書を汚さず blob も作らない
    let (status, stale) = call(
        &mut session,
        &format!(
            r#"{{"v": 1, "op": "building_apply", "doc": "rooms.txt", "edits": [{{"kind": "attribute", "id": "i1", "hash": "{room1_hash}", "attribute": "name", "value": "Nope"}}]}}"#
        ),
    );
    assert_eq!(status, Status::Failed, "{stale}");
    assert!(stale.contains("change.element.stale"), "{stale}");

    let (status, budget_stop) = call(
        &mut session,
        &format!(
            r#"{{"v": 1, "op": "building_apply", "doc": "rooms.txt", "budget": {{"work": 1}}, "edits": [{{"kind": "attribute", "id": "i1", "hash": "{room1_new_hash}", "attribute": "name", "value": "Stopped"}}]}}"#
        ),
    );
    assert_eq!(status, Status::Failed, "{budget_stop}");
    assert!(
        budget_stop.contains("budget.work.exceeded"),
        "{budget_stop}"
    );

    let cancelled = CancelToken::new();
    cancelled.cancel();
    let (status, cancelled_resp) = call_with_cancel(
        &mut session,
        &format!(
            r#"{{"v": 1, "op": "building_apply", "doc": "rooms.txt", "edits": [{{"kind": "attribute", "id": "i1", "hash": "{room1_new_hash}", "attribute": "name", "value": "Cancelled"}}]}}"#
        ),
        &cancelled,
    );
    assert_eq!(status, Status::Failed, "{cancelled_resp}");
    assert!(
        cancelled_resp.contains("call.request.cancelled"),
        "{cancelled_resp}"
    );

    let (status, still_same) = call(
        &mut session,
        r#"{"v": 1, "op": "building_elements", "doc": "rooms.txt", "components": ["identity"]}"#,
    );
    assert_eq!(status, Status::Ok);
    assert_eq!(still_same, after_elements);

    // 4. IFC → 建物プラグイン形式の convert_estimate・convert
    session.push(b"model.ifc", IFC_SAMPLE).unwrap();
    let (status, open_ifc) = call(
        &mut session,
        r#"{"v": 1, "op": "open", "input": "model.ifc"}"#,
    );
    assert_eq!(status, Status::Ok, "{open_ifc}");

    let (status, est0) = call(
        &mut session,
        r#"{"v": 1, "op": "convert_estimate", "doc": "model.ifc", "format": "zumen_rooms_w", "to": "ifc_rooms.txt", "limit": 0}"#,
    );
    assert_eq!(status, Status::Ok, "{est0}");
    let (status, est100) = call(
        &mut session,
        r#"{"v": 1, "op": "convert_estimate", "doc": "model.ifc", "format": "zumen_rooms_w", "to": "ifc_rooms.txt", "limit": 100}"#,
    );
    assert_eq!(status, Status::Ok, "{est100}");
    let est0_json = parse_json(&est0);
    let est100_json = parse_json(&est100);
    assert_eq!(
        est0_json.pointer("/result/estimate/hash"),
        est100_json.pointer("/result/estimate/hash")
    );
    assert_eq!(
        est0_json.pointer("/result/estimate/counts"),
        est100_json.pointer("/result/estimate/counts")
    );
    assert_eq!(
        est0_json.pointer("/diagnostics"),
        est100_json.pointer("/diagnostics")
    );
    assert_eq!(json_u64(&est100_json, "/result/estimate/elements"), 2);
    assert_eq!(json_u64(&est100_json, "/result/estimate/total"), 4);
    assert!(est100.contains("convert.element.unsupported"), "{est100}");

    // 見積もりは文書を登録しない
    let (st, missing) = call(
        &mut session,
        r#"{"v": 1, "op": "building", "doc": "ifc_rooms.txt"}"#,
    );
    assert_eq!(st, Status::Failed, "{missing}");
    assert!(missing.contains("call.document.missing"), "{missing}");

    // 実変換（見積もりとハッシュ・要素数・診断が完全一致する）
    let (status, conv) = call(
        &mut session,
        r#"{"v": 1, "op": "convert", "doc": "model.ifc", "format": "zumen_rooms_w", "to": "ifc_rooms.txt"}"#,
    );
    assert_eq!(status, Status::Ok, "{conv}");
    let conv_json = parse_json(&conv);
    assert_eq!(
        conv_json.pointer("/result/hash"),
        est100_json.pointer("/result/estimate/hash")
    );
    assert_eq!(
        conv_json.pointer("/result/elements"),
        est100_json.pointer("/result/estimate/elements")
    );
    assert_eq!(
        conv_json.pointer("/diagnostics"),
        est100_json.pointer("/diagnostics")
    );
    let conv_blob = session.take(json_u32(&conv_json, "/blobs/0/id")).unwrap();
    assert_eq!(conv_blob, b"ZUMEN-ROOMS-W 1\nRoom A\nRoom B\n");

    // 変換した文書は building_elements と building_apply にそのまま使える
    let (status, conv_el) = call(
        &mut session,
        r#"{"v": 1, "op": "building_elements", "doc": "ifc_rooms.txt", "components": ["identity"]}"#,
    );
    assert_eq!(status, Status::Ok, "{conv_el}");
    assert!(
        conv_el.contains("Room A") && conv_el.contains("Room B"),
        "{conv_el}"
    );

    // 予算超過・中断の convert では文書を残さない
    let (status, conv_stop) = call(
        &mut session,
        r#"{"v": 1, "op": "convert", "doc": "model.ifc", "format": "zumen_rooms_w", "to": "never.txt", "budget": {"work": 1}}"#,
    );
    assert_eq!(status, Status::Failed, "{conv_stop}");
    assert!(conv_stop.contains("budget.work.exceeded"), "{conv_stop}");
    let (status, conv_cancel) = call_with_cancel(
        &mut session,
        r#"{"v": 1, "op": "convert", "doc": "model.ifc", "format": "zumen_rooms_w", "to": "never2.txt"}"#,
        &cancelled,
    );
    assert_eq!(status, Status::Failed, "{conv_cancel}");
    assert!(
        conv_cancel.contains("call.request.cancelled"),
        "{conv_cancel}"
    );
    for absent in ["never.txt", "never2.txt"] {
        let (st, resp) = call(
            &mut session,
            &format!(r#"{{"v": 1, "op": "building", "doc": "{absent}"}}"#),
        );
        assert_eq!(st, Status::Failed, "{resp}");
        assert!(resp.contains("call.document.missing"), "{resp}");
    }
}

#[test]
fn building_plugin_keeps_the_testkit_write_contracts() {
    testkit::roundtrip::<Rooms>(ROOMS_SAMPLE).unwrap();
    testkit::lower_roundtrip::<Rooms, Building>(ROOMS_CLEAN, 100, same_rooms).unwrap();
    testkit::ids_preserved_by_roundtrip::<Rooms>(ROOMS_SAMPLE, building_ids_from_bytes).unwrap();

    let (file, _) = testkit::read::<Rooms>(ROOMS_SAMPLE);
    let file = file.unwrap();
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let building = file
        .lift(&mut Cx::new(&mut budget, &mut diag, &cancel))
        .unwrap();
    let el1 = building.find(Id::Instance(1)).unwrap();
    let hash1 = BuildingHash::element(&building, el1).unwrap().to_string();

    let rename = BuildingChanges {
        edits: vec![messages::BuildingEdit::Attribute(
            messages::BuildingAttributeEdit {
                id: "i1".to_string(),
                hash: hash1,
                attribute: messages::BuildingAttribute::Name,
                value: Some("Conference".to_string()),
            },
        )],
        document: None,
    };
    let edited = testkit::ids_after_edit::<Rooms, BuildingChanges>(
        ROOMS_SAMPLE,
        &rename,
        "i1\ni2\n",
        building_ids_from_bytes,
    )
    .unwrap();
    assert_eq!(edited.applied.len(), 1);
    assert_eq!(edited.applied[0].id.as_deref(), Some("i1"));
    testkit::edit_keeps_untouched_records::<Rooms>(ROOMS_SAMPLE, |file, cx| {
        file.apply(&rename, cx).map(|_| ())
    })
    .unwrap();
    testkit::apply_atomic::<Rooms, BuildingChanges>(ROOMS_SAMPLE, &rename).unwrap();
    testkit::lower_atomic::<Rooms, Building>(&building, 100).unwrap();
    testkit::survives_lower::<Rooms, Building>(ROOMS_SAMPLE, 100).unwrap();
}
