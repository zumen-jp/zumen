//! JSON の `Session` の `apply` と続く読み取りの時間を測り、文書エンジンの仕事の内訳と並べる（#964）。
//!
//! ```text
//! session-apply grow <土台> <出力> <件数>       Session の add で、土台に要素を格子に足した図面を書く
//! session-apply measure <図面> [--runs N]       Session の apply・続く読み取りと、文書エンジンの内訳を測る
//! ```
//!
//! `grow` は `bench/editor/prepare.mjs` と同じ規則で、DXF・DWG に線・折れ線・円・円弧・文字を、JWW に点を、SFC・P21 に
//! 線・折れ線・円・円弧を足す。1 回の `apply` で足すのは 5,000 件（`prepare.mjs` と違い、P21 も同じ）。
//!
//! `measure` の `Session` の段は、ネイティブの `zumen::Session` に JSON を渡す。予算は深さを除いて上限なしにする。
//! 測る要求は、最初の空間か用紙の最後の線・円・点・折れ線（なければ記号・円弧・文字）を動かす `apply`（文書の
//! ハッシュ付き）と、続く `entities`（ハッシュを 1,000 件）、続く `entities` の範囲の選択、`drawing`。
//! 内訳の段は、`Session` が文書エンジンで当てるときの仕事を、同じ図面で 1 つずつ測る。文書エンジンの `apply`、
//! 全体の保存、文書のハッシュ、応答の blob と保存したバイト列の写し、DWG のオブジェクト復号の診断の補正、続く読み取りが
//! 作り直す図面モデル（文書エンジンの `drawing`）。

use std::hint::black_box;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use zumen::json::Value;
use zumen::{CancelToken, Response, Session};
use zumen_acad::{AcadLive, LiveFormat};
use zumen_base::{Budget, Cx, Diagnostics, Kind, Limit, Limits};
use zumen_drawing::{Affine, Changes, Drawing2D, Edit, Hash, Origin, Position, Seen, Shape, id};
use zumen_jww::JwwLive;
use zumen_sxf::SxfLive;

const BUDGET: &str = r#""budget":{"input_bytes":"unlimited","decoded_bytes":"unlimited","model_bytes":"unlimited","records":"unlimited","elements":"unlimited","segments":"unlimited","work":"unlimited"}"#;

fn limits() -> Limits {
    let mut limits = Limits::default();
    for &kind in Kind::ALL {
        if kind != Kind::Depth {
            limits = limits.with(kind, Limit::Unlimited);
        }
    }
    limits
}

/// 予算を上限なしにした `Cx` で呼ぶ
fn with_cx<T>(call: impl FnOnce(&mut Cx<'_>) -> T) -> T {
    let mut budget = Budget::new(limits());
    let mut diagnostics = Diagnostics::new();
    let cancel = zumen_base::CancelToken::new();
    call(&mut Cx::new(&mut budget, &mut diagnostics, &cancel))
}

#[allow(
    clippy::disallowed_methods,
    reason = "測定用の実行入口で経過時間を測る"
)]
fn timed<T>(call: impl FnOnce() -> T) -> (T, f64) {
    let start = Instant::now();
    let value = call();
    (value, start.elapsed().as_secs_f64() * 1000.0)
}

fn extension(path: &str) -> Result<String, String> {
    Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| format!("{path} の拡張子が分からない"))
}

/// JSON の文字列の中身
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn string_at<'a>(value: &'a Value, pointer: &str) -> Option<&'a str> {
    match value.pointer(pointer)? {
        Value::String(text) => Some(text),
        _ => None,
    }
}

fn number_at(value: &Value, pointer: &str) -> Option<f64> {
    match value.pointer(pointer)? {
        Value::Number(number) => number.to_f64(),
        _ => None,
    }
}

