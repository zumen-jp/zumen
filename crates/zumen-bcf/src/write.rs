//! レビューの文書を bcfzip に書く

use zumen_base::{Diagnostic, Kind, codes};
use zumen_review::{
    Clip, Comment, LengthUnit, Location, Place, Projection, Reference, Review, Topic,
};
use zumen_sdk::{Cx, Error};
use zumen_xml::Element;

use crate::read::{self, guid};
use crate::xml::{Writer, Xml};
use crate::{Bcf, Edition, Folder, Options, from_meters, to_meters, unit_unsupported};

/// 縦横比が未指定のカメラを BCF 3.0 へ書くときの既定値（BCF 2.1 のリーダーの既定と同じ 1）
const ASPECT_RATIO: f64 = 1.0;

fn work(cx: &mut Cx) -> Result<(), Error> {
    cx.check(Kind::Work, 1).map_err(|stop| {
        cx.report(stop.to_diagnostic());
        Error::Stopped(stop)
    })
}

/// レビューの文書を bcfzip に書く。バージョンは `options.version` で、なければ `original` のバージョンか 3.0。
///
/// - `original` のバージョンと違うバージョンでは書かず、`bcf.conversion.unsupported` で失敗する。バージョンの間で、写さない要素の形が違うため。
/// - `options.target` を対象にした 3D の場所を viewpoint にする。2D の場所・ほかの対象の場所・カメラのない場所と
///   図形は書かずに診断する。
/// - 要素の参照は、IFC の GlobalId（22 字）の ID だけを書く。ほかの ID（`i` と番号）は除いて診断する。
/// - `original` に同じ Guid の topic があり、写した指摘が同じなら、フォルダーを元のバイト列のまま書く。変えた
///   topic でも、レビューの文書に写さない要素と、知らない要素・属性は、元の topic から写す。
///   元の markup が UTF-8 でない場合は、これらを保って変更できないため `bcf.encoding.unsupported` で断る。
/// - 種類・作者・日時のない指摘とコメントには、`options` の値を書いて診断する。値がなければ失敗する。
pub fn write(
    review: &Review,
    original: Option<&Bcf>,
    options: &Options,
    cx: &mut Cx,
) -> Result<Vec<u8>, Error> {
    let edition = options
        .version
        .or(original.map(|bcf| bcf.version))
        .unwrap_or_default();
    if let Some(bcf) = original
        && bcf.version != edition
    {
        cx.report(
            Diagnostic::new(codes::BCF_CONVERSION_UNSUPPORTED)
                .with("original", bcf.version.id())
                .with("version", edition.id()),
        );
        return Err(Error::Invalid);
    }
    if options.unit == Some(LengthUnit::Unknown) {
        return Err(unit_unsupported(cx, "unknown"));
    }
    for markup in &review.markups {
        cx.report(Diagnostic::new(codes::BCF_MARKUP_UNSUPPORTED).with("id", markup.id.as_str()));
    }
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    let mut version = Writer::new();
    match edition {
        Edition::V2_1 => {
            version.open("Version", &[("VersionId", "2.1")], &[]);
            version.text("DetailedVersion", "2.1");
            version.close("Version");
        }
        Edition::V3_0 => version.empty("Version", &[("VersionId", "3.0")]),
    }
    entries.push(("bcf.version".to_string(), version.out));
    match (original, edition) {
        (Some(bcf), _) => entries.extend(bcf.files.iter().cloned()),
        (None, Edition::V3_0) => {
            entries.push(("extensions.xml".to_string(), extensions(review, options)));
        }
        // 2.1 の拡張は project.bcfp が指す XSD で、任意なので書かない
        (None, Edition::V2_1) => {}
    }
    for topic in &review.topics {
        work(cx)?;
        let id = bcf_guid(&topic.id);
        let prepared = writable(topic, &id, edition, options, cx)?;
        let folder = match original {
            // フォルダーの名前は topic の Guid
            Some(bcf) => bcf.topics.iter().find(|f| guid(&f.name) == id),
            None => None,
        };
        let before = match folder {
            Some(folder) => Some(read::topic(
                folder,
                edition,
                &options.target,
                &options.statuses,
                None,
                None,
                false,
                cx,
            )?),
            None => None,
        };
        entries.push((format!("{id}/"), Vec::new()));
        if let (Some(folder), Some(before)) = (folder, &before)
            && topic_unchanged(before, &prepared)
        {
            entries.push((format!("{id}/markup.bcf"), folder.markup.clone()));
            for (name, data) in &folder.files {
                entries.push((format!("{id}/{name}"), data.clone()));
            }
            continue;
        }
        let files = markup(&prepared, before.as_ref(), folder, edition, options, cx)?;
        for (name, data) in files {
            entries.push((format!("{id}/{name}"), data));
        }
    }
    let refs: Vec<(&str, &[u8])> = entries
        .iter()
        .map(|(name, data)| (name.as_str(), data.as_slice()))
        .collect();
    zumen_zip::write(&refs).ok_or_else(|| {
        cx.report(Diagnostic::new(codes::BCF_SIZE_UNSUPPORTED));
        Error::Invalid
    })
}

