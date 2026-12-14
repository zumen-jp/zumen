//! コアの常駐文書エンジンを、形式別の逐次 apply と照合し、速さを測る。
//! 試作の Document は使わず、AcadLive・JwwLive・SxfLive の公開入口を呼ぶ。

use std::hint::black_box;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use zumen_acad::{AcadLive, Dwg, DwgFile, Dxf, DxfFile};
use zumen_base::{Budget, CancelToken, Cx, Diagnostic, Diagnostics, Kind, Limit, Limits};
use zumen_drawing::{
    Affine, Applied, Changes, Drawing2D, Edit, Hash, Origin, Position, Seen, Shape, id,
};
use zumen_jww::{Jww, JwwFile, JwwLive};
use zumen_sdk::{Apply, Codec, Error, Lift};
use zumen_sxf::{Sxf, SxfFile, SxfLive};

#[path = "pure_diff.rs"]
mod pure_diff;

struct Probe<T> {
    result: Result<T, Error>,
    diagnostics: Vec<Diagnostic>,
    used: Vec<u64>,
    micros: f64,
}

fn probe<T>(decoded_mib: u64, call: impl FnOnce(&mut Cx<'_>) -> Result<T, Error>) -> Probe<T> {
    let bytes_limit = Limit::Finite(decoded_mib.saturating_mul(1024 * 1024));
    let limits = Limits::default()
        .with(Kind::DecodedBytes, bytes_limit)
        .with(Kind::ModelBytes, bytes_limit);
    let mut budget = Budget::new(limits);
    let mut diagnostics = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diagnostics, &cancel);
    #[allow(
        clippy::disallowed_methods,
        reason = "測定用の実行入口で経過時間を測る"
    )]
    let start = Instant::now();
    let result = call(&mut cx);
    let micros = start.elapsed().as_secs_f64() * 1e6;
    Probe {
        result,
        diagnostics: diagnostics.iter().cloned().collect(),
        used: Kind::ALL.iter().map(|&kind| budget.used(kind)).collect(),
        micros,
    }
}

fn required<T>(probe: Probe<T>, operation: &str) -> Result<T, String> {
    probe.result.map_err(|error| {
        format!(
            "{operation}: {error:?}, diagnostics={:?}, used={:?}",
            probe.diagnostics, probe.used
        )
    })
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    applied: Vec<Applied>,
    header_changed: Option<bool>,
}

enum Current {
    Dxf(DxfFile),
    Dwg(DwgFile),
    Jww(JwwFile),
    Sxf(SxfFile),
}

impl Current {
    fn open(extension: &str, bytes: &[u8], cx: &mut Cx<'_>) -> Result<Self, Error> {
        match extension {
            "dxf" => Dxf::read(bytes, cx).map(Self::Dxf),
            "dwg" => Dwg::read(bytes, cx).map(Self::Dwg),
            "jww" => Jww::read(bytes, cx).map(Self::Jww),
            _ => Sxf::read(bytes, cx).map(Self::Sxf),
        }
    }

    fn drawing(&self, cx: &mut Cx<'_>) -> Result<Drawing2D, Error> {
        match self {
            Self::Dxf(file) => file.lift(cx),
            Self::Dwg(file) => file.lift(cx),
            Self::Jww(file) => file.lift(cx),
            Self::Sxf(file) => file.lift(cx),
        }
    }

    fn apply(&mut self, changes: &Changes, cx: &mut Cx<'_>) -> Result<Outcome, Error> {
        match self {
            Self::Dxf(file) => file.apply(changes, cx).map(|applied| Outcome {
                applied,
                header_changed: None,
            }),
            Self::Dwg(file) => file.apply(changes, cx).map(|applied| Outcome {
                applied,
                header_changed: None,
            }),
            Self::Jww(file) => file.apply(changes, cx).map(|(applied, changed)| Outcome {
                applied,
                header_changed: Some(changed),
            }),
            Self::Sxf(file) => file.apply(changes, cx).map(|applied| Outcome {
                applied,
                header_changed: None,
            }),
        }
    }

    fn save(&self, cx: &mut Cx<'_>) -> Result<Vec<u8>, Error> {
        let mut out = Vec::new();
        match self {
            Self::Dxf(file) => Dxf::write(file, &mut out, cx)?,
            Self::Dwg(file) => Dwg::write(file, &mut out, cx)?,
            Self::Jww(file) => Jww::write(file, &mut out, cx)?,
            Self::Sxf(file) => Sxf::write(file, &mut out, cx)?,
        }
        Ok(out)
    }
}

