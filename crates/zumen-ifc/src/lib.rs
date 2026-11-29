//! IFC の L1（決定 0008・0207・0211）。
//!
//! IFC-SPF（ISO 10303-21）を、スキーマを知らずにインスタンスのグラフとして読む。レコードは `zumen-step` で読み、
//! インスタンスの番号から位置を引く表と、値の中の参照（`#n`）の引き方を置く。知らない実体も元のバイトのまま持ち、
//! 変えずに書くと元のバイト列に戻る。バージョン（IFC2X3・IFC4・IFC4X3）は問わない。
//! IFC2X3・IFC4・IFC4X3 のファイルは、建物モデル（L2）に変換できる（決定 0215）。IFC4X3 の線形は、土木の領域モデル
//! に移せる（決定 0235）。
//! 利用者が渡す EXPRESS に照らして、インスタンスをチェックできる（決定 0216）。
//!
//! # 安定性と互換方針
//!
//! この crate は `zumen`・`zumen-cli` の内部実装の依存として公開している。
//! 直接依存する Rust API は安定化の対象外であり、マイナーバージョン間で互換性なく変更することがある。
//! Rust からは `zumen`（プラグインは `zumen-sdk`・`zumen-abi`）を使う。

use core::ops::Range;
use std::collections::BTreeMap;
use std::sync::Arc;

use zumen_base::{ByteRange, Diagnostic, Kind, Ref, codes};
use zumen_sdk::{Codec, Cx, Error, FileModel, RecordInfo, Signature, Stop};
use zumen_step::Dialect;

pub use zumen_step::{Form, Part, Quote, Record, Value};

#[cfg(feature = "building")]
mod building;
#[cfg(feature = "civil")]
mod civil;
#[cfg(feature = "building")]
mod edit;
mod express;
#[cfg(feature = "ids")]
mod ids;
pub mod l1_api;
#[cfg(feature = "building")]
mod live;
#[cfg(feature = "building")]
mod style_owners;
#[cfg(feature = "building")]
mod text;
mod zip;

#[cfg(feature = "building")]
pub use building::{
    ContextGeometry, ContextSource, ExtrudedArea, ExtrusionSource, FaceGraphSource, FacetedFaces,
    GeometryStyle, GeometryValue, GridAxes, GridAxisCurve, GridSource, HalfSpaceGeometry,
    HalfSpaceSource, IndexedFaceSource, ItemPresentation, ItemStyleSource, ItemSurfaceStyles,
    LayerAssignmentLevel, LayerPresentation, MappedShape3, MappingSource, MaterialAssignments,
    MaterialAssociation, MaterialPresentation, MaterialRepresentation, MaterialStyleContext,
    MaterialStyleItem, ProductGeometry, ProductShape, ProfiledExtrusion, Retrieved,
    RevolutionSource, RevolvedArea, ShapeLinks, ShapeNode, ShapeRef, SurfaceStyleBinding,
    SurfaceStyleSelection, SurfaceStyleSource, SweptDisk, TessellatedFaces,
};
#[cfg(feature = "building")]
pub use building::{JoineryDimensions, Version};
#[cfg(feature = "building")]
pub use edit::{
    Applied, Edit, FillingKind, NewAxis2, NewAxis3, NewBeam, NewBoolean, NewColumn, NewConstituent,
    NewElement, NewFaces, NewFilling, NewGrid, NewGridAxis, NewHalfSpace, NewHalfSpaceLimit,
    NewItem, NewLayer, NewLayerUsage, NewLiteral, NewMapped, NewMaterial, NewMaterialLayer,
    NewOpening, NewPlacement, NewProfile, NewProfileKind, NewQuantity, NewRevolution, NewSection,
    NewShape, NewSlab, NewSolid, NewSpace, NewSweptDisk, NewType, NewUnit, NewValue, NewWall,
    OpeningChange, RootAttribute, SpaceKind, Target, WallChange, apply,
};
#[cfg(feature = "building")]
pub use edit::{
    ConvertOptions, Converted, Header, LengthUnit, OwnerHistory, Template, convert, create,
    derive_global_id,
};
pub use express::{Express, Findings, check, check_range};
#[cfg(feature = "ids")]
pub use ids::IdsLookup;
#[cfg(feature = "ids")]
pub use live::LiveIdsLookup;
#[cfg(feature = "building")]
pub use live::{IfcElementRow, IfcLive};
#[cfg(feature = "building")]
pub use text::TextEncoding;
pub use zip::{IfcZip, IfcZipFile};

/// IFC-SPF のコーデック
pub struct Ifc;