/// UUID の形か
fn is_guid(text: &str) -> bool {
    text.len() == 36
        && text.char_indices().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => c == '-',
            _ => c.is_ascii_hexdigit(),
        })
}

/// BCF の Guid。UUID の形ならそのまま小文字にし、ほかの ID からは、ID から決めた UUID にする
fn bcf_guid(id: &str) -> String {
    if is_guid(id) {
        return guid(id);
    }
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"zumen-bcf/guid\0");
    hasher.update(id.as_bytes());
    let mut bytes = [0u8; 16];
    for (slot, byte) in bytes.iter_mut().zip(hasher.finalize().as_bytes()) {
        *slot = *byte;
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x80;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let mut text = String::with_capacity(36);
    for (index, byte) in bytes.iter().enumerate() {
        if matches!(index, 4 | 6 | 8 | 10) {
            text.push('-');
        }
        text.push_str(&format!("{byte:02x}"));
    }
    text
}

/// IFC の GlobalId（22 字の `0-9A-Za-z_$`）か
fn is_ifc_guid(id: &str) -> bool {
    id.len() == 22
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$')
}

/// BCF XML（メートル）に書くための検証済みカメラ
struct BcfCamera {
    projection: BcfProjection,
    position: [f64; 3],
    direction: [f64; 3],
    up: [f64; 3],
    aspect_ratio: f64,
}

enum BcfProjection {
    Perspective(f64),
    /// 縦の尺度（`ViewToWorldScale`、メートル）
    Orthographic(f64),
}

/// 場所ごとの換算情報と BCF メートル座標
struct PreparedLocation {
    /// 元の BCF（メートル）との差分比較に使う単位
    review_unit: Option<LengthUnit>,
    camera: BcfCamera,
    clips: Vec<Clip>,
}

struct PreparedTopic {
    topic: Topic,
    locations: Vec<PreparedLocation>,
}

fn camera_invalid(cx: &mut Cx, topic: &str, location: &str, field: &str) -> Error {
    cx.report(
        Diagnostic::new(codes::BCF_CAMERA_INVALID)
            .with("topic", topic)
            .with("location", location)
            .with("field", field),
    );
    Error::Invalid
}

fn is_finite_point(v: [f64; 3]) -> bool {
    v.iter().all(|x| x.is_finite())
}

fn is_nonzero_finite(v: [f64; 3]) -> bool {
    is_finite_point(v) && v.iter().any(|&x| x != 0.0)
}