enum Live {
    Acad(Box<AcadLive>),
    Jww(Box<JwwLive>),
    Sxf(Box<SxfLive>),
}

impl Live {
    fn open(extension: &str, bytes: &[u8], threads: usize, cx: &mut Cx<'_>) -> Result<Self, Error> {
        match extension {
            "dxf" | "dwg" => AcadLive::open_with_threads(bytes, threads, cx)
                .map(Box::new)
                .map(Self::Acad),
            "jww" => JwwLive::open_with_threads(bytes, threads, cx)
                .map(Box::new)
                .map(Self::Jww),
            _ => SxfLive::open_with_threads(bytes, threads, cx)
                .map(Box::new)
                .map(Self::Sxf),
        }
    }

    fn drawing(&self, cx: &mut Cx<'_>) -> Result<Drawing2D, Error> {
        match self {
            Self::Acad(live) => live.drawing(cx),
            Self::Jww(live) => live.drawing(cx),
            Self::Sxf(live) => live.drawing(cx),
        }
    }

    fn apply(&mut self, changes: &Changes, cx: &mut Cx<'_>) -> Result<Outcome, Error> {
        match self {
            Self::Acad(live) => live.apply(changes, cx).map(|applied| Outcome {
                applied,
                header_changed: None,
            }),
            Self::Jww(live) => live.apply(changes, cx).map(|(applied, changed)| Outcome {
                applied,
                header_changed: Some(changed),
            }),
            Self::Sxf(live) => live.apply(changes, cx).map(|applied| Outcome {
                applied,
                header_changed: None,
            }),
        }
    }

    fn undo(&mut self, cx: &mut Cx<'_>) -> Result<bool, Error> {
        match self {
            Self::Acad(live) => live.undo(cx),
            Self::Jww(live) => live.undo(cx),
            Self::Sxf(live) => live.undo(cx),
        }
    }

    fn redo(&mut self, cx: &mut Cx<'_>) -> Result<bool, Error> {
        match self {
            Self::Acad(live) => live.redo(cx),
            Self::Jww(live) => live.redo(cx),
            Self::Sxf(live) => live.redo(cx),
        }
    }

    fn save(&self, cx: &mut Cx<'_>) -> Result<Vec<u8>, Error> {
        match self {
            Self::Acad(live) => live.save(cx),
            Self::Jww(live) => live.save(cx),
            Self::Sxf(live) => live.save(cx),
        }
    }

    fn save_compact(&self, cx: &mut Cx<'_>) -> Result<Vec<u8>, Error> {
        match self {
            Self::Acad(live) => live.save_compact(cx),
            Self::Jww(live) => live.save(cx),
            Self::Sxf(live) => live.save(cx),
        }
    }

    fn select(&self, target: &Target, cx: &mut Cx<'_>) -> Result<usize, Error> {
        match self {
            Self::Acad(live) => {
                let mut rows = Vec::new();
                live.select_rect(target.query, &mut rows);
                Ok(rows.len())
            }
            Self::Jww(live) => match target.origin {
                Origin::Space(space) => live
                    .select_in_space(space, target.query, cx)
                    .map(|rows| rows.len()),
                _ => live.select_sheet(target.query, cx).map(|rows| rows.len()),
            },
            Self::Sxf(live) => Ok(match target.origin {
                Origin::Space(space) => live.select_in_space(space, target.query).len(),
                _ => live.select_sheet(target.query).len(),
            }),
        }
    }

    fn live_count(&self) -> u32 {
        match self {
            Self::Acad(live) => live.live_count(),
            Self::Jww(live) => live.live_count(),
            Self::Sxf(live) => live.live_count(),
        }
    }
}

struct Target {
    seen: Seen,
    origin: Origin,
    query: [f64; 4],
}

fn query<P>(shape: &Shape<P>, xy: impl Fn(&P) -> [f64; 2]) -> Option<[f64; 4]> {
    if let Shape::Line { start, end } = shape {
        let [x0, y0] = xy(start);
        let [x1, y1] = xy(end);
        return Some([x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)]);
    }
    let point = match shape {
        Shape::Circle { center, .. } => center,
        Shape::Point(point) => &point.position,
        Shape::Polyline(line) => &line.vertices.first()?.point,
        _ => return None,
    };
    let [x, y] = xy(point);
    Some([x, y, x, y])
}

