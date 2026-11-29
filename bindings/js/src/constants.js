// 生成したファイル。手で直さない。
// 元は schema/boundary.toml と schema/scene.toml で、`cargo xtask codegen` で作り直す。

/** パッケージのバージョン（決定 0015） */
export const VERSION = "0.5.0";
/** ABI のメジャーバージョン */
export const ABI_VERSION = 1;
/** メッセージのスキーマのメジャーバージョン（要求と応答の v） */
export const SCHEMA_MAJOR = 1;
/** メッセージのスキーマのマイナーバージョン */
export const SCHEMA_MINOR = 132;

/** 状態コードの名前。値から引く */
export const STATUS = Object.freeze({
  0: "ok",
  1: "failed",
  2: "invalid",
  3: "busy",
  4: "panicked",
});

/** wasm のモジュールが出す関数 */
export const WASM_EXPORTS = Object.freeze([
  "zm_abi_version",
  "zm_alloc",
  "zm_call",
  "zm_cancel",
  "zm_dealloc",
  "zm_free",
  "zm_push",
  "zm_push_owned",
  "zm_session_close",
  "zm_session_new",
  "zm_take",
]);

/** wasm のモジュール。名前から、持つ形式と op を引く（決定 0013・0221） */
export const MODULES = Object.freeze({
  drawing: Object.freeze({
    description: "図面（DXF・DWG・SXF・JWW・SIMA・TIFF と、図面モデルのバイナリ）と、図面のレビュー。土木の線形（J-LandXML・SIMA）と、線形から作る図。電子納品の成果品・工事写真・ボーリング交換用データ",
    formats: Object.freeze(["dxf", "dwg", "sxf", "jww", "sima", "tiff", "landxml", "drawing"]),
    ops: Object.freeze(["capabilities", "open", "close", "describe", "drawing", "entities", "apply", "apply_deferred", "save_deferred", "create", "convert", "convert_estimate", "tables", "scene", "check", "review_carry", "review_adopt", "review_scene", "civil", "civil_apply", "civil_drawing", "delivery_check", "delivery_apply", "photo", "boring", "lift", "render", "calibrations", "measure_distance", "measure", "intersect", "regions", "construct", "raster", "georeference", "drawing_diff", "extract_tables", "l1_records", "l1_record", "l1_apply"]),
  }),
  bim: Object.freeze({
    description: "IFC と ST-Bridge と建物モデル、EXPRESS・IDS の照合と BCF。IFC4.3 の線形の上の所（決定 0253）",
    formats: Object.freeze(["ifc", "stbridge"]),
    ops: Object.freeze(["capabilities", "open", "close", "describe", "validate", "review_carry", "building", "building_elements", "ids_check", "review_adopt_ids", "bcf_read", "bcf_write", "building_apply", "create", "convert", "convert_estimate", "civil", "scene3d", "scene3d_export", "tiles3d_export", "building_drawing", "l1_records", "l1_record", "l1_apply"]),
  }),
  civil: Object.freeze({
    description: "土木の線形（J-LandXML・SIMA）と、地理の地物（CityGML・基盤地図情報・拡張 DM・GeoJSON・SIMA・GeoTIFF）",
    formats: Object.freeze(["landxml", "citygml", "fgd", "extdm", "geojson", "sima", "tiff"]),
    ops: Object.freeze(["capabilities", "open", "close", "describe", "convert", "convert_estimate", "civil", "civil_apply", "geo", "scene3d", "scene3d_export", "tiles3d_export", "georeference"]),
  }),
  pointcloud: Object.freeze({
    description: "点群（LAS・LAZ・PLY・XYZ・E57・GeoTIFF の DEM）と、設計の TIN（J-LandXML）との差",
    formats: Object.freeze(["las", "ply", "xyz", "e57", "tiff", "landxml"]),
    ops: Object.freeze(["capabilities", "open", "close", "describe", "convert", "convert_estimate", "civil", "pointcloud", "deviation", "scene3d", "scene3d_export", "tiles3d_export"]),
  }),
  plugin: Object.freeze({
    description: "プラグインの図面の形式を読み、図面モデルのバイナリにする",
    formats: Object.freeze([]),
    ops: Object.freeze(["capabilities", "open", "close", "describe", "lift"]),
  }),
});