/// 方向と上方向が平行でないことを、大きな座標や小さな座標でも桁あふれせずに確かめる（`sin(θ) > 1e-9`）
fn is_not_parallel(d: [f64; 3], u: [f64; 3]) -> bool {
    let unit_box = |v: [f64; 3]| -> Option<[f64; 3]> {
        let max = v[0].abs().max(v[1].abs()).max(v[2].abs());
        if !(max > 0.0 && max.is_finite()) {
            return None;
        }
        Some([v[0] / max, v[1] / max, v[2] / max])
    };
    let (Some(a), Some(b)) = (unit_box(d), unit_box(u)) else {
        return false;
    };
    let c = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let dot = |p: [f64; 3], q: [f64; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    dot(c, c) > 1e-18 * dot(a, a) * dot(b, b)
}

fn point_to_meters(point: [f64; 3], unit: LengthUnit, cx: &mut Cx) -> Result<[f64; 3], Error> {
    let mut out = [0.0; 3];
    for (slot, value) in out.iter_mut().zip(point) {
        *slot = to_meters(value, unit).ok_or_else(|| unit_unsupported(cx, "overflow"))?;
    }
    Ok(out)
}

fn place_unchanged(
    before_meters: &Place,
    written: &Place,
    review_unit: Option<LengthUnit>,
) -> bool {
    let Some(unit) = review_unit else {
        return before_meters == written;
    };
    let (
        Place::Space {
            camera: Some(old_cam),
            selected: old_sel,
            visible: old_vis,
            exceptions: old_exc,
            colored: old_col,
            clips: old_clips,
        },
        Place::Space {
            camera: Some(new_cam),
            selected: new_sel,
            visible: new_vis,
            exceptions: new_exc,
            colored: new_col,
            clips: new_clips,
        },
    ) = (before_meters, written)
    else {
        return before_meters == written;
    };
    if old_sel != new_sel
        || old_vis != new_vis
        || old_exc != new_exc
        || old_col != new_col
        || old_clips.len() != new_clips.len()
        || old_cam.direction != new_cam.direction
        || old_cam.up != new_cam.up
        || old_cam.aspect_ratio != new_cam.aspect_ratio
    {
        return false;
    }
    let convert_point = |p: [f64; 3]| -> Option<[f64; 3]> {
        Some([
            from_meters(p[0], unit)?,
            from_meters(p[1], unit)?,
            from_meters(p[2], unit)?,
        ])
    };
    if convert_point(old_cam.position) != Some(new_cam.position) {
        return false;
    }
    let proj_equal = match (old_cam.projection, new_cam.projection) {
        (Projection::Perspective(a), Projection::Perspective(b)) => a == b,
        (Projection::Orthographic(a_m), Projection::Orthographic(b)) => {
            from_meters(a_m, unit) == Some(b)
        }
        _ => false,
    };
    if !proj_equal {
        return false;
    }
    old_clips
        .iter()
        .zip(new_clips)
        .all(|(o, n)| convert_point(o.point) == Some(n.point) && o.normal == n.normal)
}

fn topic_unchanged(before: &Topic, prepared: &PreparedTopic) -> bool {
    let written = &prepared.topic;
    before.id == written.id
        && before.title == written.title
        && before.description == written.description
        && before.status == written.status
        && before.status_label == written.status_label
        && before.kind == written.kind
        && before.priority == written.priority
        && before.labels == written.labels
        && before.assignee == written.assignee
        && before.due == written.due
        && before.author == written.author
        && before.created == written.created
        && before.modified_by == written.modified_by
        && before.modified == written.modified
        && before.related == written.related
        && before.comments == written.comments
        && before.locations.len() == written.locations.len()
        && before
            .locations
            .iter()
            .zip(written.locations.iter().zip(&prepared.locations))
            .all(|(o, (n, prep))| {
                o.id == n.id
                    && o.target == n.target
                    && place_unchanged(&o.place, &n.place, prep.review_unit)
            })
}

/// 書ける形にした指摘。BCF に書けない場所と参照を除き、ID を Guid にし、ハッシュ・移した状態・出所を除く。
/// 元の topic を写したものと比べる
fn writable(
    topic: &Topic,
    id: &str,
    edition: Edition,
    options: &Options,
    cx: &mut Cx,
) -> Result<PreparedTopic, Error> {
    if topic.origin.is_some() {
        cx.report(Diagnostic::new(codes::BCF_ORIGIN_DROPPED).with("topic", id));
    }
    let refs = |list: &[Reference], cx: &mut Cx| -> Vec<Reference> {
        list.iter()
            .filter(|r| {
                let ok = is_ifc_guid(&r.id);
                if !ok {
                    cx.report(
                        Diagnostic::new(codes::BCF_ELEMENT_UNSUPPORTED)
                            .with("topic", id)
                            .with("id", r.id.as_str()),
                    );
                }
                ok
            })
            .map(|r| Reference {
                id: r.id.clone(),
                hash: None,
            })
            .collect()
    };
    let mut locations = Vec::new();
    let mut prepared_locations = Vec::new();
    for location in &topic.locations {
        let reason = match &location.place {
            Place::Plane { .. } => Some("plane"),
            Place::Space { .. } if location.target != options.target => Some("target"),
            Place::Space { camera: None, .. } => Some("camera"),
            Place::Space { .. } => None,
        };
        if let Some(reason) = reason {
            cx.report(
                Diagnostic::new(codes::BCF_LOCATION_UNSUPPORTED)
                    .with("topic", id)
                    .with("location", location.id.as_str())
                    .with("reason", reason),
            );
            continue;
        }
        let Place::Space {
            camera: Some(cam),
            selected,
            visible,
            exceptions,
            colored,
            clips,
        } = &location.place
        else {
            continue;
        };
        let (effective_unit, review_unit) = match (options.unit, cam.unit) {
            (Some(LengthUnit::Unknown), _) | (_, Some(LengthUnit::Unknown)) => {
                return Err(unit_unsupported(cx, "unknown"));
            }
            (Some(a), Some(b)) if a != b => {
                return Err(unit_unsupported(cx, "mismatch"));
            }
            (Some(u), _) | (_, Some(u)) => (u, Some(u)),
            (None, None) => (LengthUnit::Meter, None),
        };
        if !is_finite_point(cam.position) {
            return Err(camera_invalid(cx, id, &location.id, "position"));
        }
        if !is_nonzero_finite(cam.direction) {
            return Err(camera_invalid(cx, id, &location.id, "direction"));
        }
        if !is_nonzero_finite(cam.up) || !is_not_parallel(cam.direction, cam.up) {
            return Err(camera_invalid(cx, id, &location.id, "up"));
        }
        if let Some(ratio) = cam.aspect_ratio
            && !(ratio.is_finite() && ratio > 0.0)
        {
            return Err(camera_invalid(cx, id, &location.id, "aspect_ratio"));
        }
        let aspect_ratio = cam.aspect_ratio.unwrap_or(ASPECT_RATIO);
        let bcf_projection = match cam.projection {
            Projection::Perspective(fov) => {
                if !(fov.is_finite() && fov > 0.0 && fov < 180.0) {
                    return Err(camera_invalid(cx, id, &location.id, "field_of_view"));
                }
                BcfProjection::Perspective(fov)
            }
            Projection::Orthographic(width) => {
                if !(width.is_finite() && width > 0.0) {
                    return Err(camera_invalid(cx, id, &location.id, "width"));
                }
                let width_m = to_meters(width, effective_unit)
                    .ok_or_else(|| unit_unsupported(cx, "overflow"))?;
                // BCF の ViewToWorldScale は縦の尺度（m）。横の幅と縦横比から求める
                let scale_m = width_m / aspect_ratio;
                if !(scale_m.is_finite() && scale_m > 0.0) {
                    return Err(unit_unsupported(cx, "overflow"));
                }
                BcfProjection::Orthographic(scale_m)
            }
        };
        let bcf_position = point_to_meters(cam.position, effective_unit, cx)?;
        let mut bcf_clips = Vec::with_capacity(clips.len());
        for clip in clips {
            if !is_finite_point(clip.point) || !is_nonzero_finite(clip.normal) {
                return Err(camera_invalid(cx, id, &location.id, "clips"));
            }
            bcf_clips.push(Clip {
                point: point_to_meters(clip.point, effective_unit, cx)?,
                normal: clip.normal,
            });
        }
        if edition == Edition::V2_1 && cam.aspect_ratio.is_some() {
            cx.report(
                Diagnostic::new(codes::BCF_ASPECT_RATIO_DROPPED)
                    .with("topic", id)
                    .with("location", location.id.as_str())
                    .with("reason", "bcf-2.1"),
            );
        }
        let place = Place::Space {
            camera: Some(cam.clone()),
            selected: refs(selected, cx),
            visible: *visible,
            exceptions: refs(exceptions, cx),
            colored: colored
                .iter()
                .map(|c| zumen_review::Colored {
                    color: c.color.to_ascii_uppercase(),
                    elements: refs(&c.elements, cx),
                })
                .filter(|c| !c.elements.is_empty())
                .collect(),
            clips: clips.clone(),
        };
        locations.push(Location {
            id: bcf_guid(&location.id),
            target: options.target.clone(),
            place,
            carried: None,
            extra: Vec::new(),
        });
        prepared_locations.push(PreparedLocation {
            review_unit,
            camera: BcfCamera {
                projection: bcf_projection,
                position: bcf_position,
                direction: cam.direction,
                up: cam.up,
                aspect_ratio,
            },
            clips: bcf_clips,
        });
    }
    let comments = topic
        .comments
        .iter()
        .map(|c| Comment {
            id: bcf_guid(&c.id),
            author: c.author.clone(),
            date: c.date.clone(),
            text: c.text.clone(),
            location: c
                .location
                .as_ref()
                .map(|l| bcf_guid(l))
                .filter(|l| locations.iter().any(|w| w.id == *l)),
            extra: Vec::new(),
        })
        .collect();
    Ok(PreparedTopic {
        topic: Topic {
            id: id.to_string(),
            title: topic.title.clone(),
            description: topic.description.clone(),
            status: topic.status,
            status_label: topic.status_label.clone(),
            kind: topic.kind.clone(),
            priority: topic.priority.clone(),
            labels: topic.labels.clone(),
            assignee: topic.assignee.clone(),
            due: topic.due.clone(),
            author: topic.author.clone(),
            created: topic.created.clone(),
            modified_by: topic.modified_by.clone(),
            modified: topic.modified.clone(),
            related: topic.related.iter().map(|r| bcf_guid(r)).collect(),
            comments,
            locations,
            origin: None,
            extra: Vec::new(),
        },
        locations: prepared_locations,
    })
}

/// 値か、なければ `options` の値。どちらもなければ `bcf.value.missing` で失敗する
fn required(
    value: Option<&str>,
    fallback: Option<&str>,
    topic: &str,
    field: &str,
    cx: &mut Cx,
) -> Result<String, Error> {
    if let Some(value) = value.filter(|v| !v.trim().is_empty()) {
        return Ok(value.to_string());
    }
    match fallback.filter(|v| !v.trim().is_empty()) {
        Some(value) => {
            cx.report(
                Diagnostic::new(codes::BCF_VALUE_ASSUMED)
                    .with("topic", topic)
                    .with("field", field),
            );
            Ok(value.to_string())
        }
        None => {
            cx.report(
                Diagnostic::new(codes::BCF_VALUE_MISSING)
                    .with("topic", topic)
                    .with("field", field),
            );
            Err(Error::Invalid)
        }
    }
}

/// 元の markup の、写さない要素と知らない要素
struct Kept<'d> {
    edition: Edition,
    xml: Option<Xml<'d>>,
    markup: Option<&'d Element>,
    topic: Option<&'d Element>,
}