fn fallback_query<P>(shape: &Shape<P>, xy: impl Fn(&P) -> [f64; 2]) -> Option<[f64; 4]> {
    let point = match shape {
        Shape::Symbol(symbol) => &symbol.position,
        Shape::Curve(zumen_drawing::Edge::Arc { center, .. }) => center,
        Shape::Text(text) => match &text.placement {
            zumen_drawing::Placement::Anchor { point, .. } => point,
            zumen_drawing::Placement::Between { first, .. } => first,
        },
        _ => return None,
    };
    let [x, y] = xy(point);
    Some([x, y, x, y])
}

fn target(drawing: &Drawing2D) -> Result<Target, String> {
    let desired = drawing
        .spaces
        .first()
        .map(|space| Origin::Space(space.id))
        .or_else(|| drawing.sheets.first().map(|sheet| Origin::Sheet(sheet.id)));
    let mut found = None;
    let mut fallback = None;
    id::each_element(drawing, |position, name, element| {
        let primary = match element {
            id::Found::Model(element) => query(&element.shape, |point| [point.x, point.y]),
            id::Found::Paper(element) => query(&element.shape, |point| [point.x, point.y]),
        };
        let secondary = if primary.is_none() {
            match element {
                id::Found::Model(element) => {
                    fallback_query(&element.shape, |point| [point.x, point.y])
                }
                id::Found::Paper(element) => {
                    fallback_query(&element.shape, |point| [point.x, point.y])
                }
            }
        } else {
            None
        };
        let origin = match position {
            Position::Model { space, .. }
                if drawing.spaces.iter().any(|model| model.id == space) =>
            {
                Some(Origin::Space(space))
            }
            Position::Paper { sheet, .. } => Some(Origin::Sheet(sheet)),
            _ => None,
        };
        if let Some(origin) = origin
            && Some(origin) == desired
        {
            if let Some(query) = primary {
                found = Some(Target {
                    seen: Seen {
                        id: name,
                        hash: element.hash(),
                    },
                    origin,
                    query,
                });
            } else if let Some(query) = secondary {
                fallback = Some(Target {
                    seen: Seen {
                        id: name,
                        hash: element.hash(),
                    },
                    origin,
                    query,
                });
            }
        }
        Ok::<_, String>(())
    })?;
    found
        .or(fallback)
        .ok_or_else(|| "最初の空間か用紙に、対象の要素が見つからない".to_owned())
}

fn identities(drawing: &Drawing2D) -> Vec<(String, Hash)> {
    let mut values = Vec::new();
    let result: Result<(), std::convert::Infallible> =
        id::each_element(drawing, |_, name, element| {
            values.push((name, element.hash()));
            Ok(())
        });
    match result {
        Ok(()) => values,
        Err(never) => match never {},
    }
}

fn check(label: &str, equal: bool, failed: &mut usize) {
    println!("check\t{label}\t{}", if equal { "pass" } else { "FAIL" });
    if !equal {
        *failed += 1;
    }
}

fn same_model(
    label: &str,
    actual: &Probe<Drawing2D>,
    expected: &Probe<Drawing2D>,
    failed: &mut usize,
) {
    check(
        &format!("{label}.model"),
        actual.result == expected.result && actual.result.is_ok(),
        failed,
    );
    check(
        &format!("{label}.diagnostics"),
        actual.diagnostics == expected.diagnostics,
        failed,
    );
    if let (Ok(left), Ok(right)) = (&actual.result, &expected.result) {
        check(
            &format!("{label}.ids_hashes"),
            identities(left) == identities(right),
            failed,
        );
    }
}

fn record(
    dir: Option<&Path>,
    label: &str,
    bytes: &[u8],
    state: &Probe<Drawing2D>,
) -> Result<(), String> {
    let Some(dir) = dir else {
        return Ok(());
    };
    let write = || -> io::Result<()> {
        std::fs::create_dir_all(dir)?;
        std::fs::write(dir.join(format!("{label}.bin")), bytes)?;
        let mut ids = io::BufWriter::new(std::fs::File::create(dir.join(format!("{label}.ids")))?);
        if let Ok(drawing) = &state.result {
            id::each_element(drawing, |_, name, element| {
                writeln!(ids, "{name}\t{:?}", element.hash())
            })?;
        }
        ids.flush()?;
        std::fs::write(
            dir.join(format!("{label}.diagnostics")),
            format!("{:?}\n", state.diagnostics),
        )?;
        std::fs::write(
            dir.join(format!("{label}.budget")),
            format!("{:?}\n", state.used),
        )?;
        Ok(())
    };
    write().map_err(|error| format!("検証記録の出力: {error}"))
}