/** open が形式を判定する順と規則。rules のどれかに合えば format とする */
export const DETECTION = Object.freeze([
  Object.freeze({
    format: "ifc",
    module: "bim",
    rules: Object.freeze([
      Object.freeze({ kind: "step_schema", prefix: "IFC" }),
    ]),
  }),
  Object.freeze({
    format: "las",
    module: "pointcloud",
    rules: Object.freeze([
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x4c, 0x41, 0x53, 0x46]) }),
    ]),
  }),
  Object.freeze({
    format: "ply",
    module: "pointcloud",
    rules: Object.freeze([
      Object.freeze({ kind: "lines", lines: Object.freeze(["ply"]) }),
    ]),
  }),
  Object.freeze({
    format: "e57",
    module: "pointcloud",
    rules: Object.freeze([
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x41, 0x53, 0x54, 0x4d, 0x2d, 0x45, 0x35, 0x37]) }),
    ]),
  }),
  Object.freeze({
    format: "drawing",
    module: "drawing",
    rules: Object.freeze([
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x5a, 0x4d, 0x44, 0x52]) }),
    ]),
  }),
  Object.freeze({
    format: "dxf",
    module: "drawing",
    rules: Object.freeze([
      Object.freeze({ kind: "lines", lines: Object.freeze(["0", "SECTION"]) }),
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x41, 0x75, 0x74, 0x6f, 0x43, 0x41, 0x44, 0x20, 0x42, 0x69, 0x6e, 0x61, 0x72, 0x79, 0x20, 0x44, 0x58, 0x46, 0x0d, 0x0a, 0x1a, 0x00]) }),
    ]),
  }),
  Object.freeze({
    format: "dwg",
    module: "drawing",
    rules: Object.freeze([
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x41, 0x43, 0x31, 0x30, 0x31, 0x32]) }),
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x41, 0x43, 0x31, 0x30, 0x31, 0x34]) }),
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x41, 0x43, 0x31, 0x30, 0x31, 0x35]) }),
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x41, 0x43, 0x31, 0x30, 0x31, 0x38]) }),
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x41, 0x43, 0x31, 0x30, 0x32, 0x31]) }),
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x41, 0x43, 0x31, 0x30, 0x32, 0x34]) }),
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x41, 0x43, 0x31, 0x30, 0x32, 0x37]) }),
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x41, 0x43, 0x31, 0x30, 0x33, 0x32]) }),
    ]),
  }),
  Object.freeze({
    format: "sxf",
    module: "drawing",
    rules: Object.freeze([
      Object.freeze({ kind: "lines", lines: Object.freeze(["ISO-10303-21;"]) }),
    ]),
  }),
  Object.freeze({
    format: "jww",
    module: "drawing",
    rules: Object.freeze([
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x4a, 0x77, 0x77, 0x44, 0x61, 0x74, 0x61, 0x2e]) }),
    ]),
  }),
  Object.freeze({
    format: "sima",
    module: "drawing",
    rules: Object.freeze([
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x47, 0x30, 0x30, 0x2c]) }),
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0xef, 0xbb, 0xbf, 0x47, 0x30, 0x30, 0x2c]) }),
      Object.freeze({ kind: "xml_root", name: "GI", namespace: "http://www.jsima.or.jp/JSIMASchema/201206" }),
      Object.freeze({ kind: "xml_root", name: "GI", namespace: "http://www.jsima.or.jp/JSIMASchema/201004" }),
    ]),
  }),
  Object.freeze({
    format: "tiff",
    module: "drawing",
    rules: Object.freeze([
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x49, 0x49, 0x2a, 0x00]) }),
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x4d, 0x4d, 0x00, 0x2a]) }),
    ]),
  }),
  Object.freeze({
    format: "landxml",
    module: "drawing",
    rules: Object.freeze([
      Object.freeze({ kind: "xml_root", name: "LandXML", namespace: "http://www.landxml.org/schema/LandXML-1.2" }),
    ]),
  }),
  Object.freeze({
    format: "citygml",
    module: "civil",
    rules: Object.freeze([
      Object.freeze({ kind: "xml_root", name: "CityModel", namespace: "http://www.opengis.net/citygml/2.0" }),
    ]),
  }),
  Object.freeze({
    format: "fgd",
    module: "civil",
    rules: Object.freeze([
      Object.freeze({ kind: "xml_root", name: "Dataset", namespace: "http://fgd.gsi.go.jp/spec/2008/FGD_GMLSchema" }),
    ]),
  }),
  Object.freeze({
    format: "stbridge",
    module: "bim",
    rules: Object.freeze([
      Object.freeze({ kind: "xml_root", name: "ST_BRIDGE", namespace: null }),
    ]),
  }),
  Object.freeze({
    format: "sxf",
    module: "drawing",
    rules: Object.freeze([
      Object.freeze({ kind: "zip_entry", suffixes: Object.freeze([".p21", ".sfc"]) }),
    ]),
  }),
  Object.freeze({
    format: "fgd",
    module: "civil",
    rules: Object.freeze([
      Object.freeze({ kind: "zip_name", prefixes: Object.freeze(["FG-GML-"]), suffixes: Object.freeze([".xml", ".zip"]) }),
    ]),
  }),
  Object.freeze({
    format: "ifc",
    module: "bim",
    rules: Object.freeze([
      Object.freeze({ kind: "bytes", offset: 0, bytes: Object.freeze([0x50, 0x4b, 0x03, 0x04]) }),
    ]),
  }),
]);

