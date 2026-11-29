// 生成したファイル。手で直さない。
// 元は schema/boundary.toml で、`cargo xtask codegen` で作り直す。

//! API のバージョン・状態コード・関数の形（決定 0012・0015）。

/// ABI のメジャーバージョン。`zm_abi_version` が返す
pub const ABI_VERSION: u32 = 1;
/// メッセージのスキーマのメジャーバージョン。要求と応答の `v`
pub const SCHEMA_MAJOR: u64 = 1;
/// メッセージのスキーマのマイナーバージョン。`capabilities` が返す
pub const SCHEMA_MINOR: u64 = 132;

/// 状態コード。理由は応答の診断で返す
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// 成功した
    Ok,
    /// 操作が失敗した。応答に error の診断がある
    Failed,
    /// 引数が使えない（NULL、長さが合わない、使えない名前など）。応答は書かない
    Invalid,
    /// 別のスレッドが、同じセッションを使っている
    Busy,
    /// コアの不具合で止まった。セッションは閉じるしかない
    Panicked,
}

impl Status {
    /// すべての状態
    pub const ALL: &[Self] = &[
        Self::Ok,
        Self::Failed,
        Self::Invalid,
        Self::Busy,
        Self::Panicked,
    ];

    /// C の値（`ZM_OK` など）
    pub const fn code(self) -> i32 {
        match self {
            Self::Ok => 0,
            Self::Failed => 1,
            Self::Invalid => 2,
            Self::Busy => 3,
            Self::Panicked => 4,
        }
    }

    /// 名前（`ok` など）
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Failed => "failed",
            Self::Invalid => "invalid",
            Self::Busy => "busy",
            Self::Panicked => "panicked",
        }
    }
}

/// ネイティブのライブラリが出す関数の名前
pub const NATIVE_FUNCTIONS: &[&str] = &[
    "zm_abi_version",
    "zm_session_new",
    "zm_push",
    "zm_call",
    "zm_take",
    "zm_take_arrow",
    "zm_cancel",
    "zm_session_close",
    "zm_free",
];

/// wasm のモジュールが出す関数の名前
pub const WASM_FUNCTIONS: &[&str] = &[
    "zm_abi_version",
    "zm_session_new",
    "zm_push",
    "zm_push_owned",
    "zm_call",
    "zm_take",
    "zm_cancel",
    "zm_session_close",
    "zm_free",
    "zm_alloc",
    "zm_dealloc",
];

/// wasm のモジュール（決定 0013・0221）
#[non_exhaustive]
pub struct Module {
    /// 名前。zumen-abi の feature の名前
    pub name: &'static str,
    /// 読める形式
    pub formats: &'static [&'static str],
    /// 持つ op
    pub ops: &'static [&'static str],
}