/// Topic の子のうち、レビューの文書に写すもの（3.0）
const MAPPED: &[&[u8]] = &[
    b"Title",
    b"Priority",
    b"Labels",
    b"CreationDate",
    b"CreationAuthor",
    b"ModifiedDate",
    b"ModifiedAuthor",
    b"DueDate",
    b"AssignedTo",
    b"Description",
    b"RelatedTopics",
    b"Comments",
    b"Viewpoints",
];

/// Topic の子のうち、写さずに元のまま保つもの（3.0）
const KEPT: &[&[u8]] = &[
    b"ReferenceLinks",
    b"Index",
    b"Stage",
    b"BimSnippet",
    b"DocumentReferences",
];

/// Topic の子のうち、レビューの文書に写すもの（2.1）。コメントと viewpoint は Markup の直下にある
const MAPPED_2_1: &[&[u8]] = &[
    b"Title",
    b"Priority",
    b"Labels",
    b"CreationDate",
    b"CreationAuthor",
    b"ModifiedDate",
    b"ModifiedAuthor",
    b"DueDate",
    b"AssignedTo",
    b"Description",
    b"RelatedTopic",
];

/// Topic の子のうち、写さずに元のまま保つもの（2.1）
const KEPT_2_1: &[&[u8]] = &[
    b"ReferenceLink",
    b"Index",
    b"Stage",
    b"BimSnippet",
    b"DocumentReference",
];

