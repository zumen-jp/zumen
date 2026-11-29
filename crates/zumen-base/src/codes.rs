// 生成したファイル。手で直さない。
// 元は catalog/codes.toml で、`cargo xtask codegen` で作り直す。

//! 診断の code の定数（決定 0009）。台帳の名前の順に並べる。

use crate::code::{Code, Fidelity, Param, ParamType, Severity};

/// BCF でカメラの縦横比を保てないため、縦横比を落とした。reason は bcf-2.1（BCF 2.1 は AspectRatio を持たない）・non-positive（BCF 3.0 の AspectRatio が正でない）・missing（BCF 3.0 に AspectRatio がない）
///
/// `bcf.aspect-ratio.dropped`（0.4.0 から）
pub const BCF_ASPECT_RATIO_DROPPED: Code = Code::new(
    "bcf.aspect-ratio.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("location", ParamType::Text),
        Param::new("reason", ParamType::Text),
        Param::new("topic", ParamType::Text),
    ],
    &["reason"],
);

/// 3D カメラまたは切断面の値が条件を満たさないため、BCF に書けなかった。field は field_of_view・width・aspect_ratio・position・direction・up・clips
///
/// `bcf.camera.invalid`（0.4.0 から）
pub const BCF_CAMERA_INVALID: Code = Code::new(
    "bcf.camera.invalid",
    Severity::Error,
    None,
    &[
        Param::new("field", ParamType::Text),
        Param::new("location", ParamType::Text),
        Param::new("topic", ParamType::Text),
    ],
    &["field"],
);

/// 元の bcfzip と違うバージョンでは書き戻さない。バージョンの間で、写さない要素の形が違うため（#454）。original は元のバージョン、version は書くバージョン
///
/// `bcf.conversion.unsupported`（0.2.0 から）
pub const BCF_CONVERSION_UNSUPPORTED: Code = Code::new(
    "bcf.conversion.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("original", ParamType::Text),
        Param::new("version", ParamType::Text),
    ],
    &[],
);

/// IFC の GlobalId でない要素の ID（`i` と番号）は BCF で指せないので、参照から除いた
///
/// `bcf.element.unsupported`（0.2.0 から）
pub const BCF_ELEMENT_UNSUPPORTED: Code = Code::new(
    "bcf.element.unsupported",
    Severity::Warning,
    None,
    &[
        Param::new("id", ParamType::Text),
        Param::new("topic", ParamType::Text),
    ],
    &[],
);

/// 変更する topic の元の markup が UTF-8 でないため、未知の要素と属性を保って書き戻せない。変えていない topic は元のバイト列のまま保つ
///
/// `bcf.encoding.unsupported`（0.3.0 から）
pub const BCF_ENCODING_UNSUPPORTED: Code = Code::new(
    "bcf.encoding.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("encoding", ParamType::Text),
        Param::new("topic", ParamType::Text),
    ],
    &["encoding"],
);

/// bcfzip の中の項目が、そのバージョンの BCF の形に合わない。name は項目の名前、near は合わなかった要素か属性
///
/// `bcf.file.invalid`（0.2.0 から）
pub const BCF_FILE_INVALID: Code = Code::new(
    "bcf.file.invalid",
    Severity::Error,
    None,
    &[
        Param::new("name", ParamType::Text),
        Param::new("near", ParamType::Text),
    ],
    &["name"],
);

/// BCF に表せない場所なので、書かなかった。reason は plane（2D の場所）・target（ほかの対象）・camera（カメラがない）
///
/// `bcf.location.unsupported`（0.2.0 から）
pub const BCF_LOCATION_UNSUPPORTED: Code = Code::new(
    "bcf.location.unsupported",
    Severity::Warning,
    None,
    &[
        Param::new("location", ParamType::Text),
        Param::new("reason", ParamType::Text),
        Param::new("topic", ParamType::Text),
    ],
    &["reason"],
);

/// 図形（赤入れ・変更雲・注記・写真）は BCF に表せないので、書かなかった
///
/// `bcf.markup.unsupported`（0.2.0 から）
pub const BCF_MARKUP_UNSUPPORTED: Code = Code::new(
    "bcf.markup.unsupported",
    Severity::Warning,
    None,
    &[Param::new("id", ParamType::Text)],
    &[],
);

/// 照合の結果の出所（規則と診断）は BCF に表せないので、落とした
///
/// `bcf.origin.dropped`（0.2.0 から）
pub const BCF_ORIGIN_DROPPED: Code = Code::new(
    "bcf.origin.dropped",
    Severity::Info,
    None,
    &[Param::new("topic", ParamType::Text)],
    &[],
);

/// 書く bcfzip が ZIP64 を要する大きさになる。ZIP64 は書かない（決定 0220）
///
/// `bcf.size.unsupported`（0.2.0 から）
pub const BCF_SIZE_UNSUPPORTED: Code =
    Code::new("bcf.size.unsupported", Severity::Error, None, &[], &[]);

/// BCF の長さの単位換算ができないため、読み込みまたは書き出しを止めた。reason は unknown（単位不明）・mismatch（要求とカメラの単位の食い違い）・overflow（換算結果が有限に収まらない）
///
/// `bcf.unit.unsupported`（0.4.0 から）
pub const BCF_UNIT_UNSUPPORTED: Code = Code::new(
    "bcf.unit.unsupported",
    Severity::Error,
    None,
    &[Param::new("reason", ParamType::Text)],
    &["reason"],
);

/// BCF で必須の値が指摘にないので、引数の値を書いた。field は BCF の要素か属性の名前
///
/// `bcf.value.assumed`（0.2.0 から）
pub const BCF_VALUE_ASSUMED: Code = Code::new(
    "bcf.value.assumed",
    Severity::Info,
    None,
    &[
        Param::new("field", ParamType::Text),
        Param::new("topic", ParamType::Text),
    ],
    &["field"],
);

/// BCF で必須の値が、指摘にも引数にもない。field は BCF の要素か属性の名前
///
/// `bcf.value.missing`（0.2.0 から）
pub const BCF_VALUE_MISSING: Code = Code::new(
    "bcf.value.missing",
    Severity::Error,
    None,
    &[
        Param::new("field", ParamType::Text),
        Param::new("topic", ParamType::Text),
    ],
    &["field"],
);

/// 読まない BCF のバージョン。読むのは 2.1 と 3.0（決定 0214・0220）
///
/// `bcf.version.unsupported`（0.2.0 から）
pub const BCF_VERSION_UNSUPPORTED: Code = Code::new(
    "bcf.version.unsupported",
    Severity::Error,
    None,
    &[Param::new("version", ParamType::Text)],
    &[],
);

/// ボーリング交換用データの要素を読まなかった（#390）。読むのは位置・標高・地層・色調・観察記事・標準貫入試験・孔内水位で、ほかの試験・判定表・削孔の記録・調査会社などは読まない。要素の名前ごとに 1 つ
///
/// `boring.element.unsupported`（0.2.0 から）
pub const BORING_ELEMENT_UNSUPPORTED: Code = Code::new(
    "boring.element.unsupported",
    Severity::Info,
    None,
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// XML として読めないか、根の要素がボーリング情報でないので、ボーリング交換用データとして読まなかった（#390）
///
/// `boring.file.invalid`（0.2.0 から）
pub const BORING_FILE_INVALID: Code =
    Code::new("boring.file.invalid", Severity::Error, None, &[], &[]);

/// ボーリング交換用データの値が数かコードとして読めないので、その値を飛ばした（#390）。name は要素の名前
///
/// `boring.value.invalid`（0.2.0 から）
pub const BORING_VALUE_INVALID: Code = Code::new(
    "boring.value.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("name", ParamType::Text),
        Param::new("value", ParamType::Text),
    ],
    &["name"],
);

/// 展開・復号で作ったバイト数が上限を超えた
///
/// `budget.decoded-bytes.exceeded`（0.0.0 から）
pub const BUDGET_DECODED_BYTES_EXCEEDED: Code = Code::new(
    "budget.decoded-bytes.exceeded",
    Severity::Error,
    None,
    &[
        Param::new("limit", ParamType::UInt),
        Param::new("requested", ParamType::UInt),
    ],
    &[],
);

/// 入れ子と再帰の深さが上限を超えた
///
/// `budget.depth.exceeded`（0.0.0 から）
pub const BUDGET_DEPTH_EXCEEDED: Code = Code::new(
    "budget.depth.exceeded",
    Severity::Error,
    None,
    &[
        Param::new("limit", ParamType::UInt),
        Param::new("requested", ParamType::UInt),
    ],
    &[],
);

/// L2・L3 で作った要素の数が上限を超えた
///
/// `budget.elements.exceeded`（0.0.0 から）
pub const BUDGET_ELEMENTS_EXCEEDED: Code = Code::new(
    "budget.elements.exceeded",
    Severity::Error,
    None,
    &[
        Param::new("limit", ParamType::UInt),
        Param::new("requested", ParamType::UInt),
    ],
    &[],
);

/// 受け取ったバイト数が上限を超えた
///
/// `budget.input-bytes.exceeded`（0.0.0 から）
pub const BUDGET_INPUT_BYTES_EXCEEDED: Code = Code::new(
    "budget.input-bytes.exceeded",
    Severity::Error,
    None,
    &[
        Param::new("limit", ParamType::UInt),
        Param::new("requested", ParamType::UInt),
    ],
    &[],
);

/// 図面モデルのメモリ量が上限を超えた
///
/// `budget.model-bytes.exceeded`（0.4.0 から）
pub const BUDGET_MODEL_BYTES_EXCEEDED: Code = Code::new(
    "budget.model-bytes.exceeded",
    Severity::Error,
    None,
    &[
        Param::new("limit", ParamType::UInt),
        Param::new("requested", ParamType::UInt),
    ],
    &[],
);

/// L0・L1 で読んだレコードの数が上限を超えた
///
/// `budget.records.exceeded`（0.0.0 から）
pub const BUDGET_RECORDS_EXCEEDED: Code = Code::new(
    "budget.records.exceeded",
    Severity::Error,
    None,
    &[
        Param::new("limit", ParamType::UInt),
        Param::new("requested", ParamType::UInt),
    ],
    &[],
);

/// 幾何の分割で作った点・線・面の数が上限を超えた
///
/// `budget.segments.exceeded`（0.0.0 から）
pub const BUDGET_SEGMENTS_EXCEEDED: Code = Code::new(
    "budget.segments.exceeded",
    Severity::Error,
    None,
    &[
        Param::new("limit", ParamType::UInt),
        Param::new("requested", ParamType::UInt),
    ],
    &[],
);

/// 時間の上限に達した。ネイティブでの補助で、止まる所は環境で変わる
///
/// `budget.time.exceeded`（0.0.0 から）
pub const BUDGET_TIME_EXCEEDED: Code =
    Code::new("budget.time.exceeded", Severity::Error, None, &[], &[]);

/// ほかの単位に入らない繰り返しの回数が上限を超えた
///
/// `budget.work.exceeded`（0.0.0 から）
pub const BUDGET_WORK_EXCEEDED: Code = Code::new(
    "budget.work.exceeded",
    Severity::Error,
    None,
    &[
        Param::new("limit", ParamType::UInt),
        Param::new("requested", ParamType::UInt),
    ],
    &[],
);

/// 集合演算に失敗し使える直前の形を残した
///
/// `building.boolean.failed`（0.3.0 から）
pub const BUILDING_BOOLEAN_FAILED: Code = Code::new(
    "building.boolean.failed",
    Severity::Warning,
    Some(Fidelity::Drawn),
    &[
        Param::new("kind", ParamType::Text),
        Param::new("reason", ParamType::Text),
    ],
    &["kind", "reason"],
);

/// 切断または投影できない形の項目を図面から除いた
///
/// `building.drawing.dropped`（0.3.0 から）
pub const BUILDING_DRAWING_DROPPED: Code = Code::new(
    "building.drawing.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("reason", ParamType::Text)],
    &["reason"],
);

/// 切る階の配置・単位・切断条件などを解けず、図面を作れない
///
/// `building.drawing.failed`（0.4.0 から）
pub const BUILDING_DRAWING_FAILED: Code = Code::new(
    "building.drawing.failed",
    Severity::Error,
    None,
    &[Param::new("reason", ParamType::Text)],
    &["reason"],
);

/// 同じ GlobalId がもうあるので、後の要素はインスタンスの番号で ID を作った
///
/// `building.global-id.exists`（0.2.0 から）
pub const BUILDING_GLOBAL_ID_EXISTS: Code = Code::new(
    "building.global-id.exists",
    Severity::Warning,
    None,
    &[Param::new("global_id", ParamType::Text)],
    &[],
);

/// GlobalId が 22 文字でないか、使えない文字を含むので、インスタンスの番号で ID を作った
///
/// `building.global-id.invalid`（0.2.0 から）
pub const BUILDING_GLOBAL_ID_INVALID: Code = Code::new(
    "building.global-id.invalid",
    Severity::Warning,
    None,
    &[Param::new("global_id", ParamType::Text)],
    &[],
);

/// 図面への切り出しで点または交点を整数の格子へ移した
///
/// `building.grid.approximated`（0.3.0 から）
pub const BUILDING_GRID_APPROXIMATED: Code = Code::new(
    "building.grid.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[Param::new("spacing", ParamType::Float)],
    &["spacing"],
);

/// 同じ ID の要素がもうあるので、要素を足さなかった
///
/// `building.id.exists`（0.2.0 から）
pub const BUILDING_ID_EXISTS: Code = Code::new(
    "building.id.exists",
    Severity::Error,
    None,
    &[Param::new("id", ParamType::Text)],
    &[],
);

/// 建具の平面の表現もプロファイルの記号も使えず切断の形を描いた
///
/// `building.joinery.drawn`（0.3.0 から）
pub const BUILDING_JOINERY_DRAWN: Code = Code::new(
    "building.joinery.drawn",
    Severity::Warning,
    Some(Fidelity::Drawn),
    &[Param::new("reason", ParamType::Text)],
    &["reason"],
);

/// 図面の格子上で点に縮んだ辺または輪郭を除いた
///
/// `building.line.dropped`（0.3.0 から）
pub const BUILDING_LINE_DROPPED: Code = Code::new(
    "building.line.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("reason", ParamType::Text)],
    &["reason"],
);

/// 計測の境界を整数格子へ移した。間隔と移した点数を残す
///
/// `building.measure.approximated`（0.3.0 から）
pub const BUILDING_MEASURE_APPROXIMATED: Code = Code::new(
    "building.measure.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[
        Param::new("points", ParamType::UInt),
        Param::new("spacing", ParamType::Float),
    ],
    &["spacing", "points"],
);

/// 形または計測条件から数量を計算できなかった。記録済みの数量では補わない
///
/// `building.measure.failed`（0.3.0 から）
pub const BUILDING_MEASURE_FAILED: Code = Code::new(
    "building.measure.failed",
    Severity::Warning,
    None,
    &[Param::new("reason", ParamType::Text)],
    &["reason"],
);

/// 配置の連鎖が循環するので、配置なしにした
///
/// `building.placement.invalid`（0.2.0 から）
pub const BUILDING_PLACEMENT_INVALID: Code = Code::new(
    "building.placement.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 配置の親の要素が配置を持たないので、配置なしにした
///
/// `building.placement.missing`（0.2.0 から）
pub const BUILDING_PLACEMENT_MISSING: Code = Code::new(
    "building.placement.missing",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("id", ParamType::Text)],
    &[],
);

/// 連鎖が解けない配置（通り芯や線形の配置など）を含むので、配置なしにした
///
/// `building.placement.unsupported`（0.2.0 から）
pub const BUILDING_PLACEMENT_UNSUPPORTED: Code = Code::new(
    "building.placement.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &[],
);

/// 未対応または無効な形の項目を評価結果から除いた
///
/// `building.shape.dropped`（0.3.0 から）
pub const BUILDING_SHAPE_DROPPED: Code = Code::new(
    "building.shape.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("kind", ParamType::Text),
        Param::new("reason", ParamType::Text),
    ],
    &["kind", "reason"],
);

/// 開く文書の名前が、もう使われている
///
/// `call.document.exists`（0.0.0 から）
pub const CALL_DOCUMENT_EXISTS: Code = Code::new(
    "call.document.exists",
    Severity::Error,
    None,
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 名指しした文書がない
///
/// `call.document.missing`（0.0.0 から）
pub const CALL_DOCUMENT_MISSING: Code = Code::new(
    "call.document.missing",
    Severity::Error,
    None,
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 文書の種類で使えない op。図面の op に建物モデルの文書を、建物モデルの op に図面の文書を渡した
///
/// `call.document.unsupported`（0.2.0 から）
pub const CALL_DOCUMENT_UNSUPPORTED: Code = Code::new(
    "call.document.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("name", ParamType::Text),
        Param::new("op", ParamType::Text),
    ],
    &[],
);

/// 要求に、必要なフィールドがない
///
/// `call.field.missing`（0.0.0 から）
pub const CALL_FIELD_MISSING: Code = Code::new(
    "call.field.missing",
    Severity::Error,
    None,
    &[Param::new("pointer", ParamType::Text)],
    &[],
);

/// 要求に、このコアが知らないフィールドか、この形態（wasm など）では使えないフィールドがある
///
/// `call.field.unsupported`（0.0.0 から）
pub const CALL_FIELD_UNSUPPORTED: Code = Code::new(
    "call.field.unsupported",
    Severity::Error,
    None,
    &[Param::new("pointer", ParamType::Text)],
    &[],
);

/// 入力の形式を判定できない。または、このコアでは読めない形式
///
/// `call.format.unsupported`（0.0.0 から）
pub const CALL_FORMAT_UNSUPPORTED: Code = Code::new(
    "call.format.unsupported",
    Severity::Error,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// 名指しした入力がない
///
/// `call.input.missing`（0.0.0 から）
pub const CALL_INPUT_MISSING: Code = Code::new(
    "call.input.missing",
    Severity::Error,
    None,
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 要求が UTF-8 の JSON として読めない（文法・重なったキー・深すぎる入れ子・UTF-8 でないバイト）
///
/// `call.json.invalid`（0.0.0 から）
pub const CALL_JSON_INVALID: Code = Code::new(
    "call.json.invalid",
    Severity::Error,
    None,
    &[Param::new("offset", ParamType::UInt)],
    &[],
);

/// このコア（wasm ではこのモジュール）にない op
///
/// `call.op.unsupported`（0.0.0 から）
pub const CALL_OP_UNSUPPORTED: Code = Code::new(
    "call.op.unsupported",
    Severity::Error,
    None,
    &[Param::new("op", ParamType::Text)],
    &[],
);

/// 実行の形態が process のとき、子プロセスの CLI が落ちたか、答えが読めなかった。子プロセスは捨てたので、セッションを作り直す（決定 0013・0200）
///
/// `call.process.caught`（0.0.0 から）
pub const CALL_PROCESS_CAUGHT: Code =
    Code::new("call.process.caught", Severity::Error, None, &[], &[]);

/// 中断の合図を受けて止めた
///
/// `call.request.cancelled`（0.0.0 から）
pub const CALL_REQUEST_CANCELLED: Code =
    Code::new("call.request.cancelled", Severity::Error, None, &[], &[]);

/// 要求の値の型か範囲が、スキーマに合わない
///
/// `call.value.invalid`（0.0.0 から）
pub const CALL_VALUE_INVALID: Code = Code::new(
    "call.value.invalid",
    Severity::Error,
    None,
    &[Param::new("pointer", ParamType::Text)],
    &[],
);

/// 要求のバージョン v を、このコアが扱えない
///
/// `call.version.unsupported`（0.0.0 から）
pub const CALL_VERSION_UNSUPPORTED: Code = Code::new(
    "call.version.unsupported",
    Severity::Error,
    None,
    &[Param::new("version", ParamType::UInt)],
    &[],
);

/// カタログの入力が、カタログの形（schema/messages.json の catalog）に合わない
///
/// `catalog.file.invalid`（0.0.0 から）
pub const CATALOG_FILE_INVALID: Code = Code::new(
    "catalog.file.invalid",
    Severity::Error,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// 2007 より前のバージョンの DXF・DWG に書き戻す文字か名前に、ヘッダーのコード・ページで表せない文字がある。符号化して戻すと別の文字になるもの（ANSI_932 の ¥・‾・− など）も含む（決定 0192）
///
/// `change.character.unsupported`（0.0.0 から）
pub const CHANGE_CHARACTER_UNSUPPORTED: Code = Code::new(
    "change.character.unsupported",
    Severity::Error,
    None,
    &[Param::new("character", ParamType::Text)],
    &["character"],
);

/// 指定された要素の複写（copy）を書き戻せないので変更を拒んだ。kind は要素の種類、field は写せないもの、value はその理由
///
/// `change.copy.unsupported`（0.4.0 から）
pub const CHANGE_COPY_UNSUPPORTED: Code = Code::new(
    "change.copy.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("edit", ParamType::UInt),
        Param::new("field", ParamType::Text),
        Param::new("format", ParamType::Text),
        Param::new("kind", ParamType::Text),
        Param::new("value", ParamType::Text),
    ],
    &["edit", "kind", "field", "value", "format"],
);

/// 変更の一覧が持つ文書のハッシュが、今の文書のハッシュと違う（決定 0156）
///
/// `change.document.stale`（0.0.0 から）
pub const CHANGE_DOCUMENT_STALE: Code =
    Code::new("change.document.stale", Severity::Error, None, &[], &[]);

/// DWG に新しい図形を書き込むためのクラス宣言がない
///
/// `change.dwg-class.missing`（0.4.0 から）
pub const CHANGE_DWG_CLASS_MISSING: Code = Code::new(
    "change.dwg-class.missing",
    Severity::Error,
    None,
    &[
        Param::new("edit", ParamType::UInt),
        Param::new("kind", ParamType::Text),
    ],
    &["edit", "kind"],
);

/// このバージョンの DWG にはこの種類の新しい図形を書けない
///
/// `change.dwg-version.unsupported`（0.4.0 から）
pub const CHANGE_DWG_VERSION_UNSUPPORTED: Code = Code::new(
    "change.dwg-version.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("edit", ParamType::UInt),
        Param::new("kind", ParamType::Text),
        Param::new("version", ParamType::Text),
    ],
    &["edit", "kind", "version"],
);

/// この種類の変更を、この種類の要素について、元の形式のレコードに書き戻せない。扱う種類とフィールドは docs/formats/dxf.md に書く
///
/// `change.edit.unsupported`（0.0.0 から）
pub const CHANGE_EDIT_UNSUPPORTED: Code = Code::new(
    "change.edit.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("edit", ParamType::Text),
        Param::new("format", ParamType::Text),
        Param::new("kind", ParamType::Text),
    ],
    &[],
);

/// 変更が指す ID の要素か、足す先の空間・用紙が、今の図面にない（決定 0156）
///
/// `change.element.missing`（0.0.0 から）
pub const CHANGE_ELEMENT_MISSING: Code = Code::new(
    "change.element.missing",
    Severity::Error,
    None,
    &[Param::new("id", ParamType::Text)],
    &["id"],
);

/// 変更が持つ要素のハッシュが、今の要素のハッシュと違う（決定 0156）
///
/// `change.element.stale`（0.0.0 から）
pub const CHANGE_ELEMENT_STALE: Code = Code::new(
    "change.element.stale",
    Severity::Error,
    None,
    &[Param::new("id", ParamType::Text)],
    &["id"],
);

/// この形式の文書には、まだ変更を当てられない。今は DXF・DWG・JWW・SXF に当てる（決定 0139・0167・0168・0169）
///
/// `change.format.unsupported`（0.0.0 から）
pub const CHANGE_FORMAT_UNSUPPORTED: Code = Code::new(
    "change.format.unsupported",
    Severity::Error,
    None,
    &[Param::new("format", ParamType::Text)],
    &[],
);

/// 指定されたハッチングの追加を書き戻せないので変更を拒んだ
///
/// `change.hatch.unsupported`（0.3.0 から）
pub const CHANGE_HATCH_UNSUPPORTED: Code = Code::new(
    "change.hatch.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("edit", ParamType::UInt),
        Param::new("field", ParamType::Text),
        Param::new("format", ParamType::Text),
        Param::new("value", ParamType::Text),
    ],
    &["edit", "field", "value", "format"],
);

/// 同じ変更で足した表への参照を解く際に、要素の同一性を保てず、または作業領域を確保できず、変更を当てなかった
///
/// `change.references.failed`（0.3.0 から）
pub const CHANGE_REFERENCES_FAILED: Code = Code::new(
    "change.references.failed",
    Severity::Error,
    None,
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// 足す要素の色・線種・線幅を書いていない（レイヤかブロックに従う）が、元の形式の図形はそれを自分で持ち、レイヤかブロックに従う値を持たないので、書き戻せない。JWW の add は、色（点と線・円・円弧）と線種（線・円・円弧）を書き、ブロックに従う線幅も断る。SXF（SFC・P21）の add は、色（点マーカーと線分・折線・円・円弧）と、線種と線幅（線分・折線・円・円弧）を書く（決定 0290・0292）
///
/// `change.style.unsupported`（0.2.0 から）
pub const CHANGE_STYLE_UNSUPPORTED: Code = Code::new(
    "change.style.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("field", ParamType::Text),
        Param::new("format", ParamType::Text),
    ],
    &[],
);

/// 記号の定義の中に足す記号が、その定義を直接か間接に置く（自分を含む）ので、定義の入れ子が輪になる（#333）
///
/// `change.symbol-cycle.invalid`（0.0.0 から）
pub const CHANGE_SYMBOL_CYCLE_INVALID: Code = Code::new(
    "change.symbol-cycle.invalid",
    Severity::Error,
    None,
    &[
        Param::new("id", ParamType::Text),
        Param::new("name", ParamType::Text),
    ],
    &["id", "name"],
);

/// 指定された記号の定義の追加（add_symbol）を書き戻せないので変更を拒んだ。field は書けないフィールド、value はその理由
///
/// `change.symbol.unsupported`（0.4.0 から）
pub const CHANGE_SYMBOL_UNSUPPORTED: Code = Code::new(
    "change.symbol.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("edit", ParamType::UInt),
        Param::new("field", ParamType::Text),
        Param::new("format", ParamType::Text),
        Param::new("value", ParamType::Text),
    ],
    &["edit", "field", "value", "format"],
);

/// DWG の新しい表にセルの書式・結合・値などを保って追加できない
///
/// `change.table-cell.unsupported`（0.4.0 から）
pub const CHANGE_TABLE_CELL_UNSUPPORTED: Code = Code::new(
    "change.table-cell.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("column", ParamType::UInt),
        Param::new("edit", ParamType::UInt),
        Param::new("row", ParamType::UInt),
    ],
    &["edit", "row", "column"],
);

/// 指定した行高には既存の表スタイルの文字高と余白が収まらない
///
/// `change.table-height.unsupported`（0.4.0 から）
pub const CHANGE_TABLE_HEIGHT_UNSUPPORTED: Code = Code::new(
    "change.table-height.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("edit", ParamType::UInt),
        Param::new("row", ParamType::UInt),
    ],
    &["edit", "row"],
);

/// 新しい DWG の表に指定した表スタイルや表示用ブロックを書けない
///
/// `change.table-input.unsupported`（0.4.0 から）
pub const CHANGE_TABLE_INPUT_UNSUPPORTED: Code = Code::new(
    "change.table-input.unsupported",
    Severity::Error,
    None,
    &[Param::new("edit", ParamType::UInt)],
    &["edit"],
);

/// DWG の新しい表が参照する標準の表スタイルを一意に解決できない
///
/// `change.table-style.missing`（0.4.0 から）
pub const CHANGE_TABLE_STYLE_MISSING: Code = Code::new(
    "change.table-style.missing",
    Severity::Error,
    None,
    &[Param::new("edit", ParamType::UInt)],
    &["edit"],
);

/// DWG の既存の標準の表スタイルの書式を保って新しい表を作れない
///
/// `change.table-style.unsupported`（0.4.0 から）
pub const CHANGE_TABLE_STYLE_UNSUPPORTED: Code = Code::new(
    "change.table-style.unsupported",
    Severity::Error,
    None,
    &[Param::new("edit", ParamType::UInt)],
    &["edit"],
);

/// 文字や制御記号を符号化できないか、既存の表スタイルで一行に書けることを確認できない
///
/// `change.table-text.unsupported`（0.4.0 から）
pub const CHANGE_TABLE_TEXT_UNSUPPORTED: Code = Code::new(
    "change.table-text.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("column", ParamType::UInt),
        Param::new("edit", ParamType::UInt),
        Param::new("row", ParamType::UInt),
    ],
    &["edit", "row", "column"],
);

/// 表題行を自動で結合すると入力されたセルの内容が隠れる
///
/// `change.table-title.unsupported`（0.4.0 から）
pub const CHANGE_TABLE_TITLE_UNSUPPORTED: Code = Code::new(
    "change.table-title.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("column", ParamType::UInt),
        Param::new("edit", ParamType::UInt),
    ],
    &["edit", "column"],
);

/// 既存の表スタイルで指定の幅に一行で収まることを確認できない
///
/// `change.table-width.unsupported`（0.4.0 から）
pub const CHANGE_TABLE_WIDTH_UNSUPPORTED: Code = Code::new(
    "change.table-width.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("column", ParamType::UInt),
        Param::new("edit", ParamType::UInt),
        Param::new("row", ParamType::UInt),
    ],
    &["edit", "row", "column"],
);

/// 置き換える図形が、図形とともに動く XDATA（1011〜1013・1041・1042）を持つので、形の変更を書き戻せない（決定 0154）
///
/// `change.xdata.unsupported`（0.0.0 から）
pub const CHANGE_XDATA_UNSUPPORTED: Code = Code::new(
    "change.xdata.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("code", ParamType::Int),
        Param::new("kind", ParamType::Text),
    ],
    &[],
);

