//! OGC 3D Tiles 1.1 の `tileset.json` 書き出し（決定的な JSON 生成）。

use crate::Error;
use crate::export::geometry::JsonWriter;
use crate::export::tiles3d::{Tiles3dCoordinateMode, Tiles3dPartition};
use zumen_base::{Cx, Kind};

/// 1 タイルの境界体積。
#[derive(Clone, Copy, Debug)]
pub(super) enum TileBoundingVolume {
    /// 12 要素の有向境界箱 `[cx, cy, cz, xx, xy, xz, yx, yy, yz, zx, zy, zz]`（タイル局所 Z 上座標）
    Box([f64; 12]),
    /// 6 要素の WGS 84 領域 `[west, south, east, north, min_height, max_height]`（ラジアンとメートル）
    Region([f64; 6]),
}

/// `tileset.json` へ書き出すタイル木のノード。
#[derive(Clone, Debug)]
pub(super) struct TileNode {
    pub transform: Option<[f64; 16]>,
    pub bounding_volume: TileBoundingVolume,
    pub geometric_error: f64,
    pub refine: Option<&'static str>,
    pub content_uri: Option<String>,
    pub children: Vec<TileNode>,
}

/// タイル木から OGC 3D Tiles 1.1 仕様（OGC 22-025r4）の `tileset.json` を UTF-8 バイト列で生成する。
pub(super) fn write_tileset_json(
    root: &TileNode,
    tileset_geometric_error: f64,
    coordinate_mode: Tiles3dCoordinateMode,
    partition: Tiles3dPartition,
    cx: &mut Cx,
) -> Result<Vec<u8>, Error> {
    let mut json = JsonWriter::new();
    json.begin_object();

    json.key("asset");
    json.begin_object();
    json.key("version");
    json.string("1.1");
    json.key("tilesetVersion");
    json.string("1.0.0");
    json.key("extras");
    json.begin_object();
    json.key("zumen");
    json.begin_object();
    json.key("generator");
    json.string("zumen-scene3d");
    json.key("coordinateMode");
    json.string(coordinate_mode.as_str());
    json.key("partition");
    json.string(partition.as_str());
    json.end_object();
    json.end_object();
    json.end_object();

    json.key("geometricError");
    json.f64_val(tileset_geometric_error.max(0.0))?;

    json.key("root");
    write_tile(&mut json, root, 0, cx)?;

    json.end_object();
    let bytes = json.out.into_bytes();
    cx.check(Kind::DecodedBytes, bytes.len() as u64)?;
    Ok(bytes)
}

fn write_tile(
    json: &mut JsonWriter,
    node: &TileNode,
    depth: u32,
    cx: &mut Cx,
) -> Result<(), Error> {
    if depth > 64 {
        return Err(Error::Invalid("depth"));
    }
    cx.enter()?;
    let res = (|| -> Result<(), Error> {
        json.check_budget(cx)?;
        json.begin_object();

        if let Some(transform) = node.transform {
            json.key("transform");
            json.begin_array();
            for v in transform {
                json.f64_val(v)?;
            }
            json.end_array();
        }

        json.key("boundingVolume");
        json.begin_object();
        match node.bounding_volume {
            TileBoundingVolume::Box(vals) => {
                json.key("box");
                json.begin_array();
                for v in vals {
                    json.f64_val(v)?;
                }
                json.end_array();
            }
            TileBoundingVolume::Region(vals) => {
                json.key("region");
                json.begin_array();
                for v in vals {
                    json.f64_val(v)?;
                }
                json.end_array();
            }
        }
        json.end_object();

        json.key("geometricError");
        json.f64_val(node.geometric_error.max(0.0))?;

        if let Some(refine) = node.refine {
            json.key("refine");
            json.string(refine);
        }

        if let Some(uri) = &node.content_uri {
            json.key("content");
            json.begin_object();
            json.key("uri");
            json.string(uri);
            json.end_object();
        }

        if !node.children.is_empty() {
            json.key("children");
            json.begin_array();
            for child in &node.children {
                write_tile(json, child, depth + 1, cx)?;
            }
            json.end_array();
        }

        json.end_object();
        Ok(())
    })();
    cx.leave();
    res
}