impl<'d> Kept<'d> {
    /// 名前の合う Topic の子のすべて
    fn raw(&self, local: &[u8], out: &mut Writer) {
        if let (Some(xml), Some(topic)) = (&self.xml, self.topic) {
            for element in xml.all(topic, local) {
                if let Some(raw) = xml.raw(element) {
                    out.raw(raw);
                }
            }
        }
    }

    /// 元のコメントの要素
    fn comments(&self) -> Vec<&'d Element> {
        match (&self.xml, self.markup, self.topic) {
            (Some(xml), Some(markup), Some(topic)) => self.edition.comments(xml, markup, topic),
            _ => Vec::new(),
        }
    }

    /// 元の viewpoint の参照の要素
    fn viewpoints(&self) -> Vec<&'d Element> {
        match (&self.xml, self.markup, self.topic) {
            (Some(xml), Some(markup), Some(topic)) => self.edition.viewpoints(xml, markup, topic),
            _ => Vec::new(),
        }
    }

    /// Guid の合う viewpoint の参照の、元のバイト列
    fn viewpoint(&self, id: &str) -> Option<&'d [u8]> {
        let xml = self.xml.as_ref()?;
        self.viewpoints()
            .into_iter()
            .find(|p| xml.attribute(p, b"Guid").map(|g| guid(&g)).as_deref() == Some(id))
            .and_then(|p| xml.raw(p))
    }

    /// 知らない子（写すものと保つもののほか）
    fn unknown(&self, parent: Option<&'d Element>, known: &[&[u8]], out: &mut Writer) {
        let (Some(xml), Some(parent)) = (&self.xml, parent) else {
            return;
        };
        for child in xml.children(parent) {
            if !known.contains(&xml.local(child))
                && let Some(raw) = xml.raw(child)
            {
                out.raw(raw);
            }
        }
    }
}