/// 座標系（srsName）を書いていないか、扱わない座標系なので、座標系を不明にし、形を移さなかった
///
/// `citygml.crs.unsupported`（0.2.0 から）
pub const CITYGML_CRS_UNSUPPORTED: Code = Code::new(
    "citygml.crs.unsupported",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// 地理の領域モデルに移さない要素なので、読まなかった
///
/// `citygml.element.unsupported`（0.2.0 から）
pub const CITYGML_ELEMENT_UNSUPPORTED: Code = Code::new(
    "citygml.element.unsupported",
    Severity::Warning,
    None,
    &[Param::new("element", ParamType::Text)],
    &["element"],
);

/// 形の参照（xlink:href）が同じ文書の gml:id を指さないので、参照した形を移さなかった
///
/// `citygml.reference.unsupported`（0.2.0 から）
pub const CITYGML_REFERENCE_UNSUPPORTED: Code = Code::new(
    "citygml.reference.unsupported",
    Severity::Warning,
    None,
    &[Param::new("href", ParamType::Text)],
    &["href"],
);

/// 要素の値が読めないので、その値か形を地理の領域モデルに移さなかった
///
/// `citygml.value.invalid`（0.2.0 から）
pub const CITYGML_VALUE_INVALID: Code = Code::new(
    "citygml.value.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("element", ParamType::Text),
        Param::new("field", ParamType::Text),
    ],
    &["element", "field"],
);

/// 横断の計画高を求められないため、相対高さを標高へ移さなかった
///
/// `civil.cross-section-height.unsupported`（0.3.0 から）
pub const CIVIL_CROSS_SECTION_HEIGHT_UNSUPPORTED: Code = Code::new(
    "civil.cross-section-height.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("distance", ParamType::Float),
        Param::new("profile", ParamType::Text),
    ],
    &[],
);

/// 図面モデルの形のない緩和曲線を、許容差の内の折れ線にして図に出した（決定 0231）。curve は種類の名前
///
/// `civil.curve.approximated`（0.2.0 から）
pub const CIVIL_CURVE_APPROXIMATED: Code = Code::new(
    "civil.curve.approximated",
    Severity::Info,
    None,
    &[
        Param::new("curve", ParamType::Text),
        Param::new("index", ParamType::UInt),
    ],
    &["curve"],
);

/// 線形の区間の曲線の種類から、位置を計算できない。区間の値は保った。curve は種類の名前
///
/// `civil.curve.unsupported`（0.2.0 から）
pub const CIVIL_CURVE_UNSUPPORTED: Code = Code::new(
    "civil.curve.unsupported",
    Severity::Warning,
    None,
    &[
        Param::new("curve", ParamType::Text),
        Param::new("index", ParamType::UInt),
    ],
    &["curve"],
);

/// 追加距離が、平面線形の範囲の外にある
///
/// `civil.distance.missing`（0.2.0 から）
pub const CIVIL_DISTANCE_MISSING: Code = Code::new(
    "civil.distance.missing",
    Severity::Warning,
    None,
    &[
        Param::new("distance", ParamType::Float),
        Param::new("length", ParamType::Float),
    ],
    &[],
);

/// 追加距離が縦断線形の範囲の外にあるので、高さを返さなかった
///
/// `civil.profile.missing`（0.2.0 から）
pub const CIVIL_PROFILE_MISSING: Code = Code::new(
    "civil.profile.missing",
    Severity::Info,
    None,
    &[Param::new("distance", ParamType::Float)],
    &[],
);

/// 線形の区間の初めの点が、前の区間の終わりから計算した点と、許容差より離れている。区間の初めの点をそのまま使った。gap はメートル
///
/// `civil.segment-start.invalid`（0.2.0 から）
pub const CIVIL_SEGMENT_START_INVALID: Code = Code::new(
    "civil.segment-start.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("gap", ParamType::Float),
        Param::new("index", ParamType::UInt),
        Param::new("tolerance", ParamType::Float),
    ],
    &[],
);

/// 線形の区間の値が使えない（長さが正でない、半径が 0 か有限でないなど）。index は区間の番号、field はフィールドの名前
///
/// `civil.segment.invalid`（0.2.0 から）
pub const CIVIL_SEGMENT_INVALID: Code = Code::new(
    "civil.segment.invalid",
    Severity::Error,
    None,
    &[
        Param::new("field", ParamType::Text),
        Param::new("index", ParamType::UInt),
    ],
    &["field"],
);

/// 測点の番号が 2^53 を超え、続く番号を f64 で表せないので、skipped 個の番号の測点を描かず、2^53 を超え丸まりうる番号の rounded 個の測点を、その番号と位置で描いた。平面図で 1 回だけ知らせる（#713）
///
/// `civil.station.approximated`（0.2.0 から）
pub const CIVIL_STATION_APPROXIMATED: Code = Code::new(
    "civil.station.approximated",
    Severity::Warning,
    None,
    &[
        Param::new("rounded", ParamType::UInt),
        Param::new("skipped", ParamType::UInt),
    ],
    &[],
);

/// 測点の値が、測点の不連続のために線形の places 個の所にあり、どれかを指定していないので、最初の所にした
///
/// `civil.station.assumed`（0.2.0 から）
pub const CIVIL_STATION_ASSUMED: Code = Code::new(
    "civil.station.assumed",
    Severity::Info,
    None,
    &[
        Param::new("places", ParamType::UInt),
        Param::new("station", ParamType::Text),
    ],
    &[],
);

/// 測点の表記を読めない
///
/// `civil.station.invalid`（0.2.0 から）
pub const CIVIL_STATION_INVALID: Code = Code::new(
    "civil.station.invalid",
    Severity::Warning,
    None,
    &[Param::new("station", ParamType::Text)],
    &[],
);

/// 測点の値が、線形のどの所にもない
///
/// `civil.station.missing`（0.2.0 から）
pub const CIVIL_STATION_MISSING: Code = Code::new(
    "civil.station.missing",
    Severity::Warning,
    None,
    &[Param::new("station", ParamType::Text)],
    &[],
);

/// 地表面の三角形が、範囲の外の点の番号を指すので、図に出さなかった（決定 0231）
///
/// `civil.triangle.invalid`（0.2.0 から）
pub const CIVIL_TRIANGLE_INVALID: Code = Code::new(
    "civil.triangle.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("surface", ParamType::Text),
        Param::new("triangle", ParamType::UInt),
    ],
    &["surface"],
);

/// 土木モデルの値を派生出力に表せないため、出力から除いた
///
/// `civil.value.dropped`（0.3.0 から）
pub const CIVIL_VALUE_DROPPED: Code = Code::new(
    "civil.value.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("kind", ParamType::Key),
        Param::new("target", ParamType::Key),
    ],
    &["kind", "target"],
);

/// 別の形式に書くとき、記号の属性を、記号から離した文字として書いた（決定 0206）
///
/// `convert.attribute.drawn`（0.0.0 から）
pub const CONVERT_ATTRIBUTE_DRAWN: Code = Code::new(
    "convert.attribute.drawn",
    Severity::Info,
    None,
    &[Param::new("format", ParamType::Text)],
    &[],
);

/// 別の形式に書くとき、この種類の要素か定義を書けないので落とした（決定 0206）。件数は種類ごとに数える
///
/// `convert.element.unsupported`（0.0.0 から）
pub const CONVERT_ELEMENT_UNSUPPORTED: Code = Code::new(
    "convert.element.unsupported",
    Severity::Warning,
    None,
    &[
        Param::new("format", ParamType::Text),
        Param::new("kind", ParamType::Key),
    ],
    &["kind"],
);

/// この形式には、まだ別の形式から書けない（決定 0206）
///
/// `convert.format.unsupported`（0.0.0 から）
pub const CONVERT_FORMAT_UNSUPPORTED: Code = Code::new(
    "convert.format.unsupported",
    Severity::Error,
    None,
    &[Param::new("format", ParamType::Text)],
    &[],
);

/// 別の形式への変換で値・参照・配置を変えた。種類と変更理由のキーごとに数え、忠実度の詳細は見積もりに返す（#360）
///
/// `convert.item.approximated`（0.3.0 から）
pub const CONVERT_ITEM_APPROXIMATED: Code = Code::new(
    "convert.item.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[
        Param::new("format", ParamType::Text),
        Param::new("kind", ParamType::Key),
        Param::new("reason", ParamType::Key),
    ],
    &["kind", "reason"],
);

/// 別の形式への変換で値・参照・配置を変えた。種類と変更理由のキーごとに数え、忠実度の詳細は見積もりに返す（#360）
///
/// `convert.item.drawn`（0.3.0 から）
pub const CONVERT_ITEM_DRAWN: Code = Code::new(
    "convert.item.drawn",
    Severity::Warning,
    Some(Fidelity::Drawn),
    &[
        Param::new("format", ParamType::Text),
        Param::new("kind", ParamType::Key),
        Param::new("reason", ParamType::Key),
    ],
    &["kind", "reason"],
);

/// 新しいファイルへの変換で画層の説明か透過性を出力できず、元の値を落とした。フィールドごとに数える
///
/// `convert.layer-field.dropped`（0.2.0 から）
pub const CONVERT_LAYER_FIELD_DROPPED: Code = Code::new(
    "convert.layer-field.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("field", ParamType::Key),
        Param::new("format", ParamType::Text),
    ],
    &["field"],
);

/// 別の形式に書くとき、横と縦の尺度の違うビューを、ビューの要素を用紙に写した要素にして書いた。曲線は用紙で 0.02 mm に収まる折れ線にした（決定 0238）
///
/// `convert.view.approximated`（0.2.0 から）
pub const CONVERT_VIEW_APPROXIMATED: Code = Code::new(
    "convert.view.approximated",
    Severity::Info,
    None,
    &[Param::new("format", ParamType::Text)],
    &[],
);

/// この形式には、まだ空の文書を作れない（#857）
///
/// `create.format.unsupported`（0.3.0 から）
pub const CREATE_FORMAT_UNSUPPORTED: Code = Code::new(
    "create.format.unsupported",
    Severity::Error,
    None,
    &[Param::new("format", ParamType::Text)],
    &[],
);

/// 図面から地図への変換を求める対応点の組に、有限でない値がある。index は 0 から数えた組の番号（#685）
///
/// `crs.control-point.invalid`（0.4.0 から）
pub const CRS_CONTROL_POINT_INVALID: Code = Code::new(
    "crs.control-point.invalid",
    Severity::Error,
    None,
    &[Param::new("index", ParamType::UInt)],
    &[],
);

/// 対応点の組が 2 つより少ないか、図面の点がすべて重なるか、求めた変換が有限でないので、図面から地図への相似の変換を求められなかった。points は渡した組の数（#685）
///
/// `crs.control-points.failed`（0.4.0 から）
pub const CRS_CONTROL_POINTS_FAILED: Code = Code::new(
    "crs.control-points.failed",
    Severity::Error,
    None,
    &[Param::new("points", ParamType::UInt)],
    &[],
);

/// 渡された測地系の変換のパラメーター（TKY2JGD・PatchJGD の形）の行が壊れていて読めない
///
/// `crs.datum-grid.invalid`（0.2.0 から）
pub const CRS_DATUM_GRID_INVALID: Code = Code::new(
    "crs.datum-grid.invalid",
    Severity::Error,
    None,
    &[Param::new("line", ParamType::UInt)],
    &[],
);

/// 座標系を JGD2011 に直すのに要る変換のパラメーター（TKY2JGD・PatchJGD）が渡されていないので、直さなかった
///
/// `crs.datum-grid.missing`（0.2.0 から）
pub const CRS_DATUM_GRID_MISSING: Code = Code::new(
    "crs.datum-grid.missing",
    Severity::Warning,
    None,
    &[
        Param::new("crs", ParamType::UInt),
        Param::new("grid", ParamType::Text),
    ],
    &["crs", "grid"],
);

/// 測地系の変換のパラメーターの格子点の並びから、3 次メッシュの間隔かその 5 倍の間隔を確認できず、読まなかった。どちらの間隔でも、南北か東西に隣り合う格子点が 1 組以上要る。5 倍の間隔なら、すべての格子点のコードの末位 2 桁が 00・05・50・55 でなければならない（決定 0286）
///
/// `crs.datum-grid.unsupported`（0.2.0 から）
pub const CRS_DATUM_GRID_UNSUPPORTED: Code = Code::new(
    "crs.datum-grid.unsupported",
    Severity::Error,
    None,
    &[],
    &[],
);

/// 点が変換のパラメーターの格子の範囲の外にあるか、囲む格子点が欠けているので、JGD2011 に直さなかった
///
/// `crs.datum-shift.missing`（0.2.0 から）
pub const CRS_DATUM_SHIFT_MISSING: Code = Code::new(
    "crs.datum-shift.missing",
    Severity::Warning,
    None,
    &[
        Param::new("grid", ParamType::Text),
        Param::new("latitude", ParamType::Float),
        Param::new("longitude", ParamType::Float),
    ],
    &["grid"],
);

/// DXF の GEODATA の座標系の定義から、扱う座標系の EPSG のコードを引けないので、図面から地図への変換を作らなかった。name は見つけた EPSG のコードか座標系の名前で、どちらもなければ空（#685）
///
/// `crs.geodata-crs.unsupported`（0.4.0 から）
pub const CRS_GEODATA_CRS_UNSUPPORTED: Code = Code::new(
    "crs.geodata-crs.unsupported",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// DXF の GEODATA の値が数でないか有限でないか、単位の倍率か北の向きが 0 なので、図面から地図への変換を作らなかった。code は値のグループ・コード（#685）
///
/// `crs.geodata.invalid`（0.4.0 から）
pub const CRS_GEODATA_INVALID: Code = Code::new(
    "crs.geodata.invalid",
    Severity::Error,
    None,
    &[Param::new("code", ParamType::UInt)],
    &["code"],
);

/// DXF の GEODATA が、図面から地図への変換を確かめていない設定（版 1・局所の格子でない座標の種類・尺度の推定・海面補正・Z でない上の向き・メッシュの面での対応・水平と垂直で違う単位の倍率・北か南が最初の軸の座標系）なので、変換を作らなかった。reason はその設定（#685）
///
/// `crs.geodata.unsupported`（0.4.0 から）
pub const CRS_GEODATA_UNSUPPORTED: Code = Code::new(
    "crs.geodata.unsupported",
    Severity::Warning,
    None,
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// 渡されたジオイドの格子（ISG format 2.0）が壊れていて読めない
///
/// `crs.geoid.invalid`（0.2.0 から）
pub const CRS_GEOID_INVALID: Code = Code::new(
    "crs.geoid.invalid",
    Severity::Error,
    None,
    &[Param::new("key", ParamType::Text)],
    &["key"],
);

/// 渡されたジオイドの格子は、扱わない形（点の並び・投影の座標・フィートの値・ほかの並びやバージョン）なので読まなかった
///
/// `crs.geoid.unsupported`（0.2.0 から）
pub const CRS_GEOID_UNSUPPORTED: Code = Code::new(
    "crs.geoid.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("key", ParamType::Text),
        Param::new("value", ParamType::Text),
    ],
    &["key", "value"],
);

/// 基準の違う高さ（標高と楕円体高など）の差は、引き算で決まらないので求めなかった
///
/// `crs.height-datum.unsupported`（0.2.0 から）
pub const CRS_HEIGHT_DATUM_UNSUPPORTED: Code = Code::new(
    "crs.height-datum.unsupported",
    Severity::Warning,
    None,
    &[
        Param::new("first", ParamType::Text),
        Param::new("second", ParamType::Text),
    ],
    &["first", "second"],
);

/// 形式が標高の成果（測地成果2011・2024）を書いていないので、成果を仮定した
///
/// `crs.height-realization.assumed`（0.2.0 から）
pub const CRS_HEIGHT_REALIZATION_ASSUMED: Code = Code::new(
    "crs.height-realization.assumed",
    Severity::Info,
    None,
    &[Param::new("realization", ParamType::Text)],
    &["realization"],
);

/// 成果の違う標高を一緒に使った。同じ地点でも数十 cm 違うことがある
///
/// `crs.height-realization.mixed`（0.2.0 から）
pub const CRS_HEIGHT_REALIZATION_MIXED: Code = Code::new(
    "crs.height-realization.mixed",
    Severity::Warning,
    None,
    &[
        Param::new("first", ParamType::Text),
        Param::new("second", ParamType::Text),
    ],
    &["first", "second"],
);

/// 点の平面直角座標と経緯度の換算ができない（値が有限でないか、緯度が ±90 度に届くか外か、系の原点との経度の差が ±90 度に届く）か、点が系の決まらない JGD2011 の経緯度なので、JGD2011 の平面直角座標に直さなかった。補正量の極端な格子で直した点などで起きる。crs は直そうとした点の座標系の EPSG のコード（#679）
///
/// `crs.projection.unsupported`（0.2.0 から）
pub const CRS_PROJECTION_UNSUPPORTED: Code = Code::new(
    "crs.projection.unsupported",
    Severity::Warning,
    None,
    &[Param::new("crs", ParamType::UInt)],
    &["crs"],
);

/// CSV に、その文字コードで直せないバイトがあるので、置き換えの字にした（#391）
///
/// `csv.encoding.invalid`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const CSV_ENCODING_INVALID: Code = Code::new(
    "csv.encoding.invalid",
    Severity::Warning,
    None,
    &[Param::new("encoding", ParamType::Text)],
    &[],
);

/// CSV の引用符が閉じていないので、終わりまでを 1 つの値にした（#391）。line は引用符の始まりの行
///
/// `csv.quote.invalid`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const CSV_QUOTE_INVALID: Code = Code::new(
    "csv.quote.invalid",
    Severity::Warning,
    None,
    &[Param::new("line", ParamType::UInt)],
    &[],
);

/// 管理 XML の変更の前提となるハッシュが現在の入力と違う（#866）
///
/// `delivery.edit-hash.stale`（0.3.0 から）
pub const DELIVERY_EDIT_HASH_STALE: Code =
    Code::new("delivery.edit-hash.stale", Severity::Error, None, &[], &[]);

/// 管理項目の変更先の経路に合う要素がない（#866）
///
/// `delivery.edit-path.missing`（0.3.0 から）
pub const DELIVERY_EDIT_PATH_MISSING: Code = Code::new(
    "delivery.edit-path.missing",
    Severity::Error,
    None,
    &[
        Param::new("index", ParamType::UInt),
        Param::new("step", ParamType::UInt),
    ],
    &[],
);

/// 管理ファイルを XML として読めないので、管理ファイルの記録に移さなかった
///
/// `delivery.file.invalid`（0.2.0 から）
pub const DELIVERY_FILE_INVALID: Code = Code::new(
    "delivery.file.invalid",
    Severity::Error,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// 成果品の中の名前に、空の部分・.・..・\ を含むか、/ で始まるので、そのファイルを読まなかった
///
/// `delivery.name.unsafe`（0.2.0 から）
pub const DELIVERY_NAME_UNSAFE: Code = Code::new(
    "delivery.name.unsafe",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// 点群と TIN の水平の座標系が違うので、標高の差を求めなかった
///
/// `deviation.crs.mixed`（0.2.0 から）
pub const DEVIATION_CRS_MIXED: Code = Code::new(
    "deviation.crs.mixed",
    Severity::Error,
    None,
    &[
        Param::new("points", ParamType::UInt),
        Param::new("surface", ParamType::UInt),
    ],
    &[],
);

/// 点群または設計面に高さの基準がないため、同じ現場基準の高さと仮定して比べた
///
/// `deviation.height-datum.assumed`（0.4.0 から）
pub const DEVIATION_HEIGHT_DATUM_ASSUMED: Code = Code::new(
    "deviation.height-datum.assumed",
    Severity::Warning,
    None,
    &[],
    &[],
);

/// 図面モデルのバイナリの、後のマイナーバージョンで足したフィールドを読み飛ばした
///
/// `drawing.binary-field.dropped`（0.2.0 から）
pub const DRAWING_BINARY_FIELD_DROPPED: Code = Code::new(
    "drawing.binary-field.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("minor", ParamType::UInt),
        Param::new("type", ParamType::Key),
    ],
    &["type"],
);

/// 図面モデルのバイナリの、後のマイナーバージョンで足したセクションを読み飛ばした
///
/// `drawing.binary-section.dropped`（0.2.0 から）
pub const DRAWING_BINARY_SECTION_DROPPED: Code = Code::new(
    "drawing.binary-section.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("minor", ParamType::UInt),
        Param::new("section", ParamType::UInt),
    ],
    &[],
);

/// 図面モデルのバイナリが形式の大きさか要素の数の上限を超える
///
/// `drawing.binary-size.exceeded`（0.2.0 から）
pub const DRAWING_BINARY_SIZE_EXCEEDED: Code = Code::new(
    "drawing.binary-size.exceeded",
    Severity::Error,
    None,
    &[],
    &[],
);

/// 図面モデルのバイナリが、このバージョンの知らない列挙の値（後のマイナーバージョンで足した値）を使っているので読めない
///
/// `drawing.binary-value.unsupported`（0.2.0 から）
pub const DRAWING_BINARY_VALUE_UNSUPPORTED: Code = Code::new(
    "drawing.binary-value.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("minor", ParamType::UInt),
        Param::new("type", ParamType::Key),
        Param::new("value", ParamType::UInt),
    ],
    &[],
);

/// 図面モデルのバイナリのメジャーバージョンを、このコアが読めない
///
/// `drawing.binary-version.unsupported`（0.2.0 から）
pub const DRAWING_BINARY_VERSION_UNSUPPORTED: Code = Code::new(
    "drawing.binary-version.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("major", ParamType::UInt),
        Param::new("supported", ParamType::UInt),
    ],
    &[],
);

/// 図面モデルのバイナリが壊れていて読めない。position は壊れた所のバイト目、reason は壊れ方
///
/// `drawing.binary.invalid`（0.2.0 から）
pub const DRAWING_BINARY_INVALID: Code = Code::new(
    "drawing.binary.invalid",
    Severity::Error,
    None,
    &[
        Param::new("position", ParamType::UInt),
        Param::new("reason", ParamType::Key),
    ],
    &[],
);

/// 用紙上の校正領域を、契約・値・付く先が不正か ID が重複していたため使わなかった。id は校正の ID、reason は理由
///
/// `drawing.calibration.invalid`（0.3.0 から）
pub const DRAWING_CALIBRATION_INVALID: Code = Code::new(
    "drawing.calibration.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("id", ParamType::Text),
        Param::new("reason", ParamType::Text),
    ],
    &["id", "reason"],
);

/// 図面の 2 版の比較で、対応する空間の座標軸の向きが異なるため比較できなかった
///
/// `drawing.diff-axes.mixed`（0.4.0 から）
pub const DRAWING_DIFF_AXES_MIXED: Code = Code::new(
    "drawing.diff-axes.mixed",
    Severity::Error,
    None,
    &[
        Param::new("after", ParamType::Key),
        Param::new("before", ParamType::Key),
        Param::new("place", ParamType::Text),
    ],
    &["place", "before", "after"],
);

/// 図面の 2 版の比較で、非有限の数値・異なる空間の長さ・空の形・外部資源のアンダーレイなどのため要素を幾何照合できず、未対応として残した
///
/// `drawing.diff-element.unsupported`（0.4.0 から）
pub const DRAWING_DIFF_ELEMENT_UNSUPPORTED: Code = Code::new(
    "drawing.diff-element.unsupported",
    Severity::Warning,
    None,
    &[
        Param::new("kind", ParamType::Key),
        Param::new("reason", ParamType::Key),
    ],
    &["kind", "reason"],
);

/// 図面の 2 版の比較で、曖昧な複数候補・許容差超過・同一キーでの種類不一致・重複キーのため要素を確定対応付けせず、追加・削除として残した
///
/// `drawing.diff-match.failed`（0.4.0 から）
pub const DRAWING_DIFF_MATCH_FAILED: Code = Code::new(
    "drawing.diff-match.failed",
    Severity::Warning,
    None,
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// 図面の 2 版の比較で、対応する空間または用紙の長さの単位が異なるため比較できなかった
///
/// `drawing.diff-unit.mixed`（0.4.0 から）
pub const DRAWING_DIFF_UNIT_MIXED: Code = Code::new(
    "drawing.diff-unit.mixed",
    Severity::Error,
    None,
    &[
        Param::new("after", ParamType::Key),
        Param::new("before", ParamType::Key),
        Param::new("place", ParamType::Text),
    ],
    &["place", "before", "after"],
);

/// モデル空間の要素の作図で、境界の曲線を折れ線へ近似した。tolerance は分割の目標で、切断点の誤差上限ではない
///
/// `drawing.element-construction.approximated`（0.4.0 から）
pub const DRAWING_ELEMENT_CONSTRUCTION_APPROXIMATED: Code = Code::new(
    "drawing.element-construction.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[
        Param::new("id", ParamType::Text),
        Param::new("tolerance", ParamType::Float),
    ],
    &["id", "tolerance"],
);

/// モデル空間の要素の作図の結果を求められなかった。id は対象の公開 ID、reason は失敗の理由。境界を含む計算で失敗した場合は target を指す
///
/// `drawing.element-construction.failed`（0.4.0 から）
pub const DRAWING_ELEMENT_CONSTRUCTION_FAILED: Code = Code::new(
    "drawing.element-construction.failed",
    Severity::Error,
    None,
    &[
        Param::new("id", ParamType::Text),
        Param::new("reason", ParamType::Key),
    ],
    &["id", "reason"],
);

/// モデル空間の要素の交わりを求めるとき曲線を折れ線へ近似した。tolerance は分割の目標で、交点の誤差上限ではない
///
/// `drawing.element-intersection.approximated`（0.4.0 から）
pub const DRAWING_ELEMENT_INTERSECTION_APPROXIMATED: Code = Code::new(
    "drawing.element-intersection.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[
        Param::new("id", ParamType::Text),
        Param::new("tolerance", ParamType::Float),
    ],
    &["id", "tolerance"],
);

/// モデル空間の 2 要素の交わりを求められなかった。id は対象の公開 ID、reason は失敗の理由。区間の組の計算で失敗した場合は first を指す
///
/// `drawing.element-intersection.failed`（0.4.0 から）
pub const DRAWING_ELEMENT_INTERSECTION_FAILED: Code = Code::new(
    "drawing.element-intersection.failed",
    Severity::Error,
    None,
    &[
        Param::new("id", ParamType::Text),
        Param::new("reason", ParamType::Key),
    ],
    &["id", "reason"],
);

/// モデル空間の要素の計測で曲線を折れ線へ近似した。tolerance は分割の目標で、計測値自体の誤差上限ではない
///
/// `drawing.element-measurement.approximated`（0.3.0 から）
pub const DRAWING_ELEMENT_MEASUREMENT_APPROXIMATED: Code = Code::new(
    "drawing.element-measurement.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[
        Param::new("id", ParamType::Text),
        Param::new("quantity", ParamType::Key),
        Param::new("tolerance", ParamType::Float),
    ],
    &["id", "quantity", "tolerance"],
);

/// モデル空間の要素または点の計測を完了できなかった。id は対象の公開 ID、quantity は求めた値、reason は失敗の理由
///
/// `drawing.element-measurement.failed`（0.3.0 から）
pub const DRAWING_ELEMENT_MEASUREMENT_FAILED: Code = Code::new(
    "drawing.element-measurement.failed",
    Severity::Error,
    None,
    &[
        Param::new("id", ParamType::Text),
        Param::new("quantity", ParamType::Key),
        Param::new("reason", ParamType::Key),
    ],
    &["id", "quantity", "reason"],
);

/// モデル空間の要素の閉領域を求めるとき曲線を折れ線へ近似した。tolerance は分割の目標で、境界の誤差上限ではない
///
/// `drawing.element-region.approximated`（0.4.0 から）
pub const DRAWING_ELEMENT_REGION_APPROXIMATED: Code = Code::new(
    "drawing.element-region.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[
        Param::new("id", ParamType::Text),
        Param::new("tolerance", ParamType::Float),
    ],
    &["id", "tolerance"],
);

/// モデル空間の要素の閉領域を求められなかった。id は対象の公開 ID、reason は失敗の理由。要素の集合の計算で失敗した場合は subject の最初の要素を指す
///
/// `drawing.element-region.failed`（0.4.0 から）
pub const DRAWING_ELEMENT_REGION_FAILED: Code = Code::new(
    "drawing.element-region.failed",
    Severity::Error,
    None,
    &[
        Param::new("id", ParamType::Text),
        Param::new("reason", ParamType::Key),
    ],
    &["id", "reason"],
);

/// 要素のスタイルか拡張の値を応答の型で表せず、または複製する領域を確保できず、指定したフィールドを返せなかった
///
/// `drawing.entity-details.failed`（0.3.0 から）
pub const DRAWING_ENTITY_DETAILS_FAILED: Code = Code::new(
    "drawing.entity-details.failed",
    Severity::Error,
    None,
    &[
        Param::new("id", ParamType::Text),
        Param::new("reason", ParamType::Key),
    ],
    &["id", "reason"],
);

/// entities で geometry を求めたが、要素の形を形の値で表せず（扱わない形、点と違う座標の系の長さを持つ形）、geometry を省いた。kind は要素の種類。場所は元のレコード
///
/// `drawing.entity-geometry.unsupported`（0.4.0 から）
pub const DRAWING_ENTITY_GEOMETRY_UNSUPPORTED: Code = Code::new(
    "drawing.entity-geometry.unsupported",
    Severity::Warning,
    None,
    &[Param::new("kind", ParamType::Key)],
    &["kind"],
);

