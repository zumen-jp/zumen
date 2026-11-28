//! バイナリ STL（`.stl`）の書き出し。
//!
//! 80 バイトの固定 ASCII ヘッダー（`"solid"` で始まらない文字列）・`u32` リトルエンディアンの
//! 三角形数・50 バイトごとの三角形レコード（法線 `f32x3`・3 頂点 `f32x3x3`・属性 `0u16`）を出力する。
//! 色・透明度・要素 ID・メタデータ・原点情報の非対応は診断で明示する。

use crate::export::geometry::{PreparedScene, report_dropped_attribute};
use crate::export::{ExportCounts, ExportFormat, ExportOutput};
use crate::{Data, Error, MAX_BYTES};
use zumen_base::{Cx, Kind};

/// 80 バイト固定ヘッダーの先頭 ASCII 文字列（`"solid"` で始まらない固定値）。
const STL_HEADER_TEXT: &[u8] = b"zumen-scene3d binary STL; unit=meter; Z-up";

pub(super) fn write(
    data: &Data,
    prepared: &PreparedScene,
    cx: &mut Cx,
) -> Result<ExportOutput, Error> {
    let tri_count = u32::try_from(prepared.total_triangles).map_err(|_| Error::Invalid("size"))?;
    let total_bytes = 84u64
        .checked_add(prepared.total_triangles.saturating_mul(50))
        .filter(|&n| n <= MAX_BYTES)
        .ok_or(Error::Invalid("size"))?;
    cx.check(Kind::DecodedBytes, total_bytes)?;
    cx.check(Kind::Work, prepared.total_triangles + 1)?;

    let mut out = Vec::new();
    out.try_reserve_exact(total_bytes as usize)
        .map_err(|_| Error::Invalid("allocation"))?;

    let mut header = [0u8; 80];
    if let Some(prefix) = header.get_mut(..STL_HEADER_TEXT.len()) {
        prefix.copy_from_slice(STL_HEADER_TEXT);
    }
    out.extend_from_slice(&header);
    out.extend_from_slice(&tri_count.to_le_bytes());

    let mut metadata_dropped = 0u64;
    for elem in &prepared.elements {
        let info = data
            .elements
            .get(elem.element_index as usize)
            .ok_or(Error::Invalid("element"))?;
        if !info.class.is_empty() || !info.name.is_empty() || info.storey.is_some() {
            metadata_dropped = metadata_dropped.saturating_add(1);
        }
        for group in &elem.groups {
            for tri in &group.triangles {
                cx.check(Kind::Work, 1)?;
                for n in tri.normal {
                    out.extend_from_slice(&n.to_le_bytes());
                }
                for pos in tri.positions {
                    for v in pos {
                        out.extend_from_slice(&v.to_le_bytes());
                    }
                }
                out.extend_from_slice(&0u16.to_le_bytes());
            }
        }
    }

    report_dropped_attribute(
        ExportFormat::Stl,
        "element_id",
        prepared.elements.len() as u64,
        cx,
    )?;
    report_dropped_attribute(
        ExportFormat::Stl,
        "color",
        prepared.resolved_color_instances,
        cx,
    )?;
    report_dropped_attribute(
        ExportFormat::Stl,
        "transparency",
        prepared.transparent_instances,
        cx,
    )?;
    report_dropped_attribute(ExportFormat::Stl, "metadata", metadata_dropped, cx)?;
    if prepared.origin_shifted {
        report_dropped_attribute(ExportFormat::Stl, "origin", 1, cx)?;
    }

    Ok(ExportOutput {
        bytes: out,
        coordinate_system: prepared.coordinate_system,
        origin_shifted: prepared.origin_shifted,
        origin: prepared.origin,
        extent: prepared.extent,
        exported_extent: prepared.exported_extent,
        counts: ExportCounts {
            elements: prepared.elements.len() as u64,
            meshes: u64::from(tri_count > 0),
            materials: 0,
            vertices: prepared.total_triangles.saturating_mul(3),
            triangles: prepared.total_triangles,
        },
    })
}