fn compare(
    extension: &str,
    bytes: &[u8],
    threads: usize,
    decoded: u64,
    evidence: Option<&Path>,
) -> Result<(), String> {
    let mut failures = 0;
    let mut current = required(
        probe(decoded, |cx| Current::open(extension, bytes, cx)),
        "current.open",
    )?;
    let mut live = required(
        probe(decoded, |cx| Live::open(extension, bytes, threads, cx)),
        "live.open",
    )?;
    let before = probe(decoded, |cx| live.drawing(cx));
    let expected_before = probe(decoded, |cx| current.drawing(cx));
    same_model("initial", &before, &expected_before, &mut failures);
    let target = target(
        expected_before
            .result
            .as_ref()
            .map_err(|error| format!("drawing: {error:?}"))?,
    )?;
    let initial_save = required(probe(decoded, |cx| live.save(cx)), "initial.save")?;
    check("initial.bytes", initial_save == bytes, &mut failures);
    record(evidence, "initial", &initial_save, &before)?;
    drop(expected_before);
    let mut seen = target.seen;
    for step in 0..2 {
        let changes = Changes {
            document: None,
            edits: vec![Edit::Transform {
                target: seen,
                transform: Affine::translation(1.25, -0.75),
            }],
        };
        let expected = probe(decoded, |cx| current.apply(&changes, cx));
        let actual = probe(decoded, |cx| live.apply(&changes, cx));
        check(
            &format!("step{step}.apply"),
            actual.result == expected.result,
            &mut failures,
        );
        check(
            &format!("step{step}.apply_diagnostics"),
            actual.diagnostics == expected.diagnostics,
            &mut failures,
        );
        let applied = required(actual, "live.apply")?;
        black_box(applied);
        let applied = required(expected, "current.apply")?;
        let applied = applied.applied.first().ok_or("変更の結果がない")?;
        seen = Seen {
            id: applied.id.clone().ok_or("変更後の ID がない")?,
            hash: applied.hash.ok_or("変更後のハッシュがない")?,
        };
        let held = probe(decoded, |cx| live.drawing(cx));
        let expected_model = probe(decoded, |cx| current.drawing(cx));
        same_model(
            &format!("step{step}.held"),
            &held,
            &expected_model,
            &mut failures,
        );
        let saved = required(probe(decoded, |cx| live.save(cx)), "live.save")?;
        record(evidence, &format!("step{step}"), &saved, &held)?;
        let reference = required(probe(decoded, |cx| current.save(cx)), "current.save")?;
        check(
            &format!("step{step}.save"),
            saved == reference,
            &mut failures,
        );
        let reread = required(
            probe(decoded, |cx| Current::open(extension, &saved, cx)),
            "reread.open",
        )?;
        let reread = probe(decoded, |cx| reread.drawing(cx));
        same_model(&format!("step{step}.reread"), &held, &reread, &mut failures);
    }
    let after_save = required(probe(decoded, |cx| live.save(cx)), "after.save")?;
    let after_model = probe(decoded, |cx| live.drawing(cx));
    for _ in 0..2 {
        check(
            "undo.changed",
            required(probe(decoded, |cx| live.undo(cx)), "undo")?,
            &mut failures,
        );
    }
    let undone = probe(decoded, |cx| live.drawing(cx));
    let undone_save = required(probe(decoded, |cx| live.save(cx)), "undo.save")?;
    record(evidence, "undo", &undone_save, &undone)?;
    same_model("undo", &undone, &before, &mut failures);
    check("undo.save", undone_save == initial_save, &mut failures);
    drop(undone);
    drop(undone_save);
    drop(before);
    drop(initial_save);
    for _ in 0..2 {
        check(
            "redo.changed",
            required(probe(decoded, |cx| live.redo(cx)), "redo")?,
            &mut failures,
        );
    }
    let redone = probe(decoded, |cx| live.drawing(cx));
    let redone_save = required(probe(decoded, |cx| live.save(cx)), "redo.save")?;
    record(evidence, "redo", &redone_save, &redone)?;
    same_model("redo", &redone, &after_model, &mut failures);
    check("redo.save", redone_save == after_save, &mut failures);
    if failures == 0 {
        Ok(())
    } else {
        Err(format!("等価の検査 {failures} 件が不一致"))
    }
}

fn report(name: &str, times: &mut [f64]) {
    times.sort_by(f64::total_cmp);
    println!(
        "time\t{name}\tmedian_us={:.3}\tmin_us={:.3}\tmax_us={:.3}\truns={}",
        times[times.len() / 2],
        times[0],
        times[times.len() - 1],
        times.len()
    );
}