/// wasm のモジュール
pub const MODULES: &[Module] = &[
    // 図面（DXF・DWG・SXF・JWW・SIMA・TIFF と、図面モデルのバイナリ）と、図面のレビュー。土木の線形（J-LandXML・SIMA）と、線形から作る図。電子納品の成果品・工事写真・ボーリング交換用データ
    Module {
        name: "drawing",
        formats: &[
            "dxf", "dwg", "sxf", "jww", "sima", "tiff", "landxml", "drawing",
        ],
        ops: &[
            "capabilities",
            "open",
            "close",
            "describe",
            "drawing",
            "entities",
            "apply",
            "apply_deferred",
            "save_deferred",
            "create",
            "convert",
            "convert_estimate",
            "tables",
            "scene",
            "check",
            "review_carry",
            "review_adopt",
            "review_scene",
            "civil",
            "civil_apply",
            "civil_drawing",
            "delivery_check",
            "delivery_apply",
            "photo",
            "boring",
            "lift",
            "render",
            "calibrations",
            "measure_distance",
            "measure",
            "intersect",
            "regions",
            "construct",
            "raster",
            "georeference",
            "drawing_diff",
            "extract_tables",
            "l1_records",
            "l1_record",
            "l1_apply",
        ],
    },
    // IFC と ST-Bridge と建物モデル、EXPRESS・IDS の照合と BCF。IFC4.3 の線形の上の所（決定 0253）
    Module {
        name: "bim",
        formats: &["ifc", "stbridge"],
        ops: &[
            "capabilities",
            "open",
            "close",
            "describe",
            "validate",
            "review_carry",
            "building",
            "building_elements",
            "ids_check",
            "review_adopt_ids",
            "bcf_read",
            "bcf_write",
            "building_apply",
            "create",
            "convert",
            "convert_estimate",
            "civil",
            "scene3d",
            "scene3d_export",
            "tiles3d_export",
            "building_drawing",
            "l1_records",
            "l1_record",
            "l1_apply",
        ],
    },
    // 土木の線形（J-LandXML・SIMA）と、地理の地物（CityGML・基盤地図情報・拡張 DM・GeoJSON・SIMA・GeoTIFF）
    Module {
        name: "civil",
        formats: &[
            "landxml", "citygml", "fgd", "extdm", "geojson", "sima", "tiff",
        ],
        ops: &[
            "capabilities",
            "open",
            "close",
            "describe",
            "convert",
            "convert_estimate",
            "civil",
            "civil_apply",
            "geo",
            "scene3d",
            "scene3d_export",
            "tiles3d_export",
            "georeference",
        ],
    },
    // 点群（LAS・LAZ・PLY・XYZ・E57・GeoTIFF の DEM）と、設計の TIN（J-LandXML）との差
    Module {
        name: "pointcloud",
        formats: &["las", "ply", "xyz", "e57", "tiff", "landxml"],
        ops: &[
            "capabilities",
            "open",
            "close",
            "describe",
            "convert",
            "convert_estimate",
            "civil",
            "pointcloud",
            "deviation",
            "scene3d",
            "scene3d_export",
            "tiles3d_export",
        ],
    },
    // プラグインの図面の形式を読み、図面モデルのバイナリにする
    Module {
        name: "plugin",
        formats: &[],
        ops: &["capabilities", "open", "close", "describe", "lift"],
    },
];

/// このビルドに入れたモジュールのどれかが、op を持つか
pub fn has_op(op: &str) -> bool {
    (cfg!(feature = "drawing")
        && matches!(
            op,
            "capabilities"
                | "open"
                | "close"
                | "describe"
                | "drawing"
                | "entities"
                | "apply"
                | "apply_deferred"
                | "save_deferred"
                | "create"
                | "convert"
                | "convert_estimate"
                | "tables"
                | "scene"
                | "check"
                | "review_carry"
                | "review_adopt"
                | "review_scene"
                | "civil"
                | "civil_apply"
                | "civil_drawing"
                | "delivery_check"
                | "delivery_apply"
                | "photo"
                | "boring"
                | "lift"
                | "render"
                | "calibrations"
                | "measure_distance"
                | "measure"
                | "intersect"
                | "regions"
                | "construct"
                | "raster"
                | "georeference"
                | "drawing_diff"
                | "extract_tables"
                | "l1_records"
                | "l1_record"
                | "l1_apply"
        ))
        || (cfg!(feature = "bim")
            && matches!(
                op,
                "capabilities"
                    | "open"
                    | "close"
                    | "describe"
                    | "validate"
                    | "review_carry"
                    | "building"
                    | "building_elements"
                    | "ids_check"
                    | "review_adopt_ids"
                    | "bcf_read"
                    | "bcf_write"
                    | "building_apply"
                    | "create"
                    | "convert"
                    | "convert_estimate"
                    | "civil"
                    | "scene3d"
                    | "scene3d_export"
                    | "tiles3d_export"
                    | "building_drawing"
                    | "l1_records"
                    | "l1_record"
                    | "l1_apply"
            ))
        || (cfg!(feature = "civil")
            && matches!(
                op,
                "capabilities"
                    | "open"
                    | "close"
                    | "describe"
                    | "convert"
                    | "convert_estimate"
                    | "civil"
                    | "civil_apply"
                    | "geo"
                    | "scene3d"
                    | "scene3d_export"
                    | "tiles3d_export"
                    | "georeference"
            ))
        || (cfg!(feature = "pointcloud")
            && matches!(
                op,
                "capabilities"
                    | "open"
                    | "close"
                    | "describe"
                    | "convert"
                    | "convert_estimate"
                    | "civil"
                    | "pointcloud"
                    | "deviation"
                    | "scene3d"
                    | "scene3d_export"
                    | "tiles3d_export"
            ))
        || (cfg!(feature = "plugin")
            && matches!(op, "capabilities" | "open" | "close" | "describe" | "lift"))
}