/// 指摘の markup.bcf と viewpoint を書く。フォルダーの中の名前とデータ
fn markup(
    prepared: &PreparedTopic,
    before_topic: Option<&Topic>,
    folder: Option<&Folder>,
    edition: Edition,
    options: &Options,
    cx: &mut Cx,
) -> Result<Vec<(String, Vec<u8>)>, Error> {
    let topic = &prepared.topic;
    let id = topic.id.as_str();
    if topic.title.trim().is_empty() {
        cx.report(
            Diagnostic::new(codes::BCF_VALUE_MISSING)
                .with("topic", id)
                .with("field", "Title"),
        );
        return Err(Error::Invalid);
    }
    let kind = required(
        topic.kind.as_deref(),
        options.kind.as_deref(),
        id,
        "TopicType",
        cx,
    )?;
    let created = required(
        topic.created.as_deref(),
        options.date.as_deref(),
        id,
        "CreationDate",
        cx,
    )?;
    let author = required(
        topic.author.as_deref(),
        options.author.as_deref(),
        id,
        "CreationAuthor",
        cx,
    )?;
    // 表にない状態の文字列は、読んだときに open にしたものなので、open のままなら元の文字列を書く
    let status = match (&topic.status_label, topic.status) {
        (Some(label), zumen_review::Status::Open) if options.statuses.status(label).is_none() => {
            label.clone()
        }
        _ => match options.statuses.text(topic.status) {
            Some(text) => text.to_string(),
            None => {
                cx.report(
                    Diagnostic::new(codes::BCF_VALUE_MISSING)
                        .with("topic", id)
                        .with("field", "TopicStatus"),
                );
                return Err(Error::Invalid);
            }
        },
    };
    let doc = match folder {
        Some(folder) => Some(zumen_xml::read(&folder.markup, cx)?),
        None => None,
    };
    // 未知の要素と属性は UTF-8 の出力へ原本のバイト列を写す。変えていない topic は上で
    // フォルダーごと保つが、ほかの文字コードの markup を書き直すと、これらを失ってしまう。
    if let Some(doc) = &doc
        && doc.encoding() != zumen_xml::Encoding::Utf8
    {
        let encoding = match doc.encoding() {
            zumen_xml::Encoding::ShiftJis => "Shift_JIS",
            zumen_xml::Encoding::Utf16Le => "UTF-16LE",
            zumen_xml::Encoding::Utf16Be => "UTF-16BE",
            _ => "unknown",
        };
        cx.report(
            Diagnostic::new(codes::BCF_ENCODING_UNSUPPORTED)
                .with("topic", id)
                .with("encoding", encoding),
        );
        return Err(Error::Unsupported);
    }
    let xml = doc.as_ref().map(|doc| Xml { doc });
    let markup_element = xml.as_ref().and_then(|x| x.root());
    let topic_element = match (&xml, markup_element) {
        (Some(x), Some(m)) => x.child(m, b"Topic"),
        _ => None,
    };
    let kept = Kept {
        edition,
        xml,
        markup: markup_element,
        topic: topic_element,
    };
    let mut files = Vec::new();
    let mut out = Writer::new();
    out.open("Markup", &[], &[]);
    kept.raw_child_of_markup(b"Header", &mut out);
    let raw_attributes = match (&kept.xml, kept.topic) {
        (Some(x), Some(t)) => x.raw_attributes(t, &[b"Guid", b"TopicType", b"TopicStatus"]),
        _ => Vec::new(),
    };
    out.open(
        "Topic",
        &[("Guid", id), ("TopicType", &kind), ("TopicStatus", &status)],
        &raw_attributes,
    );
    let (links, documents, mapped, kept_children) = match edition {
        Edition::V2_1 => (
            b"ReferenceLink".as_slice(),
            b"DocumentReference".as_slice(),
            MAPPED_2_1,
            KEPT_2_1,
        ),
        Edition::V3_0 => (
            b"ReferenceLinks".as_slice(),
            b"DocumentReferences".as_slice(),
            MAPPED,
            KEPT,
        ),
    };
    kept.raw(links, &mut out);
    out.text("Title", &topic.title);
    out.optional("Priority", topic.priority.as_deref());
    kept.raw(b"Index", &mut out);
    let labels: Vec<&String> = topic
        .labels
        .iter()
        .filter(|l| !l.trim().is_empty())
        .collect();
    match edition {
        Edition::V2_1 => {
            for label in labels {
                out.text("Labels", label);
            }
        }
        Edition::V3_0 if !labels.is_empty() => {
            out.open("Labels", &[], &[]);
            for label in labels {
                out.text("Label", label);
            }
            out.close("Labels");
        }
        Edition::V3_0 => {}
    }
    out.text("CreationDate", &created);
    out.text("CreationAuthor", &author);
    out.optional("ModifiedDate", topic.modified.as_deref());
    out.optional("ModifiedAuthor", topic.modified_by.as_deref());
    out.optional("DueDate", topic.due.as_deref());
    out.optional("AssignedTo", topic.assignee.as_deref());
    kept.raw(b"Stage", &mut out);
    out.optional("Description", topic.description.as_deref());
    kept.raw(b"BimSnippet", &mut out);
    kept.raw(documents, &mut out);
    match edition {
        Edition::V2_1 => {
            for related in &topic.related {
                out.empty("RelatedTopic", &[("Guid", related)]);
            }
        }
        Edition::V3_0 if !topic.related.is_empty() => {
            out.open("RelatedTopics", &[], &[]);
            for related in &topic.related {
                out.empty("RelatedTopic", &[("Guid", related)]);
            }
            out.close("RelatedTopics");
        }
        Edition::V3_0 => {}
    }
    let (before, before_comments): (&[Location], &[Comment]) = match before_topic {
        Some(read) => (&read.locations, &read.comments),
        None => (&[], &[]),
    };
    // 元の viewpoint のうち、変えていないものはファイルごと保つ
    let mut dropped = Vec::new();
    if let Some(x) = &kept.xml {
        for point in kept.viewpoints() {
            let guid = x.attribute(point, b"Guid").map(|g| read::guid(&g));
            let unchanged = guid.as_ref().is_some_and(|g| {
                let old = before.iter().find(|l| l.id == *g);
                let new = topic
                    .locations
                    .iter()
                    .zip(&prepared.locations)
                    .find(|(l, _)| l.id == *g);
                matches!((old, new), (Some(o), Some((n, prep))) if place_unchanged(&o.place, &n.place, prep.review_unit))
            });
            if !unchanged {
                dropped.extend(x.child_text(point, b"Viewpoint"));
                dropped.extend(x.child_text(point, b"Snapshot"));
            }
        }
    }
    let written = Written {
        prepared,
        kept: &kept,
        before,
        before_comments,
        options,
    };
    match edition {
        Edition::V2_1 => {
            kept.unknown(kept.topic, &[mapped, kept_children].concat(), &mut out);
            out.close("Topic");
            written.comments(&mut out, cx)?;
            written.viewpoints(&mut out, "Viewpoints", &mut files, cx)?;
            kept.unknown(
                kept.markup,
                &[b"Header".as_slice(), b"Topic", b"Comment", b"Viewpoints"],
                &mut out,
            );
        }
        Edition::V3_0 => {
            if !topic.comments.is_empty() {
                out.open("Comments", &[], &[]);
                written.comments(&mut out, cx)?;
                out.close("Comments");
            }
            if !topic.locations.is_empty() {
                out.open("Viewpoints", &[], &[]);
                written.viewpoints(&mut out, "ViewPoint", &mut files, cx)?;
                out.close("Viewpoints");
            }
            kept.unknown(kept.topic, &[mapped, kept_children].concat(), &mut out);
            out.close("Topic");
            kept.unknown(kept.markup, &[b"Header".as_slice(), b"Topic"], &mut out);
        }
    }
    out.close("Markup");
    let mut all = vec![("markup.bcf".to_string(), out.out)];
    if let Some(folder) = folder {
        for (name, data) in &folder.files {
            if !dropped.contains(name) && !files.iter().any(|(n, _)| n == name) {
                all.push((name.clone(), data.clone()));
            }
        }
    }
    all.extend(files);
    Ok(all)
}