fn measure(
    extension: &str,
    bytes: &[u8],
    threads: usize,
    runs: usize,
    decoded: u64,
) -> Result<(), String> {
    let file = required(
        probe(decoded, |cx| Current::open(extension, bytes, cx)),
        "current.open",
    )?;
    let drawing = required(probe(decoded, |cx| file.drawing(cx)), "current.drawing")?;
    let target = target(&drawing)?;
    drop(drawing);
    drop(file);
    let changes = Changes {
        document: None,
        edits: vec![Edit::Transform {
            target: target.seen.clone(),
            transform: Affine::translation(1.25, -0.75),
        }],
    };
    let mut open = Vec::new();
    let mut show = Vec::new();
    for _ in 0..runs {
        let opened = probe(decoded, |cx| Live::open(extension, bytes, threads, cx));
        open.push(opened.micros);
        drop(required(opened, "live.open")?);
        let shown = probe(decoded, |cx| {
            let file = Current::open(extension, bytes, cx)?;
            let drawing = file.drawing(cx)?;
            zumen_scene::build(
                &drawing,
                &zumen_scene::Options {
                    origin: target.origin,
                    tolerance: None,
                    print: false,
                    region: None,
                    palette: Default::default(),
                    chunking: zumen_scene::Chunking::PROVISIONAL,
                },
                cx,
            )
            .map_err(|(stop, _)| Error::Stopped(stop))
        });
        show.push(shown.micros);
        black_box(required(shown, "current.show")?);
    }
    report("live.open_display", &mut open);
    report("current.read_lift_scene", &mut show);
    println!(
        "ratio\tlive/current\t{:.6}",
        open[open.len() / 2] / show[show.len() / 2]
    );
    let mut live = required(
        probe(decoded, |cx| Live::open(extension, bytes, threads, cx)),
        "live.open",
    )?;
    println!("rows\t{}", live.live_count());
    let mut apply = Vec::new();
    let mut select = Vec::new();
    let mut undo = Vec::new();
    for _ in 0..runs {
        let selected = probe(decoded, |cx| live.select(&target, cx));
        select.push(selected.micros);
        let count = required(selected, "select")?;
        if count == 0 {
            return Err("選択の範囲に対象がない".to_owned());
        }
        black_box(count);
        let edited = probe(decoded, |cx| live.apply(&changes, cx));
        apply.push(edited.micros);
        black_box(required(edited, "apply")?);
        let undone = probe(decoded, |cx| live.undo(cx));
        undo.push(undone.micros);
        if !required(undone, "undo")? {
            return Err("取り消しの履歴がない".to_owned());
        }
    }
    report("commit", &mut apply);
    report("select", &mut select);
    report("undo", &mut undo);
    Ok(())
}

fn strip_bytes(source: &mut zumen_base::Ref) {
    let mut next = zumen_base::Ref::default();
    if let Some(id) = source.id() {
        next = next.with_id(id);
    }
    if let Some(record) = source.record() {
        next = next.with_record(record);
    }
    if let Some(key) = source.key() {
        next = next.with_key(key);
    }
    *source = next;
}

fn without_byte_offsets(mut drawing: Drawing2D) -> Drawing2D {
    for space in &mut drawing.spaces {
        for el in &mut space.elements {
            strip_bytes(&mut el.source);
        }
    }
    for sheet in &mut drawing.sheets {
        strip_bytes(&mut sheet.source);
        for el in &mut sheet.elements {
            strip_bytes(&mut el.source);
        }
        for view in &mut sheet.views {
            strip_bytes(&mut view.source);
        }
    }
    for layer in &mut drawing.layers {
        strip_bytes(&mut layer.source);
    }
    for lt in &mut drawing.line_types {
        strip_bytes(&mut lt.source);
    }
    for ds in &mut drawing.dimension_styles {
        strip_bytes(&mut ds.source);
    }
    for ts in &mut drawing.text_styles {
        strip_bytes(&mut ts.source);
    }
    for sym in &mut drawing.symbols {
        strip_bytes(&mut sym.source);
        for el in &mut sym.space.elements {
            strip_bytes(&mut el.source);
        }
    }
    drawing
}