/// 読んだ IFC-SPF。元のバイト列と、レコードと、番号の表
#[derive(Clone, Debug, PartialEq)]
pub struct IfcFile {
    src: Arc<Vec<u8>>,
    records: Vec<Record>,
    schema: Range<usize>,
    /// インスタンスの番号から、レコードの番号。同じ番号は初めのもの
    index: BTreeMap<u64, usize>,
    #[cfg(feature = "building")]
    style_owners: style_owners::StyleOwners,
    #[cfg(feature = "building")]
    text_hint: bool,
    #[cfg(feature = "building")]
    text_encoding: TextEncoding,
}

/// 逆向きの参照。インスタンスの番号から、それを参照するインスタンスの番号
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inverse {
    referrers: BTreeMap<u64, Vec<u64>>,
}

impl Inverse {
    /// `id` を参照するインスタンスの番号。ファイルに書いた順で、同じものは 1 つにする
    pub fn referrers(&self, id: u64) -> &[u64] {
        self.referrers
            .get(&id)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
}

/// IFC の L1 の読みの規則。SXF のフィーチャのコメントはない
pub(crate) const DIALECT: Dialect = Dialect {
    record_invalid: codes::IFC_RECORD_INVALID,
    file_invalid: codes::IFC_FILE_INVALID,
    features: &[],
    plain_if_described: None,
};

/// IFC のスキーマの名前の始まり（IFC2X3・IFC4・IFC4X3_ADD2 など）
pub(crate) const SCHEMA: &[u8] = b"IFC";

impl IfcFile {
    /// 元のバイト列
    #[cfg(feature = "building")]
    pub(crate) fn source(&self) -> &[u8] {
        &self.src
    }

    #[cfg(feature = "building")]
    pub(crate) fn into_parts(
        mut self,
    ) -> (Vec<u8>, Vec<Record>, Range<usize>, BTreeMap<u64, usize>) {
        // 文書エンジンは元の入力を圧縮する。文が未圧縮の入力を持ち続けないよう先に復元する。
        for record in &mut self.records {
            record.detach_source();
        }
        (
            Arc::unwrap_or_clone(self.src),
            self.records,
            self.schema,
            self.index,
        )
    }

    /// 元のバイト列の範囲。外なら空
    pub fn bytes(&self, range: Range<usize>) -> &[u8] {
        self.src.get(range).unwrap_or_default()
    }

    /// レコード。ヘッダーの文と、データのセクションのインスタンス。書いた順
    pub fn records(&self) -> &[Record] {
        &self.records
    }

    /// `FILE_SCHEMA` の最初のスキーマの名前（`IFC4` など）
    pub fn schema(&self) -> &[u8] {
        self.bytes(self.schema.clone())
    }

    /// 番号 `id` のインスタンス
    pub fn instance(&self, id: u64) -> Option<&Record> {
        self.records.get(*self.index.get(&id)?)
    }

    /// 番号 `id` のインスタンスの、[`IfcFile::records`] の中の位置
    pub(crate) fn position(&self, id: u64) -> Option<usize> {
        self.index.get(&id).copied()
    }

    /// インスタンスの番号。書いた順で、同じ番号は初めのもの
    pub fn ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.records.iter().enumerate().filter_map(|(at, record)| {
            let id = record.id()?;
            (self.index.get(&id) == Some(&at)).then_some(id)
        })
    }

    /// 実体の名前（`IFCWALL` など）。複合のインスタンスは最初の部分の名前
    pub fn kind(&self, record: &Record) -> &[u8] {
        record
            .first_name()
            .map(|name| self.bytes(name))
            .unwrap_or_default()
    }

    /// レコードの値の中の参照。書いた順で、同じものも残す
    pub fn references(&self, record: &Record) -> Vec<u64> {
        record.references()
    }

    /// 逆向きの参照を作る。参照ごとに `work` を 1 つ数える
    pub fn inverse(&self, cx: &mut Cx) -> Result<Inverse, Error> {
        let mut inverse = Inverse::default();
        for id in self.ids() {
            let Some(record) = self.instance(id) else {
                continue;
            };
            let references = self.references(record);
            cx.check(Kind::Work, 1 + references.len() as u64)
                .map_err(|stop| stopped(cx, stop, Some(record.span())))?;
            for target in references {
                let referrers = inverse.referrers.entry(target).or_default();
                // インスタンスは書いた順に 1 度だけ見るので、同じものは続く
                if referrers.last() != Some(&id) {
                    referrers.push(id);
                }
            }
        }
        Ok(inverse)
    }