/// 指摘のコメントと viewpoint を書くツール
struct Written<'a, 'd> {
    prepared: &'a PreparedTopic,
    kept: &'a Kept<'d>,
    /// 元の topic を写したときの場所とコメント
    before: &'a [Location],
    before_comments: &'a [Comment],
    options: &'a Options,
}

impl Written<'_, '_> {
    /// コメントの要素。変えていないコメントは、元の要素のまま書く
    fn comments(&self, out: &mut Writer, cx: &mut Cx) -> Result<(), Error> {
        let topic = &self.prepared.topic;
        let id = topic.id.as_str();
        for comment in &topic.comments {
            work(cx)?;
            if let Some(raw) = unchanged_comment(self.kept, self.before_comments, comment) {
                out.raw(raw);
                continue;
            }
            let date = required(
                comment.date.as_deref(),
                self.options.date.as_deref(),
                id,
                "Comment/Date",
                cx,
            )?;
            let author = required(
                comment.author.as_deref(),
                self.options.author.as_deref(),
                id,
                "Comment/Author",
                cx,
            )?;
            out.open("Comment", &[("Guid", &comment.id)], &[]);
            out.text("Date", &date);
            out.text("Author", &author);
            match self.kept.edition {
                // 2.1 では本文が必須
                Edition::V2_1 => out.text("Comment", &comment.text),
                Edition::V3_0 => out.optional("Comment", Some(comment.text.as_str())),
            }
            if let Some(location) = &comment.location {
                out.empty("Viewpoint", &[("Guid", location)]);
            }
            out.close("Comment");
        }
        Ok(())
    }

    /// viewpoint の参照の要素（`name`）。変えていない viewpoint は元の要素のまま書き、ほかは新しいファイルを
    /// `files` に足す
    fn viewpoints(
        &self,
        out: &mut Writer,
        name: &str,
        files: &mut Vec<(String, Vec<u8>)>,
        cx: &mut Cx,
    ) -> Result<(), Error> {
        for (location, prepared) in self
            .prepared
            .topic
            .locations
            .iter()
            .zip(&self.prepared.locations)
        {
            work(cx)?;
            let old = self.before.iter().find(|l| l.id == location.id);
            let raw = match old {
                Some(o) if place_unchanged(&o.place, &location.place, prepared.review_unit) => {
                    self.kept.viewpoint(&location.id)
                }
                _ => None,
            };
            match raw {
                Some(raw) => out.raw(raw),
                None => {
                    let file = format!("{}.bcfv", location.id);
                    out.open(name, &[("Guid", &location.id)], &[]);
                    out.text("Viewpoint", &file);
                    out.close(name);
                    files.push((file, visinfo(location, prepared, self.kept.edition)));
                }
            }
        }
        Ok(())
    }
}

impl<'d> Kept<'d> {
    fn raw_child_of_markup(&self, local: &[u8], out: &mut Writer) {
        if let (Some(xml), Some(markup)) = (&self.xml, self.markup)
            && let Some(element) = xml.child(markup, local)
            && let Some(raw) = xml.raw(element)
        {
            out.raw(raw);
        }
    }
}

fn point(out: &mut Writer, name: &str, value: [f64; 3]) {
    out.open(name, &[], &[]);
    out.number("X", value[0]);
    out.number("Y", value[1]);
    out.number("Z", value[2]);
    out.close(name);
}

fn components(out: &mut Writer, name: &str, list: &[Reference]) {
    out.open(name, &[], &[]);
    for reference in list {
        out.empty("Component", &[("IfcGuid", &reference.id)]);
    }
    out.close(name);
}