fn same_semantic_model(
    label: &str,
    actual: &Probe<Drawing2D>,
    expected: &Probe<Drawing2D>,
    failed: &mut usize,
) {
    let model_eq = match (&actual.result, &expected.result) {
        (Ok(left), Ok(right)) => {
            without_byte_offsets(left.clone()) == without_byte_offsets(right.clone())
        }
        _ => false,
    };
    check(&format!("{label}.model"), model_eq, failed);
    check(
        &format!("{label}.diagnostics"),
        actual.diagnostics == expected.diagnostics,
        failed,
    );
    if let (Ok(left), Ok(right)) = (&actual.result, &expected.result) {
        check(
            &format!("{label}.ids_hashes"),
            identities(left) == identities(right),
            failed,
        );
    }
}

fn compare_save_compact(
    extension: &str,
    bytes: &[u8],
    threads: usize,
    decoded: u64,
    evidence: Option<&Path>,
) -> Result<(), String> {
    let mut failures = 0;
    let mut live = required(
        probe(decoded, |cx| Live::open(extension, bytes, threads, cx)),
        "live.open",
    )?;
    let before = probe(decoded, |cx| live.drawing(cx));
    let target = target(
        before
            .result
            .as_ref()
            .map_err(|error| format!("drawing: {error:?}"))?,
    )?;
    let initial_compact = required(
        probe(decoded, |cx| live.save_compact(cx)),
        "initial.save_compact",
    )?;
    check(
        "initial.compact_bytes",
        initial_compact == bytes,
        &mut failures,
    );
    record(evidence, "initial", &initial_compact, &before)?;

    let mut seen = target.seen;
    for step in 0..2 {
        let changes = Changes {
            document: None,
            edits: vec![Edit::Transform {
                target: seen,
                transform: Affine::translation(1.25, -0.75),
            }],
        };
        let applied = required(probe(decoded, |cx| live.apply(&changes, cx)), "live.apply")?;
        let first = applied.applied.first().ok_or("変更の結果がない")?;
        seen = Seen {
            id: first.id.clone().ok_or("変更後の ID がない")?,
            hash: first.hash.ok_or("変更後のハッシュがない")?,
        };
        let held = probe(decoded, |cx| live.drawing(cx));
        let full_saved = required(probe(decoded, |cx| live.save(cx)), "live.save")?;
        let compact_saved = required(
            probe(decoded, |cx| live.save_compact(cx)),
            "live.save_compact",
        )?;
        record(evidence, &format!("step{step}"), &compact_saved, &held)?;

        let reread_full = required(
            probe(decoded, |cx| Current::open(extension, &full_saved, cx)),
            "reread_full.open",
        )?;
        let reread_full_model = probe(decoded, |cx| reread_full.drawing(cx));
        let reread_compact = required(
            probe(decoded, |cx| Current::open(extension, &compact_saved, cx)),
            "reread_compact.open",
        )?;
        let reread_compact_model = probe(decoded, |cx| reread_compact.drawing(cx));
        same_semantic_model(
            &format!("step{step}.compact_vs_full"),
            &reread_compact_model,
            &reread_full_model,
            &mut failures,
        );
        same_semantic_model(
            &format!("step{step}.compact_vs_held"),
            &reread_compact_model,
            &held,
            &mut failures,
        );
    }

    let after_compact = required(
        probe(decoded, |cx| live.save_compact(cx)),
        "after.save_compact",
    )?;
    let after_model = probe(decoded, |cx| live.drawing(cx));
    for _ in 0..2 {
        check(
            "undo.changed",
            required(probe(decoded, |cx| live.undo(cx)), "undo")?,
            &mut failures,
        );
    }
    let undone = probe(decoded, |cx| live.drawing(cx));
    let undone_compact = required(
        probe(decoded, |cx| live.save_compact(cx)),
        "undo.save_compact",
    )?;
    record(evidence, "undo", &undone_compact, &undone)?;
    same_model("undo", &undone, &before, &mut failures);
    check(
        "undo.save_compact",
        undone_compact == initial_compact,
        &mut failures,
    );

    for _ in 0..2 {
        check(
            "redo.changed",
            required(probe(decoded, |cx| live.redo(cx)), "redo")?,
            &mut failures,
        );
    }
    let redone = probe(decoded, |cx| live.drawing(cx));
    let redone_compact = required(
        probe(decoded, |cx| live.save_compact(cx)),
        "redo.save_compact",
    )?;
    record(evidence, "redo", &redone_compact, &redone)?;
    same_model("redo", &redone, &after_model, &mut failures);
    check(
        "redo.save_compact",
        redone_compact == after_compact,
        &mut failures,
    );
    if failures == 0 {
        Ok(())
    } else {
        Err(format!("追記保存の等価検査 {failures} 件が不一致"))
    }
}