/** シーンのヘッダーの始まりの 4 バイト */
export const SCENE_MAGIC = "ZMSC";
/** シーンのメジャーバージョン。セクションの意味を変えるときに上げる */
export const SCENE_MAJOR = 1;
/** シーンのマイナーバージョン。セクションか値を足すたびに上げる */
export const SCENE_MINOR = 2;
/** 番号の「なし」 */
export const SCENE_NONE = 4294967295;

/** シーンのセクションの定義。番号の順 */
export const SCENE_SECTIONS = Object.freeze([
  Object.freeze({ name: "chunk_origins", type: "f64", width: 2 }),
  Object.freeze({ name: "chunk_bounds", type: "f32", width: 4 }),
  Object.freeze({ name: "chunk_lines", type: "u32", width: 1 }),
  Object.freeze({ name: "chunk_faces", type: "u32", width: 1 }),
  Object.freeze({ name: "chunk_texts", type: "u32", width: 1 }),
  Object.freeze({ name: "chunk_points", type: "u32", width: 1 }),
  Object.freeze({ name: "chunk_images", type: "u32", width: 1 }),
  Object.freeze({ name: "line_vertices", type: "u32", width: 1 }),
  Object.freeze({ name: "line_units", type: "u32", width: 1 }),
  Object.freeze({ name: "line_xy", type: "f32", width: 2 }),
  Object.freeze({ name: "face_rings", type: "u32", width: 1 }),
  Object.freeze({ name: "face_units", type: "u32", width: 1 }),
  Object.freeze({ name: "ring_vertices", type: "u32", width: 1 }),
  Object.freeze({ name: "face_xy", type: "f32", width: 2 }),
  Object.freeze({ name: "text_strings", type: "u32", width: 2 }),
  Object.freeze({ name: "text_xy", type: "f32", width: 2 }),
  Object.freeze({ name: "text_second", type: "f32", width: 2 }),
  Object.freeze({ name: "text_heights", type: "f32", width: 1 }),
  Object.freeze({ name: "text_widths", type: "f32", width: 1 }),
  Object.freeze({ name: "text_rotations", type: "f32", width: 1 }),
  Object.freeze({ name: "text_obliques", type: "f32", width: 1 }),
  Object.freeze({ name: "text_boxes", type: "f32", width: 1 }),
  Object.freeze({ name: "text_aligns", type: "u8", width: 2 }),
  Object.freeze({ name: "text_flags", type: "u8", width: 1 }),
  Object.freeze({ name: "text_lines", type: "u32", width: 1 }),
  Object.freeze({ name: "text_fonts", type: "u32", width: 1 }),
  Object.freeze({ name: "text_units", type: "u32", width: 1 }),
  Object.freeze({ name: "point_xy", type: "f32", width: 2 }),
  Object.freeze({ name: "point_rotations", type: "f32", width: 1 }),
  Object.freeze({ name: "point_markers", type: "u32", width: 4 }),
  Object.freeze({ name: "point_scales", type: "f32", width: 1 }),
  Object.freeze({ name: "point_units", type: "u32", width: 1 }),
  Object.freeze({ name: "point_style", type: "f32", width: 4 }),
  Object.freeze({ name: "image_names", type: "u32", width: 2 }),
  Object.freeze({ name: "image_pages", type: "u32", width: 2 }),
  Object.freeze({ name: "image_xy", type: "f32", width: 2 }),
  Object.freeze({ name: "image_edges", type: "f32", width: 4 }),
  Object.freeze({ name: "image_kinds", type: "u8", width: 1 }),
  Object.freeze({ name: "image_frames", type: "u8", width: 1 }),
  Object.freeze({ name: "image_units", type: "u32", width: 1 }),
  Object.freeze({ name: "unit_entities", type: "u32", width: 1 }),
  Object.freeze({ name: "unit_colors", type: "u32", width: 1 }),
  Object.freeze({ name: "unit_weights", type: "f32", width: 1 }),
  Object.freeze({ name: "unit_clips", type: "u32", width: 1 }),
  Object.freeze({ name: "unit_layers", type: "u32", width: 1 }),
  Object.freeze({ name: "entity_ids", type: "u32", width: 2 }),
  Object.freeze({ name: "entity_kinds", type: "u8", width: 1 }),
  Object.freeze({ name: "entity_paths", type: "u32", width: 1 }),
  Object.freeze({ name: "step_ids", type: "u32", width: 2 }),
  Object.freeze({ name: "step_cells", type: "u32", width: 2 }),
  Object.freeze({ name: "color_systems", type: "u8", width: 1 }),
  Object.freeze({ name: "color_codes", type: "u32", width: 1 }),
  Object.freeze({ name: "color_files", type: "u8", width: 4 }),
  Object.freeze({ name: "color_rgba", type: "u8", width: 4 }),
  Object.freeze({ name: "color_flags", type: "u8", width: 1 }),
  Object.freeze({ name: "clip_polygons", type: "u32", width: 1 }),
  Object.freeze({ name: "polygon_vertices", type: "u32", width: 1 }),
  Object.freeze({ name: "polygon_flags", type: "u8", width: 1 }),
  Object.freeze({ name: "clip_xy", type: "f64", width: 2 }),
  Object.freeze({ name: "layer_ids", type: "u32", width: 2 }),
  Object.freeze({ name: "font_names", type: "u32", width: 2 }),
  Object.freeze({ name: "strings", type: "u8", width: 1 }),
  Object.freeze({ name: "text_glyphs", type: "u32", width: 1 }),
  Object.freeze({ name: "glyph_shapes", type: "u32", width: 1 }),
  Object.freeze({ name: "glyph_axes", type: "f32", width: 4 }),
  Object.freeze({ name: "glyph_xy", type: "f32", width: 2 }),
  Object.freeze({ name: "shape_rings", type: "u32", width: 1 }),
  Object.freeze({ name: "outline_vertices", type: "u32", width: 1 }),
  Object.freeze({ name: "outline_xy", type: "f32", width: 2 }),
]);