/// このビルドに入れたモジュールのどれかが、形式を持つか
pub fn has_format(format: &str) -> bool {
    (cfg!(feature = "drawing")
        && matches!(
            format,
            "dxf" | "dwg" | "sxf" | "jww" | "sima" | "tiff" | "landxml" | "drawing"
        ))
        || (cfg!(feature = "bim") && matches!(format, "ifc" | "stbridge"))
        || (cfg!(feature = "civil")
            && matches!(
                format,
                "landxml" | "citygml" | "fgd" | "extdm" | "geojson" | "sima" | "tiff"
            ))
        || (cfg!(feature = "pointcloud")
            && matches!(format, "las" | "ply" | "xyz" | "e57" | "tiff" | "landxml"))
}

/// 形式の判定。`rules` のどれかに合えば、`format` とする
#[non_exhaustive]
pub struct Detection {
    /// 形式
    pub format: &'static str,
    /// 形式を持つモジュール
    pub module: &'static str,
    /// 規則
    pub rules: &'static [zumen_sdk::Signature],
}

/// open が形式を判定する順と規則
pub const DETECTION: &[Detection] = &[
    Detection {
        format: "ifc",
        module: "bim",
        rules: &[zumen_sdk::Signature::StepSchema { prefix: b"IFC" }],
    },
    Detection {
        format: "las",
        module: "pointcloud",
        rules: &[zumen_sdk::Signature::Bytes {
            offset: 0,
            bytes: b"LASF",
        }],
    },
    Detection {
        format: "ply",
        module: "pointcloud",
        rules: &[zumen_sdk::Signature::Lines { lines: &[b"ply"] }],
    },
    Detection {
        format: "e57",
        module: "pointcloud",
        rules: &[zumen_sdk::Signature::Bytes {
            offset: 0,
            bytes: b"ASTM-E57",
        }],
    },
    Detection {
        format: "drawing",
        module: "drawing",
        rules: &[zumen_sdk::Signature::Bytes {
            offset: 0,
            bytes: b"ZMDR",
        }],
    },
    Detection {
        format: "dxf",
        module: "drawing",
        rules: &[
            zumen_sdk::Signature::Lines {
                lines: &[b"0", b"SECTION"],
            },
            zumen_sdk::Signature::Bytes {
                offset: 0,
                bytes: b"AutoCAD Binary DXF\x0d\x0a\x1a\x00",
            },
        ],
    },
    Detection {
        format: "dwg",
        module: "drawing",
        rules: &[
            zumen_sdk::Signature::Bytes {
                offset: 0,
                bytes: b"AC1012",
            },
            zumen_sdk::Signature::Bytes {
                offset: 0,
                bytes: b"AC1014",
            },
            zumen_sdk::Signature::Bytes {
                offset: 0,
                bytes: b"AC1015",
            },
            zumen_sdk::Signature::Bytes {
                offset: 0,
                bytes: b"AC1018",
            },
            zumen_sdk::Signature::Bytes {
                offset: 0,
                bytes: b"AC1021",
            },
            zumen_sdk::Signature::Bytes {
                offset: 0,
                bytes: b"AC1024",
            },
            zumen_sdk::Signature::Bytes {
                offset: 0,
                bytes: b"AC1027",
            },
            zumen_sdk::Signature::Bytes {
                offset: 0,
                bytes: b"AC1032",
            },
        ],
    },
    Detection {
        format: "sxf",
        module: "drawing",
        rules: &[zumen_sdk::Signature::Lines {
            lines: &[b"ISO-10303-21;"],
        }],
    },
    Detection {
        format: "jww",
        module: "drawing",
        rules: &[zumen_sdk::Signature::Bytes {
            offset: 0,
            bytes: b"JwwData.",
        }],
    },
    Detection {
        format: "sima",
        module: "drawing",
        rules: &[
            zumen_sdk::Signature::Bytes {
                offset: 0,
                bytes: b"G00,",
            },
            zumen_sdk::Signature::Bytes {
                offset: 0,
                bytes: b"\xef\xbb\xbfG00,",
            },
            zumen_sdk::Signature::XmlRoot {
                name: b"GI",
                namespace: Some(b"http://www.jsima.or.jp/JSIMASchema/201206"),
            },
            zumen_sdk::Signature::XmlRoot {
                name: b"GI",
                namespace: Some(b"http://www.jsima.or.jp/JSIMASchema/201004"),
            },
        ],
    },
    Detection {
        format: "tiff",
        module: "drawing",
        rules: &[
            zumen_sdk::Signature::Bytes {
                offset: 0,
                bytes: b"II*\x00",
            },
            zumen_sdk::Signature::Bytes {
                offset: 0,
                bytes: b"MM\x00*",
            },
        ],
    },
    Detection {
        format: "landxml",
        module: "drawing",
        rules: &[zumen_sdk::Signature::XmlRoot {
            name: b"LandXML",
            namespace: Some(b"http://www.landxml.org/schema/LandXML-1.2"),
        }],
    },
    Detection {
        format: "citygml",
        module: "civil",
        rules: &[zumen_sdk::Signature::XmlRoot {
            name: b"CityModel",
            namespace: Some(b"http://www.opengis.net/citygml/2.0"),
        }],
    },
    Detection {
        format: "fgd",
        module: "civil",
        rules: &[zumen_sdk::Signature::XmlRoot {
            name: b"Dataset",
            namespace: Some(b"http://fgd.gsi.go.jp/spec/2008/FGD_GMLSchema"),
        }],
    },
    Detection {
        format: "stbridge",
        module: "bim",
        rules: &[zumen_sdk::Signature::XmlRoot {
            name: b"ST_BRIDGE",
            namespace: None,
        }],
    },
    Detection {
        format: "sxf",
        module: "drawing",
        rules: &[zumen_sdk::Signature::ZipEntry {
            suffixes: &[b".p21", b".sfc"],
        }],
    },
    Detection {
        format: "fgd",
        module: "civil",
        rules: &[zumen_sdk::Signature::ZipName {
            prefixes: &[b"FG-GML-"],
            suffixes: &[b".xml", b".zip"],
        }],
    },
    Detection {
        format: "ifc",
        module: "bim",
        rules: &[zumen_sdk::Signature::Bytes {
            offset: 0,
            bytes: b"PK\x03\x04",
        }],
    },
];