    /// 最初の `IfcMapConversion` が指す `IfcProjectedCRS` の `VerticalDatum`（属性 4）を返す。
    #[cfg(feature = "building")]
    pub fn map_vertical_datum(&self) -> Option<String> {
        let map_rec = self
            .records
            .iter()
            .find(|r| r.id().is_some() && self.kind(r).eq_ignore_ascii_case(b"IFCMAPCONVERSION"))?;
        let args = map_rec.parts().first()?.args();
        let crs_id = match args.get(1)? {
            zumen_step::Value::Ref(id) => *id,
            _ => return None,
        };
        let crs_rec = self.instance(crs_id)?;
        if !self.kind(crs_rec).eq_ignore_ascii_case(b"IFCPROJECTEDCRS") {
            return None;
        }
        let crs_args = crs_rec.parts().first()?.args();
        match crs_args.get(3)? {
            zumen_step::Value::Text { raw, .. } => {
                let (text, _) = self.decode_text(self.bytes(raw.clone()));
                let trimmed = text.trim();
                (!trimmed.is_empty()).then(|| trimmed.to_owned())
            }
            _ => None,
        }
    }
}

impl FileModel for IfcFile {
    fn record_count(&self) -> usize {
        self.records.len()
    }

    fn record(&self, index: usize) -> Option<RecordInfo<'_>> {
        let record = self.records.get(index)?;
        Some(RecordInfo::new(
            self.kind(record),
            Some(ByteRange {
                start: record.span().start as u64,
                end: record.span().end as u64,
            }),
        ))
    }
}

impl Codec for Ifc {
    type File = IfcFile;

    const FORMAT: &'static str = "ifc";

    const SIGNATURES: &'static [Signature] = &[Signature::StepSchema { prefix: SCHEMA }];

    fn read(src: &[u8], cx: &mut Cx) -> Result<IfcFile, Error> {
        cx.check(Kind::InputBytes, src.len() as u64)
            .map_err(|stop| stopped(cx, stop, None))?;
        let owned = Arc::new(src.to_vec());
        let read = zumen_step::read_shared(Arc::clone(&owned), &DIALECT, cx)?;
        let schema = read.schema.unwrap_or(0..0);
        let name = src.get(schema.clone()).unwrap_or_default();
        let is_ifc = name
            .get(..SCHEMA.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(SCHEMA));
        if !is_ifc {
            cx.report(
                Diagnostic::new(codes::IFC_SCHEMA_UNSUPPORTED)
                    .with("schema", String::from_utf8_lossy(name).into_owned()),
            );
            return Err(Error::Unsupported);
        }
        let mut index = BTreeMap::new();
        #[cfg(feature = "building")]
        let mut style_owners = style_owners::StyleOwners::default();
        for (at, record) in read.records.iter().enumerate() {
            cx.check(Kind::Work, 1)
                .map_err(|stop| stopped(cx, stop, Some(record.span())))?;
            #[cfg(feature = "building")]
            style_owners.observe(record, src);
            if let Some(id) = record.id() {
                if let std::collections::btree_map::Entry::Vacant(slot) = index.entry(id) {
                    slot.insert(at);
                } else {
                    cx.report(
                        Diagnostic::new(codes::IFC_DUPLICATE_DROPPED)
                            .with("id", id)
                            .at(at_bytes(record.span())),
                    );
                }
            }
        }
        #[cfg(feature = "building")]
        let text_hint = text::hint(&read.records, src, cx)?;
        let file = IfcFile {
            src: owned,
            records: read.records,
            schema,
            index,
            #[cfg(feature = "building")]
            style_owners,
            #[cfg(feature = "building")]
            text_hint,
            #[cfg(feature = "building")]
            text_encoding: TextEncoding::Auto,
        };
        for record in &file.records {
            let references = file.references(record);
            cx.check(Kind::Work, references.len() as u64)
                .map_err(|stop| stopped(cx, stop, Some(record.span())))?;
            for id in references {
                if !file.index.contains_key(&id) {
                    cx.report(
                        Diagnostic::new(codes::IFC_REFERENCE_MISSING)
                            .with("id", id)
                            .at(at_bytes(record.span())),
                    );
                }
            }
        }
        Ok(file)
    }

    fn write(file: &IfcFile, out: &mut Vec<u8>, cx: &mut Cx) -> Result<(), Error> {
        let mut end = 0;
        for record in &file.records {
            cx.check(Kind::Work, 1)
                .map_err(|stop| stopped(cx, stop, Some(record.span())))?;
            // レコードの間（空白・コメント・読めなかった文）は、そのまま写す
            out.extend_from_slice(file.bytes(end..record.span().start));
            out.extend_from_slice(file.bytes(record.span()));
            end = record.span().end;
        }
        out.extend_from_slice(file.bytes(end..file.src.len()));
        Ok(())
    }
}

pub(crate) fn at_bytes(range: Range<usize>) -> Ref {
    Ref::at_bytes(range.start as u64, range.end as u64)
}

/// 止めた理由を報告する。扱っていたバイト範囲があれば、場所にする（決定 0119）
pub(crate) fn stopped(cx: &mut Cx, stop: Stop, place: Option<Range<usize>>) -> Error {
    let diagnostic = stop.to_diagnostic();
    cx.report(match place {
        Some(range) => diagnostic.at(at_bytes(range)),
        None => diagnostic,
    });
    Error::Stopped(stop)
}