/// 3D の場所の viewpoint。2.1 は色の部品を包まず、カメラに縦横比を書かない
fn visinfo(location: &Location, prepared: &PreparedLocation, edition: Edition) -> Vec<u8> {
    let mut out = Writer::new();
    out.open("VisualizationInfo", &[("Guid", &location.id)], &[]);
    if let Place::Space {
        selected,
        visible,
        exceptions,
        colored,
        ..
    } = &location.place
    {
        if !selected.is_empty()
            || visible.is_some()
            || !exceptions.is_empty()
            || !colored.is_empty()
        {
            out.open("Components", &[], &[]);
            if !selected.is_empty() {
                components(&mut out, "Selection", selected);
            }
            if visible.is_some() || !exceptions.is_empty() {
                let default = if visible.unwrap_or(false) {
                    "true"
                } else {
                    "false"
                };
                out.open("Visibility", &[("DefaultVisibility", default)], &[]);
                if !exceptions.is_empty() {
                    components(&mut out, "Exceptions", exceptions);
                }
                out.close("Visibility");
            }
            if !colored.is_empty() {
                out.open("Coloring", &[], &[]);
                for color in colored {
                    let value = color.color.trim_start_matches('#');
                    out.open("Color", &[("Color", value)], &[]);
                    match edition {
                        Edition::V2_1 => {
                            for reference in &color.elements {
                                out.empty("Component", &[("IfcGuid", &reference.id)]);
                            }
                        }
                        Edition::V3_0 => components(&mut out, "Components", &color.elements),
                    }
                    out.close("Color");
                }
                out.close("Coloring");
            }
            out.close("Components");
        }
        let BcfCamera {
            projection,
            position,
            direction,
            up,
            aspect_ratio,
        } = &prepared.camera;
        let name = match projection {
            BcfProjection::Perspective(_) => "PerspectiveCamera",
            BcfProjection::Orthographic(_) => "OrthogonalCamera",
        };
        out.open(name, &[], &[]);
        point(&mut out, "CameraViewPoint", *position);
        point(&mut out, "CameraDirection", *direction);
        point(&mut out, "CameraUpVector", *up);
        match projection {
            BcfProjection::Perspective(angle) => out.number("FieldOfView", *angle),
            BcfProjection::Orthographic(scale) => out.number("ViewToWorldScale", *scale),
        }
        if edition == Edition::V3_0 {
            out.number("AspectRatio", *aspect_ratio);
        }
        out.close(name);
        if !prepared.clips.is_empty() {
            out.open("ClippingPlanes", &[], &[]);
            for clip in &prepared.clips {
                out.open("ClippingPlane", &[], &[]);
                point(&mut out, "Location", clip.point);
                point(&mut out, "Direction", clip.normal);
                out.close("ClippingPlane");
            }
            out.close("ClippingPlanes");
        }
    }
    out.close("VisualizationInfo");
    out.out
}

/// 元の bcfzip がないときの extensions.xml。書いた種類・状態・優先度・ラベル・担当を並べる
fn extensions(review: &Review, options: &Options) -> Vec<u8> {
    fn add(list: &mut Vec<String>, value: Option<&str>) {
        if let Some(value) = value.filter(|v| !v.trim().is_empty())
            && !list.iter().any(|v| v == value)
        {
            list.push(value.to_string());
        }
    }
    let (mut kinds, mut statuses, mut priorities, mut labels, mut users) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (text, _) in &options.statuses.0 {
        add(&mut statuses, Some(text));
    }
    for topic in &review.topics {
        add(
            &mut kinds,
            topic.kind.as_deref().or(options.kind.as_deref()),
        );
        if topic.status == zumen_review::Status::Open
            && let Some(label) = &topic.status_label
            && options.statuses.status(label).is_none()
        {
            add(&mut statuses, Some(label));
        }
        add(&mut priorities, topic.priority.as_deref());
        for label in &topic.labels {
            add(&mut labels, Some(label));
        }
        add(&mut users, topic.assignee.as_deref());
    }
    let mut out = Writer::new();
    out.open("Extensions", &[], &[]);
    for (list, outer, inner) in [
        (&kinds, "TopicTypes", "TopicType"),
        (&statuses, "TopicStatuses", "TopicStatus"),
        (&priorities, "Priorities", "Priority"),
        (&labels, "TopicLabels", "TopicLabel"),
        (&users, "Users", "User"),
    ] {
        if !list.is_empty() {
            out.open(outer, &[], &[]);
            for value in list {
                out.text(inner, value);
            }
            out.close(outer);
        }
    }
    out.close("Extensions");
    out.out
}

/// 元の markup に、同じ Guid で写すと同じになるコメントがあれば、その元のバイト列
fn unchanged_comment<'d>(
    kept: &Kept<'d>,
    before: &[Comment],
    comment: &Comment,
) -> Option<&'d [u8]> {
    if !before.iter().any(|c| c == comment) {
        return None;
    }
    let xml = kept.xml.as_ref()?;
    let element = kept.comments().into_iter().find(|c| {
        xml.attribute(c, b"Guid").map(|g| guid(&g)).as_deref() == Some(comment.id.as_str())
    })?;
    xml.raw(element)
}