// 関数の形が schema/boundary.toml と合うことを、コンパイルで確かめる
const _: unsafe extern "system" fn() -> u32 = crate::ffi::zm_abi_version;
const _: unsafe extern "system" fn(*const u8, usize, *mut *mut crate::ffi::SessionHandle) -> i32 =
    crate::ffi::zm_session_new;
const _: unsafe extern "system" fn(
    *mut crate::ffi::SessionHandle,
    *const u8,
    usize,
    *const u8,
    usize,
) -> i32 = crate::ffi::zm_push;
#[cfg(target_family = "wasm")]
const _: unsafe extern "system" fn(
    *mut crate::ffi::SessionHandle,
    *const u8,
    usize,
    *mut u8,
    usize,
) -> i32 = crate::ffi::zm_push_owned;
const _: unsafe extern "system" fn(
    *mut crate::ffi::SessionHandle,
    *const u8,
    usize,
    *mut crate::ffi::Buf,
) -> i32 = crate::ffi::zm_call;
const _: unsafe extern "system" fn(
    *mut crate::ffi::SessionHandle,
    u32,
    *mut crate::ffi::Buf,
) -> i32 = crate::ffi::zm_take;
#[cfg(not(target_family = "wasm"))]
const _: unsafe extern "system" fn(
    *mut crate::ffi::SessionHandle,
    u32,
    *mut crate::ffi::ArrowArrayStream,
) -> i32 = crate::ffi::zm_take_arrow;
const _: unsafe extern "system" fn(*mut crate::ffi::SessionHandle) = crate::ffi::zm_cancel;
const _: unsafe extern "system" fn(*mut crate::ffi::SessionHandle) = crate::ffi::zm_session_close;
const _: unsafe extern "system" fn(*mut crate::ffi::Buf) = crate::ffi::zm_free;
#[cfg(target_family = "wasm")]
const _: unsafe extern "system" fn(usize) -> *mut u8 = crate::ffi::zm_alloc;
#[cfg(target_family = "wasm")]
const _: unsafe extern "system" fn(*mut u8, usize) = crate::ffi::zm_dealloc;