/// 要求を流し、応答と、取り出した blob を返す
fn call(session: &mut Session, request: &str) -> Result<(Value, Vec<Vec<u8>>), String> {
    let reply = session
        .call_bytes(request.as_bytes(), &CancelToken::new())
        .map_err(|error| {
            let text = error
                .data
                .as_deref()
                .map(|data| String::from_utf8_lossy(data).into_owned())
                .unwrap_or_default();
            let head: String = request.chars().take(200).collect();
            format!("{head} が失敗: {error} {text}")
        })?;
    let response = Response::parse(&reply).map_err(|error| format!("応答を読めない: {error:?}"))?;
    let mut blobs = Vec::new();
    for blob in &response.blobs {
        let id = u32::try_from(blob.id).map_err(|_| "blob の番号".to_owned())?;
        blobs.push(session.take(id).map_err(|error| format!("take: {error}"))?);
    }
    Ok((response.result.unwrap_or(Value::Null), blobs))
}

fn opened(bytes: &[u8], input: &str) -> Result<Session, String> {
    let mut session = Session::open().map_err(|error| format!("セッション: {error}"))?;
    session
        .push(input, bytes)
        .map_err(|error| format!("push: {error}"))?;
    call(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"open","input":{},"doc":"d",{BUDGET}}}"#,
            quoted(input)
        ),
    )?;
    Ok(session)
}