fn measure_save_compact(
    extension: &str,
    bytes: &[u8],
    threads: usize,
    runs: usize,
    decoded: u64,
) -> Result<(), String> {
    let mut open_times = Vec::with_capacity(runs);
    for _ in 0..runs {
        let opened = probe(decoded, |cx| Live::open(extension, bytes, threads, cx));
        open_times.push(opened.micros);
        drop(required(opened, "live.open")?);
    }
    report("live.open_display", &mut open_times);

    let mut live = required(
        probe(decoded, |cx| Live::open(extension, bytes, threads, cx)),
        "live.open",
    )?;
    println!("rows\t{}", live.live_count());
    let drawing = required(probe(decoded, |cx| live.drawing(cx)), "live.drawing")?;
    let target = target(&drawing)?;
    drop(drawing);

    let changes = Changes {
        document: None,
        edits: vec![Edit::Transform {
            target: target.seen,
            transform: Affine::translation(1.25, -0.75),
        }],
    };
    let _ = required(probe(decoded, |cx| live.apply(&changes, cx)), "live.apply")?;

    let mut full_times = Vec::with_capacity(runs);
    let mut compact_times = Vec::with_capacity(runs);
    let mut full_len = 0usize;
    let mut compact_len = 0usize;
    for _ in 0..runs {
        let full = probe(decoded, |cx| live.save(cx));
        full_times.push(full.micros);
        full_len = required(full, "live.save")?.len();

        let compact = probe(decoded, |cx| live.save_compact(cx));
        compact_times.push(compact.micros);
        compact_len = required(compact, "live.save_compact")?.len();
    }
    report("live.save", &mut full_times);
    report("live.save_compact", &mut compact_times);
    let full_med = full_times[full_times.len() / 2];
    let compact_med = compact_times[compact_times.len() / 2];
    println!(
        "ratio\tsave_compact/save\t{:.6}\tspeedup={:.2}x\tsave_bytes={full_len}\tcompact_bytes={compact_len}",
        compact_med / full_med,
        full_med / compact_med
    );
    Ok(())
}