/// 線種に添える文字の高さが有限の実数で表せず、結果に含めなかった
///
/// `drawing.mark-height.dropped`（0.0.0 から）
pub const DRAWING_MARK_HEIGHT_DROPPED: Code = Code::new(
    "drawing.mark-height.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 選んだ校正で用紙上の距離を測れなかった。id は校正の ID、reason は領域・用紙・座標・計算を使えない理由
///
/// `drawing.measurement.failed`（0.3.0 から）
pub const DRAWING_MEASUREMENT_FAILED: Code = Code::new(
    "drawing.measurement.failed",
    Severity::Error,
    None,
    &[
        Param::new("id", ParamType::Text),
        Param::new("reason", ParamType::Text),
    ],
    &["id", "reason"],
);

/// 図面の記号定義かビューの詳細を応答の型で表せず、または複製する領域を確保できなかった。id は定義か用紙の公開 ID、reason は失敗の理由
///
/// `drawing.metadata.failed`（0.3.0 から）
pub const DRAWING_METADATA_FAILED: Code = Code::new(
    "drawing.metadata.failed",
    Severity::Error,
    None,
    &[
        Param::new("id", ParamType::Text),
        Param::new("reason", ParamType::Key),
    ],
    &["id", "reason"],
);

/// 記号の配置が、道筋の外側の配置と同じ定義を置く（循環）ので、中をたどらなかった
///
/// `drawing.placement.invalid`（0.0.0 から）
pub const DRAWING_PLACEMENT_INVALID: Code = Code::new(
    "drawing.placement.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("id", ParamType::Text)],
    &["id"],
);

/// 罫線表または表題欄の抽出で、斜め線・隙間・重なり・曖昧なセル結合・文字の境界跨ぎ・枠外文字などのため要素をそのまま組み込まなかった。id は元要素の公開 ID、reason は理由
///
/// `drawing.table-extract.dropped`（0.4.0 から）
pub const DRAWING_TABLE_EXTRACT_DROPPED: Code = Code::new(
    "drawing.table-extract.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("id", ParamType::Text),
        Param::new("reason", ParamType::Key),
    ],
    &["id", "reason"],
);

/// 指定した空間または用紙からの表・表題欄の抽出を完了できなかった。id は対象の公開 ID、reason は失敗の理由
///
/// `drawing.table-extract.failed`（0.4.0 から）
pub const DRAWING_TABLE_EXTRACT_FAILED: Code = Code::new(
    "drawing.table-extract.failed",
    Severity::Error,
    None,
    &[
        Param::new("id", ParamType::Text),
        Param::new("reason", ParamType::Key),
    ],
    &["id", "reason"],
);

/// この DWG から読んでいないオブジェクトの変更や、まだ符号化できない値の変更は、DWG に書き戻せない
///
/// `dwg.change.unsupported`（0.0.0 から）
pub const DWG_CHANGE_UNSUPPORTED: Code = Code::new(
    "dwg.change.unsupported",
    Severity::Error,
    None,
    &[Param::new("kind", ParamType::Text)],
    &[],
);

/// DWG の CRC が、記録された値と合わない。読むのは続ける
///
/// `dwg.crc.invalid`（0.0.0 から）
pub const DWG_CRC_INVALID: Code = Code::new(
    "dwg.crc.invalid",
    Severity::Warning,
    None,
    &[Param::new("part", ParamType::Text)],
    &["part"],
);

/// DWG のオブジェクトに置くデータの、型を読めない
///
/// `dwg.data.invalid`（0.0.0 から）
pub const DWG_DATA_INVALID: Code = Code::new(
    "dwg.data.invalid",
    Severity::Error,
    None,
    &[Param::new("record", ParamType::UInt)],
    &[],
);