/// `grow` の要素。`bench/editor/prepare.mjs` の `addition` と同じ規則
fn addition(
    i: usize,
    ext: &str,
    place: &str,
    layer: Option<&str>,
    line_type: Option<&str>,
    bbox: [f64; 4],
) -> String {
    let columns = 400;
    let width = (bbox[2] - bbox[0]).max(1.0);
    let step = width / columns as f64;
    let x = bbox[0] + (i % columns) as f64 * step;
    let y = bbox[1] + (i / columns) as f64 * step;
    let size = step * 0.4;
    let sxf = ext == "sfc" || ext == "p21";
    let names: &[&str] = match ext {
        "jww" => &["point"],
        _ if sxf => &["line", "polyline", "circle", "arc"],
        _ => &["line", "polyline", "circle", "arc", "text"],
    };
    let geometry = match names[i % names.len()] {
        "line" => format!(
            r#"{{"shape":"line","start":[{x},{y}],"end":[{},{}]}}"#,
            x + size,
            y + size
        ),
        "point" => format!(r#"{{"shape":"point","position":[{x},{y}],"rotation":0}}"#),
        "polyline" => format!(
            r#"{{"shape":"polyline","points":[[{x},{y}],[{},{y}],[{},{}]],"closed":false}}"#,
            x + size,
            x + size,
            y + size
        ),
        "circle" => format!(
            r#"{{"shape":"circle","center":[{x},{y}],"radius":{}}}"#,
            size / 2.0
        ),
        "arc" => format!(
            r#"{{"shape":"arc","center":[{x},{y}],"radius":{},"start_angle":0,"end_angle":90}}"#,
            size / 2.0
        ),
        _ => format!(
            r#"{{"shape":"text","content":"T{i}","position":[{x},{y}],"height":{},"rotation":0}}"#,
            size / 2.0
        ),
    };
    let color = match ext {
        "jww" => r#"{"jww":1}"#,
        _ if sxf => r#"{"sxf":1}"#,
        _ => r#"{"aci":1}"#,
    };
    let mut edit = format!(
        r#"{{"kind":"add","place":{},"color":{color},"geometry":{geometry}"#,
        quoted(place)
    );
    if let Some(layer) = layer {
        edit.push_str(&format!(r#","layer":{}"#, quoted(layer)));
    }
    if sxf {
        if let Some(line_type) = line_type {
            edit.push_str(&format!(r#","line_type":{{"name":{}}}"#, quoted(line_type)));
        }
        edit.push_str(r#","line_weight":{"mm":0.25}"#);
    }
    edit.push('}');
    edit
}

/// 最初の空間か用紙の ID
fn first_place(session: &mut Session) -> Result<String, String> {
    let (summary, _) = call(
        session,
        &format!(r#"{{"v":1,"op":"drawing","doc":"d",{BUDGET}}}"#),
    )?;
    string_at(&summary, "/spaces/0/id")
        .or_else(|| string_at(&summary, "/sheets/0/id"))
        .map(str::to_owned)
        .ok_or_else(|| "空間も用紙もない".to_owned())
}

fn grow(base: &str, out: &str, count: usize) -> Result<(), String> {
    let ext = extension(base)?;
    let bytes = std::fs::read(base).map_err(|error| format!("{base} を読めない: {error}"))?;
    if count == 0 {
        return std::fs::write(out, &bytes).map_err(|error| format!("{out} に書けない: {error}"));
    }
    let input = format!("base.{ext}");
    let mut session = opened(&bytes, &input)?;
    let place = first_place(&mut session)?;
    let mut items = Vec::new();
    let mut offset = 0u64;
    loop {
        let (page, _) = call(
            &mut session,
            &format!(
                r#"{{"v":1,"op":"entities","doc":"d","fields":["layer","bbox"],"offset":{offset},"limit":10000,{BUDGET}}}"#
            ),
        )?;
        if let Some(Value::Array(list)) = page.pointer("/items") {
            items.extend(list.iter().cloned());
        }
        match number_at(&page, "/next_offset") {
            Some(next) => offset = next as u64,
            None => break,
        }
    }
    let prefix = format!("{place}/");
    let layer = items
        .iter()
        .filter(|item| string_at(item, "/id").is_some_and(|id| id.starts_with(&prefix)))
        .find_map(|item| string_at(item, "/layer"))
        .map(str::to_owned);
    let line_type = if ext == "sfc" || ext == "p21" {
        let (tables, _) = call(
            &mut session,
            &format!(r#"{{"v":1,"op":"tables","doc":"d",{BUDGET}}}"#),
        )?;
        string_at(&tables, "/line_types/0/name").map(str::to_owned)
    } else {
        None
    };
    let mut bbox: Option<[f64; 4]> = None;
    for item in &items {
        let (Some(x0), Some(y0), Some(x1), Some(y1)) = (
            number_at(item, "/bbox/min_x"),
            number_at(item, "/bbox/min_y"),
            number_at(item, "/bbox/max_x"),
            number_at(item, "/bbox/max_y"),
        ) else {
            continue;
        };
        bbox = Some(match bbox {
            Some(b) => [b[0].min(x0), b[1].min(y0), b[2].max(x1), b[3].max(y1)],
            None => [x0, y0, x1, y1],
        });
    }
    let bbox = bbox.unwrap_or([0.0, 0.0, 1000.0, 1000.0]);
    // `bench/editor/prepare.mjs` は P21 を 1 回で足すが、1 回で足す数の 2 乗に近い仕事になるので、ほかと同じく分ける
    let chunk = 5_000;
    let mut file = None;
    let mut start = 0;
    while start < count {
        let end = count.min(start + chunk);
        let edits: Vec<String> = (start..end)
            .map(|i| {
                addition(
                    i,
                    &ext,
                    &place,
                    layer.as_deref(),
                    line_type.as_deref(),
                    bbox,
                )
            })
            .collect();
        let request = format!(
            r#"{{"v":1,"op":"apply","doc":"d","edits":[{}],{BUDGET}}}"#,
            edits.join(",")
        );
        let (_, mut blobs) = call(&mut session, &request)?;
        file = blobs.pop();
        start = end;
        eprintln!("{out}: {end} 件");
    }
    let file = file.ok_or("blob がない")?;
    std::fs::write(out, &file).map_err(|error| format!("{out} に書けない: {error}"))?;
    println!("{out}: {} バイト（{count} 件足した）", file.len());
    Ok(())
}

/// 動かす要素と、選ぶ範囲
struct Target {
    seen: Seen,
    region: [f64; 4],
}

fn region_of<P>(shape: &Shape<P>, xy: impl Fn(&P) -> [f64; 2]) -> (u8, Option<[f64; 2]>) {
    let point = |p: &P| Some(xy(p));
    match shape {
        Shape::Line { start, .. } => (2, point(start)),
        Shape::Circle { center, .. } => (2, point(center)),
        Shape::Point(p) => (2, point(&p.position)),
        Shape::Polyline(line) => (2, line.vertices.first().and_then(|v| point(&v.point))),
        Shape::Symbol(symbol) => (1, point(&symbol.position)),
        Shape::Curve(zumen_drawing::Edge::Arc { center, .. }) => (1, point(center)),
        Shape::Text(text) => match &text.placement {
            zumen_drawing::Placement::Anchor { point: p, .. } => (1, point(p)),
            zumen_drawing::Placement::Between { first, .. } => (1, point(first)),
        },
        _ => (0, None),
    }
}

fn target(drawing: &Drawing2D) -> Result<Target, String> {
    let desired = drawing
        .spaces
        .first()
        .map(|space| Origin::Space(space.id))
        .or_else(|| drawing.sheets.first().map(|sheet| Origin::Sheet(sheet.id)))
        .ok_or("空間も用紙もない")?;
    let mut best: Option<(u8, Target)> = None;
    id::each_element(drawing, |position, name, element| {
        let origin = match position {
            Position::Model { space, .. } => Origin::Space(space),
            Position::Paper { sheet, .. } => Origin::Sheet(sheet),
            _ => return Ok::<_, String>(()),
        };
        if origin != desired {
            return Ok(());
        }
        let (rank, point) = match element {
            id::Found::Model(element) => region_of(&element.shape, |p| [p.x, p.y]),
            id::Found::Paper(element) => region_of(&element.shape, |p| [p.x, p.y]),
        };
        let Some([x, y]) = point else {
            return Ok(());
        };
        if best.as_ref().is_none_or(|(have, _)| rank >= *have) {
            best = Some((
                rank,
                Target {
                    seen: Seen {
                        id: name,
                        hash: element.hash(),
                    },
                    region: [x, y, x, y],
                },
            ));
        }
        Ok(())
    })?;
    best.map(|(_, target)| target)
        .ok_or_else(|| "最初の空間か用紙に、動かす要素がない".to_owned())
}

struct Samples {
    rows: Vec<(String, Vec<f64>)>,
}

impl Samples {
    fn push(&mut self, name: &str, value: f64) {
        match self.rows.iter_mut().find(|(have, _)| have == name) {
            Some((_, values)) => values.push(value),
            None => self.rows.push((name.to_owned(), vec![value])),
        }
    }

    fn print(&mut self, label: &str) {
        for (name, values) in &mut self.rows {
            values.sort_by(f64::total_cmp);
            let median = values[values.len() / 2];
            println!(
                "{label}\t{name}\t{median:.3}\t{:.3}\t{:.3}\t{}",
                values[0],
                values[values.len() - 1],
                values.len()
            );
        }
    }
}

enum Engine {
    Acad(Box<AcadLive>),
    Jww(Box<JwwLive>),
    Sxf(Box<SxfLive>),
}

impl Engine {
    fn open(ext: &str, bytes: &[u8], cx: &mut Cx<'_>) -> Result<Self, zumen_sdk::Error> {
        Ok(match ext {
            "dxf" | "dwg" => Self::Acad(Box::new(AcadLive::open(bytes, cx)?)),
            "jww" => Self::Jww(Box::new(JwwLive::open(bytes, cx)?)),
            _ => Self::Sxf(Box::new(SxfLive::open(bytes, cx)?)),
        })
    }

    fn apply(&mut self, changes: &Changes, cx: &mut Cx<'_>) -> Result<Hash, zumen_sdk::Error> {
        let applied = match self {
            Self::Acad(live) => live.apply(changes, cx)?,
            Self::Jww(live) => live.apply(changes, cx)?.0,
            Self::Sxf(live) => live.apply(changes, cx)?,
        };
        applied
            .into_iter()
            .next()
            .and_then(|applied| applied.hash)
            .ok_or_else(|| zumen_sdk::Error::Unsupported)
    }

    fn clear_history(&mut self) {
        match self {
            Self::Acad(live) => live.clear_history(),
            Self::Jww(live) => live.clear_history(),
            Self::Sxf(live) => live.clear_history(),
        }
    }

    fn save(&self, cx: &mut Cx<'_>) -> Result<Vec<u8>, zumen_sdk::Error> {
        match self {
            Self::Acad(live) => live.save(cx),
            Self::Jww(live) => live.save(cx),
            Self::Sxf(live) => live.save(cx),
        }
    }

    fn drawing(&self, cx: &mut Cx<'_>) -> Result<Drawing2D, zumen_sdk::Error> {
        match self {
            Self::Acad(live) => live.drawing(cx),
            Self::Jww(live) => live.drawing(cx),
            Self::Sxf(live) => live.drawing(cx),
        }
    }
}

fn measure(path: &str, runs: usize) -> Result<(), String> {
    let ext = extension(path)?;
    let bytes = std::fs::read(path).map_err(|error| format!("{path} を読めない: {error}"))?;
    let input = format!("in.{ext}");

    // 内訳の段
    let mut engine = with_cx(|cx| Engine::open(&ext, &bytes, cx))
        .map_err(|error| format!("文書エンジンを開けない: {error:?}"))?;
    let drawing =
        with_cx(|cx| engine.drawing(cx)).map_err(|error| format!("drawing: {error:?}"))?;
    let mut elements = 0usize;
    let _ = id::each_element(&drawing, |_, _, _| {
        elements += 1;
        Ok::<_, ()>(())
    });
    let picked = target(&drawing)?;
    drop(drawing);
    println!(
        "input\t{path}\t{}\t{elements}\t{}",
        bytes.len(),
        picked.seen.id
    );
    let mut parts = Samples { rows: Vec::new() };
    let mut seen = picked.seen.clone();
    for _ in 0..runs {
        let changes = Changes {
            document: None,
            edits: vec![Edit::Transform {
                target: seen.clone(),
                transform: Affine::translation(1.25, -0.75),
            }],
        };
        let (hash, ms) = timed(|| with_cx(|cx| engine.apply(&changes, cx)));
        parts.push("engine.apply", ms);
        seen.hash = hash.map_err(|error| format!("apply: {error:?}"))?;
        engine.clear_history();
        if let Engine::Acad(live) = &engine
            && live.format() == LiveFormat::Dwg
        {
            let (list, ms) = timed(|| with_cx(|cx| live.dwg_object_diagnostics(cx)));
            parts.push("engine.dwg_object_diagnostics", ms);
            black_box(list.map_err(|error| format!("{error:?}"))?);
        }
        let (saved, ms) = timed(|| with_cx(|cx| engine.save(cx)));
        parts.push("engine.save", ms);
        let saved = saved.map_err(|error| format!("save: {error:?}"))?;
        let (hash, ms) = timed(|| with_cx(|cx| Hash::document_checked(&saved, cx)));
        parts.push("hash.document", ms);
        black_box(hash.map_err(|error| format!("{error:?}"))?);
        let (copy, ms) = timed(|| saved.clone());
        parts.push("bytes.clone", ms);
        black_box(copy);
        let (drawing, ms) = timed(|| with_cx(|cx| engine.drawing(cx)));
        parts.push("engine.drawing", ms);
        let drawing = drawing.map_err(|error| format!("{error:?}"))?;
        // 読み取りが要素ごとにする仕事。`entities` は全要素に ID を振り、範囲があれば外接矩形を作る
        let (ids, ms) = timed(|| {
            let mut count = 0usize;
            for space in &drawing.spaces {
                let place = id::space(space.id);
                let mut namer = id::Namer::new(&place);
                for (index, element) in space.elements.iter().enumerate() {
                    count += black_box(namer.next(index, element)).len();
                }
            }
            let mut sheets = id::SheetNamer::default();
            for sheet in &drawing.sheets {
                let place = sheets.next(sheet);
                let mut namer = id::Namer::new(&place);
                for (index, element) in sheet.elements.iter().enumerate() {
                    count += black_box(namer.next(index, element)).len();
                }
            }
            count
        });
        parts.push("read.ids", ms);
        black_box(ids);
        // 全要素のハッシュ。ID は作らない
        let (hashes, ms) = timed(|| {
            let mut count = 0u64;
            for space in &drawing.spaces {
                for element in &space.elements {
                    count ^= u64::from(black_box(Hash::element(element)).0[0]);
                }
            }
            for sheet in &drawing.sheets {
                for element in &sheet.elements {
                    count ^= u64::from(black_box(Hash::element(element)).0[0]);
                }
            }
            count
        });
        parts.push("read.hash", ms);
        black_box(hashes);
    }
    parts.print("part");
    drop(engine);

    // Session の段
    let mut session = opened(&bytes, &input)?;
    drop(bytes);
    let (summary, _) = call(
        &mut session,
        &format!(r#"{{"v":1,"op":"drawing","doc":"d",{BUDGET}}}"#),
    )?;
    let mut doc_hash = string_at(&summary, "/hash")
        .ok_or("hash がない")?
        .to_owned();
    // 要素の ID は、空間か用紙の ID の後ろに要素の分を足したもの
    let place = picked
        .seen
        .id
        .rsplit_once('/')
        .map(|(place, _)| place.to_owned())
        .unwrap_or_default();
    let [x0, y0, x1, y1] = picked.region;
    let mut element_hash = picked.seen.hash.to_string();
    let element_id = picked.seen.id.clone();
    let mut session_times = Samples { rows: Vec::new() };
    for run in 0..=runs {
        let request = format!(
            r#"{{"v":1,"op":"apply","doc":"d","hash":{},"edits":[{{"kind":"transform","id":{},"hash":{},"matrix":[1,0,1.25,0,1,-0.75]}}],{BUDGET}}}"#,
            quoted(&doc_hash),
            quoted(&element_id),
            quoted(&element_hash)
        );
        let (applied, ms) = timed(|| call(&mut session, &request));
        let (result, blobs) = applied?;
        black_box(blobs);
        session_times.push(if run == 0 { "apply.first" } else { "apply" }, ms);
        doc_hash = string_at(&result, "/hash").ok_or("hash がない")?.to_owned();
        element_hash = string_at(&result, "/applied/0/hash")
            .ok_or("要素のハッシュがない")?
            .to_owned();
        if run == 0 {
            continue;
        }
        let page = format!(
            r#"{{"v":1,"op":"entities","doc":"d","fields":["hash"],"limit":1000,{BUDGET}}}"#
        );
        let (page, ms) = timed(|| call(&mut session, &page));
        black_box(page?);
        session_times.push("entities.page_after_apply", ms);
        let (page, ms) = timed(|| {
            call(
                &mut session,
                &format!(
                    r#"{{"v":1,"op":"entities","doc":"d","fields":["hash"],"limit":1000,{BUDGET}}}"#
                ),
            )
        });
        black_box(page?);
        session_times.push("entities.page_again", ms);
        let select = format!(
            r#"{{"v":1,"op":"entities","doc":"d","place":{},"region":[{},{},{},{}],"fields":["kind","layer","hash","geometry"],{BUDGET}}}"#,
            quoted(&place),
            x0 - 1e-3,
            y0 - 1e-3,
            x1 + 1e-3,
            y1 + 1e-3
        );
        let (selected, ms) = timed(|| call(&mut session, &select));
        black_box(selected?);
        session_times.push("entities.select", ms);
        let (summary, ms) = timed(|| {
            call(
                &mut session,
                &format!(r#"{{"v":1,"op":"drawing","doc":"d",{BUDGET}}}"#),
            )
        });
        black_box(summary?);
        session_times.push("drawing", ms);
    }
    session_times.print("session");
    Ok(())
}

/// IFC の `building_apply` と続く読み取りを測る。動かすのは、最後の壁の名前を変える属性の変更の 1 件
fn measure_ifc(path: &str, runs: usize) -> Result<(), String> {
    use zumen_building::Hash as BuildingHash;
    use zumen_ifc::{Edit as IfcEdit, Ifc, IfcLive, RootAttribute};
    use zumen_sdk::{Codec, Lift};

    let bytes = std::fs::read(path).map_err(|error| format!("{path} を読めない: {error}"))?;
    let mut live = with_cx(|cx| IfcLive::open(&bytes, cx)).map_err(|error| format!("{error:?}"))?;
    let (wall, instance, global_id, count) = {
        let building = live.building();
        let wall = building
            .components
            .class
            .iter()
            .filter(|(_, class)| class.name == "IfcWall")
            .map(|(element, _)| element)
            .last()
            .ok_or("壁がない")?;
        let source = building.element(wall).ok_or("壁がない")?.source();
        (
            wall,
            source.instance.ok_or("壁のインスタンス番号がない")?,
            source.global_id.clone().ok_or("壁の GlobalId がない")?,
            building.elements().len(),
        )
    };
    let first_hash = BuildingHash::element(live.building(), wall).ok_or("壁のハッシュがない")?;
    println!("input\t{path}\t{}\t{count}\t{global_id}", bytes.len());

    let mut parts = Samples { rows: Vec::new() };
    for run in 0..runs {
        let edits = [IfcEdit::Attribute {
            element: instance,
            attribute: RootAttribute::Name,
            value: Some(format!("Wall {run}")),
        }];
        let (applied, ms) = timed(|| with_cx(|cx| live.apply(&edits, b"session-apply", cx)));
        applied.map_err(|error| format!("{error:?}"))?;
        parts.push("engine.apply", ms);
        let (saved, ms) = timed(|| with_cx(|cx| live.save_spf(cx)));
        let saved = saved.map_err(|error| format!("{error:?}"))?;
        parts.push("engine.save_spf", ms);
        let (hash, ms) = timed(|| with_cx(|cx| BuildingHash::document_checked(&saved, cx)));
        black_box(hash.map_err(|stop| format!("{stop:?}"))?);
        parts.push("hash.document", ms);
        // `building::finish` が保存したバイト列から作り直す分
        let (file, ms) = timed(|| with_cx(|cx| Ifc::read(&saved, cx)));
        let file = file.map_err(|error| format!("{error:?}"))?;
        parts.push("reread.read", ms);
        let (building, ms) =
            timed(|| with_cx(|cx| Lift::<zumen_building::Building>::lift(&file, cx)));
        let building = building.map_err(|error| format!("{error:?}"))?;
        parts.push("reread.lift", ms);
        let (hashes, ms) = timed(|| {
            building
                .elements()
                .iter()
                .enumerate()
                .filter_map(|(index, _)| {
                    let element = zumen_building::ElementRef(u32::try_from(index).ok()?);
                    BuildingHash::element(&building, element)
                })
                .count()
        });
        black_box(hashes);
        parts.push("read.element_hashes", ms);
    }
    parts.print("part");
    drop(live);

    let input = Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("ファイル名がない")?;
    let mut session = opened(&bytes, input)?;
    let mut doc_hash = BuildingHash::document(&bytes).to_string();
    let mut element_hash = first_hash.to_string();
    drop(bytes);
    let mut session_times = Samples { rows: Vec::new() };
    for run in 0..=runs {
        let request = format!(
            r#"{{"v":1,"op":"building_apply","doc":"d","hash":{},"edits":[{{"kind":"attribute","id":{},"hash":{},"attribute":"name","value":{}}}],{BUDGET}}}"#,
            quoted(&doc_hash),
            quoted(&global_id),
            quoted(&element_hash),
            quoted(&format!("Session {run}"))
        );
        let (applied, ms) = timed(|| call(&mut session, &request));
        let (result, blobs) = applied?;
        black_box(blobs);
        session_times.push(
            if run == 0 {
                "building_apply.first"
            } else {
                "building_apply"
            },
            ms,
        );
        doc_hash = string_at(&result, "/hash").ok_or("hash がない")?.to_owned();
        element_hash = string_at(&result, "/applied/0/hash")
            .ok_or("要素のハッシュがない")?
            .to_owned();
        if run == 0 {
            continue;
        }
        let page = format!(
            r#"{{"v":1,"op":"building_elements","doc":"d","components":["identity"],"limit":1000,{BUDGET}}}"#
        );
        let (page, ms) = timed(|| call(&mut session, &page));
        black_box(page?);
        session_times.push("building_elements.page", ms);
        let (summary, ms) = timed(|| {
            call(
                &mut session,
                &format!(r#"{{"v":1,"op":"building","doc":"d",{BUDGET}}}"#),
            )
        });
        black_box(summary?);
        session_times.push("building", ms);
    }
    session_times.print("session");
    Ok(())
}

const USAGE: &str =
    "使い方: session-apply grow <土台> <出力> <件数> | session-apply measure <図面> [--runs N]";

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("grow") => {
            let [_, base, out, count] = args.as_slice() else {
                return Err(USAGE.to_owned());
            };
            let count = count
                .parse()
                .map_err(|_| format!("件数を読めない: {count}"))?;
            grow(base, out, count)
        }
        Some("measure") => {
            let path = args.get(1).ok_or(USAGE)?;
            let runs = match args.iter().position(|arg| arg == "--runs") {
                Some(at) => args
                    .get(at + 1)
                    .and_then(|runs| runs.parse().ok())
                    .ok_or(USAGE)?,
                None => 7,
            };
            if extension(path)? == "ifc" {
                measure_ifc(path, runs)
            } else {
                measure(path, runs)
            }
        }
        _ => Err(USAGE.to_owned()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