fn write_compact_sample(input: &Path, output: &Path, decoded: u64) -> Result<(), String> {
    let bytes = std::fs::read(input).map_err(|e| format!("{}: {e}", input.display()))?;
    let mut live = required(
        probe(decoded, |cx| AcadLive::open_with_threads(&bytes, 1, cx)),
        "live.open",
    )?;
    let before = required(probe(decoded, |cx| live.drawing(cx)), "live.drawing")?;
    let target = target(&before)?;
    let target_id = target.seen.id.clone();

    let mut seen = target.seen;
    for (dx, dy) in [(1.25, -0.75), (2.5, 1.5)] {
        let changes = Changes {
            document: None,
            edits: vec![Edit::Transform {
                target: seen,
                transform: Affine::translation(dx, dy),
            }],
        };
        let applied = required(probe(decoded, |cx| live.apply(&changes, cx)), "live.apply")?;
        let first = applied.first().ok_or("変更結果がない")?;
        seen = Seen {
            id: first.id.clone().ok_or("変更後 ID がない")?,
            hash: first.hash.ok_or("変更後ハッシュがない")?,
        };
    }
    let full = required(probe(decoded, |cx| live.save(cx)), "live.save")?;
    let compact = required(
        probe(decoded, |cx| live.save_compact(cx)),
        "live.save_compact",
    )?;
    let full_model = required(
        probe(decoded, |cx| Dwg::read(&full, cx)?.lift(cx)),
        "reread.full",
    )?;
    let compact_model = required(
        probe(decoded, |cx| Dwg::read(&compact, cx)?.lift(cx)),
        "reread.compact",
    )?;
    if without_byte_offsets(full_model) != without_byte_offsets(compact_model.clone()) {
        return Err("write-compact: 再読モデルが全体保存と不一致".to_owned());
    }
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(output, &compact).map_err(|e| format!("{}: {e}", output.display()))?;

    let mut summary = String::new();
    let _: Result<(), std::convert::Infallible> =
        id::each_element(&compact_model, |_, name, elem| {
            if name == target_id
                && let id::Found::Model(el) = elem
            {
                summary = format!("{:?}", el.shape);
            }
            Ok(())
        });
    println!(
        "written\t{}\tbytes={}\ttarget={target_id}\tshape={summary}",
        output.display(),
        compact.len()
    );
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() >= 2 && args[0] == "generate-pure-diff" {
        let out_dir = Path::new(&args[1]);
        let counts: Vec<usize> = if args.len() == 2 {
            vec![10_000, 100_000, 1_000_000]
        } else {
            args[2..]
                .iter()
                .map(|s| s.parse::<usize>().map_err(|_| "件数は正の整数".to_owned()))
                .collect::<Result<_, _>>()?
        };
        return pure_diff::generate(out_dir, &counts);
    }
    if args.len() == 3 && args[0] == "write-compact" {
        return write_compact_sample(Path::new(&args[1]), Path::new(&args[2]), 16 * 1024);
    }
    if args.len() < 2 || !args.len().is_multiple_of(2) {
        return Err("使い方: core-live compare|measure|open <公開または合成の図面> [--threads 数] [--runs 数] [--decoded-mib 数] [--evidence-dir フォルダー] [--scenario default|pure-diff|save-compact|row-rereads|symbol-rereads]".to_owned());
    }
    let mut threads = 1;
    let mut runs = 7;
    let mut decoded = 16 * 1024;
    let mut evidence = None;
    let mut scenario = "default";
    for option in args[2..].as_chunks::<2>().0 {
        match option[0].as_str() {
            "--threads" => threads = option[1].parse().map_err(|_| "threads は正の整数")?,
            "--runs" => runs = option[1].parse().map_err(|_| "runs は正の整数")?,
            "--decoded-mib" => decoded = option[1].parse().map_err(|_| "decoded-mib は正の整数")?,
            "--evidence-dir" => evidence = Some(std::path::PathBuf::from(&option[1])),
            "--scenario" => scenario = option[1].as_str(),
            _ => return Err(format!("知らない引数: {}", option[0])),
        }
    }
    if threads == 0 || runs == 0 || decoded == 0 {
        return Err("設定値は正の整数にする".to_owned());
    }
    if !matches!(
        scenario,
        "default" | "pure-diff" | "save-compact" | "row-rereads" | "symbol-rereads"
    ) {
        return Err(format!("知らない scenario: {scenario}"));
    }
    let path = Path::new(&args[1]);
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .ok_or("拡張子がない")?
        .to_ascii_lowercase();
    if !["dxf", "dwg", "jww", "sfc", "p21"].contains(&extension.as_str()) {
        return Err("対応する拡張子は dxf / dwg / jww / sfc / p21".to_owned());
    }
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    println!(
        "input\t{}\tbytes={}\tthreads={threads}\tdecoded_mib={decoded}\tscenario={scenario}",
        path.display(),
        bytes.len()
    );
    match (args[0].as_str(), scenario) {
        ("measure", "row-rereads" | "symbol-rereads")
            if matches!(extension.as_str(), "dxf" | "dwg") =>
        {
            pure_diff::measure_rereads(&bytes, threads, runs, decoded, scenario == "symbol-rereads")
        }
        (_, "row-rereads" | "symbol-rereads") => {
            Err("読み直し回数は DXF・DWG の measure で測る".to_owned())
        }
        ("compare", "pure-diff") => {
            let evidence = evidence.map(|dir| dir.join(path.file_stem().unwrap_or_default()));
            pure_diff::compare(&extension, &bytes, threads, decoded, evidence.as_deref())
        }
        ("compare", "save-compact") => {
            let evidence = evidence.map(|dir| dir.join(path.file_stem().unwrap_or_default()));
            compare_save_compact(&extension, &bytes, threads, decoded, evidence.as_deref())
        }
        ("compare", _) => {
            let evidence = evidence.map(|dir| dir.join(path.file_stem().unwrap_or_default()));
            compare(&extension, &bytes, threads, decoded, evidence.as_deref())
        }
        ("measure", "pure-diff") => pure_diff::measure(&extension, &bytes, threads, runs, decoded),
        ("measure", "save-compact") => {
            measure_save_compact(&extension, &bytes, threads, runs, decoded)
        }
        ("measure", _) => measure(&extension, &bytes, threads, runs, decoded),
        ("open", _) => {
            let live = required(
                probe(decoded, |cx| Live::open(&extension, &bytes, threads, cx)),
                "live.open",
            )?;
            drop(bytes);
            println!(
                "ready\tpid={}\trows={}",
                // WASI には pid がなく、std::process::id は panic する
                if cfg!(target_os = "wasi") { 0 } else { std::process::id() },
                live.live_count()
            );
            io::stdout().flush().map_err(|error| error.to_string())?;
            let mut line = String::new();
            io::stdin()
                .read_line(&mut line)
                .map_err(|error| error.to_string())?;
            black_box(live);
            Ok(())
        }
        _ => Err("操作は compare / measure / open".to_owned()),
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
