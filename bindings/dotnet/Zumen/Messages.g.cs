// 生成したファイル。手で直さない。
// 元は schema/messages.json で、`cargo xtask codegen` で作り直す。
//
// API のメッセージの型（決定 0012・0196）。スキーマの定義ごとに 1 つの型がある。
// 列挙は、知らない値も受け取れるように string で持ち、値を定数で出す（決定 0015）。
// 形が値で決まるもの（共用体）は JsonAny（JsonElement）で持ち、
// タグの値から型を引いて読み直す。

#nullable enable

using System.Collections.Generic;
using System.Text.Json.Serialization;
using JsonAny = System.Text.Json.JsonElement;

namespace Zumen.Messages
{

    /// <summary>
    /// 要求。op の値で形が決まる
    /// </summary>
    public static class Request
    {
        /// <summary>タグのフィールドの名前</summary>
        public const string Tag = "op";

        /// <summary>タグの値と、その形の型</summary>
        public static readonly IReadOnlyDictionary<string, global::System.Type> Variants = new Dictionary<string, global::System.Type>
        {
            ["capabilities"] = typeof(CapabilitiesRequest),
            ["open"] = typeof(OpenRequest),
            ["close"] = typeof(CloseRequest),
            ["describe"] = typeof(DescribeRequest),
            ["drawing"] = typeof(DrawingRequest),
            ["entities"] = typeof(EntitiesRequest),
            ["calibrations"] = typeof(CalibrationsRequest),
            ["measure_distance"] = typeof(MeasureDistanceRequest),
            ["measure"] = typeof(MeasureRequest),
            ["intersect"] = typeof(IntersectRequest),
            ["regions"] = typeof(RegionsRequest),
            ["construct"] = typeof(ConstructRequest),
            ["apply"] = typeof(ApplyRequest),
            ["create"] = typeof(CreateRequest),
            ["convert"] = typeof(ConvertRequest),
            ["convert_estimate"] = typeof(ConvertEstimateRequest),
            ["tables"] = typeof(TablesRequest),
            ["scene"] = typeof(SceneRequest),
            ["scene3d"] = typeof(Scene3dRequest),
            ["check"] = typeof(CheckRequest),
            ["validate"] = typeof(ValidateRequest),
            ["review_carry"] = typeof(ReviewCarryRequest),
            ["review_adopt"] = typeof(ReviewAdoptRequest),
            ["review_scene"] = typeof(ReviewSceneRequest),
            ["building"] = typeof(BuildingRequest),
            ["building_elements"] = typeof(BuildingElementsRequest),
            ["building_drawing"] = typeof(BuildingDrawingRequest),
            ["ids_check"] = typeof(IdsCheckRequest),
            ["review_adopt_ids"] = typeof(ReviewAdoptIdsRequest),
            ["bcf_read"] = typeof(BcfReadRequest),
            ["bcf_write"] = typeof(BcfWriteRequest),
            ["civil"] = typeof(CivilRequest),
            ["pointcloud"] = typeof(PointcloudRequest),
            ["deviation"] = typeof(DeviationRequest),
            ["civil_apply"] = typeof(CivilApplyRequest),
            ["civil_drawing"] = typeof(CivilDrawingRequest),
            ["geo"] = typeof(GeoRequest),
            ["delivery_check"] = typeof(DeliveryCheckRequest),
            ["delivery_apply"] = typeof(DeliveryApplyRequest),
            ["photo"] = typeof(PhotoRequest),
            ["boring"] = typeof(BoringRequest),
            ["building_apply"] = typeof(BuildingApplyRequest),
            ["lift"] = typeof(LiftRequest),
            ["render"] = typeof(RenderRequest),
            ["raster"] = typeof(RasterRequest),
            ["georeference"] = typeof(GeoreferenceRequest),
            ["scene3d_export"] = typeof(Scene3dExportRequest),
            ["drawing_diff"] = typeof(DrawingDiffRequest),
            ["extract_tables"] = typeof(ExtractTablesRequest),
            ["tiles3d_export"] = typeof(Tiles3dExportRequest),
            ["l1_records"] = typeof(L1RecordsRequest),
            ["l1_record"] = typeof(L1RecordRequest),
            ["l1_apply"] = typeof(L1ApplyRequest),
            ["apply_deferred"] = typeof(ApplyDeferredRequest),
            ["save_deferred"] = typeof(SaveDeferredRequest),
        };
    }

    /// <summary>
    /// どの op の要求にも置けるフィールド
    /// </summary>
    public sealed record RequestCommon
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }
    }

    /// <summary>
    /// 予算の単位ごとの上限（決定 0010）
    /// </summary>
    public sealed record Budget
    {
        /// <summary>
        /// 受け取ったバイト数
        /// </summary>
        [JsonPropertyName("input_bytes")]
        public JsonAny? InputBytes { get; init; }

        /// <summary>
        /// 展開・復号で作ったバイト数。入れ子の分も足す
        /// </summary>
        [JsonPropertyName("decoded_bytes")]
        public JsonAny? DecodedBytes { get; init; }

        /// <summary>
        /// 図面モデル（L2）が保持する要素・表・拡張の論理バイト数。マイナーバージョン 113 から
        /// </summary>
        [JsonPropertyName("model_bytes")]
        public JsonAny? ModelBytes { get; init; }

        /// <summary>
        /// L0・L1 で読んだレコードの数
        /// </summary>
        [JsonPropertyName("records")]
        public JsonAny? Records { get; init; }

        /// <summary>
        /// L2・L3 で作った要素の数
        /// </summary>
        [JsonPropertyName("elements")]
        public JsonAny? Elements { get; init; }

        /// <summary>
        /// 入れ子と再帰の深さ
        /// </summary>
        [JsonPropertyName("depth")]
        public JsonAny? Depth { get; init; }

        /// <summary>
        /// 幾何の分割で作った点・線・面の数
        /// </summary>
        [JsonPropertyName("segments")]
        public JsonAny? Segments { get; init; }

        /// <summary>
        /// ほかの単位に入らない繰り返しの回数
        /// </summary>
        [JsonPropertyName("work")]
        public JsonAny? Work { get; init; }
    }

    /// <summary>
    /// 1 つの単位の上限。上限をなくすときは unlimited と書く
    /// - 整数: この量までは使える
    /// - "unlimited": 上限なし
    /// </summary>
    public static class Limit
    {
        /// <summary>
        /// 上限なし
        /// </summary>
        public const string Unlimited = "unlimited";
    }

    /// <summary>
    /// コアのバージョンと、使える op・形式を尋ねる
    /// </summary>
    public sealed record CapabilitiesRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "capabilities";
    }

    /// <summary>
    /// コアのバージョンと、使える op・形式（決定 0015）
    /// </summary>
    public sealed record CapabilitiesResult
    {
        /// <summary>
        /// パッケージのバージョン（semver）
        /// </summary>
        [JsonPropertyName("package")]
        public string Package { get; init; } = default!;

        /// <summary>
        /// ABI のメジャーバージョン。zm_abi_version と同じ
        /// </summary>
        [JsonPropertyName("abi")]
        public ulong Abi { get; init; }

        /// <summary>
        /// メッセージのスキーマのバージョン
        /// </summary>
        [JsonPropertyName("schema")]
        public SchemaVersion Schema { get; init; } = default!;

        /// <summary>
        /// このコア（wasm ではこのモジュール）で使える op の名前
        /// </summary>
        [JsonPropertyName("ops")]
        public IReadOnlyList<string> Ops { get; init; } = default!;

        /// <summary>
        /// 読み書きできる形式
        /// </summary>
        [JsonPropertyName("formats")]
        public IReadOnlyList<Format> Formats { get; init; } = default!;
    }

    /// <summary>
    /// メッセージのスキーマのバージョン。メジャーバージョンは要求と応答の v、マイナーバージョンは op・フィールド・列挙の値を足すたびに上げる
    /// </summary>
    public sealed record SchemaVersion
    {
        /// <summary>
        /// メジャーバージョン
        /// </summary>
        [JsonPropertyName("major")]
        public ulong Major { get; init; }

        /// <summary>
        /// マイナーバージョン
        /// </summary>
        [JsonPropertyName("minor")]
        public ulong Minor { get; init; }
    }

    /// <summary>
    /// 読み書きできる形式
    /// </summary>
    public sealed record Format
    {
        /// <summary>
        /// 形式の名前（dxf・sfc など）
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 形式の系統（autocad・sxf など、決定 0008）
        /// </summary>
        [JsonPropertyName("family")]
        public string Family { get; init; } = default!;

        /// <summary>
        /// 読めるか
        /// </summary>
        [JsonPropertyName("read")]
        public bool Read { get; init; }

        /// <summary>
        /// 書けるか
        /// </summary>
        [JsonPropertyName("write")]
        public bool Write { get; init; }

        /// <summary>
        /// create で空の文書を作れるか。マイナーバージョン 83 から
        /// </summary>
        [JsonPropertyName("create")]
        public bool Create { get; init; }

        /// <summary>
        /// この形式の ID の規則のバージョン（決定 0015）
        /// </summary>
        [JsonPropertyName("id_rules")]
        public ulong IdRules { get; init; }
    }

    /// <summary>
    /// 入力を読んで、文書を作る。形式は入力から判定する
    /// </summary>
    public sealed record OpenRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "open";

        /// <summary>
        /// 読む入力の名前。zm_push で渡したもの
        /// </summary>
        [JsonPropertyName("input")]
        public string Input { get; init; } = default!;

        /// <summary>
        /// 作る文書の名前。書かなければ入力の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string? Doc { get; init; }

        /// <summary>
        /// 入力の全体の大きさ（バイト）。渡した入力より大きければ、入力を全体の初めの部分とみなし、足りない範囲を needs で求める。範囲で読める形式（LAS・LAZ）だけが使う（決定 0232）。マイナーバージョン 48 から
        /// </summary>
        [JsonPropertyName("size")]
        public ulong? Size { get; init; }

        /// <summary>
        /// 見分けるマーカーのない形式（xyz・extdm・geojson）を名指して読む。書かなければ、入力から判定する（決定 0232）。マイナーバージョン 49 から。extdm はマイナーバージョン 62 から。geojson はマイナーバージョン 71 から
        /// </summary>
        [JsonPropertyName("format")]
        public string? Format { get; init; }

        /// <summary>
        /// TIFF の先頭ページの地理参照に使うワールドファイル。明示すると埋め込みの変換より優先する
        /// </summary>
        [JsonPropertyName("world_file")]
        public WorldFileInput? WorldFile { get; init; }

        /// <summary>
        /// SXF の属性ファイル（SAF）を入れた入力の名前。zm_push で渡したもの。属性ファイル用の属性付加機構（$$ATRF$$）の要素に、属性を sxf.saf の拡張で結ぶ（決定 0249）。書かなければ、P2Z・SFZ の中の、図面と同じ名前の SAF を使う。SXF でない入力には使えない。マイナーバージョン 63 から
        /// </summary>
        [JsonPropertyName("saf")]
        public string? Saf { get; init; }

        /// <summary>
        /// IFC-SPF・ifcZIP の 8 ビットのエスケープを読む文字コード。省略時は auto。文書の building_apply 後も指定を保つ。IFC 以外の入力には使えない。マイナーバージョン 76 から
        /// </summary>
        [JsonPropertyName("ifc_text_encoding")]
        public string? IfcTextEncoding { get; init; }

        /// <summary>
        /// COPC を、この条件に掛かる八分木の節の範囲だけで読む。足りない範囲は needs で求める。作った文書は読んだ節の点だけを持ち、pointcloud・scene3d はその点を扱う。条件を変えるときは開き直す。書かなければ全体を読む。COPC でない入力には使えない（#899、決定 0232）。マイナーバージョン 104 から
        /// </summary>
        [JsonPropertyName("pointcloud")]
        public OpenPointcloud? Pointcloud { get; init; }
    }

    /// <summary>
    /// zm_push した TFW と任意の水平座標参照系
    /// </summary>
    public sealed record WorldFileInput
    {
        /// <summary>
        /// 6 行のワールドファイルを渡した入力の名前
        /// </summary>
        [JsonPropertyName("input")]
        public string Input { get; init; } = default!;

        /// <summary>
        /// 水平座標参照系の EPSG コード。省略時は元の GeoTIFF タグの値を保つ
        /// </summary>
        [JsonPropertyName("crs")]
        public uint? Crs { get; init; }
    }

    /// <summary>
    /// COPC の八分木の節を選ぶ条件。pointcloud の op の同じ名前のフィールドと同じ規則で節を選ぶ
    /// </summary>
    public sealed record OpenPointcloud
    {
        /// <summary>
        /// 節を選ぶ範囲。書かなければ全体
        /// </summary>
        [JsonPropertyName("region")]
        public PointcloudBox? Region { get; init; }

        /// <summary>
        /// 許容差（点の間隔、メートル）。これより細かい段の節を読まない。書かなければすべての段
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }

        /// <summary>
        /// 点の数の上限。節を浅い段から順に数え、範囲にすべて入る節の点の数の和が上限に届いたら、それより後の節を読まない。範囲に一部だけ掛かる節は数えない。書かなければ上限なし
        /// </summary>
        [JsonPropertyName("limit")]
        public ulong? Limit { get; init; }
    }

    /// <summary>
    /// IFC の文字列の読み方。auto はファイル内に CP932 の手がかりがあれば読み替える。iso_8859_1 は従来の ISO 8859-1 と Unicode、shift_jis は手がかりなしでも CP932 として読める文字列を読み替える。どの指定も元のバイト列を保つ
    /// </summary>
    public static class IfcTextEncoding
    {
        /// <summary>auto</summary>
        public const string Auto = "auto";
        /// <summary>iso_8859_1</summary>
        public const string Iso88591 = "iso_8859_1";
        /// <summary>shift_jis</summary>
        public const string ShiftJis = "shift_jis";
    }

    /// <summary>
    /// 作った文書
    /// </summary>
    public sealed record OpenResult
    {
        /// <summary>
        /// 文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 判定した形式の名前
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 読むのに足りない範囲。あれば文書はまだ作らない。範囲をその名前で zm_push してから、同じ要求をもう一度呼ぶ（決定 0232）。マイナーバージョン 48 から
        /// </summary>
        [JsonPropertyName("needs")]
        public IReadOnlyList<InputRange>? Needs { get; init; }

        /// <summary>
        /// 読み終えたので、close の inputs で捨ててよい範囲の入力。マイナーバージョン 48 から
        /// </summary>
        [JsonPropertyName("done")]
        public IReadOnlyList<InputRange>? Done { get; init; }

        /// <summary>
        /// SXF を ZIP に入れたアーカイブ（P2Z・SFZ）なら、SXF の項目のほかの項目（属性ファイル・画像など）のアーカイブの中の名前。アーカイブの順。apply は、SXF の項目だけを置き換え、ほかの項目を写したアーカイブを書く（#385）。マイナーバージョン 54 から
        /// </summary>
        [JsonPropertyName("entries")]
        public IReadOnlyList<string>? Entries { get; init; }

        /// <summary>
        /// open の pointcloud の上限のために、読まなかった節がある。COPC を条件で読んだときだけ書く（#899）。マイナーバージョン 104 から
        /// </summary>
        [JsonPropertyName("truncated")]
        public bool? Truncated { get; init; }
    }

    /// <summary>
    /// 入力の範囲と、その範囲を渡す入力の名前
    /// </summary>
    public sealed record InputRange
    {
        /// <summary>
        /// 範囲を渡す入力の名前。&lt;入力の名前&gt;#&lt;start&gt;-&lt;end&gt;
        /// </summary>
        [JsonPropertyName("input")]
        public string Input { get; init; } = default!;

        /// <summary>
        /// 範囲の初め（バイト）
        /// </summary>
        [JsonPropertyName("start")]
        public ulong Start { get; init; }

        /// <summary>
        /// 範囲の終わり（バイト、含まない）
        /// </summary>
        [JsonPropertyName("end")]
        public ulong End { get; init; }
    }

    /// <summary>
    /// 文書と入力を捨てる。名指ししたものが 1 つでもなければ、何も捨てない
    /// </summary>
    public sealed record CloseRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "close";

        /// <summary>
        /// 捨てる文書の名前
        /// </summary>
        [JsonPropertyName("docs")]
        public IReadOnlyList<string>? Docs { get; init; }

        /// <summary>
        /// 捨てる入力の名前
        /// </summary>
        [JsonPropertyName("inputs")]
        public IReadOnlyList<string>? Inputs { get; init; }
    }

    /// <summary>
    /// 捨てたこと。中身はない
    /// </summary>
    public sealed record CloseResult
    {
    }

    /// <summary>
    /// 診断の文を、カタログから組み立てる（決定 0009）
    /// </summary>
    public sealed record DescribeRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "describe";

        /// <summary>
        /// カタログの入力の名前。zm_push で渡したもの。書かなければ、code と値をそのまま文にする
        /// </summary>
        [JsonPropertyName("catalog")]
        public string? Catalog { get; init; }

        /// <summary>
        /// 文にする診断。応答で受け取ったもの
        /// </summary>
        [JsonPropertyName("diagnostics")]
        public IReadOnlyList<Diagnostic> Diagnostics { get; init; } = default!;
    }

    /// <summary>
    /// 診断の文
    /// </summary>
    public sealed record DescribeResult
    {
        /// <summary>
        /// 診断ごとの文。要求の diagnostics と同じ順。カタログにない code は、code と値をそのまま書く
        /// </summary>
        [JsonPropertyName("texts")]
        public IReadOnlyList<string> Texts { get; init; } = default!;
    }

    /// <summary>
    /// 開いた文書を図面モデル（L2、決定 0022）に変換し、その要約を返す。ネイティブと wasm の出力の一致を、適合テストで比べるためにも使う（決定 0007）
    /// </summary>
    public sealed record DrawingRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "drawing";

        /// <summary>
        /// 文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;
    }

    /// <summary>
    /// 図面モデルの要約。移さなかった図形と値は、診断で返す
    /// </summary>
    public sealed record DrawingResult
    {
        /// <summary>
        /// 文書のハッシュ。open に渡したバイト列から作る。変更の一覧の前提条件に使う（v2: と 32 桁の 16 進、決定 0156）
        /// </summary>
        [JsonPropertyName("hash")]
        public string? Hash { get; init; }

        /// <summary>
        /// 実寸の空間。モデルの順
        /// </summary>
        [JsonPropertyName("spaces")]
        public IReadOnlyList<SpaceSummary> Spaces { get; init; } = default!;

        /// <summary>
        /// 用紙。モデルの順
        /// </summary>
        [JsonPropertyName("sheets")]
        public IReadOnlyList<SheetSummary> Sheets { get; init; } = default!;

        /// <summary>
        /// 文書の点の表し方（marker を持たない点の見え方、決定 0160）。point_style の変更で変える。文書が持たなければ（JWW・SXF）持たない。マイナーバージョン 39 から
        /// </summary>
        [JsonPropertyName("point_style")]
        public PointStyleSummary? PointStyle { get; init; }

        /// <summary>
        /// 図面の実寸の空間から地図の座標系への相似の変換。DXF・DWG の GEODATA から読めたときだけ持つ。マイナーバージョン 112 から
        /// </summary>
        [JsonPropertyName("georeference")]
        public Georeference? Georeference { get; init; }
    }

    /// <summary>
    /// 図面の実寸から地図の東・北・高さ（m）への相似の変換。東は scale * (x_axis_abscissa * x - x_axis_ordinate * y) + eastings、北は scale * (x_axis_ordinate * x + x_axis_abscissa * y) + northings、高さは scale * z + orthogonal_height
    /// </summary>
    public sealed record MapConversion
    {
        /// <summary>
        /// 東への移動（m）
        /// </summary>
        [JsonPropertyName("eastings")]
        public double Eastings { get; init; }

        /// <summary>
        /// 北への移動（m）
        /// </summary>
        [JsonPropertyName("northings")]
        public double Northings { get; init; }

        /// <summary>
        /// 高さへの移動（m）
        /// </summary>
        [JsonPropertyName("orthogonal_height")]
        public double OrthogonalHeight { get; init; }

        /// <summary>
        /// 図面の X 軸の東方向の単位ベクトル成分
        /// </summary>
        [JsonPropertyName("x_axis_abscissa")]
        public double XAxisAbscissa { get; init; }

        /// <summary>
        /// 図面の X 軸の北方向の単位ベクトル成分
        /// </summary>
        [JsonPropertyName("x_axis_ordinate")]
        public double XAxisOrdinate { get; init; }

        /// <summary>
        /// 図面の 1 単位あたりの地図のメートル数
        /// </summary>
        [JsonPropertyName("scale")]
        public double Scale { get; init; }
    }

    /// <summary>
    /// 地図の座標系と、図面の実寸から地図への相似の変換
    /// </summary>
    public sealed record Georeference
    {
        /// <summary>
        /// 地図の座標系の EPSG のコード
        /// </summary>
        [JsonPropertyName("crs")]
        public ulong Crs { get; init; }

        /// <summary>
        /// 図面の実寸から地図への相似の変換
        /// </summary>
        [JsonPropertyName("conversion")]
        public MapConversion Conversion { get; init; } = default!;
    }

    /// <summary>
    /// 地図の投影座標（m）。東（easting）と北（northing）を名前で分ける
    /// </summary>
    public sealed record MapPoint2
    {
        /// <summary>
        /// 東方向の座標（m。平面直角座標系の Y）
        /// </summary>
        [JsonPropertyName("easting")]
        public double Easting { get; init; }

        /// <summary>
        /// 北方向の座標（m。平面直角座標系の X）
        /// </summary>
        [JsonPropertyName("northing")]
        public double Northing { get; init; }
    }

    /// <summary>
    /// 図面の実寸の点と、対応する地図の投影座標の組
    /// </summary>
    public sealed record GeoreferenceControlPoint
    {
        /// <summary>
        /// 図面の実寸の点
        /// </summary>
        [JsonPropertyName("drawing")]
        public Point2 Drawing { get; init; } = default!;

        /// <summary>
        /// 対応する地図の投影座標（m）
        /// </summary>
        [JsonPropertyName("map")]
        public MapPoint2 Map { get; init; } = default!;
    }

    /// <summary>
    /// 開いた図面の GEODATA、または対応点と地図の平面直角座標系から、図面の実寸から地図への相似の変換を求め、必要なら図面の点を地図の座標へ写す。マイナーバージョン 112 から
    /// </summary>
    public sealed record GeoreferenceRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "georeference";

        /// <summary>
        /// 開いた図面の文書の名前。GEODATA から変換を読むときに渡し、crs・control_points と一緒には渡せない
        /// </summary>
        [JsonPropertyName("doc")]
        public string? Doc { get; init; }

        /// <summary>
        /// doc に期待する元の文書のハッシュ。doc と一緒にだけ渡せる
        /// </summary>
        [JsonPropertyName("expected_hash")]
        public string? ExpectedHash { get; init; }

        /// <summary>
        /// 対応点の地図の平面直角座標系の EPSG のコード（6669〜6687・2443〜2461・30161〜30179）。control_points と一緒に渡す
        /// </summary>
        [JsonPropertyName("crs")]
        public ulong? Crs { get; init; }

        /// <summary>
        /// 図面の実寸の点と地図の投影座標の組（2 組以上）。最小二乗で相似の変換を求める
        /// </summary>
        [JsonPropertyName("control_points")]
        public IReadOnlyList<GeoreferenceControlPoint>? ControlPoints { get; init; }

        /// <summary>
        /// 求めた変換で地図へ写す図面の実寸の点
        /// </summary>
        [JsonPropertyName("points")]
        public IReadOnlyList<Point2>? Points { get; init; }
    }

    /// <summary>
    /// 図面の実寸から地図への相似の変換と、対応点の残差・写した地図の点
    /// </summary>
    public sealed record GeoreferenceResult
    {
        /// <summary>
        /// doc を渡したときの元の文書のハッシュ
        /// </summary>
        [JsonPropertyName("hash")]
        public string? Hash { get; init; }

        /// <summary>
        /// 地図の座標系と、図面の実寸から地図への相似の変換。doc の GEODATA から作れなかったときは持たない
        /// </summary>
        [JsonPropertyName("georeference")]
        public Georeference? Georeference { get; init; }

        /// <summary>
        /// control_points の組ごとの残差（渡した地図の点から、変換で写した図面の点を引いた投影座標。m）。渡した組の順
        /// </summary>
        [JsonPropertyName("residuals")]
        public IReadOnlyList<MapPoint2>? Residuals { get; init; }

        /// <summary>
        /// points を変換で地図へ写した投影座標（m）。変換が作れなかったときは持たない
        /// </summary>
        [JsonPropertyName("mapped")]
        public IReadOnlyList<MapPoint2>? Mapped { get; init; }
    }

    /// <summary>
    /// 2 次元の座標
    /// </summary>
    public sealed record Point2
    {
        /// <summary>
        /// X 座標
        /// </summary>
        [JsonPropertyName("x")]
        public double X { get; init; }

        /// <summary>
        /// Y 座標
        /// </summary>
        [JsonPropertyName("y")]
        public double Y { get; init; }
    }

    /// <summary>
    /// 原点と相対座標を分けた点。両成分の正確な和を位置とし、先に足して丸めない。座標の単位は使う所に従う（measure_distance では用紙の mm、measure では from の空間か用紙の単位）
    /// </summary>
    public sealed record SplitPoint2
    {
        /// <summary>
        /// 用紙の原点
        /// </summary>
        [JsonPropertyName("origin")]
        public Point2 Origin { get; init; } = default!;

        /// <summary>
        /// 原点からの相対座標
        /// </summary>
        [JsonPropertyName("offset")]
        public Point2 Offset { get; init; } = default!;
    }

    /// <summary>
    /// 用紙の閉じた矩形で使う距離の校正。重なる領域は ID で明示的に選ぶ。マイナーバージョン 68 から
    /// </summary>
    public sealed record CalibrationItem
    {
        /// <summary>
        /// 文書内で重複しない校正の ID
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 元の校正の名前。翻訳しない。なければ持たない
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 校正を使える公開用紙の ID。drawing が返すもの
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 用紙の mm の閉じた矩形。[X の最小, Y の最小, X の最大, Y の最大] の 4 値で、幅と高さは正
        /// </summary>
        [JsonPropertyName("bounds")]
        public IReadOnlyList<double> Bounds { get; init; } = default!;

        /// <summary>
        /// 用紙の mm の変位から校正単位の変位へ写す行優先の 2×2 行列。[a, b, c, d] の 4 値で、[dx, dy] を [a*dx+b*dy, c*dx+d*dy] に写す
        /// </summary>
        [JsonPropertyName("matrix")]
        public IReadOnlyList<double> Matrix { get; init; } = default!;

        /// <summary>
        /// 校正後の長さの単位。ラベルだけから推定しない
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// 元の単位ラベル。未知の単位でも原文を保つ
        /// </summary>
        [JsonPropertyName("unit_label")]
        public string UnitLabel { get; init; } = default!;

        /// <summary>
        /// 元の形式のレコード
        /// </summary>
        [JsonPropertyName("source")]
        public Source? Source { get; init; }
    }

    /// <summary>
    /// 開いた文書を図面モデルに変換し、用紙の距離の校正をモデルの順に返す。マイナーバージョン 68 から
    /// </summary>
    public sealed record CalibrationsRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "calibrations";

        /// <summary>
        /// 文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 公開用紙の ID。drawing が返すもの。書けばその用紙の校正だけを返し、書かなければすべての校正を返す
        /// </summary>
        [JsonPropertyName("from")]
        public string? From { get; init; }

        /// <summary>
        /// 返す最初の校正の位置。from で絞った後の位置で、前の応答の next_offset を渡す。書かなければ 0
        /// </summary>
        [JsonPropertyName("offset")]
        public ulong? Offset { get; init; }

        /// <summary>
        /// 返す校正の数の上限。書かなければ 1000
        /// </summary>
        [JsonPropertyName("limit")]
        public uint? Limit { get; init; }

        /// <summary>
        /// 期待する元の文書のハッシュ。open に渡したバイト列のハッシュと照合する。図面モデルへ変換した ZMDR 自身のハッシュではない
        /// </summary>
        [JsonPropertyName("expected_hash")]
        public string? ExpectedHash { get; init; }
    }

    /// <summary>
    /// 距離の校正の一覧の一部
    /// </summary>
    public sealed record CalibrationsResult
    {
        /// <summary>
        /// 元の文書のハッシュ。ZMDR から開いたときは、埋め込まれた元の文書のハッシュ（Source.hash）
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// from で絞った一覧の offset から limit 個までの校正
        /// </summary>
        [JsonPropertyName("items")]
        public IReadOnlyList<CalibrationItem> Items { get; init; } = default!;

        /// <summary>
        /// from で絞った後の校正の総数
        /// </summary>
        [JsonPropertyName("total")]
        public ulong Total { get; init; }

        /// <summary>
        /// 続きの最初の校正の位置。続きがなければ持たない
        /// </summary>
        [JsonPropertyName("next_offset")]
        public ulong? NextOffset { get; init; }
    }

    /// <summary>
    /// 用紙と校正を明示的に選び、始点と終点の校正後の距離を求める。両点は校正の閉領域内にある必要がある。マイナーバージョン 68 から
    /// </summary>
    public sealed record MeasureDistanceRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "measure_distance";

        /// <summary>
        /// 文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 公開用紙の ID。drawing が返すもので、選んだ校正と同じ用紙
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 使う校正の ID。calibrations が返すもの
        /// </summary>
        [JsonPropertyName("calibration")]
        public string Calibration { get; init; } = default!;

        /// <summary>
        /// 始点。原点と相対座標を分けた用紙の mm の点
        /// </summary>
        [JsonPropertyName("start")]
        public SplitPoint2 Start { get; init; } = default!;

        /// <summary>
        /// 終点。原点と相対座標を分けた用紙の mm の点
        /// </summary>
        [JsonPropertyName("end")]
        public SplitPoint2 End { get; init; } = default!;

        /// <summary>
        /// 期待する元の文書のハッシュ。open に渡したバイト列のハッシュと照合する。図面モデルへ変換した ZMDR 自身のハッシュではない
        /// </summary>
        [JsonPropertyName("expected_hash")]
        public string? ExpectedHash { get; init; }
    }

    /// <summary>
    /// 選んだ用紙と校正による距離
    /// </summary>
    public sealed record MeasureDistanceResult
    {
        /// <summary>
        /// 元の文書のハッシュ。ZMDR から開いたときは、埋め込まれた元の文書のハッシュ（Source.hash）
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 計測した公開用紙の ID
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 使った校正の ID
        /// </summary>
        [JsonPropertyName("calibration")]
        public string Calibration { get; init; } = default!;

        /// <summary>
        /// 校正後の距離。unit と unit_label が示す単位
        /// </summary>
        [JsonPropertyName("distance")]
        public double Distance { get; init; }

        /// <summary>
        /// 校正後の長さの単位
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// 元の単位ラベル。未知の単位でも原文を保つ
        /// </summary>
        [JsonPropertyName("unit_label")]
        public string UnitLabel { get; init; } = default!;
    }

    /// <summary>
    /// モデル空間の要素の長さ・周長・面積、2 要素または点の間の最短距離を測る。線幅と表示用の変換は含めない
    /// </summary>
    public sealed record MeasureRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "measure";

        /// <summary>
        /// 開いた文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 実寸の空間の公開 ID。記号定義の空間は対象外。マイナーバージョン 102 から、distance で両方の対象が点なら公開用紙の ID も使え、校正しない用紙の座標の距離を返す
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 求める値
        /// </summary>
        [JsonPropertyName("quantity")]
        public string Quantity { get; init; } = default!;

        /// <summary>
        /// 計測する要素または点
        /// </summary>
        [JsonPropertyName("first")]
        public JsonAny First { get; init; }

        /// <summary>
        /// 最短距離のもう一方の要素または点。distance のときだけ必須
        /// </summary>
        [JsonPropertyName("second")]
        public JsonAny? Second { get; init; }

        /// <summary>
        /// 近似する曲線の分割で目標にする弦の誤差。空間の長さの単位で正の値。既定は 0.001。計測した長さ・面積・距離の誤差上限ではない
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }

        /// <summary>
        /// 期待する元の文書のハッシュ。open の元のバイト列のハッシュと照合する
        /// </summary>
        [JsonPropertyName("expected_hash")]
        public string? ExpectedHash { get; init; }
    }

    /// <summary>
    /// 長さ、閉じた経路の周長、向き付き線積分の絶対値の面積、境界間の最短距離。面積は自己交差を塗り規則で統合しない
    /// </summary>
    public static class MeasureQuantity
    {
        /// <summary>length</summary>
        public const string Length = "length";
        /// <summary>perimeter</summary>
        public const string Perimeter = "perimeter";
        /// <summary>area</summary>
        public const string Area = "area";
        /// <summary>distance</summary>
        public const string Distance = "distance";
    }

    /// <summary>
    /// 同じモデル空間内の要素または座標
    /// </summary>
    public static class MeasureTarget
    {
        /// <summary>タグのフィールドの名前</summary>
        public const string Tag = "kind";

        /// <summary>タグの値と、その形の型</summary>
        public static readonly IReadOnlyDictionary<string, global::System.Type> Variants = new Dictionary<string, global::System.Type>
        {
            ["element"] = typeof(MeasureElement),
            ["point"] = typeof(MeasurePoint),
            ["split_point"] = typeof(MeasureSplitPoint),
        };
    }

    /// <summary>
    /// 計測する要素。元の公開 ID を使う
    /// </summary>
    public sealed record MeasureElement
    {
        /// <summary>
        /// 対象の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "element";

        /// <summary>
        /// 同じ空間の entities が返した要素の ID
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;
    }

    /// <summary>
    /// 距離の計測で使う空間の座標
    /// </summary>
    public sealed record MeasurePoint
    {
        /// <summary>
        /// 対象の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "point";

        /// <summary>
        /// 空間の長さの単位の点
        /// </summary>
        [JsonPropertyName("position")]
        public Point2 Position { get; init; } = default!;
    }

    /// <summary>
    /// 距離の計測で使う、原点と相対座標を分けた座標。distance で、もう一方も点のときだけ使える。マイナーバージョン 102 から
    /// </summary>
    public sealed record MeasureSplitPoint
    {
        /// <summary>
        /// 対象の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "split_point";

        /// <summary>
        /// 原点と相対座標を分けた点。成分ごとの差を正確に求めてから一度だけ丸める
        /// </summary>
        [JsonPropertyName("position")]
        public SplitPoint2 Position { get; init; } = default!;
    }

    /// <summary>
    /// 要素から求めた計測値。近似値かどうか、単位と出所の空間を明示する
    /// </summary>
    public sealed record MeasureResult
    {
        /// <summary>
        /// 元の文書のハッシュ
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 計測した実寸の空間の公開 ID
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 求めた値の種類
        /// </summary>
        [JsonPropertyName("quantity")]
        public string Quantity { get; init; } = default!;

        /// <summary>
        /// 計測値。0 以上の有限値
        /// </summary>
        [JsonPropertyName("value")]
        public double Value { get; init; }

        /// <summary>
        /// 空間の長さの単位。不明な単位を補わない。from が用紙なら用紙の mm
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// from が用紙で、value が校正しない用紙の座標の距離なら true。実寸ではない。実寸の空間では返さない。マイナーバージョン 102 から
        /// </summary>
        [JsonPropertyName("sheet")]
        public bool? Sheet { get; init; }

        /// <summary>
        /// 単位の次数。長さと距離は 1、面積は 2
        /// </summary>
        [JsonPropertyName("unit_power")]
        public uint UnitPower { get; init; }

        /// <summary>
        /// 計測に曲線の折れ線近似を使った。浮動小数の丸めとは区別する
        /// </summary>
        [JsonPropertyName("approximate")]
        public bool Approximate { get; init; }

        /// <summary>
        /// 指定した、または既定の分割の目標。近似しないときも返す
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double Tolerance { get; init; }

        /// <summary>
        /// 最短距離を作る最初の対象上の点。distance のときだけ返す。split_point なら原点と相対座標の和を丸めた点
        /// </summary>
        [JsonPropertyName("nearest_first")]
        public Point2? NearestFirst { get; init; }

        /// <summary>
        /// 最短距離を作るもう一方の対象上の点。近似した対象では折れ線上の点
        /// </summary>
        [JsonPropertyName("nearest_second")]
        public Point2? NearestSecond { get; init; }
    }

    /// <summary>
    /// 同じ実寸の空間の 2 要素の交点・接点・重なりを求める。文書を変更しない。マイナーバージョン 90 から
    /// </summary>
    public sealed record IntersectRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "intersect";

        /// <summary>
        /// 開いた文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 実寸の空間の公開 ID。用紙と記号定義の空間は対象外
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 交わりを求める要素
        /// </summary>
        [JsonPropertyName("first")]
        public MeasureElement First { get; init; } = default!;

        /// <summary>
        /// 交わりを求めるもう一方の要素。first と異なる ID
        /// </summary>
        [JsonPropertyName("second")]
        public MeasureElement Second { get; init; } = default!;

        /// <summary>
        /// 許容差。空間の長さの単位で正の値。既定は 0.001。整数格子の間隔はこの 1/4 で、近似する曲線の分割の目標にも使う
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }

        /// <summary>
        /// 期待する元の文書のハッシュ。open の元のバイト列のハッシュと照合する
        /// </summary>
        [JsonPropertyName("expected_hash")]
        public string? ExpectedHash { get; init; }
    }

    /// <summary>
    /// 交点または接点。格子点の座標
    /// </summary>
    public sealed record IntersectionPoint
    {
        /// <summary>
        /// 空間の長さの単位の点
        /// </summary>
        [JsonPropertyName("position")]
        public Point2 Position { get; init; } = default!;

        /// <summary>
        /// 接点。同じ格子点にまとめたすべての交わりが接するときだけ真
        /// </summary>
        [JsonPropertyName("tangent")]
        public bool Tangent { get; init; }

        /// <summary>
        /// 正確な交点が格子点でなく、近い格子点へ丸めた。まとめたすべての交わりが丸めたときだけ真
        /// </summary>
        [JsonPropertyName("rounded")]
        public bool Rounded { get; init; }
    }

    /// <summary>
    /// 重なりの形。segment は線分、arc は反時計回りの円弧、circle は円全体
    /// </summary>
    public static class IntersectionOverlapKind
    {
        /// <summary>segment</summary>
        public const string Segment = "segment";
        /// <summary>arc</summary>
        public const string Arc = "arc";
        /// <summary>circle</summary>
        public const string Circle = "circle";
    }

    /// <summary>
    /// 2 要素が長さを持って重なる区間。区間の組ごとに返し、つながる区間をつながない
    /// </summary>
    public sealed record IntersectionOverlap
    {
        /// <summary>
        /// 重なりの形
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 始点。segment は X、Y の辞書順で小さい端、arc は反時計回りの始点。circle では持たない
        /// </summary>
        [JsonPropertyName("start")]
        public Point2? Start { get; init; }

        /// <summary>
        /// 終点。circle では持たない
        /// </summary>
        [JsonPropertyName("end")]
        public Point2? End { get; init; }

        /// <summary>
        /// 円弧と円の中心。segment では持たない
        /// </summary>
        [JsonPropertyName("center")]
        public Point2? Center { get; init; }

        /// <summary>
        /// 円弧と円の格子上の半径。segment では持たない
        /// </summary>
        [JsonPropertyName("radius")]
        public double? Radius { get; init; }
    }

    /// <summary>
    /// 2 要素の交わり。first と second を入れ替えても同じ結果を返す
    /// </summary>
    public sealed record IntersectResult
    {
        /// <summary>
        /// 元の文書のハッシュ
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 求めた実寸の空間の公開 ID
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 空間の長さの単位。不明な単位を補わない
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// 指定した、または既定の許容差
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double Tolerance { get; init; }

        /// <summary>
        /// 曲線を折れ線に近似した要素がある
        /// </summary>
        [JsonPropertyName("approximate")]
        public bool Approximate { get; init; }

        /// <summary>
        /// 交点と接点。格子点の X、Y の辞書順。重なりの端点と同じ点は含めない
        /// </summary>
        [JsonPropertyName("points")]
        public IReadOnlyList<IntersectionPoint> Points { get; init; } = default!;

        /// <summary>
        /// 重なり。形・座標の順
        /// </summary>
        [JsonPropertyName("overlaps")]
        public IReadOnlyList<IntersectionOverlap> Overlaps { get; init; } = default!;
    }

    /// <summary>
    /// 同じ実寸の空間の要素の線が囲む閉領域を検出する、または閉じた要素どうしの和・積・差・排他的論理和を求める。文書を変更しない。マイナーバージョン 91 から
    /// </summary>
    public sealed record RegionsRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "regions";

        /// <summary>
        /// 開いた文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 実寸の空間の公開 ID。用紙と記号定義の空間は対象外
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 求め方
        /// </summary>
        [JsonPropertyName("operation")]
        public string Operation { get; init; } = default!;

        /// <summary>
        /// detect では線で面を囲む要素、ほかでは集合演算の左側の閉じた要素。1 つ以上で、同じ ID を繰り返さない
        /// </summary>
        [JsonPropertyName("subject")]
        public IReadOnlyList<MeasureElement> Subject { get; init; } = default!;

        /// <summary>
        /// 集合演算の右側の閉じた要素。書かなければ空。detect では書かない。同じ ID を繰り返さない
        /// </summary>
        [JsonPropertyName("clip")]
        public IReadOnlyList<MeasureElement>? Clip { get; init; }

        /// <summary>
        /// 閉じた要素の内部を決める規則。書かなければ even_odd。detect では書かない
        /// </summary>
        [JsonPropertyName("fill")]
        public string? Fill { get; init; }

        /// <summary>
        /// 許容差。空間の長さの単位で正の値。既定は 0.001。整数格子の間隔はこの 1/4 で、円弧を弦に分ける目標にも使う
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }

        /// <summary>
        /// 期待する元の文書のハッシュ。open の元のバイト列のハッシュと照合する
        /// </summary>
        [JsonPropertyName("expected_hash")]
        public string? ExpectedHash { get; init; }
    }

    /// <summary>
    /// 閉領域の求め方。detect は subject の線が囲むすべての有限の面、union・intersection・difference・xor は subject と clip の和・積・差（subject から clip を除く）・排他的論理和
    /// </summary>
    public static class RegionOperation
    {
        /// <summary>detect</summary>
        public const string Detect = "detect";
        /// <summary>union</summary>
        public const string Union = "union";
        /// <summary>intersection</summary>
        public const string Intersection = "intersection";
        /// <summary>difference</summary>
        public const string Difference = "difference";
        /// <summary>xor</summary>
        public const string Xor = "xor";
    }

    /// <summary>
    /// 閉じた要素の内部を決める規則。even_odd は境界を横切る回数が奇数の部分、non_zero は符号を付けた周回数が 0 でない部分
    /// </summary>
    public static class RegionFill
    {
        /// <summary>even_odd</summary>
        public const string EvenOdd = "even_odd";
        /// <summary>non_zero</summary>
        public const string NonZero = "non_zero";
    }

    /// <summary>
    /// 外周と穴で表した閉領域。最後の点から最初の点へ閉じる
    /// </summary>
    public sealed record ClosedRegion
    {
        /// <summary>
        /// 反時計回りの外周。格子点の座標で、辞書順で最小の点から始める
        /// </summary>
        [JsonPropertyName("outer")]
        public IReadOnlyList<Point2> Outer { get; init; } = default!;

        /// <summary>
        /// 時計回りの穴。輪郭の辞書順
        /// </summary>
        [JsonPropertyName("holes")]
        public IReadOnlyList<IReadOnlyList<Point2>> Holes { get; init; } = default!;

        /// <summary>
        /// 外周から穴を除いた面積。空間の長さの単位の 2 乗
        /// </summary>
        [JsonPropertyName("area")]
        public double Area { get; init; }
    }

    /// <summary>
    /// 交点を格子点へ丸めて元の要素の線を曲げた点
    /// </summary>
    public sealed record RegionRounding
    {
        /// <summary>
        /// 曲げた要素の公開 ID
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 丸めた格子点
        /// </summary>
        [JsonPropertyName("position")]
        public Point2 Position { get; init; } = default!;
    }

    /// <summary>
    /// 閉領域を作らなかった入力の種類。degenerate は点や一直線に縮んだ要素か長さ 0 の線、open は閉領域の境界に使わなかった線の部分
    /// </summary>
    public static class RegionDiscardKind
    {
        /// <summary>degenerate</summary>
        public const string Degenerate = "degenerate";
        /// <summary>open</summary>
        public const string Open = "open";
    }

    /// <summary>
    /// 閉領域を作らなかった入力
    /// </summary>
    public sealed record RegionDiscard
    {
        /// <summary>
        /// 元の要素の公開 ID
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 使わなかった部分の始点。open だけが持つ
        /// </summary>
        [JsonPropertyName("start")]
        public Point2? Start { get; init; }

        /// <summary>
        /// 使わなかった部分の終点。open だけが持つ
        /// </summary>
        [JsonPropertyName("end")]
        public Point2? End { get; init; }
    }

    /// <summary>
    /// 閉領域。要素の順序を入れ替えても同じ領域を返す
    /// </summary>
    public sealed record RegionsResult
    {
        /// <summary>
        /// 元の文書のハッシュ
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 求めた実寸の空間の公開 ID
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 空間の長さの単位。不明な単位を補わない
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// 指定した、または既定の許容差
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double Tolerance { get; init; }

        /// <summary>
        /// 曲線を折れ線に近似した要素がある
        /// </summary>
        [JsonPropertyName("approximate")]
        public bool Approximate { get; init; }

        /// <summary>
        /// 閉領域。外周、穴の順の辞書順
        /// </summary>
        [JsonPropertyName("regions")]
        public IReadOnlyList<ClosedRegion> Regions { get; init; } = default!;

        /// <summary>
        /// 丸めた分割点。要素の指定順、格子点の辞書順
        /// </summary>
        [JsonPropertyName("rounded")]
        public IReadOnlyList<RegionRounding> Rounded { get; init; } = default!;

        /// <summary>
        /// 閉領域を作らなかった入力。degenerate、続いて open を元の入力順で返す
        /// </summary>
        [JsonPropertyName("discarded")]
        public IReadOnlyList<RegionDiscard> Discarded { get; init; } = default!;
    }

    /// <summary>
    /// 指定した空間・用紙・範囲から、明示的な表（ACAD_TABLE）と罫線表、および明示的な表題欄属性（SXF・ATTRIB）と罫線・文字による表題欄を構造化して抽出する。文書を変更しない。マイナーバージョン 123 から
    /// </summary>
    public sealed record ExtractTablesRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "extract_tables";

        /// <summary>
        /// 開いた文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 抽出する実寸の空間または用紙の公開 ID（space/0・sheet/0 など）
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 抽出する範囲 [min_x, min_y, max_x, max_y]。省略すると空間または用紙の全体
        /// </summary>
        [JsonPropertyName("region")]
        public IReadOnlyList<double>? Region { get; init; }

        /// <summary>
        /// 罫線の整列・接続・境界判定に使う許容差。空間または用紙の長さの単位で正の値。既定は 0.001。整数格子の間隔はこの 1/4
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }

        /// <summary>
        /// 抽出する対象の種類（tables・title_blocks）。重複なし。省略すると両方を抽出する
        /// </summary>
        [JsonPropertyName("include")]
        public IReadOnlyList<string>? Include { get; init; }

        /// <summary>
        /// 期待する元の文書のハッシュ。open の元のバイト列のハッシュと照合する
        /// </summary>
        [JsonPropertyName("expected_hash")]
        public string? ExpectedHash { get; init; }

        /// <summary>
        /// 結果の返し方。省略または json は応答の JSON の配列に返す。arrow または tsv を指定すると tables と title_blocks の配列は空にし、blobs に表一覧・セル一覧・表題欄項目一覧の 3 つの blob を登録して table_blobs に番号を返す
        /// </summary>
        [JsonPropertyName("format")]
        public string? Format { get; init; }
    }

    /// <summary>
    /// extract_tables で抽出する対象の種類。tables は表、title_blocks は表題欄
    /// </summary>
    public static class TableExtractTarget
    {
        /// <summary>tables</summary>
        public const string Tables = "tables";
        /// <summary>title_blocks</summary>
        public const string TitleBlocks = "title_blocks";
    }

    /// <summary>
    /// 抽出した表の由来。explicit は ACAD_TABLE などの明示的な表要素、ruled は直交する線分・折れ線と文字から幾何抽出した罫線表
    /// </summary>
    public static class ExtractedTableKind
    {
        /// <summary>explicit</summary>
        public const string Explicit = "explicit";
        /// <summary>ruled</summary>
        public const string Ruled = "ruled";
    }

    /// <summary>
    /// 抽出した表題欄の由来。sxf_attribute は SXF の図面表題欄属性、symbol_attribute は記号配置の明示的な属性（ATTRIB）、ruled は用紙枠・外枠・罫線格子と文字から幾何抽出した表題欄
    /// </summary>
    public static class ExtractedTitleBlockKind
    {
        /// <summary>sxf_attribute</summary>
        public const string SxfAttribute = "sxf_attribute";
        /// <summary>symbol_attribute</summary>
        public const string SymbolAttribute = "symbol_attribute";
        /// <summary>ruled</summary>
        public const string Ruled = "ruled";
    }

    /// <summary>
    /// 罫線表題欄が用紙枠または外枠のどの位置に接しているか
    /// </summary>
    public static class TitleBlockAnchor
    {
        /// <summary>bottom_right</summary>
        public const string BottomRight = "bottom_right";
        /// <summary>bottom_left</summary>
        public const string BottomLeft = "bottom_left";
        /// <summary>top_right</summary>
        public const string TopRight = "top_right";
        /// <summary>top_left</summary>
        public const string TopLeft = "top_left";
        /// <summary>bottom</summary>
        public const string Bottom = "bottom";
        /// <summary>right</summary>
        public const string Right = "right";
        /// <summary>top</summary>
        public const string Top = "top";
        /// <summary>left</summary>
        public const string Left = "left";
        /// <summary>frame</summary>
        public const string Frame = "frame";
    }

    /// <summary>
    /// 抽出した表の 1 セル。結合セルは左上の起点セルだけを返す
    /// </summary>
    public sealed record ExtractedTableCell
    {
        /// <summary>
        /// 0 始まりの行番号（上から下）
        /// </summary>
        [JsonPropertyName("row")]
        public ulong Row { get; init; }

        /// <summary>
        /// 0 始まりの列番号（左から右）
        /// </summary>
        [JsonPropertyName("column")]
        public ulong Column { get; init; }

        /// <summary>
        /// 結合する行数
        /// </summary>
        [JsonPropertyName("row_span")]
        public ulong RowSpan { get; init; }

        /// <summary>
        /// 結合する列数
        /// </summary>
        [JsonPropertyName("col_span")]
        public ulong ColSpan { get; init; }

        /// <summary>
        /// セル内の文字。翻訳しない。空欄は空文字列
        /// </summary>
        [JsonPropertyName("text")]
        public string Text { get; init; } = default!;

        /// <summary>
        /// 明示的な表のセルが記号定義を指すときの記号名
        /// </summary>
        [JsonPropertyName("symbol")]
        public string? Symbol { get; init; }

        /// <summary>
        /// セルの範囲
        /// </summary>
        [JsonPropertyName("bbox")]
        public Extent Bbox { get; init; } = default!;

        /// <summary>
        /// セル内の文字の元要素の公開 ID（読む順）
        /// </summary>
        [JsonPropertyName("text_element_ids")]
        public IReadOnlyList<string> TextElementIds { get; init; } = default!;

        /// <summary>
        /// セルを囲む罫線または明示的な表の元要素の公開 ID（決定順）
        /// </summary>
        [JsonPropertyName("border_element_ids")]
        public IReadOnlyList<string> BorderElementIds { get; init; } = default!;

        /// <summary>
        /// このセルを構成する元要素の出所（重複なし・決定順）
        /// </summary>
        [JsonPropertyName("sources")]
        public IReadOnlyList<Source> Sources { get; init; } = default!;
    }

    /// <summary>
    /// 抽出した 1 つの表
    /// </summary>
    public sealed record ExtractedTable
    {
        /// <summary>
        /// 表の由来（明示的か罫線抽出か）
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 明示的な表要素の公開 ID。罫線表は持たない
        /// </summary>
        [JsonPropertyName("id")]
        public string? Id { get; init; }

        /// <summary>
        /// 行数
        /// </summary>
        [JsonPropertyName("rows")]
        public ulong Rows { get; init; }

        /// <summary>
        /// 列数
        /// </summary>
        [JsonPropertyName("columns")]
        public ulong Columns { get; init; }

        /// <summary>
        /// 表の範囲
        /// </summary>
        [JsonPropertyName("bbox")]
        public Extent Bbox { get; init; } = default!;

        /// <summary>
        /// セルの一覧（row、column の昇順）
        /// </summary>
        [JsonPropertyName("cells")]
        public IReadOnlyList<ExtractedTableCell> Cells { get; init; } = default!;

        /// <summary>
        /// この表を構成する全元要素の公開 ID（重複なし・決定順）
        /// </summary>
        [JsonPropertyName("element_ids")]
        public IReadOnlyList<string> ElementIds { get; init; } = default!;

        /// <summary>
        /// この表を構成する全元要素の出所（重複なし・決定順）
        /// </summary>
        [JsonPropertyName("sources")]
        public IReadOnlyList<Source> Sources { get; init; } = default!;
    }

    /// <summary>
    /// 抽出した表題欄の 1 項目
    /// </summary>
    public sealed record ExtractedTitleBlockItem
    {
        /// <summary>
        /// 形式が明示する共通キー（SXF の表題欄属性のみ）。幾何抽出や ATTRIB から推測しない
        /// </summary>
        [JsonPropertyName("key")]
        public string? Key { get; init; }

        /// <summary>
        /// 元の項目名・属性タグ・見出しセルの文字。翻訳しない
        /// </summary>
        [JsonPropertyName("label")]
        public string Label { get; init; } = default!;

        /// <summary>
        /// 記号定義の属性定義が持つプロンプト（symbol_attribute で非空のときのみ）
        /// </summary>
        [JsonPropertyName("prompt")]
        public string? Prompt { get; init; }

        /// <summary>
        /// 値または幾何抽出の値候補。空欄は空文字列で推測しない
        /// </summary>
        [JsonPropertyName("value")]
        public string Value { get; init; } = default!;

        /// <summary>
        /// 非表示属性であるか（symbol_attribute で非表示のときのみ true）
        /// </summary>
        [JsonPropertyName("hidden")]
        public bool? Hidden { get; init; }

        /// <summary>
        /// 項目の位置範囲。SXF の属性など座標を持たない場合は省く
        /// </summary>
        [JsonPropertyName("bbox")]
        public Extent? Bbox { get; init; }

        /// <summary>
        /// 項目名・タグの元要素の公開 ID
        /// </summary>
        [JsonPropertyName("label_element_ids")]
        public IReadOnlyList<string> LabelElementIds { get; init; } = default!;

        /// <summary>
        /// 値の元要素の公開 ID
        /// </summary>
        [JsonPropertyName("value_element_ids")]
        public IReadOnlyList<string> ValueElementIds { get; init; } = default!;

        /// <summary>
        /// この項目の元要素の出所（重複なし・決定順）
        /// </summary>
        [JsonPropertyName("sources")]
        public IReadOnlyList<Source> Sources { get; init; } = default!;
    }

    /// <summary>
    /// 抽出した 1 つの表題欄
    /// </summary>
    public sealed record ExtractedTitleBlock
    {
        /// <summary>
        /// 表題欄の由来
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 記号配置の公開 ID（symbol_attribute のみ）
        /// </summary>
        [JsonPropertyName("id")]
        public string? Id { get; init; }

        /// <summary>
        /// 記号定義の名前（symbol_attribute のみ）
        /// </summary>
        [JsonPropertyName("symbol_name")]
        public string? SymbolName { get; init; }

        /// <summary>
        /// 罫線表題欄の元になった tables 内の 0 始まり位置
        /// </summary>
        [JsonPropertyName("table_index")]
        public ulong? TableIndex { get; init; }

        /// <summary>
        /// 用紙枠・外枠に対する表題欄の配置
        /// </summary>
        [JsonPropertyName("anchor")]
        public string? Anchor { get; init; }

        /// <summary>
        /// 表題欄の範囲。SXF 属性は持たない
        /// </summary>
        [JsonPropertyName("bbox")]
        public Extent? Bbox { get; init; }

        /// <summary>
        /// 項目の一覧
        /// </summary>
        [JsonPropertyName("items")]
        public IReadOnlyList<ExtractedTitleBlockItem> Items { get; init; } = default!;

        /// <summary>
        /// この表題欄を構成する全元要素の公開 ID（重複なし・決定順）
        /// </summary>
        [JsonPropertyName("element_ids")]
        public IReadOnlyList<string> ElementIds { get; init; } = default!;

        /// <summary>
        /// この表題欄を構成する全元要素の出所（重複なし・決定順）
        /// </summary>
        [JsonPropertyName("sources")]
        public IReadOnlyList<Source> Sources { get; init; } = default!;
    }

    /// <summary>
    /// extract_tables で format に arrow または tsv を指定したときの表ごとの blob 番号。tables・cells・title_block_items の順に登録する
    /// </summary>
    public sealed record ExtractedTableBlobs
    {
        /// <summary>
        /// 抽出した表一覧の blob 番号
        /// </summary>
        [JsonPropertyName("tables")]
        public uint Tables { get; init; }

        /// <summary>
        /// 抽出した全セル一覧の blob 番号
        /// </summary>
        [JsonPropertyName("cells")]
        public uint Cells { get; init; }

        /// <summary>
        /// 抽出した表題欄項目一覧の blob 番号
        /// </summary>
        [JsonPropertyName("title_block_items")]
        public uint TitleBlockItems { get; init; }
    }

    /// <summary>
    /// 抽出した表と表題欄の結果
    /// </summary>
    public sealed record ExtractTablesResult
    {
        /// <summary>
        /// 元の文書のハッシュ
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 対象とした空間または用紙の公開 ID
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 対象空間の長さの単位。用紙なら millimeter
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// 使用した許容差
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double Tolerance { get; init; }

        /// <summary>
        /// 整数格子の間隔（tolerance / 4）
        /// </summary>
        [JsonPropertyName("grid_spacing")]
        public double GridSpacing { get; init; }

        /// <summary>
        /// 用紙枠または検出した外枠の範囲
        /// </summary>
        [JsonPropertyName("outer_frame")]
        public Extent? OuterFrame { get; init; }

        /// <summary>
        /// 抽出した表の総数
        /// </summary>
        [JsonPropertyName("table_count")]
        public ulong TableCount { get; init; }

        /// <summary>
        /// 抽出した全セルの総数
        /// </summary>
        [JsonPropertyName("cell_count")]
        public ulong CellCount { get; init; }

        /// <summary>
        /// 抽出した表題欄の総数
        /// </summary>
        [JsonPropertyName("title_block_count")]
        public ulong TitleBlockCount { get; init; }

        /// <summary>
        /// 抽出した表題欄項目の総数
        /// </summary>
        [JsonPropertyName("title_block_item_count")]
        public ulong TitleBlockItemCount { get; init; }

        /// <summary>
        /// 抽出した表の一覧。format に arrow または tsv を指定したときは空
        /// </summary>
        [JsonPropertyName("tables")]
        public IReadOnlyList<ExtractedTable> Tables { get; init; } = default!;

        /// <summary>
        /// 抽出した表題欄の一覧。format に arrow または tsv を指定したときは空
        /// </summary>
        [JsonPropertyName("title_blocks")]
        public IReadOnlyList<ExtractedTitleBlock> TitleBlocks { get; init; } = default!;

        /// <summary>
        /// format に arrow または tsv を指定したときの blob 番号。json または省略時は持たない
        /// </summary>
        [JsonPropertyName("table_blobs")]
        public ExtractedTableBlobs? TableBlobs { get; init; }
    }

    /// <summary>
    /// 同じ実寸の空間の要素のオフセット・トリム・延長・面取り・フィレットの結果の形を求める。文書を変更しない。結果は apply の remove・replace・add で当てる。形の種類が変わるときは replace でなく remove と add にする。マイナーバージョン 92 から
    /// </summary>
    public sealed record ConstructRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "construct";

        /// <summary>
        /// 開いた文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 実寸の空間の公開 ID。用紙と記号定義の空間は対象外
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 作図の種類
        /// </summary>
        [JsonPropertyName("operation")]
        public string Operation { get; init; } = default!;

        /// <summary>
        /// 作図する要素。線分・円・円弧。面取りとフィレットでは 1 本目の線分
        /// </summary>
        [JsonPropertyName("target")]
        public MeasureElement Target { get; init; } = default!;

        /// <summary>
        /// 面取りとフィレットの 2 本目の線分。target と端点を共有し、target と異なる ID
        /// </summary>
        [JsonPropertyName("second")]
        public MeasureElement? Second { get; init; }

        /// <summary>
        /// トリムと延長の境界の要素。線分・円・円弧・折れ線と、近似する曲線。1 つ以上で、同じ ID と target を含めない
        /// </summary>
        [JsonPropertyName("boundaries")]
        public IReadOnlyList<MeasureElement>? Boundaries { get; init; }

        /// <summary>
        /// トリムで削る区間を選ぶ点。線分は元の直線へ垂直に投影し、円・円弧は中心からの向きで選ぶ
        /// </summary>
        [JsonPropertyName("pick")]
        public Point2? Pick { get; init; }

        /// <summary>
        /// 延長する端点
        /// </summary>
        [JsonPropertyName("end")]
        public string? End { get; init; }

        /// <summary>
        /// オフセットの距離。線分は始点から終点へ向かって左、円・円弧は外側を正にする
        /// </summary>
        [JsonPropertyName("distance")]
        public double? Distance { get; init; }

        /// <summary>
        /// 面取りで、共有する端点から target と second の上を進む正の距離 [target, second]
        /// </summary>
        [JsonPropertyName("distances")]
        public IReadOnlyList<double>? Distances { get; init; }

        /// <summary>
        /// フィレットの円弧の正の半径
        /// </summary>
        [JsonPropertyName("radius")]
        public double? Radius { get; init; }

        /// <summary>
        /// 許容差。空間の長さの単位で正の値。既定は 0.001。整数格子の間隔はこの 1/4 で、境界の曲線を近似する目標にも使う
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }

        /// <summary>
        /// 期待する元の文書のハッシュ。open の元のバイト列のハッシュと照合する
        /// </summary>
        [JsonPropertyName("expected_hash")]
        public string? ExpectedHash { get; init; }
    }

    /// <summary>
    /// offset は distance だけ平行に移した新しい形、trim は pick を含む区間を最初に当たる境界の間で削った残り、extend は end の端点を最初に当たる境界まで延ばした形、chamfer は target と second の角を distances で切る線分、fillet は radius の接する円弧
    /// </summary>
    public static class ConstructOperation
    {
        /// <summary>offset</summary>
        public const string Offset = "offset";
        /// <summary>trim</summary>
        public const string Trim = "trim";
        /// <summary>extend</summary>
        public const string Extend = "extend";
        /// <summary>chamfer</summary>
        public const string Chamfer = "chamfer";
        /// <summary>fillet</summary>
        public const string Fillet = "fillet";
    }

    /// <summary>
    /// 延長する端点。start は始点を逆向きへ、end は終点を進む向きへ延ばす
    /// </summary>
    public static class ConstructEnd
    {
        /// <summary>start</summary>
        public const string Start = "start";
        /// <summary>end</summary>
        public const string End = "end";
    }

    /// <summary>
    /// 元の要素を置き換える形。空なら要素を消す。2 つなら 1 つ目で置き換えて 2 つ目を足す。円をトリムした円弧のように種類が変わる形は、元の要素を消して足す
    /// </summary>
    public sealed record ConstructReplacement
    {
        /// <summary>
        /// 置き換える要素の公開 ID
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 置き換える形。元の向きの順
        /// </summary>
        [JsonPropertyName("geometries")]
        public IReadOnlyList<JsonAny> Geometries { get; init; } = default!;
    }

    /// <summary>
    /// トリムと延長で採用した境界と切断点
    /// </summary>
    public sealed record ConstructCut
    {
        /// <summary>
        /// 境界の要素の公開 ID
        /// </summary>
        [JsonPropertyName("boundary")]
        public string Boundary { get; init; } = default!;

        /// <summary>
        /// 元の交点を丸めた格子点
        /// </summary>
        [JsonPropertyName("position")]
        public Point2 Position { get; init; } = default!;

        /// <summary>
        /// 元の交点が格子点でなく、近い格子点へ丸めた
        /// </summary>
        [JsonPropertyName("rounded")]
        public bool Rounded { get; init; }

        /// <summary>
        /// 丸めた点を元の線・円の上へ投影したため、正確な切断位置と異なる
        /// </summary>
        [JsonPropertyName("adjusted")]
        public bool Adjusted { get; init; }
    }

    /// <summary>
    /// 作図の結果の形。文書は変わらない
    /// </summary>
    public sealed record ConstructResult
    {
        /// <summary>
        /// 元の文書のハッシュ
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 求めた実寸の空間の公開 ID
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 空間の長さの単位。不明な単位を補わない
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// 指定した、または既定の許容差
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double Tolerance { get; init; }

        /// <summary>
        /// 境界の曲線を折れ線に近似した
        /// </summary>
        [JsonPropertyName("approximate")]
        public bool Approximate { get; init; }

        /// <summary>
        /// 置き換える要素。target、second の順
        /// </summary>
        [JsonPropertyName("replace")]
        public IReadOnlyList<ConstructReplacement> Replace { get; init; } = default!;

        /// <summary>
        /// 足す形。オフセットの形、面取りの線分、フィレットの円弧
        /// </summary>
        [JsonPropertyName("add")]
        public IReadOnlyList<JsonAny> Add { get; init; } = default!;

        /// <summary>
        /// トリムと延長で採用した切断点。元の向きの順
        /// </summary>
        [JsonPropertyName("cuts")]
        public IReadOnlyList<ConstructCut> Cuts { get; init; } = default!;
    }

    /// <summary>
    /// 文書の点の表し方。フィールドの意味は point_style_edit と同じ
    /// </summary>
    public sealed record PointStyleSummary
    {
        /// <summary>
        /// 基本の形
        /// </summary>
        [JsonPropertyName("mark")]
        public string Mark { get; init; } = default!;

        /// <summary>
        /// 円で囲む
        /// </summary>
        [JsonPropertyName("circle")]
        public bool Circle { get; init; }

        /// <summary>
        /// 四角で囲む
        /// </summary>
        [JsonPropertyName("square")]
        public bool Square { get; init; }

        /// <summary>
        /// 大きさ。意味は size_kind で決まる
        /// </summary>
        [JsonPropertyName("size")]
        public double Size { get; init; }

        /// <summary>
        /// 大きさの意味
        /// </summary>
        [JsonPropertyName("size_kind")]
        public string SizeKind { get; init; } = default!;
    }

    /// <summary>
    /// 実寸の空間の要約
    /// </summary>
    public sealed record SpaceSummary
    {
        /// <summary>
        /// 空間の ID（space/0）。entities の要素の ID の始まりと同じ（決定 0156）
        /// </summary>
        [JsonPropertyName("id")]
        public string? Id { get; init; }

        /// <summary>
        /// 文書の単位
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// 要素の数
        /// </summary>
        [JsonPropertyName("elements")]
        public ElementCounts Elements { get; init; } = default!;

        /// <summary>
        /// 線分の端点と文字の基点を囲む範囲。文書の単位。要素がなければ持たない
        /// </summary>
        [JsonPropertyName("extent")]
        public Extent? Extent { get; init; }
    }

    /// <summary>
    /// 用紙の要約
    /// </summary>
    public sealed record SheetSummary
    {
        /// <summary>
        /// 用紙の ID。LAYOUT がハンドルを持てば sheet/h22、なければ読んだ順の番号（sheet/0）。entities の要素の ID の始まりと同じ（決定 0156）
        /// </summary>
        [JsonPropertyName("id")]
        public string? Id { get; init; }

        /// <summary>
        /// 元の形式の用紙の名前（DXF・DWG のレイアウトの名前）。翻訳しない。なければ持たない
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 用紙の幅と高さ（mm）。分からなければ持たない
        /// </summary>
        [JsonPropertyName("size")]
        public IReadOnlyList<double>? Size { get; init; }

        /// <summary>
        /// 要素の数
        /// </summary>
        [JsonPropertyName("elements")]
        public ElementCounts Elements { get; init; } = default!;

        /// <summary>
        /// ビューの数
        /// </summary>
        [JsonPropertyName("views")]
        public ulong Views { get; init; }

        /// <summary>
        /// ビューの詳細。元の順に返す。マイナーバージョン 81 から
        /// </summary>
        [JsonPropertyName("view_details")]
        public IReadOnlyList<ViewDetail> ViewDetails { get; init; } = default!;

        /// <summary>
        /// 線分の端点と文字の基点を囲む範囲。用紙の mm。要素がなければ持たない
        /// </summary>
        [JsonPropertyName("extent")]
        public Extent? Extent { get; init; }
    }

    /// <summary>
    /// 実寸の単位
    /// </summary>
    public static class Unit
    {
        /// <summary>millimeter</summary>
        public const string Millimeter = "millimeter";
        /// <summary>centimeter</summary>
        public const string Centimeter = "centimeter";
        /// <summary>meter</summary>
        public const string Meter = "meter";
        /// <summary>inch</summary>
        public const string Inch = "inch";
        /// <summary>foot</summary>
        public const string Foot = "foot";
        /// <summary>unknown</summary>
        public const string Unknown = "unknown";
    }

    /// <summary>
    /// 種類ごとの要素の数
    /// </summary>
    public sealed record ElementCounts
    {
        /// <summary>
        /// 線分
        /// </summary>
        [JsonPropertyName("lines")]
        public ulong Lines { get; init; }

        /// <summary>
        /// 文字
        /// </summary>
        [JsonPropertyName("texts")]
        public ulong Texts { get; init; }

        /// <summary>
        /// 円。マイナーバージョン 81 から
        /// </summary>
        [JsonPropertyName("circles")]
        public ulong Circles { get; init; }

        /// <summary>
        /// 円弧・楕円弧・スプラインなどの曲線。マイナーバージョン 81 から
        /// </summary>
        [JsonPropertyName("curves")]
        public ulong Curves { get; init; }

        /// <summary>
        /// 折れ線。マイナーバージョン 81 から
        /// </summary>
        [JsonPropertyName("polylines")]
        public ulong Polylines { get; init; }

        /// <summary>
        /// 書式つきの文字。マイナーバージョン 81 から
        /// </summary>
        [JsonPropertyName("formatted_texts")]
        public ulong FormattedTexts { get; init; }

        /// <summary>
        /// 寸法。マイナーバージョン 81 から
        /// </summary>
        [JsonPropertyName("dimensions")]
        public ulong Dimensions { get; init; }

        /// <summary>
        /// 引出線。マイナーバージョン 81 から
        /// </summary>
        [JsonPropertyName("leaders")]
        public ulong Leaders { get; init; }

        /// <summary>
        /// 引出線つきの注記。マイナーバージョン 81 から
        /// </summary>
        [JsonPropertyName("callouts")]
        public ulong Callouts { get; init; }

        /// <summary>
        /// 表。マイナーバージョン 81 から
        /// </summary>
        [JsonPropertyName("tables")]
        public ulong Tables { get; init; }

        /// <summary>
        /// アンダーレイ。マイナーバージョン 81 から
        /// </summary>
        [JsonPropertyName("underlays")]
        public ulong Underlays { get; init; }

        /// <summary>
        /// 記号の配置。中の要素を展開しない。マイナーバージョン 81 から
        /// </summary>
        [JsonPropertyName("symbols")]
        public ulong Symbols { get; init; }

        /// <summary>
        /// ハッチング。マイナーバージョン 81 から
        /// </summary>
        [JsonPropertyName("hatches")]
        public ulong Hatches { get; init; }

        /// <summary>
        /// 点。マイナーバージョン 81 から
        /// </summary>
        [JsonPropertyName("points")]
        public ulong Points { get; init; }
    }

    /// <summary>
    /// 2D のビュー。変換行列と切り抜きを保ち、尺度・向き・見えるモデル範囲を決定的に求める
    /// </summary>
    public sealed record ViewDetail
    {
        /// <summary>
        /// 対象の実寸の空間の公開 ID
        /// </summary>
        [JsonPropertyName("space")]
        public string Space { get; init; } = default!;

        /// <summary>
        /// モデル座標から用紙の mm への [a,b,c,d,e,f]。点を (ax+by+c,dx+ey+f) に写す
        /// </summary>
        [JsonPropertyName("matrix")]
        public IReadOnlyList<double> Matrix { get; init; } = default!;

        /// <summary>
        /// モデルの X 軸・Y 軸の 1 単位に対応する用紙の長さ [SX,SY]（mm）。回転・せん断・反転でも各軸の正の長さを返す
        /// </summary>
        [JsonPropertyName("scale")]
        public IReadOnlyList<double> Scale { get; init; } = default!;

        /// <summary>
        /// モデル単位を mm に直した、各軸の縮尺の比 [SX,SY]。1:100 なら 0.01。単位不明なら持たない
        /// </summary>
        [JsonPropertyName("ratio")]
        public IReadOnlyList<double>? Ratio { get; init; }

        /// <summary>
        /// 用紙の X 軸から見たモデルの X 軸の向き。度、反時計回り、-180〜180
        /// </summary>
        [JsonPropertyName("rotation")]
        public double Rotation { get; init; }

        /// <summary>
        /// 変換が向きを反転する
        /// </summary>
        [JsonPropertyName("mirrored")]
        public bool Mirrored { get; init; }

        /// <summary>
        /// 用紙の mm での切り抜きの頂点。元の順を保ち、空なら切り抜かない
        /// </summary>
        [JsonPropertyName("clip")]
        public IReadOnlyList<Point2> Clip { get; init; } = default!;

        /// <summary>
        /// 同じ頂点を逆変換したモデル座標。元の順を保つ
        /// </summary>
        [JsonPropertyName("model_clip")]
        public IReadOnlyList<Point2> ModelClip { get; init; } = default!;

        /// <summary>
        /// model_clip を囲む範囲。切り抜きが空なら持たない。モデルの単位
        /// </summary>
        [JsonPropertyName("extent")]
        public Extent? Extent { get; init; }

        /// <summary>
        /// ビューの出所
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;
    }

    /// <summary>
    /// 点を囲む、軸に沿った長方形
    /// </summary>
    public sealed record Extent
    {
        /// <summary>
        /// X の最小
        /// </summary>
        [JsonPropertyName("min_x")]
        public double MinX { get; init; }

        /// <summary>
        /// Y の最小
        /// </summary>
        [JsonPropertyName("min_y")]
        public double MinY { get; init; }

        /// <summary>
        /// X の最大
        /// </summary>
        [JsonPropertyName("max_x")]
        public double MaxX { get; init; }

        /// <summary>
        /// Y の最大
        /// </summary>
        [JsonPropertyName("max_y")]
        public double MaxY { get; init; }
    }

    /// <summary>
    /// 開いた文書を図面モデル（L2、決定 0022）に変換し、要素の一覧を返す。実寸の空間、用紙の順に、それぞれの要素を入力の順に並べる（決定 0117）
    /// </summary>
    public sealed record EntitiesRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "entities";

        /// <summary>
        /// 文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// すべての条件で絞った後の、返す最初の要素の位置。前の応答の next_offset を渡す。書かなければ 0
        /// </summary>
        [JsonPropertyName("offset")]
        public ulong? Offset { get; init; }

        /// <summary>
        /// 返す要素の数の上限。書かなければ 1000
        /// </summary>
        [JsonPropertyName("limit")]
        public uint? Limit { get; init; }

        /// <summary>
        /// 返すフィールドの名前。1 つ以上で、重ねない。id は書かなくても返す。書かなければ id・kind・layer・source を返す（決定 0118）
        /// </summary>
        [JsonPropertyName("fields")]
        public IReadOnlyList<string>? Fields { get; init; }

        /// <summary>
        /// [最小の X, 最小の Y, 最大の X, 最大の Y]。範囲がこの長方形と重なるか接する要素だけを返す。空間か用紙それぞれの座標で比べる（決定 0118）
        /// </summary>
        [JsonPropertyName("region")]
        public IReadOnlyList<double>? Region { get; init; }

        /// <summary>
        /// 空間か用紙の ID（space/0・sheet/h22 など）。書けば、その空間か用紙の要素だけを返す。記号の定義の空間（space/h1F など。BLOCK のハンドルから作る、決定 0156）も指せ、書かなければ定義の中の要素は返さない。ない ID なら要素を返さない。view とは同時に指定できない。マイナーバージョン 31 から（決定 0177）
        /// </summary>
        [JsonPropertyName("place")]
        public string? Place { get; init; }

        /// <summary>
        /// 用紙上のビュー ID（sheet/0/view/0・sheet/h22/view/1 など。drawing の sheets[].id と /view/ と view_details の 0 始まりの添字で組む）。指定したビューが参照するモデル空間から、そのビューで見えるレイヤ（非表示・フリーズ・ビュー固有の非表示を除く）にあり、切り抜き範囲と重なるか接する要素だけを入力の順で返す。切り抜きが空なら可視レイヤの全要素を返す。place とは同時に指定できない。不正な ID や存在しないビューは call.value.invalid で失敗する。マイナーバージョン 125 から
        /// </summary>
        [JsonPropertyName("view")]
        public string? View { get; init; }

        /// <summary>
        /// 要素の公開 ID の一覧。いずれかに一致する要素だけを返す。空なら要素を返さず、ない ID は無視する。重複しても要素を増やさない。ほかの条件とも合わせる。マイナーバージョン 80 から
        /// </summary>
        [JsonPropertyName("ids")]
        public IReadOnlyList<string>? Ids { get; init; }

        /// <summary>
        /// tables.layers の公開 ID の一覧。名前ではない。いずれかのレイヤの要素だけを返す。空なら要素を返さず、ない ID は無視する。ほかの条件とも合わせる。マイナーバージョン 80 から
        /// </summary>
        [JsonPropertyName("layers")]
        public IReadOnlyList<string>? Layers { get; init; }

        /// <summary>
        /// 要素の種類の一覧。いずれかの種類だけを返す。空なら要素を返さず、重複しても要素を増やさない。ほかの条件とも合わせる。マイナーバージョン 80 から
        /// </summary>
        [JsonPropertyName("kinds")]
        public IReadOnlyList<string>? Kinds { get; init; }

        /// <summary>
        /// 出所の条件。指定したすべての項目を満たす要素だけを返す。ほかの条件とも合わせる。マイナーバージョン 80 から
        /// </summary>
        [JsonPropertyName("source")]
        public EntitySourceFilter? Source { get; init; }

        /// <summary>
        /// 結果の返し方。省略または json は従来どおり items に返す。arrow または tsv を指定すると items は空にし、blobs に表の blob を登録して blob に番号を返す。マイナーバージョン 118 から
        /// </summary>
        [JsonPropertyName("format")]
        public string? Format { get; init; }
    }

    /// <summary>
    /// 元の要素の出所による条件。空のオブジェクトなら制限しない。出所を持たない要素は指定した条件を満たさない
    /// </summary>
    public sealed record EntitySourceFilter
    {
        /// <summary>
        /// L1 のレコード番号と完全に一致する
        /// </summary>
        [JsonPropertyName("record")]
        public ulong? Record { get; init; }

        /// <summary>
        /// L1 のバイト範囲との重なり。start を含み end を含まない、空でない範囲。境界が接するだけなら一致しない
        /// </summary>
        [JsonPropertyName("bytes")]
        public ByteRange? Bytes { get; init; }

        /// <summary>
        /// AutoCAD のハンドル。接頭辞なし、1〜16 桁の 16 進の文字列。大文字と小文字を区別せず、数値で比べる。instance とは同時に指定できない
        /// </summary>
        [JsonPropertyName("handle")]
        public string? Handle { get; init; }

        /// <summary>
        /// SXF のインスタンス番号。1〜20 桁の符号なし 64 bit 整数の 10 進文字列。数値で比べる。handle とは同時に指定できない
        /// </summary>
        [JsonPropertyName("instance")]
        public string? Instance { get; init; }
    }

    /// <summary>
    /// 要素の一覧の一部。移さなかった図形と値は、診断で返す
    /// </summary>
    public sealed record EntitiesResult
    {
        /// <summary>
        /// offset から limit 個までの要素
        /// </summary>
        [JsonPropertyName("items")]
        public IReadOnlyList<Entity> Items { get; init; } = default!;

        /// <summary>
        /// 全体の要素の数
        /// </summary>
        [JsonPropertyName("total")]
        public ulong Total { get; init; }

        /// <summary>
        /// 続きの最初の要素の位置。続きがなければ持たない
        /// </summary>
        [JsonPropertyName("next_offset")]
        public ulong? NextOffset { get; init; }

        /// <summary>
        /// format に arrow または tsv を指定したときの表の blob 番号。json または省略時は持たない。マイナーバージョン 118 から
        /// </summary>
        [JsonPropertyName("blob")]
        public uint? Blob { get; init; }
    }

    /// <summary>
    /// 図面モデルの要素
    /// </summary>
    public sealed record Entity
    {
        /// <summary>
        /// 空間か用紙と、出所で作る ID（space/0/h2F、space/0/r12、sheet/1/b4096 など）。出所の部分は、形式が持つキー（ハンドル）があればキーで作り、書き戻しても前の要素が増えても変わらない。同じバイト列には、どのバージョンでも同じ ID を返す（決定 0117・0156）
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string? Kind { get; init; }

        /// <summary>
        /// レイヤの元の名前。翻訳しない。図面モデルにレイヤがなければ持たない
        /// </summary>
        [JsonPropertyName("layer")]
        public string? Layer { get; init; }

        /// <summary>
        /// 元の形式のレコード
        /// </summary>
        [JsonPropertyName("source")]
        public Source? Source { get; init; }

        /// <summary>
        /// 形の定義から求めた範囲。文字の字形・線の太さ・記号の中身は含めない。囲む点がなければ持たない（決定 0118）
        /// </summary>
        [JsonPropertyName("bbox")]
        public Extent? Bbox { get; init; }

        /// <summary>
        /// 要素のレイヤ・スタイル・形のハッシュ。出所の位置は含めない。変更の前提条件に使う（v2: と 32 桁の 16 進、決定 0156）
        /// </summary>
        [JsonPropertyName("hash")]
        public string? Hash { get; init; }

        /// <summary>
        /// 形の値。Drawing2D の全 14 種類の要素（線分・円・曲線（円弧・楕円・スプライン・クロソイド）・折れ線・文字・書式つきの文字・寸法・引出線・引出線つきの注記・表・アンダーレイ・記号・ハッチング・点）を返す。点と違う座標の系の長さを持つ形など、形の値で表せない壊れた値だけは省いて drawing.entity-geometry.unsupported を診断する。apply の replace・add で書ける範囲は各形の説明に従う（決定 0139）。マイナーバージョン 10 から、全種類への拡張はマイナーバージョン 125 から
        /// </summary>
        [JsonPropertyName("geometry")]
        public JsonAny? Geometry { get; init; }

        /// <summary>
        /// 要素自身のスタイル。fields に style を指定したときだけ返す。マイナーバージョン 79 から
        /// </summary>
        [JsonPropertyName("style")]
        public EntityStyle? Style { get; init; }

        /// <summary>
        /// 要素に付く拡張の一覧。fields に extensions を指定したときだけ返し、拡張がなければ空の一覧。マイナーバージョン 79 から
        /// </summary>
        [JsonPropertyName("extensions")]
        public IReadOnlyList<EntityExtension>? Extensions { get; init; }
    }

    /// <summary>
    /// entities で返す要素のフィールド（決定 0118）
    /// </summary>
    public static class EntityField
    {
        /// <summary>id</summary>
        public const string Id = "id";
        /// <summary>kind</summary>
        public const string Kind = "kind";
        /// <summary>layer</summary>
        public const string Layer = "layer";
        /// <summary>source</summary>
        public const string Source = "source";
        /// <summary>bbox</summary>
        public const string Bbox = "bbox";
        /// <summary>hash</summary>
        public const string Hash = "hash";
        /// <summary>geometry</summary>
        public const string Geometry = "geometry";
        /// <summary>style</summary>
        public const string Style = "style";
        /// <summary>extensions</summary>
        public const string Extensions = "extensions";
    }

    /// <summary>
    /// 要素自身が持つスタイル。継承は解かず、色表の RGB も補わない。色・線種・線幅の形は restyle と同じ。透過性は読むだけで、restyle の指定には含めない
    /// </summary>
    public sealed record EntityStyle
    {
        /// <summary>
        /// 色の符号・図面内 RGB、または継承元
        /// </summary>
        [JsonPropertyName("color")]
        public ColorChange Color { get; init; } = default!;

        /// <summary>
        /// 継承元か、tables が返す線種の公開 ID
        /// </summary>
        [JsonPropertyName("line_type")]
        public LineTypeChange LineType { get; init; } = default!;

        /// <summary>
        /// 要素自身の線種の倍率。文書や配置の倍率を掛けない
        /// </summary>
        [JsonPropertyName("line_type_scale")]
        public double LineTypeScale { get; init; }

        /// <summary>
        /// 線幅の指定。元の形式から読めていなければ持たない
        /// </summary>
        [JsonPropertyName("line_weight")]
        public LineWeightChange? LineWeight { get; init; }

        /// <summary>
        /// 透過性の指定
        /// </summary>
        [JsonPropertyName("transparency")]
        public EntityTransparency Transparency { get; init; } = default!;
    }

    /// <summary>
    /// 透過性。inherit または alpha の一方を返す
    /// </summary>
    public sealed record EntityTransparency
    {
        /// <summary>
        /// 継承元
        /// </summary>
        [JsonPropertyName("inherit")]
        public string? Inherit { get; init; }

        /// <summary>
        /// 不透明度。0 は透明、255 は不透明
        /// </summary>
        [JsonPropertyName("alpha")]
        public uint? Alpha { get; init; }
    }

    /// <summary>
    /// 要素に付く形式固有の情報。元の順序を保ち、失効した値も current を偽にして返す。書き戻す操作ではない
    /// </summary>
    public sealed record EntityExtension
    {
        /// <summary>
        /// 値の型を定める名前空間
        /// </summary>
        [JsonPropertyName("namespace")]
        public string Namespace { get; init; } = default!;

        /// <summary>
        /// 元の名前。翻訳しない
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 元の形式のバージョン。不明なら持たない
        /// </summary>
        [JsonPropertyName("version")]
        public string? Version { get; init; }

        /// <summary>
        /// 名前空間の値の型のバージョン
        /// </summary>
        [JsonPropertyName("schema")]
        public ulong Schema { get; init; }

        /// <summary>
        /// 拡張が依存する元の要素のハッシュ。要素に依存するハッシュがなければ持たない
        /// </summary>
        [JsonPropertyName("basis")]
        public string? Basis { get; init; }

        /// <summary>
        /// basis が現在の要素のハッシュと一致する
        /// </summary>
        [JsonPropertyName("current")]
        public bool Current { get; init; }

        /// <summary>
        /// 元の順序と型を保つフィールド
        /// </summary>
        [JsonPropertyName("fields")]
        public IReadOnlyList<EntityExtensionField> Fields { get; init; } = default!;

        /// <summary>
        /// 拡張の出所
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;
    }

    /// <summary>
    /// 拡張のフィールド。同じキーの重複と並びを保つ
    /// </summary>
    public sealed record EntityExtensionField
    {
        /// <summary>
        /// 元のキー
        /// </summary>
        [JsonPropertyName("key")]
        public string Key { get; init; } = default!;

        /// <summary>
        /// 元の形式の値の番号。番号がなければ持たない
        /// </summary>
        [JsonPropertyName("code")]
        public int? Code { get; init; }

        /// <summary>
        /// 型付きの値
        /// </summary>
        [JsonPropertyName("value")]
        public JsonAny Value { get; init; }
    }

    /// <summary>
    /// 拡張の値。整数・ハンドル・バイト列は文字列で正確に返し、実数と点は有限値だけを返す
    /// </summary>
    public static class EntityExtensionValue
    {
        /// <summary>タグのフィールドの名前</summary>
        public const string Tag = "kind";

        /// <summary>タグの値と、その形の型</summary>
        public static readonly IReadOnlyDictionary<string, global::System.Type> Variants = new Dictionary<string, global::System.Type>
        {
            ["text"] = typeof(EntityExtensionText),
            ["integer"] = typeof(EntityExtensionInteger),
            ["real"] = typeof(EntityExtensionReal),
            ["point"] = typeof(EntityExtensionPoint),
            ["handle"] = typeof(EntityExtensionHandle),
            ["bytes"] = typeof(EntityExtensionBytes),
        };
    }

    /// <summary>
    /// 元の文字列
    /// </summary>
    public sealed record EntityExtensionText
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "text";

        /// <summary>
        /// 文字列
        /// </summary>
        [JsonPropertyName("value")]
        public string Value { get; init; } = default!;
    }

    /// <summary>
    /// 符号付き 64 bit 整数
    /// </summary>
    public sealed record EntityExtensionInteger
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "integer";

        /// <summary>
        /// 10 進の文字列。負数以外には符号を付けず、先頭の 0 を付けない
        /// </summary>
        [JsonPropertyName("value")]
        public string Value { get; init; } = default!;
    }

    /// <summary>
    /// 有限の実数
    /// </summary>
    public sealed record EntityExtensionReal
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "real";

        /// <summary>
        /// 実数
        /// </summary>
        [JsonPropertyName("value")]
        public double Value { get; init; }
    }

    /// <summary>
    /// 3 次元の点やベクトル。単位と空間は名前空間が定める
    /// </summary>
    public sealed record EntityExtensionPoint
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "point";

        /// <summary>
        /// [X, Y, Z] の有限値
        /// </summary>
        [JsonPropertyName("value")]
        public IReadOnlyList<double> Value { get; init; } = default!;
    }

    /// <summary>
    /// 元の形式のオブジェクトを指す符号なし 64 bit の値
    /// </summary>
    public sealed record EntityExtensionHandle
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "handle";

        /// <summary>
        /// 大文字の 16 進の文字列。接頭辞と先頭の 0 を付けない
        /// </summary>
        [JsonPropertyName("value")]
        public string Value { get; init; } = default!;
    }

    /// <summary>
    /// 元のバイト列
    /// </summary>
    public sealed record EntityExtensionBytes
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "bytes";

        /// <summary>
        /// 1 バイトを小文字の 16 進 2 桁にした文字列。空も保つ
        /// </summary>
        [JsonPropertyName("value")]
        public string Value { get; init; } = default!;
    }

    /// <summary>
    /// 形の値。点は要素の空間か用紙の座標、長さは同じ単位（実寸の空間は文書の単位、用紙は mm）、角度は度で反時計回り。shape の値で形が決まる
    /// </summary>
    public static class Geometry
    {
        /// <summary>タグのフィールドの名前</summary>
        public const string Tag = "shape";

        /// <summary>タグの値と、その形の型</summary>
        public static readonly IReadOnlyDictionary<string, global::System.Type> Variants = new Dictionary<string, global::System.Type>
        {
            ["line"] = typeof(LineGeometry),
            ["circle"] = typeof(CircleGeometry),
            ["arc"] = typeof(ArcGeometry),
            ["ellipse"] = typeof(EllipseGeometry),
            ["polyline"] = typeof(PolylineGeometry),
            ["text"] = typeof(TextGeometry),
            ["formatted_text"] = typeof(FormattedTextGeometry),
            ["symbol"] = typeof(SymbolGeometry),
            ["spline"] = typeof(SplineGeometry),
            ["dimension"] = typeof(DimensionGeometry),
            ["leader"] = typeof(LeaderGeometry),
            ["point"] = typeof(PointGeometry),
            ["callout"] = typeof(CalloutGeometry),
            ["table"] = typeof(TableGeometry),
            ["hatch"] = typeof(HatchGeometry),
            ["clothoid"] = typeof(ClothoidGeometry),
            ["underlay"] = typeof(UnderlayGeometry),
        };
    }

    /// <summary>
    /// ハッチング（塗りつぶし・SOLID・TRACE・模様・グラデーション）。entities は連動・辺の並びの境界・グラデーション・用紙上の模様・境界の出所も含めて返す（マイナーバージョン 125 から）。apply（DXF と DWG への追加）は従来どおり非連動で、閉じた折れ線（膨らみ付き）と円の境界、単色か線の定義を明示した模様だけを受ける。用紙への模様の追加は原点が 0 で 1 単位が 1 mm のときに限る。マイナーバージョン 75 から
    /// </summary>
    public sealed record HatchGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "hatch";

        /// <summary>
        /// 境界の輪。入力の順。apply では 1 つ以上
        /// </summary>
        [JsonPropertyName("loops")]
        public IReadOnlyList<HatchLoop> Loops { get; init; } = default!;

        /// <summary>
        /// 輪の中の輪の埋め方
        /// </summary>
        [JsonPropertyName("islands")]
        public string Islands { get; init; } = default!;

        /// <summary>
        /// 中を埋めるもの
        /// </summary>
        [JsonPropertyName("fill")]
        public string Fill { get; init; } = default!;

        /// <summary>
        /// fill が pattern のときだけ持つ模様の定義
        /// </summary>
        [JsonPropertyName("pattern")]
        public HatchPattern? Pattern { get; init; }

        /// <summary>
        /// fill が gradient のときだけ持つグラデーションの定義。entities の読み取り専用。マイナーバージョン 125 から
        /// </summary>
        [JsonPropertyName("gradient")]
        public HatchGradient? Gradient { get; init; }

        /// <summary>
        /// 用紙上のハッチングで、模様の長さが図面の単位のままであることを示す。真のときだけ返す。entities の読み取り専用。マイナーバージョン 125 から
        /// </summary>
        [JsonPropertyName("pattern_in_drawing_units")]
        public bool? PatternInDrawingUnits { get; init; }

        /// <summary>
        /// 境界を作った要素に合わせて境界を作り直すか。真のときだけ返す。entities の読み取り専用。マイナーバージョン 125 から
        /// </summary>
        [JsonPropertyName("associative")]
        public bool? Associative { get; init; }

        /// <summary>
        /// 境界を探した点 [[X, Y], ...]。書かなければ空
        /// </summary>
        [JsonPropertyName("seeds")]
        public IReadOnlyList<IReadOnlyList<double>>? Seeds { get; init; }
    }

    /// <summary>
    /// ハッチングの境界の輪
    /// </summary>
    public sealed record HatchLoop
    {
        /// <summary>
        /// 折れ線・円・辺の並び
        /// </summary>
        [JsonPropertyName("boundary")]
        public JsonAny Boundary { get; init; }

        /// <summary>
        /// 外側の輪
        /// </summary>
        [JsonPropertyName("external")]
        public bool External { get; init; }

        /// <summary>
        /// いちばん外の輪
        /// </summary>
        [JsonPropertyName("outermost")]
        public bool Outermost { get; init; }

        /// <summary>
        /// 境界を探して作った輪か。真のときだけ返す。entities の読み取り専用。マイナーバージョン 125 から
        /// </summary>
        [JsonPropertyName("derived")]
        public bool? Derived { get; init; }

        /// <summary>
        /// 文字の枠か。真のときだけ返す。entities の読み取り専用。マイナーバージョン 125 から
        /// </summary>
        [JsonPropertyName("text_box")]
        public bool? TextBox { get; init; }

        /// <summary>
        /// 輪を作った要素の出所。入力の順。空のときは省く。entities の読み取り専用。マイナーバージョン 125 から
        /// </summary>
        [JsonPropertyName("sources")]
        public IReadOnlyList<Source>? Sources { get; init; }
    }

    /// <summary>
    /// 輪の形。折れ線・円・辺の並び。apply では closed が真で頂点が 2 つ以上の折れ線と円だけを受ける
    /// </summary>
    public static class HatchBoundary
    {
        /// <summary>タグのフィールドの名前</summary>
        public const string Tag = "shape";

        /// <summary>タグの値と、その形の型</summary>
        public static readonly IReadOnlyDictionary<string, global::System.Type> Variants = new Dictionary<string, global::System.Type>
        {
            ["polyline"] = typeof(PolylineGeometry),
            ["circle"] = typeof(CircleGeometry),
            ["edges"] = typeof(HatchEdgesBoundary),
        };
    }

    /// <summary>
    /// 辺の並びで表すハッチングの境界の輪。entities の読み取り専用。マイナーバージョン 125 から
    /// </summary>
    public sealed record HatchEdgesBoundary
    {
        /// <summary>
        /// 境界の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "edges";

        /// <summary>
        /// 輪をなす辺の並び。入力の順
        /// </summary>
        [JsonPropertyName("edges")]
        public IReadOnlyList<JsonAny> Edges { get; init; } = default!;
    }

    /// <summary>
    /// ハッチングの境界をなす 1 本の辺。shape の値で形が決まる
    /// </summary>
    public static class HatchEdge
    {
        /// <summary>タグのフィールドの名前</summary>
        public const string Tag = "shape";

        /// <summary>タグの値と、その形の型</summary>
        public static readonly IReadOnlyDictionary<string, global::System.Type> Variants = new Dictionary<string, global::System.Type>
        {
            ["line"] = typeof(LineGeometry),
            ["arc"] = typeof(ArcGeometry),
            ["ellipse"] = typeof(EllipseGeometry),
            ["spline"] = typeof(SplineGeometry),
            ["clothoid"] = typeof(ClothoidGeometry),
        };
    }

    /// <summary>
    /// nested は外から奇数番目の内側、outer はいちばん外と次の輪の間、ignore は内側の輪を無視して埋める
    /// </summary>
    public static class HatchIslands
    {
        /// <summary>nested</summary>
        public const string Nested = "nested";
        /// <summary>outer</summary>
        public const string Outer = "outer";
        /// <summary>ignore</summary>
        public const string Ignore = "ignore";
    }

    /// <summary>
    /// solid は要素の色で塗り、pattern は線の組で埋め、gradient はグラデーションで塗る（マイナーバージョン 125 から）
    /// </summary>
    public static class HatchFill
    {
        /// <summary>solid</summary>
        public const string Solid = "solid";
        /// <summary>pattern</summary>
        public const string Pattern = "pattern";
        /// <summary>gradient</summary>
        public const string Gradient = "gradient";
    }

    /// <summary>
    /// ハッチングのグラデーションの定義。マイナーバージョン 125 から
    /// </summary>
    public sealed record HatchGradient
    {
        /// <summary>
        /// 元の名前。翻訳しない
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 回転（度）
        /// </summary>
        [JsonPropertyName("angle")]
        public double Angle { get; init; }

        /// <summary>
        /// 中心からのずれ。0 は中心
        /// </summary>
        [JsonPropertyName("shift")]
        public double Shift { get; init; }

        /// <summary>
        /// 色の RGB [[R, G, B], ...]。入力の順
        /// </summary>
        [JsonPropertyName("colors")]
        public IReadOnlyList<IReadOnlyList<uint>> Colors { get; init; } = default!;

        /// <summary>
        /// 1 色で塗るときの色の濃さ。2 色なら省く
        /// </summary>
        [JsonPropertyName("tint")]
        public double? Tint { get; init; }
    }

    /// <summary>
    /// 模様の名前と線の定義。外部の定義ファイルを読まず、lines の値を使う
    /// </summary>
    public sealed record HatchPattern
    {
        /// <summary>
        /// 元の名前。空と制御文字を含むものは受けない
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 定義の出どころ
        /// </summary>
        [JsonPropertyName("origin")]
        public string Origin { get; init; } = default!;

        /// <summary>
        /// 定義に加えた回転（度）
        /// </summary>
        [JsonPropertyName("angle")]
        public double Angle { get; init; }

        /// <summary>
        /// 定義に掛けた尺度か、利用者が決めた線の間隔。0 より大きい
        /// </summary>
        [JsonPropertyName("scale")]
        public double Scale { get; init; }

        /// <summary>
        /// 線の組を 90 度回して重ねる
        /// </summary>
        [JsonPropertyName("double")]
        public bool Double { get; init; }

        /// <summary>
        /// angle と scale を当てた後の線の組。1 つ以上
        /// </summary>
        [JsonPropertyName("lines")]
        public IReadOnlyList<HatchPatternLine> Lines { get; init; } = default!;
    }

    /// <summary>
    /// user_defined は利用者が決めた平行線、predefined は形式が名前で決めた定義、custom は利用者の定義
    /// </summary>
    public static class HatchPatternOrigin
    {
        /// <summary>user_defined</summary>
        public const string UserDefined = "user_defined";
        /// <summary>predefined</summary>
        public const string Predefined = "predefined";
        /// <summary>custom</summary>
        public const string Custom = "custom";
    }

    /// <summary>
    /// 1 組の平行線。基点・ずれ・線の長さは要素の座標と単位に従う
    /// </summary>
    public sealed record HatchPatternLine
    {
        /// <summary>
        /// 線の向き（度）
        /// </summary>
        [JsonPropertyName("angle")]
        public double Angle { get; init; }

        /// <summary>
        /// 1 本の線が通る点 [X, Y]
        /// </summary>
        [JsonPropertyName("base")]
        public IReadOnlyList<double> Base { get; init; } = default!;

        /// <summary>
        /// 隣の線までのずれ [X, Y]。両方 0 にはしない
        /// </summary>
        [JsonPropertyName("offset")]
        public IReadOnlyList<double> Offset { get; init; } = default!;

        /// <summary>
        /// 正は線、負は間、0 は点。空なら実線
        /// </summary>
        [JsonPropertyName("dashes")]
        public IReadOnlyList<double> Dashes { get; init; } = default!;
    }

    /// <summary>
    /// 線分
    /// </summary>
    public sealed record LineGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "line";

        /// <summary>
        /// 始点 [X, Y]
        /// </summary>
        [JsonPropertyName("start")]
        public IReadOnlyList<double> Start { get; init; } = default!;

        /// <summary>
        /// 終点 [X, Y]
        /// </summary>
        [JsonPropertyName("end")]
        public IReadOnlyList<double> End { get; init; } = default!;
    }

    /// <summary>
    /// 円
    /// </summary>
    public sealed record CircleGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "circle";

        /// <summary>
        /// 中心 [X, Y]
        /// </summary>
        [JsonPropertyName("center")]
        public IReadOnlyList<double> Center { get; init; } = default!;

        /// <summary>
        /// 半径。0 より大きい
        /// </summary>
        [JsonPropertyName("radius")]
        public double Radius { get; init; }
    }

    /// <summary>
    /// 円弧。始まりの角度から終わりの角度へ、反時計回りにたどる（ハッチングの境界の辺では counterclockwise が偽のとき時計回り）
    /// </summary>
    public sealed record ArcGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "arc";

        /// <summary>
        /// 中心 [X, Y]
        /// </summary>
        [JsonPropertyName("center")]
        public IReadOnlyList<double> Center { get; init; } = default!;

        /// <summary>
        /// 半径。0 より大きい
        /// </summary>
        [JsonPropertyName("radius")]
        public double Radius { get; init; }

        /// <summary>
        /// 始まりの角度（度）
        /// </summary>
        [JsonPropertyName("start_angle")]
        public double StartAngle { get; init; }

        /// <summary>
        /// 終わりの角度（度）
        /// </summary>
        [JsonPropertyName("end_angle")]
        public double EndAngle { get; init; }

        /// <summary>
        /// 反時計回りにたどるか。省けば真。ハッチングの境界の辺が時計回りのときだけ偽を返す。apply では真または省略だけを受ける。マイナーバージョン 125 から
        /// </summary>
        [JsonPropertyName("counterclockwise")]
        public bool? Counterclockwise { get; init; }
    }

    /// <summary>
    /// 楕円か楕円の弧。始まりの角度から終わりの角度へ、反時計回りにたどる（ハッチングの境界の辺では counterclockwise が偽のとき時計回り）。閉じた楕円は 0 度から 360 度。マイナーバージョン 11 から
    /// </summary>
    public sealed record EllipseGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "ellipse";

        /// <summary>
        /// 中心 [X, Y]
        /// </summary>
        [JsonPropertyName("center")]
        public IReadOnlyList<double> Center { get; init; } = default!;

        /// <summary>
        /// 長軸の端の点 [X, Y]。中心と違う点
        /// </summary>
        [JsonPropertyName("major")]
        public IReadOnlyList<double> Major { get; init; } = default!;

        /// <summary>
        /// 短軸の長軸に対する比。0 より大きく 1 以下
        /// </summary>
        [JsonPropertyName("ratio")]
        public double Ratio { get; init; }

        /// <summary>
        /// 始まりの角度（度）。楕円を円に引き延ばしたときの角度
        /// </summary>
        [JsonPropertyName("start_angle")]
        public double StartAngle { get; init; }

        /// <summary>
        /// 終わりの角度（度）。楕円を円に引き延ばしたときの角度
        /// </summary>
        [JsonPropertyName("end_angle")]
        public double EndAngle { get; init; }

        /// <summary>
        /// 反時計回りにたどるか。省けば真。ハッチングの境界の辺が時計回りのときだけ偽を返す。apply では真または省略だけを受ける。マイナーバージョン 125 から
        /// </summary>
        [JsonPropertyName("counterclockwise")]
        public bool? Counterclockwise { get; init; }
    }

    /// <summary>
    /// クロソイド（決定 0123）。原点（曲率が 0 の点）からの長さ s の点での接線の向きは、原点での向きから s²/2A² ラジアンだけ曲がる向きへ回る。entities の読み取り専用で、apply ではまだ書けない。マイナーバージョン 125 から
    /// </summary>
    public sealed record ClothoidGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "clothoid";

        /// <summary>
        /// 原点 [X, Y]
        /// </summary>
        [JsonPropertyName("origin")]
        public IReadOnlyList<double> Origin { get; init; } = default!;

        /// <summary>
        /// パラメーター A。0 より大きい
        /// </summary>
        [JsonPropertyName("parameter")]
        public double Parameter { get; init; }

        /// <summary>
        /// 原点での接線の向き（度）
        /// </summary>
        [JsonPropertyName("angle")]
        public double Angle { get; init; }

        /// <summary>
        /// 反時計回り（左）に曲がるか
        /// </summary>
        [JsonPropertyName("counterclockwise")]
        public bool Counterclockwise { get; init; }

        /// <summary>
        /// 原点からの始まりの長さ。原点より手前は負
        /// </summary>
        [JsonPropertyName("start")]
        public double Start { get; init; }

        /// <summary>
        /// 原点からの終わりの長さ。原点より手前は負
        /// </summary>
        [JsonPropertyName("end")]
        public double End { get; init; }
    }

    /// <summary>
    /// ラスター画像や外部アンダーレイ（PDF・DWF・DGN、決定 0114）。資源は参照名で返し、コアは外部ファイルを開かない。entities の読み取り専用で、apply ではまだ書けない。マイナーバージョン 125 から
    /// </summary>
    public sealed record UnderlayGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "underlay";

        /// <summary>
        /// 資源の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 元の参照名（ファイルのパスなど）。翻訳も正規化もしない
        /// </summary>
        [JsonPropertyName("path")]
        public string Path { get; init; } = default!;

        /// <summary>
        /// 資源の中のページなど。元の形式が持たなければ省く
        /// </summary>
        [JsonPropertyName("page")]
        public string? Page { get; init; }

        /// <summary>
        /// 置き方
        /// </summary>
        [JsonPropertyName("frame")]
        public JsonAny Frame { get; init; }

        /// <summary>
        /// 切り抜き。頂点は元の形式のアンダーレイの座標。切り抜かなければ省く
        /// </summary>
        [JsonPropertyName("clip")]
        public GeometryClip? Clip { get; init; }

        /// <summary>
        /// 表示するか
        /// </summary>
        [JsonPropertyName("visible")]
        public bool Visible { get; init; }
    }

    /// <summary>
    /// アンダーレイの資源の種類
    /// </summary>
    public static class UnderlayKind
    {
        /// <summary>image</summary>
        public const string Image = "image";
        /// <summary>pdf</summary>
        public const string Pdf = "pdf";
        /// <summary>dwf</summary>
        public const string Dwf = "dwf";
        /// <summary>dgn</summary>
        public const string Dgn = "dgn";
    }

    /// <summary>
    /// アンダーレイの置き方。kind の値で形が決まる
    /// </summary>
    public static class UnderlayFrame
    {
        /// <summary>タグのフィールドの名前</summary>
        public const string Tag = "kind";

        /// <summary>タグの値と、その形の型</summary>
        public static readonly IReadOnlyDictionary<string, global::System.Type> Variants = new Dictionary<string, global::System.Type>
        {
            ["pixels"] = typeof(UnderlayPixelsFrame),
            ["corners"] = typeof(UnderlayCornersFrame),
            ["scaled"] = typeof(UnderlayScaledFrame),
        };
    }

    /// <summary>
    /// 画素の格子。元の形式が持つ画素の数と、左下・右下・左上の角
    /// </summary>
    public sealed record UnderlayPixelsFrame
    {
        /// <summary>
        /// 置き方の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "pixels";

        /// <summary>
        /// 画素の数 [横, 縦]
        /// </summary>
        [JsonPropertyName("size")]
        public IReadOnlyList<double> Size { get; init; } = default!;

        /// <summary>
        /// 左下の角 [X, Y]
        /// </summary>
        [JsonPropertyName("origin")]
        public IReadOnlyList<double> Origin { get; init; } = default!;

        /// <summary>
        /// 右下の角 [X, Y]
        /// </summary>
        [JsonPropertyName("right")]
        public IReadOnlyList<double> Right { get; init; } = default!;

        /// <summary>
        /// 左上の角 [X, Y]
        /// </summary>
        [JsonPropertyName("top")]
        public IReadOnlyList<double> Top { get; init; } = default!;
    }

    /// <summary>
    /// 内容の全体を、左下・右下・左上の角の平行四辺形に収める置き方
    /// </summary>
    public sealed record UnderlayCornersFrame
    {
        /// <summary>
        /// 置き方の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "corners";

        /// <summary>
        /// 左下の角 [X, Y]
        /// </summary>
        [JsonPropertyName("origin")]
        public IReadOnlyList<double> Origin { get; init; } = default!;

        /// <summary>
        /// 右下の角 [X, Y]
        /// </summary>
        [JsonPropertyName("right")]
        public IReadOnlyList<double> Right { get; init; } = default!;

        /// <summary>
        /// 左上の角 [X, Y]
        /// </summary>
        [JsonPropertyName("top")]
        public IReadOnlyList<double> Top { get; init; } = default!;
    }

    /// <summary>
    /// 資源の内容の座標を、尺度・回転・移動で写す置き方
    /// </summary>
    public sealed record UnderlayScaledFrame
    {
        /// <summary>
        /// 置き方の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "scaled";

        /// <summary>
        /// 内容の原点を置く点 [X, Y]
        /// </summary>
        [JsonPropertyName("origin")]
        public IReadOnlyList<double> Origin { get; init; } = default!;

        /// <summary>
        /// 内容の 1 単位の X と Y の長さ [X, Y]
        /// </summary>
        [JsonPropertyName("scale")]
        public IReadOnlyList<double> Scale { get; init; } = default!;

        /// <summary>
        /// 回転（度、反時計回り）
        /// </summary>
        [JsonPropertyName("rotation")]
        public double Rotation { get; init; }
    }

    /// <summary>
    /// アンダーレイの切り抜き。vertices が 2 つなら向かい合う角の長方形
    /// </summary>
    public sealed record GeometryClip
    {
        /// <summary>
        /// 境界の頂点 [[X, Y], ...]
        /// </summary>
        [JsonPropertyName("vertices")]
        public IReadOnlyList<IReadOnlyList<double>> Vertices { get; init; } = default!;

        /// <summary>
        /// 境界の内側を隠すか
        /// </summary>
        [JsonPropertyName("inverted")]
        public bool Inverted { get; init; }
    }

    /// <summary>
    /// 頂点を結んだ折れ線。entities は一定の幅（width）と頂点ごとの幅（vertex_widths）も返す（マイナーバージョン 125 から）。apply の add は幅を持たない折れ線だけを受ける
    /// </summary>
    public sealed record PolylineGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "polyline";

        /// <summary>
        /// 頂点の [X, Y] の並び。apply では 2 つ以上
        /// </summary>
        [JsonPropertyName("points")]
        public IReadOnlyList<IReadOnlyList<double>> Points { get; init; } = default!;

        /// <summary>
        /// 頂点ごとの、次の頂点への弧の膨らみ（中心角の 4 分の 1 の正接。正は反時計回り）。points と同じ数。書かなければどれも 0
        /// </summary>
        [JsonPropertyName("bulges")]
        public IReadOnlyList<double>? Bulges { get; init; }

        /// <summary>
        /// 最後の頂点から最初の頂点へ結ぶ
        /// </summary>
        [JsonPropertyName("closed")]
        public bool Closed { get; init; }

        /// <summary>
        /// 一定の幅。幅を持たないときは省く。apply の add では書けず、replace では元と同じ値か省略だけを受ける。マイナーバージョン 125 から
        /// </summary>
        [JsonPropertyName("width")]
        public double? Width { get; init; }

        /// <summary>
        /// 頂点ごとの次の頂点までの始まりと終わりの幅 [[始端幅, 終端幅], ...]。幅を持たないときは省く。entities の読み取り専用。マイナーバージョン 125 から
        /// </summary>
        [JsonPropertyName("vertex_widths")]
        public IReadOnlyList<IReadOnlyList<double>>? VertexWidths { get; init; }
    }

    /// <summary>
    /// 1 点か 2 点の間に置く文字。置き換えるときは、位置合わせを元の値のままにし、書かない幅の倍率・斜体・反転も元の値を受け継ぐ。足すときは、2 点目がなければ書かない位置合わせを左の基準線にし、幅の倍率 1・斜体なし・反転なしにする
    /// </summary>
    public sealed record TextGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "text";

        /// <summary>
        /// 内容。1 行
        /// </summary>
        [JsonPropertyName("content")]
        public string Content { get; init; } = default!;

        /// <summary>
        /// 基点 [X, Y]。2 点の間に合わせる文字では 1 点目
        /// </summary>
        [JsonPropertyName("position")]
        public IReadOnlyList<double> Position { get; init; } = default!;

        /// <summary>
        /// 2 点の間に合わせる文字の 2 点目 [X, Y]。合わせ方（fit）と一緒に書く。置き換えでは、1 点に置く文字と 2 点の間に合わせる文字を入れ替えられない。マイナーバージョン 17 から
        /// </summary>
        [JsonPropertyName("end")]
        public IReadOnlyList<double>? End { get; init; }

        /// <summary>
        /// 2 点の間への合わせ方。2 点目（end）と一緒に書く。マイナーバージョン 17 から
        /// </summary>
        [JsonPropertyName("fit")]
        public string? Fit { get; init; }

        /// <summary>
        /// 1 点に置く文字の水平の位置合わせ。left のときは entities が省き、足すときも省けば left。2 点の間に合わせる文字には書けない。置き換えるときは元と同じ値だけを受ける。マイナーバージョン 69 から
        /// </summary>
        [JsonPropertyName("horizontal")]
        public string? Horizontal { get; init; }

        /// <summary>
        /// 1 点に置く文字の垂直の位置合わせ。baseline のときは entities が省き、足すときも省けば baseline。2 点の間に合わせる文字には書けない。置き換えるときは元と同じ値だけを受ける。マイナーバージョン 69 から
        /// </summary>
        [JsonPropertyName("vertical")]
        public string? Vertical { get; init; }

        /// <summary>
        /// 高さ。0 より大きい
        /// </summary>
        [JsonPropertyName("height")]
        public double Height { get; init; }

        /// <summary>
        /// 高さ（height）を用紙の mm で表すか。実寸の空間の文字が用紙の長さで高さを持つとき（JWW）、entities は真を返す。足す・置き換えるときに真を書けば、高さを用紙の mm として渡す。偽のときは entities が省き、省けば高さを点と同じ単位とする。マイナーバージョン 93 から
        /// </summary>
        [JsonPropertyName("height_on_paper")]
        public bool? HeightOnPaper { get; init; }

        /// <summary>
        /// 回転（度）。2 点の間に合わせる文字では、1 点目から 2 点目への向きと同じでなければならない
        /// </summary>
        [JsonPropertyName("rotation")]
        public double Rotation { get; init; }

        /// <summary>
        /// 幅の倍率。0 より大きい。1 のときは entities が省き、足すときも省けば 1、置き換えるときは省けば元の値を受け継ぐ。マイナーバージョン 69 から
        /// </summary>
        [JsonPropertyName("width_factor")]
        public double? WidthFactor { get; init; }

        /// <summary>
        /// 斜体の角度（度）。0 のときは entities が省き、足すときも省けば 0、置き換えるときは省けば元の値を受け継ぐ。マイナーバージョン 69 から
        /// </summary>
        [JsonPropertyName("oblique")]
        public double? Oblique { get; init; }

        /// <summary>
        /// 左右を裏返すか。偽のときは entities が省き、足すときも省けば偽、置き換えるときは省けば元の値を受け継ぐ。マイナーバージョン 69 から
        /// </summary>
        [JsonPropertyName("backward")]
        public bool? Backward { get; init; }

        /// <summary>
        /// 上下を反転するか。偽のときは entities が省き、足すときも省けば偽、置き換えるときは省けば元の値を受け継ぐ。マイナーバージョン 69 から
        /// </summary>
        [JsonPropertyName("upside_down")]
        public bool? UpsideDown { get; init; }

        /// <summary>
        /// 文字スタイルの元の名前。entities は返し、足すときは図面にある名前を指す（省けば Standard）。DXF に文字スタイルの定義がないときは Standard だけを受ける。置き換えるときは、省けば元の名前を保ち、DXF・DWG は定義のある別の文字スタイルも受ける。style_id と一緒に書くなら、同じ文字スタイルを指す。マイナーバージョン 12 から
        /// </summary>
        [JsonPropertyName("style")]
        public string? Style { get; init; }

        /// <summary>
        /// 文字スタイルの ID。tables が返したもの。entities は、名前で引いた文字スタイルの ID を返す。足す・置き換えるときは、名前の代わりに書ける（名前より先に使う）。同じ名前（大文字と小文字を区別しない）の項目が複数あれば書き戻せない。マイナーバージョン 23 から
        /// </summary>
        [JsonPropertyName("style_id")]
        public string? StyleId { get; init; }
    }

    /// <summary>
    /// 1 点に置く文字の水平の位置合わせ。middle は水平と垂直の両方を外形の中央に合わせる（DXF の 72 = 4）
    /// </summary>
    public static class TextHorizontal
    {
        /// <summary>left</summary>
        public const string Left = "left";
        /// <summary>center</summary>
        public const string Center = "center";
        /// <summary>right</summary>
        public const string Right = "right";
        /// <summary>middle</summary>
        public const string Middle = "middle";
    }

    /// <summary>
    /// 1 点に置く文字の垂直の位置合わせ
    /// </summary>
    public static class TextVertical
    {
        /// <summary>baseline</summary>
        public const string Baseline = "baseline";
        /// <summary>bottom</summary>
        public const string Bottom = "bottom";
        /// <summary>middle</summary>
        public const string Middle = "middle";
        /// <summary>top</summary>
        public const string Top = "top";
    }

    /// <summary>
    /// 2 点の間への合わせ方。aligned は縦横の比を保って高さも変え、fit は高さを保って幅だけを変える
    /// </summary>
    public static class TextFit
    {
        /// <summary>aligned</summary>
        public const string Aligned = "aligned";
        /// <summary>fit</summary>
        public const string Fit = "fit";
    }

    /// <summary>
    /// 書式つきの文字（DXF の MTEXT）。置き換えるときは、枠の高さ・書き進める向き・行送り・背景・高さの意味を元の値のままにする。足すときは、枠の高さなし・左から右・行送り 1 倍・背景なしにする。マイナーバージョン 13 から
    /// </summary>
    public sealed record FormattedTextGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "formatted_text";

        /// <summary>
        /// 内容。書式の符号（\P の改行など）を含めた、元の形式の内容のまま
        /// </summary>
        [JsonPropertyName("content")]
        public string Content { get; init; } = default!;

        /// <summary>
        /// 基点 [X, Y]
        /// </summary>
        [JsonPropertyName("position")]
        public IReadOnlyList<double> Position { get; init; } = default!;

        /// <summary>
        /// 高さ。0 より大きい
        /// </summary>
        [JsonPropertyName("height")]
        public double Height { get; init; }

        /// <summary>
        /// 回転（度）
        /// </summary>
        [JsonPropertyName("rotation")]
        public double Rotation { get; init; }

        /// <summary>
        /// 基点に合わせる枠の位置
        /// </summary>
        [JsonPropertyName("attachment")]
        public string? Attachment { get; init; }

        /// <summary>
        /// 折り返す枠の幅。0 より大きい。書かなければ折り返さない
        /// </summary>
        [JsonPropertyName("width")]
        public double? Width { get; init; }

        /// <summary>
        /// 文字スタイルの元の名前。entities は返し、足すときは図面にある名前を指す（省けば Standard）。置き換えるときは、省けば元の名前を保ち、DXF・DWG は定義のある別の文字スタイルも受ける。style_id と一緒に書くなら、同じ文字スタイルを指す
        /// </summary>
        [JsonPropertyName("style")]
        public string? Style { get; init; }

        /// <summary>
        /// 文字スタイルの ID。tables が返したもの。entities は、名前で引いた文字スタイルの ID を返す。足す・置き換えるときは、名前の代わりに書ける（名前より先に使う）。同じ名前（大文字と小文字を区別しない）の項目が複数あれば書き戻せない。マイナーバージョン 23 から
        /// </summary>
        [JsonPropertyName("style_id")]
        public string? StyleId { get; init; }
    }

    /// <summary>
    /// スプライン（NURBS）。制御点で決まるもの（マイナーバージョン 15 から）と、フィット点で決まるもの（マイナーバージョン 18 から）がある。entities は制御点とフィット点の両方を持つスプラインや接線付きのスプラインもそのまま返す（マイナーバージョン 125 から）。apply は従来どおり制御点だけかフィット点だけ（非ゼロの接線）のスプラインを受け、置き換えでは両者を入れ替えない
    /// </summary>
    public sealed record SplineGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "spline";

        /// <summary>
        /// 次数。1 以上
        /// </summary>
        [JsonPropertyName("degree")]
        public uint Degree { get; init; }

        /// <summary>
        /// ノットの並び。周期的でなければ、制御点の数と次数と 1 の和の数。フィット点だけで決まるものは空
        /// </summary>
        [JsonPropertyName("knots")]
        public IReadOnlyList<double> Knots { get; init; } = default!;

        /// <summary>
        /// 制御点の [X, Y] の並び。次数より多い。フィット点だけで決まるものは空
        /// </summary>
        [JsonPropertyName("control")]
        public IReadOnlyList<IReadOnlyList<double>> Control { get; init; } = default!;

        /// <summary>
        /// 制御点ごとの重み。0 より大きい。有理のスプラインだけが持ち、書かなければ有理でない
        /// </summary>
        [JsonPropertyName("weights")]
        public IReadOnlyList<double>? Weights { get; init; }

        /// <summary>
        /// フィット点の [X, Y] の並び。apply では 2 つ以上で、ノットと制御点は空・重みなし。マイナーバージョン 18 から
        /// </summary>
        [JsonPropertyName("fit")]
        public IReadOnlyList<IReadOnlyList<double>>? Fit { get; init; }

        /// <summary>
        /// 始まりの接線の向き [X, Y]。apply ではフィット点で決まるスプラインの 0 でない向きだけを受ける。マイナーバージョン 18 から
        /// </summary>
        [JsonPropertyName("start_tangent")]
        public IReadOnlyList<double>? StartTangent { get; init; }

        /// <summary>
        /// 終わりの接線の向き [X, Y]。apply ではフィット点で決まるスプラインの 0 でない向きだけを受ける。マイナーバージョン 18 から
        /// </summary>
        [JsonPropertyName("end_tangent")]
        public IReadOnlyList<double>? EndTangent { get; init; }

        /// <summary>
        /// 閉じている
        /// </summary>
        [JsonPropertyName("closed")]
        public bool Closed { get; init; }

        /// <summary>
        /// 周期的
        /// </summary>
        [JsonPropertyName("periodic")]
        public bool Periodic { get; init; }
    }

    /// <summary>
    /// 寸法。種類（kind）ごとに、その種類の定義点のフィールドを持つ。測定値（measurement）は元の形式が保存した値で、定義点から測り直さない。寸法を描いた部品（ブロック）は形の値に含めない。置き換え（DXF と DWG の DIMENSION・対応する ARC_DIMENSION）では定義点と文字を書き直し、測定値を測り直して表示の部品を作り直す（マイナーバージョン 74 から。それまでは置き換えも change.edit.unsupported だった）。measurement は省くか元と同じ値を書く。通常寸法 7 種は対応する DXF・DWG に、弧長寸法は R2004 以降の対応形式に追加できる。DWG の弧長寸法には ARC_DIMENSION クラスが必要。マイナーバージョン 19 から
    /// </summary>
    public sealed record DimensionGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "dimension";

        /// <summary>
        /// 寸法の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 1 本目の補助線の点か、測る角度の 1 本目の線の点か、円弧の始めの点 [X, Y]。linear・aligned・angular・arc_length が持つ
        /// </summary>
        [JsonPropertyName("first")]
        public IReadOnlyList<double>? First { get; init; }

        /// <summary>
        /// 2 本目の補助線の点か、測る角度の 2 本目の線の点か、円弧の終わりの点 [X, Y]。linear・aligned・angular・arc_length が持つ
        /// </summary>
        [JsonPropertyName("second")]
        public IReadOnlyList<double>? Second { get; init; }

        /// <summary>
        /// 寸法線が通る点 [X, Y]。linear・aligned が持つ
        /// </summary>
        [JsonPropertyName("line")]
        public IReadOnlyList<double>? Line { get; init; }

        /// <summary>
        /// 測る向き（度）。linear が持つ
        /// </summary>
        [JsonPropertyName("rotation")]
        public double? Rotation { get; init; }

        /// <summary>
        /// 補助線の傾き（度）。傾けなければ 0。linear・aligned が持つ
        /// </summary>
        [JsonPropertyName("oblique")]
        public double? Oblique { get; init; }

        /// <summary>
        /// 角度の頂点 [X, Y]。angular が持つ
        /// </summary>
        [JsonPropertyName("vertex")]
        public IReadOnlyList<double>? Vertex { get; init; }

        /// <summary>
        /// 1 本目の線の始点と終点 [[X, Y], [X, Y]]。angular_lines が持つ
        /// </summary>
        [JsonPropertyName("first_line")]
        public IReadOnlyList<IReadOnlyList<double>>? FirstLine { get; init; }

        /// <summary>
        /// 2 本目の線の始点と終点 [[X, Y], [X, Y]]。angular_lines が持つ
        /// </summary>
        [JsonPropertyName("second_line")]
        public IReadOnlyList<IReadOnlyList<double>>? SecondLine { get; init; }

        /// <summary>
        /// 寸法の弧が通る点 [X, Y]。angular・angular_lines・arc_length が持つ
        /// </summary>
        [JsonPropertyName("arc")]
        public IReadOnlyList<double>? Arc { get; init; }

        /// <summary>
        /// 中心 [X, Y]。arc_length・radius が持つ
        /// </summary>
        [JsonPropertyName("center")]
        public IReadOnlyList<double>? Center { get; init; }

        /// <summary>
        /// 円の上の点 [X, Y]。radius・diameter が持つ
        /// </summary>
        [JsonPropertyName("chord")]
        public IReadOnlyList<double>? Chord { get; init; }

        /// <summary>
        /// chord と向かい合う円の上の点 [X, Y]。diameter が持つ
        /// </summary>
        [JsonPropertyName("opposite")]
        public IReadOnlyList<double>? Opposite { get; init; }

        /// <summary>
        /// 引出線の長さ。radius・diameter が持つ
        /// </summary>
        [JsonPropertyName("leader")]
        public double? Leader { get; init; }

        /// <summary>
        /// 原点 [X, Y]。ordinate が持つ
        /// </summary>
        [JsonPropertyName("origin")]
        public IReadOnlyList<double>? Origin { get; init; }

        /// <summary>
        /// 測る点 [X, Y]。ordinate が持つ
        /// </summary>
        [JsonPropertyName("feature")]
        public IReadOnlyList<double>? Feature { get; init; }

        /// <summary>
        /// 引出線の終点 [X, Y]。ordinate が持つ
        /// </summary>
        [JsonPropertyName("leader_end")]
        public IReadOnlyList<double>? LeaderEnd { get; init; }

        /// <summary>
        /// 測る座標の軸。ordinate が持つ
        /// </summary>
        [JsonPropertyName("axis")]
        public string? Axis { get; init; }

        /// <summary>
        /// 寸法値の文字の書き方
        /// </summary>
        [JsonPropertyName("label")]
        public string Label { get; init; } = default!;

        /// <summary>
        /// 利用者が書いた寸法値の文字の元の内容。label が override のときだけ持つ。測定値に置き換える符号（DXF の &lt;&gt;）と書式の符号もそのまま持つ
        /// </summary>
        [JsonPropertyName("content")]
        public string? Content { get; init; }

        /// <summary>
        /// 元の形式が保存した測定値。単位と倍率は measurement_key のフィールドに従う
        /// </summary>
        [JsonPropertyName("measurement")]
        public double? Measurement { get; init; }

        /// <summary>
        /// measurement の形式とフィールドを指すキー（DXF の DIMENSION の 42 なら dxf.DIMENSION.42）。measurement と一緒に持つ
        /// </summary>
        [JsonPropertyName("measurement_key")]
        public string? MeasurementKey { get; init; }

        /// <summary>
        /// 寸法値の文字の中央の点 [X, Y]。元の形式が持たなければ書かない
        /// </summary>
        [JsonPropertyName("text_position")]
        public IReadOnlyList<double>? TextPosition { get; init; }

        /// <summary>
        /// 寸法値の文字の回転（度）。寸法線に沿わせるなら書かない
        /// </summary>
        [JsonPropertyName("text_rotation")]
        public double? TextRotation { get; init; }

        /// <summary>
        /// 寸法スタイルの元の名前
        /// </summary>
        [JsonPropertyName("style")]
        public string Style { get; init; } = default!;

        /// <summary>
        /// 寸法スタイルの ID。tables が返したもの。名前で引いた寸法スタイルがなければ書かない。置き換えるときは、名前と同じ寸法スタイルを指す ID だけを受ける。マイナーバージョン 23 から
        /// </summary>
        [JsonPropertyName("style_id")]
        public string? StyleId { get; init; }
    }

    /// <summary>
    /// 引出線（DXF・DWG の LEADER、決定 0177）。注記（MTEXT など）は別の要素で、annotation がその ID を指す。置き換えるときは寸法スタイルと注記を変えず、経路・曲線か・矢印を書き直す。足すときの注記は、同じ空間か用紙の MTEXT だけを指せる（マイナーバージョン 36 から。それまでは注記を持てなかった）。DWG は置き換えと追加を書き戻すが、矢印のフラグを必ず持つので、arrow を書かない引出線は書けない（マイナーバージョン 36 から。それまでは R2004 までの置き換えだけ）。マイナーバージョン 31 から
    /// </summary>
    public sealed record LeaderGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "leader";

        /// <summary>
        /// 経路の頂点 [[X, Y], ...]。矢印の側から並べる。2 つ以上
        /// </summary>
        [JsonPropertyName("path")]
        public IReadOnlyList<IReadOnlyList<double>> Path { get; init; } = default!;

        /// <summary>
        /// 頂点を通る曲線で結ぶか。偽なら折れ線
        /// </summary>
        [JsonPropertyName("spline")]
        public bool Spline { get; init; }

        /// <summary>
        /// 始点に矢印を付けるか。書かなければ寸法スタイルに従う
        /// </summary>
        [JsonPropertyName("arrow")]
        public bool? Arrow { get; init; }

        /// <summary>
        /// 注記の要素の ID。同じ空間か用紙の要素で、entities が返したもの。注記がなければ書かない。置き換えるときは元と同じ ID だけを受ける。足すときは、同じ空間か用紙の書式つきの文字（MTEXT）を指す
        /// </summary>
        [JsonPropertyName("annotation")]
        public string? Annotation { get; init; }

        /// <summary>
        /// 寸法スタイルの元の名前。足すときは図面にある寸法スタイルの名前を指す。置き換えるときは元と同じ名前だけを受ける
        /// </summary>
        [JsonPropertyName("style")]
        public string Style { get; init; } = default!;

        /// <summary>
        /// 寸法スタイルの ID。tables が返したもの。entities は、名前で引いた寸法スタイルの ID を返す。足す・置き換えるときは、名前と同じ寸法スタイルを指す ID だけを受ける
        /// </summary>
        [JsonPropertyName("style_id")]
        public string? StyleId { get; init; }
    }

    /// <summary>
    /// 引出線つきの注記（DXF・DWG の MULTILEADER、決定 0185）。注記は形の中にあり、content と text・symbol で種類と中身を示す。置き換えるときは枝の線の頂点・集まる点・折れ曲がりだけを変えられ、ほかのフィールドは元の値のままにする。DXF だけが置き換えを書き戻し、枝と線の数と、集まる点と折れ曲がりの有無は元と同じでなければならない。足すことと DWG の書き戻しは、まだしない。マイナーバージョン 36 から
    /// </summary>
    public sealed record CalloutGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "callout";

        /// <summary>
        /// 枝。入力の順
        /// </summary>
        [JsonPropertyName("branches")]
        public IReadOnlyList<CalloutBranch> Branches { get; init; } = default!;

        /// <summary>
        /// 線の引き方
        /// </summary>
        [JsonPropertyName("path")]
        public string Path { get; init; } = default!;

        /// <summary>
        /// 線を注記に、水平の線（ランディング）でつなぐか
        /// </summary>
        [JsonPropertyName("landing")]
        public bool Landing { get; init; }

        /// <summary>
        /// 端部記号の大きさ
        /// </summary>
        [JsonPropertyName("arrow_size")]
        public double ArrowSize { get; init; }

        /// <summary>
        /// 大きさに掛ける倍率
        /// </summary>
        [JsonPropertyName("scale")]
        public double Scale { get; init; }

        /// <summary>
        /// 注記の種類
        /// </summary>
        [JsonPropertyName("content")]
        public string Content { get; init; } = default!;

        /// <summary>
        /// 注記の書式つきの文字の元の内容。content が text のときだけ持つ
        /// </summary>
        [JsonPropertyName("text")]
        public string? Text { get; init; }

        /// <summary>
        /// 注記の記号のブロックの名前。content が symbol のときだけ持つ
        /// </summary>
        [JsonPropertyName("symbol")]
        public string? Symbol { get; init; }
    }

    /// <summary>
    /// 引出線つきの注記の枝。何本かの線が 1 点に集まり、折れ曲がりで注記につながる
    /// </summary>
    public sealed record CalloutBranch
    {
        /// <summary>
        /// 線ごとの頂点 [[[X, Y], ...], ...]。矢印の側から並べ、集まる点は含めない。線ごとに 1 つ以上
        /// </summary>
        [JsonPropertyName("lines")]
        public IReadOnlyList<IReadOnlyList<IReadOnlyList<double>>> Lines { get; init; } = default!;

        /// <summary>
        /// 線が集まる点 [X, Y]。元の形式が持たなければ書かない
        /// </summary>
        [JsonPropertyName("end")]
        public IReadOnlyList<double>? End { get; init; }

        /// <summary>
        /// 集まる点から注記への折れ曲がり。なければ書かない
        /// </summary>
        [JsonPropertyName("dogleg")]
        public CalloutDogleg? Dogleg { get; init; }
    }

    /// <summary>
    /// 枝の折れ曲がり
    /// </summary>
    public sealed record CalloutDogleg
    {
        /// <summary>
        /// 向き [X, Y]。長さは意味を持たない
        /// </summary>
        [JsonPropertyName("direction")]
        public IReadOnlyList<double> Direction { get; init; } = default!;

        /// <summary>
        /// 長さ
        /// </summary>
        [JsonPropertyName("length")]
        public double Length { get; init; }
    }

    /// <summary>
    /// 引出線つきの注記の線の引き方。straight は折れ線、spline は頂点を通る曲線、hidden は線を描かない
    /// </summary>
    public static class CalloutPath
    {
        /// <summary>straight</summary>
        public const string Straight = "straight";
        /// <summary>spline</summary>
        public const string Spline = "spline";
        /// <summary>hidden</summary>
        public const string Hidden = "hidden";
    }

    /// <summary>
    /// 引出線つきの注記の中身の種類。none は注記を持たず、text は書式つきの文字、symbol は記号（バルーンなどの囲み）
    /// </summary>
    public static class CalloutContent
    {
        /// <summary>none</summary>
        public const string None = "none";
        /// <summary>text</summary>
        public const string Text = "text";
        /// <summary>symbol</summary>
        public const string Symbol = "symbol";
    }

    /// <summary>
    /// 表（DXF・DWG の ACAD_TABLE、決定 0113）。挿入点・行の向き・行の高さ・列の幅と、行ごとのセルの並びを持つ。表のスタイル・セルの書式・型のある値・表示の部品（ブロック）は形の値に含めない。置き換え（DXF の ACAD_TABLE）では、行と列の数・セルの結合・文字でないセル（記号）を変えず、挿入点・行の向き・行の高さ・列の幅・文字と空のセルの内容と回転を書き直し、表示の部品を作り直す。R2004 以降の DXF で Standard スタイルを使って追加できる。R2004 DWG では ACAD_TABLE クラスと読み取れる Standard 表スタイルのある図面に、未結合・無回転の文字と空のセルの表を追加できる。既存の対応する DWG 表ではセル文字・行高さ・列幅・向きの変更と平行移動も扱う。マイナーバージョン 74 から
    /// </summary>
    public sealed record TableGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "table";

        /// <summary>
        /// 挿入点 [X, Y]
        /// </summary>
        [JsonPropertyName("position")]
        public IReadOnlyList<double> Position { get; init; } = default!;

        /// <summary>
        /// 行の向き [X, Y]。0 でない
        /// </summary>
        [JsonPropertyName("direction")]
        public IReadOnlyList<double> Direction { get; init; } = default!;

        /// <summary>
        /// 上の行からの行の高さ。どれも 0 より大きい。1 つ以上
        /// </summary>
        [JsonPropertyName("row_heights")]
        public IReadOnlyList<double> RowHeights { get; init; } = default!;

        /// <summary>
        /// 左の列からの列の幅。どれも 0 より大きい。1 つ以上
        /// </summary>
        [JsonPropertyName("column_widths")]
        public IReadOnlyList<double> ColumnWidths { get; init; } = default!;

        /// <summary>
        /// 上の行から、行ごとに左の列から並べたセル。数は行の数と列の数の積
        /// </summary>
        [JsonPropertyName("cells")]
        public IReadOnlyList<TableCell> Cells { get; init; } = default!;
    }

    /// <summary>
    /// 表の 1 つのセル
    /// </summary>
    public sealed record TableCell
    {
        /// <summary>
        /// 中身の種類
        /// </summary>
        [JsonPropertyName("content")]
        public string Content { get; init; } = default!;

        /// <summary>
        /// 書式の符号を含む元の文字列。空でない。content が text のときだけ持つ
        /// </summary>
        [JsonPropertyName("text")]
        public string? Text { get; init; }

        /// <summary>
        /// 記号のブロックの名前。content が symbol のときだけ持つ
        /// </summary>
        [JsonPropertyName("symbol")]
        public string? Symbol { get; init; }

        /// <summary>
        /// 記号の定義の名前空間。dxf.block 以外の名前空間のときだけ返す。entities の読み取り専用。マイナーバージョン 125 から
        /// </summary>
        [JsonPropertyName("symbol_namespace")]
        public string? SymbolNamespace { get; init; }

        /// <summary>
        /// 結合して広げる列と行の数 [列, 行]。結合しなければ [1, 1]（省けば [1, 1]）
        /// </summary>
        [JsonPropertyName("span")]
        public IReadOnlyList<uint>? Span { get; init; }

        /// <summary>
        /// ほかのセルに結合されて覆われるか。偽のときは省ける
        /// </summary>
        [JsonPropertyName("covered")]
        public bool? Covered { get; init; }

        /// <summary>
        /// 文字か記号の回転。0 のときは省ける
        /// </summary>
        [JsonPropertyName("rotation")]
        public double? Rotation { get; init; }
    }

    /// <summary>
    /// 表のセルの中身の種類。empty は空、text は書式つきの文字、symbol は記号（ブロック）
    /// </summary>
    public static class TableCellContent
    {
        /// <summary>empty</summary>
        public const string Empty = "empty";
        /// <summary>text</summary>
        public const string Text = "text";
        /// <summary>symbol</summary>
        public const string Symbol = "symbol";
    }

    /// <summary>
    /// 点（決定 0160・0183）。marker がなければ文書の点の表し方（DXF・DWG の $PDMODE・$PDSIZE）に従う点で、DXF・DWG の POINT と JWW の記号でない点が当たる。marker があれば既定義のマーカーの点で、SFC の点マーカーと JWW の記号の点が当たる。置き換えるときは、描き方（marker があるか）を元のまま保つ。DXF・DWG は marker と construction を持つ点を書かず、JWW の記号でない点は角度 0 だけを、SXF は SFC の点マーカーだけを書く。マイナーバージョン 35 から
    /// </summary>
    public sealed record PointGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "point";

        /// <summary>
        /// 位置 [X, Y]
        /// </summary>
        [JsonPropertyName("position")]
        public IReadOnlyList<double> Position { get; init; } = default!;

        /// <summary>
        /// 回転（度）
        /// </summary>
        [JsonPropertyName("rotation")]
        public double Rotation { get; init; }

        /// <summary>
        /// 既定義のマーカー。書かなければ文書の点の表し方に従う
        /// </summary>
        [JsonPropertyName("marker")]
        public PointMarker? Marker { get; init; }

        /// <summary>
        /// 作図の補助の点（JWW の仮点）か。書かなければ偽
        /// </summary>
        [JsonPropertyName("construction")]
        public bool? Construction { get; init; }
    }

    /// <summary>
    /// 既定義のマーカーの表のキーと尺度。マーカーの形は、表示する側がキーから引く
    /// </summary>
    public sealed record PointMarker
    {
        /// <summary>
        /// マーカーの表の名前空間。sxf.marker（SFC の点マーカー）か jww.point（JWW の記号の点）
        /// </summary>
        [JsonPropertyName("namespace")]
        public string Namespace { get; init; } = default!;

        /// <summary>
        /// 名前空間の中の元のコード
        /// </summary>
        [JsonPropertyName("code")]
        public string Code { get; init; } = default!;

        /// <summary>
        /// 尺度
        /// </summary>
        [JsonPropertyName("scale")]
        public double Scale { get; init; }
    }

    /// <summary>
    /// 寸法の種類。linear は 2 点を測る向きに、aligned は 2 点を結ぶ向きに測った長さ。angular は頂点から 2 点へ向かう線の、angular_lines は 2 本の線のなす角度。arc_length は円弧の長さ。radius は半径、diameter は直径。ordinate は原点からの X か Y の座標
    /// </summary>
    public static class DimensionKind
    {
        /// <summary>linear</summary>
        public const string Linear = "linear";
        /// <summary>aligned</summary>
        public const string Aligned = "aligned";
        /// <summary>angular</summary>
        public const string Angular = "angular";
        /// <summary>angular_lines</summary>
        public const string AngularLines = "angular_lines";
        /// <summary>arc_length</summary>
        public const string ArcLength = "arc_length";
        /// <summary>radius</summary>
        public const string Radius = "radius";
        /// <summary>diameter</summary>
        public const string Diameter = "diameter";
        /// <summary>ordinate</summary>
        public const string Ordinate = "ordinate";
    }

    /// <summary>
    /// 座標の軸
    /// </summary>
    public static class DimensionAxis
    {
        /// <summary>x</summary>
        public const string X = "x";
        /// <summary>y</summary>
        public const string Y = "y";
    }

    /// <summary>
    /// 寸法値の文字の書き方。measurement は測定値を書き、override は利用者が書いた文字（content）を書き、hidden は書かない
    /// </summary>
    public static class DimensionLabel
    {
        /// <summary>measurement</summary>
        public const string Measurement = "measurement";
        /// <summary>override</summary>
        public const string Override = "override";
        /// <summary>hidden</summary>
        public const string Hidden = "hidden";
    }

    /// <summary>
    /// 記号（DXF・DWG のブロックの INSERT、JWW のブロック、SXF の作図部品など）。定義の点を、尺度・回転・移動の順に写す。切り抜きは形の値に含めない。entities は任意の定義の名前空間も返す（マイナーバージョン 125 から）。置き換えるときは切り抜きを元のままにし、属性は値だけを変えられる。属性を持つ記号の置く点・尺度・回転は変えない（属性ごと動かすなら transform を使う）。足すときは切り抜きを持たない。マイナーバージョン 14 から
    /// </summary>
    public sealed record SymbolGeometry
    {
        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("shape")]
        public string Shape { get; init; } = "symbol";

        /// <summary>
        /// 記号の定義（ブロック）の元の名前。足すときは図面にある定義の名前を指す
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 記号の定義の名前空間。dxf.block・jww.block・sxf.sfig 以外の名前空間のときだけ返す。entities の読み取り専用。マイナーバージョン 125 から
        /// </summary>
        [JsonPropertyName("namespace")]
        public string? Namespace { get; init; }

        /// <summary>
        /// 定義の基点を置く点 [X, Y]
        /// </summary>
        [JsonPropertyName("position")]
        public IReadOnlyList<double> Position { get; init; } = default!;

        /// <summary>
        /// X と Y の尺度 [X, Y]。0 でない。負なら反転する
        /// </summary>
        [JsonPropertyName("scale")]
        public IReadOnlyList<double> Scale { get; init; } = default!;

        /// <summary>
        /// 回転（度）
        /// </summary>
        [JsonPropertyName("rotation")]
        public double Rotation { get; init; }

        /// <summary>
        /// 格子に並べて置く列と行。書かなければ 1 つだけ置く
        /// </summary>
        [JsonPropertyName("grid")]
        public SymbolGrid? Grid { get; init; }

        /// <summary>
        /// 属性のタグと値。entities は記号の属性を入力の順に返す。足すときは、定義の属性の定義（値が決まったものを除く）から属性を作り、ここに書いたタグの値で既定の値を替える。タグは大文字と小文字を区別せず、重複を受けない。必要な属性を作れなければ失敗する。置き換えるときは、元と同じ数・順・タグを受け、値を変えた属性の ATTRIB の値を書き直す（表題欄の項目の書き換えなど）。書式つきの値（複数行の属性）を持つ属性の値は変えられない。マイナーバージョン 16 から。置き換えで値を変えるのはマイナーバージョン 21 から
        /// </summary>
        [JsonPropertyName("attributes")]
        public IReadOnlyList<SymbolAttribute>? Attributes { get; init; }
    }

    /// <summary>
    /// 記号の属性のタグと値
    /// </summary>
    public sealed record SymbolAttribute
    {
        /// <summary>
        /// 元のタグ
        /// </summary>
        [JsonPropertyName("tag")]
        public string Tag { get; init; } = default!;

        /// <summary>
        /// 値。1 行
        /// </summary>
        [JsonPropertyName("value")]
        public string Value { get; init; } = default!;
    }

    /// <summary>
    /// 記号を格子に並べる列と行。間隔は、記号を回転する前の向きに測る。置き換えるときは、列と行の数を変えない
    /// </summary>
    public sealed record SymbolGrid
    {
        /// <summary>
        /// 列の数。1 以上
        /// </summary>
        [JsonPropertyName("columns")]
        public uint Columns { get; init; }

        /// <summary>
        /// 行の数。1 以上。列と行がどちらも 1 の格子は持たない
        /// </summary>
        [JsonPropertyName("rows")]
        public uint Rows { get; init; }

        /// <summary>
        /// 列の間隔
        /// </summary>
        [JsonPropertyName("column_spacing")]
        public double ColumnSpacing { get; init; }

        /// <summary>
        /// 行の間隔
        /// </summary>
        [JsonPropertyName("row_spacing")]
        public double RowSpacing { get; init; }
    }

    /// <summary>
    /// 基点に合わせる枠の位置。entities は返し、足すときに書かなければ左上、置き換えるときに書かなければ元のまま
    /// </summary>
    public static class Attachment
    {
        /// <summary>top_left</summary>
        public const string TopLeft = "top_left";
        /// <summary>top_center</summary>
        public const string TopCenter = "top_center";
        /// <summary>top_right</summary>
        public const string TopRight = "top_right";
        /// <summary>middle_left</summary>
        public const string MiddleLeft = "middle_left";
        /// <summary>middle_center</summary>
        public const string MiddleCenter = "middle_center";
        /// <summary>middle_right</summary>
        public const string MiddleRight = "middle_right";
        /// <summary>bottom_left</summary>
        public const string BottomLeft = "bottom_left";
        /// <summary>bottom_center</summary>
        public const string BottomCenter = "bottom_center";
        /// <summary>bottom_right</summary>
        public const string BottomRight = "bottom_right";
    }

    /// <summary>
    /// 要素の形の種類（決定 0022）。point（点、決定 0160）はマイナーバージョン 32 から。それまで点は symbol だった
    /// </summary>
    public static class EntityKind
    {
        /// <summary>line</summary>
        public const string Line = "line";
        /// <summary>circle</summary>
        public const string Circle = "circle";
        /// <summary>curve</summary>
        public const string Curve = "curve";
        /// <summary>polyline</summary>
        public const string Polyline = "polyline";
        /// <summary>text</summary>
        public const string Text = "text";
        /// <summary>formatted_text</summary>
        public const string FormattedText = "formatted_text";
        /// <summary>dimension</summary>
        public const string Dimension = "dimension";
        /// <summary>leader</summary>
        public const string Leader = "leader";
        /// <summary>callout</summary>
        public const string Callout = "callout";
        /// <summary>table</summary>
        public const string Table = "table";
        /// <summary>underlay</summary>
        public const string Underlay = "underlay";
        /// <summary>symbol</summary>
        public const string Symbol = "symbol";
        /// <summary>hatch</summary>
        public const string Hatch = "hatch";
        /// <summary>point</summary>
        public const string Point = "point";
    }

    /// <summary>
    /// 開いた文書に、変更の一覧を当てて書き戻す（決定 0139・0156）。要素は、entities が返す ID とハッシュで指す。どれか 1 つでも当てられなければ、何も変えない。当てたら、文書を書き戻したものに替え、書き戻したファイルを blobs で返す。マイナーバージョン 7 から
    /// </summary>
    public sealed record ApplyRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "apply";

        /// <summary>
        /// 文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 読んだときの文書のハッシュ（drawing の hash）。書けば、今の文書と同じときだけ当てる
        /// </summary>
        [JsonPropertyName("hash")]
        public string? Hash { get; init; }

        /// <summary>
        /// 変更。並べた順に当てる
        /// </summary>
        [JsonPropertyName("edits")]
        public IReadOnlyList<JsonAny> Edits { get; init; } = default!;

        /// <summary>
        /// 書き戻すときの保存の仕方。省略時は full。マイナーバージョン 127 から
        /// </summary>
        [JsonPropertyName("save")]
        public string? Save { get; init; }
    }

    /// <summary>
    /// 図面の文書エンジンに編集を確定し、ファイルと文書ハッシュの生成を遅らせる。対象は DXF・DWG・JWW・SXF の文書エンジンが直接扱える編集。save_deferred でファイルを受け取れる。
    /// </summary>
    public sealed record ApplyDeferredRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "apply_deferred";

        /// <summary>
        /// 文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 読んだときの文書のハッシュ（drawing の hash）。書けば、今の文書と同じときだけ当てる
        /// </summary>
        [JsonPropertyName("hash")]
        public string? Hash { get; init; }

        /// <summary>
        /// 変更。並べた順に当てる
        /// </summary>
        [JsonPropertyName("edits")]
        public IReadOnlyList<JsonAny> Edits { get; init; } = default!;
    }

    /// <summary>
    /// 確定した編集の結果。文書ハッシュとファイルは保存を求めたときに返す。
    /// </summary>
    public sealed record ApplyDeferredResult
    {
        /// <summary>
        /// 変更ごとの結果。要求の edits と同じ順
        /// </summary>
        [JsonPropertyName("applied")]
        public IReadOnlyList<Applied> Applied { get; init; } = default!;

        /// <summary>
        /// true ならレコード位置から作る ID がずれる可能性があり、次に使う前に entities で確認する
        /// </summary>
        [JsonPropertyName("check_ids")]
        public bool CheckIds { get; init; }
    }

    /// <summary>
    /// 遅延を指定して編集した文書を、全体を保存する方式で書き出す。
    /// </summary>
    public sealed record SaveDeferredRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "save_deferred";

        /// <summary>
        /// 文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;
    }

    /// <summary>
    /// 保存した現在の文書。
    /// </summary>
    public sealed record SaveDeferredResult
    {
        /// <summary>
        /// 書き戻した文書のハッシュ。次の apply の前提条件に使う
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 保存したファイルの blob 番号
        /// </summary>
        [JsonPropertyName("blob")]
        public ulong Blob { get; init; }
    }

    /// <summary>
    /// apply の書き戻しの保存の仕方。full は全体を書く保存で、今までと同じバイト列を返す。compact は、DWG（R2007 を除く）を文書エンジンで当てるときだけ、後ろに足す保存で書く。変更・追加したオブジェクトを後ろに足し、変えないページは圧縮し直さないので、大きな図面で短い。blob と文書のハッシュは full と違うことがあり、読み直した図面モデル・ID・要素のハッシュ・診断は、出所と診断の場所のバイト範囲を除いて full と同じ。そのバイト範囲は、続く読み取りも含めて、返した blob のもの。ほかの形式と、文書エンジンで当てない DWG は full と同じ
    /// </summary>
    public static class ApplySave
    {
        /// <summary>full</summary>
        public const string Full = "full";
        /// <summary>compact</summary>
        public const string Compact = "compact";
    }

    /// <summary>
    /// 当てた変更の結果。書き戻したファイルは blobs の file で返す
    /// </summary>
    public sealed record ApplyResult
    {
        /// <summary>
        /// 変更ごとの結果。要求の edits と同じ順
        /// </summary>
        [JsonPropertyName("applied")]
        public IReadOnlyList<Applied> Applied { get; init; } = default!;

        /// <summary>
        /// 書き戻した文書のハッシュ。次の apply の前提条件に使う
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// true なら、変えていない要素の ID がずれた。キーを持たない形式（JWW）か、ハンドルを持たない DXF（R12 など）で、前の図形か表のレコードを除くか足したとき。ID を使う前に entities で読み直す。ずれないときは持たない。マイナーバージョン 30 から
        /// </summary>
        [JsonPropertyName("ids_shifted")]
        public bool? IdsShifted { get; init; }
    }

    /// <summary>
    /// 入力なしで空の文書を作り、開く。dxf は R2004 の DXF で、既定のレイヤとスタイル、空のモデル空間と Layout1 を持つ。ifc は IFC のひな形で、プロジェクト・長さとラジアンの単位・3 次元の Model の文脈と Body の下位の文脈を持つ（#395）。書いたファイルは blobs で返す。マイナーバージョン 83 から。ifc はマイナーバージョン 109 から
    /// </summary>
    public sealed record CreateRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "create";

        /// <summary>
        /// 作る形式の名前。dxf か ifc
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 作る文書の名前。既存の文書と重ねない
        /// </summary>
        [JsonPropertyName("to")]
        public string To { get; init; } = default!;

        /// <summary>
        /// 実寸の空間の長さの単位。省略すると millimeter。unknown は単位なしで、ifc では書けない
        /// </summary>
        [JsonPropertyName("unit")]
        public string? Unit { get; init; }

        /// <summary>
        /// IFC を書く設定。format が ifc のときに必須で、ほかの形式では書けない。マイナーバージョン 109 から
        /// </summary>
        [JsonPropertyName("ifc")]
        public IfcOutput? Ifc { get; init; }
    }

    /// <summary>
    /// 作った空の文書。書いたファイルは blobs の file で返す
    /// </summary>
    public sealed record CreateResult
    {
        /// <summary>
        /// 作った文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 書いた形式の名前
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 書いたファイルのハッシュ。apply の前提条件に使う
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 書いた要素の数。空なので 0
        /// </summary>
        [JsonPropertyName("elements")]
        public ulong Elements { get; init; }
    }

    /// <summary>
    /// 開いた文書から別の形式のファイルを作り、新しい文書として開く。図面からは DXF（対応する R2004 DWG の弧長寸法は共有オブジェクト表から、それ以外は図面モデルから。決定 0139・0206・0281）・SXF（P21）・JWW または SIMA（.sim）、土木モデル（J-LandXML・IFC4.3・SIMA）からは SIMA（.sim）、地理の領域モデルの文書（CityGML・基盤地図情報・拡張 DM・GeoJSON・SIMA・GeoTIFF）からは GeoJSON または SIMA（.sim）を書く。建物モデルの文書（IFC・ST-Bridge）からは、ifc で指定したバージョンの新しい IFC を書く（#395）。書き出しフック（with_lower・with_building_lower）を登録した形式プラグインも指定できる（#946）。書けないデータは種類ごとの件数を診断で返す。書いたファイルは blobs で返す。マイナーバージョン 41 から。geojson はマイナーバージョン 71 から。sima はマイナーバージョン 72 から。sxf・jww はマイナーバージョン 85 から。ifc はマイナーバージョン 109 から
    /// </summary>
    public sealed record ConvertRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "convert";

        /// <summary>
        /// 書く元の文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 書く形式の名前（capabilities の formats の id）。landxml（1.8）・xyz・las・dxf・sxf（P21）・jww・geojson・sima・ifc・stbridge（2.0.2）、または書き出しフックを登録したプラグインの形式。sxf・jww はマイナーバージョン 85 から
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 作る文書の名前
        /// </summary>
        [JsonPropertyName("to")]
        public string To { get; init; } = default!;

        /// <summary>
        /// J-LandXML Ver.1.8 を新しく作るときの必須情報。1.131 から
        /// </summary>
        [JsonPropertyName("landxml")]
        public LandxmlOutput? Landxml { get; init; }

        /// <summary>
        /// 点群を XYZ に書く設定。format が xyz のときに使う。1.128 から
        /// </summary>
        [JsonPropertyName("xyz")]
        public XyzOutput? Xyz { get; init; }

        /// <summary>
        /// 点群を非圧縮の LAS 1.4 に書く設定。format が las のときに使う。1.128 から
        /// </summary>
        [JsonPropertyName("las")]
        public LasOutput? Las { get; init; }

        /// <summary>
        /// IFC を書く設定。format が ifc のときに必須で、ほかの形式では書けない。マイナーバージョン 109 から
        /// </summary>
        [JsonPropertyName("ifc")]
        public IfcOutput? Ifc { get; init; }
    }

    /// <summary>
    /// 書いた文書。書いたファイルは blobs の file で返す
    /// </summary>
    public sealed record ConvertResult
    {
        /// <summary>
        /// 作った文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 書いた形式の名前
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 書いたファイルのハッシュ。apply の前提条件に使う
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 書いた要素の数。記号から離した属性の文字を含む
        /// </summary>
        [JsonPropertyName("elements")]
        public ulong Elements { get; init; }
    }

    /// <summary>
    /// 開いた文書を変換したときの忠実度と欠落を、convert と同じ書き手で見積もる。文書もファイルの blob も登録しない。図面から DXF・SXF（P21）・JWW、建物モデルの文書から IFC、および書き出しフック（with_lower・with_building_lower）を登録したプラグイン形式への変換に対応する。マイナーバージョン 66 から（SXF・JWW は 85 から、IFC は 109 から）
    /// </summary>
    public sealed record ConvertEstimateRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "convert_estimate";

        /// <summary>
        /// 書く元の文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 書く形式の名前（capabilities の formats の id）。landxml（1.8）・xyz・las・dxf・sxf（P21）・jww・ifc・stbridge（2.0.2）、または書き出しフックを登録したプラグインの形式
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 予定する文書の名前。convert と同じ条件で検査するが、名前を確保しない
        /// </summary>
        [JsonPropertyName("to")]
        public string To { get; init; } = default!;

        /// <summary>
        /// J-LandXML Ver.1.8 を新しく作るときの必須情報。1.131 から
        /// </summary>
        [JsonPropertyName("landxml")]
        public LandxmlOutput? Landxml { get; init; }

        /// <summary>
        /// 点群を XYZ に書く設定。format が xyz のときに使う。1.128 から
        /// </summary>
        [JsonPropertyName("xyz")]
        public XyzOutput? Xyz { get; init; }

        /// <summary>
        /// 点群を非圧縮の LAS 1.4 に書く設定。format が las のときに使う。1.128 から
        /// </summary>
        [JsonPropertyName("las")]
        public LasOutput? Las { get; init; }

        /// <summary>
        /// IFC を書く設定。format が ifc のときに必須で、ほかの形式では書けない。マイナーバージョン 109 から
        /// </summary>
        [JsonPropertyName("ifc")]
        public IfcOutput? Ifc { get; init; }

        /// <summary>
        /// 書き手と読み取り段階のそれぞれで返す明細の最大件数。省略時は 100。総数と全件集計はこの上限によらない
        /// </summary>
        [JsonPropertyName("limit")]
        public uint? Limit { get; init; }
    }

    /// <summary>
    /// プロジェクト名、事業段階、ファイルを作成する日と時刻。時計や入力ファイルの情報から補わない
    /// </summary>
    public sealed record LandxmlOutput
    {
        /// <summary>
        /// プロジェクト名
        /// </summary>
        [JsonPropertyName("project")]
        public string Project { get; init; } = default!;

        /// <summary>
        /// 事業段階（詳細設計など）
        /// </summary>
        [JsonPropertyName("project_phase")]
        public string ProjectPhase { get; init; } = default!;

        /// <summary>
        /// 作成日（YYYY-MM-DD）
        /// </summary>
        [JsonPropertyName("date")]
        public string Date { get; init; } = default!;

        /// <summary>
        /// 作成時刻（HH:MM:SS または HH:MM:SSZ）
        /// </summary>
        [JsonPropertyName("time")]
        public string Time { get; init; } = default!;
    }

    /// <summary>
    /// XYZ の書式。座標の並びは東・北・高さ
    /// </summary>
    public sealed record XyzOutput
    {
        /// <summary>
        /// 区切り文字。既定は comma
        /// </summary>
        [JsonPropertyName("delimiter")]
        public string? Delimiter { get; init; }

        /// <summary>
        /// 省略時は強度と色を両方持てば xyzirgb、ほかは xyz。指定した列が入力になければ失敗
        /// </summary>
        [JsonPropertyName("columns")]
        public string? Columns { get; init; }

        /// <summary>
        /// 座標の小数点以下の桁数。省略時は元の値に戻る桁数
        /// </summary>
        [JsonPropertyName("precision")]
        public uint? Precision { get; init; }

        /// <summary>
        /// 列名の行を先頭に書く。既定は false
        /// </summary>
        [JsonPropertyName("header")]
        public bool? Header { get; init; }
    }

    /// <summary>
    /// 座標・強度・色の列の並び
    /// </summary>
    public static class XyzColumns
    {
        /// <summary>xyz</summary>
        public const string Xyz = "xyz";
        /// <summary>xyzi</summary>
        public const string Xyzi = "xyzi";
        /// <summary>xyzrgb</summary>
        public const string Xyzrgb = "xyzrgb";
        /// <summary>xyzirgb</summary>
        public const string Xyzirgb = "xyzirgb";
    }

    /// <summary>
    /// XYZ の区切り文字
    /// </summary>
    public static class XyzDelimiter
    {
        /// <summary>comma</summary>
        public const string Comma = "comma";
        /// <summary>space</summary>
        public const string Space = "space";
        /// <summary>tab</summary>
        public const string Tab = "tab";
        /// <summary>semicolon</summary>
        public const string Semicolon = "semicolon";
    }

    /// <summary>
    /// LAS 1.4 の座標は (整数 × scale) + offset とする
    /// </summary>
    public sealed record LasOutput
    {
        /// <summary>
        /// 東・北・高さの正の倍率。既定は各 0.001
        /// </summary>
        [JsonPropertyName("scale")]
        public IReadOnlyList<double>? Scale { get; init; }

        /// <summary>
        /// 東・北・高さの原点。省略時は最初の点
        /// </summary>
        [JsonPropertyName("offset")]
        public IReadOnlyList<double>? Offset { get; init; }
    }

    /// <summary>
    /// 新しい IFC を書く設定（#395）。コアは時計を読まないので、時刻は呼び出し元が渡す
    /// </summary>
    public sealed record IfcOutput
    {
        /// <summary>
        /// 書くバージョン
        /// </summary>
        [JsonPropertyName("version")]
        public string Version { get; init; } = default!;

        /// <summary>
        /// ヘッダー（FILE_DESCRIPTION と FILE_NAME）の値。書かなければ空の値で書く
        /// </summary>
        [JsonPropertyName("header")]
        public IfcHeader? Header { get; init; }

        /// <summary>
        /// 所有履歴（IfcOwnerHistory）の値。ifc2x3 では必須。ifc4 からは書いたときだけ書く
        /// </summary>
        [JsonPropertyName("owner")]
        public IfcOwner? Owner { get; init; }

        /// <summary>
        /// GlobalId を導く名前空間。書かなければ、convert は元の IfcProject の GlobalId（なければ元の文書のハッシュ）、create は作る文書の名前を使う。元の文書のハッシュでない名前空間なら、元を一部直して書き直しても、直していない要素の GlobalId は変わらない
        /// </summary>
        [JsonPropertyName("namespace")]
        public string? Namespace { get; init; }
    }

    /// <summary>
    /// IFC のバージョン。ifc2x3 は IFC2X3 TC1、ifc4 は IFC4 ADD2 TC1、ifc4x3 は IFC4X3 ADD2
    /// </summary>
    public static class IfcVersion
    {
        /// <summary>ifc2x3</summary>
        public const string Ifc2x3 = "ifc2x3";
        /// <summary>ifc4</summary>
        public const string Ifc4 = "ifc4";
        /// <summary>ifc4x3</summary>
        public const string Ifc4x3 = "ifc4x3";
    }

    /// <summary>
    /// IFC のヘッダーの値。書かない値は空で書く
    /// </summary>
    public sealed record IfcHeader
    {
        /// <summary>
        /// FILE_DESCRIPTION に ViewDefinition [&lt;値&gt;] として書く MVD の名前。書かなければ書かない
        /// </summary>
        [JsonPropertyName("view_definition")]
        public string? ViewDefinition { get; init; }

        /// <summary>
        /// FILE_NAME の name
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// FILE_NAME の time_stamp。呼び出し元が書いた時刻
        /// </summary>
        [JsonPropertyName("time_stamp")]
        public string? TimeStamp { get; init; }

        /// <summary>
        /// FILE_NAME の author
        /// </summary>
        [JsonPropertyName("author")]
        public IReadOnlyList<string>? Author { get; init; }

        /// <summary>
        /// FILE_NAME の organization
        /// </summary>
        [JsonPropertyName("organization")]
        public IReadOnlyList<string>? Organization { get; init; }

        /// <summary>
        /// FILE_NAME の preprocessor_version
        /// </summary>
        [JsonPropertyName("preprocessor_version")]
        public string? PreprocessorVersion { get; init; }

        /// <summary>
        /// FILE_NAME の originating_system
        /// </summary>
        [JsonPropertyName("originating_system")]
        public string? OriginatingSystem { get; init; }

        /// <summary>
        /// FILE_NAME の authorization
        /// </summary>
        [JsonPropertyName("authorization")]
        public string? Authorization { get; init; }
    }

    /// <summary>
    /// 所有履歴の値
    /// </summary>
    public sealed record IfcOwner
    {
        /// <summary>
        /// 所有する人の IfcPerson の FamilyName
        /// </summary>
        [JsonPropertyName("person")]
        public string Person { get; init; } = default!;

        /// <summary>
        /// 所有する組織の IfcOrganization の Name
        /// </summary>
        [JsonPropertyName("organization")]
        public string Organization { get; init; } = default!;

        /// <summary>
        /// 作ったソフトの開発元の IfcOrganization の Name
        /// </summary>
        [JsonPropertyName("developer")]
        public string Developer { get; init; } = default!;

        /// <summary>
        /// 作ったソフトの名前（IfcApplication の ApplicationFullName）
        /// </summary>
        [JsonPropertyName("application")]
        public string Application { get; init; } = default!;

        /// <summary>
        /// 作ったソフトのバージョン（IfcApplication の Version）
        /// </summary>
        [JsonPropertyName("version")]
        public string Version { get; init; } = default!;

        /// <summary>
        /// 作ったソフトの識別子（IfcApplication の ApplicationIdentifier）
        /// </summary>
        [JsonPropertyName("identifier")]
        public string Identifier { get; init; } = default!;

        /// <summary>
        /// 作った日時。1970-01-01T00:00:00Z からの秒（IfcTimeStamp）
        /// </summary>
        [JsonPropertyName("created")]
        public long Created { get; init; }
    }

    /// <summary>
    /// 予定する変換の結果。元の文書・ID を保ち、ファイルの blob を返さない
    /// </summary>
    public sealed record ConvertEstimateResult
    {
        /// <summary>
        /// 予定する出力と忠実度の全件集計・上限付き明細
        /// </summary>
        [JsonPropertyName("estimate")]
        public ConversionEstimate Estimate { get; init; } = default!;
    }

    /// <summary>
    /// 実変換と同じ処理で準備した出力。doc と hash は未登録の予定値。元の入力・設定・予算が同じなら convert の値と一致する
    /// </summary>
    public sealed record ConversionEstimate
    {
        /// <summary>
        /// 予定する文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 予定する形式の名前
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 予定する出力バイト列のハッシュ。未登録なので apply の前提条件には使えない
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 予定する出力の要素数。記号から離す属性の文字を含む
        /// </summary>
        [JsonPropertyName("elements")]
        public ulong Elements { get; init; }

        /// <summary>
        /// 処理対象の出現数。同じ出所を持つ別の入力は別々に数え、診断の数では増やさない
        /// </summary>
        [JsonPropertyName("total")]
        public ulong Total { get; init; }

        /// <summary>
        /// 種類と忠実度ごとの全件集計
        /// </summary>
        [JsonPropertyName("counts")]
        public IReadOnlyList<ConversionCount> Counts { get; init; } = default!;

        /// <summary>
        /// 処理順の明細。limit 件まで返す
        /// </summary>
        [JsonPropertyName("details")]
        public IReadOnlyList<ConversionDetail> Details { get; init; } = default!;

        /// <summary>
        /// 明細の上限で返さなかった対象がある
        /// </summary>
        [JsonPropertyName("truncated")]
        public bool Truncated { get; init; }

        /// <summary>
        /// 入力の表の読み取りと lift 中の、集約前の診断発生記録。書き手の項目の集計には含めない。マイナーバージョン 67 から
        /// </summary>
        [JsonPropertyName("input_diagnostics")]
        public ConversionInputDiagnostics? InputDiagnostics { get; init; }
    }

    /// <summary>
    /// 読み取り段階の診断発生数。失った要素数ではなく、同じ要素の複数の診断もそれぞれ数える。忠実度を持たない診断も含む。open 時や書き手の診断は含まない
    /// </summary>
    public sealed record ConversionInputDiagnostics
    {
        /// <summary>
        /// 診断の発生件数の合計。max_places と limit によらない
        /// </summary>
        [JsonPropertyName("total")]
        public ulong Total { get; init; }

        /// <summary>
        /// 診断の code とカタログの group_by の値による全件集計。場所は持たず、値は最も早い入力位置の報告から取る
        /// </summary>
        [JsonPropertyName("counts")]
        public IReadOnlyList<Diagnostic> Counts { get; init; } = default!;

        /// <summary>
        /// 集約前の報告を入力位置順に limit 件まで返す。同じ位置は報告順。診断の場所は max_places で制限しない
        /// </summary>
        [JsonPropertyName("details")]
        public IReadOnlyList<ConversionInputDiagnostic> Details { get; init; } = default!;

        /// <summary>
        /// 明細の上限で返さなかった報告がある
        /// </summary>
        [JsonPropertyName("truncated")]
        public bool Truncated { get; init; }
    }

    /// <summary>
    /// 集約前の診断と、その場所と同じ順序の出所。種類や失った値は診断の code と params からたどる
    /// </summary>
    public sealed record ConversionInputDiagnostic
    {
        /// <summary>
        /// 集約前の診断。元の値と場所を保つ
        /// </summary>
        [JsonPropertyName("diagnostic")]
        public Diagnostic Diagnostic { get; init; } = default!;

        /// <summary>
        /// diagnostic.at と同じ順序のレコード・バイト範囲・ハンドル・インスタンス番号。ID は diagnostic.at にある
        /// </summary>
        [JsonPropertyName("sources")]
        public IReadOnlyList<Source> Sources { get; init; } = default!;
    }

    /// <summary>
    /// 処理対象の種類と忠実度ごとの集計
    /// </summary>
    public sealed record ConversionCount
    {
        /// <summary>
        /// 処理対象の種類のキー
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// その対象を移した結果の忠実度
        /// </summary>
        [JsonPropertyName("fidelity")]
        public string Fidelity { get; init; } = default!;

        /// <summary>
        /// 入力の出現数。1 つの入力が複数の出力になっても 1 件
        /// </summary>
        [JsonPropertyName("count")]
        public ulong Count { get; init; }

        /// <summary>
        /// この対象から書いた図形の数。表や参照だけを移した場合は 0
        /// </summary>
        [JsonPropertyName("output_elements")]
        public ulong OutputElements { get; init; }
    }

    /// <summary>
    /// 処理対象の出現 1 つ。複数の欠落の診断が出ても 1 件として数える
    /// </summary>
    public sealed record ConversionDetail
    {
        /// <summary>
        /// 処理対象の種類のキー
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// その対象を移した結果の忠実度
        /// </summary>
        [JsonPropertyName("fidelity")]
        public string Fidelity { get; init; } = default!;

        /// <summary>
        /// 値や参照を変えた理由のキー。text_height_meaning は文字高の意味、relocated_shape は形の値、style_default はスタイルの既定値、detached_attribute は属性の文字への分離、baked_view はビューの焼き込み、reference_dropped は参照の欠落
        /// </summary>
        [JsonPropertyName("reasons")]
        public IReadOnlyList<string> Reasons { get; init; } = default!;

        /// <summary>
        /// 元の要素の ID。持つ対象だけで返す
        /// </summary>
        [JsonPropertyName("id")]
        public string? Id { get; init; }

        /// <summary>
        /// 元の対象のレコード・バイト範囲・キー
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;

        /// <summary>
        /// この対象から書いた図形の数。表や参照だけを移した場合は 0
        /// </summary>
        [JsonPropertyName("output_elements")]
        public ulong OutputElements { get; init; }
    }

    /// <summary>
    /// 忠実度。`native` は元の値・参照を保持、`equivalent` は別の表現で同じ意味、`approximated` は近似、`drawn` は見た目だけ、`dropped` は欠落
    /// </summary>
    public static class ConversionFidelity
    {
        /// <summary>native</summary>
        public const string Native = "native";
        /// <summary>equivalent</summary>
        public const string Equivalent = "equivalent";
        /// <summary>approximated</summary>
        public const string Approximated = "approximated";
        /// <summary>drawn</summary>
        public const string Drawn = "drawn";
        /// <summary>dropped</summary>
        public const string Dropped = "dropped";
    }

    /// <summary>
    /// 当てた変更 1 つの結果
    /// </summary>
    public sealed record Applied
    {
        /// <summary>
        /// 変えた要素（レイヤの変更では、そのレイヤ）の、書き戻した後の ID。除いたときと、ID を決められないときは持たない
        /// </summary>
        [JsonPropertyName("id")]
        public string? Id { get; init; }

        /// <summary>
        /// 変えた要素（レイヤ）の、書き戻した後のハッシュ。id があるときに持つ
        /// </summary>
        [JsonPropertyName("hash")]
        public string? Hash { get; init; }
    }

    /// <summary>
    /// 要素 1 つへの変更。kind の値で形が決まる
    /// </summary>
    public static class Edit
    {
        /// <summary>タグのフィールドの名前</summary>
        public const string Tag = "kind";

        /// <summary>タグの値と、その形の型</summary>
        public static readonly IReadOnlyDictionary<string, global::System.Type> Variants = new Dictionary<string, global::System.Type>
        {
            ["restyle"] = typeof(RestyleEdit),
            ["transform"] = typeof(TransformEdit),
            ["copy"] = typeof(CopyEdit),
            ["remove"] = typeof(RemoveEdit),
            ["replace"] = typeof(ReplaceEdit),
            ["add"] = typeof(AddEdit),
            ["layer"] = typeof(LayerEdit),
            ["add_layer"] = typeof(AddLayerEdit),
            ["add_symbol"] = typeof(AddSymbolEdit),
            ["remove_layer"] = typeof(RemoveLayerEdit),
            ["text_style"] = typeof(TextStyleEdit),
            ["add_text_style"] = typeof(AddTextStyleEdit),
            ["remove_text_style"] = typeof(RemoveTextStyleEdit),
            ["line_type"] = typeof(LineTypeEdit),
            ["add_line_type"] = typeof(AddLineTypeEdit),
            ["remove_line_type"] = typeof(RemoveLineTypeEdit),
            ["dimension_style"] = typeof(DimensionStyleEdit),
            ["add_dimension_style"] = typeof(AddDimensionStyleEdit),
            ["remove_dimension_style"] = typeof(RemoveDimensionStyleEdit),
            ["point_style"] = typeof(PointStyleEdit),
        };
    }

    /// <summary>
    /// 要素のレイヤ・色・線種・線種の倍率・線幅のうち、書いたものだけを変える。形は変えない。RGB の色は、DXF と DWG の R2004 から、線幅は R2000 から書ける（DWG の今ある図形のレイヤ・線種・線幅・RGB の色は、決定 0293 から変えられる）
    /// </summary>
    public sealed record RestyleEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "restyle";

        /// <summary>
        /// 変える要素の ID。entities が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの要素のハッシュ。entities が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// レイヤの元の名前。図面にあるレイヤで、名前が 1 つに決まるもの。layer_id と一緒には書かない
        /// </summary>
        [JsonPropertyName("layer")]
        public string? Layer { get; init; }

        /// <summary>
        /// レイヤの ID。tables が返したもの。同じ名前の項目が複数あるときは書き戻せない。マイナーバージョン 8 から
        /// </summary>
        [JsonPropertyName("layer_id")]
        public string? LayerId { get; init; }

        /// <summary>
        /// 色
        /// </summary>
        [JsonPropertyName("color")]
        public ColorChange? Color { get; init; }

        /// <summary>
        /// 線種
        /// </summary>
        [JsonPropertyName("line_type")]
        public LineTypeChange? LineType { get; init; }

        /// <summary>
        /// 要素の線種の倍率
        /// </summary>
        [JsonPropertyName("line_type_scale")]
        public double? LineTypeScale { get; init; }

        /// <summary>
        /// 線幅
        /// </summary>
        [JsonPropertyName("line_weight")]
        public LineWeightChange? LineWeight { get; init; }
    }

    /// <summary>
    /// 要素を、アフィン変換で動かす。AutoCAD の系統では、図形とともに動く XDATA と記号の属性も同じ変換で直す。変換した形を元の種類で表せなければ当てない
    /// </summary>
    public sealed record TransformEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "transform";

        /// <summary>
        /// 動かす要素の ID。entities が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの要素のハッシュ。entities が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// [a, b, c, d, e, f]。要素の空間か用紙の点 (x, y) を (a x + b y + c, d x + e y + f) に写す
        /// </summary>
        [JsonPropertyName("matrix")]
        public IReadOnlyList<double> Matrix { get; init; } = default!;
    }

    /// <summary>
    /// 要素を複写し、写しをアフィン変換で動かす。元の要素は変えない。写しは、元のレイヤ・色・線種・線種の倍率・線幅・透過性と形式固有の値（AutoCAD の系統の XDATA、JWW のフラグ・文字種・字間、SXF の文字幅・字間など）を保ち、図形とともに動く XDATA と記号の属性も同じ変換で直す。DXF の寸法・表は新しい匿名ブロックを作る。place で配置先の空間・用紙を、from_doc で複写元の文書を指定でき（マイナーバージョン 110 から）、単位・画層・線種・文字スタイル・寸法スタイル・記号定義・APPID の対応と名前の衝突を確かめる。保てない値・参照・対応を持つ要素は change.copy.unsupported で全体を拒む。applied は写しの ID とハッシュを返す。マイナーバージョン 100 から
    /// </summary>
    public sealed record CopyEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "copy";

        /// <summary>
        /// 複写する要素の ID。entities が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの要素のハッシュ。entities が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// [a, b, c, d, e, f]。写しの点 (x, y) を (a x + b y + c, d x + e y + f) に写す。元の位置に写すなら [1, 0, 0, 0, 1, 0]
        /// </summary>
        [JsonPropertyName("matrix")]
        public IReadOnlyList<double> Matrix { get; init; } = default!;

        /// <summary>
        /// 配置先の空間か用紙の ID。省けば元の要素と同じ場所 ID。マイナーバージョン 110 から
        /// </summary>
        [JsonPropertyName("place")]
        public string? Place { get; init; }

        /// <summary>
        /// 複写元の文書の名前。open で作ったもの。省けば doc と同じ文書。マイナーバージョン 110 から
        /// </summary>
        [JsonPropertyName("from_doc")]
        public string? FromDoc { get; init; }
    }

    /// <summary>
    /// 要素を除く
    /// </summary>
    public sealed record RemoveEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "remove";

        /// <summary>
        /// 除く要素の ID。entities が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの要素のハッシュ。entities が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;
    }

    /// <summary>
    /// 要素の形を、渡す値で置き換える。形の種類は変えない。レイヤと線のスタイルは変えない。DXF・DWG の文字と書式つきの文字は、定義のある文字スタイルへ指し替えられる。マイナーバージョン 10 から
    /// </summary>
    public sealed record ReplaceEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "replace";

        /// <summary>
        /// 置き換える要素の ID。entities が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの要素のハッシュ。entities が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 新しい形。entities の geometry と同じ種類
        /// </summary>
        [JsonPropertyName("geometry")]
        public JsonAny Geometry { get; init; }
    }

    /// <summary>
    /// 空間か用紙に要素を足す。書かない色・線種・線幅はレイヤに従う。JWW と SXF の図形は色・線種・線幅を自分で持ち、レイヤかブロックに従う値を持たないので、JWW は色と線種を書き（点は色だけ）、SXF は色・線種・線幅を書く（点マーカーは色だけ）。書かないか、レイヤかブロックに従う値なら change.style.unsupported で断る。JWW の書かないかレイヤに従う線幅は、ペンの印刷の線幅に従う。足せる形は、形の値のどの種類も。マイナーバージョン 10 から
    /// </summary>
    public sealed record AddEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add";

        /// <summary>
        /// 足す先の空間か用紙の ID（space/0・sheet/h22 など）。entities の ID の先頭の部分。マイナーバージョン 31 から、記号の定義の空間（space/h1F など）も指せる（決定 0177）
        /// </summary>
        [JsonPropertyName("place")]
        public string Place { get; init; } = default!;

        /// <summary>
        /// レイヤの元の名前。図面にあるレイヤで、名前が 1 つに決まるもの。layer_id と一緒には書かない。どちらも書かなければレイヤ 0
        /// </summary>
        [JsonPropertyName("layer")]
        public string? Layer { get; init; }

        /// <summary>
        /// レイヤの ID。tables が返したもの
        /// </summary>
        [JsonPropertyName("layer_id")]
        public string? LayerId { get; init; }

        /// <summary>
        /// 色。SXF と JWW はレイヤに従う色を書けないので、書く。SXF は、sxf の番号か、利用者定義色と同じ RGB を受ける。JWW は、jww の番号（0〜9 と、バージョン 420 からの拡張色 100〜356）か、ペン 1〜9 と、バージョン 420 からの 100〜356 のどれかと同じ RGB を受ける。書かないか、受けられない色なら断る。マイナーバージョン 29 から
        /// </summary>
        [JsonPropertyName("color")]
        public ColorChange? Color { get; init; }

        /// <summary>
        /// 線種。マイナーバージョン 29 から
        /// </summary>
        [JsonPropertyName("line_type")]
        public LineTypeChange? LineType { get; init; }

        /// <summary>
        /// 線幅。マイナーバージョン 29 から
        /// </summary>
        [JsonPropertyName("line_weight")]
        public LineWeightChange? LineWeight { get; init; }

        /// <summary>
        /// 足す形
        /// </summary>
        [JsonPropertyName("geometry")]
        public JsonAny Geometry { get; init; }
    }

    /// <summary>
    /// レイヤの名前・状態・色・線種・線幅のうち、書いたものだけを変える（決定 0162）。DXF は、名前を変えると、図形と今のレイヤ（$CLAYER）も新しい名前で指す。DWG の真の色は R2004 から書ける（今あるレイヤの線種と真の色は、決定 0293 から変えられる）。マイナーバージョン 22 から
    /// </summary>
    public sealed record LayerEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "layer";

        /// <summary>
        /// 変えるレイヤの ID。tables が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときのレイヤのハッシュ。tables が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 新しい名前。ほかのレイヤと重ならず（大文字と小文字を区別しない）、&lt; &gt; / \ " : ; ? * | = ` を含まないもの。0 と Defpoints の名前は変えられない
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 表示する。凍結するなら偽
        /// </summary>
        [JsonPropertyName("visible")]
        public bool? Visible { get; init; }

        /// <summary>
        /// 印刷する
        /// </summary>
        [JsonPropertyName("printable")]
        public bool? Printable { get; init; }

        /// <summary>
        /// 編集できる（ロックしない）
        /// </summary>
        [JsonPropertyName("editable")]
        public bool? Editable { get; init; }

        /// <summary>
        /// 凍結する
        /// </summary>
        [JsonPropertyName("frozen")]
        public bool? Frozen { get; init; }

        /// <summary>
        /// 色。aci が要る。inherit は書けない
        /// </summary>
        [JsonPropertyName("color")]
        public ColorChange? Color { get; init; }

        /// <summary>
        /// 線種。name か id で指す。inherit は書けない
        /// </summary>
        [JsonPropertyName("line_type")]
        public LineTypeChange? LineType { get; init; }

        /// <summary>
        /// 線幅。mm か default。inherit は書けない
        /// </summary>
        [JsonPropertyName("line_weight")]
        public LineWeightChange? LineWeight { get; init; }
    }

    /// <summary>
    /// レイヤを除く（決定 0162）。要素・ほかのオブジェクト・今のレイヤ（$CLAYER）が指すレイヤと、0・Defpoints・外部参照に依るレイヤは除けない。同じ apply の要素の変更が指すレイヤも除けない。後ろにハンドルのないレイヤがあれば、その ID が変わるので除けない。除いたレイヤより後ろのレイヤと、その上の要素のハッシュは変わるので、読み直す。マイナーバージョン 24 から
    /// </summary>
    public sealed record RemoveLayerEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "remove_layer";

        /// <summary>
        /// 除くレイヤの ID。tables が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときのレイヤのハッシュ。tables が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;
    }

    /// <summary>
    /// 文字スタイルの名前・フォント・高さ・幅の倍率・傾き・裏返し・上下反転・縦書きのうち、書いたものだけを変える（決定 0163）。DXF は、名前を変えると、文字と今の文字スタイル（$TEXTSTYLE）も新しい名前で指す。表の書式などの図形でないオブジェクトが名前で指す文字スタイルの名前は変えられない。マイナーバージョン 25 から
    /// </summary>
    public sealed record TextStyleEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "text_style";

        /// <summary>
        /// 変える文字スタイルの ID。tables が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの文字スタイルのハッシュ。tables が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 新しい名前。ほかの文字スタイルと重ならず（大文字と小文字を区別しない）、&lt; &gt; / \ " : ; ? * | = ` を含まないもの。Standard の名前は変えられない
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 主のフォント。形のファイル（shape）か、太字・斜体・文字集合・ピッチを持たない TrueType のファイル（named で、名前が .ttf・.ttc・.otf で終わるもの）。名前を空にすると除く。XDATA の書体の名前で指すフォントは変えられない
        /// </summary>
        [JsonPropertyName("font")]
        public Font? Font { get; init; }

        /// <summary>
        /// 大きいフォント。形のファイル（shape）だけ。名前を空にすると除く
        /// </summary>
        [JsonPropertyName("big_font")]
        public Font? BigFont { get; init; }

        /// <summary>
        /// 決まった高さ。文書の単位。0 なら決めない。負の数は書けない
        /// </summary>
        [JsonPropertyName("height")]
        public double? Height { get; init; }

        /// <summary>
        /// 幅の倍率。正の数
        /// </summary>
        [JsonPropertyName("width")]
        public double? Width { get; init; }

        /// <summary>
        /// 傾き（度）。-85 から 85 まで
        /// </summary>
        [JsonPropertyName("oblique")]
        public double? Oblique { get; init; }

        /// <summary>
        /// 左右を裏返す
        /// </summary>
        [JsonPropertyName("backward")]
        public bool? Backward { get; init; }

        /// <summary>
        /// 上下を反転する
        /// </summary>
        [JsonPropertyName("upside_down")]
        public bool? UpsideDown { get; init; }

        /// <summary>
        /// 縦書き
        /// </summary>
        [JsonPropertyName("vertical")]
        public bool? Vertical { get; init; }
    }

    /// <summary>
    /// 文字スタイルを足す（決定 0163）。書かないフィールドは Standard と同じ。同じ apply の後ろの文字の追加・置き換えから、足した文字スタイルを名前で指せる。マイナーバージョン 25 から
    /// </summary>
    public sealed record AddTextStyleEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_text_style";

        /// <summary>
        /// 名前。text_style の name と同じ決まり
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 主のフォント。形のファイル（shape）か、太字・斜体・文字集合・ピッチを持たない TrueType のファイル（named で、名前が .ttf・.ttc・.otf で終わるもの）。名前を空にすると除く。XDATA の書体の名前で指すフォントは変えられない
        /// </summary>
        [JsonPropertyName("font")]
        public Font? Font { get; init; }

        /// <summary>
        /// 大きいフォント。形のファイル（shape）だけ。名前を空にすると除く
        /// </summary>
        [JsonPropertyName("big_font")]
        public Font? BigFont { get; init; }

        /// <summary>
        /// 決まった高さ。文書の単位。0 なら決めない。負の数は書けない
        /// </summary>
        [JsonPropertyName("height")]
        public double? Height { get; init; }

        /// <summary>
        /// 幅の倍率。正の数
        /// </summary>
        [JsonPropertyName("width")]
        public double? Width { get; init; }

        /// <summary>
        /// 傾き（度）。-85 から 85 まで
        /// </summary>
        [JsonPropertyName("oblique")]
        public double? Oblique { get; init; }

        /// <summary>
        /// 左右を裏返す
        /// </summary>
        [JsonPropertyName("backward")]
        public bool? Backward { get; init; }

        /// <summary>
        /// 上下を反転する
        /// </summary>
        [JsonPropertyName("upside_down")]
        public bool? UpsideDown { get; init; }

        /// <summary>
        /// 縦書き
        /// </summary>
        [JsonPropertyName("vertical")]
        public bool? Vertical { get; init; }
    }

    /// <summary>
    /// 文字スタイルを除く（決定 0163）。要素・表の書式や寸法スタイルなどのほかのオブジェクト・今の文字スタイル（$TEXTSTYLE）が指すものと、Standard・外部参照に依るものは除けない。同じ apply で足す要素が指すものも除けない。後ろにハンドルのない文字スタイルがあれば、その ID が変わるので除けない。マイナーバージョン 25 から
    /// </summary>
    public sealed record RemoveTextStyleEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "remove_text_style";

        /// <summary>
        /// 除く文字スタイルの ID。tables が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの文字スタイルのハッシュ。tables が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;
    }

    /// <summary>
    /// 線種の名前・説明・線と間の長さの列のうち、書いたものだけを変える（決定 0164）。DXF は、名前を変えると、要素・レイヤと今の線種（$CELTYPE）も新しい名前で指す。マルチラインスタイルなどの図形でないオブジェクトが名前で指す線種の名前は変えられない。形か文字を添える線種と DWG の線種は、列の要素の数を変えられない。マイナーバージョン 26 から
    /// </summary>
    public sealed record LineTypeEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "line_type";

        /// <summary>
        /// 変える線種の ID。tables が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの線種のハッシュ。tables が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 新しい名前。ほかの線種と重ならず（大文字と小文字を区別しない）、&lt; &gt; / \ " : ; ? * | = ` を含まないもの。ByLayer・ByBlock・Continuous と外部参照に依る線種の名前は変えられない
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 説明
        /// </summary>
        [JsonPropertyName("description")]
        public string? Description { get; init; }

        /// <summary>
        /// 線と間の長さの列。文書の単位。正は線、負は間、0 は点
        /// </summary>
        [JsonPropertyName("pattern")]
        public IReadOnlyList<double>? Pattern { get; init; }
    }

    /// <summary>
    /// 線種を足す（決定 0164）。書かないフィールドは Continuous と同じ。同じ apply の後ろの要素とレイヤの変更から、足した線種を名前で指せる。マイナーバージョン 26 から
    /// </summary>
    public sealed record AddLineTypeEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_line_type";

        /// <summary>
        /// 名前。line_type の name と同じ決まり
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 説明
        /// </summary>
        [JsonPropertyName("description")]
        public string? Description { get; init; }

        /// <summary>
        /// 線と間の長さの列。文書の単位。正は線、負は間、0 は点
        /// </summary>
        [JsonPropertyName("pattern")]
        public IReadOnlyList<double>? Pattern { get; init; }
    }

    /// <summary>
    /// 線種を除く（決定 0164）。要素・レイヤ・マルチラインスタイルなどのほかのオブジェクト・今の線種（$CELTYPE）が指すものと、ByLayer・ByBlock・Continuous・外部参照に依るものは除けない。同じ apply で足す・変える要素とレイヤが指すものも除けない。後ろにハンドルのない線種があれば、その ID が変わるので除けない。マイナーバージョン 26 から
    /// </summary>
    public sealed record RemoveLineTypeEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "remove_line_type";

        /// <summary>
        /// 除く線種の ID。tables が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの線種のハッシュ。tables が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;
    }

    /// <summary>
    /// 寸法スタイルの名前・端部記号・その大きさ・斜線・倍率のうち、書いたものだけを変える（決定 0165）。DXF は、名前を変えると、寸法・引出線・公差と今の寸法スタイル（$DIMSTYLE）も新しい名前で指す。図形でないオブジェクトが名前で指す寸法スタイルの名前は変えられない。マイナーバージョン 27 から
    /// </summary>
    public sealed record DimensionStyleEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "dimension_style";

        /// <summary>
        /// 変える寸法スタイルの ID。tables が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの寸法スタイルのハッシュ。tables が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 新しい名前。ほかの寸法スタイルと重ならず（大文字と小文字を区別しない）、$ と &lt; &gt; / \ " : ; ? * | = ` を含まないもの。Standard・子の寸法スタイル（名前に $ を持つもの）・子を持つ寸法スタイル・外部参照に依る寸法スタイルの名前は変えられない
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 寸法線の 1 本目と 2 本目の補助線の側の端部記号。2 つのブロックの名前で、空の名前は既定の矢印（塗りつぶした閉じた矢印）。DXF は R2000 から変えられる。DWG の端部記号は変えられない
        /// </summary>
        [JsonPropertyName("ends")]
        public IReadOnlyList<string>? Ends { get; init; }

        /// <summary>
        /// 引出線の端部記号。ブロックの名前で、空の名前は既定の矢印。ends と同じ決まり
        /// </summary>
        [JsonPropertyName("leader")]
        public string? Leader { get; init; }

        /// <summary>
        /// 端部記号の大きさ（DIMASZ）。文書の単位で、scale を掛ける前の値。負の数は書けない
        /// </summary>
        [JsonPropertyName("size")]
        public double? Size { get; init; }

        /// <summary>
        /// 端部記号の代わりに描く斜線の大きさ（DIMTSZ）。0 なら斜線を描かない。負の数は書けない
        /// </summary>
        [JsonPropertyName("tick")]
        public double? Tick { get; init; }

        /// <summary>
        /// 大きさに掛ける倍率（DIMSCALE）。0 はビューの縮尺から決める。負の数は書けない
        /// </summary>
        [JsonPropertyName("scale")]
        public double? Scale { get; init; }
    }

    /// <summary>
    /// 寸法スタイルを足す（決定 0165）。書かないフィールドは Standard と同じ。同じ apply の後ろの要素の追加から、足した寸法スタイルを名前で指せる。マイナーバージョン 27 から
    /// </summary>
    public sealed record AddDimensionStyleEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_dimension_style";

        /// <summary>
        /// 名前。dimension_style の name と同じ決まり
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 寸法線の 1 本目と 2 本目の補助線の側の端部記号。2 つのブロックの名前で、空の名前は既定の矢印（塗りつぶした閉じた矢印）。DXF は R2000 から変えられる。DWG の端部記号は変えられない
        /// </summary>
        [JsonPropertyName("ends")]
        public IReadOnlyList<string>? Ends { get; init; }

        /// <summary>
        /// 引出線の端部記号。ブロックの名前で、空の名前は既定の矢印。ends と同じ決まり
        /// </summary>
        [JsonPropertyName("leader")]
        public string? Leader { get; init; }

        /// <summary>
        /// 端部記号の大きさ（DIMASZ）。文書の単位で、scale を掛ける前の値。負の数は書けない
        /// </summary>
        [JsonPropertyName("size")]
        public double? Size { get; init; }

        /// <summary>
        /// 端部記号の代わりに描く斜線の大きさ（DIMTSZ）。0 なら斜線を描かない。負の数は書けない
        /// </summary>
        [JsonPropertyName("tick")]
        public double? Tick { get; init; }

        /// <summary>
        /// 大きさに掛ける倍率（DIMSCALE）。0 はビューの縮尺から決める。負の数は書けない
        /// </summary>
        [JsonPropertyName("scale")]
        public double? Scale { get; init; }
    }

    /// <summary>
    /// 寸法スタイルを除く（決定 0165）。寸法・引出線・公差などのほかのオブジェクト・今の寸法スタイル（$DIMSTYLE）が指すものと、Standard・子の寸法スタイル・子を持つ寸法スタイル・外部参照に依るものは除けない。後ろにハンドルのない寸法スタイルがあれば、その ID が変わるので除けない。マイナーバージョン 27 から
    /// </summary>
    public sealed record RemoveDimensionStyleEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "remove_dimension_style";

        /// <summary>
        /// 除く寸法スタイルの ID。tables が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの寸法スタイルのハッシュ。tables が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;
    }

    /// <summary>
    /// 文書の点の表し方（marker を持たない点の見え方）を変える（決定 0190）。文書全体の設定なので要素を指さない。読んだときの文書は、apply の hash で確かめる。DXF・DWG はヘッダーの $PDMODE・$PDSIZE に書く。DWG は、変数を書く幅が変わる値（$PDMODE の 0 とほかの値の間の変更、$PDSIZE の 0・1 とほかの値の間の変更）を、マイナーバージョン 39 から書ける（決定 0193）。JWW・SXF は文書の点の表し方を持たないので断る。applied は id と hash を持たない。マイナーバージョン 38 から
    /// </summary>
    public sealed record PointStyleEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "point_style";

        /// <summary>
        /// 基本の形
        /// </summary>
        [JsonPropertyName("mark")]
        public string Mark { get; init; } = default!;

        /// <summary>
        /// 円で囲む。書かなければ偽
        /// </summary>
        [JsonPropertyName("circle")]
        public bool? Circle { get; init; }

        /// <summary>
        /// 四角で囲む。書かなければ偽
        /// </summary>
        [JsonPropertyName("square")]
        public bool? Square { get; init; }

        /// <summary>
        /// 大きさ。0 より大きい有限の数。意味は size_kind で決まる
        /// </summary>
        [JsonPropertyName("size")]
        public double Size { get; init; }

        /// <summary>
        /// 大きさの意味
        /// </summary>
        [JsonPropertyName("size_kind")]
        public string SizeKind { get; init; } = default!;
    }

    /// <summary>
    /// 文書の点の基本の形。dot は小さな点、none はなし、plus は十字、cross はバツ、tick は上向きの短い線
    /// </summary>
    public static class PointMark
    {
        /// <summary>dot</summary>
        public const string Dot = "dot";
        /// <summary>none</summary>
        public const string None = "none";
        /// <summary>plus</summary>
        public const string Plus = "plus";
        /// <summary>cross</summary>
        public const string Cross = "cross";
        /// <summary>tick</summary>
        public const string Tick = "tick";
    }

    /// <summary>
    /// 文書の点の大きさの意味。length は点のある空間の長さ、screen は画面の高さに対する百分率
    /// </summary>
    public static class PointSizeKind
    {
        /// <summary>length</summary>
        public const string Length = "length";
        /// <summary>screen</summary>
        public const string Screen = "screen";
    }

    /// <summary>
    /// レイヤを足す（決定 0162）。書かないフィールドは、状態なら表示・印刷・編集でき凍結せず、色・線種・線幅ならレイヤ 0 と同じ。同じ apply の後ろの要素の変更から、足したレイヤを名前で指せる。マイナーバージョン 22 から
    /// </summary>
    public sealed record AddLayerEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_layer";

        /// <summary>
        /// 名前。layer の name と同じ決まり
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 表示する。凍結するなら偽
        /// </summary>
        [JsonPropertyName("visible")]
        public bool? Visible { get; init; }

        /// <summary>
        /// 印刷する
        /// </summary>
        [JsonPropertyName("printable")]
        public bool? Printable { get; init; }

        /// <summary>
        /// 編集できる（ロックしない）
        /// </summary>
        [JsonPropertyName("editable")]
        public bool? Editable { get; init; }

        /// <summary>
        /// 凍結する
        /// </summary>
        [JsonPropertyName("frozen")]
        public bool? Frozen { get; init; }

        /// <summary>
        /// 色。aci が要る。inherit は書けない
        /// </summary>
        [JsonPropertyName("color")]
        public ColorChange? Color { get; init; }

        /// <summary>
        /// 線種。name か id で指す。inherit は書けない
        /// </summary>
        [JsonPropertyName("line_type")]
        public LineTypeChange? LineType { get; init; }

        /// <summary>
        /// 線幅。mm か default。inherit は書けない
        /// </summary>
        [JsonPropertyName("line_weight")]
        public LineWeightChange? LineWeight { get; init; }
    }

    /// <summary>
    /// 記号の定義（DXF・DWG のブロック）を足す（#684）。中の要素は、定義の空間に足す。足した定義は、同じ apply の後ろの add の記号から名前で指せる。属性の定義・名前のない定義・外部参照は足せない。結果は id と hash を持たない。足した定義は tables の symbols から名前で引く。マイナーバージョン 99 から
    /// </summary>
    public sealed record AddSymbolEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_symbol";

        /// <summary>
        /// 定義の名前。図面にない名前で、layer の name と同じ決まり（DXF・DWG のブロックの名前で書けない文字を含まない）。大文字と小文字は区別しない
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 定義の基点 [X, Y]。記号を置く点に重ねる。書かなければ [0, 0]
        /// </summary>
        [JsonPropertyName("base")]
        public IReadOnlyList<double>? Base { get; init; }

        /// <summary>
        /// 中の要素。点は定義の空間の座標で書く。並べた順に足す
        /// </summary>
        [JsonPropertyName("elements")]
        public IReadOnlyList<SymbolElement> Elements { get; init; } = default!;
    }

    /// <summary>
    /// 足す記号の定義の中の要素。フィールドは add と同じ意味で、place と kind を持たない。引出線の注記は指せない。マイナーバージョン 99 から
    /// </summary>
    public sealed record SymbolElement
    {
        /// <summary>
        /// レイヤの元の名前。layer_id と一緒には書かない。どちらも書かなければレイヤ 0
        /// </summary>
        [JsonPropertyName("layer")]
        public string? Layer { get; init; }

        /// <summary>
        /// レイヤの ID。tables が返したもの
        /// </summary>
        [JsonPropertyName("layer_id")]
        public string? LayerId { get; init; }

        /// <summary>
        /// 色
        /// </summary>
        [JsonPropertyName("color")]
        public ColorChange? Color { get; init; }

        /// <summary>
        /// 線種
        /// </summary>
        [JsonPropertyName("line_type")]
        public LineTypeChange? LineType { get; init; }

        /// <summary>
        /// 線幅
        /// </summary>
        [JsonPropertyName("line_weight")]
        public LineWeightChange? LineWeight { get; init; }

        /// <summary>
        /// 足す形
        /// </summary>
        [JsonPropertyName("geometry")]
        public JsonAny Geometry { get; init; }
    }

    /// <summary>
    /// 値を継承する先。layer はレイヤから、block は要素を置いた記号の配置から
    /// </summary>
    public static class Inherit
    {
        /// <summary>layer</summary>
        public const string Layer = "layer";
        /// <summary>block</summary>
        public const string Block = "block";
    }

    /// <summary>
    /// 新しい色。inherit か、aci・sxf・jww・rgb の少なくとも 1 つのどちらかを書く。aci・sxf・jww は 1 つだけ書く
    /// </summary>
    public sealed record ColorChange
    {
        /// <summary>
        /// 継承する先
        /// </summary>
        [JsonPropertyName("inherit")]
        public string? Inherit { get; init; }

        /// <summary>
        /// AutoCAD の色の番号（1〜255）
        /// </summary>
        [JsonPropertyName("aci")]
        public uint? Aci { get; init; }

        /// <summary>
        /// SXF の色のコード。1〜16 は既定義色、17 からは利用者定義色を定義の順に数えたもの。マイナーバージョン 29 から
        /// </summary>
        [JsonPropertyName("sxf")]
        public ulong? Sxf { get; init; }

        /// <summary>
        /// Jw_cad のペンの番号。0〜9 と、バージョン 420 からの SXF の拡張色 100〜356。マイナーバージョン 30 から
        /// </summary>
        [JsonPropertyName("jww")]
        public uint? Jww { get; init; }

        /// <summary>
        /// [赤, 緑, 青]。それぞれ 0〜255
        /// </summary>
        [JsonPropertyName("rgb")]
        public IReadOnlyList<uint>? Rgb { get; init; }
    }

    /// <summary>
    /// 新しい線種。inherit・name・id のどれか 1 つを書く
    /// </summary>
    public sealed record LineTypeChange
    {
        /// <summary>
        /// 継承する先
        /// </summary>
        [JsonPropertyName("inherit")]
        public string? Inherit { get; init; }

        /// <summary>
        /// 線種の元の名前。図面にある線種で、名前が 1 つに決まるもの
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 線種の ID。tables が返したもの。同じ名前の項目が複数あるときは書き戻せない。マイナーバージョン 8 から
        /// </summary>
        [JsonPropertyName("id")]
        public string? Id { get; init; }
    }

    /// <summary>
    /// 新しい線幅。inherit・mm・default のどれか 1 つを書く
    /// </summary>
    public sealed record LineWeightChange
    {
        /// <summary>
        /// 継承する先
        /// </summary>
        [JsonPropertyName("inherit")]
        public string? Inherit { get; init; }

        /// <summary>
        /// 用紙の上の幅（mm）。0 以上
        /// </summary>
        [JsonPropertyName("mm")]
        public double? Mm { get; init; }

        /// <summary>
        /// true なら、文書の既定の線幅
        /// </summary>
        [JsonPropertyName("default")]
        public bool? Default { get; init; }
    }

    /// <summary>
    /// 開いた文書を図面モデル（L2）に変換し、レイヤと線種の表の項目を返す（決定 0156）。マイナーバージョン 8 から
    /// </summary>
    public sealed record TablesRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "tables";

        /// <summary>
        /// 文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 結果の返し方。省略または json は従来どおり各表の配列に返す。arrow または tsv を指定すると各配列は空にし、blobs に 5 つの表の blob を登録して table_blobs に番号を返す。マイナーバージョン 118 から
        /// </summary>
        [JsonPropertyName("format")]
        public string? Format { get; init; }
    }

    /// <summary>
    /// 表の項目。図面モデルの順
    /// </summary>
    public sealed record TablesResult
    {
        /// <summary>
        /// レイヤ
        /// </summary>
        [JsonPropertyName("layers")]
        public IReadOnlyList<LayerItem> Layers { get; init; } = default!;

        /// <summary>
        /// 線種。マイナーバージョン 26 から、定義を持つ
        /// </summary>
        [JsonPropertyName("line_types")]
        public IReadOnlyList<LineTypeItem> LineTypes { get; init; } = default!;

        /// <summary>
        /// 寸法スタイル。マイナーバージョン 27 から、端部記号と大きさを持つ
        /// </summary>
        [JsonPropertyName("dimension_styles")]
        public IReadOnlyList<DimensionStyleItem> DimensionStyles { get; init; } = default!;

        /// <summary>
        /// 文字スタイル（決定 0158）。要素が名前で指すだけで、ファイルに定義がないものは、定義のフィールドを持たない項目として後ろに並ぶ。マイナーバージョン 20 から
        /// </summary>
        [JsonPropertyName("text_styles")]
        public IReadOnlyList<TextStyleItem> TextStyles { get; init; } = default!;

        /// <summary>
        /// 記号の定義。配置されていないものも含む。マイナーバージョン 81 から
        /// </summary>
        [JsonPropertyName("symbols")]
        public IReadOnlyList<SymbolDefinitionItem> Symbols { get; init; } = default!;

        /// <summary>
        /// format に arrow または tsv を指定したときの表ごとの blob 番号。json または省略時は持たない。マイナーバージョン 118 から
        /// </summary>
        [JsonPropertyName("table_blobs")]
        public TableBlobs? TableBlobs { get; init; }
    }

    /// <summary>
    /// 記号の定義。要素と属性の配置や書式は元の定義に保ち、名前と属性の既定値を一覧にする
    /// </summary>
    public sealed record SymbolDefinitionItem
    {
        /// <summary>
        /// 定義の空間の公開 ID。entities.place と同じ
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 定義を識別する名前空間
        /// </summary>
        [JsonPropertyName("namespace")]
        public string Namespace { get; init; } = default!;

        /// <summary>
        /// 元の名前。add の記号の name に使う
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 定義の基点。定義の空間の座標と単位。不明なら持たない
        /// </summary>
        [JsonPropertyName("base")]
        public Point2? Base { get; init; }

        /// <summary>
        /// 属性のタグ・既定値・入力の指定。元の順を保つ
        /// </summary>
        [JsonPropertyName("attributes")]
        public IReadOnlyList<SymbolAttributeDefinition> Attributes { get; init; } = default!;

        /// <summary>
        /// 寸法などが作った無名の定義である
        /// </summary>
        [JsonPropertyName("anonymous")]
        public bool Anonymous { get; init; }

        /// <summary>
        /// 外部参照の元のパス。参照先を開かない。外部参照でなければ持たない
        /// </summary>
        [JsonPropertyName("external")]
        public string? External { get; init; }

        /// <summary>
        /// 定義の出所
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;
    }

    /// <summary>
    /// 記号の属性の定義。タグと値は翻訳しない。配置・書式・スタイルは一覧には含めない
    /// </summary>
    public sealed record SymbolAttributeDefinition
    {
        /// <summary>
        /// 元のタグ
        /// </summary>
        [JsonPropertyName("tag")]
        public string Tag { get; init; } = default!;

        /// <summary>
        /// 既定の 1 行の値
        /// </summary>
        [JsonPropertyName("value")]
        public string Value { get; init; } = default!;

        /// <summary>
        /// 複数行の値があるとき、その元の書式つきの文字列。読むための値
        /// </summary>
        [JsonPropertyName("formatted_value")]
        public string? FormattedValue { get; init; }

        /// <summary>
        /// 値を尋ねる文
        /// </summary>
        [JsonPropertyName("prompt")]
        public string Prompt { get; init; } = default!;

        /// <summary>
        /// 値が決まっていて、配置ごとに変えない
        /// </summary>
        [JsonPropertyName("constant")]
        public bool Constant { get; init; }

        /// <summary>
        /// 入力した値を確かめる指定
        /// </summary>
        [JsonPropertyName("verify")]
        public bool Verify { get; init; }

        /// <summary>
        /// 尋ねずに既定の値を使う指定
        /// </summary>
        [JsonPropertyName("preset")]
        public bool Preset { get; init; }

        /// <summary>
        /// 属性を表示しない
        /// </summary>
        [JsonPropertyName("hidden")]
        public bool Hidden { get; init; }

        /// <summary>
        /// 属性の出所
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;
    }

    /// <summary>
    /// 開いた文書を図面モデル（L2）に変換し、起点から配置をたどって、2D のシーンを blob で返す（決定 0172）。シーンの配置は schema/scene.toml にある。マイナーバージョン 33 から
    /// </summary>
    public sealed record SceneRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "scene";

        /// <summary>
        /// 文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 起点。実寸の空間・記号の定義の空間・用紙の ID（drawing と entities が返すもの）
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 起点の用紙のビューの番号。用紙のビューの並びの順で、0 から数える。書けば、そのビューを通した空間の要素だけを描く。from が用紙のときだけ書ける
        /// </summary>
        [JsonPropertyName("view")]
        public ulong? View { get; init; }

        /// <summary>
        /// [x の最小, y の最小, x の最大, y の最大]。起点の座標の長方形。範囲の重なる塊だけを返す
        /// </summary>
        [JsonPropertyName("region")]
        public IReadOnlyList<double>? Region { get; init; }

        /// <summary>
        /// 弦の誤差（起点の長さ）。0 より大きい。書かなければ、用紙からは 0.02 mm、空間からは要素の範囲の対角線の 1/50000
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }

        /// <summary>
        /// true なら印刷する要素を、書かないか false なら表示する要素を描く
        /// </summary>
        [JsonPropertyName("print")]
        public bool? Print { get; init; }

        /// <summary>
        /// 色の表の入力の名前（zm_push で渡したもの）、または組み込みの表 builtin:cad-v1。プロファイルの色の語彙と同じ形の JSON で、values に rgb（#rrggbb）と aci・sxf・jww の符号を並べる（決定 0138・0178）。書かなければ、ファイルが RGB を持たない色は未解決のフラグを立てる
        /// </summary>
        [JsonPropertyName("palette")]
        public string? Palette { get; init; }

        /// <summary>
        /// 文字を置くフォント（決定 0188）。書けば、文字を字形で置き、シーンの字形のセクションに形と変換を返す。文字スタイルと書式の区間のフォントの名前（シーンの font_names）で引き、同じ名前、なければ ASCII の大文字と小文字を区別しない名前で合わせる。合うものがなければ名前のないフォントで置く。マイナーバージョン 37 から
        /// </summary>
        [JsonPropertyName("fonts")]
        public IReadOnlyList<SceneFont>? Fonts { get; init; }

        /// <summary>
        /// 形式の宣言値の高さ（キーは dxf.TEXT.40・dxf.MTEXT.40・jww.moji.size_y など）が、フォントのどの寸法に当たるか（決定 0176・0188）。書かないキーは、表示と比べて決めた意味（dxf.TEXT.40 は capital_a。マイナーバージョン 59 から）にし、それもなければ大文字の高さとみなす。fonts を書いたときだけ使う。マイナーバージョン 37 から
        /// </summary>
        [JsonPropertyName("heights")]
        public IReadOnlyDictionary<string, string>? Heights { get; init; }
    }

    /// <summary>
    /// 建物モデルを開口付きの 3D シーンにし、ZMS3 の blob で返す。86 から地物の面と高さのある線・面も扱う。階・クラス・ID の各条件の中は和、条件どうしは積。箱は要素の重なりで選び、メッシュを切らない。88 から点群を元の八分木の節ごとの点の区画（ZMS3 1.1）で返す。点群の点は pointcloud と同じ節の順で選び、座標系と高さの基準を変換しない。94 から平面直角座標系の GeoTIFF の DEM も、外枠の地物でなく標高格子を点群と同じ点の区画で返す。105 から surface で、DEM を地形の面（セル代表点を頂点にした三角形のメッシュ）で返す。マイナーバージョン 82 から
    /// </summary>
    public sealed record Scene3dRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "scene3d";

        /// <summary>
        /// open で作った建物・地物・点群の文書名。点群は 88 から
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 所属する階の要素の ID。省略は全階、空の配列は何も選ばない。地物と点群には指定できない
        /// </summary>
        [JsonPropertyName("storeys")]
        public IReadOnlyList<string>? Storeys { get; init; }

        /// <summary>
        /// 建物のクラス名か地物の型。大文字・小文字を区別する。省略は全種類、空の配列は何も選ばない。点群には指定できない
        /// </summary>
        [JsonPropertyName("classes")]
        public IReadOnlyList<string>? Classes { get; init; }

        /// <summary>
        /// 建物の要素か元の地物の ID。省略は全要素、空の配列は何も選ばない。建物では参照する階の行も返す。点群には指定できない
        /// </summary>
        [JsonPropertyName("ids")]
        public IReadOnlyList<string>? Ids { get; init; }

        /// <summary>
        /// 地物だけに指定する投影先の平面直角座標系の系（1〜19）。省略時は元の系、経緯度では範囲の中心から計算用の系を仮定して診断する。86 から
        /// </summary>
        [JsonPropertyName("zone")]
        public uint? Zone { get; init; }

        /// <summary>
        /// 地物だけに指定する LOD（0〜4）。省略時は選択した地物にある最大の LOD を 1 段選ぶ。LOD のない形は含める。86 から
        /// </summary>
        [JsonPropertyName("lod")]
        public uint? Lod { get; init; }

        /// <summary>
        /// プロジェクト空間の文書単位の箱。重なる要素を選び、形のない要素も残す。切り抜きは読み手が行う
        /// </summary>
        [JsonPropertyName("box")]
        public Scene3dBox? Box { get; init; }

        /// <summary>
        /// 点群だけに指定する返す点の数の上限。省略時は選んだすべての点。88 から。DEM を surface で返すときは、頂点にする格子点の数の上限。超えれば間引く間隔を 2 倍ずつ広げ、それでも超えれば何も返さない
        /// </summary>
        [JsonPropertyName("limit")]
        public ulong? Limit { get; init; }

        /// <summary>
        /// 平面直角座標系の GeoTIFF の DEM だけに指定する。真なら標高格子を点でなく地形の面で返す。セル代表点を頂点にし、隣り合う 4 つの格子点が点にできれば 2 個、3 つなら 1 個の三角形を作る。nodata などのセルは面に含めない。面は 128 間隔四方の区画ごとの要素（ID は区画の初めの行と列の r&lt;行&gt;c&lt;列&gt;、クラスは dem）に分け、隣の区画と縁の頂点を共有する。座標系と高さの基準は変換しない。偽か省略なら点で返す。105 から
        /// </summary>
        [JsonPropertyName("surface")]
        public bool? Surface { get; init; }

        /// <summary>
        /// 文書単位の正の有限値。点群では点の間隔（メートル）で、これより細かい段の節を選ばない。DEM の面では頂点の間隔（メートル）で、セル代表点の間隔の整数倍のうち、これ以上でもっとも細かい間隔に間引く。建物では曲線を分ける弦の誤差。地物では f32 の座標の丸めをこの値の 1/4 までに制限し、投影した辺全体の誤差は含めない。省略時は対象範囲の対角線の 1/50000、空か点だけなら 1 mm 相当。建物の範囲は 1 mm の予備評価で求める
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }
    }

    /// <summary>
    /// 建物ではプロジェクト空間の文書単位、地物では投影先の、点群では元の座標系の東・北・高さのメートルの箱。Z が上
    /// </summary>
    public sealed record Scene3dBox
    {
        /// <summary>
        /// 最小の X・Y・Z の 3 値
        /// </summary>
        [JsonPropertyName("min")]
        public IReadOnlyList<double> Min { get; init; } = default!;

        /// <summary>
        /// 最大の X・Y・Z の 3 値
        /// </summary>
        [JsonPropertyName("max")]
        public IReadOnlyList<double> Max { get; init; } = default!;
    }

    /// <summary>
    /// 建物では文書が持つ地図への変換の元値で、シーンの座標へ適用していない。地物では投影先の EPSG 名と恒等変換を返し、シーンの X・Y は既に東・北のメートル
    /// </summary>
    public sealed record Scene3dMap
    {
        /// <summary>
        /// 地図の座標系の名前。未指定なら持たない
        /// </summary>
        [JsonPropertyName("crs_name")]
        public string? CrsName { get; init; }

        /// <summary>
        /// 東への移動
        /// </summary>
        [JsonPropertyName("eastings")]
        public double Eastings { get; init; }

        /// <summary>
        /// 北への移動
        /// </summary>
        [JsonPropertyName("northings")]
        public double Northings { get; init; }

        /// <summary>
        /// 高さの移動
        /// </summary>
        [JsonPropertyName("height")]
        public double Height { get; init; }

        /// <summary>
        /// 地図の X 軸の横の成分の元値
        /// </summary>
        [JsonPropertyName("x_axis_abscissa")]
        public double? XAxisAbscissa { get; init; }

        /// <summary>
        /// 地図の X 軸の縦の成分の元値
        /// </summary>
        [JsonPropertyName("x_axis_ordinate")]
        public double? XAxisOrdinate { get; init; }

        /// <summary>
        /// 地図への尺度の元値
        /// </summary>
        [JsonPropertyName("scale")]
        public double? Scale { get; init; }
    }

    /// <summary>
    /// 返した 3D シーンの列の行数。共有するメッシュの点と面は 1 回だけ数える
    /// </summary>
    public sealed record Scene3dCounts
    {
        /// <summary>
        /// 塊
        /// </summary>
        [JsonPropertyName("chunks")]
        public ulong Chunks { get; init; }

        /// <summary>
        /// 共有するメッシュ
        /// </summary>
        [JsonPropertyName("meshes")]
        public ulong Meshes { get; init; }

        /// <summary>
        /// メッシュの配置
        /// </summary>
        [JsonPropertyName("instances")]
        public ulong Instances { get; init; }

        /// <summary>
        /// 要素と参照先の階。形のない行も含む
        /// </summary>
        [JsonPropertyName("elements")]
        public ulong Elements { get; init; }

        /// <summary>
        /// 色
        /// </summary>
        [JsonPropertyName("colors")]
        public ulong Colors { get; init; }

        /// <summary>
        /// 局所の頂点
        /// </summary>
        [JsonPropertyName("vertices")]
        public ulong Vertices { get; init; }

        /// <summary>
        /// 三角形
        /// </summary>
        [JsonPropertyName("triangles")]
        public ulong Triangles { get; init; }

        /// <summary>
        /// 形の稜線
        /// </summary>
        [JsonPropertyName("edges")]
        public ulong Edges { get; init; }

        /// <summary>
        /// 点群の点。点群のシーンだけが持つ。88 から
        /// </summary>
        [JsonPropertyName("points")]
        public ulong? Points { get; init; }
    }

    /// <summary>
    /// 3D シーンの座標・許容差・行数と blob の番号
    /// </summary>
    public sealed record Scene3dResult
    {
        /// <summary>
        /// 元の建物か地物の文書名
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// シーンの座標と許容差の長さの単位
        /// </summary>
        [JsonPropertyName("unit")]
        public BuildingUnit Unit { get; init; } = default!;

        /// <summary>
        /// 文書の地図への変換。なければ持たない
        /// </summary>
        [JsonPropertyName("map")]
        public Scene3dMap? Map { get; init; }

        /// <summary>
        /// 地物の高さの基準と成果を表す EPSG。元が不明なら持たない。86 から
        /// </summary>
        [JsonPropertyName("height_crs")]
        public ulong? HeightCrs { get; init; }

        /// <summary>
        /// 地物で選択した LOD。LOD のない形だけなら持たない。86 から
        /// </summary>
        [JsonPropertyName("lod")]
        public uint? Lod { get; init; }

        /// <summary>
        /// 使った文書単位の許容差。建物では曲線の弦の誤差、地物では f32 の丸めの上限の 4 倍。点群では要求の点の間隔、省略時は返したもっとも深い段の点の間隔。DEM の面では使った頂点の間隔。丸めのずれは別の診断で返す
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double Tolerance { get; init; }

        /// <summary>
        /// 点群で上限のために返さなかった点がある。DEM の面では、上限のために面を返さなかった。点群と DEM のシーンだけが持つ。88 から
        /// </summary>
        [JsonPropertyName("truncated")]
        public bool? Truncated { get; init; }

        /// <summary>
        /// 要求の断面の箱。なければ持たない
        /// </summary>
        [JsonPropertyName("box")]
        public Scene3dBox? Box { get; init; }

        /// <summary>
        /// 返した塊の文書単位の範囲。形がなければ持たない
        /// </summary>
        [JsonPropertyName("extent")]
        public Scene3dBox? Extent { get; init; }

        /// <summary>
        /// シーンの行数
        /// </summary>
        [JsonPropertyName("counts")]
        public Scene3dCounts Counts { get; init; } = default!;

        /// <summary>
        /// 種類が scene3d の blob の番号。zm_take で取り出す
        /// </summary>
        [JsonPropertyName("blob")]
        public ulong Blob { get; init; }
    }

    /// <summary>
    /// 3D メッシュの書き出し形式。glb は glTF 2.0 バイナリ（Y が上・メートル）、obj は Wavefront OBJ（Z が上・メートル）、stl はバイナリ STL（Z が上・メートル）。マイナーバージョン 120 から
    /// </summary>
    public static class Scene3dExportFormat
    {
        /// <summary>glb</summary>
        public const string Glb = "glb";
        /// <summary>obj</summary>
        public const string Obj = "obj";
        /// <summary>stl</summary>
        public const string Stl = "stl";
    }

    /// <summary>
    /// 書き出した 3D メッシュの座標軸の向き。y_up は glTF の右手系（+Y が上、(x, y, z) -&gt; (x, z, -y)）、z_up はプロジェクト座標の右手系（+Z が上）。マイナーバージョン 120 から
    /// </summary>
    public static class Scene3dExportCoordinateSystem
    {
        /// <summary>y_up</summary>
        public const string YUp = "y_up";
        /// <summary>z_up</summary>
        public const string ZUp = "z_up";
    }

    /// <summary>
    /// 開いた建物（IFC・ST-Bridge）・地物（CityGML など）・地形（J-LandXML の TIN・GeoTIFF の DEM）の 3D メッシュを、glTF 2.0 バイナリ（GLB）・Wavefront OBJ・バイナリ STL で書き出し、file の blob で返す（#940）。座標はメートルへ換算し、大きな座標では原点移動して origin に記録する。OBJ・STL で表せない色・透明度・要素 ID・メタデータは診断で明示する。予算停止・中断・失敗では blob を残さない。マイナーバージョン 120 から
    /// </summary>
    public sealed record Scene3dExportRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "scene3d_export";

        /// <summary>
        /// open で作った建物・地物・土木（TIN）・GeoTIFF（DEM）の文書名
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 出力形式
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 建物だけに指定する所属階の要素 ID。省略は全階、空の配列は何も選ばない
        /// </summary>
        [JsonPropertyName("storeys")]
        public IReadOnlyList<string>? Storeys { get; init; }

        /// <summary>
        /// 建物のクラス名・地物の型・TIN の役割（existing・design など）。大文字・小文字を区別する。省略は全種類、空の配列は何も選ばない
        /// </summary>
        [JsonPropertyName("classes")]
        public IReadOnlyList<string>? Classes { get; init; }

        /// <summary>
        /// 建物の要素・地物・TIN の公開 ID。省略は全要素、空の配列は何も選ばない
        /// </summary>
        [JsonPropertyName("ids")]
        public IReadOnlyList<string>? Ids { get; init; }

        /// <summary>
        /// 地物だけに指定する投影先の平面直角座標系の系（1〜19）
        /// </summary>
        [JsonPropertyName("zone")]
        public uint? Zone { get; init; }

        /// <summary>
        /// 地物だけに指定する LOD（0〜4）
        /// </summary>
        [JsonPropertyName("lod")]
        public uint? Lod { get; init; }

        /// <summary>
        /// 対象を選ぶ箱（scene3d と同じ座標単位）。重なる要素を選び、メッシュを切らない
        /// </summary>
        [JsonPropertyName("box")]
        public Scene3dBox? Box { get; init; }

        /// <summary>
        /// GeoTIFF の DEM だけに指定する格子点数の上限。scene3d の surface と同じ意味
        /// </summary>
        [JsonPropertyName("limit")]
        public ulong? Limit { get; init; }

        /// <summary>
        /// scene3d と同じ正の有限値。建物では文書単位の弦の誤差、地物では丸めの上限の 4 倍、DEM では頂点の間隔（メートル）
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }

        /// <summary>
        /// 大きな座標（最大絶対値が 1000 m を超える場合）を原点移動して f32 の精度を保つか。省略時は true
        /// </summary>
        [JsonPropertyName("origin_shift")]
        public bool? OriginShift { get; init; }
    }

    /// <summary>
    /// 書き出した 3D メッシュの件数
    /// </summary>
    public sealed record Scene3dExportCounts
    {
        /// <summary>
        /// 三角形を書き出した要素（GLB のノード・OBJ のオブジェクト）の数
        /// </summary>
        [JsonPropertyName("elements")]
        public ulong Elements { get; init; }

        /// <summary>
        /// 書き出したメッシュの数
        /// </summary>
        [JsonPropertyName("meshes")]
        public ulong Meshes { get; init; }

        /// <summary>
        /// 書き出したマテリアルの数（OBJ・STL は 0）
        /// </summary>
        [JsonPropertyName("materials")]
        public ulong Materials { get; init; }

        /// <summary>
        /// ファイルに書いた頂点の数
        /// </summary>
        [JsonPropertyName("vertices")]
        public ulong Vertices { get; init; }

        /// <summary>
        /// ファイルに書いた三角形の数
        /// </summary>
        [JsonPropertyName("triangles")]
        public ulong Triangles { get; init; }
    }

    /// <summary>
    /// 書き出した 3D メッシュの形式・座標系・原点移動・範囲・件数と blob の番号
    /// </summary>
    public sealed record Scene3dExportResult
    {
        /// <summary>
        /// 元の文書名
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 出力形式
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 書き出したファイルの座標軸の向き
        /// </summary>
        [JsonPropertyName("coordinate_system")]
        public string CoordinateSystem { get; init; } = default!;

        /// <summary>
        /// 元の文書の長さの単位
        /// </summary>
        [JsonPropertyName("source_unit")]
        public BuildingUnit SourceUnit { get; init; } = default!;

        /// <summary>
        /// 書き出したファイルの長さの単位（常に meter）
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// 元の文書の地図への変換。なければ持たない
        /// </summary>
        [JsonPropertyName("map")]
        public Scene3dMap? Map { get; init; }

        /// <summary>
        /// 元の高さの基準と成果を表す EPSG。不明なら持たない
        /// </summary>
        [JsonPropertyName("height_crs")]
        public ulong? HeightCrs { get; init; }

        /// <summary>
        /// 地物で選択した LOD。なければ持たない
        /// </summary>
        [JsonPropertyName("lod")]
        public uint? Lod { get; init; }

        /// <summary>
        /// 使った許容差（scene3d と同じ単位）。TIN では持たない
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }

        /// <summary>
        /// DEM で limit のために面を返さなかったか。DEM だけが持つ
        /// </summary>
        [JsonPropertyName("truncated")]
        public bool? Truncated { get; init; }

        /// <summary>
        /// 大きな座標のため原点移動を行ったか
        /// </summary>
        [JsonPropertyName("origin_shifted")]
        public bool OriginShifted { get; init; }

        /// <summary>
        /// 各頂点から差し引いたプロジェクト座標（Z が上・メートル）の原点 [x, y, z]。移動しないときは [0, 0, 0]
        /// </summary>
        [JsonPropertyName("origin")]
        public IReadOnlyList<double> Origin { get; init; } = default!;

        /// <summary>
        /// 書き出した三角形のプロジェクト座標（Z が上・メートル）の範囲。三角形がなければ持たない
        /// </summary>
        [JsonPropertyName("extent")]
        public Scene3dBox? Extent { get; init; }

        /// <summary>
        /// ファイルに書いた頂点座標（メートル・原点移動後・GLB は Y が上）の範囲。三角形がなければ持たない
        /// </summary>
        [JsonPropertyName("exported_extent")]
        public Scene3dBox? ExportedExtent { get; init; }

        /// <summary>
        /// 書き出した件数
        /// </summary>
        [JsonPropertyName("counts")]
        public Scene3dExportCounts Counts { get; init; } = default!;

        /// <summary>
        /// 種類が file の blob の番号。zm_take で取り出す
        /// </summary>
        [JsonPropertyName("blob")]
        public ulong Blob { get; init; }
    }

    /// <summary>
    /// 3D Tiles 1.1 の出力座標空間。ecef は既知の座標参照系から WGS 84 地心直交座標（ECEF）へ変換し、local は座標参照系を変換せず局所 Z 上座標（単位行列）で書き出す。マイナーバージョン 124 から
    /// </summary>
    public static class Tiles3dCoordinateMode
    {
        /// <summary>ecef</summary>
        public const string Ecef = "ecef";
        /// <summary>local</summary>
        public const string Local = "local";
    }

    /// <summary>
    /// 入力に高さ基準がないときに明示指定する高さの扱い。ellipsoidal は楕円体高、orthometric は標高（ジオイド高を足して楕円体高へ換算する対象）。マイナーバージョン 124 から
    /// </summary>
    public static class Tiles3dHeightReference
    {
        /// <summary>ellipsoidal</summary>
        public const string Ellipsoidal = "ellipsoidal";
        /// <summary>orthometric</summary>
        public const string Orthometric = "orthometric";
    }

    /// <summary>
    /// 3D Tiles 1.1 の空間分割方式。quadtree は水平 4 分割（メッシュの既定）、octree は 3 次元 8 分割（点群の既定）。マイナーバージョン 124 から
    /// </summary>
    public static class Tiles3dPartition
    {
        /// <summary>quadtree</summary>
        public const string Quadtree = "quadtree";
        /// <summary>octree</summary>
        public const string Octree = "octree";
    }

    /// <summary>
    /// 3D Tiles 1.1 のタイル境界体積の種類。box は有向境界箱（既定）、region は WGS 84 経緯度（ラジアン）と楕円体高（メートル）の領域（ecef のみ）。マイナーバージョン 124 から
    /// </summary>
    public static class Tiles3dBoundingVolume
    {
        /// <summary>box</summary>
        public const string Box = "box";
        /// <summary>region</summary>
        public const string Region = "region";
    }

    /// <summary>
    /// 3D Tiles 1.1 のタイル内容の種類。mesh は三角形メッシュ、points は glTF POINTS プリミティブ点群。マイナーバージョン 124 から
    /// </summary>
    public static class Tiles3dContentKind
    {
        /// <summary>mesh</summary>
        public const string Mesh = "mesh";
        /// <summary>points</summary>
        public const string Points = "points";
    }

    /// <summary>
    /// 開いた建物（地図変換付き IFC）・地物（CityGML など）・点群（LAS・LAZ 等）・地形（J-LandXML の TIN・GeoTIFF の DEM）から OGC 3D Tiles 1.1 のタイルセット（tileset.json と GLB タイル群）を決定的に書き出し、file の blob 群で返す（#941）。座標参照系や高さ基準が不明な入力は推測せず診断で拒むか、coordinate_mode に local を明示したときだけ局所座標で出力する。予算停止・中断・失敗では blob を残さない。マイナーバージョン 124 から
    /// </summary>
    public sealed record Tiles3dExportRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "tiles3d_export";

        /// <summary>
        /// open で作った建物・地物・点群・土木（TIN）・GeoTIFF（DEM）の文書名
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 出力座標空間。省略時は ecef
        /// </summary>
        [JsonPropertyName("coordinate_mode")]
        public string? CoordinateMode { get; init; }

        /// <summary>
        /// 入力に高さ基準がないときの明示指定。省略時は推測せず拒む
        /// </summary>
        [JsonPropertyName("height_reference")]
        public string? HeightReference { get; init; }

        /// <summary>
        /// 標高（T.P.）を楕円体高へ換算する ISG 2.0 ジオイド格子の入力名（zm_push で登録したもの）
        /// </summary>
        [JsonPropertyName("geoid")]
        public string? Geoid { get; init; }

        /// <summary>
        /// 標高へ一様に加えるジオイド高（メートル）。geoid と同時には指定できない
        /// </summary>
        [JsonPropertyName("geoid_offset")]
        public double? GeoidOffset { get; init; }

        /// <summary>
        /// 空間分割方式。省略時はメッシュが quadtree、点群が octree
        /// </summary>
        [JsonPropertyName("partition")]
        public string? Partition { get; init; }

        /// <summary>
        /// 境界体積の種類。省略時は box
        /// </summary>
        [JsonPropertyName("bounding_volume")]
        public string? BoundingVolume { get; init; }

        /// <summary>
        /// 空間分割の最大深さ（0〜16。省略時は 8）
        /// </summary>
        [JsonPropertyName("max_depth")]
        public uint? MaxDepth { get; init; }

        /// <summary>
        /// 生成するコンテンツタイル数の上限（1〜4096。省略時は 256）
        /// </summary>
        [JsonPropertyName("max_tiles")]
        public uint? MaxTiles { get; init; }

        /// <summary>
        /// メッシュ 1 タイルあたりの目標最大三角形数（省略時は 10000）
        /// </summary>
        [JsonPropertyName("max_triangles_per_tile")]
        public uint? MaxTrianglesPerTile { get; init; }

        /// <summary>
        /// 点群 1 タイルあたりの目標最大点数（省略時は 50000）
        /// </summary>
        [JsonPropertyName("max_points_per_tile")]
        public uint? MaxPointsPerTile { get; init; }

        /// <summary>
        /// GLB タイルへ EXT_mesh_features と EXT_structural_metadata を埋め込むか。省略時は true
        /// </summary>
        [JsonPropertyName("include_metadata")]
        public bool? IncludeMetadata { get; init; }

        /// <summary>
        /// 建物だけに指定する所属階の要素 ID。省略は全階、空の配列は何も選ばない
        /// </summary>
        [JsonPropertyName("storeys")]
        public IReadOnlyList<string>? Storeys { get; init; }

        /// <summary>
        /// 建物のクラス名・地物の型・TIN の役割（existing・design など）。大文字・小文字を区別する。省略は全種類、空の配列は何も選ばない
        /// </summary>
        [JsonPropertyName("classes")]
        public IReadOnlyList<string>? Classes { get; init; }

        /// <summary>
        /// 建物の要素・地物・TIN の公開 ID。省略は全要素、空の配列は何も選ばない
        /// </summary>
        [JsonPropertyName("ids")]
        public IReadOnlyList<string>? Ids { get; init; }

        /// <summary>
        /// 地物で平面直角座標系へ投影するときの系（1〜19）
        /// </summary>
        [JsonPropertyName("zone")]
        public uint? Zone { get; init; }

        /// <summary>
        /// 地物だけに指定する LOD（0〜4）
        /// </summary>
        [JsonPropertyName("lod")]
        public uint? Lod { get; init; }

        /// <summary>
        /// 対象を選ぶ箱（scene3d と同じ座標単位）。重なる要素・点を選ぶ
        /// </summary>
        [JsonPropertyName("box")]
        public Scene3dBox? Box { get; init; }

        /// <summary>
        /// 点群・GeoTIFF の DEM に指定する点数・格子点数の上限
        /// </summary>
        [JsonPropertyName("limit")]
        public uint? Limit { get; init; }

        /// <summary>
        /// scene3d と同じ正の有限値。建物では文書単位の弦の誤差、地物では丸めの上限の 4 倍、点群・DEM では間隔（メートル）
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }
    }

    /// <summary>
    /// 書き出した 3D Tiles 1.1 の 1 つのコンテンツタイル（.glb）と対応する blob 番号
    /// </summary>
    public sealed record Tiles3dTileEntry
    {
        /// <summary>
        /// tileset.json 内の content.uri と同じ相対 URI
        /// </summary>
        [JsonPropertyName("uri")]
        public string Uri { get; init; } = default!;

        /// <summary>
        /// 種類が file の blob の番号。zm_take で取り出す
        /// </summary>
        [JsonPropertyName("blob")]
        public uint Blob { get; init; }

        /// <summary>
        /// タイル木における深さ（根は 0）
        /// </summary>
        [JsonPropertyName("depth")]
        public uint Depth { get; init; }

        /// <summary>
        /// GLB に書いたメッシュ頂点数（点群では 0）
        /// </summary>
        [JsonPropertyName("vertices")]
        public ulong Vertices { get; init; }

        /// <summary>
        /// GLB に書いた三角形数（点群では 0）
        /// </summary>
        [JsonPropertyName("triangles")]
        public ulong Triangles { get; init; }

        /// <summary>
        /// GLB に書いた点数（メッシュでは 0）
        /// </summary>
        [JsonPropertyName("points")]
        public ulong Points { get; init; }

        /// <summary>
        /// GLB バイト列の長さ
        /// </summary>
        [JsonPropertyName("bytes")]
        public ulong Bytes { get; init; }
    }

    /// <summary>
    /// 書き出した 3D Tiles 1.1 タイルセット全体の件数
    /// </summary>
    public sealed record Tiles3dCounts
    {
        /// <summary>
        /// コンテンツタイル（.glb）の数
        /// </summary>
        [JsonPropertyName("tiles")]
        public ulong Tiles { get; init; }

        /// <summary>
        /// 生成されたタイル木の最大深さ
        /// </summary>
        [JsonPropertyName("max_depth")]
        public ulong MaxDepth { get; init; }

        /// <summary>
        /// 三角形を書き出した要素の総数（点群では 0）
        /// </summary>
        [JsonPropertyName("elements")]
        public ulong Elements { get; init; }

        /// <summary>
        /// タイル全体で生成したマテリアル数
        /// </summary>
        [JsonPropertyName("materials")]
        public ulong Materials { get; init; }

        /// <summary>
        /// タイル全体のメッシュ頂点数（点群では 0）
        /// </summary>
        [JsonPropertyName("vertices")]
        public ulong Vertices { get; init; }

        /// <summary>
        /// タイル全体の三角形数（点群では 0）
        /// </summary>
        [JsonPropertyName("triangles")]
        public ulong Triangles { get; init; }

        /// <summary>
        /// タイル全体の点数（メッシュでは 0）
        /// </summary>
        [JsonPropertyName("points")]
        public ulong Points { get; init; }
    }

    /// <summary>
    /// 書き出した 3D Tiles 1.1 タイルセットの座標系・根変換・範囲・件数と blob 番号の一覧
    /// </summary>
    public sealed record Tiles3dExportResult
    {
        /// <summary>
        /// 元の文書名
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// タイル内容の種類
        /// </summary>
        [JsonPropertyName("content_kind")]
        public string ContentKind { get; init; } = default!;

        /// <summary>
        /// 出力座標空間
        /// </summary>
        [JsonPropertyName("coordinate_mode")]
        public string CoordinateMode { get; init; } = default!;

        /// <summary>
        /// 使用した空間分割方式
        /// </summary>
        [JsonPropertyName("partition")]
        public string Partition { get; init; } = default!;

        /// <summary>
        /// 使用した境界体積の種類
        /// </summary>
        [JsonPropertyName("bounding_volume")]
        public string BoundingVolume { get; init; } = default!;

        /// <summary>
        /// 入力の水平座標参照系（EPSG:6677 など）。不明なら持たない
        /// </summary>
        [JsonPropertyName("source_crs")]
        public string? SourceCrs { get; init; }

        /// <summary>
        /// 元の高さの基準と成果を表す EPSG。不明なら持たない
        /// </summary>
        [JsonPropertyName("height_crs")]
        public ulong? HeightCrs { get; init; }

        /// <summary>
        /// 元の文書の長さの単位
        /// </summary>
        [JsonPropertyName("source_unit")]
        public BuildingUnit SourceUnit { get; init; } = default!;

        /// <summary>
        /// 書き出した座標の長さの単位（常に meter）
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// 根タイルの 4×4 列優先変換行列（16 要素）。ecef では局所 ENU から WGS 84 ECEF への変換、local では単位行列または平行移動
        /// </summary>
        [JsonPropertyName("root_transform")]
        public IReadOnlyList<double> RootTransform { get; init; } = default!;

        /// <summary>
        /// 根タイル局所座標（Z が上・メートル）の範囲。空なら持たない
        /// </summary>
        [JsonPropertyName("extent")]
        public Scene3dBox? Extent { get; init; }

        /// <summary>
        /// WGS 84 領域 [west, south, east, north, min_height, max_height]（ラジアンと楕円体高メートル）。ecef で非空のときだけ持つ
        /// </summary>
        [JsonPropertyName("region")]
        public IReadOnlyList<double>? Region { get; init; }

        /// <summary>
        /// 地物で選択した LOD。なければ持たない
        /// </summary>
        [JsonPropertyName("lod")]
        public uint? Lod { get; init; }

        /// <summary>
        /// 使った許容差（scene3d と同じ単位）。TIN では持たない
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }

        /// <summary>
        /// 点群・DEM で limit のために一部を省いたか。点群・DEM だけが持つ
        /// </summary>
        [JsonPropertyName("truncated")]
        public bool? Truncated { get; init; }

        /// <summary>
        /// 書き出した件数
        /// </summary>
        [JsonPropertyName("counts")]
        public Tiles3dCounts Counts { get; init; } = default!;

        /// <summary>
        /// tileset.json（種類が file の blob）の番号。zm_take で取り出す
        /// </summary>
        [JsonPropertyName("tileset_blob")]
        public uint TilesetBlob { get; init; }

        /// <summary>
        /// コンテンツタイル（.glb）と blob 番号の一覧（決定的な URI 順）
        /// </summary>
        [JsonPropertyName("tiles")]
        public IReadOnlyList<Tiles3dTileEntry> Tiles { get; init; } = default!;
    }

    /// <summary>
    /// 開いた文書を scene と同じ起点・配置・フォントで 2D のシーンにし、画像を blob で返す（決定 0272・0275・0277）。字形の輪郭だけを描き、字形のない空でない文字・外部画像・名前付きの点記号は元の ID と unit を診断して描かない。シーン生成と描画で同じ予算と中断の合図を使い、失敗では画像を返さない。PNG は最大 16777216 画素で、変換後の座標は絶対値 2^31 ピクセル以内。SVG はマイナーバージョン 64、PNG は 65 から
    /// </summary>
    public sealed record RenderRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "render";

        /// <summary>
        /// 文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// scene と同じ起点。実寸の空間・記号の定義の空間・用紙の ID
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 起点の用紙のビューの番号。0 から数える。from が用紙のときだけ書ける。scene と同じ意味
        /// </summary>
        [JsonPropertyName("view")]
        public ulong? View { get; init; }

        /// <summary>
        /// 画像の出力形式
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 出力の幅（ピクセル）
        /// </summary>
        [JsonPropertyName("width")]
        public uint Width { get; init; }

        /// <summary>
        /// 出力の高さ（ピクセル）
        /// </summary>
        [JsonPropertyName("height")]
        public uint Height { get; init; }

        /// <summary>
        /// [x の最小, y の最小, x の最大, y の最大]。起点の座標で、幅と高さが正の有限値になる範囲を明示する。scene の範囲の絞り込みにも使い、縦横同率で中央に収めて範囲外を切る。縦横比の違いによる余白は背景色にする
        /// </summary>
        [JsonPropertyName("region")]
        public IReadOnlyList<double> Region { get; init; } = default!;

        /// <summary>
        /// 用紙 mm の線幅をピクセルへ直す DPI。正の有限値。座標の単位を mm と推測しない。線幅 0 は 1 ピクセル
        /// </summary>
        [JsonPropertyName("dpi")]
        public double Dpi { get; init; }

        /// <summary>
        /// 背景の sRGB と alpha。[r, g, b, a] の 4 値を 0〜255 で明示する
        /// </summary>
        [JsonPropertyName("background")]
        public IReadOnlyList<uint> Background { get; init; } = default!;

        /// <summary>
        /// ACI 7 と未解決の色に使う sRGB と alpha。[r, g, b, a] の 4 値を 0〜255 で明示する。未解決の色は診断する
        /// </summary>
        [JsonPropertyName("foreground")]
        public IReadOnlyList<uint> Foreground { get; init; } = default!;

        /// <summary>
        /// scene と同じ弦の誤差（起点の長さ）。0 より大きい。書かなければ用紙は 0.02 mm、空間は要素の範囲の対角線の 1/50000
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }

        /// <summary>
        /// scene と同じ指定。true は印刷する要素、書かないか false は表示する要素を描く
        /// </summary>
        [JsonPropertyName("print")]
        public bool? Print { get; init; }

        /// <summary>
        /// 隠すレイヤの公開 ID の一覧。scene の layer_ids と同じ値で描画単位を除く。未知の ID は失敗、省略または空なら従来どおり描く
        /// </summary>
        [JsonPropertyName("hidden_layers")]
        public IReadOnlyList<string>? HiddenLayers { get; init; }

        /// <summary>
        /// scene と同じ色の表の入力の名前、または組み込みの表 builtin:cad-v1。zm_push で渡した JSON の values に rgb と aci・sxf・jww の符号を並べる
        /// </summary>
        [JsonPropertyName("palette")]
        public string? Palette { get; init; }

        /// <summary>
        /// scene と同じフォントの指定。名前を合わせ、なければ名前のないフォントを使う。字形の輪郭を作るため、zm_push でフォントのバイト列を渡す。OS のフォントは探索しない
        /// </summary>
        [JsonPropertyName("fonts")]
        public IReadOnlyList<SceneFont>? Fonts { get; init; }

        /// <summary>
        /// scene と同じ宣言値の高さの意味。fonts を書いたときだけ使う。書かないキーは既定の意味に従う（決定 0176・0188）
        /// </summary>
        [JsonPropertyName("heights")]
        public IReadOnlyDictionary<string, string>? Heights { get; init; }
    }

    /// <summary>
    /// 画像の出力形式。svg は SVG 1.1（image/svg+xml）、png は RGBA8・非インターレースの PNG（image/png、マイナーバージョン 65 から）
    /// </summary>
    public static class RenderFormat
    {
        /// <summary>svg</summary>
        public const string Svg = "svg";
        /// <summary>png</summary>
        public const string Png = "png";
    }

    /// <summary>
    /// 画像の形式・サイズと、シーンの起点・単位・許容差、画像の blob の番号
    /// </summary>
    public sealed record RenderResult
    {
        /// <summary>
        /// 画像の出力形式
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 出力の幅（ピクセル）
        /// </summary>
        [JsonPropertyName("width")]
        public uint Width { get; init; }

        /// <summary>
        /// 出力の高さ（ピクセル）
        /// </summary>
        [JsonPropertyName("height")]
        public uint Height { get; init; }

        /// <summary>
        /// シーンの起点の ID
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 起点のビューの番号。ビューでなければ持たない
        /// </summary>
        [JsonPropertyName("view")]
        public ulong? View { get; init; }

        /// <summary>
        /// 起点の座標の単位。用紙とビューからは millimeter
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// シーンで使った弦の誤差（起点の長さ）
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double Tolerance { get; init; }

        /// <summary>
        /// 画像の blob の番号（種類は image）。zm_take で取り出す
        /// </summary>
        [JsonPropertyName("blob")]
        public ulong Blob { get; init; }
    }

    /// <summary>
    /// 開いた TIFF・GeoTIFF の指定ページを書き出す。既定は RGBA8・非インターレースの PNG（#877）。複数ページの TIFF は page で 1 から数えるページ番号を選ぶ（書かなければ 1）。max_side を指定すると、長辺が max_side 以下になるよう縦横比を保って縮小して返す（最大 16777216 画素）。マイナーバージョン 73 から
    /// </summary>
    public sealed record RasterRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "raster";

        /// <summary>
        /// 文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// ページ番号（IFD の 1 から始まる番号）。書かなければ 1
        /// </summary>
        [JsonPropertyName("page")]
        public ulong? Page { get; init; }

        /// <summary>
        /// 出力形式。既定は png。tiff は無圧縮画像と TFW、geotiff は Float32 の標高格子
        /// </summary>
        [JsonPropertyName("format")]
        public string? Format { get; init; }

        /// <summary>
        /// TIFF・GeoTIFF に書くピクセル範囲。省略時はページ全体
        /// </summary>
        [JsonPropertyName("window")]
        public RasterWindow? Window { get; init; }

        /// <summary>
        /// 出力の長辺の最大ピクセル数。PNG で元の長辺がこれを超えるときだけ縦横比を保って縮小する
        /// </summary>
        [JsonPropertyName("max_side")]
        public uint? MaxSide { get; init; }
    }

    /// <summary>
    /// ラスターの出力形式
    /// </summary>
    public static class RasterFormat
    {
        /// <summary>png</summary>
        public const string Png = "png";
        /// <summary>tiff</summary>
        public const string Tiff = "tiff";
        /// <summary>geotiff</summary>
        public const string Geotiff = "geotiff";
    }

    /// <summary>
    /// 表示向きを反映したページの左上から数えるピクセル窓
    /// </summary>
    public sealed record RasterWindow
    {
        /// <summary>
        /// 左端の列（0 始まり）
        /// </summary>
        [JsonPropertyName("column")]
        public uint Column { get; init; }

        /// <summary>
        /// 上端の行（0 始まり）
        /// </summary>
        [JsonPropertyName("row")]
        public uint Row { get; init; }

        /// <summary>
        /// 出力の列数
        /// </summary>
        [JsonPropertyName("width")]
        public uint Width { get; init; }

        /// <summary>
        /// 出力の行数
        /// </summary>
        [JsonPropertyName("height")]
        public uint Height { get; init; }
    }

    /// <summary>
    /// 書き出したラスターのサイズ・元のページサイズ・総ページ数と、画像の blob の番号
    /// </summary>
    public sealed record RasterResult
    {
        /// <summary>
        /// 出力したラスターの幅（ピクセル）
        /// </summary>
        [JsonPropertyName("width")]
        public uint Width { get; init; }

        /// <summary>
        /// 出力したラスターの高さ（ピクセル）
        /// </summary>
        [JsonPropertyName("height")]
        public uint Height { get; init; }

        /// <summary>
        /// 元のページの幅（ピクセル）
        /// </summary>
        [JsonPropertyName("source_width")]
        public uint SourceWidth { get; init; }

        /// <summary>
        /// 元のページの高さ（ピクセル）
        /// </summary>
        [JsonPropertyName("source_height")]
        public uint SourceHeight { get; init; }

        /// <summary>
        /// 復号したページ番号（1 から）
        /// </summary>
        [JsonPropertyName("page")]
        public ulong Page { get; init; }

        /// <summary>
        /// 文書に含まれる総ページ（IFD）数
        /// </summary>
        [JsonPropertyName("pages")]
        public ulong Pages { get; init; }

        /// <summary>
        /// tiff のときの TFW の blob 番号（種類は file）
        /// </summary>
        [JsonPropertyName("world_file_blob")]
        public ulong? WorldFileBlob { get; init; }

        /// <summary>
        /// ラスターの blob の番号（種類は image）。zm_take で取り出す
        /// </summary>
        [JsonPropertyName("blob")]
        public ulong Blob { get; init; }
    }

    /// <summary>
    /// シーンの文字を置くフォント（決定 0188）
    /// </summary>
    public sealed record SceneFont
    {
        /// <summary>
        /// 文字が指すフォントの名前（ファイルに書かれた元の名前）。書かなければ、名前の合わない文字に使う既定のフォント。同じ名前と、名前のないものは 1 つまで
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// TrueType・OpenType（CFF・CFF2 を含む）のファイルの入力の名前（zm_push で渡したもの）
        /// </summary>
        [JsonPropertyName("input")]
        public string Input { get; init; } = default!;

        /// <summary>
        /// フォントのコレクション（TTC）の中の番号。書かなければ 0
        /// </summary>
        [JsonPropertyName("index")]
        public uint? Index { get; init; }
    }

    /// <summary>
    /// 宣言された高さが当たるフォントの寸法。cap_height は大文字の高さ、em は em、frame はアセンダーとディセンダーを合わせた高さ、capital_a は A の字形の外形の上（A がなければ大文字の高さ。マイナーバージョン 59 から）
    /// </summary>
    public static class HeightReference
    {
        /// <summary>cap_height</summary>
        public const string CapHeight = "cap_height";
        /// <summary>em</summary>
        public const string Em = "em";
        /// <summary>frame</summary>
        public const string Frame = "frame";
        /// <summary>capital_a</summary>
        public const string CapitalA = "capital_a";
    }

    /// <summary>
    /// シーンの要約と、シーンの blob の番号
    /// </summary>
    public sealed record SceneResult
    {
        /// <summary>
        /// 起点の ID
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 起点のビューの番号。ビューでなければ持たない
        /// </summary>
        [JsonPropertyName("view")]
        public ulong? View { get; init; }

        /// <summary>
        /// 起点の座標の単位。用紙とビューからは millimeter
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// 使った弦の誤差（起点の長さ）
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double Tolerance { get; init; }

        /// <summary>
        /// 返した描くものの数
        /// </summary>
        [JsonPropertyName("counts")]
        public SceneCounts Counts { get; init; } = default!;

        /// <summary>
        /// 返した塊の範囲。起点の座標。塊がなければ持たない
        /// </summary>
        [JsonPropertyName("extent")]
        public Extent? Extent { get; init; }

        /// <summary>
        /// シーンの blob の番号（種類は scene）。zm_take で取り出す
        /// </summary>
        [JsonPropertyName("blob")]
        public ulong Blob { get; init; }
    }

    /// <summary>
    /// シーンの描くものの種類ごとの数
    /// </summary>
    public sealed record SceneCounts
    {
        /// <summary>
        /// 塊
        /// </summary>
        [JsonPropertyName("chunks")]
        public ulong Chunks { get; init; }

        /// <summary>
        /// 線（折れ線）
        /// </summary>
        [JsonPropertyName("lines")]
        public ulong Lines { get; init; }

        /// <summary>
        /// 線と面の頂点
        /// </summary>
        [JsonPropertyName("vertices")]
        public ulong Vertices { get; init; }

        /// <summary>
        /// 面
        /// </summary>
        [JsonPropertyName("faces")]
        public ulong Faces { get; init; }

        /// <summary>
        /// 文字
        /// </summary>
        [JsonPropertyName("texts")]
        public ulong Texts { get; init; }

        /// <summary>
        /// 点
        /// </summary>
        [JsonPropertyName("points")]
        public ulong Points { get; init; }

        /// <summary>
        /// 画像
        /// </summary>
        [JsonPropertyName("images")]
        public ulong Images { get; init; }

        /// <summary>
        /// 置いた字形。fonts を書かなければ 0。マイナーバージョン 37 から
        /// </summary>
        [JsonPropertyName("glyphs")]
        public ulong Glyphs { get; init; }
    }

    /// <summary>
    /// 開いた文書を図面モデル（L2）に変換し、起点から配置をたどって、プロファイルの規則と語彙で照合する（決定 0138・0173・0179）。マイナーバージョン 34 から
    /// </summary>
    public sealed record CheckRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "check";

        /// <summary>
        /// 文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// プロファイルの入力の名前の列（zm_push で渡した profile.json）。extends で指す先も、すべて渡す
        /// </summary>
        [JsonPropertyName("profiles")]
        public IReadOnlyList<string> Profiles { get; init; } = default!;

        /// <summary>
        /// 照合に使うプロファイル。profiles の中から選ぶ
        /// </summary>
        [JsonPropertyName("profile")]
        public ProfileRef Profile { get; init; } = default!;

        /// <summary>
        /// たどる起点。実寸の空間・記号の定義の空間・用紙の ID。書かなければ、すべての用紙から、用紙がなければ実寸の空間からたどる
        /// </summary>
        [JsonPropertyName("from")]
        public string? From { get; init; }

        /// <summary>
        /// 起点の用紙のビューの番号。用紙のビューの並びの順で、0 から数える。書けば、そのビューを通した要素と、そのビューの縮尺だけを照合する。from が用紙のときだけ書ける
        /// </summary>
        [JsonPropertyName("view")]
        public ulong? View { get; init; }

        /// <summary>
        /// 照合するファイルの名前（拡張子を含み、フォルダーを含まない）。file-name の規則で比べる。書かなければ、file-name の規則は照合できない（決定 0204）。マイナーバージョン 40 から
        /// </summary>
        [JsonPropertyName("file_name")]
        public string? FileName { get; init; }

        /// <summary>
        /// 返す最初の指摘の位置。前の応答の next_offset を渡す。書かなければ 0
        /// </summary>
        [JsonPropertyName("offset")]
        public ulong? Offset { get; init; }

        /// <summary>
        /// 返す指摘の数の上限。書かなければ 1000
        /// </summary>
        [JsonPropertyName("limit")]
        public uint? Limit { get; init; }

        /// <summary>
        /// 色の表の入力の名前（zm_push で渡したもの）、または組み込みの表 builtin:cad-v1。scene の palette と同じ形。ファイルが RGB を持たない色の RGB を引く
        /// </summary>
        [JsonPropertyName("palette")]
        public string? Palette { get; init; }
    }

    /// <summary>
    /// プロファイルの識別（決定 0138）
    /// </summary>
    public sealed record ProfileRef
    {
        /// <summary>
        /// 基準の系統（mlit-cad など）
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 基準の版（2025-12 など）
        /// </summary>
        [JsonPropertyName("edition")]
        public string Edition { get; init; } = default!;
    }

    /// <summary>
    /// 照合の結果。指摘は offset から limit 個まで
    /// </summary>
    public sealed record CheckResult
    {
        /// <summary>
        /// 照合に使ったプロファイルの鎖。extends の基から順
        /// </summary>
        [JsonPropertyName("chain")]
        public IReadOnlyList<ProfileIdentity> Chain { get; init; } = default!;

        /// <summary>
        /// 照合した規則ごとの数。プロファイルの順。使えない規則は持たず、profile.rule.unsupported の診断で返す
        /// </summary>
        [JsonPropertyName("rules")]
        public IReadOnlyList<CheckRule> Rules { get; init; } = default!;

        /// <summary>
        /// 指摘。規則の順に、規則ごとにたどった順
        /// </summary>
        [JsonPropertyName("findings")]
        public IReadOnlyList<CheckFinding> Findings { get; init; } = default!;

        /// <summary>
        /// 全体の指摘の数
        /// </summary>
        [JsonPropertyName("total")]
        public ulong Total { get; init; }

        /// <summary>
        /// 続きの最初の指摘の位置。続きがなければ持たない
        /// </summary>
        [JsonPropertyName("next_offset")]
        public ulong? NextOffset { get; init; }
    }

    /// <summary>
    /// 照合に使ったプロファイルの識別と、データの直し
    /// </summary>
    public sealed record ProfileIdentity
    {
        /// <summary>
        /// 基準の系統
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 基準の版
        /// </summary>
        [JsonPropertyName("edition")]
        public string Edition { get; init; } = default!;

        /// <summary>
        /// このデータの直し。1 から
        /// </summary>
        [JsonPropertyName("revision")]
        public ulong Revision { get; init; }
    }

    /// <summary>
    /// 規則ごとの数
    /// </summary>
    public sealed record CheckRule
    {
        /// <summary>
        /// 規則の id
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 照合の種類（layer-name など）
        /// </summary>
        [JsonPropertyName("check")]
        public string Check { get; init; } = default!;

        /// <summary>
        /// 指摘の数。照合できなかったものを除く
        /// </summary>
        [JsonPropertyName("findings")]
        public ulong Findings { get; init; }

        /// <summary>
        /// 照合できなかった数
        /// </summary>
        [JsonPropertyName("unsupported")]
        public ulong Unsupported { get; init; }
    }

    /// <summary>
    /// 指摘。diagnostic は診断と同じ形で、describe で文にできる。severity は規則の level で、照合できない値（profile.&lt;種類&gt;.unsupported）は info。count は 1
    /// </summary>
    public sealed record CheckFinding
    {
        /// <summary>
        /// 規則の id
        /// </summary>
        [JsonPropertyName("rule")]
        public string Rule { get; init; } = default!;

        /// <summary>
        /// code・重要度・場所（要素・実効のレイヤ・用紙の ID）・見つけた値
        /// </summary>
        [JsonPropertyName("diagnostic")]
        public Diagnostic Diagnostic { get; init; } = default!;
    }

    /// <summary>
    /// zm_push で渡した IFC（IFC-SPF か ifcZIP）を、zm_push で渡した EXPRESS のスキーマに照らしてチェックする（決定 0207・0216）。インスタンスの実体の名前・抽象・属性の数・値の型・省略を見る。WHERE・UNIQUE・RULE の規則は評価せず、数を返す。zumen は EXPRESS を同梱しない。マイナーバージョン 42 から
    /// </summary>
    public sealed record ValidateRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "validate";

        /// <summary>
        /// IFC の入力の名前（zm_push で渡した .ifc か .ifczip）
        /// </summary>
        [JsonPropertyName("input")]
        public string Input { get; init; } = default!;

        /// <summary>
        /// EXPRESS の入力の名前（zm_push で渡した .exp）
        /// </summary>
        [JsonPropertyName("express")]
        public string Express { get; init; } = default!;

        /// <summary>
        /// 返す最初の指摘の位置。前の応答の next_offset を渡す。書かなければ 0
        /// </summary>
        [JsonPropertyName("offset")]
        public ulong? Offset { get; init; }

        /// <summary>
        /// 返す指摘の数の上限。書かなければ 1000
        /// </summary>
        [JsonPropertyName("limit")]
        public uint? Limit { get; init; }
    }

    /// <summary>
    /// スキーマに照らしたチェックの結果。指摘は offset から limit 個まで。スキーマの名前の違いと評価しない規則は、診断で返す
    /// </summary>
    public sealed record ValidateResult
    {
        /// <summary>
        /// EXPRESS のスキーマの名前（大文字）
        /// </summary>
        [JsonPropertyName("schema")]
        public string Schema { get; init; } = default!;

        /// <summary>
        /// IFC の FILE_SCHEMA の名前
        /// </summary>
        [JsonPropertyName("file_schema")]
        public string FileSchema { get; init; } = default!;

        /// <summary>
        /// EXPRESS のバイト列のハッシュ（v2: と 32 桁の 16 進）。どの EXPRESS でチェックしたかを残す
        /// </summary>
        [JsonPropertyName("express_hash")]
        public string ExpressHash { get; init; } = default!;

        /// <summary>
        /// 評価しなかった規則（WHERE・UNIQUE・RULE）の数。確認できなかった項目
        /// </summary>
        [JsonPropertyName("rules_not_evaluated")]
        public ulong RulesNotEvaluated { get; init; }

        /// <summary>
        /// 指摘。インスタンスの番号の順に、属性の順。診断と同じ形で、describe で文にできる。count は 1
        /// </summary>
        [JsonPropertyName("findings")]
        public IReadOnlyList<Diagnostic> Findings { get; init; } = default!;

        /// <summary>
        /// 全体の指摘の数
        /// </summary>
        [JsonPropertyName("total")]
        public ulong Total { get; init; }

        /// <summary>
        /// 続きの最初の指摘の位置。続きがなければ持たない
        /// </summary>
        [JsonPropertyName("next_offset")]
        public ulong? NextOffset { get; init; }
    }

    /// <summary>
    /// レビューの文書（決定 0214・0218）の 1 つの対象を、開いた図面の文書のバージョンへ移す。要素の参照を図面の要素の ID で引き、参照ごとに unchanged・changed・removed を返す。場所と図形に元のバージョンのハッシュと状態を書き、対象のハッシュを文書のハッシュにする。2D の点は動かさない。移した文書は blobs の file で返す。マイナーバージョン 43 から
    /// </summary>
    public sealed record ReviewCarryRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "review_carry";

        /// <summary>
        /// 新しいバージョンの文書の名前。open で作ったもの。マイナーバージョン 44 から、IFC の建物モデルの文書も渡せ、要素の参照を建物モデルの要素の ID とハッシュで引く
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// レビューの文書の入力の名前（zm_push で渡した JSON）
        /// </summary>
        [JsonPropertyName("review")]
        public string Review { get; init; } = default!;

        /// <summary>
        /// 移す対象の ID。レビューの文書の targets の id
        /// </summary>
        [JsonPropertyName("target")]
        public string Target { get; init; } = default!;

        /// <summary>
        /// 返す最初の参照の位置。前の応答の next_offset を渡す。書かなければ 0
        /// </summary>
        [JsonPropertyName("offset")]
        public ulong? Offset { get; init; }

        /// <summary>
        /// 返す参照の数の上限。書かなければ 1000
        /// </summary>
        [JsonPropertyName("limit")]
        public uint? Limit { get; init; }
    }

    /// <summary>
    /// 移した結果。参照は offset から limit 個まで。移した文書は blobs の file で返す
    /// </summary>
    public sealed record ReviewCarryResult
    {
        /// <summary>
        /// 移す前の対象のハッシュ
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 移した後の対象のハッシュ。文書のハッシュ
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 要素の参照ごとの状態。指摘の順に、場所の順、参照の順
        /// </summary>
        [JsonPropertyName("references")]
        public IReadOnlyList<CarriedReference> References { get; init; } = default!;

        /// <summary>
        /// 全体の参照の数
        /// </summary>
        [JsonPropertyName("total")]
        public ulong Total { get; init; }

        /// <summary>
        /// 続きの最初の参照の位置。続きがなければ持たない
        /// </summary>
        [JsonPropertyName("next_offset")]
        public ulong? NextOffset { get; init; }
    }

    /// <summary>
    /// 移した要素の参照
    /// </summary>
    public sealed record CarriedReference
    {
        /// <summary>
        /// 指摘の ID
        /// </summary>
        [JsonPropertyName("topic")]
        public string Topic { get; init; } = default!;

        /// <summary>
        /// 場所の ID
        /// </summary>
        [JsonPropertyName("location")]
        public string Location { get; init; } = default!;

        /// <summary>
        /// 要素の ID
        /// </summary>
        [JsonPropertyName("element")]
        public string Element { get; init; } = default!;

        /// <summary>
        /// 状態
        /// </summary>
        [JsonPropertyName("state")]
        public string State { get; init; } = default!;
    }

    /// <summary>
    /// 移したときの状態（決定 0214）。unchanged は要素のハッシュが同じ、changed は違うか元のハッシュがない、removed は新しいバージョンに要素がない
    /// </summary>
    public static class CarriedState
    {
        /// <summary>unchanged</summary>
        public const string Unchanged = "unchanged";
        /// <summary>changed</summary>
        public const string Changed = "changed";
        /// <summary>removed</summary>
        public const string Removed = "removed";
    }

    /// <summary>
    /// 開いた文書を check と同じに照合し、選んだ指摘だけを開いた指摘としてレビューの文書（決定 0214・0218）に足す。指摘の ID は対象のハッシュ・規則・診断から決め、取り込み済みの指摘は足さない。足した文書は blobs の file で返す。マイナーバージョン 43 から
    /// </summary>
    public sealed record ReviewAdoptRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "review_adopt";

        /// <summary>
        /// 照合する文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// プロファイルの入力の名前の列（zm_push で渡した profile.json）。extends で指す先も、すべて渡す
        /// </summary>
        [JsonPropertyName("profiles")]
        public IReadOnlyList<string> Profiles { get; init; } = default!;

        /// <summary>
        /// 照合に使うプロファイル。profiles の中から選ぶ
        /// </summary>
        [JsonPropertyName("profile")]
        public ProfileRef Profile { get; init; } = default!;

        /// <summary>
        /// たどる起点。実寸の空間・記号の定義の空間・用紙の ID。書かなければ、すべての用紙から、用紙がなければ実寸の空間からたどる
        /// </summary>
        [JsonPropertyName("from")]
        public string? From { get; init; }

        /// <summary>
        /// 起点の用紙のビューの番号。用紙のビューの並びの順で、0 から数える。書けば、そのビューを通した要素と、そのビューの縮尺だけを照合する。from が用紙のときだけ書ける
        /// </summary>
        [JsonPropertyName("view")]
        public ulong? View { get; init; }

        /// <summary>
        /// 照合するファイルの名前（拡張子を含み、フォルダーを含まない）。file-name の規則で比べる。書かなければ、file-name の規則は照合できない（決定 0204）。マイナーバージョン 40 から
        /// </summary>
        [JsonPropertyName("file_name")]
        public string? FileName { get; init; }

        /// <summary>
        /// 色の表の入力の名前（zm_push で渡したもの）、または組み込みの表 builtin:cad-v1。scene の palette と同じ形。ファイルが RGB を持たない色の RGB を引く
        /// </summary>
        [JsonPropertyName("palette")]
        public string? Palette { get; init; }

        /// <summary>
        /// 足す先のレビューの文書の入力の名前（zm_push で渡した JSON）。書かなければ空の文書に足す
        /// </summary>
        [JsonPropertyName("review")]
        public string? Review { get; init; }

        /// <summary>
        /// 指摘が指す対象の ID。文書になければ、文書の形式とハッシュで足す
        /// </summary>
        [JsonPropertyName("target")]
        public string Target { get; init; } = default!;

        /// <summary>
        /// 取り込む指摘の番号の列。check の指摘の並びの順で、0 から数える
        /// </summary>
        [JsonPropertyName("findings")]
        public IReadOnlyList<ulong> Findings { get; init; } = default!;
    }

    /// <summary>
    /// 取り込んだ結果。足した文書は blobs の file で返す
    /// </summary>
    public sealed record ReviewAdoptResult
    {
        /// <summary>
        /// 足した指摘の ID。取り込み済みで足さなかった指摘は持たない
        /// </summary>
        [JsonPropertyName("added")]
        public IReadOnlyList<string> Added { get; init; } = default!;

        /// <summary>
        /// 足した後の文書の指摘の数
        /// </summary>
        [JsonPropertyName("topics")]
        public ulong Topics { get; init; }
    }

    /// <summary>
    /// レビューの文書（決定 0214・0295）の 1 つの対象の図形と指摘の場所を、開いた図面の起点で、図面とは別の 2D のシーンにして blob で返す。対象の形式とハッシュは開いた文書から作り、文書の対象と合わなければ描かない。シーンの配置は scene と同じ schema/scene.toml。色・線幅・寸法は style で明示し、文書の値から推測しない。レビューの文書と図面は変えない。マイナーバージョン 95 から
    /// </summary>
    public sealed record ReviewSceneRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "review_scene";

        /// <summary>
        /// 対象の図面の文書の名前。open で作ったもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// レビューの文書の入力の名前（zm_push で渡した JSON）
        /// </summary>
        [JsonPropertyName("review")]
        public string Review { get; init; } = default!;

        /// <summary>
        /// 描く対象の ID。レビューの文書の targets の id
        /// </summary>
        [JsonPropertyName("target")]
        public string Target { get; init; } = default!;

        /// <summary>
        /// 起点。実寸の空間・記号の定義の空間・用紙の ID（scene と同じ）。文書の図形・場所の view がこの起点を指すものだけを描く
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 起点の用紙のビューの番号。0 から数える。from が用紙のときだけ書ける。書けば、文書の view が用紙の ID に /view/&lt;番号&gt; を足した値の項目だけを描く
        /// </summary>
        [JsonPropertyName("view")]
        public ulong? View { get; init; }

        /// <summary>
        /// [x の最小, y の最小, x の最大, y の最大]。起点の座標の長方形。範囲の重なる塊だけを返す
        /// </summary>
        [JsonPropertyName("region")]
        public IReadOnlyList<double>? Region { get; init; }

        /// <summary>
        /// 弦の誤差（起点の長さ）。0 より大きい有限値。既定値を補わない
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double Tolerance { get; init; }

        /// <summary>
        /// 文字を置くフォント（scene と同じ）。style の font の名前で引く。書かなければ字形を置かず、注記の枠を文字高と字数から概算して診断する
        /// </summary>
        [JsonPropertyName("fonts")]
        public IReadOnlyList<SceneFont>? Fonts { get; init; }

        /// <summary>
        /// 選んだ項目に共通で当てる色と寸法
        /// </summary>
        [JsonPropertyName("style")]
        public ReviewSceneStyle Style { get; init; } = default!;
    }

    /// <summary>
    /// レビューの図形の色と寸法。幾何の寸法は起点の単位、線幅だけは用紙の mm。文書には保存しない
    /// </summary>
    public sealed record ReviewSceneStyle
    {
        /// <summary>
        /// 線・面・文字の色。#rrggbb
        /// </summary>
        [JsonPropertyName("color")]
        public string Color { get; init; } = default!;

        /// <summary>
        /// 用紙の mm の線幅。0 以上の有限値。0 はもっとも細い線
        /// </summary>
        [JsonPropertyName("line_weight")]
        public double LineWeight { get; init; }

        /// <summary>
        /// 起点の単位での文字の高さ。正の有限値
        /// </summary>
        [JsonPropertyName("text_height")]
        public double TextHeight { get; init; }

        /// <summary>
        /// 起点の単位での注記の枠の余白。0 以上の有限値
        /// </summary>
        [JsonPropertyName("text_padding")]
        public double TextPadding { get; init; }

        /// <summary>
        /// 起点の単位での矢じりの長さ。正の有限値
        /// </summary>
        [JsonPropertyName("arrow_length")]
        public double ArrowLength { get; init; }

        /// <summary>
        /// 赤線の矢じりを置く端
        /// </summary>
        [JsonPropertyName("arrows")]
        public string Arrows { get; init; } = default!;

        /// <summary>
        /// 雲の円弧の弦の長さの上限。起点の単位の正の有限値
        /// </summary>
        [JsonPropertyName("cloud_pitch")]
        public double CloudPitch { get; init; }

        /// <summary>
        /// 写真と指摘の位置の記号の直径。起点の単位の正の有限値
        /// </summary>
        [JsonPropertyName("marker_size")]
        public double MarkerSize { get; init; }

        /// <summary>
        /// fonts から引くフォントの名前。書かなければ名前のないフォント
        /// </summary>
        [JsonPropertyName("font")]
        public string? Font { get; init; }
    }

    /// <summary>
    /// 赤線の矢じりを置く端。none は置かない、start は最初の端点、end は最後の端点、both は両端
    /// </summary>
    public static class ReviewArrows
    {
        /// <summary>none</summary>
        public const string None = "none";
        /// <summary>start</summary>
        public const string Start = "start";
        /// <summary>end</summary>
        public const string End = "end";
        /// <summary>both</summary>
        public const string Both = "both";
    }

    /// <summary>
    /// レビューのシーンの要約と、シーンの blob の番号、シーンの ID から元の図形・場所への対応
    /// </summary>
    public sealed record ReviewSceneResult
    {
        /// <summary>
        /// 起点の ID
        /// </summary>
        [JsonPropertyName("from")]
        public string From { get; init; } = default!;

        /// <summary>
        /// 起点のビューの番号。ビューでなければ持たない
        /// </summary>
        [JsonPropertyName("view")]
        public ulong? View { get; init; }

        /// <summary>
        /// 起点の座標の単位。用紙とビューからは millimeter。単位の不明な空間は unknown のまま
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// 使った弦の誤差（起点の長さ）
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double Tolerance { get; init; }

        /// <summary>
        /// 返した描くものの数
        /// </summary>
        [JsonPropertyName("counts")]
        public SceneCounts Counts { get; init; } = default!;

        /// <summary>
        /// 返した塊の範囲。起点の座標。塊がなければ持たない
        /// </summary>
        [JsonPropertyName("extent")]
        public Extent? Extent { get; init; }

        /// <summary>
        /// 描いた図形・場所ごとの対応。描く順（文書の markups の順、続いて topics と各指摘の locations の順）
        /// </summary>
        [JsonPropertyName("sources")]
        public IReadOnlyList<ReviewSceneSource> Sources { get; init; } = default!;

        /// <summary>
        /// シーンの blob の番号（種類は scene）。zm_take で取り出す
        /// </summary>
        [JsonPropertyName("blob")]
        public ulong Blob { get; init; }
    }

    /// <summary>
    /// シーンの ID（シーンの entity_ids）から、元のレビューの文書の図形か指摘の場所へ戻す対応
    /// </summary>
    public sealed record ReviewSceneSource
    {
        /// <summary>
        /// シーンの ID。review/markup/&lt;hex&gt; か review/location/&lt;hex&gt;/&lt;hex&gt;
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 元の項目の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 元の図形の ID。kind が markup のときだけ持つ
        /// </summary>
        [JsonPropertyName("markup")]
        public string? Markup { get; init; }

        /// <summary>
        /// 元の指摘の ID。kind が location のときだけ持つ
        /// </summary>
        [JsonPropertyName("topic")]
        public string? Topic { get; init; }

        /// <summary>
        /// 元の場所の ID。kind が location のときだけ持つ
        /// </summary>
        [JsonPropertyName("location")]
        public string? Location { get; init; }
    }

    /// <summary>
    /// シーンの ID の元の項目の種類。markup はレビューの文書の図形、location は指摘の中の場所
    /// </summary>
    public static class ReviewSceneSourceKind
    {
        /// <summary>markup</summary>
        public const string Markup = "markup";
        /// <summary>location</summary>
        public const string Location = "location";
    }

    /// <summary>
    /// 開いた IFC から階の平面図、または指定した鉛直面の断面図・立面図を作る。平面は storey と height、鉛直面は vertical を指定する
    /// </summary>
    public sealed record BuildingDrawingRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "building_drawing";

        /// <summary>
        /// 開いた IFC の文書名
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 作る図面の文書名
        /// </summary>
        [JsonPropertyName("to")]
        public string To { get; init; } = default!;

        /// <summary>
        /// プロジェクト座標系の鉛直面。マイナーバージョン 117 から
        /// </summary>
        [JsonPropertyName("vertical")]
        public BuildingVerticalView? Vertical { get; init; }

        /// <summary>
        /// 切る高さの基準となる階の要素 ID
        /// </summary>
        [JsonPropertyName("storey")]
        public string? Storey { get; init; }

        /// <summary>
        /// 切る高さ・見る深さ・許容差・弦の誤差の長さの単位。unknown は使えない
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// 階から切る面までの高さ
        /// </summary>
        [JsonPropertyName("height")]
        public double? Height { get; init; }

        /// <summary>
        /// 切る面から向こうに見る深さ。正の値
        /// </summary>
        [JsonPropertyName("depth")]
        public double Depth { get; init; }

        /// <summary>
        /// 用紙の縮尺の分母。正の値
        /// </summary>
        [JsonPropertyName("scale")]
        public double Scale { get; init; }

        /// <summary>
        /// 同じ点とみなす格子の幅。正の値
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double Tolerance { get; init; }

        /// <summary>
        /// 曲線の近似に使う弦の誤差。正の値
        /// </summary>
        [JsonPropertyName("chord")]
        public double Chord { get; init; }
    }

    /// <summary>
    /// プロジェクト座標系の 2 点を結ぶ鉛直面。図面の縦は上向き、原点は始点。長さは要求の unit
    /// </summary>
    public sealed record BuildingVerticalView
    {
        /// <summary>
        /// 図面の原点 [x,y,z]
        /// </summary>
        [JsonPropertyName("start")]
        public IReadOnlyList<double> Start { get; init; } = default!;

        /// <summary>
        /// 横軸の方向を決める終点 [x,y,z]。始点と同じ z で、xy は異なる
        /// </summary>
        [JsonPropertyName("end")]
        public IReadOnlyList<double> End { get; init; } = default!;

        /// <summary>
        /// 始点から終点へ向かって見る側
        /// </summary>
        [JsonPropertyName("side")]
        public string Side { get; init; } = default!;

        /// <summary>
        /// 断面図か立面図
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;
    }

    /// <summary>
    /// 始点から終点に向かって左側・右側のどちらから見るか
    /// </summary>
    public static class BuildingViewSide
    {
        /// <summary>left</summary>
        public const string Left = "left";
        /// <summary>right</summary>
        public const string Right = "right";
    }

    /// <summary>
    /// section は切断線と見え掛かり、elevation は見え掛かりを出す
    /// </summary>
    public static class BuildingVerticalKind
    {
        /// <summary>section</summary>
        public const string Section = "section";
        /// <summary>elevation</summary>
        public const string Elevation = "elevation";
    }

    /// <summary>
    /// 実寸の線と用紙のビューを持つ図面。線の拡張 zumen.building.drawing に派生 ID・役割・元の要素と形の出所を持つ
    /// </summary>
    public sealed record BuildingDrawingResult
    {
        /// <summary>
        /// 作った図面の文書名
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 図面モデルのバイナリの blob 番号。種類は drawing
        /// </summary>
        [JsonPropertyName("blob")]
        public ulong Blob { get; init; }

        /// <summary>
        /// 図面に書いた線の数
        /// </summary>
        [JsonPropertyName("lines")]
        public ulong Lines { get; init; }

        /// <summary>
        /// 切り出しで形状の欠落がなかったか
        /// </summary>
        [JsonPropertyName("complete")]
        public bool Complete { get; init; }

        /// <summary>
        /// 形状の評価が完全でなかった要素の数
        /// </summary>
        [JsonPropertyName("evaluation_failures")]
        public ulong EvaluationFailures { get; init; }

        /// <summary>
        /// 投影や切り口の計算に失敗した部品の数
        /// </summary>
        [JsonPropertyName("projection_failures")]
        public ulong ProjectionFailures { get; init; }

        /// <summary>
        /// 格子で点などへ縮んだ辺や輪郭の数
        /// </summary>
        [JsonPropertyName("collapsed")]
        public ulong Collapsed { get; init; }
    }

    /// <summary>
    /// 開いた IFC の建物モデル（決定 0207・0219）の要約を返す。マイナーバージョン 44 から
    /// </summary>
    public sealed record BuildingRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "building";

        /// <summary>
        /// 文書の名前。open で IFC を開いたもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;
    }

    /// <summary>
    /// 建物モデルの要約
    /// </summary>
    public sealed record BuildingResult
    {
        /// <summary>
        /// IFC のスキーマの名前（FILE_SCHEMA の最初）
        /// </summary>
        [JsonPropertyName("schema")]
        public string Schema { get; init; } = default!;

        /// <summary>
        /// 入力のバイト列のハッシュ。review_carry の対象のバージョンに使う
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// プロジェクトの要素の ID。なければ持たない
        /// </summary>
        [JsonPropertyName("project")]
        public string? Project { get; init; }

        /// <summary>
        /// プロジェクトの名前。なければ持たない
        /// </summary>
        [JsonPropertyName("project_name")]
        public string? ProjectName { get; init; }

        /// <summary>
        /// プロジェクトの単位
        /// </summary>
        [JsonPropertyName("units")]
        public IReadOnlyList<BuildingUnit> Units { get; init; } = default!;

        /// <summary>
        /// 要素の数
        /// </summary>
        [JsonPropertyName("elements")]
        public ulong Elements { get; init; }

        /// <summary>
        /// クラスごとの要素の数。クラスの名前の順
        /// </summary>
        [JsonPropertyName("classes")]
        public IReadOnlyList<ClassCount> Classes { get; init; } = default!;
    }

    /// <summary>
    /// 単位
    /// </summary>
    public sealed record BuildingUnit
    {
        /// <summary>
        /// 単位の種類（LENGTHUNIT・AREAUNIT など）
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// SI の接頭辞（MILLI など）
        /// </summary>
        [JsonPropertyName("prefix")]
        public string? Prefix { get; init; }

        /// <summary>
        /// 単位の名前（METRE、換算する単位なら inch など）
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 換算する単位の、SI の単位での大きさ。SI の単位は持たない
        /// </summary>
        [JsonPropertyName("scale")]
        public double? Scale { get; init; }
    }

    /// <summary>
    /// クラスの要素の数
    /// </summary>
    public sealed record ClassCount
    {
        /// <summary>
        /// IFC のクラスの名前（IfcWall など）
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 要素の数
        /// </summary>
        [JsonPropertyName("count")]
        public ulong Count { get; init; }
    }

    /// <summary>
    /// 開いた IFC の建物モデルの要素を、書いた順に返す。コンポーネントは components で選ぶ（決定 0207・0219）。マイナーバージョン 44 から
    /// </summary>
    public sealed record BuildingElementsRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "building_elements";

        /// <summary>
        /// 文書の名前。open で IFC を開いたもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 返す要素の ID。書けば、その要素だけを、書いた順に返す。ない ID は返さない
        /// </summary>
        [JsonPropertyName("ids")]
        public IReadOnlyList<string>? Ids { get; init; }

        /// <summary>
        /// IFC のクラスの名前。書けば、そのクラスの要素だけを返す。大文字と小文字を区別しない
        /// </summary>
        [JsonPropertyName("class")]
        public string? Class { get; init; }

        /// <summary>
        /// 返すコンポーネントの名前。1 つ以上で、重ねない。書かなければ class と identity を返す
        /// </summary>
        [JsonPropertyName("components")]
        public IReadOnlyList<string>? Components { get; init; }

        /// <summary>
        /// 返す最初の位置。前の応答の next_offset を渡す。書かなければ 0
        /// </summary>
        [JsonPropertyName("offset")]
        public ulong? Offset { get; init; }

        /// <summary>
        /// 返す数の上限。書かなければ 1000
        /// </summary>
        [JsonPropertyName("limit")]
        public uint? Limit { get; init; }

        /// <summary>
        /// 結果の返し方。省略または json は従来どおり elements に返す。arrow または tsv を指定すると elements は空にし、blobs に表の blob を登録して blob に番号を返す。マイナーバージョン 118 から
        /// </summary>
        [JsonPropertyName("format")]
        public string? Format { get; init; }
    }

    /// <summary>
    /// building_elements で返すコンポーネント（決定 0207）。relations は索引から求める子・参照・型の実例・開口・埋める要素・構成員
    /// </summary>
    public static class BuildingComponent
    {
        /// <summary>identity</summary>
        public const string Identity = "identity";
        /// <summary>class</summary>
        public const string Class = "class";
        /// <summary>classification</summary>
        public const string Classification = "classification";
        /// <summary>spatial</summary>
        public const string Spatial = "spatial";
        /// <summary>parent</summary>
        public const string Parent = "parent";
        /// <summary>placement</summary>
        public const string Placement = "placement";
        /// <summary>type_of</summary>
        public const string TypeOf = "type_of";
        /// <summary>properties</summary>
        public const string Properties = "properties";
        /// <summary>quantities</summary>
        public const string Quantities = "quantities";
        /// <summary>material</summary>
        public const string Material = "material";
        /// <summary>opening</summary>
        public const string Opening = "opening";
        /// <summary>joinery</summary>
        public const string Joinery = "joinery";
        /// <summary>group</summary>
        public const string Group = "group";
        /// <summary>connection</summary>
        public const string Connection = "connection";
        /// <summary>level</summary>
        public const string Level = "level";
        /// <summary>zone</summary>
        public const string Zone = "zone";
        /// <summary>style</summary>
        public const string Style = "style";
        /// <summary>relations</summary>
        public const string Relations = "relations";
    }

    /// <summary>
    /// 要素の一覧。offset から limit 個まで
    /// </summary>
    public sealed record BuildingElementsResult
    {
        /// <summary>
        /// 要素
        /// </summary>
        [JsonPropertyName("elements")]
        public IReadOnlyList<BuildingElement> Elements { get; init; } = default!;

        /// <summary>
        /// 選んだ要素の数
        /// </summary>
        [JsonPropertyName("total")]
        public ulong Total { get; init; }

        /// <summary>
        /// 続きの最初の位置。続きがなければ持たない
        /// </summary>
        [JsonPropertyName("next_offset")]
        public ulong? NextOffset { get; init; }

        /// <summary>
        /// format に arrow または tsv を指定したときの表の blob 番号。json または省略時は持たない。マイナーバージョン 118 から
        /// </summary>
        [JsonPropertyName("blob")]
        public uint? Blob { get; init; }
    }

    /// <summary>
    /// 建物モデルの要素。コンポーネントは、選んだもののうち要素が持つものだけを持つ
    /// </summary>
    public sealed record BuildingElement
    {
        /// <summary>
        /// 要素の ID（GlobalId か、i と番号）
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 要素のコンポーネントのハッシュ（v1: と 32 桁の 16 進、決定 0207）
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 名前・説明・タグ・長い名前
        /// </summary>
        [JsonPropertyName("identity")]
        public IdentityComponent? Identity { get; init; }

        /// <summary>
        /// クラス
        /// </summary>
        [JsonPropertyName("class")]
        public ClassComponent? Class { get; init; }

        /// <summary>
        /// 分類の参照
        /// </summary>
        [JsonPropertyName("classification")]
        public IReadOnlyList<ClassificationReference>? Classification { get; init; }

        /// <summary>
        /// 空間の要素の種類と高さ
        /// </summary>
        [JsonPropertyName("spatial")]
        public SpatialComponent? Spatial { get; init; }

        /// <summary>
        /// 親と、参照される空間
        /// </summary>
        [JsonPropertyName("parent")]
        public ParentComponent? Parent { get; init; }

        /// <summary>
        /// 配置
        /// </summary>
        [JsonPropertyName("placement")]
        public PlacementComponent? Placement { get; init; }

        /// <summary>
        /// 型の要素の ID
        /// </summary>
        [JsonPropertyName("type_of")]
        public string? TypeOf { get; init; }

        /// <summary>
        /// プロパティのセット
        /// </summary>
        [JsonPropertyName("properties")]
        public IReadOnlyList<PropertySet>? Properties { get; init; }

        /// <summary>
        /// 数量のセット
        /// </summary>
        [JsonPropertyName("quantities")]
        public IReadOnlyList<QuantitySet>? Quantities { get; init; }

        /// <summary>
        /// 材料
        /// </summary>
        [JsonPropertyName("material")]
        public MaterialComponent? Material { get; init; }

        /// <summary>
        /// 建具の元の全幅と全高。開口や数量からの推定は含まない
        /// </summary>
        [JsonPropertyName("joinery")]
        public JoineryComponent? Joinery { get; init; }

        /// <summary>
        /// 開口と、埋める要素
        /// </summary>
        [JsonPropertyName("opening")]
        public OpeningComponent? Opening { get; init; }

        /// <summary>
        /// 属するグループの要素の ID
        /// </summary>
        [JsonPropertyName("group")]
        public IReadOnlyList<string>? Group { get; init; }

        /// <summary>
        /// 接続
        /// </summary>
        [JsonPropertyName("connection")]
        public IReadOnlyList<ConnectionLink>? Connection { get; init; }

        /// <summary>
        /// レベル
        /// </summary>
        [JsonPropertyName("level")]
        public LevelComponent? Level { get; init; }

        /// <summary>
        /// 区画
        /// </summary>
        [JsonPropertyName("zone")]
        public ZoneComponent? Zone { get; init; }

        /// <summary>
        /// 表示のスタイル
        /// </summary>
        [JsonPropertyName("style")]
        public StyleComponent? Style { get; init; }

        /// <summary>
        /// 索引から求める関係
        /// </summary>
        [JsonPropertyName("relations")]
        public RelationsComponent? Relations { get; init; }
    }

    /// <summary>
    /// 名前・説明・タグ・長い名前
    /// </summary>
    public sealed record IdentityComponent
    {
        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 説明
        /// </summary>
        [JsonPropertyName("description")]
        public string? Description { get; init; }

        /// <summary>
        /// タグ
        /// </summary>
        [JsonPropertyName("tag")]
        public string? Tag { get; init; }

        /// <summary>
        /// 長い名前
        /// </summary>
        [JsonPropertyName("long_name")]
        public string? LongName { get; init; }
    }

    /// <summary>
    /// クラス
    /// </summary>
    public sealed record ClassComponent
    {
        /// <summary>
        /// IFC4 のクラスの名前。IFC2X3 の StandardCase などは、元の名前を original に残して直す
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// PredefinedType
        /// </summary>
        [JsonPropertyName("predefined")]
        public string? Predefined { get; init; }

        /// <summary>
        /// ObjectType など、USERDEFINED のときの名前
        /// </summary>
        [JsonPropertyName("user_defined")]
        public string? UserDefined { get; init; }

        /// <summary>
        /// ファイルに書いた実体の名前
        /// </summary>
        [JsonPropertyName("original")]
        public string Original { get; init; } = default!;
    }

    /// <summary>
    /// 分類の参照
    /// </summary>
    public sealed record ClassificationReference
    {
        /// <summary>
        /// 分類の体系の名前
        /// </summary>
        [JsonPropertyName("system")]
        public string? System { get; init; }

        /// <summary>
        /// 体系のバージョン
        /// </summary>
        [JsonPropertyName("edition")]
        public string? Edition { get; init; }

        /// <summary>
        /// 分類の記号
        /// </summary>
        [JsonPropertyName("code")]
        public string? Code { get; init; }

        /// <summary>
        /// 分類の名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }
    }

    /// <summary>
    /// 単位とともに持つ値
    /// </summary>
    public sealed record Measured
    {
        /// <summary>
        /// 値
        /// </summary>
        [JsonPropertyName("value")]
        public double Value { get; init; }

        /// <summary>
        /// 単位。解けなければ持たない
        /// </summary>
        [JsonPropertyName("unit")]
        public BuildingUnit? Unit { get; init; }
    }

    /// <summary>
    /// 空間の要素
    /// </summary>
    public sealed record SpatialComponent
    {
        /// <summary>
        /// site・building・storey・space・spatial_zone か、元の実体の名前
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 高さ
        /// </summary>
        [JsonPropertyName("elevation")]
        public Measured? Elevation { get; init; }

        /// <summary>
        /// 基準の高さ
        /// </summary>
        [JsonPropertyName("ref_elevation")]
        public Measured? RefElevation { get; init; }
    }

    /// <summary>
    /// 親
    /// </summary>
    public sealed record ParentComponent
    {
        /// <summary>
        /// 親の要素
        /// </summary>
        [JsonPropertyName("of")]
        public Membership? Of { get; init; }

        /// <summary>
        /// 参照される空間の要素の ID
        /// </summary>
        [JsonPropertyName("referenced_in")]
        public IReadOnlyList<string> ReferencedIn { get; init; } = default!;
    }

    /// <summary>
    /// 親との関係
    /// </summary>
    public sealed record Membership
    {
        /// <summary>
        /// 親の要素の ID
        /// </summary>
        [JsonPropertyName("target")]
        public string Target { get; init; } = default!;

        /// <summary>
        /// 関係の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 入れ子の順。0 から
        /// </summary>
        [JsonPropertyName("order")]
        public ulong? Order { get; init; }
    }

    /// <summary>
    /// 配置
    /// </summary>
    public sealed record PlacementComponent
    {
        /// <summary>
        /// 配置の親の要素の ID
        /// </summary>
        [JsonPropertyName("relative_to")]
        public string? RelativeTo { get; init; }

        /// <summary>
        /// 親をたどった世界の変換。3 行 4 列（回転と移動）。解けなければ持たない
        /// </summary>
        [JsonPropertyName("world")]
        public IReadOnlyList<IReadOnlyList<double>>? World { get; init; }

        /// <summary>
        /// 解けなかった配置の実体の名前
        /// </summary>
        [JsonPropertyName("unsupported")]
        public string? Unsupported { get; init; }
    }

    /// <summary>
    /// 値
    /// </summary>
    public sealed record BuildingValue
    {
        /// <summary>
        /// 値の型の名前（IfcLengthMeasure・IfcLabel など）
        /// </summary>
        [JsonPropertyName("type_name")]
        public string? TypeName { get; init; }

        /// <summary>
        /// 値の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// real と、2^53 − 1 までの integer の値
        /// </summary>
        [JsonPropertyName("number")]
        public double? Number { get; init; }

        /// <summary>
        /// text と enumeration の値と、2^53 − 1 を超える integer の値
        /// </summary>
        [JsonPropertyName("text")]
        public string? Text { get; init; }

        /// <summary>
        /// boolean と logical の値。logical の不明は持たない
        /// </summary>
        [JsonPropertyName("boolean")]
        public bool? Boolean { get; init; }

        /// <summary>
        /// element の要素の ID
        /// </summary>
        [JsonPropertyName("element")]
        public string? Element { get; init; }

        /// <summary>
        /// list の値
        /// </summary>
        [JsonPropertyName("items")]
        public IReadOnlyList<BuildingValue>? Items { get; init; }
    }

    /// <summary>
    /// プロパティのセット
    /// </summary>
    public sealed record PropertySet
    {
        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// プロパティ
        /// </summary>
        [JsonPropertyName("properties")]
        public IReadOnlyList<Property> Properties { get; init; } = default!;
    }

    /// <summary>
    /// プロパティ
    /// </summary>
    public sealed record Property
    {
        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 値。値がなければ持たない
        /// </summary>
        [JsonPropertyName("value")]
        public BuildingValue? Value { get; init; }

        /// <summary>
        /// 単位
        /// </summary>
        [JsonPropertyName("unit")]
        public BuildingUnit? Unit { get; init; }
    }

    /// <summary>
    /// 数量のセット
    /// </summary>
    public sealed record QuantitySet
    {
        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 計測の方法
        /// </summary>
        [JsonPropertyName("method")]
        public string? Method { get; init; }

        /// <summary>
        /// 数量
        /// </summary>
        [JsonPropertyName("quantities")]
        public IReadOnlyList<Quantity> Quantities { get; init; } = default!;
    }

    /// <summary>
    /// 数量
    /// </summary>
    public sealed record Quantity
    {
        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 値
        /// </summary>
        [JsonPropertyName("value")]
        public Measured Value { get; init; } = default!;

        /// <summary>
        /// 式
        /// </summary>
        [JsonPropertyName("formula")]
        public string? Formula { get; init; }
    }

    /// <summary>
    /// 材料
    /// </summary>
    public sealed record MaterialComponent
    {
        /// <summary>
        /// 材料の組み方
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 部分
        /// </summary>
        [JsonPropertyName("parts")]
        public IReadOnlyList<MaterialPart> Parts { get; init; } = default!;

        /// <summary>
        /// 層の向き
        /// </summary>
        [JsonPropertyName("direction")]
        public string? Direction { get; init; }

        /// <summary>
        /// 層の基準からのずれ
        /// </summary>
        [JsonPropertyName("offset")]
        public Measured? Offset { get; init; }
    }

    /// <summary>
    /// 材料の部分
    /// </summary>
    public sealed record MaterialPart
    {
        /// <summary>
        /// 材料の要素の ID
        /// </summary>
        [JsonPropertyName("material")]
        public string? Material { get; init; }

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 厚さ
        /// </summary>
        [JsonPropertyName("thickness")]
        public Measured? Thickness { get; init; }
    }

    /// <summary>
    /// 建具の実例に直接記録された寸法。値を持たない属性は省く
    /// </summary>
    public sealed record JoineryComponent
    {
        /// <summary>
        /// 建具自体の全幅。IFC の OverallWidth
        /// </summary>
        [JsonPropertyName("overall_width")]
        public Measured? OverallWidth { get; init; }

        /// <summary>
        /// 建具自体の全高。IFC の OverallHeight
        /// </summary>
        [JsonPropertyName("overall_height")]
        public Measured? OverallHeight { get; init; }
    }

    /// <summary>
    /// 開口
    /// </summary>
    public sealed record OpeningComponent
    {
        /// <summary>
        /// この開口が穴を開ける要素の ID
        /// </summary>
        [JsonPropertyName("voids")]
        public string? Voids { get; init; }

        /// <summary>
        /// この要素が埋める開口の要素の ID
        /// </summary>
        [JsonPropertyName("fills")]
        public string? Fills { get; init; }
    }

    /// <summary>
    /// 接続
    /// </summary>
    public sealed record ConnectionLink
    {
        /// <summary>
        /// 関係の実体の名前
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 接続する要素の ID
        /// </summary>
        [JsonPropertyName("target")]
        public string Target { get; init; } = default!;
    }

    /// <summary>
    /// レベル
    /// </summary>
    public sealed record LevelComponent
    {
        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string? Kind { get; init; }

        /// <summary>
        /// 高さ
        /// </summary>
        [JsonPropertyName("height")]
        public Measured Height { get; init; } = default!;

        /// <summary>
        /// 基準
        /// </summary>
        [JsonPropertyName("datum")]
        public string? Datum { get; init; }
    }

    /// <summary>
    /// 区画
    /// </summary>
    public sealed record ZoneComponent
    {
        /// <summary>
        /// 区画の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string? Kind { get; init; }

        /// <summary>
        /// 構成する要素の ID
        /// </summary>
        [JsonPropertyName("members")]
        public IReadOnlyList<string> Members { get; init; } = default!;
    }

    /// <summary>
    /// 表示のスタイル
    /// </summary>
    public sealed record StyleComponent
    {
        /// <summary>
        /// 面の色の RGB（0 から 1）
        /// </summary>
        [JsonPropertyName("surface_color")]
        public IReadOnlyList<double>? SurfaceColor { get; init; }

        /// <summary>
        /// 透明度（0 から 1）
        /// </summary>
        [JsonPropertyName("transparency")]
        public double? Transparency { get; init; }

        /// <summary>
        /// 線の色の RGB（0 から 1）
        /// </summary>
        [JsonPropertyName("curve_color")]
        public IReadOnlyList<double>? CurveColor { get; init; }

        /// <summary>
        /// 提示のレイヤの名前
        /// </summary>
        [JsonPropertyName("layers")]
        public IReadOnlyList<string> Layers { get; init; } = default!;
    }

    /// <summary>
    /// 索引から求める関係。要素の ID の列
    /// </summary>
    public sealed record RelationsComponent
    {
        /// <summary>
        /// 子（集約・入れ子・包含）
        /// </summary>
        [JsonPropertyName("children")]
        public IReadOnlyList<string> Children { get; init; } = default!;

        /// <summary>
        /// 参照する要素
        /// </summary>
        [JsonPropertyName("referenced")]
        public IReadOnlyList<string> Referenced { get; init; } = default!;

        /// <summary>
        /// 型の実例
        /// </summary>
        [JsonPropertyName("instances")]
        public IReadOnlyList<string> Instances { get; init; } = default!;

        /// <summary>
        /// 開口
        /// </summary>
        [JsonPropertyName("openings")]
        public IReadOnlyList<string> Openings { get; init; } = default!;

        /// <summary>
        /// 開口を埋める要素
        /// </summary>
        [JsonPropertyName("fillings")]
        public IReadOnlyList<string> Fillings { get; init; } = default!;

        /// <summary>
        /// グループ・システム・区画の構成員
        /// </summary>
        [JsonPropertyName("members")]
        public IReadOnlyList<string> Members { get; init; } = default!;
    }

    /// <summary>
    /// 親との関係の種類。集約・入れ子・包含
    /// </summary>
    public static class ParentKind
    {
        /// <summary>aggregates</summary>
        public const string Aggregates = "aggregates";
        /// <summary>nests</summary>
        public const string Nests = "nests";
        /// <summary>contained</summary>
        public const string Contained = "contained";
    }

    /// <summary>
    /// 値の種類
    /// </summary>
    public static class BuildingValueKind
    {
        /// <summary>real</summary>
        public const string Real = "real";
        /// <summary>integer</summary>
        public const string Integer = "integer";
        /// <summary>text</summary>
        public const string Text = "text";
        /// <summary>boolean</summary>
        public const string Boolean = "boolean";
        /// <summary>logical</summary>
        public const string Logical = "logical";
        /// <summary>enumeration</summary>
        public const string Enumeration = "enumeration";
        /// <summary>element</summary>
        public const string Element = "element";
        /// <summary>list</summary>
        public const string List = "list";
    }

    /// <summary>
    /// 数量の種類
    /// </summary>
    public static class QuantityKind
    {
        /// <summary>length</summary>
        public const string Length = "length";
        /// <summary>area</summary>
        public const string Area = "area";
        /// <summary>volume</summary>
        public const string Volume = "volume";
        /// <summary>count</summary>
        public const string Count = "count";
        /// <summary>weight</summary>
        public const string Weight = "weight";
        /// <summary>time</summary>
        public const string Time = "time";
    }

    /// <summary>
    /// 材料の組み方。単一・層・断面・構成・一覧
    /// </summary>
    public static class MaterialKind
    {
        /// <summary>single</summary>
        public const string Single = "single";
        /// <summary>layers</summary>
        public const string Layers = "layers";
        /// <summary>profiles</summary>
        public const string Profiles = "profiles";
        /// <summary>constituents</summary>
        public const string Constituents = "constituents";
        /// <summary>list</summary>
        public const string List = "list";
    }

    /// <summary>
    /// 仕様の結果。unknown は確かめられない facet があった
    /// </summary>
    public static class IdsStatus
    {
        /// <summary>passed</summary>
        public const string Passed = "passed";
        /// <summary>failed</summary>
        public const string Failed = "failed";
        /// <summary>unknown</summary>
        public const string Unknown = "unknown";
    }

    /// <summary>
    /// 開いた IFC に、変更の一覧を当てて書き戻す（決定 0207・0244）。要素は、building_elements が返す ID とハッシュで指す。どれか 1 つでも当てられなければ、何も変えない。当てたら、文書を書き戻したものに替え、書き戻したファイル（ifcZIP で開いたものは ifcZIP）を blobs の file で返す。名前を挙げないインスタンスは、元のバイト列のまま書く。マイナーバージョン 58 から
    /// </summary>
    public sealed record BuildingApplyRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "building_apply";

        /// <summary>
        /// 文書の名前。open で IFC を開いたもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 読んだときの文書のハッシュ（building の hash）。書けば、今の文書と同じときだけ当てる
        /// </summary>
        [JsonPropertyName("hash")]
        public string? Hash { get; init; }

        /// <summary>
        /// 変更。並べた順に当てる
        /// </summary>
        [JsonPropertyName("edits")]
        public IReadOnlyList<JsonAny> Edits { get; init; } = default!;
    }

    /// <summary>
    /// 建物の要素 1 つへの変更。kind の値で形が決まる。add_space・add_element・remove・place・contain・type・void・fill はマイナーバージョン 96 から、add_wall はマイナーバージョン 97 から、add_slab・add_column・add_beam・add_opening・add_door・add_window はマイナーバージョン 98 から
    /// </summary>
    public static class BuildingEdit
    {
        /// <summary>タグのフィールドの名前</summary>
        public const string Tag = "kind";

        /// <summary>タグの値と、その形の型</summary>
        public static readonly IReadOnlyDictionary<string, global::System.Type> Variants = new Dictionary<string, global::System.Type>
        {
            ["property"] = typeof(BuildingPropertyEdit),
            ["attribute"] = typeof(BuildingAttributeEdit),
            ["add_space"] = typeof(BuildingAddSpaceEdit),
            ["add_element"] = typeof(BuildingAddElementEdit),
            ["remove"] = typeof(BuildingRemoveEdit),
            ["place"] = typeof(BuildingPlaceEdit),
            ["contain"] = typeof(BuildingContainEdit),
            ["type"] = typeof(BuildingTypeEdit),
            ["void"] = typeof(BuildingVoidEdit),
            ["fill"] = typeof(BuildingFillEdit),
            ["add_wall"] = typeof(BuildingAddWallEdit),
            ["add_slab"] = typeof(BuildingAddSlabEdit),
            ["add_column"] = typeof(BuildingAddColumnEdit),
            ["add_beam"] = typeof(BuildingAddBeamEdit),
            ["add_opening"] = typeof(BuildingAddOpeningEdit),
            ["add_door"] = typeof(BuildingAddDoorEdit),
            ["add_window"] = typeof(BuildingAddWindowEdit),
            ["add_grid"] = typeof(BuildingAddGridEdit),
            ["elevation"] = typeof(BuildingElevationEdit),
            ["wall_shape"] = typeof(BuildingWallShapeEdit),
            ["opening_shape"] = typeof(BuildingOpeningShapeEdit),
            ["add_type"] = typeof(BuildingAddTypeEdit),
            ["quantity"] = typeof(BuildingQuantityEdit),
            ["add_unit"] = typeof(BuildingAddUnitEdit),
            ["material"] = typeof(BuildingMaterialEdit),
            ["shape"] = typeof(BuildingShapeEdit),
        };
    }

    /// <summary>
    /// 要素のプロパティのセットの、プロパティ（IfcPropertySingleValue）の値を変える。セットかプロパティがなければ足す。ほかの要素と共有するセットは、写しを作って、この要素だけに付け替える。型の要素では、型のセット（HasPropertySets）を変える
    /// </summary>
    public sealed record BuildingPropertyEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "property";

        /// <summary>
        /// 変える要素の ID。building_elements が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの要素のハッシュ。building_elements が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// プロパティのセットの名前（Pset_WallCommon など）
        /// </summary>
        [JsonPropertyName("set")]
        public string Set { get; init; } = default!;

        /// <summary>
        /// プロパティの名前
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 値。type_name は要る。kind は real・integer・text・boolean・logical のどれか
        /// </summary>
        [JsonPropertyName("value")]
        public BuildingValue Value { get; init; } = default!;
    }

    /// <summary>
    /// 要素（IfcRoot）の名前か説明を変える
    /// </summary>
    public sealed record BuildingAttributeEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "attribute";

        /// <summary>
        /// 変える要素の ID。building_elements が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの要素のハッシュ。building_elements が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 変える属性
        /// </summary>
        [JsonPropertyName("attribute")]
        public string Attribute { get; init; } = default!;

        /// <summary>
        /// 値。書かなければ、値をなくす
        /// </summary>
        [JsonPropertyName("value")]
        public string? Value { get; init; }
    }

    /// <summary>
    /// 変えられる IfcRoot の属性。name は Name、description は Description
    /// </summary>
    public static class BuildingAttribute
    {
        /// <summary>name</summary>
        public const string Name = "name";
        /// <summary>description</summary>
        public const string Description = "description";
    }

    /// <summary>
    /// 変更が指す要素。id と hash を書くか、added だけを書く
    /// </summary>
    public sealed record BuildingRef
    {
        /// <summary>
        /// 要素の ID。building_elements が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string? Id { get; init; }

        /// <summary>
        /// 読んだときの要素のハッシュ。building_elements が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string? Hash { get; init; }

        /// <summary>
        /// 同じ要求の edits の、前にある要素を足す変更（add_ で始まる種類）の位置（0 から）。その変更で足した要素を指す
        /// </summary>
        [JsonPropertyName("added")]
        public ulong? Added { get; init; }
    }

    /// <summary>
    /// 要素の配置（IfcLocalPlacement）。relative_to の要素の配置からの相対で、書かなければプロジェクトの空間に置く
    /// </summary>
    public sealed record BuildingPlacementChange
    {
        /// <summary>
        /// 配置の親の要素
        /// </summary>
        [JsonPropertyName("relative_to")]
        public BuildingRef? RelativeTo { get; init; }

        /// <summary>
        /// 局所の変換。3 行 4 列（回転と移動。building_elements の placement の world と同じ形）。回転は正規直交で行列式が 1、移動は文書の長さの単位
        /// </summary>
        [JsonPropertyName("matrix")]
        public IReadOnlyList<IReadOnlyList<double>> Matrix { get; init; } = default!;
    }

    /// <summary>
    /// 足す空間の種類。site は IfcSite、building は IfcBuilding、storey は IfcBuildingStorey
    /// </summary>
    public static class BuildingSpaceKind
    {
        /// <summary>site</summary>
        public const string Site = "site";
        /// <summary>building</summary>
        public const string Building = "building";
        /// <summary>storey</summary>
        public const string Storey = "storey";
    }

    /// <summary>
    /// 敷地・建物・階を足し、IfcRelAggregates で親に結ぶ。結果の id は足した空間の ID。マイナーバージョン 96 から
    /// </summary>
    public sealed record BuildingAddSpaceEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_space";

        /// <summary>
        /// 空間の種類
        /// </summary>
        [JsonPropertyName("space")]
        public string Space { get; init; } = default!;

        /// <summary>
        /// 親。敷地はプロジェクトか敷地、建物はプロジェクト・敷地・建物、階は建物か階。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("parent")]
        public BuildingRef Parent { get; init; } = default!;

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 配置。書かなければ、親の配置に重ねる
        /// </summary>
        [JsonPropertyName("placement")]
        public BuildingPlacementChange? Placement { get; init; }

        /// <summary>
        /// 高さ。敷地は RefElevation、建物は ElevationOfRefHeight、階は Elevation に書く。文書の長さの単位
        /// </summary>
        [JsonPropertyName("elevation")]
        public double? Elevation { get; init; }

        /// <summary>
        /// GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める
        /// </summary>
        [JsonPropertyName("global_id")]
        public string? GlobalId { get; init; }
    }

    /// <summary>
    /// 要素を足し、container があれば IfcRelContainedInSpatialStructure で空間に結ぶ。足せるのは、壁・床・柱・梁・部材・板・被覆・手すり・屋根・階段・斜路・基礎・杭・扉・窓・開口・代理要素（IfcBuildingElementProxy）。結果の id は足した要素の ID。マイナーバージョン 96 から
    /// </summary>
    public sealed record BuildingAddElementEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_element";

        /// <summary>
        /// IFC の実体の名前（IfcWall など）。文書のバージョンにあるもの
        /// </summary>
        [JsonPropertyName("class")]
        public string Class { get; init; } = default!;

        /// <summary>
        /// PredefinedType の列挙の値（SOLIDWALL など）。バージョンが持たない実体では書けない
        /// </summary>
        [JsonPropertyName("predefined")]
        public string? Predefined { get; init; }

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 包含する空間（敷地・建物・階・室）。開口には書けない。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("container")]
        public BuildingRef? Container { get; init; }

        /// <summary>
        /// 配置。書かなければ、空間の配置に重ねる（空間もなければ原点）
        /// </summary>
        [JsonPropertyName("placement")]
        public BuildingPlacementChange? Placement { get; init; }

        /// <summary>
        /// GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める
        /// </summary>
        [JsonPropertyName("global_id")]
        public string? GlobalId { get; init; }
    }

    /// <summary>
    /// 要素を除く。関係からも外し、空になった関係を除く。壁の開口は一緒に除く。子のある空間と、関係のほかから指される要素は除けない。結果は id を持たない。マイナーバージョン 96 から
    /// </summary>
    public sealed record BuildingRemoveEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "remove";

        /// <summary>
        /// 除く要素の ID。building_elements が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの要素のハッシュ。building_elements が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;
    }

    /// <summary>
    /// 要素の配置を置き直す。ほかの要素と共有しない配置はその場で書き換え、共有する配置は新しく作る。配置の親をたどって輪になる配置は断る。マイナーバージョン 96 から
    /// </summary>
    public sealed record BuildingPlaceEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "place";

        /// <summary>
        /// 置き直す要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("element")]
        public BuildingRef Element { get; init; } = default!;

        /// <summary>
        /// 新しい配置
        /// </summary>
        [JsonPropertyName("placement")]
        public BuildingPlacementChange Placement { get; init; } = default!;
    }

    /// <summary>
    /// 要素を空間に移す。空間は IfcRelAggregates、要素は IfcRelContainedInSpatialStructure で結び、前の関係から外す。マイナーバージョン 96 から
    /// </summary>
    public sealed record BuildingContainEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "contain";

        /// <summary>
        /// 移す要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("element")]
        public BuildingRef Element { get; init; } = default!;

        /// <summary>
        /// 移す先の空間。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("space")]
        public BuildingRef Space { get; init; } = default!;
    }

    /// <summary>
    /// 要素の型を IfcRelDefinesByType で付け替える。element_type を書かなければ、型を外す。マイナーバージョン 96 から
    /// </summary>
    public sealed record BuildingTypeEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "type";

        /// <summary>
        /// 型を変える要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("element")]
        public BuildingRef Element { get; init; } = default!;

        /// <summary>
        /// 型の要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("element_type")]
        public BuildingRef? ElementType { get; init; }
    }

    /// <summary>
    /// 開口（IfcOpeningElement）を要素に IfcRelVoidsElement で結ぶ。1 つの開口は 1 つの要素だけに結ぶ。マイナーバージョン 96 から
    /// </summary>
    public sealed record BuildingVoidEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "void";

        /// <summary>
        /// 開口を持つ要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("host")]
        public BuildingRef Host { get; init; } = default!;

        /// <summary>
        /// 開口。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("opening")]
        public BuildingRef Opening { get; init; } = default!;
    }

    /// <summary>
    /// 材料の層
    /// </summary>
    public sealed record BuildingWallLayer
    {
        /// <summary>
        /// 材料の名前（IfcMaterial の Name）。同じ要素の中で同じ名前の層は、同じ材料を指す
        /// </summary>
        [JsonPropertyName("material")]
        public string Material { get; init; } = default!;

        /// <summary>
        /// 層の厚さ。文書の長さの単位で、正の値
        /// </summary>
        [JsonPropertyName("thickness")]
        public double Thickness { get; init; }
    }

    /// <summary>
    /// 芯の 2 点・高さ・材料の層か型で壁を足し、空間に IfcRelContainedInSpatialStructure で結ぶ。配置（芯の始点を原点、芯の向きを x 軸）・Axis と Body の表現・IfcMaterialLayerSetUsage はコアが書く。layers を省けば element_type の IfcMaterialLayerSet を使う。IFC2X3 は IfcWallStandardCase、IFC4 と IFC4X3 は IfcWall。結果の id は足した壁の ID。マイナーバージョン 97 から（element_type は 110 から）
    /// </summary>
    public sealed record BuildingAddWallEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_wall";

        /// <summary>
        /// 所属する空間（階など）。壁はこの空間の配置からの相対に置く。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("storey")]
        public BuildingRef Storey { get; init; } = default!;

        /// <summary>
        /// 芯の始点。空間の配置の [x, y] で、文書の長さの単位
        /// </summary>
        [JsonPropertyName("start")]
        public IReadOnlyList<double> Start { get; init; } = default!;

        /// <summary>
        /// 芯の終点。始点と違う [x, y]
        /// </summary>
        [JsonPropertyName("end")]
        public IReadOnlyList<double> End { get; init; } = default!;

        /// <summary>
        /// 高さ。文書の長さの単位で、正の値
        /// </summary>
        [JsonPropertyName("height")]
        public double Height { get; init; }

        /// <summary>
        /// 材料の層。始点から終点を見て、芯の右から左へ並べる。省くか空なら element_type の材料の層を使う
        /// </summary>
        [JsonPropertyName("layers")]
        public IReadOnlyList<BuildingWallLayer>? Layers { get; init; }

        /// <summary>
        /// 芯から最初の層の面までのずれ（OffsetFromReferenceLine、左が正）。書かなければ厚さの合計の半分を負にして、芯を厚さの中央にする
        /// </summary>
        [JsonPropertyName("offset")]
        public double? Offset { get; init; }

        /// <summary>
        /// 結ぶ壁の型（IfcWallType）。マイナーバージョン 110 から
        /// </summary>
        [JsonPropertyName("element_type")]
        public BuildingRef? ElementType { get; init; }

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める
        /// </summary>
        [JsonPropertyName("global_id")]
        public string? GlobalId { get; init; }
    }

    /// <summary>
    /// 矩形の断面
    /// </summary>
    public sealed record BuildingSection
    {
        /// <summary>
        /// 幅。文書の長さの単位で、正の値
        /// </summary>
        [JsonPropertyName("width")]
        public double Width { get; init; }

        /// <summary>
        /// せい。文書の長さの単位で、正の値
        /// </summary>
        [JsonPropertyName("depth")]
        public double Depth { get; init; }
    }

    /// <summary>
    /// 外形・材料の層か型で床を足し、空間に包含で結ぶ。上の面を配置の原点にし、層の厚さの合計だけ下へ押し出す Body と、IfcSlab（型が PredefinedType を持たなければ FLOOR）、IfcMaterialLayerSetUsage（AXIS3・NEGATIVE）をコアが書く。layers を省けば element_type の IfcMaterialLayerSet を使う。結果の id は足した床の ID。マイナーバージョン 98 から（element_type は 110 から）
    /// </summary>
    public sealed record BuildingAddSlabEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_slab";

        /// <summary>
        /// 所属する空間（階など）。床はこの空間の配置からの相対に置く。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("storey")]
        public BuildingRef Storey { get; init; } = default!;

        /// <summary>
        /// 外形の頂点。空間の配置の [x, y] の並びで、3 つ以上。最後の点が最初の点と同じなら、その点は除く
        /// </summary>
        [JsonPropertyName("outline")]
        public IReadOnlyList<IReadOnlyList<double>> Outline { get; init; } = default!;

        /// <summary>
        /// 材料の層。上から下へ並べる。省くか空なら element_type の材料の層を使う
        /// </summary>
        [JsonPropertyName("layers")]
        public IReadOnlyList<BuildingWallLayer>? Layers { get; init; }

        /// <summary>
        /// 上の面の高さ（空間の配置の z）。書かなければ 0
        /// </summary>
        [JsonPropertyName("elevation")]
        public double? Elevation { get; init; }

        /// <summary>
        /// 結ぶ床の型（IfcSlabType）。マイナーバージョン 110 から
        /// </summary>
        [JsonPropertyName("element_type")]
        public BuildingRef? ElementType { get; init; }

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める
        /// </summary>
        [JsonPropertyName("global_id")]
        public string? GlobalId { get; init; }
    }

    /// <summary>
    /// 位置・高さ・矩形の断面で柱を足し、空間に包含で結ぶ。断面の中心を配置の原点にして上へ押し出す Body と IfcColumn をコアが書く。結果の id は足した柱の ID。マイナーバージョン 98 から（element_type は 110 から）
    /// </summary>
    public sealed record BuildingAddColumnEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_column";

        /// <summary>
        /// 所属する空間（階など）。柱はこの空間の配置からの相対に置く。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("storey")]
        public BuildingRef Storey { get; init; } = default!;

        /// <summary>
        /// 断面の中心。空間の配置の [x, y]
        /// </summary>
        [JsonPropertyName("position")]
        public IReadOnlyList<double> Position { get; init; } = default!;

        /// <summary>
        /// 柱の脚の高さ（空間の配置の z）。書かなければ 0
        /// </summary>
        [JsonPropertyName("base")]
        public double? Base { get; init; }

        /// <summary>
        /// 高さ。文書の長さの単位で、正の値
        /// </summary>
        [JsonPropertyName("height")]
        public double Height { get; init; }

        /// <summary>
        /// 断面。幅は柱の x 軸、せいは y 軸の向き
        /// </summary>
        [JsonPropertyName("section")]
        public BuildingSection Section { get; init; } = default!;

        /// <summary>
        /// 柱の x 軸の向き。空間の配置の [x, y]。書かなければ空間の x 軸
        /// </summary>
        [JsonPropertyName("direction")]
        public IReadOnlyList<double>? Direction { get; init; }

        /// <summary>
        /// 材料の名前（IfcMaterial の Name）。書けば IfcRelAssociatesMaterial で結ぶ
        /// </summary>
        [JsonPropertyName("material")]
        public string? Material { get; init; }

        /// <summary>
        /// 結ぶ柱の型（IfcColumnType）。マイナーバージョン 110 から
        /// </summary>
        [JsonPropertyName("element_type")]
        public BuildingRef? ElementType { get; init; }

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める
        /// </summary>
        [JsonPropertyName("global_id")]
        public string? GlobalId { get; init; }
    }

    /// <summary>
    /// 天端の芯の 2 点・矩形の断面で梁を足し、空間に包含で結ぶ。始点を配置の原点、芯の向きを x 軸、水平で芯の左を y 軸にし、断面を芯に沿って押し出す Body と IfcBeam をコアが書く。鉛直の芯は断る。結果の id は足した梁の ID。マイナーバージョン 98 から（element_type は 110 から）
    /// </summary>
    public sealed record BuildingAddBeamEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_beam";

        /// <summary>
        /// 所属する空間（階など）。梁はこの空間の配置からの相対に置く。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("storey")]
        public BuildingRef Storey { get; init; } = default!;

        /// <summary>
        /// 天端の芯の始点。空間の配置の [x, y, z]
        /// </summary>
        [JsonPropertyName("start")]
        public IReadOnlyList<double> Start { get; init; } = default!;

        /// <summary>
        /// 天端の芯の終点。始点と x か y が違う [x, y, z]
        /// </summary>
        [JsonPropertyName("end")]
        public IReadOnlyList<double> End { get; init; } = default!;

        /// <summary>
        /// 断面。幅は芯の左右、せいは天端から下へ
        /// </summary>
        [JsonPropertyName("section")]
        public BuildingSection Section { get; init; } = default!;

        /// <summary>
        /// 材料の名前（IfcMaterial の Name）。書けば IfcRelAssociatesMaterial で結ぶ
        /// </summary>
        [JsonPropertyName("material")]
        public string? Material { get; init; }

        /// <summary>
        /// 結ぶ梁の型（IfcBeamType）。マイナーバージョン 110 から
        /// </summary>
        [JsonPropertyName("element_type")]
        public BuildingRef? ElementType { get; init; }

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める
        /// </summary>
        [JsonPropertyName("global_id")]
        public string? GlobalId { get; init; }
    }

    /// <summary>
    /// 壁の芯に沿う位置・下端・矩形の大きさで開口を足し、IfcRelVoidsElement で壁に穴をあける。開口は壁の配置からの相対に置き、壁の材料の層の使い方（AXIS2）の厚さだけ押し出す Body と IfcOpeningElement をコアが書く。空間には所属させない。層の使い方を持たない要素は断る。結果の id は足した開口の ID。マイナーバージョン 98 から
    /// </summary>
    public sealed record BuildingAddOpeningEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_opening";

        /// <summary>
        /// 穴をあける壁。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("host")]
        public BuildingRef Host { get; init; } = default!;

        /// <summary>
        /// 壁の配置の x 軸に沿う、壁の原点から開口の端までの距離
        /// </summary>
        [JsonPropertyName("distance")]
        public double Distance { get; init; }

        /// <summary>
        /// 壁の下端から開口の下端までの高さ
        /// </summary>
        [JsonPropertyName("sill")]
        public double Sill { get; init; }

        /// <summary>
        /// 幅。文書の長さの単位で、正の値
        /// </summary>
        [JsonPropertyName("width")]
        public double Width { get; init; }

        /// <summary>
        /// 高さ。文書の長さの単位で、正の値
        /// </summary>
        [JsonPropertyName("height")]
        public double Height { get; init; }

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める
        /// </summary>
        [JsonPropertyName("global_id")]
        public string? GlobalId { get; init; }
    }

    /// <summary>
    /// 開口を扉で埋める。扉は開口の配置に置き、壁の層の中央に厚さの 4 分の 1 の板を押し出す Body と、IfcDoor（IFC4 と IFC4X3 で型が PredefinedType を持たなければ DOOR）を IfcRelFillsElement で開口に、包含で壁と同じ空間に結ぶ。もう埋まった開口は断る。結果の id は足した扉の ID。マイナーバージョン 98 から（Body と element_type は 110 から）
    /// </summary>
    public sealed record BuildingAddDoorEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_door";

        /// <summary>
        /// 埋める開口（IfcOpeningElement）。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("opening")]
        public BuildingRef Opening { get; init; } = default!;

        /// <summary>
        /// 全体の幅（OverallWidth）。文書の長さの単位で、正の値。書かなければ Body は開口の幅を使う
        /// </summary>
        [JsonPropertyName("width")]
        public double? Width { get; init; }

        /// <summary>
        /// 全体の高さ（OverallHeight）。文書の長さの単位で、正の値。書かなければ Body は開口の高さを使う
        /// </summary>
        [JsonPropertyName("height")]
        public double? Height { get; init; }

        /// <summary>
        /// 結ぶ扉の型（IFC4 からの IfcDoorType、IFC2X3 の IfcDoorStyle）。マイナーバージョン 110 から
        /// </summary>
        [JsonPropertyName("element_type")]
        public BuildingRef? ElementType { get; init; }

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める
        /// </summary>
        [JsonPropertyName("global_id")]
        public string? GlobalId { get; init; }
    }

    /// <summary>
    /// 開口を窓で埋める。窓は開口の配置に置き、壁の層の中央に厚さの 4 分の 1 の板を押し出す Body と、IfcWindow（IFC4 と IFC4X3 で型が PredefinedType を持たなければ WINDOW）を IfcRelFillsElement で開口に、包含で壁と同じ空間に結ぶ。もう埋まった開口は断る。結果の id は足した窓の ID。マイナーバージョン 98 から（Body と element_type は 110 から）
    /// </summary>
    public sealed record BuildingAddWindowEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_window";

        /// <summary>
        /// 埋める開口（IfcOpeningElement）。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("opening")]
        public BuildingRef Opening { get; init; } = default!;

        /// <summary>
        /// 全体の幅（OverallWidth）。文書の長さの単位で、正の値。書かなければ Body は開口の幅を使う
        /// </summary>
        [JsonPropertyName("width")]
        public double? Width { get; init; }

        /// <summary>
        /// 全体の高さ（OverallHeight）。文書の長さの単位で、正の値。書かなければ Body は開口の高さを使う
        /// </summary>
        [JsonPropertyName("height")]
        public double? Height { get; init; }

        /// <summary>
        /// 結ぶ窓の型（IFC4 からの IfcWindowType、IFC2X3 の IfcWindowStyle）。マイナーバージョン 110 から
        /// </summary>
        [JsonPropertyName("element_type")]
        public BuildingRef? ElementType { get; init; }

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める
        /// </summary>
        [JsonPropertyName("global_id")]
        public string? GlobalId { get; init; }
    }

    /// <summary>
    /// 通り芯の軸。2 点の折れ線の IfcGridAxis に書く。マイナーバージョン 101 から
    /// </summary>
    public sealed record BuildingGridAxis
    {
        /// <summary>
        /// 軸の名前（AxisTag）。同じ通り芯の中で重ならない
        /// </summary>
        [JsonPropertyName("tag")]
        public string Tag { get; init; } = default!;

        /// <summary>
        /// 始点。通り芯の配置の [x, y]
        /// </summary>
        [JsonPropertyName("start")]
        public IReadOnlyList<double> Start { get; init; } = default!;

        /// <summary>
        /// 終点。始点と違う [x, y]
        /// </summary>
        [JsonPropertyName("end")]
        public IReadOnlyList<double> End { get; init; } = default!;
    }

    /// <summary>
    /// U と V の軸で通り芯（IfcGrid）を足し、空間に包含で結ぶ。通り芯は空間の配置からの相対に置く。U か V が空・同じ名前の軸・始点と終点が同じ軸は断る。結果の id は足した通り芯の ID。マイナーバージョン 101 から
    /// </summary>
    public sealed record BuildingAddGridEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_grid";

        /// <summary>
        /// 所属する空間（階など）。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("storey")]
        public BuildingRef Storey { get; init; } = default!;

        /// <summary>
        /// U の軸。1 つ以上
        /// </summary>
        [JsonPropertyName("u")]
        public IReadOnlyList<BuildingGridAxis> U { get; init; } = default!;

        /// <summary>
        /// V の軸。1 つ以上
        /// </summary>
        [JsonPropertyName("v")]
        public IReadOnlyList<BuildingGridAxis> V { get; init; } = default!;

        /// <summary>
        /// 高さ（空間の配置の z）。書かなければ 0
        /// </summary>
        [JsonPropertyName("elevation")]
        public double? Elevation { get; init; }

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める
        /// </summary>
        [JsonPropertyName("global_id")]
        public string? GlobalId { get; init; }
    }

    /// <summary>
    /// 階の高さ（IfcBuildingStorey の Elevation）を直し、階の配置の z を高さの差だけ動かす。今の高さがなければ、配置の z を今の高さとみなす。階に属する要素は配置の相対で付いてくる。結果の id は直した階の ID。マイナーバージョン 103 から
    /// </summary>
    public sealed record BuildingElevationEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "elevation";

        /// <summary>
        /// 直す階。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("storey")]
        public BuildingRef Storey { get; init; } = default!;

        /// <summary>
        /// 新しい高さ。文書の長さの単位
        /// </summary>
        [JsonPropertyName("elevation")]
        public double Elevation { get; init; }
    }

    /// <summary>
    /// 壁の芯・高さ・材料の層か型を、add_wall と同じ値で直す。配置・表現・材料の層の使い方を書き直し、同じ名前の層は元の IfcMaterial を使う。開口と建具は壁の配置からの相対のまま付いてきて、開口と建具の Body の押し出しを新しい層の範囲に合わせる。合わせられない開口があれば断る。結果の id は直した壁の ID。マイナーバージョン 103 から（element_type は 110 から）
    /// </summary>
    public sealed record BuildingWallShapeEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "wall_shape";

        /// <summary>
        /// 直す壁（IfcWall か IfcWallStandardCase）。材料の層の使い方（AXIS2）を持つもの。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("wall")]
        public BuildingRef Wall { get; init; } = default!;

        /// <summary>
        /// 芯の始点。壁の配置の親の配置の [x, y]
        /// </summary>
        [JsonPropertyName("start")]
        public IReadOnlyList<double> Start { get; init; } = default!;

        /// <summary>
        /// 芯の終点。始点と違う [x, y]
        /// </summary>
        [JsonPropertyName("end")]
        public IReadOnlyList<double> End { get; init; } = default!;

        /// <summary>
        /// 高さ。文書の長さの単位で、正の値
        /// </summary>
        [JsonPropertyName("height")]
        public double Height { get; init; }

        /// <summary>
        /// 材料の層。始点から終点を見て、芯の右から左へ並べる。省くか空なら element_type（なければ今の壁の型）の材料の層を使う
        /// </summary>
        [JsonPropertyName("layers")]
        public IReadOnlyList<BuildingWallLayer>? Layers { get; init; }

        /// <summary>
        /// 芯から最初の層の面までのずれ（左が正）。書かなければ厚さの合計の半分を負にして、芯を壁の厚さの中央にする
        /// </summary>
        [JsonPropertyName("offset")]
        public double? Offset { get; init; }

        /// <summary>
        /// 付け替える壁の型（IfcWallType）。マイナーバージョン 110 から
        /// </summary>
        [JsonPropertyName("element_type")]
        public BuildingRef? ElementType { get; init; }
    }

    /// <summary>
    /// 開口の位置と大きさを、add_opening と同じ値で直す。配置と Body を書き直し、埋める扉と窓の Body と全体の高さ・幅（OverallHeight・OverallWidth）を合わせる。結果の id は直した開口の ID。マイナーバージョン 103 から
    /// </summary>
    public sealed record BuildingOpeningShapeEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "opening_shape";

        /// <summary>
        /// 直す開口（IfcOpeningElement）。材料の層の使い方を持つ要素に穴をあけるもの。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("opening")]
        public BuildingRef Opening { get; init; } = default!;

        /// <summary>
        /// 穴をあけた要素の配置の x 軸に沿う、要素の原点から開口の端までの距離
        /// </summary>
        [JsonPropertyName("distance")]
        public double Distance { get; init; }

        /// <summary>
        /// 要素の下端から開口の下端までの高さ
        /// </summary>
        [JsonPropertyName("sill")]
        public double Sill { get; init; }

        /// <summary>
        /// 幅。文書の長さの単位で、正の値
        /// </summary>
        [JsonPropertyName("width")]
        public double Width { get; init; }

        /// <summary>
        /// 高さ。文書の長さの単位で、正の値
        /// </summary>
        [JsonPropertyName("height")]
        public double Height { get; init; }
    }

    /// <summary>
    /// 型を足す。配置と表現は持たず、要素とは type で結ぶ。足せるのは、壁・床・柱・梁・部材・板・被覆・手すり・代理要素の型と、IFC4 からの屋根・階段・斜路・基礎・杭・扉・窓の型。PredefinedType を書かなければ NOTDEFINED を書き、扉と窓の型の OperationType・PartitioningType も NOTDEFINED にする。結果の id は足した型の ID。マイナーバージョン 106 から
    /// </summary>
    public sealed record BuildingAddTypeEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_type";

        /// <summary>
        /// IFC の型の実体の名前（IfcWallType など）。文書のバージョンにあるもの
        /// </summary>
        [JsonPropertyName("class")]
        public string Class { get; init; } = default!;

        /// <summary>
        /// PredefinedType の列挙の値（SOLIDWALL など）
        /// </summary>
        [JsonPropertyName("predefined")]
        public string? Predefined { get; init; }

        /// <summary>
        /// 利用者が決めた種類（ElementType）
        /// </summary>
        [JsonPropertyName("element_type")]
        public string? ElementType { get; init; }

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める
        /// </summary>
        [JsonPropertyName("global_id")]
        public string? GlobalId { get; init; }
    }

    /// <summary>
    /// 要素の数量のセット（IfcElementQuantity）の数量の値を変える。セットか数量がなければ足す。ほかの要素と共有するセットは、写しを作って、この要素だけに付け替える。型の要素では、型のセット（HasPropertySets）を変える。単位は書かず、文書の単位の割り当てに従う。結果の id は要素の ID。マイナーバージョン 106 から
    /// </summary>
    public sealed record BuildingQuantityEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "quantity";

        /// <summary>
        /// 変える要素の ID。building_elements が返したもの
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 読んだときの要素のハッシュ。building_elements が返したもの
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 数量のセットの名前（Qto_WallBaseQuantities など）
        /// </summary>
        [JsonPropertyName("set")]
        public string Set { get; init; } = default!;

        /// <summary>
        /// セットを足すときの測り方（MethodOfMeasurement）
        /// </summary>
        [JsonPropertyName("method")]
        public string? Method { get; init; }

        /// <summary>
        /// 数量の名前（Length など）
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 数量の種類。IfcQuantityLength・IfcQuantityArea・IfcQuantityVolume・IfcQuantityCount・IfcQuantityWeight・IfcQuantityTime のどれを書くか
        /// </summary>
        [JsonPropertyName("quantity")]
        public string Quantity { get; init; } = default!;

        /// <summary>
        /// 値。文書の単位で、有限の負でない値。IFC4X3 の個数は整数
        /// </summary>
        [JsonPropertyName("value")]
        public double Value { get; init; }

        /// <summary>
        /// 式（Formula）。IFC2X3 は持たないので、書けば断る
        /// </summary>
        [JsonPropertyName("formula")]
        public string? Formula { get; init; }
    }

    /// <summary>
    /// プロジェクトの単位の割り当て（IfcUnitAssignment）に SI の単位（IfcSIUnit）を足す。長さと平面角の単位は受けず、同じ種類の単位があれば断る。結果は id を持たない。マイナーバージョン 106 から
    /// </summary>
    public sealed record BuildingAddUnitEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "add_unit";

        /// <summary>
        /// 単位の種類（IfcUnitEnum の AREAUNIT など）
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;

        /// <summary>
        /// SI の接頭辞（IfcSIPrefix の MILLI など）
        /// </summary>
        [JsonPropertyName("prefix")]
        public string? Prefix { get; init; }

        /// <summary>
        /// SI の単位の名前（IfcSIUnitName の SQUARE_METRE など）。単位の種類に合うもの
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;
    }

    /// <summary>
    /// 要素か型に材料の構成を IfcRelAssociatesMaterial で結ぶ。結んであった材料は外す。同じ名前の材料（IfcMaterial）は文書のものを使う。結果の id は要素の ID。マイナーバージョン 106 から
    /// </summary>
    public sealed record BuildingMaterialEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "material";

        /// <summary>
        /// 材料を結ぶ要素か型。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("element")]
        public BuildingRef Element { get; init; } = default!;

        /// <summary>
        /// 材料の構成
        /// </summary>
        [JsonPropertyName("material")]
        public BuildingMaterialChange Material { get; init; } = default!;
    }

    /// <summary>
    /// 結ぶ材料の構成。kind に合うフィールドだけを書く。single は name、list は names、layers は layers と usage、constituents は constituents
    /// </summary>
    public sealed record BuildingMaterialChange
    {
        /// <summary>
        /// 構成の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 単一の材料の名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 材料の並びの名前。1 つ以上
        /// </summary>
        [JsonPropertyName("names")]
        public IReadOnlyList<string>? Names { get; init; }

        /// <summary>
        /// 材料の層。1 つ以上
        /// </summary>
        [JsonPropertyName("layers")]
        public IReadOnlyList<BuildingMaterialLayer>? Layers { get; init; }

        /// <summary>
        /// 層の使い方（IfcMaterialLayerSetUsage）。書かなければ、層の組（IfcMaterialLayerSet）をそのまま結ぶ
        /// </summary>
        [JsonPropertyName("usage")]
        public BuildingLayerUsage? Usage { get; init; }

        /// <summary>
        /// 構成要素。1 つ以上
        /// </summary>
        [JsonPropertyName("constituents")]
        public IReadOnlyList<BuildingMaterialConstituent>? Constituents { get; init; }
    }

    /// <summary>
    /// 結ぶ材料の構成の種類。single は IfcMaterial、list は IfcMaterialList（IFC2X3 だけ。IFC4 からは非推奨なので断る）、layers は IfcMaterialLayerSet、constituents は IfcMaterialConstituentSet（IFC4 から）
    /// </summary>
    public static class BuildingMaterialChangeKind
    {
        /// <summary>single</summary>
        public const string Single = "single";
        /// <summary>list</summary>
        public const string List = "list";
        /// <summary>layers</summary>
        public const string Layers = "layers";
        /// <summary>constituents</summary>
        public const string Constituents = "constituents";
    }

    /// <summary>
    /// 材料の層
    /// </summary>
    public sealed record BuildingMaterialLayer
    {
        /// <summary>
        /// 材料の名前。書かなければ、材料のない層（空気層など）
        /// </summary>
        [JsonPropertyName("material")]
        public string? Material { get; init; }

        /// <summary>
        /// 層の厚さ。文書の長さの単位で、IFC2X3 は正、IFC4 からは負でない値
        /// </summary>
        [JsonPropertyName("thickness")]
        public double Thickness { get; init; }

        /// <summary>
        /// 層の名前。IFC2X3 は持たないので、書けば断る
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }
    }

    /// <summary>
    /// 材料の層の使い方
    /// </summary>
    public sealed record BuildingLayerUsage
    {
        /// <summary>
        /// 層を重ねる向き
        /// </summary>
        [JsonPropertyName("direction")]
        public string Direction { get; init; } = default!;

        /// <summary>
        /// true なら負の向きに重ねる（NEGATIVE）。書かなければ正の向き
        /// </summary>
        [JsonPropertyName("negative")]
        public bool? Negative { get; init; }

        /// <summary>
        /// 基準線からのずれ。文書の長さの単位
        /// </summary>
        [JsonPropertyName("offset")]
        public double Offset { get; init; }
    }

    /// <summary>
    /// 層を重ねる向き（IfcLayerSetDirectionEnum）。axis1 は AXIS1、axis2 は AXIS2、axis3 は AXIS3
    /// </summary>
    public static class BuildingLayerDirection
    {
        /// <summary>axis1</summary>
        public const string Axis1 = "axis1";
        /// <summary>axis2</summary>
        public const string Axis2 = "axis2";
        /// <summary>axis3</summary>
        public const string Axis3 = "axis3";
    }

    /// <summary>
    /// 材料の構成要素
    /// </summary>
    public sealed record BuildingMaterialConstituent
    {
        /// <summary>
        /// 材料の名前
        /// </summary>
        [JsonPropertyName("material")]
        public string Material { get; init; } = default!;

        /// <summary>
        /// 構成要素の名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }
    }

    /// <summary>
    /// 要素の形（Axis と Body の表現）を置き換える。項目は items に並べ、Body に置く項目を body の位置で挙げる。集合演算と写像は、items の前にある項目を位置で指し、同じ項目を何度指してもよい（それぞれに写して書く）。表現の種類（SweptSolid・AdvancedSweptSolid・Brep・SolidModel・Tessellation・Clipping・CSG・MappedRepresentation）はコアが決め、決まらない組み合わせ・表現に直接置く半空間・16 段を超える入れ子・写して 10,000 項目を超える Body は断る。使われなくなった元の表現は除く。要素は配置を持つこと。結果の id は要素の ID。マイナーバージョン 107 から
    /// </summary>
    public sealed record BuildingShapeEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "shape";

        /// <summary>
        /// 形を置き換える要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("element")]
        public BuildingRef Element { get; init; } = default!;

        /// <summary>
        /// 芯の線（Axis の IfcPolyline）。要素の配置の [x, y] を 2 点以上。書かなければ Axis を書かない
        /// </summary>
        [JsonPropertyName("axis")]
        public IReadOnlyList<IReadOnlyList<double>>? Axis { get; init; }

        /// <summary>
        /// 形の項目の表
        /// </summary>
        [JsonPropertyName("items")]
        public IReadOnlyList<BuildingShapeItem> Items { get; init; } = default!;

        /// <summary>
        /// Body の表現に置く項目の、items の位置（0 から）。空なら Body を書かない
        /// </summary>
        [JsonPropertyName("body")]
        public IReadOnlyList<ulong> Body { get; init; } = default!;
    }

    /// <summary>
    /// 形の項目。kind に合うフィールドだけを書く。extrusion は profile・position・direction・depth、revolution は profile・position・axis・angle、swept_disk は directrix・radius・inner_radius・start・end、faces は points・faces・closed、boolean は operation・first・second、half_space は plane・agreement・box か polygon、mapped は origin・target・members。長さは文書の長さの単位
    /// </summary>
    public sealed record BuildingShapeItem
    {
        /// <summary>
        /// 項目の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 押し出す・回す断面
        /// </summary>
        [JsonPropertyName("profile")]
        public BuildingShapeProfile? Profile { get; init; }

        /// <summary>
        /// 押し出し・回転の局所の配置。書かなければ要素の配置のまま
        /// </summary>
        [JsonPropertyName("position")]
        public BuildingAxis3? Position { get; init; }

        /// <summary>
        /// 局所の押し出す向き [x, y, z]。z は 0 にできない。書かなければ [0, 0, 1]
        /// </summary>
        [JsonPropertyName("direction")]
        public IReadOnlyList<double>? Direction { get; init; }

        /// <summary>
        /// 押し出す深さ。正の値
        /// </summary>
        [JsonPropertyName("depth")]
        public double? Depth { get; init; }

        /// <summary>
        /// 断面を回す軸。断面の平面（局所の XY 平面）にある。マイナーバージョン 108 から
        /// </summary>
        [JsonPropertyName("axis")]
        public BuildingShapeRevolutionAxis? Axis { get; init; }

        /// <summary>
        /// 回す角度（ラジアン）。0 より大きく 2π 以下。文書の平面角の単位に直して書くので、文書は平面角の単位を持つこと。マイナーバージョン 108 から
        /// </summary>
        [JsonPropertyName("angle")]
        public double? Angle { get; init; }

        /// <summary>
        /// 円盤を沿わせる折れ線の [x, y, z] を 2 点以上。続く点は重ならない。マイナーバージョン 108 から
        /// </summary>
        [JsonPropertyName("directrix")]
        public IReadOnlyList<IReadOnlyList<double>>? Directrix { get; init; }

        /// <summary>
        /// 円盤の半径。正の値。マイナーバージョン 108 から
        /// </summary>
        [JsonPropertyName("radius")]
        public double? Radius { get; init; }

        /// <summary>
        /// 管の内側の半径。正で radius より小さい。書かなければ中実。マイナーバージョン 108 から
        /// </summary>
        [JsonPropertyName("inner_radius")]
        public double? InnerRadius { get; init; }

        /// <summary>
        /// 掃引を始める折れ線のパラメーター（1 区間で 1 進む）。書かなければ始点。IFC2X3 では書かなければ 0 を書く。マイナーバージョン 108 から
        /// </summary>
        [JsonPropertyName("start")]
        public double? Start { get; init; }

        /// <summary>
        /// 掃引を終える折れ線のパラメーター。start より大きく区間の数以下。書かなければ終点。IFC2X3 では書かなければ区間の数を書く。マイナーバージョン 108 から
        /// </summary>
        [JsonPropertyName("end")]
        public double? End { get; init; }

        /// <summary>
        /// 面集合の点 [x, y, z]
        /// </summary>
        [JsonPropertyName("points")]
        public IReadOnlyList<IReadOnlyList<double>>? Points { get; init; }

        /// <summary>
        /// 面集合の面
        /// </summary>
        [JsonPropertyName("faces")]
        public IReadOnlyList<BuildingShapeFace>? Faces { get; init; }

        /// <summary>
        /// true なら閉殻（立体。IfcFacetedBrep）。false か書かなければ開殻の面（IFC2X3 は IfcShellBasedSurfaceModel、IFC4 からは IfcPolygonalFaceSet）
        /// </summary>
        [JsonPropertyName("closed")]
        public bool? Closed { get; init; }

        /// <summary>
        /// 集合演算
        /// </summary>
        [JsonPropertyName("operation")]
        public string? Operation { get; init; }

        /// <summary>
        /// 集合演算の第 1 の対象。items の前にある項目の位置
        /// </summary>
        [JsonPropertyName("first")]
        public ulong? First { get; init; }

        /// <summary>
        /// 集合演算の第 2 の対象。差では第 1 から取り除く。items の前にある項目の位置
        /// </summary>
        [JsonPropertyName("second")]
        public ulong? Second { get; init; }

        /// <summary>
        /// 半空間の基準面の配置。局所の z 軸が面の法線
        /// </summary>
        [JsonPropertyName("plane")]
        public BuildingAxis3? Plane { get; init; }

        /// <summary>
        /// true なら法線と逆の側、false か書かなければ法線の向く側を内部とする
        /// </summary>
        [JsonPropertyName("agreement")]
        public bool? Agreement { get; init; }

        /// <summary>
        /// 半空間の計算用の囲みの箱（IfcBoxedHalfSpace）。座標系は IFC2X3 では基準面、IFC4 からは要素
        /// </summary>
        [JsonPropertyName("box")]
        public BuildingShapeBox? Box { get; init; }

        /// <summary>
        /// 半空間を制限する多角形（IfcPolygonalBoundedHalfSpace）
        /// </summary>
        [JsonPropertyName("polygon")]
        public BuildingShapePolygon? Polygon { get; init; }

        /// <summary>
        /// 写像元の基準位置。書かなければ原点
        /// </summary>
        [JsonPropertyName("origin")]
        public BuildingAxis3? Origin { get; init; }

        /// <summary>
        /// 写像先の変換
        /// </summary>
        [JsonPropertyName("target")]
        public BuildingShapeMapping? Target { get; init; }

        /// <summary>
        /// 写像元の表現の項目。items の前にある項目の位置で、1 つ以上
        /// </summary>
        [JsonPropertyName("members")]
        public IReadOnlyList<ulong>? Members { get; init; }
    }

    /// <summary>
    /// 形の項目の種類。extrusion は断面の押し出し（IfcExtrudedAreaSolid）、faces は面集合、boolean は集合演算（IfcBooleanResult。差で第 2 が半空間なら IfcBooleanClippingResult）、half_space は平面の半空間（集合演算の対象にだけ置く）、mapped は写像（IfcMappedItem）。revolution は断面の回転（IfcRevolvedAreaSolid）、swept_disk は円盤の掃引（IfcSweptDiskSolid）で、マイナーバージョン 108 から
    /// </summary>
    public static class BuildingShapeItemKind
    {
        /// <summary>extrusion</summary>
        public const string Extrusion = "extrusion";
        /// <summary>faces</summary>
        public const string Faces = "faces";
        /// <summary>boolean</summary>
        public const string Boolean = "boolean";
        /// <summary>half_space</summary>
        public const string HalfSpace = "half_space";
        /// <summary>mapped</summary>
        public const string Mapped = "mapped";
        /// <summary>revolution</summary>
        public const string Revolution = "revolution";
        /// <summary>swept_disk</summary>
        public const string SweptDisk = "swept_disk";
    }

    /// <summary>
    /// 断面を回す軸（IfcAxis1Placement）。断面の平面にある
    /// </summary>
    public sealed record BuildingShapeRevolutionAxis
    {
        /// <summary>
        /// 軸の通る点 [x, y]
        /// </summary>
        [JsonPropertyName("location")]
        public IReadOnlyList<double> Location { get; init; } = default!;

        /// <summary>
        /// 軸の向き [x, y]。0 にできない
        /// </summary>
        [JsonPropertyName("direction")]
        public IReadOnlyList<double> Direction { get; init; } = default!;
    }

    /// <summary>
    /// 集合演算。union は和、intersection は積、difference は差
    /// </summary>
    public static class BuildingBooleanOperation
    {
        /// <summary>union</summary>
        public const string Union = "union";
        /// <summary>intersection</summary>
        public const string Intersection = "intersection";
        /// <summary>difference</summary>
        public const string Difference = "difference";
    }

    /// <summary>
    /// 3 次元の局所の配置
    /// </summary>
    public sealed record BuildingAxis3
    {
        /// <summary>
        /// 原点 [x, y, z]
        /// </summary>
        [JsonPropertyName("location")]
        public IReadOnlyList<double> Location { get; init; } = default!;

        /// <summary>
        /// 局所の z 軸 [x, y, z]
        /// </summary>
        [JsonPropertyName("axis")]
        public IReadOnlyList<double>? Axis { get; init; }

        /// <summary>
        /// 局所の x 軸の参照方向 [x, y, z]
        /// </summary>
        [JsonPropertyName("reference")]
        public IReadOnlyList<double>? Reference { get; init; }
    }

    /// <summary>
    /// 押し出す断面。rectangle は x と y、circle は radius、polygon は outer と holes を書く
    /// </summary>
    public sealed record BuildingShapeProfile
    {
        /// <summary>
        /// 断面の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 断面の名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 矩形の局所の x の全幅。正の値
        /// </summary>
        [JsonPropertyName("x")]
        public double? X { get; init; }

        /// <summary>
        /// 矩形の局所の y の全高。正の値
        /// </summary>
        [JsonPropertyName("y")]
        public double? Y { get; init; }

        /// <summary>
        /// 円の半径。正の値
        /// </summary>
        [JsonPropertyName("radius")]
        public double? Radius { get; init; }

        /// <summary>
        /// 矩形と円の中心 [x, y]。書かなければ原点
        /// </summary>
        [JsonPropertyName("location")]
        public IReadOnlyList<double>? Location { get; init; }

        /// <summary>
        /// 矩形と円の局所の x 軸の参照方向 [x, y]。location と一緒に書く
        /// </summary>
        [JsonPropertyName("reference")]
        public IReadOnlyList<double>? Reference { get; init; }

        /// <summary>
        /// 多角形の外輪の [x, y] を 3 点以上。始点に戻る点は書かない
        /// </summary>
        [JsonPropertyName("outer")]
        public IReadOnlyList<IReadOnlyList<double>>? Outer { get; init; }

        /// <summary>
        /// 多角形の内輪
        /// </summary>
        [JsonPropertyName("holes")]
        public IReadOnlyList<IReadOnlyList<IReadOnlyList<double>>>? Holes { get; init; }
    }

    /// <summary>
    /// 断面の種類。rectangle は IfcRectangleProfileDef、circle は IfcCircleProfileDef、polygon は IfcArbitraryClosedProfileDef（内輪があれば IfcArbitraryProfileDefWithVoids）
    /// </summary>
    public static class BuildingShapeProfileKind
    {
        /// <summary>rectangle</summary>
        public const string Rectangle = "rectangle";
        /// <summary>circle</summary>
        public const string Circle = "circle";
        /// <summary>polygon</summary>
        public const string Polygon = "polygon";
    }

    /// <summary>
    /// 面集合の面。points の位置（0 から）で外輪と内輪を書く
    /// </summary>
    public sealed record BuildingShapeFace
    {
        /// <summary>
        /// 外輪の点の位置。3 つ以上
        /// </summary>
        [JsonPropertyName("boundary")]
        public IReadOnlyList<ulong> Boundary { get; init; } = default!;

        /// <summary>
        /// 内輪ごとの点の位置
        /// </summary>
        [JsonPropertyName("holes")]
        public IReadOnlyList<IReadOnlyList<ulong>>? Holes { get; init; }
    }

    /// <summary>
    /// 囲みの箱
    /// </summary>
    public sealed record BuildingShapeBox
    {
        /// <summary>
        /// 箱の隅 [x, y, z]
        /// </summary>
        [JsonPropertyName("corner")]
        public IReadOnlyList<double> Corner { get; init; } = default!;

        /// <summary>
        /// 各軸の長さ [x, y, z]。正の値
        /// </summary>
        [JsonPropertyName("dimensions")]
        public IReadOnlyList<double> Dimensions { get; init; } = default!;
    }

    /// <summary>
    /// 半空間を制限する多角形
    /// </summary>
    public sealed record BuildingShapePolygon
    {
        /// <summary>
        /// 境界の配置
        /// </summary>
        [JsonPropertyName("position")]
        public BuildingAxis3 Position { get; init; } = default!;

        /// <summary>
        /// 境界の局所の XY 平面の [x, y] を 3 点以上。始点に戻る点は書かない
        /// </summary>
        [JsonPropertyName("boundary")]
        public IReadOnlyList<IReadOnlyList<double>> Boundary { get; init; } = default!;
    }

    /// <summary>
    /// 写像先の変換（IfcCartesianTransformationOperator3D）。scales を書けば軸ごとの尺度（NonUniform）
    /// </summary>
    public sealed record BuildingShapeMapping
    {
        /// <summary>
        /// 写像先の原点 [x, y, z]。要素の座標系
        /// </summary>
        [JsonPropertyName("origin")]
        public IReadOnlyList<double> Origin { get; init; } = default!;

        /// <summary>
        /// x 軸を導く方向 [x, y, z]
        /// </summary>
        [JsonPropertyName("axis1")]
        public IReadOnlyList<double>? Axis1 { get; init; }

        /// <summary>
        /// y 軸を導く方向 [x, y, z]
        /// </summary>
        [JsonPropertyName("axis2")]
        public IReadOnlyList<double>? Axis2 { get; init; }

        /// <summary>
        /// z 軸を定める方向 [x, y, z]
        /// </summary>
        [JsonPropertyName("axis3")]
        public IReadOnlyList<double>? Axis3 { get; init; }

        /// <summary>
        /// 一様な尺度。正の値で、書かなければ 1
        /// </summary>
        [JsonPropertyName("scale")]
        public double? Scale { get; init; }

        /// <summary>
        /// 軸ごとの尺度 [x, y, z]。正の値。scale とは一緒に書けない
        /// </summary>
        [JsonPropertyName("scales")]
        public IReadOnlyList<double>? Scales { get; init; }
    }

    /// <summary>
    /// 扉や窓を開口（IfcOpeningElement）に IfcRelFillsElement で結ぶ。1 つの開口は 1 つの要素だけで埋める。マイナーバージョン 96 から
    /// </summary>
    public sealed record BuildingFillEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "fill";

        /// <summary>
        /// 開口。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("opening")]
        public BuildingRef Opening { get; init; } = default!;

        /// <summary>
        /// 埋める要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す
        /// </summary>
        [JsonPropertyName("filler")]
        public BuildingRef Filler { get; init; } = default!;
    }

    /// <summary>
    /// 当てた変更の結果。書き戻したファイルは blobs の file で返す
    /// </summary>
    public sealed record BuildingApplyResult
    {
        /// <summary>
        /// 変更ごとの結果。要求の edits と同じ順
        /// </summary>
        [JsonPropertyName("applied")]
        public IReadOnlyList<Applied> Applied { get; init; } = default!;

        /// <summary>
        /// 書き戻した文書のハッシュ。次の building_apply の前提条件に使う
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;
    }

    /// <summary>
    /// 開いた図面の文書を図面モデル（L2）に変換し、図面モデルのバイナリ（決定 0247）を blob で返す。配置は schema/drawing.toml にあり、元の文書の形式・系統・ハッシュも持つ。プラグインのモジュールが読んだ図面は、これを図面のモジュールの open に渡すと、元の形式とハッシュの読むだけの文書になる。マイナーバージョン 60 から
    /// </summary>
    public sealed record LiftRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "lift";

        /// <summary>
        /// 文書の名前。open で図面を開いたもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;
    }

    /// <summary>
    /// 図面モデルのバイナリの blob の番号
    /// </summary>
    public sealed record LiftResult
    {
        /// <summary>
        /// 図面モデルのバイナリの blob の番号（種類は drawing）。zm_take で取り出す
        /// </summary>
        [JsonPropertyName("blob")]
        public ulong Blob { get; init; }
    }

    /// <summary>
    /// 開いた IFC の建物モデルを、zm_push で渡した IDS で照合する（決定 0217・0219）。確かめられない facet は、指摘と分けて info の指摘で返す。マイナーバージョン 44 から
    /// </summary>
    public sealed record IdsCheckRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "ids_check";

        /// <summary>
        /// 文書の名前。open で IFC を開いたもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// IDS の入力の名前（zm_push で渡した .ids）
        /// </summary>
        [JsonPropertyName("ids")]
        public string Ids { get; init; } = default!;

        /// <summary>
        /// EXPRESS の入力の名前（zm_push で渡した .exp）。渡せば、IFC の属性の全体を EXPRESS の名前で照らす。渡さなければ、建物モデルのコンポーネントにある属性だけを照らす
        /// </summary>
        [JsonPropertyName("express")]
        public string? Express { get; init; }

        /// <summary>
        /// 返す最初の位置。前の応答の next_offset を渡す。書かなければ 0
        /// </summary>
        [JsonPropertyName("offset")]
        public ulong? Offset { get; init; }

        /// <summary>
        /// 返す数の上限。書かなければ 1000
        /// </summary>
        [JsonPropertyName("limit")]
        public uint? Limit { get; init; }
    }

    /// <summary>
    /// 照合の結果。指摘は offset から limit 個まで
    /// </summary>
    public sealed record IdsCheckResult
    {
        /// <summary>
        /// IDS の題
        /// </summary>
        [JsonPropertyName("title")]
        public string? Title { get; init; }

        /// <summary>
        /// 仕様ごとの結果。IDS の順
        /// </summary>
        [JsonPropertyName("specifications")]
        public IReadOnlyList<IdsSpecification> Specifications { get; init; } = default!;

        /// <summary>
        /// 指摘。仕様の順
        /// </summary>
        [JsonPropertyName("findings")]
        public IReadOnlyList<IdsFinding> Findings { get; init; } = default!;

        /// <summary>
        /// 全体の指摘の数
        /// </summary>
        [JsonPropertyName("total")]
        public ulong Total { get; init; }

        /// <summary>
        /// 続きの最初の位置。続きがなければ持たない
        /// </summary>
        [JsonPropertyName("next_offset")]
        public ulong? NextOffset { get; init; }
    }

    /// <summary>
    /// 仕様の結果
    /// </summary>
    public sealed record IdsSpecification
    {
        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 識別子
        /// </summary>
        [JsonPropertyName("identifier")]
        public string? Identifier { get; init; }

        /// <summary>
        /// 結果
        /// </summary>
        [JsonPropertyName("status")]
        public string Status { get; init; } = default!;

        /// <summary>
        /// 適用の条件に合う要素の数
        /// </summary>
        [JsonPropertyName("applicable")]
        public ulong Applicable { get; init; }

        /// <summary>
        /// 要件を満たさない要素の数
        /// </summary>
        [JsonPropertyName("failed")]
        public ulong Failed { get; init; }

        /// <summary>
        /// 確かめられなかった要素の数
        /// </summary>
        [JsonPropertyName("unsupported")]
        public ulong Unsupported { get; init; }
    }

    /// <summary>
    /// 指摘。diagnostic は診断と同じ形で、describe で文にできる
    /// </summary>
    public sealed record IdsFinding
    {
        /// <summary>
        /// 仕様の名前
        /// </summary>
        [JsonPropertyName("specification")]
        public string Specification { get; init; } = default!;

        /// <summary>
        /// code・重要度・場所（要素の ID）・値
        /// </summary>
        [JsonPropertyName("diagnostic")]
        public Diagnostic Diagnostic { get; init; } = default!;
    }

    /// <summary>
    /// 開いた IFC を ids_check と同じに照合し、選んだ指摘だけを開いた指摘としてレビューの文書（決定 0218・0219）に足す。足した文書は blobs の file で返す。マイナーバージョン 44 から
    /// </summary>
    public sealed record ReviewAdoptIdsRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "review_adopt_ids";

        /// <summary>
        /// 文書の名前。open で IFC を開いたもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// IDS の入力の名前（zm_push で渡した .ids）
        /// </summary>
        [JsonPropertyName("ids")]
        public string Ids { get; init; } = default!;

        /// <summary>
        /// EXPRESS の入力の名前（zm_push で渡した .exp）。渡せば、IFC の属性の全体を EXPRESS の名前で照らす。渡さなければ、建物モデルのコンポーネントにある属性だけを照らす
        /// </summary>
        [JsonPropertyName("express")]
        public string? Express { get; init; }

        /// <summary>
        /// 足す先のレビューの文書の入力の名前（zm_push で渡した JSON）。書かなければ空の文書に足す
        /// </summary>
        [JsonPropertyName("review")]
        public string? Review { get; init; }

        /// <summary>
        /// 指摘が指す対象の ID。文書になければ、文書の形式とハッシュで足す
        /// </summary>
        [JsonPropertyName("target")]
        public string Target { get; init; } = default!;

        /// <summary>
        /// 取り込む指摘の番号の列。ids_check の指摘の並びの順で、0 から数える
        /// </summary>
        [JsonPropertyName("findings")]
        public IReadOnlyList<ulong> Findings { get; init; } = default!;
    }

    /// <summary>
    /// IDS 照合の指摘を取り込んだ結果。足した文書は blobs の file で返す
    /// </summary>
    public sealed record ReviewAdoptIdsResult
    {
        /// <summary>
        /// 足した指摘の ID。取り込み済みで足さなかった指摘は持たない
        /// </summary>
        [JsonPropertyName("added")]
        public IReadOnlyList<string> Added { get; init; } = default!;

        /// <summary>
        /// 足した後の文書の指摘の数
        /// </summary>
        [JsonPropertyName("topics")]
        public ulong Topics { get; init; }
    }

    /// <summary>
    /// zm_push で渡した BCF 2.1 か 3.0 の bcfzip を読み、開いた IFC を対象にしたレビューの文書（決定 0214・0220）にする。topic は指摘に、comment はコメントに、viewpoint は 3D の場所に写し、要素の参照のハッシュは建物モデルの要素のハッシュで埋める。文書は blobs の file で返す。マイナーバージョン 45 から
    /// </summary>
    public sealed record BcfReadRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "bcf_read";

        /// <summary>
        /// BCF が指す建物モデルの文書の名前。open で IFC を開いたもの
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// bcfzip の入力の名前（zm_push で渡した .bcf）
        /// </summary>
        [JsonPropertyName("input")]
        public string Input { get; init; } = default!;

        /// <summary>
        /// レビューの文書の対象の ID
        /// </summary>
        [JsonPropertyName("target")]
        public string Target { get; init; } = default!;

        /// <summary>
        /// 指摘の状態と BCF の TopicStatus の文字列の対応の表。書かなければ Open・Resolved・Closed。読むとき、表にない文字列は open にし、元の文字列を status_label に残す
        /// </summary>
        [JsonPropertyName("statuses")]
        public IReadOnlyList<BcfStatus>? Statuses { get; init; }

        /// <summary>
        /// 出力するレビュー文書の 3D の場所（カメラの位置・幅と切断面の点）の長さの単位。省略時はメートル（従来互換、カメラの unit は省く）。millimeter・centimeter・meter・inch・foot を指定すると BCF のメートルから換算し、カメラの unit に記録する。unknown は推測せず bcf.unit.unsupported で失敗する。マイナーバージョン 122 から
        /// </summary>
        [JsonPropertyName("unit")]
        public string? Unit { get; init; }
    }

    /// <summary>
    /// 状態の対応
    /// </summary>
    public sealed record BcfStatus
    {
        /// <summary>
        /// BCF の TopicStatus の文字列
        /// </summary>
        [JsonPropertyName("text")]
        public string Text { get; init; } = default!;

        /// <summary>
        /// 指摘の状態
        /// </summary>
        [JsonPropertyName("status")]
        public string Status { get; init; } = default!;
    }

    /// <summary>
    /// 指摘の状態（決定 0214）
    /// </summary>
    public static class ReviewStatus
    {
        /// <summary>open</summary>
        public const string Open = "open";
        /// <summary>resolved</summary>
        public const string Resolved = "resolved";
        /// <summary>closed</summary>
        public const string Closed = "closed";
    }

    /// <summary>
    /// 読んだ bcfzip
    /// </summary>
    public sealed record BcfReadResult
    {
        /// <summary>
        /// BCF のバージョン
        /// </summary>
        [JsonPropertyName("version")]
        public string Version { get; init; } = default!;

        /// <summary>
        /// 指摘の数
        /// </summary>
        [JsonPropertyName("topics")]
        public ulong Topics { get; init; }
    }

    /// <summary>
    /// zm_push で渡したレビューの文書を、BCF の bcfzip に書く（決定 0214・0220）。バージョンは version で選ぶ（マイナーバージョン 61 から。それまでは 3.0 だけ）。target を対象にした 3D の場所を viewpoint にし、2D の場所と図形は書かずに診断する。original を渡せば、変えていない topic を元のバイト列のまま書き、変えた topic でも写さない要素と知らない要素を保つ。bcfzip は blobs の file で返す。マイナーバージョン 45 から
    /// </summary>
    public sealed record BcfWriteRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "bcf_write";

        /// <summary>
        /// レビューの文書の入力の名前（zm_push で渡した JSON）
        /// </summary>
        [JsonPropertyName("review")]
        public string Review { get; init; } = default!;

        /// <summary>
        /// viewpoint にする 3D の場所の対象の ID
        /// </summary>
        [JsonPropertyName("target")]
        public string Target { get; init; } = default!;

        /// <summary>
        /// 元の bcfzip の入力の名前（zm_push で渡した .bcf）。書かなければ新しく書く
        /// </summary>
        [JsonPropertyName("original")]
        public string? Original { get; init; }

        /// <summary>
        /// 指摘の状態と BCF の TopicStatus の文字列の対応の表。書かなければ Open・Resolved・Closed。読むとき、表にない文字列は open にし、元の文字列を status_label に残す
        /// </summary>
        [JsonPropertyName("statuses")]
        public IReadOnlyList<BcfStatus>? Statuses { get; init; }

        /// <summary>
        /// 種類のない指摘に書く TopicType
        /// </summary>
        [JsonPropertyName("kind")]
        public string? Kind { get; init; }

        /// <summary>
        /// 作者のない指摘とコメントに書く作者
        /// </summary>
        [JsonPropertyName("author")]
        public string? Author { get; init; }

        /// <summary>
        /// 日時のない指摘とコメントに書く日時（RFC 3339）
        /// </summary>
        [JsonPropertyName("date")]
        public string? Date { get; init; }

        /// <summary>
        /// 書く BCF のバージョン。2.1 か 3.0。書かなければ、original のバージョンか 3.0。original と違うバージョンでは書かず、bcf.conversion.unsupported で失敗する。ほかの値は call.value.invalid。マイナーバージョン 61 から
        /// </summary>
        [JsonPropertyName("version")]
        public string? Version { get; init; }

        /// <summary>
        /// レビュー文書の 3D の場所（カメラの位置・幅と切断面の点）の長さの単位。省略時はカメラの unit を使い、それもなければメートル（従来互換）。millimeter・centimeter・meter・inch・foot を BCF のメートルへ換算して書く。unknown またはカメラの unit との食い違いは推測せず bcf.unit.unsupported で失敗する。マイナーバージョン 122 から
        /// </summary>
        [JsonPropertyName("unit")]
        public string? Unit { get; init; }
    }

    /// <summary>
    /// 書いた bcfzip
    /// </summary>
    public sealed record BcfWriteResult
    {
        /// <summary>
        /// 書いた指摘の数
        /// </summary>
        [JsonPropertyName("topics")]
        public ulong Topics { get; init; }
    }

    /// <summary>
    /// 表の項目（後方互換のために残す未使用の定義。現在は layer_item・line_type_item・dimension_style_item・text_style_item・symbol_definition_item を使う）
    /// </summary>
    public sealed record TableItem
    {
        /// <summary>
        /// ID。表のレコードがハンドルを持てば layer/h10・line-type/h14、なければ読んだ順の番号（layer/2）。寸法スタイルは dimension-style/h1A か、寸法スタイルの並びの中の順（dimension-style/0）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156）
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 元の名前。翻訳しない
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156）
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;
    }

    /// <summary>
    /// レイヤの表の項目（決定 0162）。マイナーバージョン 22 から、状態とスタイルを持つ
    /// </summary>
    public sealed record LayerItem
    {
        /// <summary>
        /// ID。表のレコードがハンドルを持てば layer/h10、なければ読んだ順の番号（layer/2）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156）
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 元の名前。翻訳しない
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156）
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// ファイルに定義がある。偽なら、要素が名前で指すだけのレイヤで、ほかのフィールドを持たない。マイナーバージョン 22 から
        /// </summary>
        [JsonPropertyName("defined")]
        public bool Defined { get; init; }

        /// <summary>
        /// 表示する。マイナーバージョン 22 から
        /// </summary>
        [JsonPropertyName("visible")]
        public bool? Visible { get; init; }

        /// <summary>
        /// 印刷する。マイナーバージョン 22 から
        /// </summary>
        [JsonPropertyName("printable")]
        public bool? Printable { get; init; }

        /// <summary>
        /// 編集できる。マイナーバージョン 22 から
        /// </summary>
        [JsonPropertyName("editable")]
        public bool? Editable { get; init; }

        /// <summary>
        /// 凍結する。マイナーバージョン 22 から
        /// </summary>
        [JsonPropertyName("frozen")]
        public bool? Frozen { get; init; }

        /// <summary>
        /// 色。inherit を持たない。定義が色を持たなければ書かない。マイナーバージョン 22 から
        /// </summary>
        [JsonPropertyName("color")]
        public ColorChange? Color { get; init; }

        /// <summary>
        /// 線種の ID。定義が線種を持たなければ書かない。マイナーバージョン 22 から
        /// </summary>
        [JsonPropertyName("line_type_id")]
        public string? LineTypeId { get; init; }

        /// <summary>
        /// 線幅。inherit を持たない。定義が線幅を持たなければ書かない。マイナーバージョン 22 から
        /// </summary>
        [JsonPropertyName("line_weight")]
        public LineWeightChange? LineWeight { get; init; }
    }

    /// <summary>
    /// 線種の表の項目（決定 0164）。マイナーバージョン 26 から、定義を持つ
    /// </summary>
    public sealed record LineTypeItem
    {
        /// <summary>
        /// ID。表のレコードがハンドルを持てば line-type/h14、なければ読んだ順の番号（line-type/2）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156）
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 元の名前。翻訳しない
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156）
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// ファイルに定義がある。偽なら、要素が名前で指すだけの線種で、ほかのフィールドを持たない。マイナーバージョン 26 から
        /// </summary>
        [JsonPropertyName("defined")]
        public bool Defined { get; init; }

        /// <summary>
        /// 元の説明。マイナーバージョン 26 から
        /// </summary>
        [JsonPropertyName("description")]
        public string? Description { get; init; }

        /// <summary>
        /// 線と間の長さの列。正は線、負は間、0 は点。空なら実線。長さの単位は paper が決める。マイナーバージョン 26 から
        /// </summary>
        [JsonPropertyName("pattern")]
        public IReadOnlyList<double>? Pattern { get; init; }

        /// <summary>
        /// 列の長さが用紙の mm なら真、文書の単位なら偽。用紙の mm の列は line_type で変えられない。マイナーバージョン 26 から
        /// </summary>
        [JsonPropertyName("paper")]
        public bool? Paper { get; init; }

        /// <summary>
        /// 列の要素に形か文字を添える。添えれば、line_type で列の要素の数を変えられない。マイナーバージョン 26 から
        /// </summary>
        [JsonPropertyName("marked")]
        public bool? Marked { get; init; }

        /// <summary>
        /// 列の要素に添える形と文字（決定 0150・0166）。添えなければ空。マイナーバージョン 28 から
        /// </summary>
        [JsonPropertyName("marks")]
        public IReadOnlyList<LineTypeMark>? Marks { get; init; }
    }

    /// <summary>
    /// 寸法スタイルの表の項目（決定 0165）。マイナーバージョン 27 から、端部記号と大きさを持つ
    /// </summary>
    public sealed record DimensionStyleItem
    {
        /// <summary>
        /// ID。寸法スタイルのレコードがハンドルを持てば dimension-style/h1A、なければ寸法スタイルの並びの中の順（dimension-style/0）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156）
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 元の名前。翻訳しない
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156）
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 寸法線の 1 本目と 2 本目の補助線の側の端部記号の、ブロックの名前。空の名前は既定の矢印。マイナーバージョン 27 から
        /// </summary>
        [JsonPropertyName("ends")]
        public IReadOnlyList<string>? Ends { get; init; }

        /// <summary>
        /// 引出線の端部記号の、ブロックの名前。空の名前は既定の矢印。マイナーバージョン 27 から
        /// </summary>
        [JsonPropertyName("leader")]
        public string? Leader { get; init; }

        /// <summary>
        /// 端部記号の大きさ。文書の単位で、scale を掛ける前の値。マイナーバージョン 27 から
        /// </summary>
        [JsonPropertyName("size")]
        public double? Size { get; init; }

        /// <summary>
        /// 端部記号の代わりに描く斜線の大きさ。0 なら斜線を描かない。マイナーバージョン 27 から
        /// </summary>
        [JsonPropertyName("tick")]
        public double? Tick { get; init; }

        /// <summary>
        /// 大きさに掛ける倍率。0 はビューの縮尺から決める。マイナーバージョン 27 から
        /// </summary>
        [JsonPropertyName("scale")]
        public double? Scale { get; init; }
    }

    /// <summary>
    /// 線種の列の要素に添える形か文字（決定 0150・0166）。要素の始まりに、線の向きとずれで置く。マイナーバージョン 28 から
    /// </summary>
    public sealed record LineTypeMark
    {
        /// <summary>
        /// 添える列の要素の番号（pattern の添字）
        /// </summary>
        [JsonPropertyName("index")]
        public ulong Index { get; init; }

        /// <summary>
        /// 形（shape）か文字（text）
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 形の形のファイル。元の形式が指す文字スタイルがなければ書かない
        /// </summary>
        [JsonPropertyName("font")]
        public Font? Font { get; init; }

        /// <summary>
        /// 形の番号
        /// </summary>
        [JsonPropertyName("number")]
        public ulong? Number { get; init; }

        /// <summary>
        /// 文字の文字列
        /// </summary>
        [JsonPropertyName("text")]
        public string? Text { get; init; }

        /// <summary>
        /// 文字の文字スタイルの元の名前。元の形式が指す文字スタイルがなければ書かない
        /// </summary>
        [JsonPropertyName("style")]
        public string? Style { get; init; }

        /// <summary>
        /// 文字の文字スタイルの ID。tables の text_styles の ID で、名前で引いたもの（大文字と小文字を区別せず、同じ名前があれば先の項目）
        /// </summary>
        [JsonPropertyName("style_id")]
        public string? StyleId { get; init; }

        /// <summary>
        /// 文字の高さ。文字スタイルが決まった高さを持てば、それに scale を掛けたもの。持たなければ scale。単位は pattern と同じ
        /// </summary>
        [JsonPropertyName("height")]
        public double? Height { get; init; }

        /// <summary>
        /// 倍率。文字なら、文字スタイルの高さへの倍率
        /// </summary>
        [JsonPropertyName("scale")]
        public double Scale { get; init; }

        /// <summary>
        /// 回転（度、反時計回り）
        /// </summary>
        [JsonPropertyName("rotation")]
        public double Rotation { get; init; }

        /// <summary>
        /// 回転の基準
        /// </summary>
        [JsonPropertyName("rotation_basis")]
        public string RotationBasis { get; init; } = default!;

        /// <summary>
        /// 置く位置のずれ（x・y）。線の向きを x とする。単位は pattern と同じ
        /// </summary>
        [JsonPropertyName("offset")]
        public IReadOnlyList<double> Offset { get; init; } = default!;
    }

    /// <summary>
    /// 線種に添えるものの種類。shape は形のファイルの形、text は文字
    /// </summary>
    public static class LineTypeMarkKind
    {
        /// <summary>shape</summary>
        public const string Shape = "shape";
        /// <summary>text</summary>
        public const string Text = "text";
    }

    /// <summary>
    /// 回転の基準。relative は線の向きから、absolute は文書の x 軸から測る。upright は線の向きから測り、文字が逆さに見えるなら半回転する
    /// </summary>
    public static class MarkRotation
    {
        /// <summary>relative</summary>
        public const string Relative = "relative";
        /// <summary>absolute</summary>
        public const string Absolute = "absolute";
        /// <summary>upright</summary>
        public const string Upright = "upright";
    }

    /// <summary>
    /// 文字スタイルの表の項目（決定 0158）。フォントと縦書きは、この文字スタイルを指す文字に効く。高さ・幅の倍率・傾き・裏返し・上下反転は、新しく作る文字の既定の値で、今の文字はそれぞれの値を持つ。マイナーバージョン 20 から
    /// </summary>
    public sealed record TextStyleItem
    {
        /// <summary>
        /// ID。表のレコードがハンドルを持てば text-style/h11、なければ文字スタイルの並びの中の順（text-style/0）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156）
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 元の名前。翻訳しない
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156）
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// ファイルに定義がある。偽なら、ほかのフィールドを持たない
        /// </summary>
        [JsonPropertyName("defined")]
        public bool Defined { get; init; }

        /// <summary>
        /// 主のフォント。ファイルが決めていなければ書かない
        /// </summary>
        [JsonPropertyName("font")]
        public Font? Font { get; init; }

        /// <summary>
        /// 大きいフォント（漢字などの形のファイル）。なければ書かない
        /// </summary>
        [JsonPropertyName("big_font")]
        public Font? BigFont { get; init; }

        /// <summary>
        /// 決まった高さ。文書の単位。決めなければ書かない
        /// </summary>
        [JsonPropertyName("height")]
        public double? Height { get; init; }

        /// <summary>
        /// 幅の倍率
        /// </summary>
        [JsonPropertyName("width")]
        public double? Width { get; init; }

        /// <summary>
        /// 傾き（度）
        /// </summary>
        [JsonPropertyName("oblique")]
        public double? Oblique { get; init; }

        /// <summary>
        /// 左右を裏返す
        /// </summary>
        [JsonPropertyName("backward")]
        public bool? Backward { get; init; }

        /// <summary>
        /// 上下を反転する
        /// </summary>
        [JsonPropertyName("upside_down")]
        public bool? UpsideDown { get; init; }

        /// <summary>
        /// 縦書き
        /// </summary>
        [JsonPropertyName("vertical")]
        public bool? Vertical { get; init; }
    }

    /// <summary>
    /// フォントの指定。取得と字形の評価は使い手が行う
    /// </summary>
    public sealed record Font
    {
        /// <summary>
        /// 元の名前。形のファイルならファイルの名前、名前で指すフォントなら書体の名前。翻訳しない
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 太字。名前で指すフォントだけ
        /// </summary>
        [JsonPropertyName("bold")]
        public bool? Bold { get; init; }

        /// <summary>
        /// 斜体。名前で指すフォントだけ
        /// </summary>
        [JsonPropertyName("italic")]
        public bool? Italic { get; init; }

        /// <summary>
        /// 文字集合の番号（128 は Shift_JIS）。名前で指すフォントで、元の形式が決めていれば
        /// </summary>
        [JsonPropertyName("charset")]
        public ulong? Charset { get; init; }

        /// <summary>
        /// ピッチと系統の番号。名前で指すフォントで、元の形式が決めていれば
        /// </summary>
        [JsonPropertyName("pitch")]
        public ulong? Pitch { get; init; }
    }

    /// <summary>
    /// フォントの種類。shape は形のファイル（SHX など）、named は名前で指すフォント（TrueType など）
    /// </summary>
    public static class FontKind
    {
        /// <summary>shape</summary>
        public const string Shape = "shape";
        /// <summary>named</summary>
        public const string Named = "named";
    }

    /// <summary>
    /// 要素の出所。L1 のレコードの番号かバイト範囲（決定 0008）と、形式が持つキー（決定 0156）。ファイルから読んでいない要素は、レコードの番号もバイト範囲も持たない
    /// </summary>
    public sealed record Source
    {
        /// <summary>
        /// L1 のレコードの番号
        /// </summary>
        [JsonPropertyName("record")]
        public ulong? Record { get; init; }

        /// <summary>
        /// L1 のバイト範囲
        /// </summary>
        [JsonPropertyName("bytes")]
        public ByteRange? Bytes { get; init; }

        /// <summary>
        /// AutoCAD の系統のハンドル。大文字の 16 進。書き戻しても変わらない
        /// </summary>
        [JsonPropertyName("handle")]
        public string? Handle { get; init; }

        /// <summary>
        /// SXF のインスタンスの番号（#n の n）。10 進の文字列。マイナーバージョン 6 から
        /// </summary>
        [JsonPropertyName("instance")]
        public string? Instance { get; init; }
    }

    /// <summary>
    /// 応答。失敗したときも同じ形で、result を持たない
    /// </summary>
    public sealed record Response<TResult>
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン
        /// </summary>
        [JsonPropertyName("v")]
        public uint V { get; init; }

        /// <summary>
        /// 診断。入力の順
        /// </summary>
        [JsonPropertyName("diagnostics")]
        public IReadOnlyList<Diagnostic> Diagnostics { get; init; } = default!;

        /// <summary>
        /// バイナリの結果。Take で取り出す。次の Call で捨てる
        /// </summary>
        [JsonPropertyName("blobs")]
        public IReadOnlyList<Blob> Blobs { get; init; } = default!;

        /// <summary>
        /// op ごとの結果（Operations が引く結果の型）。失敗したときは持たない
        /// </summary>
        [JsonPropertyName("result")]
        public TResult? Result { get; init; }
    }

    /// <summary>
    /// 診断。人向けの文は持たず、文は describe で組み立てる（決定 0009）
    /// </summary>
    public sealed record Diagnostic
    {
        /// <summary>
        /// 変わらない名前（budget.records.exceeded など）。catalog/codes.toml にある
        /// </summary>
        [JsonPropertyName("code")]
        public string Code { get; init; } = default!;

        /// <summary>
        /// 重さ。code ごとに決まる
        /// </summary>
        [JsonPropertyName("severity")]
        public string Severity { get; init; } = default!;

        /// <summary>
        /// 変換の結果の段。code ごとに決まる。変換の結果を表さない code では持たない
        /// </summary>
        [JsonPropertyName("fidelity")]
        public string? Fidelity { get; init; }

        /// <summary>
        /// まとめた件数
        /// </summary>
        [JsonPropertyName("count")]
        public ulong Count { get; init; }

        /// <summary>
        /// 場所。入力の順に先頭の数件
        /// </summary>
        [JsonPropertyName("at")]
        public IReadOnlyList<Place> At { get; init; } = default!;

        /// <summary>
        /// 仕様の節
        /// </summary>
        [JsonPropertyName("cite")]
        public Cite? Cite { get; init; }

        /// <summary>
        /// 文に差し込む値。名前と型は code ごとに台帳が決める。2^53 − 1 を超える整数は文字列にする
        /// </summary>
        [JsonPropertyName("params")]
        public IReadOnlyDictionary<string, JsonAny> Params { get; init; } = default!;
    }

    /// <summary>
    /// 診断の重さ（決定 0009）。info は何も失っていない、warning は結果を使える、error は失敗した
    /// </summary>
    public static class Severity
    {
        /// <summary>info</summary>
        public const string Info = "info";
        /// <summary>warning</summary>
        public const string Warning = "warning";
        /// <summary>error</summary>
        public const string Error = "error";
    }

    /// <summary>
    /// 変換の結果の段のうち、`native` 以外のもの（決定 0009）
    /// </summary>
    public static class Fidelity
    {
        /// <summary>equivalent</summary>
        public const string Equivalent = "equivalent";
        /// <summary>approximated</summary>
        public const string Approximated = "approximated";
        /// <summary>drawn</summary>
        public const string Drawn = "drawn";
        /// <summary>dropped</summary>
        public const string Dropped = "dropped";
    }

    /// <summary>
    /// 診断の場所。ID と、L1 のレコード・バイト範囲（決定 0008 の出所）
    /// </summary>
    public sealed record Place
    {
        /// <summary>
        /// ID
        /// </summary>
        [JsonPropertyName("id")]
        public string? Id { get; init; }

        /// <summary>
        /// L1 のレコードの番号
        /// </summary>
        [JsonPropertyName("record")]
        public ulong? Record { get; init; }

        /// <summary>
        /// L1 のバイト範囲
        /// </summary>
        [JsonPropertyName("bytes")]
        public ByteRange? Bytes { get; init; }
    }

    /// <summary>
    /// バイト範囲（start から end の手前まで）
    /// </summary>
    public sealed record ByteRange
    {
        /// <summary>
        /// 先頭の位置
        /// </summary>
        [JsonPropertyName("start")]
        public ulong Start { get; init; }

        /// <summary>
        /// 終わりの位置（含まない）
        /// </summary>
        [JsonPropertyName("end")]
        public ulong End { get; init; }
    }

    /// <summary>
    /// 仕様の節。仕様の本文は写さない
    /// </summary>
    public sealed record Cite
    {
        /// <summary>
        /// 仕様の一覧での名前
        /// </summary>
        [JsonPropertyName("spec")]
        public string Spec { get; init; } = default!;

        /// <summary>
        /// 節
        /// </summary>
        [JsonPropertyName("section")]
        public string Section { get; init; } = default!;
    }

    /// <summary>
    /// 診断の値。数か文字列
    /// - 数: 数
    /// - 文字列: 文字列。図面に記録された名前、列挙の値のキー、2^53 − 1 を超える整数
    /// </summary>
    public static class ParamValue
    {
    }

    /// <summary>
    /// バイナリの結果
    /// </summary>
    public sealed record Blob
    {
        /// <summary>
        /// 番号。zm_take に渡す
        /// </summary>
        [JsonPropertyName("id")]
        public uint Id { get; init; }

        /// <summary>
        /// 種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// バイト数
        /// </summary>
        [JsonPropertyName("size")]
        public ulong Size { get; init; }
    }

    /// <summary>
    /// バイナリの結果の種類。file は書き出したファイル、image は描いた画像、scene は 2D のシーン（schema/scene.toml の配置、決定 0137・0172）、scene3d は 3D のシーン（schema/scene3d.toml の配置）、arrow は表（Arrow の IPC ストリーム。ネイティブでは zm_take_arrow でも取り出せる）、drawing は図面モデルのバイナリ（schema/drawing.toml の配置、決定 0247。マイナーバージョン 60 から）、tsv は表（UTF-8 の TSV。1 行目が列のキーで、タブ・改行・バックスラッシュをエスケープする。マイナーバージョン 118 から）
    /// </summary>
    public static class BlobKind
    {
        /// <summary>file</summary>
        public const string File = "file";
        /// <summary>image</summary>
        public const string Image = "image";
        /// <summary>scene</summary>
        public const string Scene = "scene";
        /// <summary>arrow</summary>
        public const string Arrow = "arrow";
        /// <summary>drawing</summary>
        public const string Drawing = "drawing";
        /// <summary>scene3d</summary>
        public const string Scene3d = "scene3d";
        /// <summary>tsv</summary>
        public const string Tsv = "tsv";
    }

    /// <summary>
    /// 表形式の結果の返し方。省略または json は応答の JSON に配列で返す。arrow は blobs に kind が arrow の blob（Arrow IPC ストリーム。ネイティブでは zm_take_arrow で C Stream Interface としても取り出せる）を返し、tsv は kind が tsv の UTF-8 の TSV を返す。マイナーバージョン 118 から
    /// </summary>
    public static class TableFormat
    {
        /// <summary>json</summary>
        public const string Json = "json";
        /// <summary>arrow</summary>
        public const string Arrow = "arrow";
        /// <summary>tsv</summary>
        public const string Tsv = "tsv";
    }

    /// <summary>
    /// tables で format に arrow または tsv を指定したときの、表ごとの blob 番号。layers・line_types・dimension_styles・text_styles・symbols の順に登録する。マイナーバージョン 118 から
    /// </summary>
    public sealed record TableBlobs
    {
        /// <summary>
        /// レイヤの表の blob 番号
        /// </summary>
        [JsonPropertyName("layers")]
        public uint Layers { get; init; }

        /// <summary>
        /// 線種の表の blob 番号
        /// </summary>
        [JsonPropertyName("line_types")]
        public uint LineTypes { get; init; }

        /// <summary>
        /// 寸法スタイルの表の blob 番号
        /// </summary>
        [JsonPropertyName("dimension_styles")]
        public uint DimensionStyles { get; init; }

        /// <summary>
        /// 文字スタイルの表の blob 番号
        /// </summary>
        [JsonPropertyName("text_styles")]
        public uint TextStyles { get; init; }

        /// <summary>
        /// 記号の定義の表の blob 番号
        /// </summary>
        [JsonPropertyName("symbols")]
        public uint Symbols { get; init; }
    }

    /// <summary>
    /// zm_session_new に渡す設定。渡さなければ既定の設定
    /// </summary>
    public sealed record SessionOptions
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 実行の形態。書かなければ、ネイティブのライブラリでは `native`、wasm のモジュールでは `wasm`（決定 0013）
        /// </summary>
        [JsonPropertyName("engine")]
        public string? Engine { get; init; }

        /// <summary>
        /// engine が `process` のときの、子プロセスにする CLI（zumen）の実行ファイルのパス。書かなければ、ライブラリと同じフォルダーの zumen を使う（決定 0013・0200）
        /// </summary>
        [JsonPropertyName("process_path")]
        public string? ProcessPath { get; init; }

        /// <summary>
        /// DXF・DWG・JWW の文書エンジンを作るときと変更を当てるときに使うスレッドの数の上限。省略時は 1。結果はスレッドの数に依らず同じ。スレッドを作れない環境（共有メモリのない wasm など）では 1 スレッドで動く。engine が `process` のときは子プロセスに渡さない（子は 1 スレッド）。マイナーバージョン 133 から（docs/live.md）
        /// </summary>
        [JsonPropertyName("threads")]
        public uint? Threads { get; init; }
    }

    /// <summary>
    /// 実行の形態（決定 0013）。`native` はプロセスの中でコアを動かす、`process` は子プロセスの CLI に送る、`wasm` は wasm のモジュールで動かす
    /// </summary>
    public static class Engine
    {
        /// <summary>native</summary>
        public const string Native = "native";
        /// <summary>process</summary>
        public const string Process = "process";
        /// <summary>wasm</summary>
        public const string Wasm = "wasm";
    }

    /// <summary>
    /// 線形（決定 0230）の上の所を、追加距離か測点の表記から求め、点・方向角・高さ・勾配を返す。線形は、要求に書く（alignment）か、open で開いた J-LandXML・IFC4.3・SIMA の文書（doc）の線形を id で指す。distances・stations・interval の所を、この順に並べて返す。求められない所は、理由を診断して除く。doc を渡せば、文書の線形と地表面の要約も返す。図面・BIM・土木地理・点群のモジュールに置く（決定 0253）。マイナーバージョン 46 から（doc と id はマイナーバージョン 47 から）
    /// </summary>
    public sealed record CivilRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// doc の座標点・高さ基準と、選んだ線形の IP・地盤縦断・片勾配・横断の値を返す。複数の線形があれば id が必要。省略は false。マイナーバージョン 87 から
        /// </summary>
        [JsonPropertyName("details")]
        public bool? Details { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "civil";

        /// <summary>
        /// 線形。doc と一緒には書かない
        /// </summary>
        [JsonPropertyName("alignment")]
        public CivilAlignment? Alignment { get; init; }

        /// <summary>
        /// open で開いた J-LandXML・IFC4.3・SIMA の文書の名前。マイナーバージョン 47 から
        /// </summary>
        [JsonPropertyName("doc")]
        public string? Doc { get; init; }

        /// <summary>
        /// doc の線形の ID。文書に線形が 1 つなら書かなくてよい。マイナーバージョン 47 から
        /// </summary>
        [JsonPropertyName("id")]
        public string? Id { get; init; }

        /// <summary>
        /// 追加距離（メートル）の列
        /// </summary>
        [JsonPropertyName("distances")]
        public IReadOnlyList<double>? Distances { get; init; }

        /// <summary>
        /// 測点の表記（No.12+5.000・No.12+5・No.12）の列。測点の不連続のために同じ値が何か所にもあれば、最初の所にして診断する
        /// </summary>
        [JsonPropertyName("stations")]
        public IReadOnlyList<string>? Stations { get; init; }

        /// <summary>
        /// 線形の初めから終わりまで、この間隔（メートル）ごとの所を足す。終わりの所も足す
        /// </summary>
        [JsonPropertyName("interval")]
        public double? Interval { get; init; }

        /// <summary>
        /// 測点の間隔（メートル）。書かなければ 20
        /// </summary>
        [JsonPropertyName("pitch")]
        public double? Pitch { get; init; }

        /// <summary>
        /// 測点の表記の端数の小数の桁数。書かなければ 3
        /// </summary>
        [JsonPropertyName("digits")]
        public uint? Digits { get; init; }
    }

    /// <summary>
    /// 線形。点は地図の空間（北と東、メートル）に置き、方向角は北から時計回りのラジアンにする。半径は、右へ曲がるものを正にする（決定 0230）
    /// </summary>
    public sealed record CivilAlignment
    {
        /// <summary>
        /// 平面線形の区間。線形の初めから順に並べる
        /// </summary>
        [JsonPropertyName("horizontal")]
        public IReadOnlyList<CivilHorizontal> Horizontal { get; init; } = default!;

        /// <summary>
        /// 縦断線形の区間。書かなければ高さを返さない
        /// </summary>
        [JsonPropertyName("vertical")]
        public IReadOnlyList<CivilVertical>? Vertical { get; init; }

        /// <summary>
        /// 線形の初めの測点の値（メートル）。書かなければ 0
        /// </summary>
        [JsonPropertyName("start_station")]
        public double? StartStation { get; init; }

        /// <summary>
        /// 測点の不連続。追加距離の順に並べる
        /// </summary>
        [JsonPropertyName("breaks")]
        public IReadOnlyList<CivilStationBreak>? Breaks { get; init; }
    }

    /// <summary>
    /// 平面線形の区間
    /// </summary>
    public sealed record CivilHorizontal
    {
        /// <summary>
        /// 区間の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 初めの点の北（メートル）
        /// </summary>
        [JsonPropertyName("northing")]
        public double Northing { get; init; }

        /// <summary>
        /// 初めの点の東（メートル）
        /// </summary>
        [JsonPropertyName("easting")]
        public double Easting { get; init; }

        /// <summary>
        /// 初めの方向角（北から時計回りのラジアン）
        /// </summary>
        [JsonPropertyName("direction")]
        public double Direction { get; init; }

        /// <summary>
        /// 長さ（メートル）
        /// </summary>
        [JsonPropertyName("length")]
        public double Length { get; init; }

        /// <summary>
        /// 円弧の半径（メートル）。arc に書く
        /// </summary>
        [JsonPropertyName("radius")]
        public double? Radius { get; init; }

        /// <summary>
        /// 緩和曲線の初めの半径（メートル）。直線の側は書かない
        /// </summary>
        [JsonPropertyName("start_radius")]
        public double? StartRadius { get; init; }

        /// <summary>
        /// 緩和曲線の終わりの半径（メートル）。直線の側は書かない
        /// </summary>
        [JsonPropertyName("end_radius")]
        public double? EndRadius { get; init; }

        /// <summary>
        /// 緩和曲線の種類。transition に書き、書かなければ clothoid
        /// </summary>
        [JsonPropertyName("curve")]
        public string? Curve { get; init; }
    }

    /// <summary>
    /// 縦断線形の区間
    /// </summary>
    public sealed record CivilVertical
    {
        /// <summary>
        /// 区間の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 初めの追加距離（メートル）
        /// </summary>
        [JsonPropertyName("start_distance")]
        public double StartDistance { get; init; }

        /// <summary>
        /// 初めの高さ（メートル）
        /// </summary>
        [JsonPropertyName("start_height")]
        public double StartHeight { get; init; }

        /// <summary>
        /// 初めの勾配（高さ ÷ 平面の距離）
        /// </summary>
        [JsonPropertyName("start_gradient")]
        public double StartGradient { get; init; }

        /// <summary>
        /// 平面の距離での長さ（メートル）
        /// </summary>
        [JsonPropertyName("length")]
        public double Length { get; init; }

        /// <summary>
        /// 放物線の終わりの勾配。parabola に書く
        /// </summary>
        [JsonPropertyName("end_gradient")]
        public double? EndGradient { get; init; }

        /// <summary>
        /// 円弧の半径（メートル）。上に凸のものを正にする。circular_arc に書く
        /// </summary>
        [JsonPropertyName("radius")]
        public double? Radius { get; init; }
    }

    /// <summary>
    /// 平面線形の区間の種類。直線・円弧・緩和曲線
    /// </summary>
    public static class CivilHorizontalKind
    {
        /// <summary>line</summary>
        public const string Line = "line";
        /// <summary>arc</summary>
        public const string Arc = "arc";
        /// <summary>transition</summary>
        public const string Transition = "transition";
    }

    /// <summary>
    /// 緩和曲線の種類。クロソイド・3 次放物線・サイン半波長逓減曲線・コサイン曲線・ブロス曲線・ヘルマート曲線・ウィーン曲線
    /// </summary>
    public static class CivilTransitionCurve
    {
        /// <summary>clothoid</summary>
        public const string Clothoid = "clothoid";
        /// <summary>cubic_parabola</summary>
        public const string CubicParabola = "cubic_parabola";
        /// <summary>sine_half_wave</summary>
        public const string SineHalfWave = "sine_half_wave";
        /// <summary>cosine</summary>
        public const string Cosine = "cosine";
        /// <summary>bloss</summary>
        public const string Bloss = "bloss";
        /// <summary>helmert</summary>
        public const string Helmert = "helmert";
        /// <summary>viennese</summary>
        public const string Viennese = "viennese";
    }

    /// <summary>
    /// 縦断線形の区間の種類。一定の勾配・2 次放物線・円弧
    /// </summary>
    public static class CivilVerticalKind
    {
        /// <summary>constant_gradient</summary>
        public const string ConstantGradient = "constant_gradient";
        /// <summary>parabola</summary>
        public const string Parabola = "parabola";
        /// <summary>circular_arc</summary>
        public const string CircularArc = "circular_arc";
    }

    /// <summary>
    /// 測点の不連続
    /// </summary>
    public sealed record CivilStationBreak
    {
        /// <summary>
        /// 追加距離（メートル）
        /// </summary>
        [JsonPropertyName("distance")]
        public double Distance { get; init; }

        /// <summary>
        /// 戻りの測点の値（不連続の手前から数えた値）
        /// </summary>
        [JsonPropertyName("back")]
        public double Back { get; init; }

        /// <summary>
        /// 進みの測点の値（不連続の先で数え直す値）
        /// </summary>
        [JsonPropertyName("ahead")]
        public double Ahead { get; init; }
    }

    /// <summary>
    /// 線形の上の所
    /// </summary>
    public sealed record CivilResult
    {
        /// <summary>
        /// details を求めた場合の保持値。マイナーバージョン 87 から
        /// </summary>
        [JsonPropertyName("details")]
        public CivilDetails? Details { get; init; }

        /// <summary>
        /// 平面線形の長さ（メートル）
        /// </summary>
        [JsonPropertyName("length")]
        public double Length { get; init; }

        /// <summary>
        /// 求めた所
        /// </summary>
        [JsonPropertyName("positions")]
        public IReadOnlyList<CivilPosition> Positions { get; init; } = default!;

        /// <summary>
        /// 所を求めた doc の線形の ID。マイナーバージョン 47 から
        /// </summary>
        [JsonPropertyName("alignment")]
        public string? Alignment { get; init; }

        /// <summary>
        /// doc の線形の要約。doc を渡したときに返す。マイナーバージョン 47 から
        /// </summary>
        [JsonPropertyName("alignments")]
        public IReadOnlyList<CivilAlignmentSummary>? Alignments { get; init; }

        /// <summary>
        /// doc の地表面（TIN）の要約。doc を渡したときに返す。マイナーバージョン 47 から
        /// </summary>
        [JsonPropertyName("surfaces")]
        public IReadOnlyList<CivilSurfaceSummary>? Surfaces { get; init; }

        /// <summary>
        /// doc の水平の座標系の EPSG のコード。分からなければ書かない。マイナーバージョン 47 から
        /// </summary>
        [JsonPropertyName("crs")]
        public ulong? Crs { get; init; }
    }

    /// <summary>
    /// 土木モデルの保持値。スキーマ 1.87 から
    /// </summary>
    public sealed record CivilDetails
    {
        /// <summary>
        /// 選んだ線形の値。線形がなければ書かない
        /// </summary>
        [JsonPropertyName("alignment")]
        public CivilAlignmentValues? Alignment { get; init; }

        /// <summary>
        /// 文書の座標点セット
        /// </summary>
        [JsonPropertyName("point_sets")]
        public IReadOnlyList<CivilPointSet> PointSets { get; init; } = default!;

        /// <summary>
        /// 文書の高さの基準。値は自動で T.P. に直さない
        /// </summary>
        [JsonPropertyName("height_reference")]
        public CivilHeightReference? HeightReference { get; init; }

        /// <summary>
        /// 文書の道路構成情報（Roadways の Roadway）。なければ書かない。マイナーバージョン 118 から
        /// </summary>
        [JsonPropertyName("roadways")]
        public IReadOnlyList<CivilRoadway>? Roadways { get; init; }
    }

    /// <summary>
    /// 道路の構成情報。マイナーバージョン 118 から
    /// </summary>
    public sealed record CivilRoadway
    {
        /// <summary>
        /// 元の名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 注記
        /// </summary>
        [JsonPropertyName("description")]
        public string? Description { get; init; }

        /// <summary>
        /// 参照する線形の ID。元の順序を保つ
        /// </summary>
        [JsonPropertyName("alignment_refs")]
        public IReadOnlyList<string> AlignmentRefs { get; init; } = default!;

        /// <summary>
        /// 開始測点（メートル、元の測点の値）
        /// </summary>
        [JsonPropertyName("start_station")]
        public double? StartStation { get; init; }

        /// <summary>
        /// 終了測点（メートル、元の測点の値）
        /// </summary>
        [JsonPropertyName("end_station")]
        public double? EndStation { get; init; }

        /// <summary>
        /// 設計速度の区間
        /// </summary>
        [JsonPropertyName("design_speeds")]
        public IReadOnlyList<CivilDesignSpeed> DesignSpeeds { get; init; } = default!;

        /// <summary>
        /// 元の位置
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;
    }

    /// <summary>
    /// 道路の設計速度区間。マイナーバージョン 118 から
    /// </summary>
    public sealed record CivilDesignSpeed
    {
        /// <summary>
        /// 開始測点（メートル、元の測点の値）
        /// </summary>
        [JsonPropertyName("start_station")]
        public double? StartStation { get; init; }

        /// <summary>
        /// 終了測点（メートル、元の測点の値）
        /// </summary>
        [JsonPropertyName("end_station")]
        public double? EndStation { get; init; }

        /// <summary>
        /// 設計速度（km/h）
        /// </summary>
        [JsonPropertyName("speed")]
        public double Speed { get; init; }

        /// <summary>
        /// 注記
        /// </summary>
        [JsonPropertyName("description")]
        public string? Description { get; init; }

        /// <summary>
        /// 元の位置
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;
    }

    /// <summary>
    /// 元の高さの基準
    /// </summary>
    public sealed record CivilHeightReference
    {
        /// <summary>
        /// 元の基準名
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 元の高さに足すと T.P. の高さになる差（メートル）。不明なら書かない
        /// </summary>
        [JsonPropertyName("tokyo_bay_offset")]
        public double? TokyoBayOffset { get; init; }

        /// <summary>
        /// 元の位置
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;
    }

    /// <summary>
    /// 線形の付随する値。元の順序を保つ
    /// </summary>
    public sealed record CivilAlignmentValues
    {
        /// <summary>
        /// 同じ名前の縦断が複数あり、名前で参照先を一意に定められない
        /// </summary>
        [JsonPropertyName("vertical_name_ambiguous")]
        public bool VerticalNameAmbiguous { get; init; }

        /// <summary>
        /// 選んだ線形の ID
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 保持した縦断線形の元の名前
        /// </summary>
        [JsonPropertyName("vertical_name")]
        public string? VerticalName { get; init; }

        /// <summary>
        /// IP の列。始点・終点を含む
        /// </summary>
        [JsonPropertyName("intersection_points")]
        public IReadOnlyList<CivilSurveyPoint> IntersectionPoints { get; init; } = default!;

        /// <summary>
        /// 地盤の縦断の折れ線
        /// </summary>
        [JsonPropertyName("ground_profiles")]
        public IReadOnlyList<CivilGroundProfile> GroundProfiles { get; init; } = default!;

        /// <summary>
        /// 片勾配とカントの区間
        /// </summary>
        [JsonPropertyName("cant")]
        public IReadOnlyList<CivilCant> Cant { get; init; } = default!;

        /// <summary>
        /// 横断の線と点
        /// </summary>
        [JsonPropertyName("cross_sections")]
        public IReadOnlyList<CivilCrossSection> CrossSections { get; init; } = default!;
    }

    /// <summary>
    /// IP・基準点などの座標点
    /// </summary>
    public sealed record CivilSurveyPoint
    {
        /// <summary>
        /// 元の名前。永続 ID と同一視しない
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 注記
        /// </summary>
        [JsonPropertyName("description")]
        public string? Description { get; init; }

        /// <summary>
        /// 北の座標（メートル）
        /// </summary>
        [JsonPropertyName("northing")]
        public double Northing { get; init; }

        /// <summary>
        /// 東の座標（メートル）
        /// </summary>
        [JsonPropertyName("easting")]
        public double Easting { get; init; }

        /// <summary>
        /// 文書の基準での標高（メートル）。省略は 0 にしない
        /// </summary>
        [JsonPropertyName("height")]
        public double? Height { get; init; }

        /// <summary>
        /// 基準点・水準点の種類
        /// </summary>
        [JsonPropertyName("class")]
        public string? Class { get; init; }

        /// <summary>
        /// 元の位置
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;
    }

    /// <summary>
    /// 元の順序を持つ座標点セット
    /// </summary>
    public sealed record CivilPointSet
    {
        /// <summary>
        /// 元の名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 注記
        /// </summary>
        [JsonPropertyName("description")]
        public string? Description { get; init; }

        /// <summary>
        /// 点
        /// </summary>
        [JsonPropertyName("points")]
        public IReadOnlyList<CivilSurveyPoint> Points { get; init; } = default!;

        /// <summary>
        /// 元の位置
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;
    }

    /// <summary>
    /// 地盤の縦断線
    /// </summary>
    public sealed record CivilGroundProfile
    {
        /// <summary>
        /// 元の名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 注記
        /// </summary>
        [JsonPropertyName("description")]
        public string? Description { get; init; }

        /// <summary>
        /// 追加距離と高さ
        /// </summary>
        [JsonPropertyName("points")]
        public IReadOnlyList<CivilProfilePoint> Points { get; init; } = default!;

        /// <summary>
        /// 元の位置
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;
    }

    /// <summary>
    /// 地盤縦断の点
    /// </summary>
    public sealed record CivilProfilePoint
    {
        /// <summary>
        /// 線形の初めからの追加距離（メートル）
        /// </summary>
        [JsonPropertyName("distance")]
        public double Distance { get; init; }

        /// <summary>
        /// 文書の基準での標高（メートル）
        /// </summary>
        [JsonPropertyName("height")]
        public double Height { get; init; }
    }

    /// <summary>
    /// 片勾配またはカントの区間
    /// </summary>
    public sealed record CivilCant
    {
        /// <summary>
        /// 初めの追加距離（メートル）
        /// </summary>
        [JsonPropertyName("start_distance")]
        public double StartDistance { get; init; }

        /// <summary>
        /// 区間の長さ（メートル）
        /// </summary>
        [JsonPropertyName("length")]
        public double Length { get; init; }

        /// <summary>
        /// superelevation は道路の左右の勾配（%）、rail は鉄道の左右の高さの差（mm）
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 初めの左と右
        /// </summary>
        [JsonPropertyName("start")]
        public IReadOnlyList<double> Start { get; init; } = default!;

        /// <summary>
        /// 終わりの左と右
        /// </summary>
        [JsonPropertyName("end")]
        public IReadOnlyList<double> End { get; init; } = default!;

        /// <summary>
        /// 鉄道の軌間（mm）。不明なら書かない
        /// </summary>
        [JsonPropertyName("gauge")]
        public double? Gauge { get; init; }

        /// <summary>
        /// 変わり方。元の値
        /// </summary>
        [JsonPropertyName("transition")]
        public string? Transition { get; init; }

        /// <summary>
        /// 元の位置
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;
    }

    /// <summary>
    /// 横断
    /// </summary>
    public sealed record CivilCrossSection
    {
        /// <summary>
        /// 追加距離（メートル）
        /// </summary>
        [JsonPropertyName("distance")]
        public double Distance { get; init; }

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 参照する縦断線形の元の名前
        /// </summary>
        [JsonPropertyName("profile")]
        public string? Profile { get; init; }

        /// <summary>
        /// 横断の線
        /// </summary>
        [JsonPropertyName("lines")]
        public IReadOnlyList<CivilCrossSectionLine> Lines { get; init; } = default!;

        /// <summary>
        /// 元の位置
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;
    }

    /// <summary>
    /// 横断の線。点の元の値を保つ
    /// </summary>
    public sealed record CivilCrossSectionLine
    {
        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 注記
        /// </summary>
        [JsonPropertyName("description")]
        public string? Description { get; init; }

        /// <summary>
        /// 幅員中心から見た側。元の値。離れの符号は変えない
        /// </summary>
        [JsonPropertyName("side")]
        public string? Side { get; init; }

        /// <summary>
        /// existing、design または元の値
        /// </summary>
        [JsonPropertyName("role")]
        public string Role { get; init; } = default!;

        /// <summary>
        /// elevation は文書の標高、formation_offset はその所の計画高からの差
        /// </summary>
        [JsonPropertyName("height_reference")]
        public string HeightReference { get; init; } = default!;

        /// <summary>
        /// 離れと元の高さ
        /// </summary>
        [JsonPropertyName("points")]
        public IReadOnlyList<CivilCrossSectionPoint> Points { get; init; } = default!;

        /// <summary>
        /// 元の位置
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;
    }

    /// <summary>
    /// 横断の点
    /// </summary>
    public sealed record CivilCrossSectionPoint
    {
        /// <summary>
        /// 中心線からの離れ（右を正、メートル）
        /// </summary>
        [JsonPropertyName("offset")]
        public double Offset { get; init; }

        /// <summary>
        /// 線の height_reference に従う高さ（メートル）
        /// </summary>
        [JsonPropertyName("height")]
        public double Height { get; init; }
    }

    /// <summary>
    /// 線形の要約
    /// </summary>
    public sealed record CivilAlignmentSummary
    {
        /// <summary>
        /// 線形の ID
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 平面線形の長さ（メートル）
        /// </summary>
        [JsonPropertyName("length")]
        public double Length { get; init; }

        /// <summary>
        /// 線形の初めの測点の値（メートル）
        /// </summary>
        [JsonPropertyName("start_station")]
        public double StartStation { get; init; }

        /// <summary>
        /// 平面線形の区間の数
        /// </summary>
        [JsonPropertyName("horizontal")]
        public ulong Horizontal { get; init; }

        /// <summary>
        /// 縦断線形の区間の数
        /// </summary>
        [JsonPropertyName("vertical")]
        public ulong Vertical { get; init; }

        /// <summary>
        /// 測点の不連続の数
        /// </summary>
        [JsonPropertyName("breaks")]
        public ulong Breaks { get; init; }

        /// <summary>
        /// 横断の数
        /// </summary>
        [JsonPropertyName("cross_sections")]
        public ulong CrossSections { get; init; }
    }

    /// <summary>
    /// 地表面（TIN）の要約
    /// </summary>
    public sealed record CivilSurfaceSummary
    {
        /// <summary>
        /// 地表面の ID
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 役割。existing（現況）・design（計画）か、元の形式の値
        /// </summary>
        [JsonPropertyName("role")]
        public string Role { get; init; } = default!;

        /// <summary>
        /// 点の数
        /// </summary>
        [JsonPropertyName("points")]
        public ulong Points { get; init; }

        /// <summary>
        /// 三角形の数
        /// </summary>
        [JsonPropertyName("triangles")]
        public ulong Triangles { get; init; }
    }

    /// <summary>
    /// 線形の上の 1 つの所
    /// </summary>
    public sealed record CivilPosition
    {
        /// <summary>
        /// 追加距離（メートル）
        /// </summary>
        [JsonPropertyName("distance")]
        public double Distance { get; init; }

        /// <summary>
        /// 測点の値（メートル）
        /// </summary>
        [JsonPropertyName("station")]
        public double Station { get; init; }

        /// <summary>
        /// 測点の表記。表記にできなければ書かない
        /// </summary>
        [JsonPropertyName("label")]
        public string? Label { get; init; }

        /// <summary>
        /// 点の北（メートル）
        /// </summary>
        [JsonPropertyName("northing")]
        public double Northing { get; init; }

        /// <summary>
        /// 点の東（メートル）
        /// </summary>
        [JsonPropertyName("easting")]
        public double Easting { get; init; }

        /// <summary>
        /// 接線の方向角（北から時計回りのラジアン）
        /// </summary>
        [JsonPropertyName("direction")]
        public double Direction { get; init; }

        /// <summary>
        /// 縦断線形の高さ（メートル）。求められなければ書かない
        /// </summary>
        [JsonPropertyName("height")]
        public double? Height { get; init; }

        /// <summary>
        /// 縦断線形の勾配。高さと同じく、求められなければ書かない
        /// </summary>
        [JsonPropertyName("gradient")]
        public double? Gradient { get; init; }
    }

    /// <summary>
    /// open で開いた点群（LAS・LAZ・PLY・XYZ・E57・GeoTIFF の DEM）の要約と、条件に合う点を返す。点は八分木の浅い段のノードから順に選ぶ（決定 0232）。点群のモジュールに置く（決定 0253）。マイナーバージョン 48 から
    /// </summary>
    public sealed record PointcloudRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "pointcloud";

        /// <summary>
        /// open で開いた点群の文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 点を選ぶ範囲。書かなければ全体
        /// </summary>
        [JsonPropertyName("region")]
        public PointcloudBox? Region { get; init; }

        /// <summary>
        /// 許容差（点の間隔、メートル）。これより細かい段の点を選ばない。書かなければすべての段
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }

        /// <summary>
        /// 返す点の数の上限。書かなければ点を返さず、要約だけを返す
        /// </summary>
        [JsonPropertyName("limit")]
        public ulong? Limit { get; init; }

        /// <summary>
        /// 選んだ点の返し方。省略または json は従来どおり selected の配列に返す。arrow または tsv を指定すると選んだ点の列は blobs に表の blob として登録し、blob に番号を返す（limit を書いたときの selected には空の positions と truncated・level を返す）。マイナーバージョン 118 から
        /// </summary>
        [JsonPropertyName("format")]
        public string? Format { get; init; }
    }

    /// <summary>
    /// 地図の空間の箱。北・東・標高（メートル）の最小と最大
    /// </summary>
    public sealed record PointcloudBox
    {
        /// <summary>
        /// 最小の北・東・標高
        /// </summary>
        [JsonPropertyName("min")]
        public IReadOnlyList<double> Min { get; init; } = default!;

        /// <summary>
        /// 最大の北・東・標高
        /// </summary>
        [JsonPropertyName("max")]
        public IReadOnlyList<double> Max { get; init; } = default!;
    }

    /// <summary>
    /// 点群の要約と、選んだ点
    /// </summary>
    public sealed record PointcloudResult
    {
        /// <summary>
        /// 点の数
        /// </summary>
        [JsonPropertyName("points")]
        public ulong Points { get; init; }

        /// <summary>
        /// 点の範囲。点がなければ書かない
        /// </summary>
        [JsonPropertyName("bounds")]
        public PointcloudBox? Bounds { get; init; }

        /// <summary>
        /// 水平の座標系の EPSG のコード。分からなければ書かない
        /// </summary>
        [JsonPropertyName("crs")]
        public ulong? Crs { get; init; }

        /// <summary>
        /// 高さの座標系の EPSG のコード。分からなければ書かない
        /// </summary>
        [JsonPropertyName("vertical")]
        public ulong? Vertical { get; init; }

        /// <summary>
        /// 点が持つ属性（position・intensity・classification・color・returns・time）
        /// </summary>
        [JsonPropertyName("attributes")]
        public IReadOnlyList<string> Attributes { get; init; } = default!;

        /// <summary>
        /// 八分木のいちばん深い段
        /// </summary>
        [JsonPropertyName("depth")]
        public ulong Depth { get; init; }

        /// <summary>
        /// 八分木のノードの数
        /// </summary>
        [JsonPropertyName("nodes")]
        public ulong Nodes { get; init; }

        /// <summary>
        /// 選んだ点。limit を書いたときに返す
        /// </summary>
        [JsonPropertyName("selected")]
        public PointcloudPoints? Selected { get; init; }

        /// <summary>
        /// format に arrow または tsv を指定したときの表の blob 番号。json または省略時は持たない。マイナーバージョン 118 から
        /// </summary>
        [JsonPropertyName("blob")]
        public uint? Blob { get; init; }
    }

    /// <summary>
    /// 選んだ点。どの列も、選んだ点の順で同じ長さにする
    /// </summary>
    public sealed record PointcloudPoints
    {
        /// <summary>
        /// 北・東・標高（メートル）
        /// </summary>
        [JsonPropertyName("positions")]
        public IReadOnlyList<IReadOnlyList<double>> Positions { get; init; } = default!;

        /// <summary>
        /// 強度。点群が持つときに返す
        /// </summary>
        [JsonPropertyName("intensity")]
        public IReadOnlyList<ulong>? Intensity { get; init; }

        /// <summary>
        /// 分類。点群が持つときに返す
        /// </summary>
        [JsonPropertyName("classification")]
        public IReadOnlyList<ulong>? Classification { get; init; }

        /// <summary>
        /// 色（赤・緑・青。16 ビット）。点群が持つときに返す
        /// </summary>
        [JsonPropertyName("color")]
        public IReadOnlyList<IReadOnlyList<ulong>>? Color { get; init; }

        /// <summary>
        /// limit のために選ばなかった点がある
        /// </summary>
        [JsonPropertyName("truncated")]
        public bool Truncated { get; init; }

        /// <summary>
        /// 選んだいちばん深い段
        /// </summary>
        [JsonPropertyName("level")]
        public ulong Level { get; init; }
    }

    /// <summary>
    /// 管理 XML の項目を変更し、file blob を返す。入力は変更しない。すべての経路は元の文書で解き、失敗時は結果を返さない。図面のモジュールに置く。マイナーバージョン 84 から
    /// </summary>
    public sealed record DeliveryApplyRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "delivery_apply";

        /// <summary>
        /// 管理 XML の入力の名前
        /// </summary>
        [JsonPropertyName("input")]
        public string Input { get; init; } = default!;

        /// <summary>
        /// 元の XML の文書ハッシュ。違えば変更しない。省略すれば検査しない
        /// </summary>
        [JsonPropertyName("hash")]
        public string? Hash { get; init; }

        /// <summary>
        /// 指定する順の変更。同じ親への追加は順序を保つ
        /// </summary>
        [JsonPropertyName("edits")]
        public IReadOnlyList<JsonAny> Edits { get; init; } = default!;

        /// <summary>
        /// 版の照合に使うプロファイルと継承元の入力名
        /// </summary>
        [JsonPropertyName("profiles")]
        public IReadOnlyList<string>? Profiles { get; init; }

        /// <summary>
        /// 編集後に照らす基準の系統と版。省略すると編集だけを行う
        /// </summary>
        [JsonPropertyName("profile")]
        public ProfileRef? Profile { get; init; }
    }

    /// <summary>
    /// 変更後の管理 XML の情報。file blob は 1 個。入力は変更しない
    /// </summary>
    public sealed record DeliveryApplyResult
    {
        /// <summary>
        /// 元の入力の名前
        /// </summary>
        [JsonPropertyName("input")]
        public string Input { get; init; } = default!;

        /// <summary>
        /// 変更後のバイト列の文書ハッシュ
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 適用した変更の数
        /// </summary>
        [JsonPropertyName("applied")]
        public ulong Applied { get; init; }

        /// <summary>
        /// 版を指定したときの部分照合。違反があっても編集後のファイルを返す
        /// </summary>
        [JsonPropertyName("validation")]
        public DeliveryEditValidation? Validation { get; init; }
    }

    /// <summary>
    /// 指定版で編集した箇所を照らした結果。マイナーバージョン 115 から
    /// </summary>
    public sealed record DeliveryEditValidation
    {
        /// <summary>
        /// 解決したプロファイルを継承元から並べた列
        /// </summary>
        [JsonPropertyName("chain")]
        public IReadOnlyList<ProfileIdentity> Chain { get; init; } = default!;

        /// <summary>
        /// 変更と規則の順に並べた結果
        /// </summary>
        [JsonPropertyName("checks")]
        public IReadOnlyList<DeliveryEditCheck> Checks { get; init; } = default!;

        /// <summary>
        /// 照合の対象外。子の順序と最小数、属性、追加した部分木の内容、変更していない項目
        /// </summary>
        [JsonPropertyName("unchecked")]
        public IReadOnlyList<string> Unchecked { get; init; } = default!;
    }

    /// <summary>
    /// 変更に対する版ごとの規則と出力 XML のバイト範囲
    /// </summary>
    public sealed record DeliveryEditCheck
    {
        /// <summary>
        /// edits の位置。0 から数える
        /// </summary>
        [JsonPropertyName("edit")]
        public ulong Edit { get; init; }

        /// <summary>
        /// matched・violated・unchecked のいずれか
        /// </summary>
        [JsonPropertyName("status")]
        public string Status { get; init; } = default!;

        /// <summary>
        /// 照らした text・child_count、または確認できない理由
        /// </summary>
        [JsonPropertyName("reason")]
        public string Reason { get; init; } = default!;

        /// <summary>
        /// 照らした規則の ID。該当する規則がなければ省略する
        /// </summary>
        [JsonPropertyName("rule")]
        public string? Rule { get; init; }

        /// <summary>
        /// 変更後の対象要素の最初のバイト
        /// </summary>
        [JsonPropertyName("start")]
        public ulong Start { get; init; }

        /// <summary>
        /// 変更後の対象要素の末尾の次のバイト
        /// </summary>
        [JsonPropertyName("end")]
        public ulong End { get; init; }
    }

    /// <summary>
    /// 根からたどる子。接頭辞を含む名前で区別する
    /// </summary>
    public sealed record DeliveryPathStep
    {
        /// <summary>
        /// 接頭辞を含む元の要素名
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 同名の兄弟の中の位置。0 から数え、省略すると 0
        /// </summary>
        [JsonPropertyName("index")]
        public ulong? Index { get; init; }
    }

    /// <summary>
    /// 親の名前空間を引き継ぐ追加要素。属性と名前空間宣言は追加しない
    /// </summary>
    public sealed record DeliveryNewElement
    {
        /// <summary>
        /// 接頭辞を含む要素名。接頭辞は親で宣言済みのものに限る
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 子の前に書く文字。文字参照にする前の値
        /// </summary>
        [JsonPropertyName("value")]
        public string? Value { get; init; }

        /// <summary>
        /// 子の要素。書く順。省略すると空
        /// </summary>
        [JsonPropertyName("children")]
        public IReadOnlyList<DeliveryNewElement>? Children { get; init; }
    }

    /// <summary>
    /// 元の文書の項目の更新か、子の記録の追加。空の path は根を指す。同じ項目の更新を重ねたり、更新と追加を混ぜたりしない
    /// </summary>
    public static class DeliveryEdit
    {
        /// <summary>タグのフィールドの名前</summary>
        public const string Tag = "kind";

        /// <summary>タグの値と、その形の型</summary>
        public static readonly IReadOnlyDictionary<string, global::System.Type> Variants = new Dictionary<string, global::System.Type>
        {
            ["set_text"] = typeof(DeliverySetText),
            ["append"] = typeof(DeliveryAppend),
        };
    }

    /// <summary>
    /// 子の要素を持たない項目の文字を置き換える。注記と処理命令は保つ
    /// </summary>
    public sealed record DeliverySetText
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "set_text";

        /// <summary>
        /// 根からの経路
        /// </summary>
        [JsonPropertyName("path")]
        public IReadOnlyList<DeliveryPathStep> Path { get; init; } = default!;

        /// <summary>
        /// 文字参照にする前の値
        /// </summary>
        [JsonPropertyName("value")]
        public string Value { get; init; } = default!;
    }

    /// <summary>
    /// 親の末尾に子の記録を足す。名前・文字コード・予算を検査する
    /// </summary>
    public sealed record DeliveryAppend
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "append";

        /// <summary>
        /// 親の根からの経路
        /// </summary>
        [JsonPropertyName("path")]
        public IReadOnlyList<DeliveryPathStep> Path { get; init; } = default!;

        /// <summary>
        /// 追加する記録の木
        /// </summary>
        [JsonPropertyName("child")]
        public DeliveryNewElement Child { get; init; } = default!;
    }

    /// <summary>
    /// 電子納品の成果品（決定 0241）を読み、管理ファイルの要約を返す。成果品は、zm_push で渡した入力のうち root の下にある名前の集まりか、ZIP の入力（archive）で渡す。profiles と profile を渡せば、プロファイルの delivery- で始まる照合の種類の規則と照らし、指摘を返す（#384）。ほかの種類の規則は飛ばす。図面のモジュールに置く。マイナーバージョン 53 から
    /// </summary>
    public sealed record DeliveryCheckRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "delivery_check";

        /// <summary>
        /// 成果品の起点。/ で終わる入力の名前の前の部分（納品/ など）。archive と一緒には書かない
        /// </summary>
        [JsonPropertyName("root")]
        public string? Root { get; init; }

        /// <summary>
        /// 成果品の ZIP の入力の名前。root と一緒には書かない
        /// </summary>
        [JsonPropertyName("archive")]
        public string? Archive { get; init; }

        /// <summary>
        /// プロファイルの入力の名前の列。extends で指す先も、すべて渡す
        /// </summary>
        [JsonPropertyName("profiles")]
        public IReadOnlyList<string>? Profiles { get; init; }

        /// <summary>
        /// 照合に使うプロファイル。profiles の中から選ぶ
        /// </summary>
        [JsonPropertyName("profile")]
        public ProfileRef? Profile { get; init; }

        /// <summary>
        /// 返す指摘の初めの位置
        /// </summary>
        [JsonPropertyName("offset")]
        public ulong? Offset { get; init; }

        /// <summary>
        /// 返す指摘の数の上限。書かなければ 10000
        /// </summary>
        [JsonPropertyName("limit")]
        public uint? Limit { get; init; }
    }

    /// <summary>
    /// 成果品の要約と、照合の結果。照合の結果は check と同じ形
    /// </summary>
    public sealed record DeliveryCheckResult
    {
        /// <summary>
        /// 成果品のファイルの数
        /// </summary>
        [JsonPropertyName("files")]
        public ulong Files { get; init; }

        /// <summary>
        /// 管理ファイルの要約。名前の順
        /// </summary>
        [JsonPropertyName("managed")]
        public IReadOnlyList<DeliveryManaged> Managed { get; init; } = default!;

        /// <summary>
        /// 照合に使ったプロファイルの鎖。基から順に。プロファイルを渡さなければ空
        /// </summary>
        [JsonPropertyName("chain")]
        public IReadOnlyList<ProfileIdentity> Chain { get; init; } = default!;

        /// <summary>
        /// 規則ごとの指摘の数
        /// </summary>
        [JsonPropertyName("rules")]
        public IReadOnlyList<CheckRule> Rules { get; init; } = default!;

        /// <summary>
        /// 指摘
        /// </summary>
        [JsonPropertyName("findings")]
        public IReadOnlyList<CheckFinding> Findings { get; init; } = default!;

        /// <summary>
        /// 指摘の数の全体
        /// </summary>
        [JsonPropertyName("total")]
        public ulong Total { get; init; }

        /// <summary>
        /// 続きの指摘の位置。続きがなければ書かない
        /// </summary>
        [JsonPropertyName("next_offset")]
        public ulong? NextOffset { get; init; }
    }

    /// <summary>
    /// 工事写真（JPEG）の Exif と XMP を読み、画素数・向き・撮影の日時・位置などを返す（#387）。画像は復号しない。図面のモジュールに置く。マイナーバージョン 55 から
    /// </summary>
    public sealed record PhotoRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "photo";

        /// <summary>
        /// JPEG の入力の名前
        /// </summary>
        [JsonPropertyName("input")]
        public string Input { get; init; } = default!;
    }

    /// <summary>
    /// 写真の情報。ファイルが持たない値は書かない
    /// </summary>
    public sealed record PhotoResult
    {
        /// <summary>
        /// 画素の幅（フレームのヘッダー）
        /// </summary>
        [JsonPropertyName("width")]
        public ulong? Width { get; init; }

        /// <summary>
        /// 画素の高さ（フレームのヘッダー）
        /// </summary>
        [JsonPropertyName("height")]
        public ulong? Height { get; init; }

        /// <summary>
        /// 向き（Exif の Orientation、1〜8）
        /// </summary>
        [JsonPropertyName("orientation")]
        public uint? Orientation { get; init; }

        /// <summary>
        /// 撮影の日時（YYYY-MM-DDTHH:MM:SS、時差があれば +09:00 などを足す）
        /// </summary>
        [JsonPropertyName("taken")]
        public string? Taken { get; init; }

        /// <summary>
        /// 機器の作り手
        /// </summary>
        [JsonPropertyName("make")]
        public string? Make { get; init; }

        /// <summary>
        /// 機器の型
        /// </summary>
        [JsonPropertyName("model")]
        public string? Model { get; init; }

        /// <summary>
        /// 撮った位置（GPS の緯度・経度、度）。測地系は換算しない
        /// </summary>
        [JsonPropertyName("position")]
        public PhotoPosition? Position { get; init; }

        /// <summary>
        /// 撮った向き（度）
        /// </summary>
        [JsonPropertyName("direction")]
        public double? Direction { get; init; }

        /// <summary>
        /// 向きの基準（T は真北、M は磁北）
        /// </summary>
        [JsonPropertyName("direction_reference")]
        public string? DirectionReference { get; init; }

        /// <summary>
        /// GPS の測地系の名前（GPSMapDatum）
        /// </summary>
        [JsonPropertyName("datum")]
        public string? Datum { get; init; }

        /// <summary>
        /// XMP の性質。文書の順
        /// </summary>
        [JsonPropertyName("xmp")]
        public IReadOnlyList<PhotoProperty> Xmp { get; init; } = default!;
    }

    /// <summary>
    /// 撮った位置
    /// </summary>
    public sealed record PhotoPosition
    {
        /// <summary>
        /// 緯度（度、北が正）
        /// </summary>
        [JsonPropertyName("latitude")]
        public double Latitude { get; init; }

        /// <summary>
        /// 経度（度、東が正）
        /// </summary>
        [JsonPropertyName("longitude")]
        public double Longitude { get; init; }

        /// <summary>
        /// 高さ（m、海面より下は負）
        /// </summary>
        [JsonPropertyName("altitude")]
        public double? Altitude { get; init; }
    }

    /// <summary>
    /// XMP の性質
    /// </summary>
    public sealed record PhotoProperty
    {
        /// <summary>
        /// 名前空間の URI
        /// </summary>
        [JsonPropertyName("namespace")]
        public string Namespace { get; init; } = default!;

        /// <summary>
        /// 接頭辞を除いた名前
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 値。配列は最初の項目の値
        /// </summary>
        [JsonPropertyName("value")]
        public string Value { get; init; } = default!;
    }

    /// <summary>
    /// 地質・土質調査のボーリング交換用データ（BED0500.DTD の XML）を読み、ボーリングの位置・標高と、地層・色調・観察記事・標準貫入試験・孔内水位を返す（#390）。ほかの試験と判定表は読まない。図面のモジュールに置く。マイナーバージョン 57 から
    /// </summary>
    public sealed record BoringRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "boring";

        /// <summary>
        /// ボーリング交換用データの入力の名前
        /// </summary>
        [JsonPropertyName("input")]
        public string Input { get; init; } = default!;
    }

    /// <summary>
    /// 読んだボーリング。深さは地表からの m（GL.-m）
    /// </summary>
    public sealed record BoringResult
    {
        /// <summary>
        /// 適用規格。文書の順
        /// </summary>
        [JsonPropertyName("standards")]
        public IReadOnlyList<string> Standards { get; init; } = default!;

        /// <summary>
        /// 公開フラグのコード
        /// </summary>
        [JsonPropertyName("publication")]
        public string? Publication { get; init; }

        /// <summary>
        /// 事業工事名
        /// </summary>
        [JsonPropertyName("project")]
        public string? Project { get; init; }

        /// <summary>
        /// 調査名
        /// </summary>
        [JsonPropertyName("survey")]
        public string? Survey { get; init; }

        /// <summary>
        /// ボーリング名
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// ボーリング総数
        /// </summary>
        [JsonPropertyName("count")]
        public ulong? Count { get; init; }

        /// <summary>
        /// ボーリング連番
        /// </summary>
        [JsonPropertyName("serial")]
        public ulong? Serial { get; init; }

        /// <summary>
        /// 孔口の位置。測地系は換算しない
        /// </summary>
        [JsonPropertyName("position")]
        public BoringPosition? Position { get; init; }

        /// <summary>
        /// 位置の測地系
        /// </summary>
        [JsonPropertyName("datum")]
        public string? Datum { get; init; }

        /// <summary>
        /// 調査位置の住所
        /// </summary>
        [JsonPropertyName("address")]
        public string? Address { get; init; }

        /// <summary>
        /// 調査期間の始まりの日（YYYY-MM-DD）
        /// </summary>
        [JsonPropertyName("start")]
        public string? Start { get; init; }

        /// <summary>
        /// 調査期間の終わりの日（YYYY-MM-DD）
        /// </summary>
        [JsonPropertyName("end")]
        public string? End { get; init; }

        /// <summary>
        /// 孔口標高
        /// </summary>
        [JsonPropertyName("elevation")]
        public BoringHeight? Elevation { get; init; }

        /// <summary>
        /// 総削孔長（m）
        /// </summary>
        [JsonPropertyName("length")]
        public double? Length { get; init; }

        /// <summary>
        /// 削孔の角度（度）
        /// </summary>
        [JsonPropertyName("angle")]
        public double? Angle { get; init; }

        /// <summary>
        /// 削孔の方位（度）
        /// </summary>
        [JsonPropertyName("direction")]
        public double? Direction { get; init; }

        /// <summary>
        /// 工学的地質区分名・現場土質名。文書の順
        /// </summary>
        [JsonPropertyName("layers")]
        public IReadOnlyList<BoringLayer> Layers { get; init; } = default!;

        /// <summary>
        /// 色調。文書の順
        /// </summary>
        [JsonPropertyName("colors")]
        public IReadOnlyList<BoringColor> Colors { get; init; } = default!;

        /// <summary>
        /// 観察記事。文書の順
        /// </summary>
        [JsonPropertyName("observations")]
        public IReadOnlyList<BoringObservation> Observations { get; init; } = default!;

        /// <summary>
        /// 標準貫入試験。文書の順
        /// </summary>
        [JsonPropertyName("penetrations")]
        public IReadOnlyList<BoringPenetration> Penetrations { get; init; } = default!;

        /// <summary>
        /// 孔内水位。文書の順
        /// </summary>
        [JsonPropertyName("water_levels")]
        public IReadOnlyList<BoringWaterLevel> WaterLevels { get; init; } = default!;
    }

    /// <summary>
    /// 経度・緯度（度）。度・分・秒から求める
    /// </summary>
    public sealed record BoringPosition
    {
        /// <summary>
        /// 緯度（度、北が正）
        /// </summary>
        [JsonPropertyName("latitude")]
        public double Latitude { get; init; }

        /// <summary>
        /// 経度（度、東が正）
        /// </summary>
        [JsonPropertyName("longitude")]
        public double Longitude { get; init; }
    }

    /// <summary>
    /// 測地系。tokyo は日本測地系（コード 00）、jgd2000・jgd2011・jgd2024 は世界測地系（コード 01〜03）
    /// </summary>
    public static class BoringDatum
    {
        /// <summary>tokyo</summary>
        public const string Tokyo = "tokyo";
        /// <summary>jgd2000</summary>
        public const string Jgd2000 = "jgd2000";
        /// <summary>jgd2011</summary>
        public const string Jgd2011 = "jgd2011";
        /// <summary>jgd2024</summary>
        public const string Jgd2024 = "jgd2024";
    }

    /// <summary>
    /// 標高と、その基準と成果（決定 0019）
    /// </summary>
    public sealed record BoringHeight
    {
        /// <summary>
        /// 標高（m）
        /// </summary>
        [JsonPropertyName("value")]
        public double Value { get; init; }

        /// <summary>
        /// 高さの基準。孔口標高は tokyo_bay（東京湾平均海面）とする
        /// </summary>
        [JsonPropertyName("datum")]
        public string Datum { get; init; } = default!;

        /// <summary>
        /// 成果。測地系が jgd2024 なら survey_2024、そうでなければ調査の日から仮定する
        /// </summary>
        [JsonPropertyName("realization")]
        public string Realization { get; init; } = default!;
    }

    /// <summary>
    /// 高さの基準（決定 0019）。tokyo_bay は東京湾平均海面（T.P.）、island は離島の独自の平均海面、ellipsoid は楕円体（GRS80）
    /// </summary>
    public static class HeightDatum
    {
        /// <summary>tokyo_bay</summary>
        public const string TokyoBay = "tokyo_bay";
        /// <summary>island</summary>
        public const string Island = "island";
        /// <summary>ellipsoid</summary>
        public const string Ellipsoid = "ellipsoid";
    }

    /// <summary>
    /// 標高の成果（決定 0019）。survey_2011 は測地成果2011（2025-03-31 まで）、survey_2024 は測地成果2024（2025-04-01 から）
    /// </summary>
    public static class HeightRealization
    {
        /// <summary>survey_2011</summary>
        public const string Survey2011 = "survey_2011";
        /// <summary>survey_2024</summary>
        public const string Survey2024 = "survey_2024";
    }

    /// <summary>
    /// 地層の区間。上端は 1 つ前の区間の下端（最初は 0）
    /// </summary>
    public sealed record BoringLayer
    {
        /// <summary>
        /// 下端の深さ（m）
        /// </summary>
        [JsonPropertyName("bottom")]
        public double Bottom { get; init; }

        /// <summary>
        /// 工学的地質区分名・現場土質名
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 記号
        /// </summary>
        [JsonPropertyName("symbol")]
        public string? Symbol { get; init; }
    }

    /// <summary>
    /// 色調の区間
    /// </summary>
    public sealed record BoringColor
    {
        /// <summary>
        /// 下端の深さ（m）
        /// </summary>
        [JsonPropertyName("bottom")]
        public double Bottom { get; init; }

        /// <summary>
        /// 色調の名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }
    }

    /// <summary>
    /// 観察記事
    /// </summary>
    public sealed record BoringObservation
    {
        /// <summary>
        /// 上端の深さ（m）
        /// </summary>
        [JsonPropertyName("top")]
        public double Top { get; init; }

        /// <summary>
        /// 下端の深さ（m）
        /// </summary>
        [JsonPropertyName("bottom")]
        public double Bottom { get; init; }

        /// <summary>
        /// 記事
        /// </summary>
        [JsonPropertyName("text")]
        public string? Text { get; init; }
    }

    /// <summary>
    /// 標準貫入試験
    /// </summary>
    public sealed record BoringPenetration
    {
        /// <summary>
        /// 開始の深さ（m）
        /// </summary>
        [JsonPropertyName("depth")]
        public double Depth { get; init; }

        /// <summary>
        /// 合計の打撃回数
        /// </summary>
        [JsonPropertyName("blows")]
        public ulong Blows { get; init; }

        /// <summary>
        /// 合計の貫入量（mm）
        /// </summary>
        [JsonPropertyName("penetration")]
        public double Penetration { get; init; }
    }

    /// <summary>
    /// 孔内水位
    /// </summary>
    public sealed record BoringWaterLevel
    {
        /// <summary>
        /// 測定の日（YYYY-MM-DD）
        /// </summary>
        [JsonPropertyName("date")]
        public string? Date { get; init; }

        /// <summary>
        /// 削孔状況のコード
        /// </summary>
        [JsonPropertyName("state")]
        public string? State { get; init; }

        /// <summary>
        /// 水位の深さ（m）。地表より高ければ負。水位がなければ書かない
        /// </summary>
        [JsonPropertyName("depth")]
        public double? Depth { get; init; }

        /// <summary>
        /// 水位種別・備考
        /// </summary>
        [JsonPropertyName("note")]
        public string? Note { get; init; }
    }

    /// <summary>
    /// 管理ファイルの要約
    /// </summary>
    public sealed record DeliveryManaged
    {
        /// <summary>
        /// 成果品の中の名前
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 文書型宣言の DTD の名前
        /// </summary>
        [JsonPropertyName("doctype")]
        public string? Doctype { get; init; }

        /// <summary>
        /// 根の要素の名前
        /// </summary>
        [JsonPropertyName("root")]
        public string Root { get; init; } = default!;

        /// <summary>
        /// 要素の記録の数
        /// </summary>
        [JsonPropertyName("records")]
        public ulong Records { get; init; }

        /// <summary>
        /// ファイルの名前の形の値の数
        /// </summary>
        [JsonPropertyName("links")]
        public ulong Links { get; init; }

        /// <summary>
        /// 成果品の中に見つからないファイルの名前。書いた順
        /// </summary>
        [JsonPropertyName("missing")]
        public IReadOnlyList<string> Missing { get; init; } = default!;
    }

    /// <summary>
    /// open で開いた CityGML・基盤地図情報（GML）・拡張 DM・GeoJSON・SIMA・GeoTIFF の文書（決定 0233）の地理の領域モデルの要約と、id で指した地物の中身を返す。土木・地理のモジュールに置く（決定 0253）。マイナーバージョン 52 から
    /// </summary>
    public sealed record GeoRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "geo";

        /// <summary>
        /// open で開いた CityGML・基盤地図情報（GML）・拡張 DM・GeoJSON・SIMA・GeoTIFF の文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 中身を返す地物の ID
        /// </summary>
        [JsonPropertyName("id")]
        public string? Id { get; init; }
    }

    /// <summary>
    /// 地理の領域モデルの要約
    /// </summary>
    public sealed record GeoResult
    {
        /// <summary>
        /// 平面の座標系の EPSG のコード。分からなければ書かない
        /// </summary>
        [JsonPropertyName("crs")]
        public ulong? Crs { get; init; }

        /// <summary>
        /// 高さの座標系の EPSG のコード。分からなければ書かない
        /// </summary>
        [JsonPropertyName("height")]
        public ulong? Height { get; init; }

        /// <summary>
        /// 地物の数
        /// </summary>
        [JsonPropertyName("features")]
        public ulong Features { get; init; }

        /// <summary>
        /// 地物の型ごとの数。型の名前の順
        /// </summary>
        [JsonPropertyName("kinds")]
        public IReadOnlyList<GeoKind> Kinds { get; init; } = default!;

        /// <summary>
        /// id で指した地物の中身
        /// </summary>
        [JsonPropertyName("feature")]
        public GeoFeature? Feature { get; init; }
    }

    /// <summary>
    /// 地物の型と数
    /// </summary>
    public sealed record GeoKind
    {
        /// <summary>
        /// 型。名前空間の接頭辞をつけた元の名前
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 地物の数
        /// </summary>
        [JsonPropertyName("count")]
        public ulong Count { get; init; }
    }

    /// <summary>
    /// 地物の中身
    /// </summary>
    public sealed record GeoFeature
    {
        /// <summary>
        /// ID
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 分類コード。元の値の文字のまま
        /// </summary>
        [JsonPropertyName("code")]
        public string? Code { get; init; }

        /// <summary>
        /// 名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// 親の地物の ID
        /// </summary>
        [JsonPropertyName("parent")]
        public string? Parent { get; init; }

        /// <summary>
        /// 子の地物の数
        /// </summary>
        [JsonPropertyName("children")]
        public ulong Children { get; init; }

        /// <summary>
        /// 属性。入力の順
        /// </summary>
        [JsonPropertyName("attributes")]
        public IReadOnlyList<GeoAttribute> Attributes { get; init; } = default!;

        /// <summary>
        /// 形。入力の順
        /// </summary>
        [JsonPropertyName("geometries")]
        public IReadOnlyList<GeoGeometry> Geometries { get; init; } = default!;
    }

    /// <summary>
    /// 属性
    /// </summary>
    public sealed record GeoAttribute
    {
        /// <summary>
        /// 名前。接頭辞をつけた元の名前
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 値の文字
        /// </summary>
        [JsonPropertyName("value")]
        public string Value { get; init; } = default!;

        /// <summary>
        /// 単位つきの量の単位
        /// </summary>
        [JsonPropertyName("unit")]
        public string? Unit { get; init; }

        /// <summary>
        /// コードの一覧（codeSpace）
        /// </summary>
        [JsonPropertyName("space")]
        public string? Space { get; init; }
    }

    /// <summary>
    /// 属性の値の型
    /// </summary>
    public static class GeoValueKind
    {
        /// <summary>text</summary>
        public const string Text = "text";
        /// <summary>integer</summary>
        public const string Integer = "integer";
        /// <summary>real</summary>
        public const string Real = "real";
        /// <summary>bool</summary>
        public const string Bool = "bool";
        /// <summary>date</summary>
        public const string Date = "date";
        /// <summary>code</summary>
        public const string Code = "code";
        /// <summary>measure</summary>
        public const string Measure = "measure";
    }

    /// <summary>
    /// 形の種類
    /// </summary>
    public static class GeoForm
    {
        /// <summary>point</summary>
        public const string Point = "point";
        /// <summary>line</summary>
        public const string Line = "line";
        /// <summary>area</summary>
        public const string Area = "area";
        /// <summary>solid</summary>
        public const string Solid = "solid";
    }

    /// <summary>
    /// 形の要約
    /// </summary>
    public sealed record GeoGeometry
    {
        /// <summary>
        /// LOD。2D の地物は書かない
        /// </summary>
        [JsonPropertyName("lod")]
        public uint? Lod { get; init; }

        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("form")]
        public string Form { get; init; } = default!;

        /// <summary>
        /// 点の数。立体と面の集まりは、面の輪の点の数の和
        /// </summary>
        [JsonPropertyName("points")]
        public ulong Points { get; init; }

        /// <summary>
        /// 立体と面の集まりの面の数
        /// </summary>
        [JsonPropertyName("faces")]
        public ulong? Faces { get; init; }
    }

    /// <summary>
    /// 原本の指定した土木座標だけを変更し file blob を返す。J-LandXML 1.8 の TIN・PVI・横断の点に対応する
    /// </summary>
    public sealed record CivilApplyRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "civil_apply";

        /// <summary>
        /// 元の入力の名前
        /// </summary>
        [JsonPropertyName("input")]
        public string Input { get; init; } = default!;

        /// <summary>
        /// 指定したときに照らす原本の文書ハッシュ
        /// </summary>
        [JsonPropertyName("hash")]
        public string? Hash { get; init; }

        /// <summary>
        /// 原本上の点の変更
        /// </summary>
        [JsonPropertyName("edits")]
        public IReadOnlyList<CivilCoordinateEdit> Edits { get; init; } = default!;
    }

    /// <summary>
    /// 開始タグの位置で点を指定する。種別ごとの座標の順・桁数に従う
    /// </summary>
    public sealed record CivilCoordinateEdit
    {
        /// <summary>
        /// 開始タグの原本での開始バイト位置
        /// </summary>
        [JsonPropertyName("start")]
        public ulong Start { get; init; }

        /// <summary>
        /// TIN は北・東・標高、PVI は累加距離・標高、横断は離れ・高さ
        /// </summary>
        [JsonPropertyName("coordinates")]
        public IReadOnlyList<double> Coordinates { get; init; } = default!;
    }

    /// <summary>
    /// 座標を変更したファイルの情報。入力は元のまま残す
    /// </summary>
    public sealed record CivilApplyResult
    {
        /// <summary>
        /// 元の入力名
        /// </summary>
        [JsonPropertyName("input")]
        public string Input { get; init; } = default!;

        /// <summary>
        /// 変更後のバイト列の文書ハッシュ
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 適用した変更の数
        /// </summary>
        [JsonPropertyName("applied")]
        public ulong Applied { get; init; }
    }

    /// <summary>
    /// open で開いた J-LandXML・IFC4.3・SIMA の文書の線形から、平面図・縦断図・横断図の図面モデルを作り（決定 0231）、用紙を 1 枚選んで新しい DXF の文書として開く（決定 0239）。尺度・文字の高さ・測点の間隔は、プロファイルを渡せば語彙 civil-drawing と text-height から読み、渡さなければ作図の慣習の値にする。縦断図は用紙の要素に焼き込む（決定 0238）。書いたファイルは blobs で返す。作った文書は scene と check に渡せる。図面のモジュールに置く。マイナーバージョン 51 から
    /// </summary>
    public sealed record CivilDrawingRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "civil_drawing";

        /// <summary>
        /// open で開いた J-LandXML・IFC4.3・SIMA の文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// doc の線形の ID。文書に線形が 1 つなら書かなくてよい
        /// </summary>
        [JsonPropertyName("id")]
        public string? Id { get; init; }

        /// <summary>
        /// 書く用紙の名前（結果の sheets の 1 つ）。書かなければ平面図
        /// </summary>
        [JsonPropertyName("sheet")]
        public string? Sheet { get; init; }

        /// <summary>
        /// 作る文書の名前
        /// </summary>
        [JsonPropertyName("to")]
        public string To { get; init; } = default!;

        /// <summary>
        /// プロファイルの入力の名前の列（zm_push で渡した profile.json）。extends で指す先も、すべて渡す
        /// </summary>
        [JsonPropertyName("profiles")]
        public IReadOnlyList<string>? Profiles { get; init; }

        /// <summary>
        /// 作図の値に使うプロファイル。profiles の中から選ぶ。profiles と一緒に書く
        /// </summary>
        [JsonPropertyName("profile")]
        public ProfileRef? Profile { get; init; }
    }

    /// <summary>
    /// 作った文書。書いたファイルは blobs の file で返す
    /// </summary>
    public sealed record CivilDrawingResult
    {
        /// <summary>
        /// 作った文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 書いた形式の名前。今は dxf
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 書いたファイルのハッシュ。apply の前提条件に使う
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 書いた要素の数
        /// </summary>
        [JsonPropertyName("elements")]
        public ulong Elements { get; init; }

        /// <summary>
        /// 図を作った線形の ID
        /// </summary>
        [JsonPropertyName("alignment")]
        public string Alignment { get; init; } = default!;

        /// <summary>
        /// 作った用紙の名前。図を描ける順（平面図・縦断図・横断図）
        /// </summary>
        [JsonPropertyName("sheets")]
        public IReadOnlyList<string> Sheets { get; init; } = default!;

        /// <summary>
        /// 書いた用紙の名前
        /// </summary>
        [JsonPropertyName("sheet")]
        public string Sheet { get; init; } = default!;

        /// <summary>
        /// 使った作図の値
        /// </summary>
        [JsonPropertyName("options")]
        public CivilDrawingOptions Options { get; init; } = default!;

        /// <summary>
        /// 作図の値を読んだプロファイルの、extends を解いた鎖。基から順。プロファイルを渡さなければ書かない
        /// </summary>
        [JsonPropertyName("profile")]
        public IReadOnlyList<ProfileIdentity>? Profile { get; init; }
    }

    /// <summary>
    /// 土木の図の作図の値
    /// </summary>
    public sealed record CivilDrawingOptions
    {
        /// <summary>
        /// 平面図の尺度の分母
        /// </summary>
        [JsonPropertyName("plan")]
        public double Plan { get; init; }

        /// <summary>
        /// 縦断図の横の尺度の分母
        /// </summary>
        [JsonPropertyName("horizontal")]
        public double Horizontal { get; init; }

        /// <summary>
        /// 縦断図の縦の尺度の分母
        /// </summary>
        [JsonPropertyName("vertical")]
        public double Vertical { get; init; }

        /// <summary>
        /// 横断図の尺度の分母
        /// </summary>
        [JsonPropertyName("cross_section")]
        public double CrossSection { get; init; }

        /// <summary>
        /// 文字の高さ（mm）
        /// </summary>
        [JsonPropertyName("text_height")]
        public double TextHeight { get; init; }

        /// <summary>
        /// 測点の間隔（メートル）
        /// </summary>
        [JsonPropertyName("station_pitch")]
        public double StationPitch { get; init; }
    }

    /// <summary>
    /// 開いた点群と、土木の文書の TIN の標高の差を求め、プロファイルの surface-elevation の規則の区分ごとに集計して、規格値と比べる（決定 0234）。点群のモジュールに置く（決定 0253）。マイナーバージョン 50 から
    /// </summary>
    public sealed record DeviationRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "deviation";

        /// <summary>
        /// open で開いた点群の文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 設計面の TIN
        /// </summary>
        [JsonPropertyName("surface")]
        public DeviationSurface Surface { get; init; } = default!;

        /// <summary>
        /// プロファイルの入力の名前の列（zm_push で渡した profile.json）。extends で指す先も、すべて渡す
        /// </summary>
        [JsonPropertyName("profiles")]
        public IReadOnlyList<string> Profiles { get; init; } = default!;

        /// <summary>
        /// 規格値に使うプロファイル。profiles の中から選ぶ
        /// </summary>
        [JsonPropertyName("profile")]
        public ProfileRef Profile { get; init; } = default!;

        /// <summary>
        /// 工種の名前。規則の work と比べ、同じものだけを使う
        /// </summary>
        [JsonPropertyName("work")]
        public string Work { get; init; } = default!;

        /// <summary>
        /// 返す最初の評価した点の位置。前の応答の next_offset を渡す。書かなければ 0
        /// </summary>
        [JsonPropertyName("offset")]
        public ulong? Offset { get; init; }

        /// <summary>
        /// 返す評価した点の数の上限。書かなければ点を返さない
        /// </summary>
        [JsonPropertyName("limit")]
        public uint? Limit { get; init; }

        /// <summary>
        /// 差の色の段で点を塗った 3D のシーンも返す。点の選び方は点群の scene3d と同じ。89 から
        /// </summary>
        [JsonPropertyName("scene3d")]
        public DeviationScene3d? Scene3d { get; init; }

        /// <summary>
        /// 評価した点の返し方。省略または json は従来どおり differences に返す。arrow または tsv を指定すると differences は空にし、blobs に評価した点の表の blob を登録して blob に番号を返す。マイナーバージョン 118 から
        /// </summary>
        [JsonPropertyName("format")]
        public string? Format { get; init; }
    }

    /// <summary>
    /// 設計面の TIN を持つ文書と、TIN の ID
    /// </summary>
    public sealed record DeviationSurface
    {
        /// <summary>
        /// open で開いた土木の文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// TIN の ID。civil の surfaces の id
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;
    }

    /// <summary>
    /// 標高の差の、規則の区分ごとの集計と指摘。合格・適合とは言わない
    /// </summary>
    public sealed record DeviationResult
    {
        /// <summary>
        /// 使ったプロファイルの鎖。extends の基から順
        /// </summary>
        [JsonPropertyName("chain")]
        public IReadOnlyList<ProfileIdentity> Chain { get; init; } = default!;

        /// <summary>
        /// 点群の点の数
        /// </summary>
        [JsonPropertyName("points")]
        public ulong Points { get; init; }

        /// <summary>
        /// TIN の外なので評価しなかった点の数
        /// </summary>
        [JsonPropertyName("outside")]
        public ulong Outside { get; init; }

        /// <summary>
        /// どの規則の勾配にも入らない三角形の上なので評価しなかった点の数
        /// </summary>
        [JsonPropertyName("unmatched")]
        public ulong Unmatched { get; init; }

        /// <summary>
        /// 区分の境の近く（規則の exclude の内）なので除いた点の数
        /// </summary>
        [JsonPropertyName("excluded")]
        public ulong Excluded { get; init; }

        /// <summary>
        /// 規則ごとの集計。プロファイルの順。使えない規則は持たず、profile.rule.unsupported の診断で返す
        /// </summary>
        [JsonPropertyName("rules")]
        public IReadOnlyList<DeviationRule> Rules { get; init; } = default!;

        /// <summary>
        /// 指摘。規則の順。規格値を外れれば profile.surface-elevation.invalid、確認できなければ profile.surface-elevation.unsupported
        /// </summary>
        [JsonPropertyName("findings")]
        public IReadOnlyList<CheckFinding> Findings { get; init; } = default!;

        /// <summary>
        /// 評価した点の数
        /// </summary>
        [JsonPropertyName("evaluated")]
        public ulong Evaluated { get; init; }

        /// <summary>
        /// 評価した点。点群の順に、offset から limit 個まで
        /// </summary>
        [JsonPropertyName("differences")]
        public IReadOnlyList<DeviationPoint> Differences { get; init; } = default!;

        /// <summary>
        /// 続きの最初の評価した点の位置。続きがなければ持たない
        /// </summary>
        [JsonPropertyName("next_offset")]
        public ulong? NextOffset { get; init; }

        /// <summary>
        /// 要求に scene3d を書いたときの 3D のシーン。点の色は bands の段の色で、元の色は持たない。強度と分類は元の値。89 から
        /// </summary>
        [JsonPropertyName("scene3d")]
        public Scene3dResult? Scene3d { get; init; }

        /// <summary>
        /// 要求に scene3d を書いたときの色の段。規則の順に、その規則で起こりうる段を、差の小さい順に並べ、最後に評価しなかった点の段を置く。89 から
        /// </summary>
        [JsonPropertyName("bands")]
        public IReadOnlyList<DeviationBand>? Bands { get; init; }

        /// <summary>
        /// format に arrow または tsv を指定したときの評価した点の表の blob 番号。json または省略時は持たない。マイナーバージョン 118 から
        /// </summary>
        [JsonPropertyName("blob")]
        public uint? Blob { get; init; }
    }

    /// <summary>
    /// 差の色分けの 3D のシーンの点の選び方。意味は点群の scene3d の box・tolerance・limit と同じ
    /// </summary>
    public sealed record DeviationScene3d
    {
        /// <summary>
        /// 点群の元の座標系の東・北・高さのメートルの箱
        /// </summary>
        [JsonPropertyName("box")]
        public Scene3dBox? Box { get; init; }

        /// <summary>
        /// 点の間隔（メートル）の正の有限値。これより細かい段の節を選ばない
        /// </summary>
        [JsonPropertyName("tolerance")]
        public double? Tolerance { get; init; }

        /// <summary>
        /// 返す点の数の上限。省略時は選んだすべての点
        /// </summary>
        [JsonPropertyName("limit")]
        public ulong? Limit { get; init; }
    }

    /// <summary>
    /// 差の色の段。差は mm で、規則の each（個々の計測値の規格値）から決める。下限より小さい差は below、上限より大きい差は above で、規格値ちょうどは内側に入れる。内側は 0 から規格値の半分までと、半分から規格値までに分け、境の値は 0 に近い段に入れる。0 は high_inner。規格値のない側は inner の 1 段だけにする
    /// </summary>
    public sealed record DeviationBand
    {
        /// <summary>
        /// 規則の id。評価しなかった点の段は持たない
        /// </summary>
        [JsonPropertyName("rule")]
        public string? Rule { get; init; }

        /// <summary>
        /// 段の名前
        /// </summary>
        [JsonPropertyName("band")]
        public string Band { get; init; } = default!;

        /// <summary>
        /// 段の下の端の差（mm）。下に端がなければ持たない
        /// </summary>
        [JsonPropertyName("lower")]
        public double? Lower { get; init; }

        /// <summary>
        /// 段の上の端の差（mm）。上に端がなければ持たない
        /// </summary>
        [JsonPropertyName("upper")]
        public double? Upper { get; init; }

        /// <summary>
        /// シーンの点の色。16 ビットの赤・緑・青・不透明度
        /// </summary>
        [JsonPropertyName("color")]
        public IReadOnlyList<uint> Color { get; init; } = default!;
    }

    /// <summary>
    /// 差の色の段。not_evaluated は TIN の外・どの規則の勾配にも入らない・区分の境の近くで除いた点
    /// </summary>
    public static class DeviationBandKind
    {
        /// <summary>below</summary>
        public const string Below = "below";
        /// <summary>low_outer</summary>
        public const string LowOuter = "low_outer";
        /// <summary>low_inner</summary>
        public const string LowInner = "low_inner";
        /// <summary>high_inner</summary>
        public const string HighInner = "high_inner";
        /// <summary>high_outer</summary>
        public const string HighOuter = "high_outer";
        /// <summary>above</summary>
        public const string Above = "above";
        /// <summary>not_evaluated</summary>
        public const string NotEvaluated = "not_evaluated";
    }

    /// <summary>
    /// 規則の区分ごとの集計。差はメートル
    /// </summary>
    public sealed record DeviationRule
    {
        /// <summary>
        /// 規則の id
        /// </summary>
        [JsonPropertyName("rule")]
        public string Rule { get; init; } = default!;

        /// <summary>
        /// 区分の名前
        /// </summary>
        [JsonPropertyName("part")]
        public string Part { get; init; } = default!;

        /// <summary>
        /// 評価した点の数
        /// </summary>
        [JsonPropertyName("points")]
        public ulong Points { get; init; }

        /// <summary>
        /// 区分の三角形の、平面に投影した面積（m²）
        /// </summary>
        [JsonPropertyName("area")]
        public double Area { get; init; }

        /// <summary>
        /// 計測の密度（点／m²）。面積がなければ書かない
        /// </summary>
        [JsonPropertyName("density")]
        public double? Density { get; init; }

        /// <summary>
        /// 差の平均。点がなければ書かない
        /// </summary>
        [JsonPropertyName("mean")]
        public double? Mean { get; init; }

        /// <summary>
        /// 差の最小。点がなければ書かない
        /// </summary>
        [JsonPropertyName("min")]
        public double? Min { get; init; }

        /// <summary>
        /// 差の最大。点がなければ書かない
        /// </summary>
        [JsonPropertyName("max")]
        public double? Max { get; init; }

        /// <summary>
        /// 指摘の数（確認できなかったものを除く）
        /// </summary>
        [JsonPropertyName("findings")]
        public ulong Findings { get; init; }

        /// <summary>
        /// 確認できなかった数
        /// </summary>
        [JsonPropertyName("unsupported")]
        public ulong Unsupported { get; init; }
    }

    /// <summary>
    /// 評価した点
    /// </summary>
    public sealed record DeviationPoint
    {
        /// <summary>
        /// 点群の中の番号
        /// </summary>
        [JsonPropertyName("index")]
        public ulong Index { get; init; }

        /// <summary>
        /// 北・東・標高（メートル）
        /// </summary>
        [JsonPropertyName("position")]
        public IReadOnlyList<double> Position { get; init; } = default!;

        /// <summary>
        /// 点の標高から設計面の標高を引いた差（メートル）
        /// </summary>
        [JsonPropertyName("difference")]
        public double Difference { get; init; }

        /// <summary>
        /// 評価した規則の id
        /// </summary>
        [JsonPropertyName("rule")]
        public string Rule { get; init; } = default!;
    }

    /// <summary>
    /// 同一セッションで開いた 2 つの図面（before・after）を L2 図面モデルで比較し、要素の追加・削除・幾何変更・文字変更・スタイル変更・無変更を決定順に返す。安定キーによる一致（id）と許容差付きの推測照合（inferred）を明示して区別し、比較不能な単位違い・軸違い・未対応要素・曖昧な候補・許容差超過は診断で報告する。マイナーバージョン 120 から
    /// </summary>
    public sealed record DrawingDiffRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "drawing_diff";

        /// <summary>
        /// 比較元の開いた図面の文書名。open で作ったもの
        /// </summary>
        [JsonPropertyName("before")]
        public string Before { get; init; } = default!;

        /// <summary>
        /// 比較先の開いた図面の文書名。open で作ったもの
        /// </summary>
        [JsonPropertyName("after")]
        public string After { get; init; } = default!;

        /// <summary>
        /// 比較元の文書に期待する元のバイト列のハッシュ。異なれば失敗する
        /// </summary>
        [JsonPropertyName("before_hash")]
        public string? BeforeHash { get; init; }

        /// <summary>
        /// 比較先の文書に期待する元のバイト列のハッシュ。異なれば失敗する
        /// </summary>
        [JsonPropertyName("after_hash")]
        public string? AfterHash { get; init; }

        /// <summary>
        /// 比較元で比較する空間・用紙・記号定義の公開 ID。after_place とともに省略すると、すべての実寸の空間と用紙を同じ公開 ID ごとに比較する（記号定義は含めない）
        /// </summary>
        [JsonPropertyName("before_place")]
        public string? BeforePlace { get; init; }

        /// <summary>
        /// 比較先で比較する空間・用紙・記号定義の公開 ID。before_place と異なる ID（例: DXF の space/0 と SXF の sheet/0）を対比できる
        /// </summary>
        [JsonPropertyName("after_place")]
        public string? AfterPlace { get; init; }

        /// <summary>
        /// 要素の対応付けの方針。省略時は auto（安定キー一致の後に未対応要素を許容差付き幾何照合で対応付ける）
        /// </summary>
        [JsonPropertyName("matching")]
        public string? Matching { get; init; }

        /// <summary>
        /// 座標・長さ・半径・高さなどの一致判定に使う許容差（0 以上の有限値。空間の単位、用紙は mm）。この値を超える差があると geometry_changed とする。既定は 0.001
        /// </summary>
        [JsonPropertyName("geometry_tolerance")]
        public double? GeometryTolerance { get; init; }

        /// <summary>
        /// 回転角・円弧角・斜体角などの角度の一致判定に使う許容差（0 以上の有限値、度）。既定は 0.001
        /// </summary>
        [JsonPropertyName("angle_tolerance")]
        public double? AngleTolerance { get; init; }

        /// <summary>
        /// キーのない要素や異形式間で移動・変更された要素を幾何照合で対応付ける最大の距離（geometry_tolerance 以上の有限値。空間の単位、用紙は mm）。既定は geometry_tolerance と同じ値
        /// </summary>
        [JsonPropertyName("match_tolerance")]
        public double? MatchTolerance { get; init; }

        /// <summary>
        /// 返す変更種別の一覧。指定した種別のいずれかを含む項目だけを返す。重複は許さず、空なら項目を返さない。省略時は unchanged 以外の変更がある項目をすべて返す
        /// </summary>
        [JsonPropertyName("changes")]
        public IReadOnlyList<string>? Changes { get; init; }

        /// <summary>
        /// changes を省略したときに無変更（unchanged）の項目も返すか。既定は false。changes と同時には指定できない
        /// </summary>
        [JsonPropertyName("include_unchanged")]
        public bool? IncludeUnchanged { get; init; }

        /// <summary>
        /// 続きの位置を示すカーソル。前の応答の next_cursor を渡す。省略時は先頭から返す
        /// </summary>
        [JsonPropertyName("cursor")]
        public string? Cursor { get; init; }

        /// <summary>
        /// 返す差分項目の数の上限。省略時は 1000
        /// </summary>
        [JsonPropertyName("limit")]
        public uint? Limit { get; init; }
    }

    /// <summary>
    /// 図面の 2 版の要素の対応付けの方針。auto は安定キーによる一致を優先し残りを幾何照合で対応付ける。id_only は安定キーによる一致だけを行い、geometric_only はキーを使わず幾何照合だけで対応付ける
    /// </summary>
    public static class DiffMatching
    {
        /// <summary>auto</summary>
        public const string Auto = "auto";
        /// <summary>id_only</summary>
        public const string IdOnly = "id_only";
        /// <summary>geometric_only</summary>
        public const string GeometricOnly = "geometric_only";
    }

    /// <summary>
    /// 図面差分の変更種別。style_changed はレイヤ・色・線種・線幅・透過性・文字スタイル・ハッチングの塗りなどの変更を含む
    /// </summary>
    public static class DiffChange
    {
        /// <summary>added</summary>
        public const string Added = "added";
        /// <summary>removed</summary>
        public const string Removed = "removed";
        /// <summary>geometry_changed</summary>
        public const string GeometryChanged = "geometry_changed";
        /// <summary>text_changed</summary>
        public const string TextChanged = "text_changed";
        /// <summary>style_changed</summary>
        public const string StyleChanged = "style_changed";
        /// <summary>unchanged</summary>
        public const string Unchanged = "unchanged";
    }

    /// <summary>
    /// 図面差分項目の区分
    /// </summary>
    public static class DiffStatus
    {
        /// <summary>added</summary>
        public const string Added = "added";
        /// <summary>removed</summary>
        public const string Removed = "removed";
        /// <summary>modified</summary>
        public const string Modified = "modified";
        /// <summary>unchanged</summary>
        public const string Unchanged = "unchanged";
    }

    /// <summary>
    /// 2 要素の対応付けの根拠。id はハンドルや SXF インスタンス番号などの一意な安定キーによる確定一致、inferred は許容差付きの幾何・文字・レイヤ照合による推測一致を表す
    /// </summary>
    public static class DiffMatchKind
    {
        /// <summary>id</summary>
        public const string Id = "id";
        /// <summary>inferred</summary>
        public const string Inferred = "inferred";
    }

    /// <summary>
    /// 比較した空間または用紙の組
    /// </summary>
    public sealed record DiffPlace
    {
        /// <summary>
        /// 比較元の空間・用紙・記号定義の公開 ID。比較先だけに存在する場合は持たない
        /// </summary>
        [JsonPropertyName("before_place")]
        public string? BeforePlace { get; init; }

        /// <summary>
        /// 比較先の空間・用紙・記号定義の公開 ID。比較元だけに存在する場合は持たない
        /// </summary>
        [JsonPropertyName("after_place")]
        public string? AfterPlace { get; init; }

        /// <summary>
        /// 比較に用いた長さの単位。用紙は millimeter、単位不明は unknown を保つ
        /// </summary>
        [JsonPropertyName("unit")]
        public string Unit { get; init; } = default!;
    }

    /// <summary>
    /// 図面差分全体の集計。changes の絞り込みやページ送りによらず全件の件数を返す
    /// </summary>
    public sealed record DiffSummary
    {
        /// <summary>
        /// 比較元の対象要素の総数
        /// </summary>
        [JsonPropertyName("before_elements")]
        public ulong BeforeElements { get; init; }

        /// <summary>
        /// 比較先の対象要素の総数
        /// </summary>
        [JsonPropertyName("after_elements")]
        public ulong AfterElements { get; init; }

        /// <summary>
        /// 追加された要素の数
        /// </summary>
        [JsonPropertyName("added")]
        public ulong Added { get; init; }

        /// <summary>
        /// 削除された要素の数
        /// </summary>
        [JsonPropertyName("removed")]
        public ulong Removed { get; init; }

        /// <summary>
        /// 変更された対応組の数
        /// </summary>
        [JsonPropertyName("modified")]
        public ulong Modified { get; init; }

        /// <summary>
        /// 無変更の対応組の数
        /// </summary>
        [JsonPropertyName("unchanged")]
        public ulong Unchanged { get; init; }

        /// <summary>
        /// 幾何変更を含む対応組の数
        /// </summary>
        [JsonPropertyName("geometry_changed")]
        public ulong GeometryChanged { get; init; }

        /// <summary>
        /// 文字変更を含む対応組の数
        /// </summary>
        [JsonPropertyName("text_changed")]
        public ulong TextChanged { get; init; }

        /// <summary>
        /// スタイルまたはレイヤ変更を含む対応組の数
        /// </summary>
        [JsonPropertyName("style_changed")]
        public ulong StyleChanged { get; init; }

        /// <summary>
        /// 安定キーで確定一致した対応組の数
        /// </summary>
        [JsonPropertyName("matched_by_id")]
        public ulong MatchedById { get; init; }

        /// <summary>
        /// 幾何・文字・レイヤ照合で推測対応付けた組の数
        /// </summary>
        [JsonPropertyName("matched_inferred")]
        public ulong MatchedInferred { get; init; }
    }

    /// <summary>
    /// 図面差分の片側の要素の識別・ハッシュ・出所・範囲
    /// </summary>
    public sealed record DiffElement
    {
        /// <summary>
        /// 要素の公開 ID（entities と同じ規則）
        /// </summary>
        [JsonPropertyName("id")]
        public string Id { get; init; } = default!;

        /// <summary>
        /// 要素が属する空間・用紙・記号定義の公開 ID
        /// </summary>
        [JsonPropertyName("place")]
        public string Place { get; init; } = default!;

        /// <summary>
        /// 形の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// レイヤの元の名前。翻訳しない。図面モデルにレイヤがなければ持たない
        /// </summary>
        [JsonPropertyName("layer")]
        public string? Layer { get; init; }

        /// <summary>
        /// 要素のレイヤ・スタイル・形のハッシュ（v2: と 32 桁の 16 進）
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 元の形式のレコード・バイト範囲・キー
        /// </summary>
        [JsonPropertyName("source")]
        public Source Source { get; init; } = default!;

        /// <summary>
        /// 形の定義から求めた範囲。囲む点がなければ持たない
        /// </summary>
        [JsonPropertyName("bbox")]
        public Extent? Bbox { get; init; }
    }

    /// <summary>
    /// 図面差分の 1 項目。追加は after だけ、削除は before だけ、変更・無変更は before・after・match_kind の両方を持つ
    /// </summary>
    public sealed record DiffItem
    {
        /// <summary>
        /// 差分の区分
        /// </summary>
        [JsonPropertyName("status")]
        public string Status { get; init; } = default!;

        /// <summary>
        /// この項目に該当する変更種別の一覧。複合変更では geometry_changed・text_changed・style_changed の順で複数入る
        /// </summary>
        [JsonPropertyName("changes")]
        public IReadOnlyList<string> Changes { get; init; } = default!;

        /// <summary>
        /// 対応付けの根拠。対応付いた項目（modified・unchanged）だけが持ち、added・removed は持たない
        /// </summary>
        [JsonPropertyName("match_kind")]
        public string? MatchKind { get; init; }

        /// <summary>
        /// 比較元の要素。added では持たない
        /// </summary>
        [JsonPropertyName("before")]
        public DiffElement? Before { get; init; }

        /// <summary>
        /// 比較先の要素。removed では持たない
        /// </summary>
        [JsonPropertyName("after")]
        public DiffElement? After { get; init; }

        /// <summary>
        /// 対応付いた 2 要素の幾何のずれの大きさ（空間の単位、用紙は mm）。対応付いた要素で計算できるときに返す
        /// </summary>
        [JsonPropertyName("displacement")]
        public double? Displacement { get; init; }
    }

    /// <summary>
    /// 図面の 2 版の要素差分の結果
    /// </summary>
    public sealed record DrawingDiffResult
    {
        /// <summary>
        /// 比較元の文書のハッシュ
        /// </summary>
        [JsonPropertyName("before_hash")]
        public string BeforeHash { get; init; } = default!;

        /// <summary>
        /// 比較先の文書のハッシュ
        /// </summary>
        [JsonPropertyName("after_hash")]
        public string AfterHash { get; init; } = default!;

        /// <summary>
        /// 適用した対応付けの方針
        /// </summary>
        [JsonPropertyName("matching")]
        public string Matching { get; init; } = default!;

        /// <summary>
        /// 適用した幾何の一致許容差
        /// </summary>
        [JsonPropertyName("geometry_tolerance")]
        public double GeometryTolerance { get; init; }

        /// <summary>
        /// 適用した角度の一致許容差（度）
        /// </summary>
        [JsonPropertyName("angle_tolerance")]
        public double AngleTolerance { get; init; }

        /// <summary>
        /// 適用した幾何照合の最大距離
        /// </summary>
        [JsonPropertyName("match_tolerance")]
        public double MatchTolerance { get; init; }

        /// <summary>
        /// 比較した空間または用紙の組。比較した順
        /// </summary>
        [JsonPropertyName("places")]
        public IReadOnlyList<DiffPlace> Places { get; init; } = default!;

        /// <summary>
        /// 全体の集計
        /// </summary>
        [JsonPropertyName("summary")]
        public DiffSummary Summary { get; init; } = default!;

        /// <summary>
        /// cursor から limit 個までの差分項目。空間・用紙の順、各空間内では比較元の入力順に続き追加要素の入力順
        /// </summary>
        [JsonPropertyName("items")]
        public IReadOnlyList<DiffItem> Items { get; init; } = default!;

        /// <summary>
        /// 絞り込み後の差分項目の総数
        /// </summary>
        [JsonPropertyName("total")]
        public ulong Total { get; init; }

        /// <summary>
        /// 続きのページを取得するカーソル。続きがなければ持たない
        /// </summary>
        [JsonPropertyName("next_cursor")]
        public string? NextCursor { get; init; }
    }

    /// <summary>
    /// describe に使うカタログのファイル。catalog/&lt;言語&gt;.toml から生成し、zm_push で渡す（決定 0009）
    /// </summary>
    public sealed record Catalog
    {
        /// <summary>
        /// カタログの形のメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 言語（ja・en）
        /// </summary>
        [JsonPropertyName("lang")]
        public string Lang { get; init; } = default!;

        /// <summary>
        /// パッケージのバージョン。コアと同じバージョンで出す
        /// </summary>
        [JsonPropertyName("package")]
        public string Package { get; init; } = default!;

        /// <summary>
        /// 数の書き方
        /// </summary>
        [JsonPropertyName("number")]
        public NumberFormat Number { get; init; } = default!;

        /// <summary>
        /// code ごとの文のひな形。{名前} に値が、{count} にまとめた件数が入る
        /// </summary>
        [JsonPropertyName("codes")]
        public IReadOnlyDictionary<string, string> Codes { get; init; } = default!;
    }

    /// <summary>
    /// 文に差し込む数の書き方。OS のロケールは使わない（決定 0009）
    /// </summary>
    public sealed record NumberFormat
    {
        /// <summary>
        /// 整数部を 3 桁ごとに区切る文字。空なら区切らない
        /// </summary>
        [JsonPropertyName("group_separator")]
        public string GroupSeparator { get; init; } = default!;

        /// <summary>
        /// 小数点の文字
        /// </summary>
        [JsonPropertyName("decimal_separator")]
        public string DecimalSeparator { get; init; } = default!;
    }

    /// <summary>
    /// 開いた DXF・DWG・JWW・SXF・IFC の L1 ファイルモデルのレコード一覧をページで返す（決定 0008・0012）。未知レコードも含めて元の順で返し、出所のセクション・種類・キーで絞り込める。マイナーバージョン 126 から
    /// </summary>
    public sealed record L1RecordsRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "l1_records";

        /// <summary>
        /// 文書の名前。open または create で開いた DXF・DWG・JWW・SXF・IFC の文書
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 絞り込んだ後の、返す最初の位置。前の応答の next_offset を渡す。書かなければ 0
        /// </summary>
        [JsonPropertyName("offset")]
        public ulong? Offset { get; init; }

        /// <summary>
        /// 返すレコードの数の上限。書かなければ 1000
        /// </summary>
        [JsonPropertyName("limit")]
        public uint? Limit { get; init; }

        /// <summary>
        /// 絞り込むセクション・コンテナーの名前（DXF の ENTITIES・OBJECTS、DWG の ENTITIES・TABLES、JWW の header・entities・block/N、SXF・IFC の HEADER・DATA など）。ASCII の大文字と小文字を区別しない
        /// </summary>
        [JsonPropertyName("section")]
        public string? Section { get; init; }

        /// <summary>
        /// 絞り込むレコードの種類の名前（LINE・XRECORD・CDataSen・line_feature・IFCWALL など）。一覧内は OR、ASCII の大文字と小文字を区別しない。空の一覧なら結果は空
        /// </summary>
        [JsonPropertyName("kinds")]
        public IReadOnlyList<string>? Kinds { get; init; }

        /// <summary>
        /// 絞り込む AutoCAD のハンドル。接頭辞なし、1〜16 桁の 16 進の文字列。大文字と小文字を区別せず数値で比べる。instance とは同時に指定できない
        /// </summary>
        [JsonPropertyName("handle")]
        public string? Handle { get; init; }

        /// <summary>
        /// 絞り込む STEP・SXF・IFC のインスタンスの番号（#n の n）。1〜20 桁の符号なし 64 bit 整数の 10 進文字列。handle とは同時に指定できない
        /// </summary>
        [JsonPropertyName("instance")]
        public string? Instance { get; init; }
    }

    /// <summary>
    /// L1 ファイルモデルのレコード一覧。offset から limit 個まで
    /// </summary>
    public sealed record L1RecordsResult
    {
        /// <summary>
        /// 文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 形式の名前（dxf・dwg・jww・sxf・ifc）
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 現在の文書のハッシュ。l1_apply の前提条件に使う
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// レコードの要約。文書の元の順
        /// </summary>
        [JsonPropertyName("items")]
        public IReadOnlyList<L1RecordSummary> Items { get; init; } = default!;

        /// <summary>
        /// 絞り込んだ後のレコードの総数
        /// </summary>
        [JsonPropertyName("total")]
        public ulong Total { get; init; }

        /// <summary>
        /// 続きの最初の位置。続きがなければ持たない
        /// </summary>
        [JsonPropertyName("next_offset")]
        public ulong? NextOffset { get; init; }
    }

    /// <summary>
    /// L1 ファイルモデルの 1 つのレコードの要約
    /// </summary>
    public sealed record L1RecordSummary
    {
        /// <summary>
        /// L1 のレコード番号（0 から数える）
        /// </summary>
        [JsonPropertyName("record")]
        public ulong Record { get; init; }

        /// <summary>
        /// 形式が決めるレコードの種類（LINE・XRECORD・CDataSen・line_feature・IFCWALL など）
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = default!;

        /// <summary>
        /// 属するセクションまたはコンテナー。なければ持たない
        /// </summary>
        [JsonPropertyName("section")]
        public string? Section { get; init; }

        /// <summary>
        /// 形式固有の識別キー（ハンドル・インスタンス番号・名前・親ブロック・型番号など）。なければ持たない
        /// </summary>
        [JsonPropertyName("key")]
        public L1RecordKey? Key { get; init; }

        /// <summary>
        /// 元のバイト範囲（start から end の手前まで）。R2004 以降の DWG は展開した AcDb:AcDbObjects セクション内の位置
        /// </summary>
        [JsonPropertyName("bytes")]
        public ByteRange? Bytes { get; init; }

        /// <summary>
        /// レコードの原本バイト長（バイト）
        /// </summary>
        [JsonPropertyName("size")]
        public ulong Size { get; init; }

        /// <summary>
        /// レコードの原本バイト列のハッシュ（l1: と 32 桁の 16 進）。l1_apply の前提条件に使う
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;
    }

    /// <summary>
    /// L1 レコードの形式固有キー
    /// </summary>
    public sealed record L1RecordKey
    {
        /// <summary>
        /// AutoCAD のハンドル。接頭辞なしの大文字の 16 進
        /// </summary>
        [JsonPropertyName("handle")]
        public string? Handle { get; init; }

        /// <summary>
        /// STEP・SXF・IFC のインスタンス番号（#n の n）。10 進文字列
        /// </summary>
        [JsonPropertyName("instance")]
        public string? Instance { get; init; }

        /// <summary>
        /// セクション・表・ブロック・画像などの名前
        /// </summary>
        [JsonPropertyName("name")]
        public string? Name { get; init; }

        /// <summary>
        /// JWW でブロック定義の中に属するときの親ブロック定義のレコード番号
        /// </summary>
        [JsonPropertyName("block")]
        public ulong? Block { get; init; }

        /// <summary>
        /// DWG のオブジェクト型番号（BS）
        /// </summary>
        [JsonPropertyName("type_code")]
        public uint? TypeCode { get; init; }
    }

    /// <summary>
    /// 開いた DXF・DWG・JWW・SXF・IFC の指定した L1 レコードの生フィールド一覧と原本バイト列（文字コード変換なし）を返す（決定 0008・0012）。マイナーバージョン 126 から
    /// </summary>
    public sealed record L1RecordRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "l1_record";

        /// <summary>
        /// 文書の名前。open または create で開いた DXF・DWG・JWW・SXF・IFC の文書
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// L1 のレコード番号（0 から数える）
        /// </summary>
        [JsonPropertyName("record")]
        public ulong Record { get; init; }
    }

    /// <summary>
    /// L1 レコードの生フィールドと原本バイト列
    /// </summary>
    public sealed record L1RecordResult
    {
        /// <summary>
        /// 文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 形式の名前（dxf・dwg・jww・sxf・ifc）
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 現在の文書のハッシュ
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// レコードの要約（番号・種類・キー・範囲・サイズ・レコードハッシュ）
        /// </summary>
        [JsonPropertyName("summary")]
        public L1RecordSummary Summary { get; init; } = default!;

        /// <summary>
        /// 文字コード変換を行わない原本バイト列。1 バイトを小文字の 16 進 2 桁にした文字列
        /// </summary>
        [JsonPropertyName("raw_bytes")]
        public string RawBytes { get; init; } = default!;

        /// <summary>
        /// 形式固有の生フィールド一覧
        /// </summary>
        [JsonPropertyName("data")]
        public JsonAny Data { get; init; }
    }

    /// <summary>
    /// 形式ごとの L1 レコードの生フィールド表現
    /// </summary>
    public static class L1RecordData
    {
        /// <summary>タグのフィールドの名前</summary>
        public const string Tag = "kind";

        /// <summary>タグの値と、その形の型</summary>
        public static readonly IReadOnlyDictionary<string, global::System.Type> Variants = new Dictionary<string, global::System.Type>
        {
            ["dxf"] = typeof(L1DxfRecord),
            ["dwg"] = typeof(L1DwgRecord),
            ["jww"] = typeof(L1JwwRecord),
            ["step"] = typeof(L1StepRecord),
        };
    }

    /// <summary>
    /// DXF レコードのグループコードと生値の一覧
    /// </summary>
    public sealed record L1DxfRecord
    {
        /// <summary>
        /// データ表現の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "dxf";

        /// <summary>
        /// バイナリ DXF か
        /// </summary>
        [JsonPropertyName("binary")]
        public bool Binary { get; init; }

        /// <summary>
        /// レコード内のタグ。元の順
        /// </summary>
        [JsonPropertyName("tags")]
        public IReadOnlyList<L1DxfTag> Tags { get; init; } = default!;
    }

    /// <summary>
    /// DXF・DWG のグループコードと生の値
    /// </summary>
    public sealed record L1DxfTag
    {
        /// <summary>
        /// グループコード
        /// </summary>
        [JsonPropertyName("code")]
        public int Code { get; init; }

        /// <summary>
        /// 値の生バイト列（改行を含まない）。1 バイトを小文字の 16 進 2 桁にした文字列
        /// </summary>
        [JsonPropertyName("value_hex")]
        public string ValueHex { get; init; } = default!;

        /// <summary>
        /// 値の生バイト列が妥当な UTF-8 のときだけ添える文字列。UTF-8 でないバイト列では持たない
        /// </summary>
        [JsonPropertyName("value_text")]
        public string? ValueText { get; init; }

        /// <summary>
        /// ASCII DXF における元のバイト範囲（グループコードの行頭から値の改行末尾まで）。バイナリ DXF と DWG では持たない
        /// </summary>
        [JsonPropertyName("bytes")]
        public ByteRange? Bytes { get; init; }
    }

    /// <summary>
    /// DWG オブジェクトレコードの生データと復号フィールド
    /// </summary>
    public sealed record L1DwgRecord
    {
        /// <summary>
        /// データ表現の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "dwg";

        /// <summary>
        /// DWG のバージョン文字列（AC1015・AC1018・AC1021・AC1024・AC1027・AC1032 など）
        /// </summary>
        [JsonPropertyName("version")]
        public string Version { get; init; } = default!;

        /// <summary>
        /// ヘッダーの $DWGCODEPAGE の数値
        /// </summary>
        [JsonPropertyName("code_page")]
        public uint CodePage { get; init; }

        /// <summary>
        /// オブジェクトのハンドル（大文字の 16 進）
        /// </summary>
        [JsonPropertyName("handle")]
        public string Handle { get; init; } = default!;

        /// <summary>
        /// オブジェクトの型番号（BS）
        /// </summary>
        [JsonPropertyName("type_code")]
        public uint TypeCode { get; init; }

        /// <summary>
        /// R2010 以降のハンドルストリーム開始ビット位置。R2007 以前では持たない
        /// </summary>
        [JsonPropertyName("handles_bit_offset")]
        public ulong? HandlesBitOffset { get; init; }

        /// <summary>
        /// 大きさ（MS）の後から CRC の前までのオブジェクトデータ。1 バイトを小文字の 16 進 2 桁にした文字列。l1_apply の body_hex に渡せる
        /// </summary>
        [JsonPropertyName("object_data_hex")]
        public string ObjectDataHex { get; init; } = default!;

        /// <summary>
        /// 共有オブジェクト表へ復号できたグループコードと生値の一覧。未対応・破損オブジェクトでは空または最小限
        /// </summary>
        [JsonPropertyName("tags")]
        public IReadOnlyList<L1DxfTag>? Tags { get; init; }
    }

    /// <summary>
    /// JWW レコードの構造化フィールドと本体バイト列
    /// </summary>
    public sealed record L1JwwRecord
    {
        /// <summary>
        /// データ表現の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "jww";

        /// <summary>
        /// JWW のバージョン番号
        /// </summary>
        [JsonPropertyName("version")]
        public ulong Version { get; init; }

        /// <summary>
        /// JWW レコードの分類
        /// </summary>
        [JsonPropertyName("record_kind")]
        public string RecordKind { get; init; } = default!;

        /// <summary>
        /// MFC CArchive のクラス名（図形・ブロック定義のみ）
        /// </summary>
        [JsonPropertyName("class_name")]
        public string? ClassName { get; init; }

        /// <summary>
        /// MFC CArchive のスキーマ番号（図形・ブロック定義のみ）
        /// </summary>
        [JsonPropertyName("class_schema")]
        public uint? ClassSchema { get; init; }

        /// <summary>
        /// MFC CArchive のタグ形式（図形・ブロック定義のみ）
        /// </summary>
        [JsonPropertyName("tag_kind")]
        public string? TagKind { get; init; }

        /// <summary>
        /// ブロック定義内の図形のときの親ブロック定義のレコード番号
        /// </summary>
        [JsonPropertyName("block_record")]
        public ulong? BlockRecord { get; init; }

        /// <summary>
        /// 本体部分の元のバイト範囲（図形・ブロック定義はタグの後ろ）
        /// </summary>
        [JsonPropertyName("body_bytes")]
        public ByteRange BodyBytes { get; init; } = default!;

        /// <summary>
        /// 本体部分の生バイト列（小文字 16 進）。図形の本体の置き換えでは l1_apply の body_hex に渡せる
        /// </summary>
        [JsonPropertyName("body_hex")]
        public string BodyHex { get; init; } = default!;

        /// <summary>
        /// レコード先頭から読めた生フィールドの一覧
        /// </summary>
        [JsonPropertyName("fields")]
        public IReadOnlyList<L1NamedField>? Fields { get; init; }
    }

    /// <summary>
    /// JWW レコードの種類
    /// </summary>
    public static class L1JwwRecordKind
    {
        /// <summary>header</summary>
        public const string Header = "header";
        /// <summary>entity</summary>
        public const string Entity = "entity";
        /// <summary>block</summary>
        public const string Block = "block";
        /// <summary>null</summary>
        public const string Null = "null";
        /// <summary>image_count</summary>
        public const string ImageCount = "image_count";
        /// <summary>image</summary>
        public const string Image = "image";
        /// <summary>trailer</summary>
        public const string Trailer = "trailer";
    }

    /// <summary>
    /// JWW の MFC CArchive オブジェクトタグの形式
    /// </summary>
    public static class L1JwwTagKind
    {
        /// <summary>new</summary>
        public const string New = "new";
        /// <summary>known</summary>
        public const string Known = "known";
        /// <summary>big</summary>
        public const string Big = "big";
    }

    /// <summary>
    /// 名前つきの生フィールド
    /// </summary>
    public sealed record L1NamedField
    {
        /// <summary>
        /// フィールドの名前
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// フィールドの生値
        /// </summary>
        [JsonPropertyName("value")]
        public JsonAny Value { get; init; }
    }

    /// <summary>
    /// 構造化生フィールドの値
    /// </summary>
    public static class L1FieldValue
    {
        /// <summary>タグのフィールドの名前</summary>
        public const string Tag = "kind";

        /// <summary>タグの値と、その形の型</summary>
        public static readonly IReadOnlyDictionary<string, global::System.Type> Variants = new Dictionary<string, global::System.Type>
        {
            ["int"] = typeof(L1FieldInt),
            ["float"] = typeof(L1FieldFloat),
            ["text"] = typeof(L1FieldText),
            ["bytes"] = typeof(L1FieldBytes),
        };
    }

    /// <summary>
    /// 整数フィールド
    /// </summary>
    public sealed record L1FieldInt
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "int";

        /// <summary>
        /// 整数の値
        /// </summary>
        [JsonPropertyName("value")]
        public long Value { get; init; }
    }

    /// <summary>
    /// 実数フィールド
    /// </summary>
    public sealed record L1FieldFloat
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "float";

        /// <summary>
        /// 有限の実数の値
        /// </summary>
        [JsonPropertyName("value")]
        public double Value { get; init; }
    }

    /// <summary>
    /// UTF-8 文字列フィールド
    /// </summary>
    public sealed record L1FieldText
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "text";

        /// <summary>
        /// 文字列の値
        /// </summary>
        [JsonPropertyName("value")]
        public string Value { get; init; } = default!;
    }

    /// <summary>
    /// 生バイト列フィールド
    /// </summary>
    public sealed record L1FieldBytes
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "bytes";

        /// <summary>
        /// 1 バイトを小文字の 16 進 2 桁にした文字列
        /// </summary>
        [JsonPropertyName("hex")]
        public string Hex { get; init; } = default!;
    }

    /// <summary>
    /// ISO 10303-21（SXF の SFC・P21 および IFC）のレコードの生構造とパラメーター一覧
    /// </summary>
    public sealed record L1StepRecord
    {
        /// <summary>
        /// データ表現の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "step";

        /// <summary>
        /// STEP の方言
        /// </summary>
        [JsonPropertyName("mode")]
        public string Mode { get; init; } = default!;

        /// <summary>
        /// レコードの形
        /// </summary>
        [JsonPropertyName("form")]
        public string Form { get; init; } = default!;

        /// <summary>
        /// インスタンス番号（#n の n）。ヘッダー文と語では持たない
        /// </summary>
        [JsonPropertyName("instance")]
        public string? Instance { get; init; }

        /// <summary>
        /// SFC のフィーチャコメントの開始マーカー（/*SXF・/*SXF3・/*SXF3.1）。通常の文では持たない
        /// </summary>
        [JsonPropertyName("sfc_marker")]
        public string? SfcMarker { get; init; }

        /// <summary>
        /// レコードを構成する部分（名前と引数）。語と通常実体は 1 件、複合インスタンスは書いた順
        /// </summary>
        [JsonPropertyName("parts")]
        public IReadOnlyList<L1StepPart> Parts { get; init; } = default!;
    }

    /// <summary>
    /// ISO 10303-21 ベース形式の区分
    /// </summary>
    public static class L1StepMode
    {
        /// <summary>ifc</summary>
        public const string Ifc = "ifc";
        /// <summary>sxf_p21</summary>
        public const string SxfP21 = "sxf_p21";
        /// <summary>sxf_sfc</summary>
        public const string SxfSfc = "sxf_sfc";
    }

    /// <summary>
    /// STEP レコードの形
    /// </summary>
    public static class L1StepForm
    {
        /// <summary>keyword</summary>
        public const string Keyword = "keyword";
        /// <summary>entity</summary>
        public const string Entity = "entity";
        /// <summary>complex</summary>
        public const string Complex = "complex";
    }

    /// <summary>
    /// STEP・SFC 文字列の囲み方
    /// </summary>
    public static class L1StepQuote
    {
        /// <summary>plain</summary>
        public const string Plain = "plain";
        /// <summary>backslash</summary>
        public const string Backslash = "backslash";
    }

    /// <summary>
    /// STEP レコードの 1 つの部分（実体名・語名と引数の一覧）
    /// </summary>
    public sealed record L1StepPart
    {
        /// <summary>
        /// 実体名・フィーチャ名・語名
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// パラメーターの一覧。元の順
        /// </summary>
        [JsonPropertyName("args")]
        public IReadOnlyList<JsonAny> Args { get; init; } = default!;
    }

    /// <summary>
    /// STEP・SFC の生のパラメーター値（文字コード変換・エスケープ展開を行わない）
    /// </summary>
    public static class L1StepValue
    {
        /// <summary>タグのフィールドの名前</summary>
        public const string Tag = "kind";

        /// <summary>タグの値と、その形の型</summary>
        public static readonly IReadOnlyDictionary<string, global::System.Type> Variants = new Dictionary<string, global::System.Type>
        {
            ["null"] = typeof(L1StepNull),
            ["derived"] = typeof(L1StepDerived),
            ["ref"] = typeof(L1StepRef),
            ["enum"] = typeof(L1StepEnum),
            ["text"] = typeof(L1StepText),
            ["number"] = typeof(L1StepNumber),
            ["binary"] = typeof(L1StepBinary),
            ["typed"] = typeof(L1StepTyped),
            ["list"] = typeof(L1StepList),
            ["token"] = typeof(L1StepToken),
        };
    }

    /// <summary>
    /// 省略値（$）
    /// </summary>
    public sealed record L1StepNull
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "null";
    }

    /// <summary>
    /// 導出値（*）
    /// </summary>
    public sealed record L1StepDerived
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "derived";
    }

    /// <summary>
    /// インスタンス参照（#n）
    /// </summary>
    public sealed record L1StepRef
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "ref";

        /// <summary>
        /// 参照先のインスタンス番号（10 進文字列）
        /// </summary>
        [JsonPropertyName("instance")]
        public string Instance { get; init; } = default!;
    }

    /// <summary>
    /// 列挙値（.E.）
    /// </summary>
    public sealed record L1StepEnum
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "enum";

        /// <summary>
        /// ドットの内側の名前
        /// </summary>
        [JsonPropertyName("value")]
        public string Value { get; init; } = default!;
    }

    /// <summary>
    /// 文字列リテラル。出力では raw_hex と quote を必ず返し、妥当な UTF-8 なら raw_text も添える。入力では raw_hex か raw_text のどちらか一方を指定する
    /// </summary>
    public sealed record L1StepText
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "text";

        /// <summary>
        /// 囲みの内側の生バイト列（小文字 16 進、エスケープ展開なし）
        /// </summary>
        [JsonPropertyName("raw_hex")]
        public string? RawHex { get; init; }

        /// <summary>
        /// 囲みの内側の UTF-8 文字列（エスケープ展開なし）
        /// </summary>
        [JsonPropertyName("raw_text")]
        public string? RawText { get; init; }

        /// <summary>
        /// 囲み方。省略時は plain
        /// </summary>
        [JsonPropertyName("quote")]
        public string? Quote { get; init; }
    }

    /// <summary>
    /// 数値トークン（元の表記のまま）
    /// </summary>
    public sealed record L1StepNumber
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "number";

        /// <summary>
        /// 数値の元の表記
        /// </summary>
        [JsonPropertyName("raw")]
        public string Raw { get; init; } = default!;
    }

    /// <summary>
    /// バイナリリテラル（"..." の内側）
    /// </summary>
    public sealed record L1StepBinary
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "binary";

        /// <summary>
        /// 引用符の内側の 16 進表記
        /// </summary>
        [JsonPropertyName("raw")]
        public string Raw { get; init; } = default!;
    }

    /// <summary>
    /// 型つきパラメーター（TYPE_NAME(...)）
    /// </summary>
    public sealed record L1StepTyped
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "typed";

        /// <summary>
        /// 型の名前
        /// </summary>
        [JsonPropertyName("name")]
        public string Name { get; init; } = default!;

        /// <summary>
        /// 内側の引数一覧
        /// </summary>
        [JsonPropertyName("args")]
        public IReadOnlyList<JsonAny> Args { get; init; } = default!;
    }

    /// <summary>
    /// リストパラメーター（(...)）
    /// </summary>
    public sealed record L1StepList
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "list";

        /// <summary>
        /// 要素の一覧
        /// </summary>
        [JsonPropertyName("items")]
        public IReadOnlyList<JsonAny> Items { get; init; } = default!;
    }

    /// <summary>
    /// SFC フィーチャコメント内の囲まない値。出力では raw_hex を必ず返し、妥当な UTF-8 なら raw_text も添える。入力では raw_hex か raw_text のどちらか一方を指定する
    /// </summary>
    public sealed record L1StepToken
    {
        /// <summary>
        /// 値の型
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "token";

        /// <summary>
        /// 生バイト列（小文字 16 進）
        /// </summary>
        [JsonPropertyName("raw_hex")]
        public string? RawHex { get; init; }

        /// <summary>
        /// UTF-8 文字列
        /// </summary>
        [JsonPropertyName("raw_text")]
        public string? RawText { get; init; }
    }

    /// <summary>
    /// 開いた DXF・DWG・JWW・SXF・IFC の L1 ファイルモデルに、文書ハッシュとレコードハッシュを前提条件とした低水準変更をトランザクションで原子的に適用する（決定 0008・0012）。未変更レコードは元のバイト列を保ち、失敗・予算超過・中断では文書を一切変えない。成功後は L2 キャッシュと常駐文書エンジンを安全に破棄・再同期し、書き戻したファイルを blobs の file で返す。マイナーバージョン 126 から
    /// </summary>
    public sealed record L1ApplyRequest
    {
        /// <summary>
        /// メッセージのスキーマのメジャーバージョン。今は 1
        /// </summary>
        [JsonPropertyName("v")]
        public ulong V { get; init; }

        /// <summary>
        /// 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010）
        /// </summary>
        [JsonPropertyName("budget")]
        public Budget? Budget { get; init; }

        /// <summary>
        /// 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010）
        /// </summary>
        [JsonPropertyName("partial")]
        public bool? Partial { get; init; }

        /// <summary>
        /// 診断ごとに返す場所の数。書かなければ 16（決定 0009）
        /// </summary>
        [JsonPropertyName("max_places")]
        public ulong? MaxPlaces { get; init; }

        /// <summary>
        /// 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010）
        /// </summary>
        [JsonPropertyName("time_limit_ms")]
        public ulong? TimeLimitMs { get; init; }

        /// <summary>
        /// op の名前
        /// </summary>
        [JsonPropertyName("op")]
        public string Op { get; init; } = "l1_apply";

        /// <summary>
        /// 文書の名前。open または create で開いた DXF・DWG・JWW・SXF・IFC の文書
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 変更前の文書ハッシュ。現在の文書ハッシュと一致しないときは何も変えずに失敗する
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 1 つのトランザクションで原子的に適用する L1 変更の一覧。レコード番号はすべて変更前の文書の位置で指す
        /// </summary>
        [JsonPropertyName("edits")]
        public IReadOnlyList<JsonAny> Edits { get; init; } = default!;
    }

    /// <summary>
    /// L1 トランザクションの 1 件の変更（置換・削除・挿入）
    /// </summary>
    public static class L1Edit
    {
        /// <summary>タグのフィールドの名前</summary>
        public const string Tag = "kind";

        /// <summary>タグの値と、その形の型</summary>
        public static readonly IReadOnlyDictionary<string, global::System.Type> Variants = new Dictionary<string, global::System.Type>
        {
            ["replace"] = typeof(L1ReplaceEdit),
            ["remove"] = typeof(L1RemoveEdit),
            ["insert"] = typeof(L1InsertEdit),
        };
    }

    /// <summary>
    /// 既存の L1 レコードを置換する。元のレコード番号とレコードハッシュが一致しないときは失敗する。raw_bytes_hex・body_hex・dxf_tags・step のうち形式に対応する 1 つだけを指定する
    /// </summary>
    public sealed record L1ReplaceEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "replace";

        /// <summary>
        /// 置換する元の L1 レコード番号（0 から数える）
        /// </summary>
        [JsonPropertyName("record")]
        public ulong Record { get; init; }

        /// <summary>
        /// 置換するレコードの期待するレコードハッシュ（l1:...）
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// レコード全体の新しい原本バイト列（小文字・大文字 16 進）。DXF・SXF・IFC・JWW（ヘッダー・画像・末尾）に使う
        /// </summary>
        [JsonPropertyName("raw_bytes_hex")]
        public string? RawBytesHex { get; init; }

        /// <summary>
        /// 枠やタグを除いた本体バイト列（16 進）。DWG のオブジェクトデータ（MS の後から CRC の前まで）と、JWW の図形・ブロック定義の本体に使う
        /// </summary>
        [JsonPropertyName("body_hex")]
        public string? BodyHex { get; init; }

        /// <summary>
        /// DXF（ASCII・バイナリ）または対応する DWG レコードの新しいタグ一覧。先頭タグ（コード 0）の種類は元のレコードと一致させる
        /// </summary>
        [JsonPropertyName("dxf_tags")]
        public IReadOnlyList<L1DxfTagInput>? DxfTags { get; init; }

        /// <summary>
        /// SXF・IFC レコードの新しい STEP 構造とパラメーター
        /// </summary>
        [JsonPropertyName("step")]
        public L1StepEdit? Step { get; init; }
    }

    /// <summary>
    /// 既存の L1 レコードを削除する。構造を区切るレコードは削除できない
    /// </summary>
    public sealed record L1RemoveEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "remove";

        /// <summary>
        /// 削除する元の L1 レコード番号（0 から数える）
        /// </summary>
        [JsonPropertyName("record")]
        public ulong Record { get; init; }

        /// <summary>
        /// 削除するレコードの期待するレコードハッシュ（l1:...）
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;
    }

    /// <summary>
    /// 新しい L1 レコードを挿入する。raw_bytes_hex・body_hex・dxf_tags・step のうち形式に対応する 1 つだけを指定する
    /// </summary>
    public sealed record L1InsertEdit
    {
        /// <summary>
        /// 変更の種類
        /// </summary>
        [JsonPropertyName("kind")]
        public string Kind { get; init; } = "insert";

        /// <summary>
        /// 挿入位置（この元のレコード番号の手前に挿入する）。DXF では必須、DWG・JWW・SXF・IFC では省略すると末尾（DATA の ENDSEC の手前など）に足す
        /// </summary>
        [JsonPropertyName("before")]
        public ulong? Before { get; init; }

        /// <summary>
        /// 挿入するレコード全体の生バイト列（16 進）。DXF・SXF・IFC に使う
        /// </summary>
        [JsonPropertyName("raw_bytes_hex")]
        public string? RawBytesHex { get; init; }

        /// <summary>
        /// 挿入する本体バイト列（16 進）。DWG のオブジェクトデータと JWW の図形本体に使う
        /// </summary>
        [JsonPropertyName("body_hex")]
        public string? BodyHex { get; init; }

        /// <summary>
        /// DXF に挿入するレコードのタグ一覧。最初のタグはグループコード 0、ほかは 0 以外にする
        /// </summary>
        [JsonPropertyName("dxf_tags")]
        public IReadOnlyList<L1DxfTagInput>? DxfTags { get; init; }

        /// <summary>
        /// SXF・IFC に挿入する STEP レコードの構造とパラメーター
        /// </summary>
        [JsonPropertyName("step")]
        public L1StepEdit? Step { get; init; }

        /// <summary>
        /// DWG に挿入するオブジェクトの新しいハンドル（接頭辞なしの 16 進）。既存のハンドルと重複させない
        /// </summary>
        [JsonPropertyName("handle")]
        public string? Handle { get; init; }

        /// <summary>
        /// JWW に挿入する図形の MFC CArchive クラス名（CDataSen など）
        /// </summary>
        [JsonPropertyName("class_name")]
        public string? ClassName { get; init; }

        /// <summary>
        /// JWW に挿入する図形の MFC CArchive スキーマ番号。省略時は既存のクラス定義から引く
        /// </summary>
        [JsonPropertyName("class_schema")]
        public uint? ClassSchema { get; init; }

        /// <summary>
        /// JWW でブロック定義の中に挿入するときの親ブロック定義のレコード番号
        /// </summary>
        [JsonPropertyName("block_record")]
        public ulong? BlockRecord { get; init; }
    }

    /// <summary>
    /// DXF・DWG のタグの入力。value_hex か value_text のどちらか一方を指定する
    /// </summary>
    public sealed record L1DxfTagInput
    {
        /// <summary>
        /// グループコード
        /// </summary>
        [JsonPropertyName("code")]
        public int Code { get; init; }

        /// <summary>
        /// 値の生バイト列（16 進、改行不可）
        /// </summary>
        [JsonPropertyName("value_hex")]
        public string? ValueHex { get; init; }

        /// <summary>
        /// 値の UTF-8 文字列（改行不可）
        /// </summary>
        [JsonPropertyName("value_text")]
        public string? ValueText { get; init; }
    }

    /// <summary>
    /// SXF・IFC の STEP レコードの構造化入力
    /// </summary>
    public sealed record L1StepEdit
    {
        /// <summary>
        /// インスタンス番号（#n の n、10 進文字列）。DATA 内の実体や SFC フィーチャでは指定し、HEADER 文では省略する
        /// </summary>
        [JsonPropertyName("instance")]
        public string? Instance { get; init; }

        /// <summary>
        /// SFC のフィーチャコメントの開始マーカー（/*SXF・/*SXF3・/*SXF3.1）。通常の STEP 文では省略する
        /// </summary>
        [JsonPropertyName("sfc_marker")]
        public string? SfcMarker { get; init; }

        /// <summary>
        /// レコードの形。省略時は parts が 1 件なら entity、2 件以上なら complex
        /// </summary>
        [JsonPropertyName("form")]
        public string? Form { get; init; }

        /// <summary>
        /// 部分（名前と引数）の一覧。1 件以上
        /// </summary>
        [JsonPropertyName("parts")]
        public IReadOnlyList<L1StepPart> Parts { get; init; } = default!;
    }

    /// <summary>
    /// L1 トランザクション編集の結果。書き戻したファイルは blobs の file で返す
    /// </summary>
    public sealed record L1ApplyResult
    {
        /// <summary>
        /// 文書の名前
        /// </summary>
        [JsonPropertyName("doc")]
        public string Doc { get; init; } = default!;

        /// <summary>
        /// 形式の名前（dxf・dwg・jww・sxf・ifc）
        /// </summary>
        [JsonPropertyName("format")]
        public string Format { get; init; } = default!;

        /// <summary>
        /// 書き戻した後の新しい文書ハッシュ
        /// </summary>
        [JsonPropertyName("hash")]
        public string Hash { get; init; } = default!;

        /// <summary>
        /// 適用した変更の件数
        /// </summary>
        [JsonPropertyName("applied")]
        public ulong Applied { get; init; }

        /// <summary>
        /// 書き戻した後の L1 レコード総数
        /// </summary>
        [JsonPropertyName("record_count")]
        public ulong RecordCount { get; init; }

        /// <summary>
        /// 挿入または削除により元のレコード番号がずれたか
        /// </summary>
        [JsonPropertyName("records_shifted")]
        public bool RecordsShifted { get; init; }
    }

    /// <summary>op ごとの要求と結果の型。結果は Response の Result の型</summary>
    public static class Operations
    {
        /// <summary>op の名前と、要求と結果の型</summary>
        public static readonly IReadOnlyDictionary<string, (global::System.Type Request, global::System.Type Result)> Types =
            new Dictionary<string, (global::System.Type Request, global::System.Type Result)>
            {
                ["capabilities"] = (typeof(CapabilitiesRequest), typeof(CapabilitiesResult)),
                ["open"] = (typeof(OpenRequest), typeof(OpenResult)),
                ["close"] = (typeof(CloseRequest), typeof(CloseResult)),
                ["describe"] = (typeof(DescribeRequest), typeof(DescribeResult)),
                ["drawing"] = (typeof(DrawingRequest), typeof(DrawingResult)),
                ["entities"] = (typeof(EntitiesRequest), typeof(EntitiesResult)),
                ["calibrations"] = (typeof(CalibrationsRequest), typeof(CalibrationsResult)),
                ["measure_distance"] = (typeof(MeasureDistanceRequest), typeof(MeasureDistanceResult)),
                ["measure"] = (typeof(MeasureRequest), typeof(MeasureResult)),
                ["intersect"] = (typeof(IntersectRequest), typeof(IntersectResult)),
                ["regions"] = (typeof(RegionsRequest), typeof(RegionsResult)),
                ["construct"] = (typeof(ConstructRequest), typeof(ConstructResult)),
                ["apply"] = (typeof(ApplyRequest), typeof(ApplyResult)),
                ["create"] = (typeof(CreateRequest), typeof(CreateResult)),
                ["convert"] = (typeof(ConvertRequest), typeof(ConvertResult)),
                ["convert_estimate"] = (typeof(ConvertEstimateRequest), typeof(ConvertEstimateResult)),
                ["tables"] = (typeof(TablesRequest), typeof(TablesResult)),
                ["scene"] = (typeof(SceneRequest), typeof(SceneResult)),
                ["scene3d"] = (typeof(Scene3dRequest), typeof(Scene3dResult)),
                ["check"] = (typeof(CheckRequest), typeof(CheckResult)),
                ["validate"] = (typeof(ValidateRequest), typeof(ValidateResult)),
                ["review_carry"] = (typeof(ReviewCarryRequest), typeof(ReviewCarryResult)),
                ["review_adopt"] = (typeof(ReviewAdoptRequest), typeof(ReviewAdoptResult)),
                ["review_scene"] = (typeof(ReviewSceneRequest), typeof(ReviewSceneResult)),
                ["building"] = (typeof(BuildingRequest), typeof(BuildingResult)),
                ["building_elements"] = (typeof(BuildingElementsRequest), typeof(BuildingElementsResult)),
                ["building_drawing"] = (typeof(BuildingDrawingRequest), typeof(BuildingDrawingResult)),
                ["ids_check"] = (typeof(IdsCheckRequest), typeof(IdsCheckResult)),
                ["review_adopt_ids"] = (typeof(ReviewAdoptIdsRequest), typeof(ReviewAdoptIdsResult)),
                ["bcf_read"] = (typeof(BcfReadRequest), typeof(BcfReadResult)),
                ["bcf_write"] = (typeof(BcfWriteRequest), typeof(BcfWriteResult)),
                ["civil"] = (typeof(CivilRequest), typeof(CivilResult)),
                ["pointcloud"] = (typeof(PointcloudRequest), typeof(PointcloudResult)),
                ["deviation"] = (typeof(DeviationRequest), typeof(DeviationResult)),
                ["civil_apply"] = (typeof(CivilApplyRequest), typeof(CivilApplyResult)),
                ["civil_drawing"] = (typeof(CivilDrawingRequest), typeof(CivilDrawingResult)),
                ["geo"] = (typeof(GeoRequest), typeof(GeoResult)),
                ["delivery_check"] = (typeof(DeliveryCheckRequest), typeof(DeliveryCheckResult)),
                ["delivery_apply"] = (typeof(DeliveryApplyRequest), typeof(DeliveryApplyResult)),
                ["photo"] = (typeof(PhotoRequest), typeof(PhotoResult)),
                ["boring"] = (typeof(BoringRequest), typeof(BoringResult)),
                ["building_apply"] = (typeof(BuildingApplyRequest), typeof(BuildingApplyResult)),
                ["lift"] = (typeof(LiftRequest), typeof(LiftResult)),
                ["render"] = (typeof(RenderRequest), typeof(RenderResult)),
                ["raster"] = (typeof(RasterRequest), typeof(RasterResult)),
                ["georeference"] = (typeof(GeoreferenceRequest), typeof(GeoreferenceResult)),
                ["scene3d_export"] = (typeof(Scene3dExportRequest), typeof(Scene3dExportResult)),
                ["drawing_diff"] = (typeof(DrawingDiffRequest), typeof(DrawingDiffResult)),
                ["extract_tables"] = (typeof(ExtractTablesRequest), typeof(ExtractTablesResult)),
                ["tiles3d_export"] = (typeof(Tiles3dExportRequest), typeof(Tiles3dExportResult)),
                ["l1_records"] = (typeof(L1RecordsRequest), typeof(L1RecordsResult)),
                ["l1_record"] = (typeof(L1RecordRequest), typeof(L1RecordResult)),
                ["l1_apply"] = (typeof(L1ApplyRequest), typeof(L1ApplyResult)),
                ["apply_deferred"] = (typeof(ApplyDeferredRequest), typeof(ApplyDeferredResult)),
                ["save_deferred"] = (typeof(SaveDeferredRequest), typeof(SaveDeferredResult)),
            };
    }
}