/** シーンの列に入れる値の組 */
export const SCENE_VALUES = Object.freeze({
  horizontal: Object.freeze({
    left: 0,
    center: 1,
    right: 2,
    middle: 3,
    aligned: 4,
    fit: 5,
  }),
  vertical: Object.freeze({
    baseline: 0,
    bottom: 1,
    middle: 2,
    top: 3,
  }),
  text_flag: Object.freeze({
    backward: 1,
    upside_down: 2,
    vertical: 4,
    formatted: 8,
    stack_upper: 16,
    stack_lower: 32,
    height_frame: 64,
    height_em: 128,
  }),
  point_mark: Object.freeze({
    dot: 0,
    none: 1,
    plus: 2,
    cross: 3,
    tick: 4,
  }),
  point_frame: Object.freeze({
    circle: 1,
    square: 2,
  }),
  point_size: Object.freeze({
    length: 0,
    screen: 1,
  }),
  image_kind: Object.freeze({
    image: 0,
    pdf: 1,
    dwf: 2,
    dgn: 3,
  }),
  image_frame: Object.freeze({
    corners: 0,
    unit: 1,
  }),
  entity_kind: Object.freeze({
    line: 0,
    circle: 1,
    curve: 2,
    polyline: 3,
    text: 4,
    formatted: 5,
    dimension: 6,
    leader: 7,
    callout: 8,
    table: 9,
    underlay: 10,
    symbol: 11,
    hatch: 12,
    point: 13,
    attribute: 14,
  }),
  color_system: Object.freeze({
    none: 0,
    aci: 1,
    sxf: 2,
    jww: 3,
  }),
  color_flag: Object.freeze({
    unresolved: 1,
    foreground: 2,
  }),
});