/// DWG のヘッダーは共有の表に取り出した変数だけを DXF に書いた。コンテナー固有の情報と未使用のクラスは引き継がない
///
/// `dwg.dxf-header.dropped`（0.2.0 から）
pub const DWG_DXF_HEADER_DROPPED: Code = Code::new(
    "dwg.dxf-header.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// DWG を DXF に再符号化するとき、出力の対象外のオブジェクトを除いた。元の種類ごとに数える
///
/// `dwg.dxf-record.dropped`（0.2.0 から）
pub const DWG_DXF_RECORD_DROPPED: Code = Code::new(
    "dwg.dxf-record.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// DWG を DXF に再符号化するとき、拡張辞書の組、出力しないリアクター・辞書項目・印刷スタイルの参照を除いた
///
/// `dwg.dxf-reference.dropped`（0.2.0 から）
pub const DWG_DXF_REFERENCE_DROPPED: Code = Code::new(
    "dwg.dxf-reference.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("code", ParamType::Int)],
    &["code"],
);

/// R2007（AC1021）など、まだ書き戻せないバージョンの DWG は変えられない
///
/// `dwg.edit.unsupported`（0.0.0 から）
pub const DWG_EDIT_UNSUPPORTED: Code = Code::new(
    "dwg.edit.unsupported",
    Severity::Error,
    None,
    &[Param::new("version", ParamType::Text)],
    &[],
);

/// DWG のヘッダー・オブジェクトのマップ・オブジェクトのレコードを読めない
///
/// `dwg.file.invalid`（0.0.0 から）
pub const DWG_FILE_INVALID: Code = Code::new(
    "dwg.file.invalid",
    Severity::Error,
    None,
    &[Param::new("part", ParamType::Text)],
    &[],
);

/// DWG の図形が指す画層のハンドルに LAYER がないので、画層の名前（8）を置かなかった
///
/// `dwg.layer.missing`（0.0.0 から）
pub const DWG_LAYER_MISSING: Code = Code::new(
    "dwg.layer.missing",
    Severity::Warning,
    None,
    &[Param::new("type", ParamType::Int)],
    &["type"],
);

/// DWG のオブジェクトのフィールドを読めないので、ハンドルだけを表に置いた
///
/// `dwg.object.invalid`（0.0.0 から）
pub const DWG_OBJECT_INVALID: Code = Code::new(
    "dwg.object.invalid",
    Severity::Warning,
    None,
    &[Param::new("type", ParamType::Int)],
    &["type"],
);

/// DWG の変更で名指ししたオブジェクトがない
///
/// `dwg.object.missing`（0.0.0 から）
pub const DWG_OBJECT_MISSING: Code = Code::new(
    "dwg.object.missing",
    Severity::Error,
    None,
    &[Param::new("record", ParamType::UInt)],
    &[],
);

/// DWG の図形が指す文字スタイル・ブロックなどのハンドルに、その型の表のレコードがないので、名前を置かなかった
///
/// `dwg.record.missing`（0.0.0 から）
pub const DWG_RECORD_MISSING: Code = Code::new(
    "dwg.record.missing",
    Severity::Warning,
    None,
    &[
        Param::new("code", ParamType::Int),
        Param::new("type", ParamType::Int),
    ],
    &["type", "code"],
);

/// R2010 からの DWG の表のスタイル・セルのスタイル・内容の書式は、まだ読めないので、表とセルの書式と文字の回転を図面モデルに移さなかった
///
/// `dwg.table-format.unsupported`（0.0.0 から）
pub const DWG_TABLE_FORMAT_UNSUPPORTED: Code = Code::new(
    "dwg.table-format.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// まだ扱えない型の DWG のオブジェクトを、種類を空にして表に置いた
///
/// `dwg.type.unsupported`（0.0.0 から）
pub const DWG_TYPE_UNSUPPORTED: Code = Code::new(
    "dwg.type.unsupported",
    Severity::Warning,
    None,
    &[Param::new("type", ParamType::Int)],
    &["type"],
);

/// R2000・R2004・R2007・R2010・R2013・R2018 でないバージョンの DWG は、まだ読めない
///
/// `dwg.version.unsupported`（0.0.0 から）
pub const DWG_VERSION_UNSUPPORTED: Code = Code::new(
    "dwg.version.unsupported",
    Severity::Error,
    None,
    &[Param::new("version", ParamType::Text)],
    &[],
);

/// DWG のオブジェクトの拡張データ（EED）を読めないので、その登録アプリケーションの拡張データを置かなかった
///
/// `dwg.xdata.invalid`（0.0.0 から）
pub const DWG_XDATA_INVALID: Code = Code::new(
    "dwg.xdata.invalid",
    Severity::Warning,
    None,
    &[Param::new("type", ParamType::Int)],
    &["type"],
);

/// 弧長寸法（ARC_DIMENSION）の引出線を、図面モデルに移さなかった。寸法は移した
///
/// `dxf.arc-dimension-leader.dropped`（0.0.0 から）
pub const DXF_ARC_DIMENSION_LEADER_DROPPED: Code = Code::new(
    "dxf.arc-dimension-leader.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// バイナリの DXF の変更で、値をグループ・コードの型のバイト列にできない
///
/// `dxf.binary-value.unsupported`（0.0.0 から）
pub const DXF_BINARY_VALUE_UNSUPPORTED: Code = Code::new(
    "dxf.binary-value.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("code", ParamType::Int),
        Param::new("record", ParamType::UInt),
    ],
    &[],
);

/// バイナリの DXF の、`offset` バイト目から始まるタグが途中で切れているか、実数の値が有限でない
///
/// `dxf.binary.invalid`（0.0.0 から）
pub const DXF_BINARY_INVALID: Code = Code::new(
    "dxf.binary.invalid",
    Severity::Error,
    None,
    &[Param::new("offset", ParamType::UInt)],
    &[],
);

/// バイナリの DXF は、まだ読めない（読めるようにしたので使わない）
///
/// `dxf.binary.unsupported`（0.0.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const DXF_BINARY_UNSUPPORTED: Code =
    Code::new("dxf.binary.unsupported", Severity::Error, None, &[], &[]);

/// 自分を直接か間接に配置するブロックの定義を、展開せずに図面モデルに移した
///
/// `dxf.block-cycle.invalid`（0.0.0 から）
pub const DXF_BLOCK_CYCLE_INVALID: Code = Code::new(
    "dxf.block-cycle.invalid",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 配置が指すブロックの定義がないので、配置だけを図面モデルに移した
///
/// `dxf.block.missing`（0.0.0 から）
pub const DXF_BLOCK_MISSING: Code = Code::new(
    "dxf.block.missing",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 表のセルの値のうち、図面モデルが持たない型（オブジェクトの参照・バイト列・結果の並び・一般の値）の値を移さなかった。表示する文字は移した
///
/// `dxf.cell-value.dropped`（0.0.0 から）
pub const DXF_CELL_VALUE_DROPPED: Code = Code::new(
    "dxf.cell-value.dropped",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[Param::new("type", ParamType::Int)],
    &["type"],
);

/// 図面モデルの要素の変更を、元の図形のレコードに書き戻せない。扱う種類とフィールドは docs/formats/dxf.md に書く（決定 0139）（change.edit.unsupported に移したので使わない）
///
/// `dxf.change.unsupported`（0.0.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const DXF_CHANGE_UNSUPPORTED: Code = Code::new(
    "dxf.change.unsupported",
    Severity::Error,
    None,
    &[Param::new("kind", ParamType::Text)],
    &[],
);

/// 記号の切り抜き（SPATIAL_FILTER）を読めず、切り抜かずに移した
///
/// `dxf.clip.dropped`（0.0.0 から）
pub const DXF_CLIP_DROPPED: Code = Code::new(
    "dxf.clip.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("code", ParamType::Int)],
    &["code"],
);

/// 2007 より前のバージョンで、対応表のないコード・ページの ASCII でない文字を読めないので、その文字の図形を図面モデルに移さなかった
///
/// `dxf.code-page.unsupported`（0.0.0 から）
pub const DXF_CODE_PAGE_UNSUPPORTED: Code = Code::new(
    "dxf.code-page.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// 図面モデルの変更が指す出所の要素が、今のファイルの実寸の空間の図形にない（決定 0139）（change.element.missing に移したので使わない）
///
/// `dxf.element.missing`（0.0.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const DXF_ELEMENT_MISSING: Code =
    Code::new("dxf.element.missing", Severity::Error, None, &[], &[]);

/// 出力先の DXF のバージョンにない種類の図形を、書かなかった
///
/// `dxf.entity.dropped`（0.0.0 から）
pub const DXF_ENTITY_DROPPED: Code = Code::new(
    "dxf.entity.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// 図形の拡張辞書の、XRECORD でない項目を、図面モデルに移さなかった
///
/// `dxf.extension-dictionary.dropped`（0.0.0 から）
pub const DXF_EXTENSION_DICTIONARY_DROPPED: Code = Code::new(
    "dxf.extension-dictionary.dropped",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[
        Param::new("key", ParamType::Text),
        Param::new("kind", ParamType::Text),
    ],
    &["key", "kind"],
);

/// 図形・画層・線種の拡張辞書の項目のうち、図面モデルのフィールドにする値でフィールドがまだないものと、AutoCAD のバージョンの往復の XRECORD を、図面モデルに移さなかった。元の形式の値は残る（決定 0157）
///
/// `dxf.extension-dictionary.unsupported`（0.0.0 から）
pub const DXF_EXTENSION_DICTIONARY_UNSUPPORTED: Code = Code::new(
    "dxf.extension-dictionary.unsupported",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[Param::new("key", ParamType::Text)],
    &["key"],
);

/// 出力先の DXF のバージョンにないグループ・コードのタグを、書かなかった
///
/// `dxf.group-code.dropped`（0.0.0 から）
pub const DXF_GROUP_CODE_DROPPED: Code = Code::new(
    "dxf.group-code.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("code", ParamType::Int),
        Param::new("kind", ParamType::Text),
    ],
    &["kind", "code"],
);

/// DXF の変更で名指ししたグループ・コードのタグが、レコードにない
///
/// `dxf.group-code.missing`（0.0.0 から）
pub const DXF_GROUP_CODE_MISSING: Code = Code::new(
    "dxf.group-code.missing",
    Severity::Error,
    None,
    &[
        Param::new("code", ParamType::Int),
        Param::new("record", ParamType::UInt),
    ],
    &[],
);

/// DXF のヘッダーに $HANDSEED がないか、16 進のハンドルとして読めないので、新しいハンドルを決められない
///
/// `dxf.handle-seed.missing`（0.0.0 から）
pub const DXF_HANDLE_SEED_MISSING: Code =
    Code::new("dxf.handle-seed.missing", Severity::Error, None, &[], &[]);

/// SPLINE の辺を持つ HATCH を、図面モデルに移さなかった
///
/// `dxf.hatch-spline.unsupported`（0.0.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const DXF_HATCH_SPLINE_UNSUPPORTED: Code = Code::new(
    "dxf.hatch-spline.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 出力先の DXF のバージョンで書けない値を持つヘッダーの変数を、書かなかった
///
/// `dxf.header-variable.dropped`（0.0.0 から）
pub const DXF_HEADER_VARIABLE_DROPPED: Code = Code::new(
    "dxf.header-variable.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// MULTILEADER の線ごとの色・線種・線幅・端部記号の上書きを、図面モデルに移さなかった。線は注記全体の指定で描く
///
/// `dxf.leader-line-style.dropped`（0.0.0 から）
pub const DXF_LEADER_LINE_STYLE_DROPPED: Code = Code::new(
    "dxf.leader-line-style.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 図面モデルにまだ移せない種類の図形を、移さなかった
///
/// `dxf.lift.dropped`（0.0.0 から）
pub const DXF_LIFT_DROPPED: Code = Code::new(
    "dxf.lift.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// 値がないか読めないか範囲の外なので、その図形を図面モデルに移さなかった
///
/// `dxf.lift.invalid`（0.0.0 から）
pub const DXF_LIFT_INVALID: Code = Code::new(
    "dxf.lift.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("code", ParamType::Int),
        Param::new("kind", ParamType::Text),
    ],
    &["kind", "code"],
);

/// 線種の要素の形か文字を読めないので、図面モデルに移さなかった。線と間の長さは移した
///
/// `dxf.line-type-element.dropped`（0.0.0 から）
pub const DXF_LINE_TYPE_ELEMENT_DROPPED: Code = Code::new(
    "dxf.line-type-element.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 段組みの MTEXT と複数行の属性を、図面モデルに移さなかった
///
/// `dxf.mtext-columns.unsupported`（0.0.0 から）
pub const DXF_MTEXT_COLUMNS_UNSUPPORTED: Code = Code::new(
    "dxf.mtext-columns.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// Z が 0 でないか、押し出しの向きが Z でない図形を、平面の図面モデルに移さなかった
///
/// `dxf.non-planar.dropped`（0.0.0 から）
pub const DXF_NON_PLANAR_DROPPED: Code = Code::new(
    "dxf.non-planar.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// この DXF の同じ種類のレコードから読んでいないオブジェクトの変更は、DXF に書き戻せない
///
/// `dxf.object.unsupported`（0.0.0 から）
pub const DXF_OBJECT_UNSUPPORTED: Code = Code::new(
    "dxf.object.unsupported",
    Severity::Error,
    None,
    &[Param::new("kind", ParamType::Text)],
    &[],
);

/// 長さの単位が分からず用紙の mm に直せないので、ペーパー空間の図形を図面モデルに移さなかった
///
/// `dxf.paper-space.dropped`（0.0.0 から）
pub const DXF_PAPER_SPACE_DROPPED: Code = Code::new(
    "dxf.paper-space.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// 有限でない実数は、DXF の値に書けない
///
/// `dxf.real.unsupported`（0.0.0 から）
pub const DXF_REAL_UNSUPPORTED: Code = Code::new(
    "dxf.real.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("code", ParamType::Int),
        Param::new("record", ParamType::UInt),
    ],
    &[],
);

/// DXF の変更で名指ししたレコードがない
///
/// `dxf.record.missing`（0.0.0 から）
pub const DXF_RECORD_MISSING: Code = Code::new(
    "dxf.record.missing",
    Severity::Error,
    None,
    &[Param::new("record", ParamType::UInt)],
    &[],
);

/// DXF の構造を区切るレコード（SECTION・ENDSEC・EOF）は、追加・削除できない
///
/// `dxf.record.unsafe`（0.0.0 から）
pub const DXF_RECORD_UNSAFE: Code = Code::new(
    "dxf.record.unsafe",
    Severity::Error,
    None,
    &[Param::new("record", ParamType::UInt)],
    &[],
);

/// 出力先の DXF のバージョンにないセクションを、書かなかった
///
/// `dxf.section.dropped`（0.0.0 から）
pub const DXF_SECTION_DROPPED: Code = Code::new(
    "dxf.section.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 出力先の DXF のバージョンにない表を、書かなかった
///
/// `dxf.table.dropped`（0.0.0 から）
pub const DXF_TABLE_DROPPED: Code = Code::new(
    "dxf.table.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// DXF のグループ・コードの行が整数でないか、値の行がない
///
/// `dxf.tag.invalid`（0.0.0 から）
pub const DXF_TAG_INVALID: Code = Code::new(
    "dxf.tag.invalid",
    Severity::Error,
    None,
    &[Param::new("line", ParamType::UInt)],
    &[],
);

/// DXF の変更で名指ししたタグが、レコードにない
///
/// `dxf.tag.missing`（0.0.0 から）
pub const DXF_TAG_MISSING: Code = Code::new(
    "dxf.tag.missing",
    Severity::Error,
    None,
    &[
        Param::new("record", ParamType::UInt),
        Param::new("tag", ParamType::UInt),
    ],
    &[],
);

/// コード・ページのバージョンに書くため、ASCII でない文字を `\U+XXXX` の表記にした
///
/// `dxf.text.equivalent`（0.0.0 から）
pub const DXF_TEXT_EQUIVALENT: Code = Code::new(
    "dxf.text.equivalent",
    Severity::Info,
    Some(Fidelity::Equivalent),
    &[],
    &[],
);

/// UTF-8 のバージョンの値が UTF-8 として読めないので、バイト列のまま書いた
///
/// `dxf.text.invalid`（0.0.0 から）
pub const DXF_TEXT_INVALID: Code = Code::new("dxf.text.invalid", Severity::Warning, None, &[], &[]);

/// ヘッダーの $INSUNITS がないか長さの単位でないので、実寸の単位を不明とした
///
/// `dxf.units.missing`（0.0.0 から）
pub const DXF_UNITS_MISSING: Code = Code::new("dxf.units.missing", Severity::Info, None, &[], &[]);

/// グループ・コードの型どおりに読めない値を、オブジェクトの表に文字列のまま置いた
///
/// `dxf.value.invalid`（0.0.0 から）
pub const DXF_VALUE_INVALID: Code = Code::new(
    "dxf.value.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("code", ParamType::Int),
        Param::new("kind", ParamType::Text),
    ],
    &["kind", "code"],
);

/// 書くとタグやレコードの区切りが変わる値（改行を含む値と、グループ・コード 0 の値の変更）を、DXF に書かなかった
///
/// `dxf.value.unsafe`（0.0.0 から）
pub const DXF_VALUE_UNSAFE: Code = Code::new(
    "dxf.value.unsafe",
    Severity::Error,
    None,
    &[
        Param::new("code", ParamType::Int),
        Param::new("record", ParamType::UInt),
    ],
    &[],
);

/// この組の DXF のバージョンの変更は、まだ扱えない
///
/// `dxf.version.unsupported`（0.0.0 から）
pub const DXF_VERSION_UNSUPPORTED: Code = Code::new(
    "dxf.version.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("from", ParamType::Text),
        Param::new("to", ParamType::Text),
    ],
    &[],
);

/// まだ扱えない設定を持つビューポートを、図面モデルに移さなかった
///
/// `dxf.viewport.unsupported`（0.0.0 から）
pub const DXF_VIEWPORT_UNSUPPORTED: Code = Code::new(
    "dxf.viewport.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("code", ParamType::Int)],
    &["code"],
);

/// 置き換える図形が、図形とともに動く XDATA（1011〜1013・1041・1042）を持つので、形の変更を書き戻せない（決定 0154）（change.xdata.unsupported に移したので使わない）
///
/// `dxf.xdata.unsupported`（0.0.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const DXF_XDATA_UNSUPPORTED: Code = Code::new(
    "dxf.xdata.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("code", ParamType::Int),
        Param::new("kind", ParamType::Text),
    ],
    &[],
);

/// 点群の領域モデルに持たない点のフィールドか、一部のスキャンだけが持つ属性を、移さなかった（決定 0232）
///
/// `e57.attribute.dropped`（0.2.0 から）
pub const E57_ATTRIBUTE_DROPPED: Code = Code::new(
    "e57.attribute.dropped",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[Param::new("attribute", ParamType::Text)],
    &["attribute"],
);

/// 直交の座標も球の座標も持たないスキャンなので、移さなかった
///
/// `e57.coordinates.missing`（0.2.0 から）
pub const E57_COORDINATES_MISSING: Code = Code::new(
    "e57.coordinates.missing",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("scan", ParamType::UInt)],
    &[],
);

/// 座標系の記述から EPSG のコードを読めないので、座標系を不明にした
///
/// `e57.crs.invalid`（0.2.0 から）
pub const E57_CRS_INVALID: Code = Code::new("e57.crs.invalid", Severity::Warning, None, &[], &[]);

/// 座標系の記述（coordinateMetadata）がないので、座標系を不明にした
///
/// `e57.crs.missing`（0.2.0 から）
pub const E57_CRS_MISSING: Code = Code::new("e57.crs.missing", Severity::Warning, None, &[], &[]);

/// 扱わない水平の座標系（平面直角座標系の JGD2011 でないもの）なので、座標系を不明にした
///
/// `e57.crs.unsupported`（0.2.0 から）
pub const E57_CRS_UNSUPPORTED: Code = Code::new(
    "e57.crs.unsupported",
    Severity::Warning,
    None,
    &[Param::new("epsg", ParamType::UInt)],
    &[],
);

/// ASTM-E57 の始まりか、ページ・XML・点のデータが読めない
///
/// `e57.file.invalid`（0.2.0 から）
pub const E57_FILE_INVALID: Code = Code::new(
    "e57.file.invalid",
    Severity::Error,
    None,
    &[Param::new("reason", ParamType::Text)],
    &[],
);

/// 画像（images2D）は点群の領域モデルに持たないので、移さなかった
///
/// `e57.image.dropped`（0.2.0 から）
pub const E57_IMAGE_DROPPED: Code = Code::new(
    "e57.image.dropped",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[Param::new("images", ParamType::UInt)],
    &[],
);

/// 座標の状態が無効か、向きだけの点を、移さなかった
///
/// `e57.point.dropped`（0.2.0 から）
pub const E57_POINT_DROPPED: Code = Code::new(
    "e57.point.dropped",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[Param::new("points", ParamType::UInt)],
    &[],
);

/// 点のデータが、スキャンの点の数より短いか壊れているので、読めた点だけを読んだ
///
/// `e57.points.invalid`（0.2.0 から）
pub const E57_POINTS_INVALID: Code = Code::new(
    "e57.points.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("expected", ParamType::UInt),
        Param::new("found", ParamType::UInt),
    ],
    &[],
);

/// 扱わない高さの座標系なので、高さの座標系を不明にした
///
/// `e57.vertical-crs.unsupported`（0.2.0 から）
pub const E57_VERTICAL_CRS_UNSUPPORTED: Code = Code::new(
    "e57.vertical-crs.unsupported",
    Severity::Warning,
    None,
    &[Param::new("epsg", ParamType::UInt)],
    &[],
);

/// 抽象の実体を、そのままインスタンスにしている
///
/// `express.abstract.invalid`（0.2.0 から）
pub const EXPRESS_ABSTRACT_INVALID: Code = Code::new(
    "express.abstract.invalid",
    Severity::Warning,
    None,
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// インスタンスの属性の数が、EXPRESS の実体の属性の数と違う
///
/// `express.attribute-count.invalid`（0.2.0 から）
pub const EXPRESS_ATTRIBUTE_COUNT_INVALID: Code = Code::new(
    "express.attribute-count.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("expected", ParamType::UInt),
        Param::new("found", ParamType::UInt),
        Param::new("kind", ParamType::Text),
    ],
    &["kind", "found"],
);

/// インスタンスの実体の名前が、EXPRESS にない
///
/// `express.entity.missing`（0.2.0 から）
pub const EXPRESS_ENTITY_MISSING: Code = Code::new(
    "express.entity.missing",
    Severity::Warning,
    None,
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// 利用者が渡した EXPRESS を読めないか、宣言のない名前・循環する型を使っている
///
/// `express.file.invalid`（0.2.0 から）
pub const EXPRESS_FILE_INVALID: Code = Code::new(
    "express.file.invalid",
    Severity::Error,
    None,
    &[
        Param::new("line", ParamType::UInt),
        Param::new("near", ParamType::Text),
    ],
    &[],
);

/// EXPRESS の WHERE・UNIQUE・RULE の規則は評価しない
///
/// `express.rule.unsupported`（0.2.0 から）
pub const EXPRESS_RULE_UNSUPPORTED: Code = Code::new(
    "express.rule.unsupported",
    Severity::Info,
    None,
    &[Param::new("rules", ParamType::UInt)],
    &[],
);

/// IFC の FILE_SCHEMA の名前が、渡した EXPRESS のスキーマの名前と違う。そのままチェックする
///
/// `express.schema.mixed`（0.2.0 から）
pub const EXPRESS_SCHEMA_MIXED: Code = Code::new(
    "express.schema.mixed",
    Severity::Warning,
    None,
    &[
        Param::new("file_schema", ParamType::Text),
        Param::new("schema", ParamType::Text),
    ],
    &[],
);

/// 属性の値が、EXPRESS の型に合わない
///
/// `express.value.invalid`（0.2.0 から）
pub const EXPRESS_VALUE_INVALID: Code = Code::new(
    "express.value.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("attribute", ParamType::Text),
        Param::new("expected", ParamType::Text),
        Param::new("kind", ParamType::Text),
        Param::new("position", ParamType::UInt),
    ],
    &["kind", "position"],
);

/// 省略できない属性が $ になっている
///
/// `express.value.missing`（0.2.0 から）
pub const EXPRESS_VALUE_MISSING: Code = Code::new(
    "express.value.missing",
    Severity::Warning,
    None,
    &[
        Param::new("attribute", ParamType::Text),
        Param::new("kind", ParamType::Text),
        Param::new("position", ParamType::UInt),
    ],
    &["kind", "position"],
);

/// インデックスレコードの座標系がないか、図郭の座標系が文書の座標系と違うので、図郭の形を移さなかった。sheet は図郭識別番号
///
/// `extdm.crs.unsupported`（0.2.0 から）
pub const EXTDM_CRS_UNSUPPORTED: Code = Code::new(
    "extdm.crs.unsupported",
    Severity::Warning,
    None,
    &[Param::new("sheet", ParamType::Text)],
    &[],
);

/// 円データ・円弧データを、座標値の単位の許容差の折れ線にした。kind はレコードタイプ（E3・E4）、tolerance は m
///
/// `extdm.curve.approximated`（0.2.0 から）
pub const EXTDM_CURVE_APPROXIMATED: Code = Code::new(
    "extdm.curve.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[
        Param::new("kind", ParamType::Text),
        Param::new("tolerance", ParamType::Float),
    ],
    &["kind"],
);

/// 図郭の測地成果識別コードが世界測地系か、書いていないので、JGD2011（JGD2024）の平面直角座標系と仮定した。JGD2000 とは区別できない。sheet は図郭識別番号
///
/// `extdm.datum.assumed`（0.2.0 から）
pub const EXTDM_DATUM_ASSUMED: Code = Code::new(
    "extdm.datum.assumed",
    Severity::Info,
    None,
    &[Param::new("sheet", ParamType::Text)],
    &[],
);

/// レコードのフィールドが読めないか足りないので、その値か形を地理の領域モデルに移さなかった。kind はレコードタイプ、field はフィールドの名前
///
/// `extdm.record.invalid`（0.2.0 から）
pub const EXTDM_RECORD_INVALID: Code = Code::new(
    "extdm.record.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("field", ParamType::Text),
        Param::new("kind", ParamType::Text),
    ],
    &["kind", "field"],
);

/// ヘッダーのない実データのレコードか、知らないレコードタイプのレコードなので、読まなかった。kind はレコードの初めの 2 文字
///
/// `extdm.record.unsupported`（0.2.0 から）
pub const EXTDM_RECORD_UNSUPPORTED: Code = Code::new(
    "extdm.record.unsupported",
    Severity::Warning,
    None,
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// インデックスレコードのバージョンが本仕様の 2 でない（旧 DM は 0）。同じ書式として読んだ
///
/// `extdm.version.unsupported`（0.2.0 から）
pub const EXTDM_VERSION_UNSUPPORTED: Code = Code::new(
    "extdm.version.unsupported",
    Severity::Warning,
    None,
    &[Param::new("version", ParamType::UInt)],
    &[],
);

/// 座標系（srsName）が扱わない座標系か、文書の座標系と違うので、その形を移さなかった
///
/// `fgd.crs.unsupported`（0.2.0 から）
pub const FGD_CRS_UNSUPPORTED: Code = Code::new(
    "fgd.crs.unsupported",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 地理の領域モデルに移さない要素なので、読まなかった
///
/// `fgd.element.unsupported`（0.2.0 から）
pub const FGD_ELEMENT_UNSUPPORTED: Code = Code::new(
    "fgd.element.unsupported",
    Severity::Warning,
    None,
    &[Param::new("element", ParamType::Text)],
    &["element"],
);

/// 基盤地図情報の配布のアーカイブの、FG-GML- で始まる .xml・.zip でない項目なので、読まなかった（決定 0251）
///
/// `fgd.entry.unsupported`（0.2.0 から）
pub const FGD_ENTRY_UNSUPPORTED: Code = Code::new(
    "fgd.entry.unsupported",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// DEM 区画の構成点の種別（地表面・表層面など）を点ごとには移さず、種別ごとの点の数だけを属性にした
///
/// `fgd.point-kind.dropped`（0.2.0 から）
pub const FGD_POINT_KIND_DROPPED: Code = Code::new(
    "fgd.point-kind.dropped",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[Param::new("element", ParamType::Text)],
    &["element"],
);

/// 形の参照（xlink:href）が同じ文書の gml:id を指さないので、参照した形を移さなかった
///
/// `fgd.reference.unsupported`（0.2.0 から）
pub const FGD_REFERENCE_UNSUPPORTED: Code = Code::new(
    "fgd.reference.unsupported",
    Severity::Warning,
    None,
    &[Param::new("href", ParamType::Text)],
    &["href"],
);

/// 要素の値が読めないので、その値か形を地理の領域モデルに移さなかった
///
/// `fgd.value.invalid`（0.2.0 から）
pub const FGD_VALUE_INVALID: Code = Code::new(
    "fgd.value.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("element", ParamType::Text),
        Param::new("field", ParamType::Text),
    ],
    &["element", "field"],
);

/// 地物の形を図面か 3D シーンへ移せず、その形を除いた。元の地物の ID と入力位置を保つ
///
/// `geo.geometry.unsupported`（0.3.0 から）
pub const GEO_GEOMETRY_UNSUPPORTED: Code = Code::new(
    "geo.geometry.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("form", ParamType::Key),
        Param::new("reason", ParamType::Key),
    ],
    &["form", "reason"],
);

/// 地物の頂点を投影し、その間を直線で結んだ。辺を細分化しておらず、投影による辺全体の誤差の上限は示さない。source と target は EPSG のコード
///
/// `geo.projection.approximated`（0.3.0 から）
pub const GEO_PROJECTION_APPROXIMATED: Code = Code::new(
    "geo.projection.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[
        Param::new("source", ParamType::UInt),
        Param::new("target", ParamType::UInt),
    ],
    &["source", "target"],
);

/// 経緯度の範囲の中心を投影した原点からの距離が最小の系を、計算用の平面直角座標系として仮定した。行政界による適用地域の判定ではない
///
/// `geo.zone.assumed`（0.3.0 から）
pub const GEO_ZONE_ASSUMED: Code = Code::new(
    "geo.zone.assumed",
    Severity::Info,
    None,
    &[Param::new("zone", ParamType::UInt)],
    &["zone"],
);

/// 地理の領域モデルの属性の値（有限でない実数など）が JSON の数値で表せないので、書き出さなかった
///
/// `geojson.attribute.dropped`（0.3.0 から）
pub const GEOJSON_ATTRIBUTE_DROPPED: Code = Code::new(
    "geojson.attribute.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// RFC 7946 で廃止された旧版の crs メンバーを無視し、WGS 84（経度・緯度）として読んだ
///
/// `geojson.crs.dropped`（0.3.0 から）
pub const GEOJSON_CRS_DROPPED: Code = Code::new(
    "geojson.crs.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 地理の領域モデルの座標系が不明なため、WGS 84 の GeoJSON に書き出せない
///
/// `geojson.crs.missing`（0.3.0 から）
pub const GEOJSON_CRS_MISSING: Code =
    Code::new("geojson.crs.missing", Severity::Error, None, &[], &[]);

/// 地理の領域モデルの座標系が補正格子なしに WGS 84 へ換算できないため、GeoJSON に書き出せない
///
/// `geojson.crs.unsupported`（0.3.0 から）
pub const GEOJSON_CRS_UNSUPPORTED: Code = Code::new(
    "geojson.crs.unsupported",
    Severity::Error,
    None,
    &[Param::new("epsg", ParamType::UInt)],
    &[],
);

/// JGD2011（JGD2024）の経緯度（または平面直角座標から逆投影した経緯度）を、そのまま WGS 84 の経緯度として書いた
///
/// `geojson.datum.approximated`（0.3.0 から）
pub const GEOJSON_DATUM_APPROXIMATED: Code = Code::new(
    "geojson.datum.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[Param::new("epsg", ParamType::UInt)],
    &["epsg"],
);

/// JSON として読めないか、根が RFC 7946 の GeoJSON オブジェクトでない
///
/// `geojson.file.invalid`（0.3.0 から）
pub const GEOJSON_FILE_INVALID: Code = Code::new(
    "geojson.file.invalid",
    Severity::Error,
    None,
    &[Param::new("offset", ParamType::UInt)],
    &[],
);

/// 点数不足や投影範囲外などで GeoJSON の規則を満たさない形を、書き出さなかった
///
/// `geojson.geometry.dropped`（0.3.0 から）
pub const GEOJSON_GEOMETRY_DROPPED: Code = Code::new(
    "geojson.geometry.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("form", ParamType::Key)],
    &["form"],
);

/// GeoJSON の座標配列が RFC 7946 の規則（数値 2 つ以上・緯度の範囲・LineString 2 点以上・線形環 4 点以上で閉合）を満たさないので、その形を移さなかった
///
/// `geojson.geometry.invalid`（0.3.0 から）
pub const GEOJSON_GEOMETRY_INVALID: Code = Code::new(
    "geojson.geometry.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("kind", ParamType::Text),
        Param::new("reason", ParamType::Key),
    ],
    &["kind", "reason"],
);

/// properties の値（null や配列など）が地理の領域モデルの属性で表せないので、移さなかった
///
/// `geojson.property.dropped`（0.3.0 から）
pub const GEOJSON_PROPERTY_DROPPED: Code = Code::new(
    "geojson.property.dropped",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 地理の領域モデルの立体・面の集まりを、鉛直な退化面を除いて GeoJSON の面（Polygon）に近似して書いた
///
/// `geojson.solid.approximated`（0.3.0 から）
pub const GEOJSON_SOLID_APPROXIMATED: Code = Code::new(
    "geojson.solid.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// FeatureCollection や GeometryCollection の要素の type が、期待する GeoJSON の型でないので移さなかった
///
/// `geojson.type.unsupported`（0.3.0 から）
pub const GEOJSON_TYPE_UNSUPPORTED: Code = Code::new(
    "geojson.type.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// 曲線や回転面を弦の誤差で分割してメッシュにした
///
/// `geom3d.curve.approximated`（0.3.0 から）
pub const GEOM3D_CURVE_APPROXIMATED: Code = Code::new(
    "geom3d.curve.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[Param::new("chord", ParamType::Float)],
    &["chord"],
);

/// 面の境界にある T 字の継ぎ目を分けて同じ形のメッシュにした
///
/// `geom3d.edge.equivalent`（0.3.0 から）
pub const GEOM3D_EDGE_EQUIVALENT: Code = Code::new(
    "geom3d.edge.equivalent",
    Severity::Info,
    Some(Fidelity::Equivalent),
    &[],
    &[],
);

/// 面積のない多角形または三角形を評価したメッシュから除いた
///
/// `geom3d.face.dropped`（0.3.0 から）
pub const GEOM3D_FACE_DROPPED: Code = Code::new(
    "geom3d.face.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// ブーリアンの前に点を局所の格子へ移した
///
/// `geom3d.grid.approximated`（0.3.0 から）
pub const GEOM3D_GRID_APPROXIMATED: Code = Code::new(
    "geom3d.grid.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[Param::new("spacing", ParamType::Float)],
    &["spacing"],
);

/// 禁じる仕様の、適用の条件に合う要素がある（指摘）
///
/// `ids.applicability.exists`（0.2.0 から）
pub const IDS_APPLICABILITY_EXISTS: Code = Code::new(
    "ids.applicability.exists",
    Severity::Error,
    None,
    &[Param::new("specification", ParamType::Text)],
    &[],
);

/// 必須の仕様に、適用の条件に合う要素がない（指摘）
///
/// `ids.applicability.missing`（0.2.0 から）
pub const IDS_APPLICABILITY_MISSING: Code = Code::new(
    "ids.applicability.missing",
    Severity::Error,
    None,
    &[Param::new("specification", ParamType::Text)],
    &[],
);

/// 要素が適用の条件に合うかを確かめられない（指摘）
///
/// `ids.applicability.unsupported`（0.2.0 から）
pub const IDS_APPLICABILITY_UNSUPPORTED: Code = Code::new(
    "ids.applicability.unsupported",
    Severity::Info,
    None,
    &[Param::new("specification", ParamType::Text)],
    &[],
);

/// 知らない facet。その facet は確かめられないとする
///
/// `ids.facet.unsupported`（0.2.0 から）
pub const IDS_FACET_UNSUPPORTED: Code = Code::new(
    "ids.facet.unsupported",
    Severity::Info,
    None,
    &[Param::new("kind", ParamType::Text)],
    &[],
);

/// IDS の XML の構造が、IDS 1.0 に合わない。near は合わなかった要素か属性
///
/// `ids.file.invalid`（0.2.0 から）
pub const IDS_FILE_INVALID: Code = Code::new(
    "ids.file.invalid",
    Severity::Error,
    None,
    &[Param::new("near", ParamType::Text)],
    &[],
);

/// 要素が要件の facet を満たさない（指摘）。任意の要件なら warning で返す
///
/// `ids.requirement.invalid`（0.2.0 から）
pub const IDS_REQUIREMENT_INVALID: Code = Code::new(
    "ids.requirement.invalid",
    Severity::Error,
    None,
    &[
        Param::new("cardinality", ParamType::Text),
        Param::new("facet", ParamType::Text),
        Param::new("specification", ParamType::Text),
    ],
    &[],
);

/// 要素が要件の facet を満たすかを確かめられない（指摘）
///
/// `ids.requirement.unsupported`（0.2.0 から）
pub const IDS_REQUIREMENT_UNSUPPORTED: Code = Code::new(
    "ids.requirement.unsupported",
    Severity::Info,
    None,
    &[
        Param::new("facet", ParamType::Text),
        Param::new("specification", ParamType::Text),
    ],
    &[],
);

/// 読まない値の制約か、読めない式。その制約は確かめられないとする
///
/// `ids.restriction.unsupported`（0.2.0 から）
pub const IDS_RESTRICTION_UNSUPPORTED: Code = Code::new(
    "ids.restriction.unsupported",
    Severity::Info,
    None,
    &[Param::new("kind", ParamType::Text)],
    &[],
);

/// 仕様の対象の IFC のバージョンに、建物モデルのスキーマがない
///
/// `ids.version.mixed`（0.2.0 から）
pub const IDS_VERSION_MIXED: Code = Code::new(
    "ids.version.mixed",
    Severity::Warning,
    None,
    &[
        Param::new("schema", ParamType::Text),
        Param::new("specification", ParamType::Text),
    ],
    &[],
);

/// 線形の区間の種類が土木の領域モデルにないので、その区間を写さなかった
///
/// `ifc.alignment-segment.unsupported`（0.2.0 から）
pub const IFC_ALIGNMENT_SEGMENT_UNSUPPORTED: Code = Code::new(
    "ifc.alignment-segment.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("kind", ParamType::Key),
        Param::new("type", ParamType::Key),
    ],
    &["kind", "type"],
);

/// 意味を持つ位置の値が、期待した型でないので読まなかった
///
/// `ifc.attribute.invalid`（0.2.0 から）
pub const IFC_ATTRIBUTE_INVALID: Code = Code::new(
    "ifc.attribute.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("kind", ParamType::Key),
        Param::new("position", ParamType::UInt),
    ],
    &["kind", "position"],
);

/// 地表面と横断の形は、まだ土木の領域モデルに写さない
///
/// `ifc.civil-geometry.dropped`（0.2.0 から）
pub const IFC_CIVIL_GEOMETRY_DROPPED: Code = Code::new(
    "ifc.civil-geometry.dropped",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Key)],
    &["kind"],
);

/// プロジェクトの長さか平面角の単位が解けないので、メートルかラジアンとした
///
/// `ifc.civil-unit.assumed`（0.2.0 から）
pub const IFC_CIVIL_UNIT_ASSUMED: Code = Code::new(
    "ifc.civil-unit.assumed",
    Severity::Warning,
    None,
    &[Param::new("type", ParamType::Key)],
    &["type"],
);

/// 曲線の定義に読めない値か循環があるので、曲線のグラフを返さなかった
///
/// `ifc.curve.invalid`（0.3.0 から）
pub const IFC_CURVE_INVALID: Code = Code::new(
    "ifc.curve.invalid",
    Severity::Error,
    None,
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// 型を持たない曲線なので、種類と出所だけを持った
///
/// `ifc.curve.unsupported`（0.3.0 から）
pub const IFC_CURVE_UNSUPPORTED: Code = Code::new(
    "ifc.curve.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Key)],
    &["kind"],
);

/// 同じ番号のインスタンスが複数あるので、番号で引くときは初めのものを使う
///
/// `ifc.duplicate.dropped`（0.2.0 から）
pub const IFC_DUPLICATE_DROPPED: Code = Code::new(
    "ifc.duplicate.dropped",
    Severity::Warning,
    None,
    &[Param::new("id", ParamType::UInt)],
    &[],
);

/// 建物モデルに写さない実体を、L1 に残した。件数は種類ごとに数える
///
/// `ifc.entity.dropped`（0.2.0 から）
pub const IFC_ENTITY_DROPPED: Code = Code::new(
    "ifc.entity.dropped",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Key)],
    &["kind"],
);

/// ifcZIP のアーカイブに、IFC-SPF（.ifc）の項目がない
///
/// `ifc.entry.missing`（0.2.0 から）
pub const IFC_ENTRY_MISSING: Code = Code::new("ifc.entry.missing", Severity::Error, None, &[], &[]);

/// IFC-SPF（.ifc）の項目が複数ある ifcZIP のアーカイブは読まない
///
/// `ifc.entry.unsupported`（0.2.0 から）
pub const IFC_ENTRY_UNSUPPORTED: Code =
    Code::new("ifc.entry.unsupported", Severity::Error, None, &[], &[]);

/// 押し出し・断面・境界の必要な値か閉鎖に不正があり、結果を返さなかった
///
/// `ifc.extrusion.invalid`（0.3.0 から）
pub const IFC_EXTRUSION_INVALID: Code = Code::new(
    "ifc.extrusion.invalid",
    Severity::Error,
    None,
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// 押し出し・断面か境界の閉鎖を扱えないため、結果を返さなかった
///
/// `ifc.extrusion.unsupported`（0.3.0 から）
pub const IFC_EXTRUSION_UNSUPPORTED: Code = Code::new(
    "ifc.extrusion.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// ISO 10303-21 の始まり・DATA のセクション・終わりのどれかがない
///
/// `ifc.file.invalid`（0.2.0 から）
pub const IFC_FILE_INVALID: Code = Code::new("ifc.file.invalid", Severity::Error, None, &[], &[]);

/// GlobalId のない実体なので、インスタンスの番号で ID を作った
///
/// `ifc.global-id.missing`（0.2.0 から）
pub const IFC_GLOBAL_ID_MISSING: Code =
    Code::new("ifc.global-id.missing", Severity::Warning, None, &[], &[]);

/// 通り芯と軸の参照・所属・値に不正があり、結果を返さなかった
///
/// `ifc.grid.invalid`（0.3.0 から）
pub const IFC_GRID_INVALID: Code = Code::new(
    "ifc.grid.invalid",
    Severity::Error,
    None,
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// 通り芯の軸に取得しない曲線の種類があり、結果を返さなかった
///
/// `ifc.grid.unsupported`（0.3.0 から）
pub const IFC_GRID_UNSUPPORTED: Code = Code::new(
    "ifc.grid.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// IfcProjectedCRS の VerticalDatum が扱える高さの基準でないので、高さの基準を不明にした
///
/// `ifc.height-datum.unsupported`（0.2.0 から）
pub const IFC_HEIGHT_DATUM_UNSUPPORTED: Code = Code::new(
    "ifc.height-datum.unsupported",
    Severity::Warning,
    None,
    &[Param::new("datum", ParamType::Text)],
    &[],
);

/// IfcMapConversion か IfcProjectedCRS がないので、座標系を不明にし、プロジェクトの空間の点を地図の点として読んだ
///
/// `ifc.map-crs.missing`（0.2.0 から）
pub const IFC_MAP_CRS_MISSING: Code =
    Code::new("ifc.map-crs.missing", Severity::Warning, None, &[], &[]);

/// IfcProjectedCRS の名前が扱える座標系でないので、座標系を不明にした
///
/// `ifc.map-crs.unsupported`（0.2.0 から）
pub const IFC_MAP_CRS_UNSUPPORTED: Code = Code::new(
    "ifc.map-crs.unsupported",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// IFC2X3 は要素の所有履歴（IfcOwnerHistory）が必須なのに、作る IFC の所有履歴の値が渡されなかったので、書かなかった（#395）。schema は作るバージョンの FILE_SCHEMA
///
/// `ifc.owner-history.missing`（0.4.0 から）
pub const IFC_OWNER_HISTORY_MISSING: Code = Code::new(
    "ifc.owner-history.missing",
    Severity::Error,
    None,
    &[Param::new("schema", ParamType::Key)],
    &[],
);

/// 要素の親がもうあるので、後の集約・入れ子・空間への包含を写さなかった
///
/// `ifc.parent.exists`（0.2.0 から）
pub const IFC_PARENT_EXISTS: Code = Code::new(
    "ifc.parent.exists",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("id", ParamType::Text)],
    &[],
);

/// 配置の連鎖が循環するか、参照が欠けるか、軸を作れないので、配置なしにした
///
/// `ifc.placement.invalid`（0.2.0 から）
pub const IFC_PLACEMENT_INVALID: Code = Code::new(
    "ifc.placement.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("id", ParamType::Text)],
    &[],
);

/// 通り芯や線形の配置は、種類だけを持ち、解けない配置にした
///
/// `ifc.placement.unsupported`（0.2.0 から）
pub const IFC_PLACEMENT_UNSUPPORTED: Code = Code::new(
    "ifc.placement.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Key)],
    &["kind"],
);

/// 文の形が読めないので、レコードにせずに、次の文から読んだ
///
/// `ifc.record.invalid`（0.2.0 から）
pub const IFC_RECORD_INVALID: Code =
    Code::new("ifc.record.invalid", Severity::Warning, None, &[], &[]);

/// 値の中の参照が、ファイルにない番号を指す
///
/// `ifc.reference.missing`（0.2.0 から）
pub const IFC_REFERENCE_MISSING: Code = Code::new(
    "ifc.reference.missing",
    Severity::Warning,
    None,
    &[Param::new("id", ParamType::UInt)],
    &[],
);

/// 別の成分に写した対象が建物モデルの要素でないので、関係を成分に写せなかった。集合内の位置は 0 から
///
/// `ifc.relation-target.unsupported`（0.3.0 から）
pub const IFC_RELATION_TARGET_UNSUPPORTED: Code = Code::new(
    "ifc.relation-target.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("kind", ParamType::Key),
        Param::new("position", ParamType::UInt),
        Param::new("target_kind", ParamType::Key),
    ],
    &["kind", "target_kind", "position"],
);

/// FILE_SCHEMA がないか、最初のスキーマの名前が IFC で始まらない
///
/// `ifc.schema.unsupported`（0.2.0 から）
pub const IFC_SCHEMA_UNSUPPORTED: Code = Code::new(
    "ifc.schema.unsupported",
    Severity::Error,
    None,
    &[Param::new("schema", ParamType::Text)],
    &[],
);

/// 要素の形状表現の参照か構造に読めない値か循環があり、ビューを返さなかった
///
/// `ifc.shape.invalid`（0.3.0 から）
pub const IFC_SHAPE_INVALID: Code = Code::new(
    "ifc.shape.invalid",
    Severity::Error,
    None,
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// 形状表現の取得で省略された属性を None として保持した
///
/// `ifc.shape.missing`（0.3.0 から）
pub const IFC_SHAPE_MISSING: Code = Code::new(
    "ifc.shape.missing",
    Severity::Warning,
    None,
    &[Param::new("field", ParamType::Key)],
    &["field"],
);

/// 形の項目は展開せず、元の L1 レコードへの参照だけを残した
///
/// `ifc.shape.unsupported`（0.3.0 から）
pub const IFC_SHAPE_UNSUPPORTED: Code = Code::new(
    "ifc.shape.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Key)],
    &["kind"],
);

/// 線形に測点の IfcReferent がないので、初めの測点を 0 にした
///
/// `ifc.station.missing`（0.2.0 から）
pub const IFC_STATION_MISSING: Code =
    Code::new("ifc.station.missing", Severity::Info, None, &[], &[]);

/// 形の項目に直接付いた表示の参照・集合・値に不正があり、結果を返さなかった
///
/// `ifc.style.invalid`（0.3.0 から）
pub const IFC_STYLE_INVALID: Code = Code::new(
    "ifc.style.invalid",
    Severity::Error,
    None,
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// 形の項目に直接付いた表示に、取得しない種類が含まれるため、結果を返さなかった
///
/// `ifc.style.unsupported`（0.3.0 から）
pub const IFC_STYLE_UNSUPPORTED: Code = Code::new(
    "ifc.style.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// 文字列のエスケープか UTF-8 が読めない所を、置き換えの文字にした
///
/// `ifc.text.invalid`（0.2.0 から）
pub const IFC_TEXT_INVALID: Code = Code::new(
    "ifc.text.invalid",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// IFC のエスケープの 8 ビット値を CP932 として読んだ
///
/// `ifc.text.repaired`（0.3.0 から）
pub const IFC_TEXT_REPAIRED: Code = Code::new(
    "ifc.text.repaired",
    Severity::Warning,
    Some(Fidelity::Equivalent),
    &[],
    &[],
);

/// SI 単位の定義か次元を確認できないので、単位を採用しなかった
///
/// `ifc.unit.invalid`（0.3.0 から）
pub const IFC_UNIT_INVALID: Code = Code::new(
    "ifc.unit.invalid",
    Severity::Warning,
    None,
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// 値の単位が解けないので、単位なしにした
///
/// `ifc.unit.missing`（0.2.0 から）
pub const IFC_UNIT_MISSING: Code = Code::new(
    "ifc.unit.missing",
    Severity::Warning,
    None,
    &[Param::new("type", ParamType::Key)],
    &["type"],
);

/// IFC2X3・IFC4・IFC4X3 でないバージョンのファイルからは、建物モデルを作らない
///
/// `ifc.version.unsupported`（0.2.0 から）
pub const IFC_VERSION_UNSUPPORTED: Code = Code::new(
    "ifc.version.unsupported",
    Severity::Error,
    None,
    &[Param::new("schema", ParamType::Text)],
    &[],
);

/// ネイティブの API でパニックを捕まえた。不具合なので直す
///
/// `internal.panic.caught`（0.0.0 から）
pub const INTERNAL_PANIC_CAUGHT: Code =
    Code::new("internal.panic.caught", Severity::Error, None, &[], &[]);

/// Exif の項目の値か構造が読めないので、その値を返さなかった（#387）。tag は項目の番号で、0 は構造
///
/// `jpeg.exif.invalid`（0.2.0 から）
pub const JPEG_EXIF_INVALID: Code = Code::new(
    "jpeg.exif.invalid",
    Severity::Warning,
    None,
    &[Param::new("tag", ParamType::UInt)],
    &[],
);

/// JPEG の始まりのマーカー（SOI）がないので、写真として読まなかった（#387）
///
/// `jpeg.file.invalid`（0.2.0 から）
pub const JPEG_FILE_INVALID: Code = Code::new("jpeg.file.invalid", Severity::Error, None, &[], &[]);

/// JPEG のセグメントの長さかマーカーが壊れているので、その先を読まなかった（#387）
///
/// `jpeg.segment.invalid`（0.2.0 から）
pub const JPEG_SEGMENT_INVALID: Code = Code::new(
    "jpeg.segment.invalid",
    Severity::Warning,
    None,
    &[Param::new("offset", ParamType::UInt)],
    &[],
);

/// XMP のセグメントを XML として読めないので、XMP の性質を返さなかった（#387）
///
/// `jpeg.xmp.invalid`（0.2.0 から）
pub const JPEG_XMP_INVALID: Code = Code::new("jpeg.xmp.invalid", Severity::Warning, None, &[], &[]);

/// 図形の一覧とブロックの定義の一覧を、終わりまで読めない
///
/// `jww.body.invalid`（0.0.0 から）
pub const JWW_BODY_INVALID: Code = Code::new("jww.body.invalid", Severity::Error, None, &[], &[]);

/// JwwData. の始まりかバージョンがない
///
/// `jww.file.invalid`（0.0.0 から）
pub const JWW_FILE_INVALID: Code = Code::new("jww.file.invalid", Severity::Error, None, &[], &[]);

/// ヘッダーのフィールドを読めず、レイヤの名前と状態・色・線幅・縮尺を既定にした
///
/// `jww.header.invalid`（0.0.0 から）
pub const JWW_HEADER_INVALID: Code =
    Code::new("jww.header.invalid", Severity::Warning, None, &[], &[]);

/// 図面モデルにまだ移せない種類の図形を、移さなかった
///
/// `jww.lift.dropped`（0.0.0 から）
pub const JWW_LIFT_DROPPED: Code = Code::new(
    "jww.lift.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// 中身を読めない図形を、移さなかった
///
/// `jww.lift.invalid`（0.0.0 から）
pub const JWW_LIFT_INVALID: Code = Code::new(
    "jww.lift.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// 図形の一覧の後ろのバイト列（バージョン 700 からは画像の一覧）を読めず、そのまま残した
///
/// `jww.trailer.invalid`（0.0.0 から）
pub const JWW_TRAILER_INVALID: Code =
    Code::new("jww.trailer.invalid", Severity::Warning, None, &[], &[]);

/// L1 の変更に与えた生の値・バイト列・構文が形式の規則に合わず適用できない
///
/// `l1.edit.invalid`（0.4.0 から）
pub const L1_EDIT_INVALID: Code = Code::new(
    "l1.edit.invalid",
    Severity::Error,
    None,
    &[
        Param::new("format", ParamType::Text),
        Param::new("reason", ParamType::Text),
    ],
    &["format", "reason"],
);

/// 指定した形式・レコードに対する L1 の変更操作を受け付けられない
///
/// `l1.edit.unsupported`（0.4.0 から）
pub const L1_EDIT_UNSUPPORTED: Code = Code::new(
    "l1.edit.unsupported",
    Severity::Error,
    None,
    &[
        Param::new("edit", ParamType::Text),
        Param::new("format", ParamType::Text),
        Param::new("reason", ParamType::Text),
    ],
    &["format", "edit", "reason"],
);

/// 名指しした L1 のレコードの番号が文書にない
///
/// `l1.record.missing`（0.4.0 から）
pub const L1_RECORD_MISSING: Code = Code::new(
    "l1.record.missing",
    Severity::Error,
    None,
    &[Param::new("record", ParamType::UInt)],
    &["record"],
);

/// L1 の変更が名指ししたレコードのハッシュが、今の文書の内容と一致しない
///
/// `l1.record.stale`（0.4.0 から）
pub const L1_RECORD_STALE: Code = Code::new(
    "l1.record.stale",
    Severity::Error,
    None,
    &[Param::new("record", ParamType::UInt)],
    &["record"],
);

/// 設計横断の構成点コードが不明なため、新しいコードを付けて前後断面との対応を未確定にした
///
/// `landxml.cross-section-code.assumed`（0.6.0 から）
pub const LANDXML_CROSS_SECTION_CODE_ASSUMED: Code = Code::new(
    "landxml.cross-section-code.assumed",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 横断の線の点が、計画高からの高さか、勾配と距離で書いてあるので、横断の線を移さなかった
///
/// `landxml.cross-section-line.unsupported`（0.2.0 から）
pub const LANDXML_CROSS_SECTION_LINE_UNSUPPORTED: Code = Code::new(
    "landxml.cross-section-line.unsupported",
    Severity::Warning,
    None,
    &[
        Param::new("form", ParamType::Text),
        Param::new("name", ParamType::Text),
    ],
    &["name", "form"],
);

/// 座標系を書いていないか、扱わない測地系・座標系なので、CRS を不明にした
///
/// `landxml.crs.unsupported`（0.2.0 から）
pub const LANDXML_CRS_UNSUPPORTED: Code = Code::new(
    "landxml.crs.unsupported",
    Severity::Warning,
    None,
    &[
        Param::new("datum", ParamType::Text),
        Param::new("system", ParamType::Text),
    ],
    &[],
);

/// J-LandXML 1.8 の座標編集の対象・版・ハッシュ・値が条件に合わない
///
/// `landxml.edit.invalid`（0.6.0 から）
pub const LANDXML_EDIT_INVALID: Code = Code::new(
    "landxml.edit.invalid",
    Severity::Error,
    None,
    &[Param::new("field", ParamType::Text)],
    &["field"],
);

/// 土木の領域モデルに移さない要素なので、読まなかった
///
/// `landxml.element.unsupported`（0.2.0 から）
pub const LANDXML_ELEMENT_UNSUPPORTED: Code = Code::new(
    "landxml.element.unsupported",
    Severity::Warning,
    None,
    &[Param::new("element", ParamType::Text)],
    &["element"],
);

/// TIN の、見えない面（F の i が 1）を移さなかった
///
/// `landxml.face.dropped`（0.2.0 から）
pub const LANDXML_FACE_DROPPED: Code = Code::new(
    "landxml.face.dropped",
    Severity::Info,
    None,
    &[
        Param::new("faces", ParamType::UInt),
        Param::new("surface", ParamType::Text),
    ],
    &[],
);

/// 高さの基準を書いていないか、東京湾平均海面（T.P.）でないので、高さの基準を不明にした
///
/// `landxml.height-datum.unsupported`（0.2.0 から）
pub const LANDXML_HEIGHT_DATUM_UNSUPPORTED: Code = Code::new(
    "landxml.height-datum.unsupported",
    Severity::Warning,
    None,
    &[Param::new("datum", ParamType::Text)],
    &[],
);

/// 要素の値が読めないので、その要素を土木の領域モデルに移さなかった
///
/// `landxml.value.invalid`（0.2.0 から）
pub const LANDXML_VALUE_INVALID: Code = Code::new(
    "landxml.value.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("element", ParamType::Text),
        Param::new("field", ParamType::Text),
    ],
    &["element", "field"],
);

/// 点群の領域モデルに持たない点の属性を、移さなかった（決定 0232）
///
/// `las.attribute.dropped`（0.2.0 から）
pub const LAS_ATTRIBUTE_DROPPED: Code = Code::new(
    "las.attribute.dropped",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[Param::new("attribute", ParamType::Text)],
    &["attribute"],
);

/// COPC の情報の VLR か階層の頁が壊れているか、頁・チャンクの範囲が入力の外を指すので、読まなかった
///
/// `las.copc.invalid`（0.4.0 から）
pub const LAS_COPC_INVALID: Code = Code::new(
    "las.copc.invalid",
    Severity::Error,
    None,
    &[Param::new("reason", ParamType::Key)],
    &[],
);

/// 座標系のレコードがないので、座標系を不明にした
///
/// `las.crs.missing`（0.2.0 から）
pub const LAS_CRS_MISSING: Code = Code::new("las.crs.missing", Severity::Warning, None, &[], &[]);

/// 扱わない水平の座標系（平面直角座標系の JGD2011 でないもの）なので、座標系を不明にした
///
/// `las.crs.unsupported`（0.2.0 から）
pub const LAS_CRS_UNSUPPORTED: Code = Code::new(
    "las.crs.unsupported",
    Severity::Warning,
    None,
    &[Param::new("epsg", ParamType::UInt)],
    &[],
);

/// LASF の始まりかヘッダーがないか、ヘッダーの値が合わない
///
/// `las.file.invalid`（0.2.0 から）
pub const LAS_FILE_INVALID: Code = Code::new("las.file.invalid", Severity::Error, None, &[], &[]);

/// LAZ の圧縮の記述（laszip の VLR）がないか、点を展開できなかった
///
/// `las.laz.invalid`（0.2.0 から）
pub const LAS_LAZ_INVALID: Code = Code::new(
    "las.laz.invalid",
    Severity::Error,
    None,
    &[Param::new("reason", ParamType::Text)],
    &[],
);

/// LAZ の展開を止めているので、点を読まなかった（決定 0289・#510）（展開を自前実装で戻したので使わない）
///
/// `las.laz.unsupported`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const LAS_LAZ_UNSUPPORTED: Code =
    Code::new("las.laz.unsupported", Severity::Error, None, &[], &[]);

/// 点の形式が 0〜10 のどれでもない
///
/// `las.point-format.unsupported`（0.2.0 から）
pub const LAS_POINT_FORMAT_UNSUPPORTED: Code = Code::new(
    "las.point-format.unsupported",
    Severity::Error,
    None,
    &[Param::new("format", ParamType::UInt)],
    &[],
);

/// 点のレコードが、ヘッダーの点の数より短いので、読めた点だけを読んだ
///
/// `las.points.invalid`（0.2.0 から）
pub const LAS_POINTS_INVALID: Code = Code::new(
    "las.points.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("expected", ParamType::UInt),
        Param::new("found", ParamType::UInt),
    ],
    &[],
);

/// 扱わない高さの座標系なので、高さの座標系を不明にした
///
/// `las.vertical-crs.unsupported`（0.2.0 から）
pub const LAS_VERTICAL_CRS_UNSUPPORTED: Code = Code::new(
    "las.vertical-crs.unsupported",
    Severity::Warning,
    None,
    &[Param::new("epsg", ParamType::UInt)],
    &[],
);

/// 可変長のレコード（VLR・EVLR）が範囲から外れるので、残りを読まなかった
///
/// `las.vlr.invalid`（0.2.0 から）
pub const LAS_VLR_INVALID: Code = Code::new(
    "las.vlr.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("expected", ParamType::UInt),
        Param::new("found", ParamType::UInt),
    ],
    &[],
);

/// 注釈の通常外観だけを図形へ移し、内容・返信・操作などの情報を移さなかった。kind は注釈の種類（Subtype）
///
/// `pdf.annotation.drawn`（0.3.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_ANNOTATION_DRAWN: Code = Code::new(
    "pdf.annotation.drawn",
    Severity::Warning,
    Some(Fidelity::Drawn),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// 注釈を、図面モデルに移さなかった。kind は注釈の種類（Subtype）
///
/// `pdf.annotation.unsupported`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_ANNOTATION_UNSUPPORTED: Code = Code::new(
    "pdf.annotation.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// 切り抜きにかかる要素を、切らずに移した
///
/// `pdf.clip.approximated`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_CLIP_APPROXIMATED: Code = Code::new(
    "pdf.clip.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 切り抜きかページの外にあって見えない要素を、移さなかった
///
/// `pdf.clip.dropped`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_CLIP_DROPPED: Code = Code::new(
    "pdf.clip.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 装置の CMYK か、装置によらない色空間の色を、四則演算で RGB にした。space は色空間の系統
///
/// `pdf.color.approximated`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_COLOR_APPROXIMATED: Code = Code::new(
    "pdf.color.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[Param::new("space", ParamType::Text)],
    &["space"],
);

/// RGB にしない色空間の色を移さず、レイヤの色にした。space は色空間の系統
///
/// `pdf.color.dropped`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_COLOR_DROPPED: Code = Code::new(
    "pdf.color.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("space", ParamType::Text)],
    &["space"],
);

/// 内容のストリーム・フォームの XObject・画像を、展開できないか途中から読めないので、その内容を移さなかった。内容のストリームの配列の展開できない項目、引数の足りない演算子や閉じない文字列から後ろ、BBox のないフォーム、大きさのない画像を含む
///
/// `pdf.content.invalid`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_CONTENT_INVALID: Code = Code::new(
    "pdf.content.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 破線の位相を移さなかった
///
/// `pdf.dash.approximated`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_DASH_APPROXIMATED: Code = Code::new(
    "pdf.dash.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 文書の情報の辞書の日付（CreationDate・ModDate）で省略された要素を既定値で補うか、時差のない日時を +00:00 として ISO 8601 の日時にした。原値と時差の有無は形式固有情報に残す。field は項目名（created・modified）
///
/// `pdf.date.approximated`（0.3.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_DATE_APPROXIMATED: Code = Code::new(
    "pdf.date.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[Param::new("field", ParamType::Text)],
    &["field"],
);

/// 文書の情報の辞書の日付（CreationDate・ModDate）を PDF の日付として読めなかったので、ISO 8601 の日時にしなかった。原値は形式固有情報に残す。field は項目名（created・modified）
///
/// `pdf.date.invalid`（0.3.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_DATE_INVALID: Code = Code::new(
    "pdf.date.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("field", ParamType::Text)],
    &["field"],
);

/// 相互参照とページの木を、オブジェクトを探し直しても読めない
///
/// `pdf.document.invalid`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_DOCUMENT_INVALID: Code =
    Code::new("pdf.document.invalid", Severity::Error, None, &[], &[]);

/// hayro-syntax がパニックするか、環境（32 ビットと 64 ビット）で違う値に読むおそれのある値があるので、読まなかった。ファイルとオブジェクトのストリームの中身のどこかに、2 の 31 乗以上の Columns・N・First か、予測子を当てる Predictor と、0 の Colors・BitsPerComponent・Columns か、積が 255 を超える Colors と BitsPerComponent か、1 MiB を超える 1 行の値がある（参照の値は、すべての定義の数を候補にする）。または、入力の長さが 2 の 28 乗バイトに届きうる LZW・ASCII85 のフィルターがあるか、フィルターの値に参照があり、参照の先になりうる位置（obj の後ろと、オブジェクトのストリームの中の位置）に LZW・ASCII85 の名前か、それを名前の項目に持つ配列か、最初の参照の項目より前の名前の項目が 64 を超える配列（参照の先になりうる位置に名前があれば、名前と参照の項目が 64 を超える配列）があるか、名前と参照の項目が 64 を超えるフィルターの配列か、フィルターの配列の項目の数より前に、上の段の 2 つ目の参照の項目か、辞書の後ろに stream がある項目か、見る上限（1 KiB）で切れる項目がある展開のパラメーター（DecodeParms・DP）の配列があるか（値が参照なら、参照の先になりうる位置の配列も見る）、オブジェクトのストリームの中の位置が 2 の 31 乗以上か、オブジェクトのストリームの長さ・数・展開の値が参照を含むか、確かめたオブジェクトのストリームの型でない ObjStm の型があるか、暗号化の辞書の名前がある文書が、オブジェクトのストリームを使う。場所は、理由の値を含むレコード
///
/// `pdf.document.unsupported`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_DOCUMENT_UNSUPPORTED: Code =
    Code::new("pdf.document.unsupported", Severity::Error, None, &[], &[]);

/// 空のパスワードで開けないか、扱えない方式の暗号なので、読まなかった
///
/// `pdf.encryption.unsupported`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_ENCRYPTION_UNSUPPORTED: Code = Code::new(
    "pdf.encryption.unsupported",
    Severity::Error,
    None,
    &[],
    &[],
);

/// 先頭の 1,024 バイトに、ファイルのヘッダー %PDF- がない
///
/// `pdf.file.invalid`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_FILE_INVALID: Code = Code::new("pdf.file.invalid", Severity::Error, None, &[], &[]);

/// 非ゼロ回転数の規則で塗った形を、同じ塗りになると確認できないまま、輪の中の輪を交互に埋めるハッチングにした
///
/// `pdf.fill-rule.approximated`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_FILL_RULE_APPROXIMATED: Code = Code::new(
    "pdf.fill-rule.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// hayro-interpret が名前を渡さないフォント（Type 1・埋め込みのない TrueType）と、名前が UTF-8 でないフォントの文字を、文字スタイルを空にして移した
///
/// `pdf.font-name.dropped`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_FONT_NAME_DROPPED: Code = Code::new(
    "pdf.font-name.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// フォントを選ばずに（Tf の前に）Tj か TJ で描いた文字を、hayro-interpret が Helvetica で読んだ。ページごとに 1 件
///
/// `pdf.font.assumed`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_FONT_ASSUMED: Code = Code::new(
    "pdf.font.assumed",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 資源にないフォントを選んだ文字を、hayro-interpret が Helvetica で読んだ。ページとフォントの名前ごとに 1 件。name は資源の名前
///
/// `pdf.font.missing`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_FONT_MISSING: Code = Code::new(
    "pdf.font.missing",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// hayro-interpret が読めないフォントの文字を、Helvetica で読んだ。ページとフォントのオブジェクトごとに 1 件。name はフォントの名前（BaseFont。なければ資源の名前）
///
/// `pdf.font.unsupported`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_FONT_UNSUPPORTED: Code = Code::new(
    "pdf.font.unsupported",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 座標・線の太さが有限でない要素と、大きさのない文字（0 Tf・0 Tz・特異な行列）を、移さなかった
///
/// `pdf.geometry.dropped`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_GEOMETRY_DROPPED: Code = Code::new(
    "pdf.geometry.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 字形の並びの中の、字形ごとの位置の小さなずれ（TJ の数・Tc・Tw による）を移さず、フォントの送りで並べた 1 つの文字にした
///
/// `pdf.glyph-position.approximated`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_GLYPH_POSITION_APPROXIMATED: Code = Code::new(
    "pdf.glyph-position.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// Unicode に戻せない字形を、U+FFFD にした
///
/// `pdf.glyph.dropped`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_GLYPH_DROPPED: Code = Code::new(
    "pdf.glyph.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 色を塗る画像（ImageMask）の色を移さず、レイヤの色にした
///
/// `pdf.image-mask.approximated`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_IMAGE_MASK_APPROXIMATED: Code = Code::new(
    "pdf.image-mask.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 矩形計測の距離校正を、既存の紙上の図形を動かさず、用紙上の校正領域として保持した。絶対座標の原点や数値表示書式の復元は含まない
///
/// `pdf.measure-distance.equivalent`（0.3.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_MEASURE_DISTANCE_EQUIVALENT: Code = Code::new(
    "pdf.measure-distance.equivalent",
    Severity::Info,
    Some(Fidelity::Equivalent),
    &[],
    &[],
);

/// ビューポートの計測辞書の値を解釈できなかった。field は値の経路、reason は理由。読めた原値は形式固有情報に残す
///
/// `pdf.measure.invalid`（0.3.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_MEASURE_INVALID: Code = Code::new(
    "pdf.measure.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("field", ParamType::Text),
        Param::new("reason", ParamType::Text),
    ],
    &["field", "reason"],
);

/// 縮尺の辞書（Measure）を持つビューポートの縮尺を、移さなかった
///
/// `pdf.measure.unsupported`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_MEASURE_UNSUPPORTED: Code = Code::new(
    "pdf.measure.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// OCMD で、既定の設定で隠れる内容は、hayro-interpret が塗らないので、移さなかった
///
/// `pdf.membership.dropped`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_MEMBERSHIP_DROPPED: Code = Code::new(
    "pdf.membership.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// フォームの XObject の入れ子が、hayro-interpret の上限（50 段）より深いので、その中身を移さなかった
///
/// `pdf.nesting.dropped`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_NESTING_DROPPED: Code = Code::new(
    "pdf.nesting.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 間接オブジェクトの終わり（endobj）がないので、次のオブジェクトの前か入力の終わりまでを、そのオブジェクトにした
///
/// `pdf.object.repaired`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_OBJECT_REPAIRED: Code =
    Code::new("pdf.object.repaired", Severity::Warning, None, &[], &[]);

/// OCMD で見える内容を最初の OCG のレイヤに置いたか、OCG を持つ XObject の内容をレイヤに分けなかった
///
/// `pdf.optional-content.approximated`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_OPTIONAL_CONTENT_APPROXIMATED: Code = Code::new(
    "pdf.optional-content.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 既定の設定で隠れる OCG の内容は、hayro-interpret が塗らないので、移さなかった。name は OCG の名前
///
/// `pdf.optional-content.dropped`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_OPTIONAL_CONTENT_DROPPED: Code = Code::new(
    "pdf.optional-content.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// ページの木（Kids）の項目を、ページの辞書にも中間の節にも読めない（数・null・入れ子の深すぎる値を持つ辞書など）か、たどった節かページをもう一度指すので、hayro-syntax が飛ばし、ページにしなかった。Kids を配列に読めない中間の節も、下のページごと飛ばすので数える。場所は、その項目を持つ節（Kids を読めない節は、その節）のレコードで、件数は飛ばした項目の数（#555）
///
/// `pdf.page-tree.dropped`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_PAGE_TREE_DROPPED: Code = Code::new(
    "pdf.page-tree.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// hayro-interpret がスタックかメモリを使い切るか、パニックするおそれのあるもの（16 段より深い関数・色空間の入れ子、64 段より深い Type 4 の関数の手続き、26 万個を超える CID フォントの幅の項目、大きさが 16,777,216 を超える Type 0 の関数、行の頂点の数が 0 の格子のメッシュ）があるので、ページを解釈せず、その中身を移さなかった。場所は、理由のオブジェクトのレコード（直接書いたオブジェクトは、それを含む間接オブジェクトのレコード。色空間の入れ子は、ページの内容のストリーム）
///
/// `pdf.page.dropped`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_PAGE_DROPPED: Code = Code::new(
    "pdf.page.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// タイルのパターンで塗った形を、移さなかった
///
/// `pdf.pattern.dropped`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_PATTERN_DROPPED: Code = Code::new(
    "pdf.pattern.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 軸に平行な長方形の始点と向きが渡されないので、左下の角から反時計回りの折れ線にし、破線の始まる角と向きを確認できなかった
///
/// `pdf.rect-orientation.approximated`（0.3.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_RECT_ORIENTATION_APPROXIMATED: Code = Code::new(
    "pdf.rect-orientation.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// シェーディング（濃淡）で塗った形を、移さなかった
///
/// `pdf.shading.dropped`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_SHADING_DROPPED: Code = Code::new(
    "pdf.shading.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 線の端（丸・四角）・つなぎ（丸・面取り）・マイターの限度を移さず、面取りになる角または限度 4 を超える鋭い角の見た目が変わった
///
/// `pdf.stroke.approximated`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_STROKE_APPROXIMATED: Code = Code::new(
    "pdf.stroke.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// hayro-interpret が描かない文字列を、移さなかった。代わりのフォント（Helvetica）で読む、ASCII でないバイトを含む文字列と、フォントを選ばずに ' か " で描いた文字列
///
/// `pdf.text.dropped`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_TEXT_DROPPED: Code = Code::new(
    "pdf.text.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 転送関数（TR・TR2）を使うページの色を移さず、レイヤの色にした。hayro-interpret が関数を当てた色は使わない
///
/// `pdf.transfer.dropped`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_TRANSFER_DROPPED: Code = Code::new(
    "pdf.transfer.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// ソフトマスク・画像のマスク（Mask・SMaskInData）と、通常でない合成の方法を移さなかった
///
/// `pdf.transparency.approximated`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_TRANSPARENCY_APPROXIMATED: Code = Code::new(
    "pdf.transparency.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// Type 3 のフォントの字形（内容のストリームで描く形）を、書体のない文字にした
///
/// `pdf.type3.approximated`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_TYPE3_APPROXIMATED: Code = Code::new(
    "pdf.type3.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 縦書きのフォントの原点の移動（字形の幅・DW2・W2）が既定と違いうるので、文字の基点を、既定の原点の移動で近似した。ページとフォントのオブジェクトごとに 1 件。name はフォントの名前（BaseFont）
///
/// `pdf.vertical-origin.approximated`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_VERTICAL_ORIGIN_APPROXIMATED: Code = Code::new(
    "pdf.vertical-origin.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// OCMD の表示式（VE）を評価せず、OCGs と P だけで表示を決めた
///
/// `pdf.visibility-expression.approximated`（0.3.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_VISIBILITY_EXPRESSION_APPROXIMATED: Code = Code::new(
    "pdf.visibility-expression.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 資源にない XObject を描いた（Do）。hayro-interpret は描かないので、移さなかった。循環する参照で引けない XObject を含む。ページと名前ごとに 1 件。name は資源の名前
///
/// `pdf.xobject.missing`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const PDF_XOBJECT_MISSING: Code = Code::new(
    "pdf.xobject.missing",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// PLY は座標系を書かないので、座標系を不明にした
///
/// `ply.crs.missing`（0.2.0 から）
pub const PLY_CRS_MISSING: Code = Code::new("ply.crs.missing", Severity::Warning, None, &[], &[]);

/// 点群の領域モデルに持たない要素（vertex でないもの）を、移さなかった
///
/// `ply.element.dropped`（0.2.0 から）
pub const PLY_ELEMENT_DROPPED: Code = Code::new(
    "ply.element.dropped",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[
        Param::new("element", ParamType::Text),
        Param::new("found", ParamType::UInt),
    ],
    &["element"],
);

/// ply の始まりかヘッダーがないか、本体がヘッダーの要素と合わない
///
/// `ply.file.invalid`（0.2.0 から）
pub const PLY_FILE_INVALID: Code = Code::new("ply.file.invalid", Severity::Error, None, &[], &[]);

/// 点群の領域モデルに持たない点の性質を、移さなかった
///
/// `ply.property.dropped`（0.2.0 から）
pub const PLY_PROPERTY_DROPPED: Code = Code::new(
    "ply.property.dropped",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[Param::new("property", ParamType::Text)],
    &["property"],
);

/// 出力の列にない点の属性や座標系を省いた
///
/// `pointcloud.attribute.dropped`（0.6.0 から）
pub const POINTCLOUD_ATTRIBUTE_DROPPED: Code = Code::new(
    "pointcloud.attribute.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("attribute", ParamType::Text),
        Param::new("values", ParamType::UInt),
    ],
    &["attribute"],
);

/// 出力の桁数や量子化で座標を丸めた
///
/// `pointcloud.position.approximated`（0.6.0 から）
pub const POINTCLOUD_POSITION_APPROXIMATED: Code = Code::new(
    "pointcloud.position.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[
        Param::new("maximum", ParamType::Float),
        Param::new("points", ParamType::UInt),
    ],
    &[],
);

/// 点群の列または設定で指定形式に書けない
///
/// `pointcloud.write.invalid`（0.6.0 から）
pub const POINTCLOUD_WRITE_INVALID: Code = Code::new(
    "pointcloud.write.invalid",
    Severity::Error,
    None,
    &[Param::new("reason", ParamType::Text)],
    &[],
);

/// 計測した領域の建築面積について地階や軒等の除外を判断していない
///
/// `profile.building-area.unsupported`（0.3.0 から）
pub const PROFILE_BUILDING_AREA_UNSUPPORTED: Code = Code::new(
    "profile.building-area.unsupported",
    Severity::Info,
    None,
    &[
        Param::new("group", ParamType::Text),
        Param::new("reason", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &["rule", "group", "reason"],
);

/// 作図の慣習が必要とする属性・境界を確かめられず模様や記号を補わなかった
///
/// `profile.building-drawing.unsupported`（0.3.0 から）
pub const PROFILE_BUILDING_DRAWING_UNSUPPORTED: Code = Code::new(
    "profile.building-drawing.unsupported",
    Severity::Info,
    None,
    &[
        Param::new("kind", ParamType::Text),
        Param::new("reason", ParamType::Text),
    ],
    &["kind", "reason"],
);

/// 文字の内容が、語彙の範囲の文字を含む（指摘）。character は U+XXXX の形
///
/// `profile.characters.invalid`（0.0.0 から）
pub const PROFILE_CHARACTERS_INVALID: Code = Code::new(
    "profile.characters.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("character", ParamType::Text),
        Param::new("rule", ParamType::Text),
        Param::new("vocabulary", ParamType::Text),
    ],
    &[],
);

/// 要素の色が、語彙にない（指摘）。色は系統と符号（sxf:17 など）か #rrggbb
///
/// `profile.color.invalid`（0.0.0 から）
pub const PROFILE_COLOR_INVALID: Code = Code::new(
    "profile.color.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("color", ParamType::Text),
        Param::new("rule", ParamType::Text),
        Param::new("vocabulary", ParamType::Text),
    ],
    &[],
);

/// 要素の色が、語彙の符号の列でも RGB でも決まらず、照合できない（指摘）
///
/// `profile.color.unsupported`（0.0.0 から）
pub const PROFILE_COLOR_UNSUPPORTED: Code = Code::new(
    "profile.color.unsupported",
    Severity::Info,
    None,
    &[Param::new("rule", ParamType::Text)],
    &[],
);

/// 管理ファイルの値に、規則の文字の範囲（JIS X 0208 など）の外の文字がある（指摘、決定 0241）
///
/// `profile.delivery-characters.invalid`（0.2.0 から）
pub const PROFILE_DELIVERY_CHARACTERS_INVALID: Code = Code::new(
    "profile.delivery-characters.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("character", ParamType::Text),
        Param::new("element", ParamType::Text),
        Param::new("managed", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// 管理ファイルの DTD の名前が、規則の名前のどれとも違うか、文書型宣言がない（指摘、決定 0241）
///
/// `profile.delivery-doctype.invalid`（0.2.0 から）
pub const PROFILE_DELIVERY_DOCTYPE_INVALID: Code = Code::new(
    "profile.delivery-doctype.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("found", ParamType::Text),
        Param::new("managed", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// J-LandXML の納品物の指定項目が欠けるか、値・座標の表記が規則と違う
///
/// `profile.delivery-jlandxml.invalid`（0.6.0 から）
pub const PROFILE_DELIVERY_JLANDXML_INVALID: Code = Code::new(
    "profile.delivery-jlandxml.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("field", ParamType::Text),
        Param::new("name", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// 管理ファイルが指すファイルが成果品の中にない（指摘、決定 0241）
///
/// `profile.delivery-link.invalid`（0.2.0 から）
pub const PROFILE_DELIVERY_LINK_INVALID: Code = Code::new(
    "profile.delivery-link.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("managed", ParamType::Text),
        Param::new("name", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// 成果品の中のフォルダーかファイルの名前が、規則の文字・長さ・深さを外れる（指摘、決定 0241）
///
/// `profile.delivery-name.invalid`（0.2.0 から）
pub const PROFILE_DELIVERY_NAME_INVALID: Code = Code::new(
    "profile.delivery-name.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("name", ParamType::Text),
        Param::new("reason", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// 写真の管理ファイルの撮影年月日が、写真の Exif の撮影の日と違う（指摘、#388）
///
/// `profile.delivery-photo-date.invalid`（0.2.0 から）
pub const PROFILE_DELIVERY_PHOTO_DATE_INVALID: Code = Code::new(
    "profile.delivery-photo-date.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("found", ParamType::Text),
        Param::new("managed", ParamType::Text),
        Param::new("name", ParamType::Text),
        Param::new("rule", ParamType::Text),
        Param::new("taken", ParamType::Text),
    ],
    &[],
);

/// 撮影年月日の要素か、写真の Exif の撮影の日時がないので、確認できない（指摘、#388）
///
/// `profile.delivery-photo-date.unsupported`（0.2.0 から）
pub const PROFILE_DELIVERY_PHOTO_DATE_UNSUPPORTED: Code = Code::new(
    "profile.delivery-photo-date.unsupported",
    Severity::Info,
    None,
    &[
        Param::new("managed", ParamType::Text),
        Param::new("name", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// 写真の画素数が、規則の範囲の外にある（指摘、#388）
///
/// `profile.delivery-photo-pixels.invalid`（0.2.0 から）
pub const PROFILE_DELIVERY_PHOTO_PIXELS_INVALID: Code = Code::new(
    "profile.delivery-photo-pixels.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("name", ParamType::Text),
        Param::new("pixels", ParamType::UInt),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// 写真が JPEG でないか、画素数を読めないので、確認できない（指摘、#388）
///
/// `profile.delivery-photo-pixels.unsupported`（0.2.0 から）
pub const PROFILE_DELIVERY_PHOTO_PIXELS_UNSUPPORTED: Code = Code::new(
    "profile.delivery-photo-pixels.unsupported",
    Severity::Info,
    None,
    &[
        Param::new("name", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// 規則が求めるファイルが成果品の中にない（指摘、決定 0241）
///
/// `profile.delivery-required.invalid`（0.2.0 から）
pub const PROFILE_DELIVERY_REQUIRED_INVALID: Code = Code::new(
    "profile.delivery-required.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("name", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// 管理ファイルの要素の値（適用要領基準など）が、規則の値のどれとも違う（指摘、決定 0241）
///
/// `profile.delivery-standard.invalid`（0.2.0 から）
pub const PROFILE_DELIVERY_STANDARD_INVALID: Code = Code::new(
    "profile.delivery-standard.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("element", ParamType::Text),
        Param::new("found", ParamType::Text),
        Param::new("managed", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// 管理ファイルに、規則が比べる要素がないので、確認できない（指摘、決定 0241）
///
/// `profile.delivery-standard.unsupported`（0.2.0 から）
pub const PROFILE_DELIVERY_STANDARD_UNSUPPORTED: Code = Code::new(
    "profile.delivery-standard.unsupported",
    Severity::Info,
    None,
    &[
        Param::new("element", ParamType::Text),
        Param::new("managed", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// フォルダーの中のファイルを、どの管理ファイルも指さない（指摘、決定 0241）
///
/// `profile.delivery-unreferenced.invalid`（0.2.0 から）
pub const PROFILE_DELIVERY_UNREFERENCED_INVALID: Code = Code::new(
    "profile.delivery-unreferenced.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("name", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// extends の鎖が輪になっている
///
/// `profile.extends.invalid`（0.0.0 から）
pub const PROFILE_EXTENDS_INVALID: Code = Code::new(
    "profile.extends.invalid",
    Severity::Error,
    None,
    &[
        Param::new("edition", ParamType::Text),
        Param::new("id", ParamType::Text),
    ],
    &["id", "edition"],
);

/// extends で指すプロファイルが、渡した入力にない
///
/// `profile.extends.missing`（0.0.0 から）
pub const PROFILE_EXTENDS_MISSING: Code = Code::new(
    "profile.extends.missing",
    Severity::Error,
    None,
    &[
        Param::new("edition", ParamType::Text),
        Param::new("id", ParamType::Text),
    ],
    &["id", "edition"],
);

/// ファイルの名前が規則に合わない（指摘）。reason は length（全体の文字の数）・extension（拡張子）・part（決まった部分）・user-length（利用者が決める部分の文字の数）・user-characters（利用者が決める部分の半角の文字）
///
/// `profile.file-name.invalid`（0.0.0 から）
pub const PROFILE_FILE_NAME_INVALID: Code = Code::new(
    "profile.file-name.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("name", ParamType::Text),
        Param::new("reason", ParamType::Key),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// check の要求に file_name がなく、ファイルの名前を照合できない（指摘）
///
/// `profile.file-name.unsupported`（0.0.0 から）
pub const PROFILE_FILE_NAME_UNSUPPORTED: Code = Code::new(
    "profile.file-name.unsupported",
    Severity::Info,
    None,
    &[Param::new("rule", ParamType::Text)],
    &[],
);

/// プロファイルの入力を読めないか、書式のメジャーバージョンを読めない（決定 0138）
///
/// `profile.format.unsupported`（0.0.0 から）
pub const PROFILE_FORMAT_UNSUPPORTED: Code = Code::new(
    "profile.format.unsupported",
    Severity::Error,
    None,
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// IFC のバージョンがプロファイルで指定した版と異なる。model は入力の 1 始まりの番号で、0 は規則の設定を指す
///
/// `profile.ifc-schema.invalid`（0.3.0 から）
pub const PROFILE_IFC_SCHEMA_INVALID: Code = Code::new(
    "profile.ifc-schema.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("model", ParamType::UInt),
        Param::new("reason", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &["rule", "model", "reason"],
);

/// IFC のバージョンか照合の設定がないため版を確かめられない。model は入力の 1 始まりの番号で、0 は規則の設定を指す
///
/// `profile.ifc-schema.unsupported`（0.3.0 から）
pub const PROFILE_IFC_SCHEMA_UNSUPPORTED: Code = Code::new(
    "profile.ifc-schema.unsupported",
    Severity::Info,
    None,
    &[
        Param::new("model", ParamType::UInt),
        Param::new("reason", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &["rule", "model", "reason"],
);

/// レイヤの名前が、規則の区切りと語彙に合わないか、長すぎる（指摘）
///
/// `profile.layer-name.invalid`（0.0.0 から）
pub const PROFILE_LAYER_NAME_INVALID: Code = Code::new(
    "profile.layer-name.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("layer", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// 要素の線種の名前が、語彙の形式の列にない（指摘）
///
/// `profile.line-type.invalid`（0.0.0 から）
pub const PROFILE_LINE_TYPE_INVALID: Code = Code::new(
    "profile.line-type.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("line_type", ParamType::Text),
        Param::new("rule", ParamType::Text),
        Param::new("vocabulary", ParamType::Text),
    ],
    &[],
);

/// 線種が決まらないか、語彙が図面の形式の列を持たず、照合できない（指摘）
///
/// `profile.line-type.unsupported`（0.0.0 から）
pub const PROFILE_LINE_TYPE_UNSUPPORTED: Code = Code::new(
    "profile.line-type.unsupported",
    Severity::Info,
    None,
    &[Param::new("rule", ParamType::Text)],
    &[],
);

/// 要素の線幅（用紙の mm）が、起点の用紙の大きさの行のどの線幅とも許容差の内で一致しない（指摘）。sheet は語彙の用紙の名前
///
/// `profile.line-width-by-sheet.invalid`（0.0.0 から）
pub const PROFILE_LINE_WIDTH_BY_SHEET_INVALID: Code = Code::new(
    "profile.line-width-by-sheet.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("rule", ParamType::Text),
        Param::new("sheet", ParamType::Text),
        Param::new("vocabulary", ParamType::Text),
        Param::new("width", ParamType::Float),
    ],
    &[],
);

/// 線幅を読まなかったか、決まらず、用紙の大きさごとの線幅と照合できない（指摘）
///
/// `profile.line-width-by-sheet.unsupported`（0.0.0 から）
pub const PROFILE_LINE_WIDTH_BY_SHEET_UNSUPPORTED: Code = Code::new(
    "profile.line-width-by-sheet.unsupported",
    Severity::Info,
    None,
    &[Param::new("rule", ParamType::Text)],
    &[],
);

/// 要素の線幅（用紙の mm）が、語彙のどの値とも許容差の内で一致しない（指摘）
///
/// `profile.line-width.invalid`（0.0.0 から）
pub const PROFILE_LINE_WIDTH_INVALID: Code = Code::new(
    "profile.line-width.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("rule", ParamType::Text),
        Param::new("vocabulary", ParamType::Text),
        Param::new("width", ParamType::Float),
    ],
    &[],
);

/// 線幅を読まなかったか、決まらず、照合できない（指摘）
///
/// `profile.line-width.unsupported`（0.0.0 から）
pub const PROFILE_LINE_WIDTH_UNSUPPORTED: Code = Code::new(
    "profile.line-width.unsupported",
    Severity::Info,
    None,
    &[Param::new("rule", ParamType::Text)],
    &[],
);

/// 複数の建物モデルの長さの単位か配置の原点・軸が異なる。model は入力の 1 始まりの番号で、0 は規則の設定を指す
///
/// `profile.models-aligned.invalid`（0.3.0 から）
pub const PROFILE_MODELS_ALIGNED_INVALID: Code = Code::new(
    "profile.models-aligned.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("model", ParamType::UInt),
        Param::new("reason", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &["rule", "model", "reason"],
);

/// 単位・建物・座標系の情報が足りないか曖昧なためモデルの重なりを確かめられない。model は入力の 1 始まりの番号で、0 は規則の設定を指す
///
/// `profile.models-aligned.unsupported`（0.3.0 から）
pub const PROFILE_MODELS_ALIGNED_UNSUPPORTED: Code = Code::new(
    "profile.models-aligned.unsupported",
    Severity::Info,
    None,
    &[
        Param::new("model", ParamType::UInt),
        Param::new("reason", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &["rule", "model", "reason"],
);

/// 用紙の向きが、規則の向きと違う（指摘）
///
/// `profile.orientation.invalid`（0.0.0 から）
pub const PROFILE_ORIENTATION_INVALID: Code = Code::new(
    "profile.orientation.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("expected", ParamType::Text),
        Param::new("orientation", ParamType::Key),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// 大きさのない用紙で、向きが決まらず、照合できない（指摘）
///
/// `profile.orientation.unsupported`（0.0.0 から）
pub const PROFILE_ORIENTATION_UNSUPPORTED: Code = Code::new(
    "profile.orientation.unsupported",
    Severity::Info,
    None,
    &[Param::new("rule", ParamType::Text)],
    &[],
);

/// 指定された要素に値を持つ対象のプロパティがない。model は入力の 1 始まりの番号で、0 は規則の設定を指す
///
/// `profile.property-present.invalid`（0.3.0 から）
pub const PROFILE_PROPERTY_PRESENT_INVALID: Code = Code::new(
    "profile.property-present.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("model", ParamType::UInt),
        Param::new("reason", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &["rule", "model", "reason"],
);

/// 属性名・型への対応・値を解けずプロパティの有無を確かめられない。model は入力の 1 始まりの番号で、0 は規則の設定を指す
///
/// `profile.property-present.unsupported`（0.3.0 から）
pub const PROFILE_PROPERTY_PRESENT_UNSUPPORTED: Code = Code::new(
    "profile.property-present.unsupported",
    Severity::Info,
    None,
    &[
        Param::new("model", ParamType::UInt),
        Param::new("reason", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &["rule", "model", "reason"],
);

/// 形を持つ対象の要素に項目のある形状表現がない。model は入力の 1 始まりの番号で、0 は規則の設定を指す
///
/// `profile.representation-present.invalid`（0.3.0 から）
pub const PROFILE_REPRESENTATION_PRESENT_INVALID: Code = Code::new(
    "profile.representation-present.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("model", ParamType::UInt),
        Param::new("reason", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &["rule", "model", "reason"],
);

/// 型への対応や要素の分類を解けず形状表現の有無を確かめられない。model は入力の 1 始まりの番号で、0 は規則の設定を指す
///
/// `profile.representation-present.unsupported`（0.3.0 から）
pub const PROFILE_REPRESENTATION_PRESENT_UNSUPPORTED: Code = Code::new(
    "profile.representation-present.unsupported",
    Severity::Info,
    None,
    &[
        Param::new("model", ParamType::UInt),
        Param::new("reason", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &["rule", "model", "reason"],
);

/// 照合の種類を知らないか、フィールドか語彙を使えない規則を、照合しなかった
///
/// `profile.rule.unsupported`（0.0.0 から）
pub const PROFILE_RULE_UNSUPPORTED: Code = Code::new(
    "profile.rule.unsupported",
    Severity::Warning,
    None,
    &[
        Param::new("check", ParamType::Text),
        Param::new("rule", ParamType::Text),
    ],
    &["rule"],
);

/// ビューの縮尺の分母の仮数が、語彙にない（指摘）。view は用紙のビューの番号
///
/// `profile.scale.invalid`（0.0.0 から）
pub const PROFILE_SCALE_INVALID: Code = Code::new(
    "profile.scale.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("denominator", ParamType::Float),
        Param::new("rule", ParamType::Text),
        Param::new("view", ParamType::UInt),
        Param::new("vocabulary", ParamType::Text),
    ],
    &[],
);

/// 空間の単位が分からないか、縦横の尺度が違うビューで、縮尺が決まらず、照合できない（指摘）
///
/// `profile.scale.unsupported`（0.0.0 から）
pub const PROFILE_SCALE_UNSUPPORTED: Code = Code::new(
    "profile.scale.unsupported",
    Severity::Info,
    None,
    &[
        Param::new("rule", ParamType::Text),
        Param::new("view", ParamType::UInt),
    ],
    &[],
);

/// 用紙の大きさが、向きを問わず、語彙のどの大きさとも許容差の内で一致しない（指摘）
///
/// `profile.sheet-size.invalid`（0.0.0 から）
pub const PROFILE_SHEET_SIZE_INVALID: Code = Code::new(
    "profile.sheet-size.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("height", ParamType::Float),
        Param::new("rule", ParamType::Text),
        Param::new("vocabulary", ParamType::Text),
        Param::new("width", ParamType::Float),
    ],
    &[],
);

/// 大きさのない用紙で、照合できない（指摘）
///
/// `profile.sheet-size.unsupported`（0.0.0 から）
pub const PROFILE_SHEET_SIZE_UNSUPPORTED: Code = Code::new(
    "profile.sheet-size.unsupported",
    Severity::Info,
    None,
    &[Param::new("rule", ParamType::Text)],
    &[],
);

/// 区分の標高較差の平均値か、個々の計測値の最小・最大が、規則の幅（mm）を外れる（指摘、決定 0234）
///
/// `profile.surface-elevation.invalid`（0.2.0 から）
pub const PROFILE_SURFACE_ELEVATION_INVALID: Code = Code::new(
    "profile.surface-elevation.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("found", ParamType::Float),
        Param::new("limit", ParamType::Float),
        Param::new("rule", ParamType::Text),
        Param::new("statistic", ParamType::Text),
    ],
    &[],
);

/// 区分に評価した点がないか、計測の密度（点／m²）が規則の下限に足りず、確認できない（指摘、決定 0234）
///
/// `profile.surface-elevation.unsupported`（0.2.0 から）
pub const PROFILE_SURFACE_ELEVATION_UNSUPPORTED: Code = Code::new(
    "profile.surface-elevation.unsupported",
    Severity::Info,
    None,
    &[
        Param::new("density", ParamType::Float),
        Param::new("required", ParamType::Float),
        Param::new("rule", ParamType::Text),
    ],
    &[],
);

/// 文字の高さ（用紙の mm）が、語彙のどの値とも許容差の内で一致しない（指摘）。meaning は高さの意味（決定 0022）
///
/// `profile.text-height.invalid`（0.0.0 から）
pub const PROFILE_TEXT_HEIGHT_INVALID: Code = Code::new(
    "profile.text-height.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("height", ParamType::Float),
        Param::new("meaning", ParamType::Key),
        Param::new("rule", ParamType::Text),
        Param::new("vocabulary", ParamType::Text),
    ],
    &[],
);

/// 用紙を通さない実寸の文字か、縦横の尺度が違う配置の文字で、用紙の高さが決まらず、照合できない（指摘）
///
/// `profile.text-height.unsupported`（0.0.0 から）
pub const PROFILE_TEXT_HEIGHT_UNSUPPORTED: Code = Code::new(
    "profile.text-height.unsupported",
    Severity::Info,
    None,
    &[Param::new("rule", ParamType::Text)],
    &[],
);

/// プロファイルの語彙の値が、使える形でない（決定 0239）
///
/// `profile.vocabulary.invalid`（0.2.0 から）
pub const PROFILE_VOCABULARY_INVALID: Code = Code::new(
    "profile.vocabulary.invalid",
    Severity::Error,
    None,
    &[
        Param::new("field", ParamType::Text),
        Param::new("vocabulary", ParamType::Text),
    ],
    &[],
);

/// 未解決の色を明示された前景の色にした
///
/// `render.color.assumed`（0.2.0 から）
pub const RENDER_COLOR_ASSUMED: Code = Code::new(
    "render.color.assumed",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[Param::new("unit", ParamType::UInt)],
    &["unit"],
);

/// 外部画像・アンダーレイの参照は解決せず描かなかった
///
/// `render.image.dropped`（0.2.0 から）
pub const RENDER_IMAGE_DROPPED: Code = Code::new(
    "render.image.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("unit", ParamType::UInt)],
    &["unit"],
);

/// 名前で指定された点記号は解決せず描かなかった
///
/// `render.marker.dropped`（0.2.0 から）
pub const RENDER_MARKER_DROPPED: Code = Code::new(
    "render.marker.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("unit", ParamType::UInt)],
    &["unit"],
);

/// 画像の描画に使うメモリを確保できない
///
/// `render.memory.exceeded`（0.2.0 から）
pub const RENDER_MEMORY_EXCEEDED: Code =
    Code::new("render.memory.exceeded", Severity::Error, None, &[], &[]);

/// 設定か座標変換の計算が正の有限の範囲に収まらない
///
/// `render.options.invalid`（0.2.0 から）
pub const RENDER_OPTIONS_INVALID: Code =
    Code::new("render.options.invalid", Severity::Error, None, &[], &[]);

/// シーンの列・参照・数値が契約に合わない
///
/// `render.scene.invalid`（0.2.0 から）
pub const RENDER_SCENE_INVALID: Code =
    Code::new("render.scene.invalid", Severity::Error, None, &[], &[]);

/// シーンの知らない空でないセクションを描画に使わなかった
///
/// `render.section.dropped`（0.2.0 から）
pub const RENDER_SECTION_DROPPED: Code = Code::new(
    "render.section.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("section", ParamType::UInt)],
    &["section"],
);

/// シーンの文字に字形の輪郭がないので描かなかった
///
/// `render.text.dropped`（0.2.0 から）
pub const RENDER_TEXT_DROPPED: Code = Code::new(
    "render.text.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("unit", ParamType::UInt)],
    &["unit"],
);

/// 指摘の文書の JSON の形が合わない。pointer は合わなかったフィールドの JSON Pointer か、構文の誤りのバイト位置
///
/// `review.file.invalid`（0.2.0 から）
pub const REVIEW_FILE_INVALID: Code = Code::new(
    "review.file.invalid",
    Severity::Error,
    None,
    &[Param::new("pointer", ParamType::Text)],
    &[],
);

/// 指摘の文書ではない JSON。format は書いてあった形式の名
///
/// `review.format.unsupported`（0.2.0 から）
pub const REVIEW_FORMAT_UNSUPPORTED: Code = Code::new(
    "review.format.unsupported",
    Severity::Error,
    None,
    &[Param::new("format", ParamType::Text)],
    &[],
);

/// 指摘の文書の中で、同じ種類の ID が重なる
///
/// `review.id.exists`（0.2.0 から）
pub const REVIEW_ID_EXISTS: Code = Code::new(
    "review.id.exists",
    Severity::Error,
    None,
    &[Param::new("id", ParamType::Text)],
    &[],
);

/// 指摘の文書の参照の先（対象・トピック・場所）が、文書の中にない
///
/// `review.reference.missing`（0.2.0 から）
pub const REVIEW_REFERENCE_MISSING: Code = Code::new(
    "review.reference.missing",
    Severity::Error,
    None,
    &[Param::new("id", ParamType::Text)],
    &[],
);

/// 選んだレビューの図形・場所の座標や形を描けない。reason は理由を表すタグ
///
/// `review.scene-geometry.invalid`（0.3.0 から）
pub const REVIEW_SCENE_GEOMETRY_INVALID: Code = Code::new(
    "review.scene-geometry.invalid",
    Severity::Error,
    None,
    &[Param::new("reason", ParamType::Text)],
    &[],
);

/// レビューの描画の設定が条件を満たさない。pointer は設定のフィールド
///
/// `review.scene-options.invalid`（0.3.0 から）
pub const REVIEW_SCENE_OPTIONS_INVALID: Code = Code::new(
    "review.scene-options.invalid",
    Severity::Error,
    None,
    &[Param::new("pointer", ParamType::Text)],
    &[],
);

/// レビューを描く起点が図面にないか、同じ ID の空間を区別できない
///
/// `review.scene-origin.invalid`（0.3.0 から）
pub const REVIEW_SCENE_ORIGIN_INVALID: Code = Code::new(
    "review.scene-origin.invalid",
    Severity::Error,
    None,
    &[Param::new("origin", ParamType::Text)],
    &[],
);

/// 選んだ対象の場所を 2D に置けず描かなかった。reason は 3D・ビューなし・形なしを区別するタグ
///
/// `review.scene-placement.dropped`（0.3.0 から）
pub const REVIEW_SCENE_PLACEMENT_DROPPED: Code = Code::new(
    "review.scene-placement.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("reason", ParamType::Text)],
    &["reason"],
);

/// 注記または写真の位置に使わない、2 点目からの点を描かなかった
///
/// `review.scene-points.dropped`（0.3.0 から）
pub const REVIEW_SCENE_POINTS_DROPPED: Code = Code::new(
    "review.scene-points.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("points", ParamType::UInt)],
    &[],
);

/// 拡張フィールドに保った描画の値をシーンに反映しなかった。property はフィールド名（拡張フィールドを診断しなくなったので使わない）
///
/// `review.scene-property.dropped`（0.3.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const REVIEW_SCENE_PROPERTY_DROPPED: Code = Code::new(
    "review.scene-property.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("property", ParamType::Text)],
    &["property"],
);

/// 字形の範囲を得られず、注記の枠を文字の高さと字数から近似した
///
/// `review.scene-text-frame.approximated`（0.3.0 から）
pub const REVIEW_SCENE_TEXT_FRAME_APPROXIMATED: Code = Code::new(
    "review.scene-text-frame.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 引き継ぐ・取り込む対象が、指摘の文書にない
///
/// `review.target.missing`（0.2.0 から）
pub const REVIEW_TARGET_MISSING: Code = Code::new(
    "review.target.missing",
    Severity::Error,
    None,
    &[Param::new("target", ParamType::Text)],
    &[],
);

/// 取り込む指摘の対象の形式かハッシュが、文書の同じ ID の対象と違う。先に引き継ぐ
///
/// `review.target.stale`（0.2.0 から）
pub const REVIEW_TARGET_STALE: Code = Code::new(
    "review.target.stale",
    Severity::Error,
    None,
    &[Param::new("target", ParamType::Text)],
    &[],
);

/// 読めないバージョンの指摘の文書
///
/// `review.version.unsupported`（0.2.0 から）
pub const REVIEW_VERSION_UNSUPPORTED: Code = Code::new(
    "review.version.unsupported",
    Severity::Error,
    None,
    &[Param::new("version", ParamType::UInt)],
    &[],
);

/// 引出線と引出線つきの注記の、記号の定義で決まるか大きさの決まらない端部記号を描かなかった。線は描いた（決定 0184）
///
/// `scene.arrowhead.dropped`（0.0.0 から）
pub const SCENE_ARROWHEAD_DROPPED: Code = Code::new(
    "scene.arrowhead.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 引出線つきの注記の記号の、属性の値を描かなかった。記号の中身は描いた（決定 0184）
///
/// `scene.callout-value.dropped`（0.0.0 から）
pub const SCENE_CALLOUT_VALUE_DROPPED: Code = Code::new(
    "scene.callout-value.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 引出線つきの注記を、シーンに描かなかった（決定 0172）（決定 0184 で、引出線つきの注記を描くので使わない）
///
/// `scene.callout.dropped`（0.0.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const SCENE_CALLOUT_DROPPED: Code = Code::new(
    "scene.callout.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 曲線・膨らみのある折れ線を、弦の誤差が許容差以下の折れ線にした（決定 0172）。許容差は起点の長さ
///
/// `scene.curve.approximated`（0.0.0 から）
pub const SCENE_CURVE_APPROXIMATED: Code = Code::new(
    "scene.curve.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[Param::new("tolerance", ParamType::Float)],
    &["tolerance"],
);

/// 表示の部品がない寸法を、定義点から補助線・寸法線と、書式の高さを持つ寸法値の文字で描いた。端部記号は描かない（決定 0184）
///
/// `scene.dimension.approximated`（0.0.0 から）
pub const SCENE_DIMENSION_APPROXIMATED: Code = Code::new(
    "scene.dimension.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 表示の部品から描けない寸法を、シーンに描かなかった（決定 0172）
///
/// `scene.dimension.dropped`（0.0.0 から）
pub const SCENE_DIMENSION_DROPPED: Code = Code::new(
    "scene.dimension.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 塗り（ハッチングの塗り・幅のある線・字形）を三角形に分けられず、表示に描かなかった。点が多すぎるか、輪が分けられない形だった
///
/// `scene.fill.dropped`（0.4.0 から）
pub const SCENE_FILL_DROPPED: Code = Code::new(
    "scene.fill.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// フィット点を許容差で近づけるスプラインを、点を通る曲線で描いた（決定 0184）
///
/// `scene.fit-tolerance.approximated`（0.0.0 から）
pub const SCENE_FIT_TOLERANCE_APPROXIMATED: Code = Code::new(
    "scene.fit-tolerance.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 名前の合うフォントがないので、既定のフォント（書式の区間では文字のフォント）で字形を置いた（決定 0188）
///
/// `scene.font.assumed`（0.0.0 から）
pub const SCENE_FONT_ASSUMED: Code = Code::new(
    "scene.font.assumed",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 渡したフォントに、文字のフォントの名前に合うものも既定のものもないので、字形を置かずに文字列だけを返した（決定 0188）
///
/// `scene.font.missing`（0.0.0 から）
pub const SCENE_FONT_MISSING: Code = Code::new(
    "scene.font.missing",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 字形の輪郭が壊れているか上限を超えて読めないので、その字形の形を空にした（決定 0188）
///
/// `scene.glyph-outline.invalid`（0.0.0 から）
pub const SCENE_GLYPH_OUTLINE_INVALID: Code = Code::new(
    "scene.glyph-outline.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// フォントにない文字を、代わりの字形（.notdef）で置いた（決定 0188）
///
/// `scene.glyph.missing`（0.0.0 から）
pub const SCENE_GLYPH_MISSING: Code = Code::new(
    "scene.glyph.missing",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// グラデーションの塗りを、最初の色で塗った（決定 0172）
///
/// `scene.gradient.approximated`（0.0.0 から）
pub const SCENE_GRADIENT_APPROXIMATED: Code = Code::new(
    "scene.gradient.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 線の間隔が許容差以下のパターンの線の組を、塗りで描いた（決定 0184）
///
/// `scene.hatch-pattern.approximated`（0.0.0 から）
pub const SCENE_HATCH_PATTERN_APPROXIMATED: Code = Code::new(
    "scene.hatch-pattern.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// ハッチングのパターンの線を、シーンに描かなかった。境界も描かない（決定 0184 で、パターンの線を描くので使わない）
///
/// `scene.hatch-pattern.dropped`（0.0.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const SCENE_HATCH_PATTERN_DROPPED: Code = Code::new(
    "scene.hatch-pattern.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 引出線を、シーンに描かなかった（決定 0172）
///
/// `scene.leader.dropped`（0.0.0 から）
pub const SCENE_LEADER_DROPPED: Code = Code::new(
    "scene.leader.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 線種に添える形と文字を、シーンに描かなかった。線と間は描いた（決定 0184 で、文字を描き、形は scene.line-type-shape.dropped で返すので使わない）
///
/// `scene.line-type-mark.dropped`（0.0.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const SCENE_LINE_TYPE_MARK_DROPPED: Code = Code::new(
    "scene.line-type-mark.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 線種に添える形（形のファイルの字形）を、シーンに描かなかった。線と間と文字は描いた（決定 0184）
///
/// `scene.line-type-shape.dropped`（0.0.0 から）
pub const SCENE_LINE_TYPE_SHAPE_DROPPED: Code = Code::new(
    "scene.line-type-shape.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// SHX フォントの字形に未対応の命令があるため、その字形のストロークを描かなかった（#875）
///
/// `scene.shx-opcode.unsupported`（0.3.0 から）
pub const SCENE_SHX_OPCODE_UNSUPPORTED: Code = Code::new(
    "scene.shx-opcode.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("opcode", ParamType::UInt)],
    &["opcode"],
);

/// 次数が上限（`zumen-geom2d` の `MAX_DEGREE`）を超えるスプラインを、制御点で決まる曲線として描かず、フィット点を通る曲線か、点を結ぶ折れ線で描いた（#756）
///
/// `scene.spline-degree.approximated`（0.2.0 から）
pub const SCENE_SPLINE_DEGREE_APPROXIMATED: Code = Code::new(
    "scene.spline-degree.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[Param::new("limit", ParamType::UInt)],
    &["limit"],
);

/// フィット点だけで決まるスプラインを、フィット点を結ぶ折れ線で描いた
///
/// `scene.spline.approximated`（0.0.0 から）
pub const SCENE_SPLINE_APPROXIMATED: Code = Code::new(
    "scene.spline.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 描いた部品がない表を、セルの枠の線と、高さの決まるセルの文字で描いた。枠の表示と色・セルの塗り・記号のセルは描かない（決定 0184）
///
/// `scene.table.approximated`（0.0.0 から）
pub const SCENE_TABLE_APPROXIMATED: Code = Code::new(
    "scene.table.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 表を、シーンに描かなかった（決定 0172）（決定 0184 で、表は描いた部品か行と列から描くので使わない）
///
/// `scene.table.dropped`（0.0.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const SCENE_TABLE_DROPPED: Code = Code::new(
    "scene.table.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 形式の宣言値の高さが、フォントのどの寸法に当たるかが渡されないので、大文字の高さとみなして字形を置いた（決定 0188）
///
/// `scene.text-height.assumed`（0.0.0 から）
pub const SCENE_TEXT_HEIGHT_ASSUMED: Code = Code::new(
    "scene.text-height.assumed",
    Severity::Info,
    None,
    &[Param::new("key", ParamType::Text)],
    &["key"],
);

/// 文字（縦書きの 1 行の文字、測定値の区間、寸法の決まらない文字など）を字形で置けないので、その部分は文字列だけを返した（決定 0188）
///
/// `scene.text-layout.unsupported`（0.0.0 から）
pub const SCENE_TEXT_LAYOUT_UNSUPPORTED: Code = Code::new(
    "scene.text-layout.unsupported",
    Severity::Warning,
    None,
    &[],
    &[],
);

/// アンダーレイの切り抜きを当てずに、アンダーレイの全体を描いた
///
/// `scene.underlay-clip.dropped`（0.0.0 から）
pub const SCENE_UNDERLAY_CLIP_DROPPED: Code = Code::new(
    "scene.underlay-clip.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 画像と PDF でないアンダーレイ（DWF・DGN）を、シーンに描かなかった（決定 0184 で、DWF・DGN も画像として返すので使わない）
///
/// `scene.underlay.dropped`（0.0.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const SCENE_UNDERLAY_DROPPED: Code = Code::new(
    "scene.underlay.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 要素の面の色か透明度が取得できないため、読み手が代替色を決める未解決の色にした
///
/// `scene3d.color.missing`（0.3.0 から）
pub const SCENE3D_COLOR_MISSING: Code = Code::new(
    "scene3d.color.missing",
    Severity::Info,
    Some(Fidelity::Drawn),
    &[],
    &[],
);

/// 3D シーンの局所座標と変換を f32 へ丸めた。error は文書単位の頂点のずれの最大値
///
/// `scene3d.coordinate.approximated`（0.3.0 から）
pub const SCENE3D_COORDINATE_APPROXIMATED: Code = Code::new(
    "scene3d.coordinate.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[Param::new("error", ParamType::Float)],
    &["error"],
);

/// 出力先の 3D 形式で表せない色・透明度・要素 ID・メタデータなどを書き出しから除いた
///
/// `scene3d.export-attribute.dropped`（0.4.0 から）
pub const SCENE3D_EXPORT_ATTRIBUTE_DROPPED: Code = Code::new(
    "scene3d.export-attribute.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("attribute", ParamType::Key),
        Param::new("format", ParamType::Key),
    ],
    &["format", "attribute"],
);

/// 3D シーンの列で表せない形を除き、元の要素の ID は保った
///
/// `scene3d.shape.dropped`（0.3.0 から）
pub const SCENE3D_SHAPE_DROPPED: Code = Code::new(
    "scene3d.shape.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// 所属先に循環か不正な参照があるため、3D シーンの階を不明にした
///
/// `scene3d.storey.invalid`（0.3.0 から）
pub const SCENE3D_STOREY_INVALID: Code = Code::new(
    "scene3d.storey.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 建物の 3D シーンの曲線を、この文書単位の弦の誤差で評価した
///
/// `scene3d.tolerance.approximated`（0.3.0 から）
pub const SCENE3D_TOLERANCE_APPROXIMATED: Code = Code::new(
    "scene3d.tolerance.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[Param::new("tolerance", ParamType::Float)],
    &["tolerance"],
);

/// 3D シーンの生成に必要な値を解けないため、シーンを返さなかった
///
/// `scene3d.value.invalid`（0.3.0 から）
pub const SCENE3D_VALUE_INVALID: Code = Code::new(
    "scene3d.value.invalid",
    Severity::Error,
    None,
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// 座標系の記述がないので、座標系を不明にし、地理の領域モデルには幾何を持たせなかった
///
/// `sima.crs.missing`（0.3.0 から）
pub const SIMA_CRS_MISSING: Code = Code::new(
    "sima.crs.missing",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 座標系・測地系の記述を扱えないので、座標系を不明にした
///
/// `sima.crs.unsupported`（0.3.0 から）
pub const SIMA_CRS_UNSUPPORTED: Code = Code::new(
    "sima.crs.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("system", ParamType::Text)],
    &["system"],
);

/// 円弧・クロソイド・膨らみのある折れ線を、許容差つきの折れ線に近似して移したか書き出した
///
/// `sima.curve.approximated`（0.3.0 から）
pub const SIMA_CURVE_APPROXIMATED: Code = Code::new(
    "sima.curve.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[
        Param::new("kind", ParamType::Key),
        Param::new("tolerance", ParamType::Float),
    ],
    &["kind"],
);

/// SIMA のカンマ区切り形式または JPGIS 版 XML として読めない
///
/// `sima.file.invalid`（0.3.0 から）
pub const SIMA_FILE_INVALID: Code = Code::new(
    "sima.file.invalid",
    Severity::Error,
    None,
    &[Param::new("offset", ParamType::UInt)],
    &[],
);

/// 点数不足・退化・非対応の要素により、区画・路線・図形を移さなかったか書き出さなかった
///
/// `sima.geometry.dropped`（0.3.0 から）
pub const SIMA_GEOMETRY_DROPPED: Code = Code::new(
    "sima.geometry.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Key)],
    &["kind"],
);

/// 画地・路線・地物・曲線が参照する測点・幾何 ID が見つからないので、その参照または要素を移さなかった
///
/// `sima.point.missing`（0.3.0 から）
pub const SIMA_POINT_MISSING: Code = Code::new(
    "sima.point.missing",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("target", ParamType::Text)],
    &["target"],
);

/// 対応していないデータ区分または XML 要素を、領域モデルに移さなかった
///
/// `sima.record.unsupported`（0.3.0 から）
pub const SIMA_RECORD_UNSUPPORTED: Code = Code::new(
    "sima.record.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// 座標・半径・パラメーター・数値などの項目を読めないので、その要素または項目を移さなかった
///
/// `sima.value.invalid`（0.3.0 から）
pub const SIMA_VALUE_INVALID: Code = Code::new(
    "sima.value.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("field", ParamType::Key),
        Param::new("kind", ParamType::Text),
    ],
    &["kind", "field"],
);

/// 地理の領域モデルの座標系を平面直角座標（メートルの北・東）に換算できないので、SIMA に書き出せない
///
/// `sima.write-crs.unsupported`（0.3.0 から）
pub const SIMA_WRITE_CRS_UNSUPPORTED: Code = Code::new(
    "sima.write-crs.unsupported",
    Severity::Error,
    None,
    &[Param::new("epsg", ParamType::UInt)],
    &[],
);

/// 建物モデルへ移さない要素（形にしない断面の子・配筋・寸法を引かない鋼材の規格・拡張など）。要素の名前ごとにまとめる
///
/// `stbridge.element.unsupported`（0.4.0 から）
pub const STBRIDGE_ELEMENT_UNSUPPORTED: Code = Code::new(
    "stbridge.element.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("element", ParamType::Text)],
    &["element"],
);

/// 根の要素が ST_BRIDGE でないか、version がないので、ST-Bridge として読めない
///
/// `stbridge.file.invalid`（0.4.0 から）
pub const STBRIDGE_FILE_INVALID: Code =
    Code::new("stbridge.file.invalid", Severity::Error, None, &[], &[]);

/// 鋼材の規格の丸み（r）を形に入れず、角のある断面で移した。丸みの値は鋼材の規格の属性としてプロパティに残す
///
/// `stbridge.fillet.dropped`（0.4.0 から）
pub const STBRIDGE_FILLET_DROPPED: Code = Code::new(
    "stbridge.fillet.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("element", ParamType::Text)],
    &["element"],
);

/// 部材を決める節点が足りないか重なるので、部材に配置を持たせなかった
///
/// `stbridge.placement.dropped`（0.4.0 から）
pub const STBRIDGE_PLACEMENT_DROPPED: Code = Code::new(
    "stbridge.placement.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("element", ParamType::Text)],
    &["element"],
);

/// 部材などの属性が指す節点・断面・部材がないので、その参照を移さなかった
///
/// `stbridge.reference.missing`（0.4.0 から）
pub const STBRIDGE_REFERENCE_MISSING: Code = Code::new(
    "stbridge.reference.missing",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("attribute", ParamType::Text),
        Param::new("element", ParamType::Text),
        Param::new("target", ParamType::Text),
    ],
    &["element", "attribute"],
);

/// 部材の断面の形を作れないので、形を移さなかった。reason は non_planar（面の部材の節点が 1 つの平面にない）か figure_mismatch（部材と断面の形の種類が合わない）
///
/// `stbridge.shape.dropped`（0.4.0 から）
pub const STBRIDGE_SHAPE_DROPPED: Code = Code::new(
    "stbridge.shape.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("element", ParamType::Text),
        Param::new("reason", ParamType::Text),
    ],
    &["element", "reason"],
);

/// 2.0 系と 2.1 系でない ST-Bridge の版（1.x など）なので、読まなかった
///
/// `stbridge.version.unsupported`（0.4.0 から）
pub const STBRIDGE_VERSION_UNSUPPORTED: Code = Code::new(
    "stbridge.version.unsupported",
    Severity::Error,
    None,
    &[Param::new("version", ParamType::Text)],
    &[],
);

/// 書き戻す P2Z・SFZ のアーカイブが ZIP64 を要する大きさになる。ZIP64 は書かない（#385）
///
/// `sxf.archive.unsupported`（0.2.0 から）
pub const SXF_ARCHIVE_UNSUPPORTED: Code =
    Code::new("sxf.archive.unsupported", Severity::Error, None, &[], &[]);

/// 要素が指すレイヤ・色・線種・線幅のコードに定義がない
///
/// `sxf.code.missing`（0.0.0 から）
pub const SXF_CODE_MISSING: Code = Code::new(
    "sxf.code.missing",
    Severity::Warning,
    None,
    &[
        Param::new("code", ParamType::Int),
        Param::new("kind", ParamType::Text),
    ],
    &["kind", "code"],
);

/// ISO 10303-21 の始まり・DATA のセクション・終わりのどれかがない
///
/// `sxf.file.invalid`（0.0.0 から）
pub const SXF_FILE_INVALID: Code = Code::new("sxf.file.invalid", Severity::Error, None, &[], &[]);

/// 図面モデルにまだ移せない種類のフィーチャを、移さなかった
///
/// `sxf.lift.dropped`（0.0.0 から）
pub const SXF_LIFT_DROPPED: Code = Code::new(
    "sxf.lift.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// 引数が足りないか、読めないか、範囲の外のフィーチャを、移さなかった
///
/// `sxf.lift.invalid`（0.0.0 から）
pub const SXF_LIFT_INVALID: Code = Code::new(
    "sxf.lift.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("kind", ParamType::Text)],
    &["kind"],
);

/// 用紙のフィーチャより後に書いた要素を、用紙の要素とした
///
/// `sxf.member.assumed`（0.0.0 から）
pub const SXF_MEMBER_ASSUMED: Code =
    Code::new("sxf.member.assumed", Severity::Info, None, &[], &[]);

/// P21 の同じ番号の実体はファイルの順で最初だけを使い、後の実体を図面モデルに移さなかった
///
/// `sxf.p21-instance.dropped`（0.2.0 から）
pub const SXF_P21_INSTANCE_DROPPED: Code = Code::new(
    "sxf.p21-instance.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("id", ParamType::UInt)],
    &["id"],
);

/// P21 の要素が複数のレイヤに属するので、番号が最小の仮でないレイヤを使い、ほかのレイヤへの割り当てを移さなかった
///
/// `sxf.p21-layer-member.dropped`（0.2.0 から）
pub const SXF_P21_LAYER_MEMBER_DROPPED: Code = Code::new(
    "sxf.p21-layer-member.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("id", ParamType::UInt)],
    &["id"],
);

/// P21 の実体が、ない実体を参照している
///
/// `sxf.p21-reference.missing`（0.0.0 から）
pub const SXF_P21_REFERENCE_MISSING: Code = Code::new(
    "sxf.p21-reference.missing",
    Severity::Warning,
    None,
    &[Param::new("id", ParamType::UInt)],
    &[],
);

/// P21 は番号が最小の用紙だけを使い、ほかの用紙を図面モデルに移さなかった
///
/// `sxf.p21-sheet.dropped`（0.2.0 から）
pub const SXF_P21_SHEET_DROPPED: Code = Code::new(
    "sxf.p21-sheet.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("id", ParamType::UInt)],
    &["id"],
);

/// P21 に用紙（DRAWING_SHEET_REVISION）がないので、要素を図面モデルに移さなかった
///
/// `sxf.p21-sheet.missing`（0.0.0 から）
pub const SXF_P21_SHEET_MISSING: Code = Code::new(
    "sxf.p21-sheet.missing",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// P21 の図面モデルへの変換はまだないので、空の図面にした
///
/// `sxf.p21.unsupported`（0.0.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const SXF_P21_UNSUPPORTED: Code = Code::new(
    "sxf.p21.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// 画像の作図グループに、範囲を示す折れ線がないので、画像を移さなかった
///
/// `sxf.raster-frame.missing`（0.0.0 から）
pub const SXF_RASTER_FRAME_MISSING: Code = Code::new(
    "sxf.raster-frame.missing",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 文かフィーチャのコメントの形が読めないので、レコードにせずに、次の文から読んだ
///
/// `sxf.record.invalid`（0.0.0 から）
pub const SXF_RECORD_INVALID: Code =
    Code::new("sxf.record.invalid", Severity::Warning, None, &[], &[]);

/// 属性ファイル（SAF）の知らない要素なので、読まなかった
///
/// `sxf.saf-element.unsupported`（0.2.0 から）
pub const SXF_SAF_ELEMENT_UNSUPPORTED: Code = Code::new(
    "sxf.saf-element.unsupported",
    Severity::Warning,
    None,
    &[Param::new("element", ParamType::Text)],
    &["element"],
);

/// 属性ファイルの図形の図形識別番号を持つ要素が図面にないので、その属性を要素に結ばなかった
///
/// `sxf.saf-figure.dropped`（0.2.0 から）
pub const SXF_SAF_FIGURE_DROPPED: Code = Code::new(
    "sxf.saf-figure.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("figure", ParamType::Text)],
    &[],
);

/// 図面の属性ファイル用の属性付加機構（$$ATRF$$）の図形識別番号の図形が、属性ファイルにない
///
/// `sxf.saf-figure.missing`（0.2.0 から）
pub const SXF_SAF_FIGURE_MISSING: Code = Code::new(
    "sxf.saf-figure.missing",
    Severity::Warning,
    None,
    &[Param::new("figure", ParamType::Text)],
    &["figure"],
);

/// 属性ファイル（SAF）の要素の、省略できないタグ属性がないか、図形識別番号が重なるので、その値か図形を読まなかった
///
/// `sxf.saf-value.invalid`（0.2.0 から）
pub const SXF_SAF_VALUE_INVALID: Code = Code::new(
    "sxf.saf-value.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("element", ParamType::Text),
        Param::new("field", ParamType::Text),
    ],
    &["element", "field"],
);

/// FILE_SCHEMA が SXF の図面のスキーマ（ASSOCIATIVE_DRAUGHTING）でない
///
/// `sxf.schema.unsupported`（0.0.0 から）
pub const SXF_SCHEMA_UNSUPPORTED: Code = Code::new(
    "sxf.schema.unsupported",
    Severity::Error,
    None,
    &[Param::new("schema", ParamType::Text)],
    &[],
);

/// 自分を直接か間接に配置する作図グループの配置を、展開しなかった
///
/// `sxf.sfig-cycle.invalid`（0.0.0 から）
pub const SXF_SFIG_CYCLE_INVALID: Code = Code::new(
    "sxf.sfig-cycle.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 配置が指す複合図形の定義がないので、配置を移さなかった
///
/// `sxf.sfig.missing`（0.0.0 から）
pub const SXF_SFIG_MISSING: Code = Code::new(
    "sxf.sfig.missing",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// SXF に新しい文字を足すとき、字形の寸法がないため文字の高さと字数から範囲幅を見積もった
///
/// `sxf.text-width.approximated`（0.3.0 から）
pub const SXF_TEXT_WIDTH_APPROXIMATED: Code = Code::new(
    "sxf.text-width.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[],
    &[],
);

/// 単バンドの数値標高格子のうち、GDAL_NODATA・非有限値・読めない値のセルを点群モデルに含めなかった。cells は理由ごとのセルの数
///
/// `tiff.cell.dropped`（0.4.0 から）
pub const TIFF_CELL_DROPPED: Code = Code::new(
    "tiff.cell.dropped",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[
        Param::new("cells", ParamType::UInt),
        Param::new("reason", ParamType::Key),
    ],
    &["reason"],
);

/// 対応していない圧縮方式の IFD なので、そのページの画素を読めなかった
///
/// `tiff.compression.unsupported`（0.3.0 から）
pub const TIFF_COMPRESSION_UNSUPPORTED: Code = Code::new(
    "tiff.compression.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("compression", ParamType::UInt)],
    &["compression"],
);

/// GeoTIFF の座標参照系がないので、座標系を不明にし、地理・点群の領域モデルには幾何を持たせなかった
///
/// `tiff.crs.missing`（0.3.0 から）
pub const TIFF_CRS_MISSING: Code = Code::new(
    "tiff.crs.missing",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[],
    &[],
);

/// GeoTIFF の座標参照系 EPSG コードを扱えないので、座標系を不明にした
///
/// `tiff.crs.unsupported`（0.3.0 から）
pub const TIFF_CRS_UNSUPPORTED: Code = Code::new(
    "tiff.crs.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("epsg", ParamType::UInt)],
    &["epsg"],
);

/// クラシック TIFF（TIFF 6.0）として読めないか、ヘッダー・IFD・ストリップ・タイル・圧縮列が壊れている
///
/// `tiff.file.invalid`（0.3.0 から）
pub const TIFF_FILE_INVALID: Code = Code::new(
    "tiff.file.invalid",
    Severity::Error,
    None,
    &[Param::new("offset", ParamType::UInt)],
    &[],
);

/// 対応していない色空間・ビット深さ・予測子・配置の IFD なので、そのページまたは要素を移さなかった
///
/// `tiff.format.unsupported`（0.3.0 から）
pub const TIFF_FORMAT_UNSUPPORTED: Code = Code::new(
    "tiff.format.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// 単バンドの数値標高格子または平面直角座標の格子条件を満たさないので、点群モデルに持ち上げなかった
///
/// `tiff.grid.unsupported`（0.3.0 から）
pub const TIFF_GRID_UNSUPPORTED: Code = Code::new(
    "tiff.grid.unsupported",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// GDAL_NODATA タグの文字列を数値として読めないので、欠損値の除外に使わなかった
///
/// `tiff.nodata.invalid`（0.3.0 から）
pub const TIFF_NODATA_INVALID: Code = Code::new(
    "tiff.nodata.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("value", ParamType::Text)],
    &["value"],
);

/// 解釈しない TIFF・GeoTIFF タグを読み飛ばした
///
/// `tiff.tag.unsupported`（0.3.0 から）
pub const TIFF_TAG_UNSUPPORTED: Code = Code::new(
    "tiff.tag.unsupported",
    Severity::Info,
    Some(Fidelity::Dropped),
    &[Param::new("tag", ParamType::UInt)],
    &["tag"],
);

/// 明示指定により座標参照系を変換せず局所座標で 3D Tiles を書き出した
///
/// `tiles3d.crs.assumed`（0.4.0 から）
pub const TILES3D_CRS_ASSUMED: Code = Code::new(
    "tiles3d.crs.assumed",
    Severity::Warning,
    None,
    &[Param::new("mode", ParamType::Key)],
    &["mode"],
);

/// 水平の座標参照系が不明なため、ECEF の 3D Tiles を書き出さなかった
///
/// `tiles3d.crs.missing`（0.4.0 から）
pub const TILES3D_CRS_MISSING: Code =
    Code::new("tiles3d.crs.missing", Severity::Error, None, &[], &[]);

/// 指定または入力の座標参照系が 3D Tiles の ECEF 変換に対応していないため、書き出さなかった
///
/// `tiles3d.crs.unsupported`（0.4.0 から）
pub const TILES3D_CRS_UNSUPPORTED: Code = Code::new(
    "tiles3d.crs.unsupported",
    Severity::Error,
    None,
    &[Param::new("crs", ParamType::Text)],
    &["crs"],
);

/// ジオイド格子の範囲外または無効な格子点があり、楕円体高へ換算できなかった
///
/// `tiles3d.geoid.missing`（0.4.0 から）
pub const TILES3D_GEOID_MISSING: Code =
    Code::new("tiles3d.geoid.missing", Severity::Error, None, &[], &[]);

/// 入力に高さの基準がないため、要求で指定された高さの扱いを仮定した
///
/// `tiles3d.height-datum.assumed`（0.4.0 から）
pub const TILES3D_HEIGHT_DATUM_ASSUMED: Code = Code::new(
    "tiles3d.height-datum.assumed",
    Severity::Info,
    None,
    &[Param::new("reference", ParamType::Key)],
    &["reference"],
);

/// 高さの基準が不明なため、ECEF の 3D Tiles を書き出さなかった
///
/// `tiles3d.height-datum.missing`（0.4.0 から）
pub const TILES3D_HEIGHT_DATUM_MISSING: Code = Code::new(
    "tiles3d.height-datum.missing",
    Severity::Error,
    None,
    &[],
    &[],
);

/// 入力の高さの基準が 3D Tiles の ECEF 変換に対応していないため、書き出さなかった
///
/// `tiles3d.height-datum.unsupported`（0.4.0 から）
pub const TILES3D_HEIGHT_DATUM_UNSUPPORTED: Code = Code::new(
    "tiles3d.height-datum.unsupported",
    Severity::Error,
    None,
    &[Param::new("datum", ParamType::Text)],
    &["datum"],
);

/// ジオイド高の格子なしで標高を楕円体高として近似し、3D Tiles を書き出した
///
/// `tiles3d.height.approximated`（0.4.0 から）
pub const TILES3D_HEIGHT_APPROXIMATED: Code = Code::new(
    "tiles3d.height.approximated",
    Severity::Warning,
    Some(Fidelity::Approximated),
    &[Param::new("reason", ParamType::Key)],
    &["reason"],
);

/// セルの参照か共有文字列の番号が読めないので、そのセルか結合セルを飛ばした（#391）
///
/// `xlsx.cell.invalid`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const XLSX_CELL_INVALID: Code = Code::new(
    "xlsx.cell.invalid",
    Severity::Warning,
    None,
    &[
        Param::new("reference", ParamType::Text),
        Param::new("sheet", ParamType::Text),
    ],
    &[],
);

/// xlsx のブックの部品（workbook.xml）がないか読めないので、表として読まなかった（#391）
///
/// `xlsx.file.invalid`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const XLSX_FILE_INVALID: Code = Code::new("xlsx.file.invalid", Severity::Error, None, &[], &[]);

/// xlsx の部品がないか XML として読めないので、その部品を飛ばした（#391）。name はアーカイブの中の名前かシートの名前
///
/// `xlsx.part.invalid`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const XLSX_PART_INVALID: Code = Code::new(
    "xlsx.part.invalid",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// ワークシートでないシート（グラフのシートなど）なので、読まなかった（#391）
///
/// `xlsx.sheet.unsupported`（0.2.0 から）
#[deprecated = "廃止した code（catalog/codes.toml）"]
pub const XLSX_SHEET_UNSUPPORTED: Code = Code::new(
    "xlsx.sheet.unsupported",
    Severity::Info,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// XML の形になっていないので読めない
///
/// `xml.document.invalid`（0.2.0 から）
pub const XML_DOCUMENT_INVALID: Code =
    Code::new("xml.document.invalid", Severity::Error, None, &[], &[]);

/// 文書型宣言（DTD）を処理しなかった。外部の DTD と実体も解決しない
///
/// `xml.dtd.dropped`（0.2.0 から）
pub const XML_DTD_DROPPED: Code = Code::new("xml.dtd.dropped", Severity::Info, None, &[], &[]);

/// XML 1.0 の文字ではない値を書こうとした（#866）
///
/// `xml.edit-character.invalid`（0.3.0 から）
pub const XML_EDIT_CHARACTER_INVALID: Code = Code::new(
    "xml.edit-character.invalid",
    Severity::Error,
    None,
    &[Param::new("code", ParamType::UInt)],
    &[],
);

/// 子の要素を持つ項目の文字全体は置き換えない（#866）
///
/// `xml.edit-children.unsupported`（0.3.0 から）
pub const XML_EDIT_CHILDREN_UNSUPPORTED: Code = Code::new(
    "xml.edit-children.unsupported",
    Severity::Error,
    None,
    &[],
    &[],
);

/// 元の文字コードで値を同じ文字に戻せない（#866）
///
/// `xml.edit-encoding.failed`（0.3.0 から）
pub const XML_EDIT_ENCODING_FAILED: Code =
    Code::new("xml.edit-encoding.failed", Severity::Error, None, &[], &[]);

/// 追加する XML の名前が QName ではない（#866）
///
/// `xml.edit-name.invalid`（0.3.0 から）
pub const XML_EDIT_NAME_INVALID: Code =
    Code::new("xml.edit-name.invalid", Severity::Error, None, &[], &[]);

/// 追加する要素の名前空間の接頭辞が宣言されていない（#866）
///
/// `xml.edit-namespace.missing`（0.3.0 から）
pub const XML_EDIT_NAMESPACE_MISSING: Code = Code::new(
    "xml.edit-namespace.missing",
    Severity::Error,
    None,
    &[Param::new("prefix", ParamType::Text)],
    &[],
);

/// 同じ要素や重なる範囲への変更が競合する（#866）
///
/// `xml.edit-range.invalid`（0.3.0 から）
pub const XML_EDIT_RANGE_INVALID: Code =
    Code::new("xml.edit-range.invalid", Severity::Error, None, &[], &[]);

/// 指定した XML の要素がない（#866）
///
/// `xml.edit-target.missing`（0.3.0 から）
pub const XML_EDIT_TARGET_MISSING: Code = Code::new(
    "xml.edit-target.missing",
    Severity::Error,
    None,
    &[Param::new("index", ParamType::UInt)],
    &[],
);

/// UTF-8 と Shift_JIS のほかの文字コードなので、読まなかった
///
/// `xml.encoding.unsupported`（0.2.0 から）
pub const XML_ENCODING_UNSUPPORTED: Code = Code::new(
    "xml.encoding.unsupported",
    Severity::Error,
    None,
    &[Param::new("encoding", ParamType::Text)],
    &["encoding"],
);

/// DTD で宣言する実体の参照なので、戻さずにそのままの文字にした
///
/// `xml.entity.unsupported`（0.2.0 から）
pub const XML_ENTITY_UNSUPPORTED: Code = Code::new(
    "xml.entity.unsupported",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &["name"],
);

/// 宣言されていない名前空間の接頭辞なので、名前空間のない名前にした
///
/// `xml.namespace.missing`（0.2.0 から）
pub const XML_NAMESPACE_MISSING: Code = Code::new(
    "xml.namespace.missing",
    Severity::Warning,
    None,
    &[Param::new("prefix", ParamType::Text)],
    &["prefix"],
);

/// XML の出力の長さを扱えないか、出力の領域を確保できない（#866）
///
/// `xml.write.failed`（0.3.0 から）
pub const XML_WRITE_FAILED: Code = Code::new("xml.write.failed", Severity::Error, None, &[], &[]);

/// 16 ビット色がすべて 255 以下で 8 ビットの整数と区別できないため、8 ビットに丸めた
///
/// `xyz.color.approximated`（0.6.0 から）
pub const XYZ_COLOR_APPROXIMATED: Code = Code::new(
    "xyz.color.approximated",
    Severity::Info,
    Some(Fidelity::Approximated),
    &[Param::new("points", ParamType::UInt)],
    &[],
);

/// 列の数から属性を推定できないので、4 列目からを移さなかった
///
/// `xyz.column.dropped`（0.2.0 から）
pub const XYZ_COLUMN_DROPPED: Code = Code::new(
    "xyz.column.dropped",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[Param::new("columns", ParamType::UInt)],
    &[],
);

/// XYZ は座標系を書かないので、座標系を不明にした
///
/// `xyz.crs.missing`（0.2.0 から）
pub const XYZ_CRS_MISSING: Code = Code::new("xyz.crs.missing", Severity::Warning, None, &[], &[]);

/// 3 つ以上の数を並べた行がない
///
/// `xyz.file.invalid`（0.2.0 から）
pub const XYZ_FILE_INVALID: Code = Code::new("xyz.file.invalid", Severity::Error, None, &[], &[]);

/// 数を読めない行か、列の数が最初の行と違う行を、読まなかった
///
/// `xyz.line.invalid`（0.2.0 から）
pub const XYZ_LINE_INVALID: Code = Code::new(
    "xyz.line.invalid",
    Severity::Warning,
    Some(Fidelity::Dropped),
    &[
        Param::new("line", ParamType::UInt),
        Param::new("lines", ParamType::UInt),
    ],
    &[],
);

/// 中央ディレクトリの終わりの記録がないか、中央ディレクトリが壊れていて、ZIP のアーカイブとして読めない
///
/// `zip.archive.invalid`（0.2.0 から）
pub const ZIP_ARCHIVE_INVALID: Code =
    Code::new("zip.archive.invalid", Severity::Error, None, &[], &[]);

/// 展開した項目の CRC-32 が、記録した値と合わない
///
/// `zip.crc.invalid`（0.2.0 から）
pub const ZIP_CRC_INVALID: Code = Code::new(
    "zip.crc.invalid",
    Severity::Error,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// 項目のデータを展開できない（deflate が壊れている・大きさが記録と合わない）
///
/// `zip.data.invalid`（0.2.0 から）
pub const ZIP_DATA_INVALID: Code = Code::new(
    "zip.data.invalid",
    Severity::Error,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// 同じ名前の項目が複数あるので、初めのものを使った
///
/// `zip.duplicate.dropped`（0.2.0 から）
pub const ZIP_DUPLICATE_DROPPED: Code = Code::new(
    "zip.duplicate.dropped",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// 暗号化した項目は読まない（決定 0210）
///
/// `zip.encryption.unsupported`（0.2.0 から）
pub const ZIP_ENCRYPTION_UNSUPPORTED: Code = Code::new(
    "zip.encryption.unsupported",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// ローカルヘッダーが壊れているか、データがアーカイブの外にはみ出す項目を読まなかった
///
/// `zip.entry.invalid`（0.2.0 から）
pub const ZIP_ENTRY_INVALID: Code = Code::new(
    "zip.entry.invalid",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// stored と deflate でない圧縮の方式の項目は読まない（決定 0210）
///
/// `zip.method.unsupported`（0.2.0 から）
pub const ZIP_METHOD_UNSUPPORTED: Code = Code::new(
    "zip.method.unsupported",
    Severity::Warning,
    None,
    &[
        Param::new("method", ParamType::UInt),
        Param::new("name", ParamType::Text),
    ],
    &[],
);

/// ZIP の項目の名前が、パスとして安全でない（`..`・絶対パス・ドライブ名・NUL を含む）
///
/// `zip.path.unsafe`（0.0.0 から）
pub const ZIP_PATH_UNSAFE: Code = Code::new(
    "zip.path.unsafe",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// データの範囲がほかの項目と重なる項目を読まなかった（決定 0210）
///
/// `zip.range.unsafe`（0.2.0 から）
pub const ZIP_RANGE_UNSAFE: Code = Code::new(
    "zip.range.unsafe",
    Severity::Warning,
    None,
    &[Param::new("name", ParamType::Text)],
    &[],
);

/// 複数の部分に分けた ZIP のアーカイブは、読まない（決定 0210）
///
/// `zip.split.unsupported`（0.2.0 から）
pub const ZIP_SPLIT_UNSUPPORTED: Code =
    Code::new("zip.split.unsupported", Severity::Error, None, &[], &[]);

/// 台帳のすべての code（名前の順）
#[allow(deprecated)]
pub const ALL: &[Code] = &[
    BCF_ASPECT_RATIO_DROPPED,
    BCF_CAMERA_INVALID,
    BCF_CONVERSION_UNSUPPORTED,
    BCF_ELEMENT_UNSUPPORTED,
    BCF_ENCODING_UNSUPPORTED,
    BCF_FILE_INVALID,
    BCF_LOCATION_UNSUPPORTED,
    BCF_MARKUP_UNSUPPORTED,
    BCF_ORIGIN_DROPPED,
    BCF_SIZE_UNSUPPORTED,
    BCF_UNIT_UNSUPPORTED,
    BCF_VALUE_ASSUMED,
    BCF_VALUE_MISSING,
    BCF_VERSION_UNSUPPORTED,
    BORING_ELEMENT_UNSUPPORTED,
    BORING_FILE_INVALID,
    BORING_VALUE_INVALID,
    BUDGET_DECODED_BYTES_EXCEEDED,
    BUDGET_DEPTH_EXCEEDED,
    BUDGET_ELEMENTS_EXCEEDED,
    BUDGET_INPUT_BYTES_EXCEEDED,
    BUDGET_MODEL_BYTES_EXCEEDED,
    BUDGET_RECORDS_EXCEEDED,
    BUDGET_SEGMENTS_EXCEEDED,
    BUDGET_TIME_EXCEEDED,
    BUDGET_WORK_EXCEEDED,
    BUILDING_BOOLEAN_FAILED,
    BUILDING_DRAWING_DROPPED,
    BUILDING_DRAWING_FAILED,
    BUILDING_GLOBAL_ID_EXISTS,
    BUILDING_GLOBAL_ID_INVALID,
    BUILDING_GRID_APPROXIMATED,
    BUILDING_ID_EXISTS,
    BUILDING_JOINERY_DRAWN,
    BUILDING_LINE_DROPPED,
    BUILDING_MEASURE_APPROXIMATED,
    BUILDING_MEASURE_FAILED,
    BUILDING_PLACEMENT_INVALID,
    BUILDING_PLACEMENT_MISSING,
    BUILDING_PLACEMENT_UNSUPPORTED,
    BUILDING_SHAPE_DROPPED,
    CALL_DOCUMENT_EXISTS,
    CALL_DOCUMENT_MISSING,
    CALL_DOCUMENT_UNSUPPORTED,
    CALL_FIELD_MISSING,
    CALL_FIELD_UNSUPPORTED,
    CALL_FORMAT_UNSUPPORTED,
    CALL_INPUT_MISSING,
    CALL_JSON_INVALID,
    CALL_OP_UNSUPPORTED,
    CALL_PROCESS_CAUGHT,
    CALL_REQUEST_CANCELLED,
    CALL_VALUE_INVALID,
    CALL_VERSION_UNSUPPORTED,
    CATALOG_FILE_INVALID,
    CHANGE_CHARACTER_UNSUPPORTED,
    CHANGE_COPY_UNSUPPORTED,
    CHANGE_DOCUMENT_STALE,
    CHANGE_DWG_CLASS_MISSING,
    CHANGE_DWG_VERSION_UNSUPPORTED,
    CHANGE_EDIT_UNSUPPORTED,
    CHANGE_ELEMENT_MISSING,
    CHANGE_ELEMENT_STALE,
    CHANGE_FORMAT_UNSUPPORTED,
    CHANGE_HATCH_UNSUPPORTED,
    CHANGE_REFERENCES_FAILED,
    CHANGE_STYLE_UNSUPPORTED,
    CHANGE_SYMBOL_CYCLE_INVALID,
    CHANGE_SYMBOL_UNSUPPORTED,
    CHANGE_TABLE_CELL_UNSUPPORTED,
    CHANGE_TABLE_HEIGHT_UNSUPPORTED,
    CHANGE_TABLE_INPUT_UNSUPPORTED,
    CHANGE_TABLE_STYLE_MISSING,
    CHANGE_TABLE_STYLE_UNSUPPORTED,
    CHANGE_TABLE_TEXT_UNSUPPORTED,
    CHANGE_TABLE_TITLE_UNSUPPORTED,
    CHANGE_TABLE_WIDTH_UNSUPPORTED,
    CHANGE_XDATA_UNSUPPORTED,
    CITYGML_CRS_UNSUPPORTED,
    CITYGML_ELEMENT_UNSUPPORTED,
    CITYGML_REFERENCE_UNSUPPORTED,
    CITYGML_VALUE_INVALID,
    CIVIL_CROSS_SECTION_HEIGHT_UNSUPPORTED,
    CIVIL_CURVE_APPROXIMATED,
    CIVIL_CURVE_UNSUPPORTED,
    CIVIL_DISTANCE_MISSING,
    CIVIL_PROFILE_MISSING,
    CIVIL_SEGMENT_START_INVALID,
    CIVIL_SEGMENT_INVALID,
    CIVIL_STATION_APPROXIMATED,
    CIVIL_STATION_ASSUMED,
    CIVIL_STATION_INVALID,
    CIVIL_STATION_MISSING,
    CIVIL_TRIANGLE_INVALID,
    CIVIL_VALUE_DROPPED,
    CONVERT_ATTRIBUTE_DRAWN,
    CONVERT_ELEMENT_UNSUPPORTED,
    CONVERT_FORMAT_UNSUPPORTED,
    CONVERT_ITEM_APPROXIMATED,
    CONVERT_ITEM_DRAWN,
    CONVERT_LAYER_FIELD_DROPPED,
    CONVERT_VIEW_APPROXIMATED,
    CREATE_FORMAT_UNSUPPORTED,
    CRS_CONTROL_POINT_INVALID,
    CRS_CONTROL_POINTS_FAILED,
    CRS_DATUM_GRID_INVALID,
    CRS_DATUM_GRID_MISSING,
    CRS_DATUM_GRID_UNSUPPORTED,
    CRS_DATUM_SHIFT_MISSING,
    CRS_GEODATA_CRS_UNSUPPORTED,
    CRS_GEODATA_INVALID,
    CRS_GEODATA_UNSUPPORTED,
    CRS_GEOID_INVALID,
    CRS_GEOID_UNSUPPORTED,
    CRS_HEIGHT_DATUM_UNSUPPORTED,
    CRS_HEIGHT_REALIZATION_ASSUMED,
    CRS_HEIGHT_REALIZATION_MIXED,
    CRS_PROJECTION_UNSUPPORTED,
    CSV_ENCODING_INVALID,
    CSV_QUOTE_INVALID,
    DELIVERY_EDIT_HASH_STALE,
    DELIVERY_EDIT_PATH_MISSING,
    DELIVERY_FILE_INVALID,
    DELIVERY_NAME_UNSAFE,
    DEVIATION_CRS_MIXED,
    DEVIATION_HEIGHT_DATUM_ASSUMED,
    DRAWING_BINARY_FIELD_DROPPED,
    DRAWING_BINARY_SECTION_DROPPED,
    DRAWING_BINARY_SIZE_EXCEEDED,
    DRAWING_BINARY_VALUE_UNSUPPORTED,
    DRAWING_BINARY_VERSION_UNSUPPORTED,
    DRAWING_BINARY_INVALID,
    DRAWING_CALIBRATION_INVALID,
    DRAWING_DIFF_AXES_MIXED,
    DRAWING_DIFF_ELEMENT_UNSUPPORTED,
    DRAWING_DIFF_MATCH_FAILED,
    DRAWING_DIFF_UNIT_MIXED,
    DRAWING_ELEMENT_CONSTRUCTION_APPROXIMATED,
    DRAWING_ELEMENT_CONSTRUCTION_FAILED,
    DRAWING_ELEMENT_INTERSECTION_APPROXIMATED,
    DRAWING_ELEMENT_INTERSECTION_FAILED,
    DRAWING_ELEMENT_MEASUREMENT_APPROXIMATED,
    DRAWING_ELEMENT_MEASUREMENT_FAILED,
    DRAWING_ELEMENT_REGION_APPROXIMATED,
    DRAWING_ELEMENT_REGION_FAILED,
    DRAWING_ENTITY_DETAILS_FAILED,
    DRAWING_ENTITY_GEOMETRY_UNSUPPORTED,
    DRAWING_MARK_HEIGHT_DROPPED,
    DRAWING_MEASUREMENT_FAILED,
    DRAWING_METADATA_FAILED,
    DRAWING_PLACEMENT_INVALID,
    DRAWING_TABLE_EXTRACT_DROPPED,
    DRAWING_TABLE_EXTRACT_FAILED,
    DWG_CHANGE_UNSUPPORTED,
    DWG_CRC_INVALID,
    DWG_DATA_INVALID,
    DWG_DXF_HEADER_DROPPED,
    DWG_DXF_RECORD_DROPPED,
    DWG_DXF_REFERENCE_DROPPED,
    DWG_EDIT_UNSUPPORTED,
    DWG_FILE_INVALID,
    DWG_LAYER_MISSING,
    DWG_OBJECT_INVALID,
    DWG_OBJECT_MISSING,
    DWG_RECORD_MISSING,
    DWG_TABLE_FORMAT_UNSUPPORTED,
    DWG_TYPE_UNSUPPORTED,
    DWG_VERSION_UNSUPPORTED,
    DWG_XDATA_INVALID,
    DXF_ARC_DIMENSION_LEADER_DROPPED,
    DXF_BINARY_VALUE_UNSUPPORTED,
    DXF_BINARY_INVALID,
    DXF_BINARY_UNSUPPORTED,
    DXF_BLOCK_CYCLE_INVALID,
    DXF_BLOCK_MISSING,
    DXF_CELL_VALUE_DROPPED,
    DXF_CHANGE_UNSUPPORTED,
    DXF_CLIP_DROPPED,
    DXF_CODE_PAGE_UNSUPPORTED,
    DXF_ELEMENT_MISSING,
    DXF_ENTITY_DROPPED,
    DXF_EXTENSION_DICTIONARY_DROPPED,
    DXF_EXTENSION_DICTIONARY_UNSUPPORTED,
    DXF_GROUP_CODE_DROPPED,
    DXF_GROUP_CODE_MISSING,
    DXF_HANDLE_SEED_MISSING,
    DXF_HATCH_SPLINE_UNSUPPORTED,
    DXF_HEADER_VARIABLE_DROPPED,
    DXF_LEADER_LINE_STYLE_DROPPED,
    DXF_LIFT_DROPPED,
    DXF_LIFT_INVALID,
    DXF_LINE_TYPE_ELEMENT_DROPPED,
    DXF_MTEXT_COLUMNS_UNSUPPORTED,
    DXF_NON_PLANAR_DROPPED,
    DXF_OBJECT_UNSUPPORTED,
    DXF_PAPER_SPACE_DROPPED,
    DXF_REAL_UNSUPPORTED,
    DXF_RECORD_MISSING,
    DXF_RECORD_UNSAFE,
    DXF_SECTION_DROPPED,
    DXF_TABLE_DROPPED,
    DXF_TAG_INVALID,
    DXF_TAG_MISSING,
    DXF_TEXT_EQUIVALENT,
    DXF_TEXT_INVALID,
    DXF_UNITS_MISSING,
    DXF_VALUE_INVALID,
    DXF_VALUE_UNSAFE,
    DXF_VERSION_UNSUPPORTED,
    DXF_VIEWPORT_UNSUPPORTED,
    DXF_XDATA_UNSUPPORTED,
    E57_ATTRIBUTE_DROPPED,
    E57_COORDINATES_MISSING,
    E57_CRS_INVALID,
    E57_CRS_MISSING,
    E57_CRS_UNSUPPORTED,
    E57_FILE_INVALID,
    E57_IMAGE_DROPPED,
    E57_POINT_DROPPED,
    E57_POINTS_INVALID,
    E57_VERTICAL_CRS_UNSUPPORTED,
    EXPRESS_ABSTRACT_INVALID,
    EXPRESS_ATTRIBUTE_COUNT_INVALID,
    EXPRESS_ENTITY_MISSING,
    EXPRESS_FILE_INVALID,
    EXPRESS_RULE_UNSUPPORTED,
    EXPRESS_SCHEMA_MIXED,
    EXPRESS_VALUE_INVALID,
    EXPRESS_VALUE_MISSING,
    EXTDM_CRS_UNSUPPORTED,
    EXTDM_CURVE_APPROXIMATED,
    EXTDM_DATUM_ASSUMED,
    EXTDM_RECORD_INVALID,
    EXTDM_RECORD_UNSUPPORTED,
    EXTDM_VERSION_UNSUPPORTED,
    FGD_CRS_UNSUPPORTED,
    FGD_ELEMENT_UNSUPPORTED,
    FGD_ENTRY_UNSUPPORTED,
    FGD_POINT_KIND_DROPPED,
    FGD_REFERENCE_UNSUPPORTED,
    FGD_VALUE_INVALID,
    GEO_GEOMETRY_UNSUPPORTED,
    GEO_PROJECTION_APPROXIMATED,
    GEO_ZONE_ASSUMED,
    GEOJSON_ATTRIBUTE_DROPPED,
    GEOJSON_CRS_DROPPED,
    GEOJSON_CRS_MISSING,
    GEOJSON_CRS_UNSUPPORTED,
    GEOJSON_DATUM_APPROXIMATED,
    GEOJSON_FILE_INVALID,
    GEOJSON_GEOMETRY_DROPPED,
    GEOJSON_GEOMETRY_INVALID,
    GEOJSON_PROPERTY_DROPPED,
    GEOJSON_SOLID_APPROXIMATED,
    GEOJSON_TYPE_UNSUPPORTED,
    GEOM3D_CURVE_APPROXIMATED,
    GEOM3D_EDGE_EQUIVALENT,
    GEOM3D_FACE_DROPPED,
    GEOM3D_GRID_APPROXIMATED,
    IDS_APPLICABILITY_EXISTS,
    IDS_APPLICABILITY_MISSING,
    IDS_APPLICABILITY_UNSUPPORTED,
    IDS_FACET_UNSUPPORTED,
    IDS_FILE_INVALID,
    IDS_REQUIREMENT_INVALID,
    IDS_REQUIREMENT_UNSUPPORTED,
    IDS_RESTRICTION_UNSUPPORTED,
    IDS_VERSION_MIXED,
    IFC_ALIGNMENT_SEGMENT_UNSUPPORTED,
    IFC_ATTRIBUTE_INVALID,
    IFC_CIVIL_GEOMETRY_DROPPED,
    IFC_CIVIL_UNIT_ASSUMED,
    IFC_CURVE_INVALID,
    IFC_CURVE_UNSUPPORTED,
    IFC_DUPLICATE_DROPPED,
    IFC_ENTITY_DROPPED,
    IFC_ENTRY_MISSING,
    IFC_ENTRY_UNSUPPORTED,
    IFC_EXTRUSION_INVALID,
    IFC_EXTRUSION_UNSUPPORTED,
    IFC_FILE_INVALID,
    IFC_GLOBAL_ID_MISSING,
    IFC_GRID_INVALID,
    IFC_GRID_UNSUPPORTED,
    IFC_HEIGHT_DATUM_UNSUPPORTED,
    IFC_MAP_CRS_MISSING,
    IFC_MAP_CRS_UNSUPPORTED,
    IFC_OWNER_HISTORY_MISSING,
    IFC_PARENT_EXISTS,
    IFC_PLACEMENT_INVALID,
    IFC_PLACEMENT_UNSUPPORTED,
    IFC_RECORD_INVALID,
    IFC_REFERENCE_MISSING,
    IFC_RELATION_TARGET_UNSUPPORTED,
    IFC_SCHEMA_UNSUPPORTED,
    IFC_SHAPE_INVALID,
    IFC_SHAPE_MISSING,
    IFC_SHAPE_UNSUPPORTED,
    IFC_STATION_MISSING,
    IFC_STYLE_INVALID,
    IFC_STYLE_UNSUPPORTED,
    IFC_TEXT_INVALID,
    IFC_TEXT_REPAIRED,
    IFC_UNIT_INVALID,
    IFC_UNIT_MISSING,
    IFC_VERSION_UNSUPPORTED,
    INTERNAL_PANIC_CAUGHT,
    JPEG_EXIF_INVALID,
    JPEG_FILE_INVALID,
    JPEG_SEGMENT_INVALID,
    JPEG_XMP_INVALID,
    JWW_BODY_INVALID,
    JWW_FILE_INVALID,
    JWW_HEADER_INVALID,
    JWW_LIFT_DROPPED,
    JWW_LIFT_INVALID,
    JWW_TRAILER_INVALID,
    L1_EDIT_INVALID,
    L1_EDIT_UNSUPPORTED,
    L1_RECORD_MISSING,
    L1_RECORD_STALE,
    LANDXML_CROSS_SECTION_CODE_ASSUMED,
    LANDXML_CROSS_SECTION_LINE_UNSUPPORTED,
    LANDXML_CRS_UNSUPPORTED,
    LANDXML_EDIT_INVALID,
    LANDXML_ELEMENT_UNSUPPORTED,
    LANDXML_FACE_DROPPED,
    LANDXML_HEIGHT_DATUM_UNSUPPORTED,
    LANDXML_VALUE_INVALID,
    LAS_ATTRIBUTE_DROPPED,
    LAS_COPC_INVALID,
    LAS_CRS_MISSING,
    LAS_CRS_UNSUPPORTED,
    LAS_FILE_INVALID,
    LAS_LAZ_INVALID,
    LAS_LAZ_UNSUPPORTED,
    LAS_POINT_FORMAT_UNSUPPORTED,
    LAS_POINTS_INVALID,
    LAS_VERTICAL_CRS_UNSUPPORTED,
    LAS_VLR_INVALID,
    PDF_ANNOTATION_DRAWN,
    PDF_ANNOTATION_UNSUPPORTED,
    PDF_CLIP_APPROXIMATED,
    PDF_CLIP_DROPPED,
    PDF_COLOR_APPROXIMATED,
    PDF_COLOR_DROPPED,
    PDF_CONTENT_INVALID,
    PDF_DASH_APPROXIMATED,
    PDF_DATE_APPROXIMATED,
    PDF_DATE_INVALID,
    PDF_DOCUMENT_INVALID,
    PDF_DOCUMENT_UNSUPPORTED,
    PDF_ENCRYPTION_UNSUPPORTED,
    PDF_FILE_INVALID,
    PDF_FILL_RULE_APPROXIMATED,
    PDF_FONT_NAME_DROPPED,
    PDF_FONT_ASSUMED,
    PDF_FONT_MISSING,
    PDF_FONT_UNSUPPORTED,
    PDF_GEOMETRY_DROPPED,
    PDF_GLYPH_POSITION_APPROXIMATED,
    PDF_GLYPH_DROPPED,
    PDF_IMAGE_MASK_APPROXIMATED,
    PDF_MEASURE_DISTANCE_EQUIVALENT,
    PDF_MEASURE_INVALID,
    PDF_MEASURE_UNSUPPORTED,
    PDF_MEMBERSHIP_DROPPED,
    PDF_NESTING_DROPPED,
    PDF_OBJECT_REPAIRED,
    PDF_OPTIONAL_CONTENT_APPROXIMATED,
    PDF_OPTIONAL_CONTENT_DROPPED,
    PDF_PAGE_TREE_DROPPED,
    PDF_PAGE_DROPPED,
    PDF_PATTERN_DROPPED,
    PDF_RECT_ORIENTATION_APPROXIMATED,
    PDF_SHADING_DROPPED,
    PDF_STROKE_APPROXIMATED,
    PDF_TEXT_DROPPED,
    PDF_TRANSFER_DROPPED,
    PDF_TRANSPARENCY_APPROXIMATED,
    PDF_TYPE3_APPROXIMATED,
    PDF_VERTICAL_ORIGIN_APPROXIMATED,
    PDF_VISIBILITY_EXPRESSION_APPROXIMATED,
    PDF_XOBJECT_MISSING,
    PLY_CRS_MISSING,
    PLY_ELEMENT_DROPPED,
    PLY_FILE_INVALID,
    PLY_PROPERTY_DROPPED,
    POINTCLOUD_ATTRIBUTE_DROPPED,
    POINTCLOUD_POSITION_APPROXIMATED,
    POINTCLOUD_WRITE_INVALID,
    PROFILE_BUILDING_AREA_UNSUPPORTED,
    PROFILE_BUILDING_DRAWING_UNSUPPORTED,
    PROFILE_CHARACTERS_INVALID,
    PROFILE_COLOR_INVALID,
    PROFILE_COLOR_UNSUPPORTED,
    PROFILE_DELIVERY_CHARACTERS_INVALID,
    PROFILE_DELIVERY_DOCTYPE_INVALID,
    PROFILE_DELIVERY_JLANDXML_INVALID,
    PROFILE_DELIVERY_LINK_INVALID,
    PROFILE_DELIVERY_NAME_INVALID,
    PROFILE_DELIVERY_PHOTO_DATE_INVALID,
    PROFILE_DELIVERY_PHOTO_DATE_UNSUPPORTED,
    PROFILE_DELIVERY_PHOTO_PIXELS_INVALID,
    PROFILE_DELIVERY_PHOTO_PIXELS_UNSUPPORTED,
    PROFILE_DELIVERY_REQUIRED_INVALID,
    PROFILE_DELIVERY_STANDARD_INVALID,
    PROFILE_DELIVERY_STANDARD_UNSUPPORTED,
    PROFILE_DELIVERY_UNREFERENCED_INVALID,
    PROFILE_EXTENDS_INVALID,
    PROFILE_EXTENDS_MISSING,
    PROFILE_FILE_NAME_INVALID,
    PROFILE_FILE_NAME_UNSUPPORTED,
    PROFILE_FORMAT_UNSUPPORTED,
    PROFILE_IFC_SCHEMA_INVALID,
    PROFILE_IFC_SCHEMA_UNSUPPORTED,
    PROFILE_LAYER_NAME_INVALID,
    PROFILE_LINE_TYPE_INVALID,
    PROFILE_LINE_TYPE_UNSUPPORTED,
    PROFILE_LINE_WIDTH_BY_SHEET_INVALID,
    PROFILE_LINE_WIDTH_BY_SHEET_UNSUPPORTED,
    PROFILE_LINE_WIDTH_INVALID,
    PROFILE_LINE_WIDTH_UNSUPPORTED,
    PROFILE_MODELS_ALIGNED_INVALID,
    PROFILE_MODELS_ALIGNED_UNSUPPORTED,
    PROFILE_ORIENTATION_INVALID,
    PROFILE_ORIENTATION_UNSUPPORTED,
    PROFILE_PROPERTY_PRESENT_INVALID,
    PROFILE_PROPERTY_PRESENT_UNSUPPORTED,
    PROFILE_REPRESENTATION_PRESENT_INVALID,
    PROFILE_REPRESENTATION_PRESENT_UNSUPPORTED,
    PROFILE_RULE_UNSUPPORTED,
    PROFILE_SCALE_INVALID,
    PROFILE_SCALE_UNSUPPORTED,
    PROFILE_SHEET_SIZE_INVALID,
    PROFILE_SHEET_SIZE_UNSUPPORTED,
    PROFILE_SURFACE_ELEVATION_INVALID,
    PROFILE_SURFACE_ELEVATION_UNSUPPORTED,
    PROFILE_TEXT_HEIGHT_INVALID,
    PROFILE_TEXT_HEIGHT_UNSUPPORTED,
    PROFILE_VOCABULARY_INVALID,
    RENDER_COLOR_ASSUMED,
    RENDER_IMAGE_DROPPED,
    RENDER_MARKER_DROPPED,
    RENDER_MEMORY_EXCEEDED,
    RENDER_OPTIONS_INVALID,
    RENDER_SCENE_INVALID,
    RENDER_SECTION_DROPPED,
    RENDER_TEXT_DROPPED,
    REVIEW_FILE_INVALID,
    REVIEW_FORMAT_UNSUPPORTED,
    REVIEW_ID_EXISTS,
    REVIEW_REFERENCE_MISSING,
    REVIEW_SCENE_GEOMETRY_INVALID,
    REVIEW_SCENE_OPTIONS_INVALID,
    REVIEW_SCENE_ORIGIN_INVALID,
    REVIEW_SCENE_PLACEMENT_DROPPED,
    REVIEW_SCENE_POINTS_DROPPED,
    REVIEW_SCENE_PROPERTY_DROPPED,
    REVIEW_SCENE_TEXT_FRAME_APPROXIMATED,
    REVIEW_TARGET_MISSING,
    REVIEW_TARGET_STALE,
    REVIEW_VERSION_UNSUPPORTED,
    SCENE_ARROWHEAD_DROPPED,
    SCENE_CALLOUT_VALUE_DROPPED,
    SCENE_CALLOUT_DROPPED,
    SCENE_CURVE_APPROXIMATED,
    SCENE_DIMENSION_APPROXIMATED,
    SCENE_DIMENSION_DROPPED,
    SCENE_FILL_DROPPED,
    SCENE_FIT_TOLERANCE_APPROXIMATED,
    SCENE_FONT_ASSUMED,
    SCENE_FONT_MISSING,
    SCENE_GLYPH_OUTLINE_INVALID,
    SCENE_GLYPH_MISSING,
    SCENE_GRADIENT_APPROXIMATED,
    SCENE_HATCH_PATTERN_APPROXIMATED,
    SCENE_HATCH_PATTERN_DROPPED,
    SCENE_LEADER_DROPPED,
    SCENE_LINE_TYPE_MARK_DROPPED,
    SCENE_LINE_TYPE_SHAPE_DROPPED,
    SCENE_SHX_OPCODE_UNSUPPORTED,
    SCENE_SPLINE_DEGREE_APPROXIMATED,
    SCENE_SPLINE_APPROXIMATED,
    SCENE_TABLE_APPROXIMATED,
    SCENE_TABLE_DROPPED,
    SCENE_TEXT_HEIGHT_ASSUMED,
    SCENE_TEXT_LAYOUT_UNSUPPORTED,
    SCENE_UNDERLAY_CLIP_DROPPED,
    SCENE_UNDERLAY_DROPPED,
    SCENE3D_COLOR_MISSING,
    SCENE3D_COORDINATE_APPROXIMATED,
    SCENE3D_EXPORT_ATTRIBUTE_DROPPED,
    SCENE3D_SHAPE_DROPPED,
    SCENE3D_STOREY_INVALID,
    SCENE3D_TOLERANCE_APPROXIMATED,
    SCENE3D_VALUE_INVALID,
    SIMA_CRS_MISSING,
    SIMA_CRS_UNSUPPORTED,
    SIMA_CURVE_APPROXIMATED,
    SIMA_FILE_INVALID,
    SIMA_GEOMETRY_DROPPED,
    SIMA_POINT_MISSING,
    SIMA_RECORD_UNSUPPORTED,
    SIMA_VALUE_INVALID,
    SIMA_WRITE_CRS_UNSUPPORTED,
    STBRIDGE_ELEMENT_UNSUPPORTED,
    STBRIDGE_FILE_INVALID,
    STBRIDGE_FILLET_DROPPED,
    STBRIDGE_PLACEMENT_DROPPED,
    STBRIDGE_REFERENCE_MISSING,
    STBRIDGE_SHAPE_DROPPED,
    STBRIDGE_VERSION_UNSUPPORTED,
    SXF_ARCHIVE_UNSUPPORTED,
    SXF_CODE_MISSING,
    SXF_FILE_INVALID,
    SXF_LIFT_DROPPED,
    SXF_LIFT_INVALID,
    SXF_MEMBER_ASSUMED,
    SXF_P21_INSTANCE_DROPPED,
    SXF_P21_LAYER_MEMBER_DROPPED,
    SXF_P21_REFERENCE_MISSING,
    SXF_P21_SHEET_DROPPED,
    SXF_P21_SHEET_MISSING,
    SXF_P21_UNSUPPORTED,
    SXF_RASTER_FRAME_MISSING,
    SXF_RECORD_INVALID,
    SXF_SAF_ELEMENT_UNSUPPORTED,
    SXF_SAF_FIGURE_DROPPED,
    SXF_SAF_FIGURE_MISSING,
    SXF_SAF_VALUE_INVALID,
    SXF_SCHEMA_UNSUPPORTED,
    SXF_SFIG_CYCLE_INVALID,
    SXF_SFIG_MISSING,
    SXF_TEXT_WIDTH_APPROXIMATED,
    TIFF_CELL_DROPPED,
    TIFF_COMPRESSION_UNSUPPORTED,
    TIFF_CRS_MISSING,
    TIFF_CRS_UNSUPPORTED,
    TIFF_FILE_INVALID,
    TIFF_FORMAT_UNSUPPORTED,
    TIFF_GRID_UNSUPPORTED,
    TIFF_NODATA_INVALID,
    TIFF_TAG_UNSUPPORTED,
    TILES3D_CRS_ASSUMED,
    TILES3D_CRS_MISSING,
    TILES3D_CRS_UNSUPPORTED,
    TILES3D_GEOID_MISSING,
    TILES3D_HEIGHT_DATUM_ASSUMED,
    TILES3D_HEIGHT_DATUM_MISSING,
    TILES3D_HEIGHT_DATUM_UNSUPPORTED,
    TILES3D_HEIGHT_APPROXIMATED,
    XLSX_CELL_INVALID,
    XLSX_FILE_INVALID,
    XLSX_PART_INVALID,
    XLSX_SHEET_UNSUPPORTED,
    XML_DOCUMENT_INVALID,
    XML_DTD_DROPPED,
    XML_EDIT_CHARACTER_INVALID,
    XML_EDIT_CHILDREN_UNSUPPORTED,
    XML_EDIT_ENCODING_FAILED,
    XML_EDIT_NAME_INVALID,
    XML_EDIT_NAMESPACE_MISSING,
    XML_EDIT_RANGE_INVALID,
    XML_EDIT_TARGET_MISSING,
    XML_ENCODING_UNSUPPORTED,
    XML_ENTITY_UNSUPPORTED,
    XML_NAMESPACE_MISSING,
    XML_WRITE_FAILED,
    XYZ_COLOR_APPROXIMATED,
    XYZ_COLUMN_DROPPED,
    XYZ_CRS_MISSING,
    XYZ_FILE_INVALID,
    XYZ_LINE_INVALID,
    ZIP_ARCHIVE_INVALID,
    ZIP_CRC_INVALID,
    ZIP_DATA_INVALID,
    ZIP_DUPLICATE_DROPPED,
    ZIP_ENCRYPTION_UNSUPPORTED,
    ZIP_ENTRY_INVALID,
    ZIP_METHOD_UNSUPPORTED,
    ZIP_PATH_UNSAFE,
    ZIP_RANGE_UNSAFE,
    ZIP_SPLIT_UNSUPPORTED,
];
