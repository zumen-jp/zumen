// 生成したファイル。手で直さない。
// 元は schema/messages.json で、`cargo xtask codegen` で作り直す。

package dev.zumen;

import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * API のメッセージの型（決定 0012・0224）。スキーマの定義ごとに 1 つの型がある。
 *
 * <p>型は、JSON のオブジェクト（{@link Map}）を包むビューで、知らないフィールドもそのまま持つ。列挙は文字列で読み、
 * 知らない値も受け取る（決定 0015）。フィールドは {@code getXxx} で読み（ないフィールドと形の違う値は null）、{@code withXxx} で書く。
 */
public final class Messages {
    private Messages() {}

    /** メッセージの型が継ぐ、JSON のオブジェクトのビュー */
    public abstract static class Message {
        /** 包んでいる JSON のオブジェクト */
        protected final Map<String, Object> json;

        protected Message(Map<String, Object> json) {
            if (json == null) {
                throw new NullPointerException("json");
            }
            this.json = json;
        }

        /** 包んでいる JSON のオブジェクト。書き換えると、このビューからも見える */
        public Map<String, Object> json() {
            return json;
        }

        /** フィールドを書く。null ならフィールドを除く。メッセージの型と、その列・表は JSON の値に直して持つ */
        protected void put(String key, Object value) {
            if (value == null) {
                json.remove(key);
            } else {
                json.put(key, Json.unwrap(value));
            }
        }

        /** JSON の文字列にする */
        @Override
        public String toString() {
            return Json.write(json);
        }
    }

    /** 要求。op の値で形が決まる */
    public static final class Request extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Request(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Request of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Request(json);
        }

        /** op が capabilities の形なら、そのビュー。違えば null */
        public CapabilitiesRequest asCapabilitiesRequest() {
            return "capabilities".equals(json.get("op")) ? new CapabilitiesRequest(json) : null;
        }

        /** op が open の形なら、そのビュー。違えば null */
        public OpenRequest asOpenRequest() {
            return "open".equals(json.get("op")) ? new OpenRequest(json) : null;
        }

        /** op が close の形なら、そのビュー。違えば null */
        public CloseRequest asCloseRequest() {
            return "close".equals(json.get("op")) ? new CloseRequest(json) : null;
        }

        /** op が describe の形なら、そのビュー。違えば null */
        public DescribeRequest asDescribeRequest() {
            return "describe".equals(json.get("op")) ? new DescribeRequest(json) : null;
        }

        /** op が drawing の形なら、そのビュー。違えば null */
        public DrawingRequest asDrawingRequest() {
            return "drawing".equals(json.get("op")) ? new DrawingRequest(json) : null;
        }

        /** op が entities の形なら、そのビュー。違えば null */
        public EntitiesRequest asEntitiesRequest() {
            return "entities".equals(json.get("op")) ? new EntitiesRequest(json) : null;
        }

        /** op が calibrations の形なら、そのビュー。違えば null */
        public CalibrationsRequest asCalibrationsRequest() {
            return "calibrations".equals(json.get("op")) ? new CalibrationsRequest(json) : null;
        }

        /** op が measure_distance の形なら、そのビュー。違えば null */
        public MeasureDistanceRequest asMeasureDistanceRequest() {
            return "measure_distance".equals(json.get("op")) ? new MeasureDistanceRequest(json) : null;
        }

        /** op が measure の形なら、そのビュー。違えば null */
        public MeasureRequest asMeasureRequest() {
            return "measure".equals(json.get("op")) ? new MeasureRequest(json) : null;
        }

        /** op が intersect の形なら、そのビュー。違えば null */
        public IntersectRequest asIntersectRequest() {
            return "intersect".equals(json.get("op")) ? new IntersectRequest(json) : null;
        }

        /** op が regions の形なら、そのビュー。違えば null */
        public RegionsRequest asRegionsRequest() {
            return "regions".equals(json.get("op")) ? new RegionsRequest(json) : null;
        }

        /** op が construct の形なら、そのビュー。違えば null */
        public ConstructRequest asConstructRequest() {
            return "construct".equals(json.get("op")) ? new ConstructRequest(json) : null;
        }

        /** op が apply の形なら、そのビュー。違えば null */
        public ApplyRequest asApplyRequest() {
            return "apply".equals(json.get("op")) ? new ApplyRequest(json) : null;
        }

        /** op が create の形なら、そのビュー。違えば null */
        public CreateRequest asCreateRequest() {
            return "create".equals(json.get("op")) ? new CreateRequest(json) : null;
        }

        /** op が convert の形なら、そのビュー。違えば null */
        public ConvertRequest asConvertRequest() {
            return "convert".equals(json.get("op")) ? new ConvertRequest(json) : null;
        }

        /** op が convert_estimate の形なら、そのビュー。違えば null */
        public ConvertEstimateRequest asConvertEstimateRequest() {
            return "convert_estimate".equals(json.get("op")) ? new ConvertEstimateRequest(json) : null;
        }

        /** op が tables の形なら、そのビュー。違えば null */
        public TablesRequest asTablesRequest() {
            return "tables".equals(json.get("op")) ? new TablesRequest(json) : null;
        }

        /** op が scene の形なら、そのビュー。違えば null */
        public SceneRequest asSceneRequest() {
            return "scene".equals(json.get("op")) ? new SceneRequest(json) : null;
        }

        /** op が scene3d の形なら、そのビュー。違えば null */
        public Scene3dRequest asScene3dRequest() {
            return "scene3d".equals(json.get("op")) ? new Scene3dRequest(json) : null;
        }

        /** op が check の形なら、そのビュー。違えば null */
        public CheckRequest asCheckRequest() {
            return "check".equals(json.get("op")) ? new CheckRequest(json) : null;
        }

        /** op が validate の形なら、そのビュー。違えば null */
        public ValidateRequest asValidateRequest() {
            return "validate".equals(json.get("op")) ? new ValidateRequest(json) : null;
        }

        /** op が review_carry の形なら、そのビュー。違えば null */
        public ReviewCarryRequest asReviewCarryRequest() {
            return "review_carry".equals(json.get("op")) ? new ReviewCarryRequest(json) : null;
        }

        /** op が review_adopt の形なら、そのビュー。違えば null */
        public ReviewAdoptRequest asReviewAdoptRequest() {
            return "review_adopt".equals(json.get("op")) ? new ReviewAdoptRequest(json) : null;
        }

        /** op が review_scene の形なら、そのビュー。違えば null */
        public ReviewSceneRequest asReviewSceneRequest() {
            return "review_scene".equals(json.get("op")) ? new ReviewSceneRequest(json) : null;
        }

        /** op が building の形なら、そのビュー。違えば null */
        public BuildingRequest asBuildingRequest() {
            return "building".equals(json.get("op")) ? new BuildingRequest(json) : null;
        }

        /** op が building_elements の形なら、そのビュー。違えば null */
        public BuildingElementsRequest asBuildingElementsRequest() {
            return "building_elements".equals(json.get("op")) ? new BuildingElementsRequest(json) : null;
        }

        /** op が building_drawing の形なら、そのビュー。違えば null */
        public BuildingDrawingRequest asBuildingDrawingRequest() {
            return "building_drawing".equals(json.get("op")) ? new BuildingDrawingRequest(json) : null;
        }

        /** op が ids_check の形なら、そのビュー。違えば null */
        public IdsCheckRequest asIdsCheckRequest() {
            return "ids_check".equals(json.get("op")) ? new IdsCheckRequest(json) : null;
        }

        /** op が review_adopt_ids の形なら、そのビュー。違えば null */
        public ReviewAdoptIdsRequest asReviewAdoptIdsRequest() {
            return "review_adopt_ids".equals(json.get("op")) ? new ReviewAdoptIdsRequest(json) : null;
        }

        /** op が bcf_read の形なら、そのビュー。違えば null */
        public BcfReadRequest asBcfReadRequest() {
            return "bcf_read".equals(json.get("op")) ? new BcfReadRequest(json) : null;
        }

        /** op が bcf_write の形なら、そのビュー。違えば null */
        public BcfWriteRequest asBcfWriteRequest() {
            return "bcf_write".equals(json.get("op")) ? new BcfWriteRequest(json) : null;
        }

        /** op が civil の形なら、そのビュー。違えば null */
        public CivilRequest asCivilRequest() {
            return "civil".equals(json.get("op")) ? new CivilRequest(json) : null;
        }

        /** op が pointcloud の形なら、そのビュー。違えば null */
        public PointcloudRequest asPointcloudRequest() {
            return "pointcloud".equals(json.get("op")) ? new PointcloudRequest(json) : null;
        }

        /** op が deviation の形なら、そのビュー。違えば null */
        public DeviationRequest asDeviationRequest() {
            return "deviation".equals(json.get("op")) ? new DeviationRequest(json) : null;
        }

        /** op が civil_drawing の形なら、そのビュー。違えば null */
        public CivilDrawingRequest asCivilDrawingRequest() {
            return "civil_drawing".equals(json.get("op")) ? new CivilDrawingRequest(json) : null;
        }

        /** op が geo の形なら、そのビュー。違えば null */
        public GeoRequest asGeoRequest() {
            return "geo".equals(json.get("op")) ? new GeoRequest(json) : null;
        }

        /** op が delivery_check の形なら、そのビュー。違えば null */
        public DeliveryCheckRequest asDeliveryCheckRequest() {
            return "delivery_check".equals(json.get("op")) ? new DeliveryCheckRequest(json) : null;
        }

        /** op が delivery_apply の形なら、そのビュー。違えば null */
        public DeliveryApplyRequest asDeliveryApplyRequest() {
            return "delivery_apply".equals(json.get("op")) ? new DeliveryApplyRequest(json) : null;
        }

        /** op が photo の形なら、そのビュー。違えば null */
        public PhotoRequest asPhotoRequest() {
            return "photo".equals(json.get("op")) ? new PhotoRequest(json) : null;
        }

        /** op が boring の形なら、そのビュー。違えば null */
        public BoringRequest asBoringRequest() {
            return "boring".equals(json.get("op")) ? new BoringRequest(json) : null;
        }

        /** op が building_apply の形なら、そのビュー。違えば null */
        public BuildingApplyRequest asBuildingApplyRequest() {
            return "building_apply".equals(json.get("op")) ? new BuildingApplyRequest(json) : null;
        }

        /** op が lift の形なら、そのビュー。違えば null */
        public LiftRequest asLiftRequest() {
            return "lift".equals(json.get("op")) ? new LiftRequest(json) : null;
        }

        /** op が render の形なら、そのビュー。違えば null */
        public RenderRequest asRenderRequest() {
            return "render".equals(json.get("op")) ? new RenderRequest(json) : null;
        }

        /** op が raster の形なら、そのビュー。違えば null */
        public RasterRequest asRasterRequest() {
            return "raster".equals(json.get("op")) ? new RasterRequest(json) : null;
        }

        /** op が georeference の形なら、そのビュー。違えば null */
        public GeoreferenceRequest asGeoreferenceRequest() {
            return "georeference".equals(json.get("op")) ? new GeoreferenceRequest(json) : null;
        }
    }

    /** どの op の要求にも置けるフィールド */
    public static final class RequestCommon extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RequestCommon(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RequestCommon of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RequestCommon(json);
        }

        /** 空のオブジェクトから作る */
        public RequestCommon() {
            super(new LinkedHashMap<String, Object>());
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public RequestCommon withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public RequestCommon withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public RequestCommon withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public RequestCommon withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public RequestCommon withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }
    }

    /** 予算の単位ごとの上限（決定 0010） */
    public static final class Budget extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Budget(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Budget of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Budget(json);
        }

        /** 空のオブジェクトから作る */
        public Budget() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 受け取ったバイト数 */
        public Object getInputBytes() {
            return Json.read(json.get("input_bytes"), Json::value);
        }

        /** {@link #getInputBytes()} を書く。null ならフィールドを除く */
        public Budget withInputBytes(Object value) {
            put("input_bytes", value);
            return this;
        }

        /** 展開・復号で作ったバイト数。入れ子の分も足す */
        public Object getDecodedBytes() {
            return Json.read(json.get("decoded_bytes"), Json::value);
        }

        /** {@link #getDecodedBytes()} を書く。null ならフィールドを除く */
        public Budget withDecodedBytes(Object value) {
            put("decoded_bytes", value);
            return this;
        }

        /** 図面モデル（L2）が保持する要素・表・拡張の論理バイト数。マイナーバージョン 113 から */
        public Object getModelBytes() {
            return Json.read(json.get("model_bytes"), Json::value);
        }

        /** {@link #getModelBytes()} を書く。null ならフィールドを除く */
        public Budget withModelBytes(Object value) {
            put("model_bytes", value);
            return this;
        }

        /** L0・L1 で読んだレコードの数 */
        public Object getRecords() {
            return Json.read(json.get("records"), Json::value);
        }

        /** {@link #getRecords()} を書く。null ならフィールドを除く */
        public Budget withRecords(Object value) {
            put("records", value);
            return this;
        }

        /** L2・L3 で作った要素の数 */
        public Object getElements() {
            return Json.read(json.get("elements"), Json::value);
        }

        /** {@link #getElements()} を書く。null ならフィールドを除く */
        public Budget withElements(Object value) {
            put("elements", value);
            return this;
        }

        /** 入れ子と再帰の深さ */
        public Object getDepth() {
            return Json.read(json.get("depth"), Json::value);
        }

        /** {@link #getDepth()} を書く。null ならフィールドを除く */
        public Budget withDepth(Object value) {
            put("depth", value);
            return this;
        }

        /** 幾何の分割で作った点・線・面の数 */
        public Object getSegments() {
            return Json.read(json.get("segments"), Json::value);
        }

        /** {@link #getSegments()} を書く。null ならフィールドを除く */
        public Budget withSegments(Object value) {
            put("segments", value);
            return this;
        }

        /** ほかの単位に入らない繰り返しの回数 */
        public Object getWork() {
            return Json.read(json.get("work"), Json::value);
        }

        /** {@link #getWork()} を書く。null ならフィールドを除く */
        public Budget withWork(Object value) {
            put("work", value);
            return this;
        }
    }

    /** コアのバージョンと、使える op・形式を尋ねる */
    public static final class CapabilitiesRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CapabilitiesRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CapabilitiesRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CapabilitiesRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public CapabilitiesRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "capabilities");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public CapabilitiesRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public CapabilitiesRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public CapabilitiesRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public CapabilitiesRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public CapabilitiesRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public CapabilitiesRequest withOp(String value) {
            put("op", value);
            return this;
        }
    }

    /** コアのバージョンと、使える op・形式（決定 0015） */
    public static final class CapabilitiesResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CapabilitiesResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CapabilitiesResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CapabilitiesResult(json);
        }

        /** 空のオブジェクトから作る */
        public CapabilitiesResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** パッケージのバージョン（semver） */
        public String getPackage() {
            return Json.read(json.get("package"), Json::string);
        }

        /** {@link #getPackage()} を書く。null ならフィールドを除く */
        public CapabilitiesResult withPackage(String value) {
            put("package", value);
            return this;
        }

        /** ABI のメジャーバージョン。zm_abi_version と同じ */
        public Long getAbi() {
            return Json.read(json.get("abi"), Json::integer);
        }

        /** {@link #getAbi()} を書く。null ならフィールドを除く */
        public CapabilitiesResult withAbi(Long value) {
            put("abi", value);
            return this;
        }

        /** メッセージのスキーマのバージョン */
        public SchemaVersion getSchema() {
            return Json.read(json.get("schema"), SchemaVersion::of);
        }

        /** {@link #getSchema()} を書く。null ならフィールドを除く */
        public CapabilitiesResult withSchema(SchemaVersion value) {
            put("schema", value);
            return this;
        }

        /** このコア（wasm ではこのモジュール）で使える op の名前 */
        public List<String> getOps() {
            return Json.read(json.get("ops"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getOps()} を書く。null ならフィールドを除く */
        public CapabilitiesResult withOps(List<String> value) {
            put("ops", value);
            return this;
        }

        /** 読み書きできる形式 */
        public List<Format> getFormats() {
            return Json.read(json.get("formats"), v0 -> Json.list(v0, Format::of));
        }

        /** {@link #getFormats()} を書く。null ならフィールドを除く */
        public CapabilitiesResult withFormats(List<Format> value) {
            put("formats", value);
            return this;
        }
    }

    /** メッセージのスキーマのバージョン。メジャーバージョンは要求と応答の v、マイナーバージョンは op・フィールド・列挙の値を足すたびに上げる */
    public static final class SchemaVersion extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SchemaVersion(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SchemaVersion of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SchemaVersion(json);
        }

        /** 空のオブジェクトから作る */
        public SchemaVersion() {
            super(new LinkedHashMap<String, Object>());
        }

        /** メジャーバージョン */
        public Long getMajor() {
            return Json.read(json.get("major"), Json::integer);
        }

        /** {@link #getMajor()} を書く。null ならフィールドを除く */
        public SchemaVersion withMajor(Long value) {
            put("major", value);
            return this;
        }

        /** マイナーバージョン */
        public Long getMinor() {
            return Json.read(json.get("minor"), Json::integer);
        }

        /** {@link #getMinor()} を書く。null ならフィールドを除く */
        public SchemaVersion withMinor(Long value) {
            put("minor", value);
            return this;
        }
    }

    /** 読み書きできる形式 */
    public static final class Format extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Format(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Format of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Format(json);
        }

        /** 空のオブジェクトから作る */
        public Format() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 形式の名前（dxf・sfc など） */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public Format withId(String value) {
            put("id", value);
            return this;
        }

        /** 形式の系統（autocad・sxf など、決定 0008） */
        public String getFamily() {
            return Json.read(json.get("family"), Json::string);
        }

        /** {@link #getFamily()} を書く。null ならフィールドを除く */
        public Format withFamily(String value) {
            put("family", value);
            return this;
        }

        /** 読めるか */
        public Boolean getRead() {
            return Json.read(json.get("read"), Json::bool);
        }

        /** {@link #getRead()} を書く。null ならフィールドを除く */
        public Format withRead(Boolean value) {
            put("read", value);
            return this;
        }

        /** 書けるか */
        public Boolean getWrite() {
            return Json.read(json.get("write"), Json::bool);
        }

        /** {@link #getWrite()} を書く。null ならフィールドを除く */
        public Format withWrite(Boolean value) {
            put("write", value);
            return this;
        }

        /** create で空の文書を作れるか。マイナーバージョン 83 から */
        public Boolean getCreate() {
            return Json.read(json.get("create"), Json::bool);
        }

        /** {@link #getCreate()} を書く。null ならフィールドを除く */
        public Format withCreate(Boolean value) {
            put("create", value);
            return this;
        }

        /** この形式の ID の規則のバージョン（決定 0015） */
        public Long getIdRules() {
            return Json.read(json.get("id_rules"), Json::integer);
        }

        /** {@link #getIdRules()} を書く。null ならフィールドを除く */
        public Format withIdRules(Long value) {
            put("id_rules", value);
            return this;
        }
    }

    /** 入力を読んで、文書を作る。形式は入力から判定する */
    public static final class OpenRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public OpenRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static OpenRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new OpenRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public OpenRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "open");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public OpenRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public OpenRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public OpenRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public OpenRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public OpenRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public OpenRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 読む入力の名前。zm_push で渡したもの */
        public String getInput() {
            return Json.read(json.get("input"), Json::string);
        }

        /** {@link #getInput()} を書く。null ならフィールドを除く */
        public OpenRequest withInput(String value) {
            put("input", value);
            return this;
        }

        /** 作る文書の名前。書かなければ入力の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public OpenRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 入力の全体の大きさ（バイト）。渡した入力より大きければ、入力を全体の初めの部分とみなし、足りない範囲を needs で求める。範囲で読める形式（LAS・LAZ）だけが使う（決定 0232）。マイナーバージョン 48 から */
        public Long getSize() {
            return Json.read(json.get("size"), Json::integer);
        }

        /** {@link #getSize()} を書く。null ならフィールドを除く */
        public OpenRequest withSize(Long value) {
            put("size", value);
            return this;
        }

        /** 見分けるマーカーのない形式（xyz・extdm・geojson）を名指して読む。書かなければ、入力から判定する（決定 0232）。マイナーバージョン 49 から。extdm はマイナーバージョン 62 から。geojson はマイナーバージョン 71 から */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public OpenRequest withFormat(String value) {
            put("format", value);
            return this;
        }

        /** SXF の属性ファイル（SAF）を入れた入力の名前。zm_push で渡したもの。属性ファイル用の属性付加機構（$$ATRF$$）の要素に、属性を sxf.saf の拡張で結ぶ（決定 0249）。書かなければ、P2Z・SFZ の中の、図面と同じ名前の SAF を使う。SXF でない入力には使えない。マイナーバージョン 63 から */
        public String getSaf() {
            return Json.read(json.get("saf"), Json::string);
        }

        /** {@link #getSaf()} を書く。null ならフィールドを除く */
        public OpenRequest withSaf(String value) {
            put("saf", value);
            return this;
        }

        /** IFC-SPF・ifcZIP の 8 ビットのエスケープを読む文字コード。省略時は auto。文書の building_apply 後も指定を保つ。IFC 以外の入力には使えない。マイナーバージョン 76 から */
        public String getIfcTextEncoding() {
            return Json.read(json.get("ifc_text_encoding"), Json::string);
        }

        /** {@link #getIfcTextEncoding()} を書く。null ならフィールドを除く */
        public OpenRequest withIfcTextEncoding(String value) {
            put("ifc_text_encoding", value);
            return this;
        }

        /** COPC を、この条件に掛かる八分木の節の範囲だけで読む。足りない範囲は needs で求める。作った文書は読んだ節の点だけを持ち、pointcloud・scene3d はその点を扱う。条件を変えるときは開き直す。書かなければ全体を読む。COPC でない入力には使えない（#899、決定 0232）。マイナーバージョン 104 から */
        public OpenPointcloud getPointcloud() {
            return Json.read(json.get("pointcloud"), OpenPointcloud::of);
        }

        /** {@link #getPointcloud()} を書く。null ならフィールドを除く */
        public OpenRequest withPointcloud(OpenPointcloud value) {
            put("pointcloud", value);
            return this;
        }
    }

    /** COPC の八分木の節を選ぶ条件。pointcloud の op の同じ名前のフィールドと同じ規則で節を選ぶ */
    public static final class OpenPointcloud extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public OpenPointcloud(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static OpenPointcloud of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new OpenPointcloud(json);
        }

        /** 空のオブジェクトから作る */
        public OpenPointcloud() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 節を選ぶ範囲。書かなければ全体 */
        public PointcloudBox getRegion() {
            return Json.read(json.get("region"), PointcloudBox::of);
        }

        /** {@link #getRegion()} を書く。null ならフィールドを除く */
        public OpenPointcloud withRegion(PointcloudBox value) {
            put("region", value);
            return this;
        }

        /** 許容差（点の間隔、メートル）。これより細かい段の節を読まない。書かなければすべての段 */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public OpenPointcloud withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 点の数の上限。節を浅い段から順に数え、範囲にすべて入る節の点の数の和が上限に届いたら、それより後の節を読まない。範囲に一部だけ掛かる節は数えない。書かなければ上限なし */
        public Long getLimit() {
            return Json.read(json.get("limit"), Json::integer);
        }

        /** {@link #getLimit()} を書く。null ならフィールドを除く */
        public OpenPointcloud withLimit(Long value) {
            put("limit", value);
            return this;
        }
    }

    /**
     * IFC の文字列の読み方。auto はファイル内に CP932 の手がかりがあれば読み替える。iso_8859_1 は従来の ISO 8859-1 と Unicode、shift_jis は手がかりなしでも CP932 として読める文字列を読み替える。どの指定も元のバイト列を保つ
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class IfcTextEncoding {
        private IfcTextEncoding() {}

        public static final String AUTO = "auto";

        public static final String ISO_8859_1 = "iso_8859_1";

        public static final String SHIFT_JIS = "shift_jis";
    }

    /** 作った文書 */
    public static final class OpenResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public OpenResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static OpenResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new OpenResult(json);
        }

        /** 空のオブジェクトから作る */
        public OpenResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public OpenResult withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 判定した形式の名前 */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public OpenResult withFormat(String value) {
            put("format", value);
            return this;
        }

        /** 読むのに足りない範囲。あれば文書はまだ作らない。範囲をその名前で zm_push してから、同じ要求をもう一度呼ぶ（決定 0232）。マイナーバージョン 48 から */
        public List<InputRange> getNeeds() {
            return Json.read(json.get("needs"), v0 -> Json.list(v0, InputRange::of));
        }

        /** {@link #getNeeds()} を書く。null ならフィールドを除く */
        public OpenResult withNeeds(List<InputRange> value) {
            put("needs", value);
            return this;
        }

        /** 読み終えたので、close の inputs で捨ててよい範囲の入力。マイナーバージョン 48 から */
        public List<InputRange> getDone() {
            return Json.read(json.get("done"), v0 -> Json.list(v0, InputRange::of));
        }

        /** {@link #getDone()} を書く。null ならフィールドを除く */
        public OpenResult withDone(List<InputRange> value) {
            put("done", value);
            return this;
        }

        /** SXF を ZIP に入れたアーカイブ（P2Z・SFZ）なら、SXF の項目のほかの項目（属性ファイル・画像など）のアーカイブの中の名前。アーカイブの順。apply は、SXF の項目だけを置き換え、ほかの項目を写したアーカイブを書く（#385）。マイナーバージョン 54 から */
        public List<String> getEntries() {
            return Json.read(json.get("entries"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getEntries()} を書く。null ならフィールドを除く */
        public OpenResult withEntries(List<String> value) {
            put("entries", value);
            return this;
        }

        /** open の pointcloud の上限のために、読まなかった節がある。COPC を条件で読んだときだけ書く（#899）。マイナーバージョン 104 から */
        public Boolean getTruncated() {
            return Json.read(json.get("truncated"), Json::bool);
        }

        /** {@link #getTruncated()} を書く。null ならフィールドを除く */
        public OpenResult withTruncated(Boolean value) {
            put("truncated", value);
            return this;
        }
    }

    /** 入力の範囲と、その範囲を渡す入力の名前 */
    public static final class InputRange extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public InputRange(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static InputRange of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new InputRange(json);
        }

        /** 空のオブジェクトから作る */
        public InputRange() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 範囲を渡す入力の名前。&lt;入力の名前&gt;#&lt;start&gt;-&lt;end&gt; */
        public String getInput() {
            return Json.read(json.get("input"), Json::string);
        }

        /** {@link #getInput()} を書く。null ならフィールドを除く */
        public InputRange withInput(String value) {
            put("input", value);
            return this;
        }

        /** 範囲の初め（バイト） */
        public Long getStart() {
            return Json.read(json.get("start"), Json::integer);
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public InputRange withStart(Long value) {
            put("start", value);
            return this;
        }

        /** 範囲の終わり（バイト、含まない） */
        public Long getEnd() {
            return Json.read(json.get("end"), Json::integer);
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public InputRange withEnd(Long value) {
            put("end", value);
            return this;
        }
    }

    /** 文書と入力を捨てる。名指ししたものが 1 つでもなければ、何も捨てない */
    public static final class CloseRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CloseRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CloseRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CloseRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public CloseRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "close");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public CloseRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public CloseRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public CloseRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public CloseRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public CloseRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public CloseRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 捨てる文書の名前 */
        public List<String> getDocs() {
            return Json.read(json.get("docs"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getDocs()} を書く。null ならフィールドを除く */
        public CloseRequest withDocs(List<String> value) {
            put("docs", value);
            return this;
        }

        /** 捨てる入力の名前 */
        public List<String> getInputs() {
            return Json.read(json.get("inputs"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getInputs()} を書く。null ならフィールドを除く */
        public CloseRequest withInputs(List<String> value) {
            put("inputs", value);
            return this;
        }
    }

    /** 捨てたこと。中身はない */
    public static final class CloseResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CloseResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CloseResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CloseResult(json);
        }

        /** 空のオブジェクトから作る */
        public CloseResult() {
            super(new LinkedHashMap<String, Object>());
        }
    }

    /** 診断の文を、カタログから組み立てる（決定 0009） */
    public static final class DescribeRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DescribeRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DescribeRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DescribeRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public DescribeRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "describe");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public DescribeRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public DescribeRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public DescribeRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public DescribeRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public DescribeRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public DescribeRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** カタログの入力の名前。zm_push で渡したもの。書かなければ、code と値をそのまま文にする */
        public String getCatalog() {
            return Json.read(json.get("catalog"), Json::string);
        }

        /** {@link #getCatalog()} を書く。null ならフィールドを除く */
        public DescribeRequest withCatalog(String value) {
            put("catalog", value);
            return this;
        }

        /** 文にする診断。応答で受け取ったもの */
        public List<Diagnostic> getDiagnostics() {
            return Json.read(json.get("diagnostics"), v0 -> Json.list(v0, Diagnostic::of));
        }

        /** {@link #getDiagnostics()} を書く。null ならフィールドを除く */
        public DescribeRequest withDiagnostics(List<Diagnostic> value) {
            put("diagnostics", value);
            return this;
        }
    }

    /** 診断の文 */
    public static final class DescribeResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DescribeResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DescribeResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DescribeResult(json);
        }

        /** 空のオブジェクトから作る */
        public DescribeResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 診断ごとの文。要求の diagnostics と同じ順。カタログにない code は、code と値をそのまま書く */
        public List<String> getTexts() {
            return Json.read(json.get("texts"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getTexts()} を書く。null ならフィールドを除く */
        public DescribeResult withTexts(List<String> value) {
            put("texts", value);
            return this;
        }
    }

    /** 開いた文書を図面モデル（L2、決定 0022）に変換し、その要約を返す。ネイティブと wasm の出力の一致を、適合テストで比べるためにも使う（決定 0007） */
    public static final class DrawingRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DrawingRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DrawingRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DrawingRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public DrawingRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "drawing");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public DrawingRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public DrawingRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public DrawingRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public DrawingRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public DrawingRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public DrawingRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で作ったもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public DrawingRequest withDoc(String value) {
            put("doc", value);
            return this;
        }
    }

    /** 図面モデルの要約。移さなかった図形と値は、診断で返す */
    public static final class DrawingResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DrawingResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DrawingResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DrawingResult(json);
        }

        /** 空のオブジェクトから作る */
        public DrawingResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 文書のハッシュ。open に渡したバイト列から作る。変更の一覧の前提条件に使う（v2: と 32 桁の 16 進、決定 0156） */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public DrawingResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 実寸の空間。モデルの順 */
        public List<SpaceSummary> getSpaces() {
            return Json.read(json.get("spaces"), v0 -> Json.list(v0, SpaceSummary::of));
        }

        /** {@link #getSpaces()} を書く。null ならフィールドを除く */
        public DrawingResult withSpaces(List<SpaceSummary> value) {
            put("spaces", value);
            return this;
        }

        /** 用紙。モデルの順 */
        public List<SheetSummary> getSheets() {
            return Json.read(json.get("sheets"), v0 -> Json.list(v0, SheetSummary::of));
        }

        /** {@link #getSheets()} を書く。null ならフィールドを除く */
        public DrawingResult withSheets(List<SheetSummary> value) {
            put("sheets", value);
            return this;
        }

        /** 文書の点の表し方（marker を持たない点の見え方、決定 0160）。point_style の変更で変える。文書が持たなければ（JWW・SXF）持たない。マイナーバージョン 39 から */
        public PointStyleSummary getPointStyle() {
            return Json.read(json.get("point_style"), PointStyleSummary::of);
        }

        /** {@link #getPointStyle()} を書く。null ならフィールドを除く */
        public DrawingResult withPointStyle(PointStyleSummary value) {
            put("point_style", value);
            return this;
        }

        /** 図面の実寸の空間から地図の座標系への相似の変換。DXF・DWG の GEODATA から読めたときだけ持つ。マイナーバージョン 112 から */
        public Georeference getGeoreference() {
            return Json.read(json.get("georeference"), Georeference::of);
        }

        /** {@link #getGeoreference()} を書く。null ならフィールドを除く */
        public DrawingResult withGeoreference(Georeference value) {
            put("georeference", value);
            return this;
        }
    }

    /** 図面の実寸から地図の東・北・高さ（m）への相似の変換。東は scale * (x_axis_abscissa * x - x_axis_ordinate * y) + eastings、北は scale * (x_axis_ordinate * x + x_axis_abscissa * y) + northings、高さは scale * z + orthogonal_height */
    public static final class MapConversion extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public MapConversion(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static MapConversion of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new MapConversion(json);
        }

        /** 空のオブジェクトから作る */
        public MapConversion() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 東への移動（m） */
        public Double getEastings() {
            return Json.read(json.get("eastings"), Json::number);
        }

        /** {@link #getEastings()} を書く。null ならフィールドを除く */
        public MapConversion withEastings(Double value) {
            put("eastings", value);
            return this;
        }

        /** 北への移動（m） */
        public Double getNorthings() {
            return Json.read(json.get("northings"), Json::number);
        }

        /** {@link #getNorthings()} を書く。null ならフィールドを除く */
        public MapConversion withNorthings(Double value) {
            put("northings", value);
            return this;
        }

        /** 高さへの移動（m） */
        public Double getOrthogonalHeight() {
            return Json.read(json.get("orthogonal_height"), Json::number);
        }

        /** {@link #getOrthogonalHeight()} を書く。null ならフィールドを除く */
        public MapConversion withOrthogonalHeight(Double value) {
            put("orthogonal_height", value);
            return this;
        }

        /** 図面の X 軸の東方向の単位ベクトル成分 */
        public Double getXAxisAbscissa() {
            return Json.read(json.get("x_axis_abscissa"), Json::number);
        }

        /** {@link #getXAxisAbscissa()} を書く。null ならフィールドを除く */
        public MapConversion withXAxisAbscissa(Double value) {
            put("x_axis_abscissa", value);
            return this;
        }

        /** 図面の X 軸の北方向の単位ベクトル成分 */
        public Double getXAxisOrdinate() {
            return Json.read(json.get("x_axis_ordinate"), Json::number);
        }

        /** {@link #getXAxisOrdinate()} を書く。null ならフィールドを除く */
        public MapConversion withXAxisOrdinate(Double value) {
            put("x_axis_ordinate", value);
            return this;
        }

        /** 図面の 1 単位あたりの地図のメートル数 */
        public Double getScale() {
            return Json.read(json.get("scale"), Json::number);
        }

        /** {@link #getScale()} を書く。null ならフィールドを除く */
        public MapConversion withScale(Double value) {
            put("scale", value);
            return this;
        }
    }

    /** 地図の座標系と、図面の実寸から地図への相似の変換 */
    public static final class Georeference extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Georeference(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Georeference of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Georeference(json);
        }

        /** 空のオブジェクトから作る */
        public Georeference() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 地図の座標系の EPSG のコード */
        public Long getCrs() {
            return Json.read(json.get("crs"), Json::integer);
        }

        /** {@link #getCrs()} を書く。null ならフィールドを除く */
        public Georeference withCrs(Long value) {
            put("crs", value);
            return this;
        }

        /** 図面の実寸から地図への相似の変換 */
        public MapConversion getConversion() {
            return Json.read(json.get("conversion"), MapConversion::of);
        }

        /** {@link #getConversion()} を書く。null ならフィールドを除く */
        public Georeference withConversion(MapConversion value) {
            put("conversion", value);
            return this;
        }
    }

    /** 地図の投影座標（m）。東（easting）と北（northing）を名前で分ける */
    public static final class MapPoint2 extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public MapPoint2(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static MapPoint2 of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new MapPoint2(json);
        }

        /** 空のオブジェクトから作る */
        public MapPoint2() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 東方向の座標（m。平面直角座標系の Y） */
        public Double getEasting() {
            return Json.read(json.get("easting"), Json::number);
        }

        /** {@link #getEasting()} を書く。null ならフィールドを除く */
        public MapPoint2 withEasting(Double value) {
            put("easting", value);
            return this;
        }

        /** 北方向の座標（m。平面直角座標系の X） */
        public Double getNorthing() {
            return Json.read(json.get("northing"), Json::number);
        }

        /** {@link #getNorthing()} を書く。null ならフィールドを除く */
        public MapPoint2 withNorthing(Double value) {
            put("northing", value);
            return this;
        }
    }

    /** 図面の実寸の点と、対応する地図の投影座標の組 */
    public static final class GeoreferenceControlPoint extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public GeoreferenceControlPoint(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static GeoreferenceControlPoint of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new GeoreferenceControlPoint(json);
        }

        /** 空のオブジェクトから作る */
        public GeoreferenceControlPoint() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 図面の実寸の点 */
        public Point2 getDrawing() {
            return Json.read(json.get("drawing"), Point2::of);
        }

        /** {@link #getDrawing()} を書く。null ならフィールドを除く */
        public GeoreferenceControlPoint withDrawing(Point2 value) {
            put("drawing", value);
            return this;
        }

        /** 対応する地図の投影座標（m） */
        public MapPoint2 getMap() {
            return Json.read(json.get("map"), MapPoint2::of);
        }

        /** {@link #getMap()} を書く。null ならフィールドを除く */
        public GeoreferenceControlPoint withMap(MapPoint2 value) {
            put("map", value);
            return this;
        }
    }

    /** 開いた図面の GEODATA、または対応点と地図の平面直角座標系から、図面の実寸から地図への相似の変換を求め、必要なら図面の点を地図の座標へ写す。マイナーバージョン 112 から */
    public static final class GeoreferenceRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public GeoreferenceRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static GeoreferenceRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new GeoreferenceRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public GeoreferenceRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "georeference");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public GeoreferenceRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public GeoreferenceRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public GeoreferenceRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public GeoreferenceRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public GeoreferenceRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public GeoreferenceRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 開いた図面の文書の名前。GEODATA から変換を読むときに渡し、crs・control_points と一緒には渡せない */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public GeoreferenceRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** doc に期待する元の文書のハッシュ。doc と一緒にだけ渡せる */
        public String getExpectedHash() {
            return Json.read(json.get("expected_hash"), Json::string);
        }

        /** {@link #getExpectedHash()} を書く。null ならフィールドを除く */
        public GeoreferenceRequest withExpectedHash(String value) {
            put("expected_hash", value);
            return this;
        }

        /** 対応点の地図の平面直角座標系の EPSG のコード（6669〜6687・2443〜2461・30161〜30179）。control_points と一緒に渡す */
        public Long getCrs() {
            return Json.read(json.get("crs"), Json::integer);
        }

        /** {@link #getCrs()} を書く。null ならフィールドを除く */
        public GeoreferenceRequest withCrs(Long value) {
            put("crs", value);
            return this;
        }

        /** 図面の実寸の点と地図の投影座標の組（2 組以上）。最小二乗で相似の変換を求める */
        public List<GeoreferenceControlPoint> getControlPoints() {
            return Json.read(json.get("control_points"), v0 -> Json.list(v0, GeoreferenceControlPoint::of));
        }

        /** {@link #getControlPoints()} を書く。null ならフィールドを除く */
        public GeoreferenceRequest withControlPoints(List<GeoreferenceControlPoint> value) {
            put("control_points", value);
            return this;
        }

        /** 求めた変換で地図へ写す図面の実寸の点 */
        public List<Point2> getPoints() {
            return Json.read(json.get("points"), v0 -> Json.list(v0, Point2::of));
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public GeoreferenceRequest withPoints(List<Point2> value) {
            put("points", value);
            return this;
        }
    }

    /** 図面の実寸から地図への相似の変換と、対応点の残差・写した地図の点 */
    public static final class GeoreferenceResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public GeoreferenceResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static GeoreferenceResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new GeoreferenceResult(json);
        }

        /** 空のオブジェクトから作る */
        public GeoreferenceResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** doc を渡したときの元の文書のハッシュ */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public GeoreferenceResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 地図の座標系と、図面の実寸から地図への相似の変換。doc の GEODATA から作れなかったときは持たない */
        public Georeference getGeoreference() {
            return Json.read(json.get("georeference"), Georeference::of);
        }

        /** {@link #getGeoreference()} を書く。null ならフィールドを除く */
        public GeoreferenceResult withGeoreference(Georeference value) {
            put("georeference", value);
            return this;
        }

        /** control_points の組ごとの残差（渡した地図の点から、変換で写した図面の点を引いた投影座標。m）。渡した組の順 */
        public List<MapPoint2> getResiduals() {
            return Json.read(json.get("residuals"), v0 -> Json.list(v0, MapPoint2::of));
        }

        /** {@link #getResiduals()} を書く。null ならフィールドを除く */
        public GeoreferenceResult withResiduals(List<MapPoint2> value) {
            put("residuals", value);
            return this;
        }

        /** points を変換で地図へ写した投影座標（m）。変換が作れなかったときは持たない */
        public List<MapPoint2> getMapped() {
            return Json.read(json.get("mapped"), v0 -> Json.list(v0, MapPoint2::of));
        }

        /** {@link #getMapped()} を書く。null ならフィールドを除く */
        public GeoreferenceResult withMapped(List<MapPoint2> value) {
            put("mapped", value);
            return this;
        }
    }

    /** 2 次元の座標 */
    public static final class Point2 extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Point2(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Point2 of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Point2(json);
        }

        /** 空のオブジェクトから作る */
        public Point2() {
            super(new LinkedHashMap<String, Object>());
        }

        /** X 座標 */
        public Double getX() {
            return Json.read(json.get("x"), Json::number);
        }

        /** {@link #getX()} を書く。null ならフィールドを除く */
        public Point2 withX(Double value) {
            put("x", value);
            return this;
        }

        /** Y 座標 */
        public Double getY() {
            return Json.read(json.get("y"), Json::number);
        }

        /** {@link #getY()} を書く。null ならフィールドを除く */
        public Point2 withY(Double value) {
            put("y", value);
            return this;
        }
    }

    /** 原点と相対座標を分けた点。両成分の正確な和を位置とし、先に足して丸めない。座標の単位は使う所に従う（measure_distance では用紙の mm、measure では from の空間か用紙の単位） */
    public static final class SplitPoint2 extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SplitPoint2(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SplitPoint2 of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SplitPoint2(json);
        }

        /** 空のオブジェクトから作る */
        public SplitPoint2() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 用紙の原点 */
        public Point2 getOrigin() {
            return Json.read(json.get("origin"), Point2::of);
        }

        /** {@link #getOrigin()} を書く。null ならフィールドを除く */
        public SplitPoint2 withOrigin(Point2 value) {
            put("origin", value);
            return this;
        }

        /** 原点からの相対座標 */
        public Point2 getOffset() {
            return Json.read(json.get("offset"), Point2::of);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public SplitPoint2 withOffset(Point2 value) {
            put("offset", value);
            return this;
        }
    }

    /** 用紙の閉じた矩形で使う距離の校正。重なる領域は ID で明示的に選ぶ。マイナーバージョン 68 から */
    public static final class CalibrationItem extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CalibrationItem(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CalibrationItem of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CalibrationItem(json);
        }

        /** 空のオブジェクトから作る */
        public CalibrationItem() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 文書内で重複しない校正の ID */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public CalibrationItem withId(String value) {
            put("id", value);
            return this;
        }

        /** 元の校正の名前。翻訳しない。なければ持たない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public CalibrationItem withName(String value) {
            put("name", value);
            return this;
        }

        /** 校正を使える公開用紙の ID。drawing が返すもの */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public CalibrationItem withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 用紙の mm の閉じた矩形。[X の最小, Y の最小, X の最大, Y の最大] の 4 値で、幅と高さは正 */
        public List<Double> getBounds() {
            return Json.read(json.get("bounds"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getBounds()} を書く。null ならフィールドを除く */
        public CalibrationItem withBounds(List<Double> value) {
            put("bounds", value);
            return this;
        }

        /** 用紙の mm の変位から校正単位の変位へ写す行優先の 2×2 行列。[a, b, c, d] の 4 値で、[dx, dy] を [a*dx+b*dy, c*dx+d*dy] に写す */
        public List<Double> getMatrix() {
            return Json.read(json.get("matrix"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getMatrix()} を書く。null ならフィールドを除く */
        public CalibrationItem withMatrix(List<Double> value) {
            put("matrix", value);
            return this;
        }

        /** 校正後の長さの単位。ラベルだけから推定しない */
        public String getUnit() {
            return Json.read(json.get("unit"), Json::string);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public CalibrationItem withUnit(String value) {
            put("unit", value);
            return this;
        }

        /** 元の単位ラベル。未知の単位でも原文を保つ */
        public String getUnitLabel() {
            return Json.read(json.get("unit_label"), Json::string);
        }

        /** {@link #getUnitLabel()} を書く。null ならフィールドを除く */
        public CalibrationItem withUnitLabel(String value) {
            put("unit_label", value);
            return this;
        }

        /** 元の形式のレコード */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public CalibrationItem withSource(Source value) {
            put("source", value);
            return this;
        }
    }

    /** 開いた文書を図面モデルに変換し、用紙の距離の校正をモデルの順に返す。マイナーバージョン 68 から */
    public static final class CalibrationsRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CalibrationsRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CalibrationsRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CalibrationsRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public CalibrationsRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "calibrations");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public CalibrationsRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public CalibrationsRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public CalibrationsRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public CalibrationsRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public CalibrationsRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public CalibrationsRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で作ったもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public CalibrationsRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 公開用紙の ID。drawing が返すもの。書けばその用紙の校正だけを返し、書かなければすべての校正を返す */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public CalibrationsRequest withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 返す最初の校正の位置。from で絞った後の位置で、前の応答の next_offset を渡す。書かなければ 0 */
        public Long getOffset() {
            return Json.read(json.get("offset"), Json::integer);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public CalibrationsRequest withOffset(Long value) {
            put("offset", value);
            return this;
        }

        /** 返す校正の数の上限。書かなければ 1000 */
        public Long getLimit() {
            return Json.read(json.get("limit"), Json::integer);
        }

        /** {@link #getLimit()} を書く。null ならフィールドを除く */
        public CalibrationsRequest withLimit(Long value) {
            put("limit", value);
            return this;
        }

        /** 期待する元の文書のハッシュ。open に渡したバイト列のハッシュと照合する。図面モデルへ変換した ZMDR 自身のハッシュではない */
        public String getExpectedHash() {
            return Json.read(json.get("expected_hash"), Json::string);
        }

        /** {@link #getExpectedHash()} を書く。null ならフィールドを除く */
        public CalibrationsRequest withExpectedHash(String value) {
            put("expected_hash", value);
            return this;
        }
    }

    /** 距離の校正の一覧の一部 */
    public static final class CalibrationsResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CalibrationsResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CalibrationsResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CalibrationsResult(json);
        }

        /** 空のオブジェクトから作る */
        public CalibrationsResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の文書のハッシュ。ZMDR から開いたときは、埋め込まれた元の文書のハッシュ（Source.hash） */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public CalibrationsResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** from で絞った一覧の offset から limit 個までの校正 */
        public List<CalibrationItem> getItems() {
            return Json.read(json.get("items"), v0 -> Json.list(v0, CalibrationItem::of));
        }

        /** {@link #getItems()} を書く。null ならフィールドを除く */
        public CalibrationsResult withItems(List<CalibrationItem> value) {
            put("items", value);
            return this;
        }

        /** from で絞った後の校正の総数 */
        public Long getTotal() {
            return Json.read(json.get("total"), Json::integer);
        }

        /** {@link #getTotal()} を書く。null ならフィールドを除く */
        public CalibrationsResult withTotal(Long value) {
            put("total", value);
            return this;
        }

        /** 続きの最初の校正の位置。続きがなければ持たない */
        public Long getNextOffset() {
            return Json.read(json.get("next_offset"), Json::integer);
        }

        /** {@link #getNextOffset()} を書く。null ならフィールドを除く */
        public CalibrationsResult withNextOffset(Long value) {
            put("next_offset", value);
            return this;
        }
    }

    /** 用紙と校正を明示的に選び、始点と終点の校正後の距離を求める。両点は校正の閉領域内にある必要がある。マイナーバージョン 68 から */
    public static final class MeasureDistanceRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public MeasureDistanceRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static MeasureDistanceRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new MeasureDistanceRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public MeasureDistanceRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "measure_distance");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public MeasureDistanceRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public MeasureDistanceRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public MeasureDistanceRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public MeasureDistanceRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public MeasureDistanceRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public MeasureDistanceRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で作ったもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public MeasureDistanceRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 公開用紙の ID。drawing が返すもので、選んだ校正と同じ用紙 */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public MeasureDistanceRequest withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 使う校正の ID。calibrations が返すもの */
        public String getCalibration() {
            return Json.read(json.get("calibration"), Json::string);
        }

        /** {@link #getCalibration()} を書く。null ならフィールドを除く */
        public MeasureDistanceRequest withCalibration(String value) {
            put("calibration", value);
            return this;
        }

        /** 始点。原点と相対座標を分けた用紙の mm の点 */
        public SplitPoint2 getStart() {
            return Json.read(json.get("start"), SplitPoint2::of);
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public MeasureDistanceRequest withStart(SplitPoint2 value) {
            put("start", value);
            return this;
        }

        /** 終点。原点と相対座標を分けた用紙の mm の点 */
        public SplitPoint2 getEnd() {
            return Json.read(json.get("end"), SplitPoint2::of);
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public MeasureDistanceRequest withEnd(SplitPoint2 value) {
            put("end", value);
            return this;
        }

        /** 期待する元の文書のハッシュ。open に渡したバイト列のハッシュと照合する。図面モデルへ変換した ZMDR 自身のハッシュではない */
        public String getExpectedHash() {
            return Json.read(json.get("expected_hash"), Json::string);
        }

        /** {@link #getExpectedHash()} を書く。null ならフィールドを除く */
        public MeasureDistanceRequest withExpectedHash(String value) {
            put("expected_hash", value);
            return this;
        }
    }

    /** 選んだ用紙と校正による距離 */
    public static final class MeasureDistanceResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public MeasureDistanceResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static MeasureDistanceResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new MeasureDistanceResult(json);
        }

        /** 空のオブジェクトから作る */
        public MeasureDistanceResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の文書のハッシュ。ZMDR から開いたときは、埋め込まれた元の文書のハッシュ（Source.hash） */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public MeasureDistanceResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 計測した公開用紙の ID */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public MeasureDistanceResult withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 使った校正の ID */
        public String getCalibration() {
            return Json.read(json.get("calibration"), Json::string);
        }

        /** {@link #getCalibration()} を書く。null ならフィールドを除く */
        public MeasureDistanceResult withCalibration(String value) {
            put("calibration", value);
            return this;
        }

        /** 校正後の距離。unit と unit_label が示す単位 */
        public Double getDistance() {
            return Json.read(json.get("distance"), Json::number);
        }

        /** {@link #getDistance()} を書く。null ならフィールドを除く */
        public MeasureDistanceResult withDistance(Double value) {
            put("distance", value);
            return this;
        }

        /** 校正後の長さの単位 */
        public String getUnit() {
            return Json.read(json.get("unit"), Json::string);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public MeasureDistanceResult withUnit(String value) {
            put("unit", value);
            return this;
        }

        /** 元の単位ラベル。未知の単位でも原文を保つ */
        public String getUnitLabel() {
            return Json.read(json.get("unit_label"), Json::string);
        }

        /** {@link #getUnitLabel()} を書く。null ならフィールドを除く */
        public MeasureDistanceResult withUnitLabel(String value) {
            put("unit_label", value);
            return this;
        }
    }

    /** モデル空間の要素の長さ・周長・面積、2 要素または点の間の最短距離を測る。線幅と表示用の変換は含めない */
    public static final class MeasureRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public MeasureRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static MeasureRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new MeasureRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public MeasureRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "measure");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public MeasureRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public MeasureRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public MeasureRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public MeasureRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public MeasureRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public MeasureRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 開いた文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public MeasureRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 実寸の空間の公開 ID。記号定義の空間は対象外。マイナーバージョン 102 から、distance で両方の対象が点なら公開用紙の ID も使え、校正しない用紙の座標の距離を返す */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public MeasureRequest withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 求める値 */
        public String getQuantity() {
            return Json.read(json.get("quantity"), Json::string);
        }

        /** {@link #getQuantity()} を書く。null ならフィールドを除く */
        public MeasureRequest withQuantity(String value) {
            put("quantity", value);
            return this;
        }

        /** 計測する要素または点 */
        public MeasureTarget getFirst() {
            return Json.read(json.get("first"), MeasureTarget::of);
        }

        /** {@link #getFirst()} を書く。null ならフィールドを除く */
        public MeasureRequest withFirst(MeasureTarget value) {
            put("first", value);
            return this;
        }

        /** 最短距離のもう一方の要素または点。distance のときだけ必須 */
        public MeasureTarget getSecond() {
            return Json.read(json.get("second"), MeasureTarget::of);
        }

        /** {@link #getSecond()} を書く。null ならフィールドを除く */
        public MeasureRequest withSecond(MeasureTarget value) {
            put("second", value);
            return this;
        }

        /** 近似する曲線の分割で目標にする弦の誤差。空間の長さの単位で正の値。既定は 0.001。計測した長さ・面積・距離の誤差上限ではない */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public MeasureRequest withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 期待する元の文書のハッシュ。open の元のバイト列のハッシュと照合する */
        public String getExpectedHash() {
            return Json.read(json.get("expected_hash"), Json::string);
        }

        /** {@link #getExpectedHash()} を書く。null ならフィールドを除く */
        public MeasureRequest withExpectedHash(String value) {
            put("expected_hash", value);
            return this;
        }
    }

    /**
     * 長さ、閉じた経路の周長、向き付き線積分の絶対値の面積、境界間の最短距離。面積は自己交差を塗り規則で統合しない
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class MeasureQuantity {
        private MeasureQuantity() {}

        public static final String LENGTH = "length";

        public static final String PERIMETER = "perimeter";

        public static final String AREA = "area";

        public static final String DISTANCE = "distance";
    }

    /** 同じモデル空間内の要素または座標 */
    public static final class MeasureTarget extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public MeasureTarget(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static MeasureTarget of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new MeasureTarget(json);
        }

        /** kind が element の形なら、そのビュー。違えば null */
        public MeasureElement asMeasureElement() {
            return "element".equals(json.get("kind")) ? new MeasureElement(json) : null;
        }

        /** kind が point の形なら、そのビュー。違えば null */
        public MeasurePoint asMeasurePoint() {
            return "point".equals(json.get("kind")) ? new MeasurePoint(json) : null;
        }

        /** kind が split_point の形なら、そのビュー。違えば null */
        public MeasureSplitPoint asMeasureSplitPoint() {
            return "split_point".equals(json.get("kind")) ? new MeasureSplitPoint(json) : null;
        }
    }

    /** 計測する要素。元の公開 ID を使う */
    public static final class MeasureElement extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public MeasureElement(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static MeasureElement of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new MeasureElement(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public MeasureElement() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "element");
        }

        /** 対象の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public MeasureElement withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 同じ空間の entities が返した要素の ID */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public MeasureElement withId(String value) {
            put("id", value);
            return this;
        }
    }

    /** 距離の計測で使う空間の座標 */
    public static final class MeasurePoint extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public MeasurePoint(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static MeasurePoint of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new MeasurePoint(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public MeasurePoint() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "point");
        }

        /** 対象の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public MeasurePoint withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 空間の長さの単位の点 */
        public Point2 getPosition() {
            return Json.read(json.get("position"), Point2::of);
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public MeasurePoint withPosition(Point2 value) {
            put("position", value);
            return this;
        }
    }

    /** 距離の計測で使う、原点と相対座標を分けた座標。distance で、もう一方も点のときだけ使える。マイナーバージョン 102 から */
    public static final class MeasureSplitPoint extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public MeasureSplitPoint(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static MeasureSplitPoint of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new MeasureSplitPoint(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public MeasureSplitPoint() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "split_point");
        }

        /** 対象の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public MeasureSplitPoint withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 原点と相対座標を分けた点。成分ごとの差を正確に求めてから一度だけ丸める */
        public SplitPoint2 getPosition() {
            return Json.read(json.get("position"), SplitPoint2::of);
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public MeasureSplitPoint withPosition(SplitPoint2 value) {
            put("position", value);
            return this;
        }
    }

    /** 要素から求めた計測値。近似値かどうか、単位と出所の空間を明示する */
    public static final class MeasureResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public MeasureResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static MeasureResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new MeasureResult(json);
        }

        /** 空のオブジェクトから作る */
        public MeasureResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の文書のハッシュ */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public MeasureResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 計測した実寸の空間の公開 ID */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public MeasureResult withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 求めた値の種類 */
        public String getQuantity() {
            return Json.read(json.get("quantity"), Json::string);
        }

        /** {@link #getQuantity()} を書く。null ならフィールドを除く */
        public MeasureResult withQuantity(String value) {
            put("quantity", value);
            return this;
        }

        /** 計測値。0 以上の有限値 */
        public Double getValue() {
            return Json.read(json.get("value"), Json::number);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public MeasureResult withValue(Double value) {
            put("value", value);
            return this;
        }

        /** 空間の長さの単位。不明な単位を補わない。from が用紙なら用紙の mm */
        public String getUnit() {
            return Json.read(json.get("unit"), Json::string);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public MeasureResult withUnit(String value) {
            put("unit", value);
            return this;
        }

        /** from が用紙で、value が校正しない用紙の座標の距離なら true。実寸ではない。実寸の空間では返さない。マイナーバージョン 102 から */
        public Boolean getSheet() {
            return Json.read(json.get("sheet"), Json::bool);
        }

        /** {@link #getSheet()} を書く。null ならフィールドを除く */
        public MeasureResult withSheet(Boolean value) {
            put("sheet", value);
            return this;
        }

        /** 単位の次数。長さと距離は 1、面積は 2 */
        public Long getUnitPower() {
            return Json.read(json.get("unit_power"), Json::integer);
        }

        /** {@link #getUnitPower()} を書く。null ならフィールドを除く */
        public MeasureResult withUnitPower(Long value) {
            put("unit_power", value);
            return this;
        }

        /** 計測に曲線の折れ線近似を使った。浮動小数の丸めとは区別する */
        public Boolean getApproximate() {
            return Json.read(json.get("approximate"), Json::bool);
        }

        /** {@link #getApproximate()} を書く。null ならフィールドを除く */
        public MeasureResult withApproximate(Boolean value) {
            put("approximate", value);
            return this;
        }

        /** 指定した、または既定の分割の目標。近似しないときも返す */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public MeasureResult withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 最短距離を作る最初の対象上の点。distance のときだけ返す。split_point なら原点と相対座標の和を丸めた点 */
        public Point2 getNearestFirst() {
            return Json.read(json.get("nearest_first"), Point2::of);
        }

        /** {@link #getNearestFirst()} を書く。null ならフィールドを除く */
        public MeasureResult withNearestFirst(Point2 value) {
            put("nearest_first", value);
            return this;
        }

        /** 最短距離を作るもう一方の対象上の点。近似した対象では折れ線上の点 */
        public Point2 getNearestSecond() {
            return Json.read(json.get("nearest_second"), Point2::of);
        }

        /** {@link #getNearestSecond()} を書く。null ならフィールドを除く */
        public MeasureResult withNearestSecond(Point2 value) {
            put("nearest_second", value);
            return this;
        }
    }

    /** 同じ実寸の空間の 2 要素の交点・接点・重なりを求める。文書を変更しない。マイナーバージョン 90 から */
    public static final class IntersectRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public IntersectRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static IntersectRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new IntersectRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public IntersectRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "intersect");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public IntersectRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public IntersectRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public IntersectRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public IntersectRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public IntersectRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public IntersectRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 開いた文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public IntersectRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 実寸の空間の公開 ID。用紙と記号定義の空間は対象外 */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public IntersectRequest withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 交わりを求める要素 */
        public MeasureElement getFirst() {
            return Json.read(json.get("first"), MeasureElement::of);
        }

        /** {@link #getFirst()} を書く。null ならフィールドを除く */
        public IntersectRequest withFirst(MeasureElement value) {
            put("first", value);
            return this;
        }

        /** 交わりを求めるもう一方の要素。first と異なる ID */
        public MeasureElement getSecond() {
            return Json.read(json.get("second"), MeasureElement::of);
        }

        /** {@link #getSecond()} を書く。null ならフィールドを除く */
        public IntersectRequest withSecond(MeasureElement value) {
            put("second", value);
            return this;
        }

        /** 許容差。空間の長さの単位で正の値。既定は 0.001。整数格子の間隔はこの 1/4 で、近似する曲線の分割の目標にも使う */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public IntersectRequest withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 期待する元の文書のハッシュ。open の元のバイト列のハッシュと照合する */
        public String getExpectedHash() {
            return Json.read(json.get("expected_hash"), Json::string);
        }

        /** {@link #getExpectedHash()} を書く。null ならフィールドを除く */
        public IntersectRequest withExpectedHash(String value) {
            put("expected_hash", value);
            return this;
        }
    }

    /** 交点または接点。格子点の座標 */
    public static final class IntersectionPoint extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public IntersectionPoint(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static IntersectionPoint of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new IntersectionPoint(json);
        }

        /** 空のオブジェクトから作る */
        public IntersectionPoint() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 空間の長さの単位の点 */
        public Point2 getPosition() {
            return Json.read(json.get("position"), Point2::of);
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public IntersectionPoint withPosition(Point2 value) {
            put("position", value);
            return this;
        }

        /** 接点。同じ格子点にまとめたすべての交わりが接するときだけ真 */
        public Boolean getTangent() {
            return Json.read(json.get("tangent"), Json::bool);
        }

        /** {@link #getTangent()} を書く。null ならフィールドを除く */
        public IntersectionPoint withTangent(Boolean value) {
            put("tangent", value);
            return this;
        }

        /** 正確な交点が格子点でなく、近い格子点へ丸めた。まとめたすべての交わりが丸めたときだけ真 */
        public Boolean getRounded() {
            return Json.read(json.get("rounded"), Json::bool);
        }

        /** {@link #getRounded()} を書く。null ならフィールドを除く */
        public IntersectionPoint withRounded(Boolean value) {
            put("rounded", value);
            return this;
        }
    }

    /**
     * 重なりの形。segment は線分、arc は反時計回りの円弧、circle は円全体
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class IntersectionOverlapKind {
        private IntersectionOverlapKind() {}

        public static final String SEGMENT = "segment";

        public static final String ARC = "arc";

        public static final String CIRCLE = "circle";
    }

    /** 2 要素が長さを持って重なる区間。区間の組ごとに返し、つながる区間をつながない */
    public static final class IntersectionOverlap extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public IntersectionOverlap(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static IntersectionOverlap of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new IntersectionOverlap(json);
        }

        /** 空のオブジェクトから作る */
        public IntersectionOverlap() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 重なりの形 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public IntersectionOverlap withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 始点。segment は X、Y の辞書順で小さい端、arc は反時計回りの始点。circle では持たない */
        public Point2 getStart() {
            return Json.read(json.get("start"), Point2::of);
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public IntersectionOverlap withStart(Point2 value) {
            put("start", value);
            return this;
        }

        /** 終点。circle では持たない */
        public Point2 getEnd() {
            return Json.read(json.get("end"), Point2::of);
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public IntersectionOverlap withEnd(Point2 value) {
            put("end", value);
            return this;
        }

        /** 円弧と円の中心。segment では持たない */
        public Point2 getCenter() {
            return Json.read(json.get("center"), Point2::of);
        }

        /** {@link #getCenter()} を書く。null ならフィールドを除く */
        public IntersectionOverlap withCenter(Point2 value) {
            put("center", value);
            return this;
        }

        /** 円弧と円の格子上の半径。segment では持たない */
        public Double getRadius() {
            return Json.read(json.get("radius"), Json::number);
        }

        /** {@link #getRadius()} を書く。null ならフィールドを除く */
        public IntersectionOverlap withRadius(Double value) {
            put("radius", value);
            return this;
        }
    }

    /** 2 要素の交わり。first と second を入れ替えても同じ結果を返す */
    public static final class IntersectResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public IntersectResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static IntersectResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new IntersectResult(json);
        }

        /** 空のオブジェクトから作る */
        public IntersectResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の文書のハッシュ */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public IntersectResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 求めた実寸の空間の公開 ID */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public IntersectResult withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 空間の長さの単位。不明な単位を補わない */
        public String getUnit() {
            return Json.read(json.get("unit"), Json::string);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public IntersectResult withUnit(String value) {
            put("unit", value);
            return this;
        }

        /** 指定した、または既定の許容差 */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public IntersectResult withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 曲線を折れ線に近似した要素がある */
        public Boolean getApproximate() {
            return Json.read(json.get("approximate"), Json::bool);
        }

        /** {@link #getApproximate()} を書く。null ならフィールドを除く */
        public IntersectResult withApproximate(Boolean value) {
            put("approximate", value);
            return this;
        }

        /** 交点と接点。格子点の X、Y の辞書順。重なりの端点と同じ点は含めない */
        public List<IntersectionPoint> getPoints() {
            return Json.read(json.get("points"), v0 -> Json.list(v0, IntersectionPoint::of));
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public IntersectResult withPoints(List<IntersectionPoint> value) {
            put("points", value);
            return this;
        }

        /** 重なり。形・座標の順 */
        public List<IntersectionOverlap> getOverlaps() {
            return Json.read(json.get("overlaps"), v0 -> Json.list(v0, IntersectionOverlap::of));
        }

        /** {@link #getOverlaps()} を書く。null ならフィールドを除く */
        public IntersectResult withOverlaps(List<IntersectionOverlap> value) {
            put("overlaps", value);
            return this;
        }
    }

    /** 同じ実寸の空間の要素の線が囲む閉領域を検出する、または閉じた要素どうしの和・積・差・排他的論理和を求める。文書を変更しない。マイナーバージョン 91 から */
    public static final class RegionsRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RegionsRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RegionsRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RegionsRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public RegionsRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "regions");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public RegionsRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public RegionsRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public RegionsRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public RegionsRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public RegionsRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public RegionsRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 開いた文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public RegionsRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 実寸の空間の公開 ID。用紙と記号定義の空間は対象外 */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public RegionsRequest withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 求め方 */
        public String getOperation() {
            return Json.read(json.get("operation"), Json::string);
        }

        /** {@link #getOperation()} を書く。null ならフィールドを除く */
        public RegionsRequest withOperation(String value) {
            put("operation", value);
            return this;
        }

        /** detect では線で面を囲む要素、ほかでは集合演算の左側の閉じた要素。1 つ以上で、同じ ID を繰り返さない */
        public List<MeasureElement> getSubject() {
            return Json.read(json.get("subject"), v0 -> Json.list(v0, MeasureElement::of));
        }

        /** {@link #getSubject()} を書く。null ならフィールドを除く */
        public RegionsRequest withSubject(List<MeasureElement> value) {
            put("subject", value);
            return this;
        }

        /** 集合演算の右側の閉じた要素。書かなければ空。detect では書かない。同じ ID を繰り返さない */
        public List<MeasureElement> getClip() {
            return Json.read(json.get("clip"), v0 -> Json.list(v0, MeasureElement::of));
        }

        /** {@link #getClip()} を書く。null ならフィールドを除く */
        public RegionsRequest withClip(List<MeasureElement> value) {
            put("clip", value);
            return this;
        }

        /** 閉じた要素の内部を決める規則。書かなければ even_odd。detect では書かない */
        public String getFill() {
            return Json.read(json.get("fill"), Json::string);
        }

        /** {@link #getFill()} を書く。null ならフィールドを除く */
        public RegionsRequest withFill(String value) {
            put("fill", value);
            return this;
        }

        /** 許容差。空間の長さの単位で正の値。既定は 0.001。整数格子の間隔はこの 1/4 で、円弧を弦に分ける目標にも使う */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public RegionsRequest withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 期待する元の文書のハッシュ。open の元のバイト列のハッシュと照合する */
        public String getExpectedHash() {
            return Json.read(json.get("expected_hash"), Json::string);
        }

        /** {@link #getExpectedHash()} を書く。null ならフィールドを除く */
        public RegionsRequest withExpectedHash(String value) {
            put("expected_hash", value);
            return this;
        }
    }

    /**
     * 閉領域の求め方。detect は subject の線が囲むすべての有限の面、union・intersection・difference・xor は subject と clip の和・積・差（subject から clip を除く）・排他的論理和
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class RegionOperation {
        private RegionOperation() {}

        public static final String DETECT = "detect";

        public static final String UNION = "union";

        public static final String INTERSECTION = "intersection";

        public static final String DIFFERENCE = "difference";

        public static final String XOR = "xor";
    }

    /**
     * 閉じた要素の内部を決める規則。even_odd は境界を横切る回数が奇数の部分、non_zero は符号を付けた周回数が 0 でない部分
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class RegionFill {
        private RegionFill() {}

        public static final String EVEN_ODD = "even_odd";

        public static final String NON_ZERO = "non_zero";
    }

    /** 外周と穴で表した閉領域。最後の点から最初の点へ閉じる */
    public static final class ClosedRegion extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ClosedRegion(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ClosedRegion of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ClosedRegion(json);
        }

        /** 空のオブジェクトから作る */
        public ClosedRegion() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 反時計回りの外周。格子点の座標で、辞書順で最小の点から始める */
        public List<Point2> getOuter() {
            return Json.read(json.get("outer"), v0 -> Json.list(v0, Point2::of));
        }

        /** {@link #getOuter()} を書く。null ならフィールドを除く */
        public ClosedRegion withOuter(List<Point2> value) {
            put("outer", value);
            return this;
        }

        /** 時計回りの穴。輪郭の辞書順 */
        public List<List<Point2>> getHoles() {
            return Json.read(json.get("holes"), v0 -> Json.list(v0, v1 -> Json.list(v1, Point2::of)));
        }

        /** {@link #getHoles()} を書く。null ならフィールドを除く */
        public ClosedRegion withHoles(List<List<Point2>> value) {
            put("holes", value);
            return this;
        }

        /** 外周から穴を除いた面積。空間の長さの単位の 2 乗 */
        public Double getArea() {
            return Json.read(json.get("area"), Json::number);
        }

        /** {@link #getArea()} を書く。null ならフィールドを除く */
        public ClosedRegion withArea(Double value) {
            put("area", value);
            return this;
        }
    }

    /** 交点を格子点へ丸めて元の要素の線を曲げた点 */
    public static final class RegionRounding extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RegionRounding(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RegionRounding of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RegionRounding(json);
        }

        /** 空のオブジェクトから作る */
        public RegionRounding() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 曲げた要素の公開 ID */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public RegionRounding withId(String value) {
            put("id", value);
            return this;
        }

        /** 丸めた格子点 */
        public Point2 getPosition() {
            return Json.read(json.get("position"), Point2::of);
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public RegionRounding withPosition(Point2 value) {
            put("position", value);
            return this;
        }
    }

    /**
     * 閉領域を作らなかった入力の種類。degenerate は点や一直線に縮んだ要素か長さ 0 の線、open は閉領域の境界に使わなかった線の部分
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class RegionDiscardKind {
        private RegionDiscardKind() {}

        public static final String DEGENERATE = "degenerate";

        public static final String OPEN = "open";
    }

    /** 閉領域を作らなかった入力 */
    public static final class RegionDiscard extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RegionDiscard(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RegionDiscard of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RegionDiscard(json);
        }

        /** 空のオブジェクトから作る */
        public RegionDiscard() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の要素の公開 ID */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public RegionDiscard withId(String value) {
            put("id", value);
            return this;
        }

        /** 種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public RegionDiscard withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 使わなかった部分の始点。open だけが持つ */
        public Point2 getStart() {
            return Json.read(json.get("start"), Point2::of);
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public RegionDiscard withStart(Point2 value) {
            put("start", value);
            return this;
        }

        /** 使わなかった部分の終点。open だけが持つ */
        public Point2 getEnd() {
            return Json.read(json.get("end"), Point2::of);
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public RegionDiscard withEnd(Point2 value) {
            put("end", value);
            return this;
        }
    }

    /** 閉領域。要素の順序を入れ替えても同じ領域を返す */
    public static final class RegionsResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RegionsResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RegionsResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RegionsResult(json);
        }

        /** 空のオブジェクトから作る */
        public RegionsResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の文書のハッシュ */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public RegionsResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 求めた実寸の空間の公開 ID */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public RegionsResult withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 空間の長さの単位。不明な単位を補わない */
        public String getUnit() {
            return Json.read(json.get("unit"), Json::string);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public RegionsResult withUnit(String value) {
            put("unit", value);
            return this;
        }

        /** 指定した、または既定の許容差 */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public RegionsResult withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 曲線を折れ線に近似した要素がある */
        public Boolean getApproximate() {
            return Json.read(json.get("approximate"), Json::bool);
        }

        /** {@link #getApproximate()} を書く。null ならフィールドを除く */
        public RegionsResult withApproximate(Boolean value) {
            put("approximate", value);
            return this;
        }

        /** 閉領域。外周、穴の順の辞書順 */
        public List<ClosedRegion> getRegions() {
            return Json.read(json.get("regions"), v0 -> Json.list(v0, ClosedRegion::of));
        }

        /** {@link #getRegions()} を書く。null ならフィールドを除く */
        public RegionsResult withRegions(List<ClosedRegion> value) {
            put("regions", value);
            return this;
        }

        /** 丸めた分割点。要素の指定順、格子点の辞書順 */
        public List<RegionRounding> getRounded() {
            return Json.read(json.get("rounded"), v0 -> Json.list(v0, RegionRounding::of));
        }

        /** {@link #getRounded()} を書く。null ならフィールドを除く */
        public RegionsResult withRounded(List<RegionRounding> value) {
            put("rounded", value);
            return this;
        }

        /** 閉領域を作らなかった入力。degenerate、続いて open を元の入力順で返す */
        public List<RegionDiscard> getDiscarded() {
            return Json.read(json.get("discarded"), v0 -> Json.list(v0, RegionDiscard::of));
        }

        /** {@link #getDiscarded()} を書く。null ならフィールドを除く */
        public RegionsResult withDiscarded(List<RegionDiscard> value) {
            put("discarded", value);
            return this;
        }
    }

    /** 同じ実寸の空間の要素のオフセット・トリム・延長・面取り・フィレットの結果の形を求める。文書を変更しない。結果は apply の remove・replace・add で当てる。形の種類が変わるときは replace でなく remove と add にする。マイナーバージョン 92 から */
    public static final class ConstructRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ConstructRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ConstructRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ConstructRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public ConstructRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "construct");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public ConstructRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public ConstructRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public ConstructRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public ConstructRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public ConstructRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public ConstructRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 開いた文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public ConstructRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 実寸の空間の公開 ID。用紙と記号定義の空間は対象外 */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public ConstructRequest withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 作図の種類 */
        public String getOperation() {
            return Json.read(json.get("operation"), Json::string);
        }

        /** {@link #getOperation()} を書く。null ならフィールドを除く */
        public ConstructRequest withOperation(String value) {
            put("operation", value);
            return this;
        }

        /** 作図する要素。線分・円・円弧。面取りとフィレットでは 1 本目の線分 */
        public MeasureElement getTarget() {
            return Json.read(json.get("target"), MeasureElement::of);
        }

        /** {@link #getTarget()} を書く。null ならフィールドを除く */
        public ConstructRequest withTarget(MeasureElement value) {
            put("target", value);
            return this;
        }

        /** 面取りとフィレットの 2 本目の線分。target と端点を共有し、target と異なる ID */
        public MeasureElement getSecond() {
            return Json.read(json.get("second"), MeasureElement::of);
        }

        /** {@link #getSecond()} を書く。null ならフィールドを除く */
        public ConstructRequest withSecond(MeasureElement value) {
            put("second", value);
            return this;
        }

        /** トリムと延長の境界の要素。線分・円・円弧・折れ線と、近似する曲線。1 つ以上で、同じ ID と target を含めない */
        public List<MeasureElement> getBoundaries() {
            return Json.read(json.get("boundaries"), v0 -> Json.list(v0, MeasureElement::of));
        }

        /** {@link #getBoundaries()} を書く。null ならフィールドを除く */
        public ConstructRequest withBoundaries(List<MeasureElement> value) {
            put("boundaries", value);
            return this;
        }

        /** トリムで削る区間を選ぶ点。線分は元の直線へ垂直に投影し、円・円弧は中心からの向きで選ぶ */
        public Point2 getPick() {
            return Json.read(json.get("pick"), Point2::of);
        }

        /** {@link #getPick()} を書く。null ならフィールドを除く */
        public ConstructRequest withPick(Point2 value) {
            put("pick", value);
            return this;
        }

        /** 延長する端点 */
        public String getEnd() {
            return Json.read(json.get("end"), Json::string);
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public ConstructRequest withEnd(String value) {
            put("end", value);
            return this;
        }

        /** オフセットの距離。線分は始点から終点へ向かって左、円・円弧は外側を正にする */
        public Double getDistance() {
            return Json.read(json.get("distance"), Json::number);
        }

        /** {@link #getDistance()} を書く。null ならフィールドを除く */
        public ConstructRequest withDistance(Double value) {
            put("distance", value);
            return this;
        }

        /** 面取りで、共有する端点から target と second の上を進む正の距離 [target, second] */
        public List<Double> getDistances() {
            return Json.read(json.get("distances"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getDistances()} を書く。null ならフィールドを除く */
        public ConstructRequest withDistances(List<Double> value) {
            put("distances", value);
            return this;
        }

        /** フィレットの円弧の正の半径 */
        public Double getRadius() {
            return Json.read(json.get("radius"), Json::number);
        }

        /** {@link #getRadius()} を書く。null ならフィールドを除く */
        public ConstructRequest withRadius(Double value) {
            put("radius", value);
            return this;
        }

        /** 許容差。空間の長さの単位で正の値。既定は 0.001。整数格子の間隔はこの 1/4 で、境界の曲線を近似する目標にも使う */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public ConstructRequest withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 期待する元の文書のハッシュ。open の元のバイト列のハッシュと照合する */
        public String getExpectedHash() {
            return Json.read(json.get("expected_hash"), Json::string);
        }

        /** {@link #getExpectedHash()} を書く。null ならフィールドを除く */
        public ConstructRequest withExpectedHash(String value) {
            put("expected_hash", value);
            return this;
        }
    }

    /**
     * offset は distance だけ平行に移した新しい形、trim は pick を含む区間を最初に当たる境界の間で削った残り、extend は end の端点を最初に当たる境界まで延ばした形、chamfer は target と second の角を distances で切る線分、fillet は radius の接する円弧
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class ConstructOperation {
        private ConstructOperation() {}

        public static final String OFFSET = "offset";

        public static final String TRIM = "trim";

        public static final String EXTEND = "extend";

        public static final String CHAMFER = "chamfer";

        public static final String FILLET = "fillet";
    }

    /**
     * 延長する端点。start は始点を逆向きへ、end は終点を進む向きへ延ばす
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class ConstructEnd {
        private ConstructEnd() {}

        public static final String START = "start";

        public static final String END = "end";
    }

    /** 元の要素を置き換える形。空なら要素を消す。2 つなら 1 つ目で置き換えて 2 つ目を足す。円をトリムした円弧のように種類が変わる形は、元の要素を消して足す */
    public static final class ConstructReplacement extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ConstructReplacement(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ConstructReplacement of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ConstructReplacement(json);
        }

        /** 空のオブジェクトから作る */
        public ConstructReplacement() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 置き換える要素の公開 ID */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public ConstructReplacement withId(String value) {
            put("id", value);
            return this;
        }

        /** 置き換える形。元の向きの順 */
        public List<Geometry> getGeometries() {
            return Json.read(json.get("geometries"), v0 -> Json.list(v0, Geometry::of));
        }

        /** {@link #getGeometries()} を書く。null ならフィールドを除く */
        public ConstructReplacement withGeometries(List<Geometry> value) {
            put("geometries", value);
            return this;
        }
    }

    /** トリムと延長で採用した境界と切断点 */
    public static final class ConstructCut extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ConstructCut(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ConstructCut of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ConstructCut(json);
        }

        /** 空のオブジェクトから作る */
        public ConstructCut() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 境界の要素の公開 ID */
        public String getBoundary() {
            return Json.read(json.get("boundary"), Json::string);
        }

        /** {@link #getBoundary()} を書く。null ならフィールドを除く */
        public ConstructCut withBoundary(String value) {
            put("boundary", value);
            return this;
        }

        /** 元の交点を丸めた格子点 */
        public Point2 getPosition() {
            return Json.read(json.get("position"), Point2::of);
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public ConstructCut withPosition(Point2 value) {
            put("position", value);
            return this;
        }

        /** 元の交点が格子点でなく、近い格子点へ丸めた */
        public Boolean getRounded() {
            return Json.read(json.get("rounded"), Json::bool);
        }

        /** {@link #getRounded()} を書く。null ならフィールドを除く */
        public ConstructCut withRounded(Boolean value) {
            put("rounded", value);
            return this;
        }

        /** 丸めた点を元の線・円の上へ投影したため、正確な切断位置と異なる */
        public Boolean getAdjusted() {
            return Json.read(json.get("adjusted"), Json::bool);
        }

        /** {@link #getAdjusted()} を書く。null ならフィールドを除く */
        public ConstructCut withAdjusted(Boolean value) {
            put("adjusted", value);
            return this;
        }
    }

    /** 作図の結果の形。文書は変わらない */
    public static final class ConstructResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ConstructResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ConstructResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ConstructResult(json);
        }

        /** 空のオブジェクトから作る */
        public ConstructResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の文書のハッシュ */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public ConstructResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 求めた実寸の空間の公開 ID */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public ConstructResult withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 空間の長さの単位。不明な単位を補わない */
        public String getUnit() {
            return Json.read(json.get("unit"), Json::string);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public ConstructResult withUnit(String value) {
            put("unit", value);
            return this;
        }

        /** 指定した、または既定の許容差 */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public ConstructResult withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 境界の曲線を折れ線に近似した */
        public Boolean getApproximate() {
            return Json.read(json.get("approximate"), Json::bool);
        }

        /** {@link #getApproximate()} を書く。null ならフィールドを除く */
        public ConstructResult withApproximate(Boolean value) {
            put("approximate", value);
            return this;
        }

        /** 置き換える要素。target、second の順 */
        public List<ConstructReplacement> getReplace() {
            return Json.read(json.get("replace"), v0 -> Json.list(v0, ConstructReplacement::of));
        }

        /** {@link #getReplace()} を書く。null ならフィールドを除く */
        public ConstructResult withReplace(List<ConstructReplacement> value) {
            put("replace", value);
            return this;
        }

        /** 足す形。オフセットの形、面取りの線分、フィレットの円弧 */
        public List<Geometry> getAdd() {
            return Json.read(json.get("add"), v0 -> Json.list(v0, Geometry::of));
        }

        /** {@link #getAdd()} を書く。null ならフィールドを除く */
        public ConstructResult withAdd(List<Geometry> value) {
            put("add", value);
            return this;
        }

        /** トリムと延長で採用した切断点。元の向きの順 */
        public List<ConstructCut> getCuts() {
            return Json.read(json.get("cuts"), v0 -> Json.list(v0, ConstructCut::of));
        }

        /** {@link #getCuts()} を書く。null ならフィールドを除く */
        public ConstructResult withCuts(List<ConstructCut> value) {
            put("cuts", value);
            return this;
        }
    }

    /** 文書の点の表し方。フィールドの意味は point_style_edit と同じ */
    public static final class PointStyleSummary extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PointStyleSummary(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PointStyleSummary of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PointStyleSummary(json);
        }

        /** 空のオブジェクトから作る */
        public PointStyleSummary() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 基本の形 */
        public String getMark() {
            return Json.read(json.get("mark"), Json::string);
        }

        /** {@link #getMark()} を書く。null ならフィールドを除く */
        public PointStyleSummary withMark(String value) {
            put("mark", value);
            return this;
        }

        /** 円で囲む */
        public Boolean getCircle() {
            return Json.read(json.get("circle"), Json::bool);
        }

        /** {@link #getCircle()} を書く。null ならフィールドを除く */
        public PointStyleSummary withCircle(Boolean value) {
            put("circle", value);
            return this;
        }

        /** 四角で囲む */
        public Boolean getSquare() {
            return Json.read(json.get("square"), Json::bool);
        }

        /** {@link #getSquare()} を書く。null ならフィールドを除く */
        public PointStyleSummary withSquare(Boolean value) {
            put("square", value);
            return this;
        }

        /** 大きさ。意味は size_kind で決まる */
        public Double getSize() {
            return Json.read(json.get("size"), Json::number);
        }

        /** {@link #getSize()} を書く。null ならフィールドを除く */
        public PointStyleSummary withSize(Double value) {
            put("size", value);
            return this;
        }

        /** 大きさの意味 */
        public String getSizeKind() {
            return Json.read(json.get("size_kind"), Json::string);
        }

        /** {@link #getSizeKind()} を書く。null ならフィールドを除く */
        public PointStyleSummary withSizeKind(String value) {
            put("size_kind", value);
            return this;
        }
    }

    /** 実寸の空間の要約 */
    public static final class SpaceSummary extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SpaceSummary(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SpaceSummary of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SpaceSummary(json);
        }

        /** 空のオブジェクトから作る */
        public SpaceSummary() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 空間の ID（space/0）。entities の要素の ID の始まりと同じ（決定 0156） */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public SpaceSummary withId(String value) {
            put("id", value);
            return this;
        }

        /** 文書の単位 */
        public String getUnit() {
            return Json.read(json.get("unit"), Json::string);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public SpaceSummary withUnit(String value) {
            put("unit", value);
            return this;
        }

        /** 要素の数 */
        public ElementCounts getElements() {
            return Json.read(json.get("elements"), ElementCounts::of);
        }

        /** {@link #getElements()} を書く。null ならフィールドを除く */
        public SpaceSummary withElements(ElementCounts value) {
            put("elements", value);
            return this;
        }

        /** 線分の端点と文字の基点を囲む範囲。文書の単位。要素がなければ持たない */
        public Extent getExtent() {
            return Json.read(json.get("extent"), Extent::of);
        }

        /** {@link #getExtent()} を書く。null ならフィールドを除く */
        public SpaceSummary withExtent(Extent value) {
            put("extent", value);
            return this;
        }
    }

    /** 用紙の要約 */
    public static final class SheetSummary extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SheetSummary(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SheetSummary of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SheetSummary(json);
        }

        /** 空のオブジェクトから作る */
        public SheetSummary() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 用紙の ID。LAYOUT がハンドルを持てば sheet/h22、なければ読んだ順の番号（sheet/0）。entities の要素の ID の始まりと同じ（決定 0156） */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public SheetSummary withId(String value) {
            put("id", value);
            return this;
        }

        /** 元の形式の用紙の名前（DXF・DWG のレイアウトの名前）。翻訳しない。なければ持たない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public SheetSummary withName(String value) {
            put("name", value);
            return this;
        }

        /** 用紙の幅と高さ（mm）。分からなければ持たない */
        public List<Double> getSize() {
            return Json.read(json.get("size"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getSize()} を書く。null ならフィールドを除く */
        public SheetSummary withSize(List<Double> value) {
            put("size", value);
            return this;
        }

        /** 要素の数 */
        public ElementCounts getElements() {
            return Json.read(json.get("elements"), ElementCounts::of);
        }

        /** {@link #getElements()} を書く。null ならフィールドを除く */
        public SheetSummary withElements(ElementCounts value) {
            put("elements", value);
            return this;
        }

        /** ビューの数 */
        public Long getViews() {
            return Json.read(json.get("views"), Json::integer);
        }

        /** {@link #getViews()} を書く。null ならフィールドを除く */
        public SheetSummary withViews(Long value) {
            put("views", value);
            return this;
        }

        /** ビューの詳細。元の順に返す。マイナーバージョン 81 から */
        public List<ViewDetail> getViewDetails() {
            return Json.read(json.get("view_details"), v0 -> Json.list(v0, ViewDetail::of));
        }

        /** {@link #getViewDetails()} を書く。null ならフィールドを除く */
        public SheetSummary withViewDetails(List<ViewDetail> value) {
            put("view_details", value);
            return this;
        }

        /** 線分の端点と文字の基点を囲む範囲。用紙の mm。要素がなければ持たない */
        public Extent getExtent() {
            return Json.read(json.get("extent"), Extent::of);
        }

        /** {@link #getExtent()} を書く。null ならフィールドを除く */
        public SheetSummary withExtent(Extent value) {
            put("extent", value);
            return this;
        }
    }

    /**
     * 実寸の単位
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class Unit {
        private Unit() {}

        public static final String MILLIMETER = "millimeter";

        public static final String CENTIMETER = "centimeter";

        public static final String METER = "meter";

        public static final String INCH = "inch";

        public static final String FOOT = "foot";

        public static final String UNKNOWN = "unknown";
    }

    /** 種類ごとの要素の数 */
    public static final class ElementCounts extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ElementCounts(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ElementCounts of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ElementCounts(json);
        }

        /** 空のオブジェクトから作る */
        public ElementCounts() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 線分 */
        public Long getLines() {
            return Json.read(json.get("lines"), Json::integer);
        }

        /** {@link #getLines()} を書く。null ならフィールドを除く */
        public ElementCounts withLines(Long value) {
            put("lines", value);
            return this;
        }

        /** 文字 */
        public Long getTexts() {
            return Json.read(json.get("texts"), Json::integer);
        }

        /** {@link #getTexts()} を書く。null ならフィールドを除く */
        public ElementCounts withTexts(Long value) {
            put("texts", value);
            return this;
        }

        /** 円。マイナーバージョン 81 から */
        public Long getCircles() {
            return Json.read(json.get("circles"), Json::integer);
        }

        /** {@link #getCircles()} を書く。null ならフィールドを除く */
        public ElementCounts withCircles(Long value) {
            put("circles", value);
            return this;
        }

        /** 円弧・楕円弧・スプラインなどの曲線。マイナーバージョン 81 から */
        public Long getCurves() {
            return Json.read(json.get("curves"), Json::integer);
        }

        /** {@link #getCurves()} を書く。null ならフィールドを除く */
        public ElementCounts withCurves(Long value) {
            put("curves", value);
            return this;
        }

        /** 折れ線。マイナーバージョン 81 から */
        public Long getPolylines() {
            return Json.read(json.get("polylines"), Json::integer);
        }

        /** {@link #getPolylines()} を書く。null ならフィールドを除く */
        public ElementCounts withPolylines(Long value) {
            put("polylines", value);
            return this;
        }

        /** 書式つきの文字。マイナーバージョン 81 から */
        public Long getFormattedTexts() {
            return Json.read(json.get("formatted_texts"), Json::integer);
        }

        /** {@link #getFormattedTexts()} を書く。null ならフィールドを除く */
        public ElementCounts withFormattedTexts(Long value) {
            put("formatted_texts", value);
            return this;
        }

        /** 寸法。マイナーバージョン 81 から */
        public Long getDimensions() {
            return Json.read(json.get("dimensions"), Json::integer);
        }

        /** {@link #getDimensions()} を書く。null ならフィールドを除く */
        public ElementCounts withDimensions(Long value) {
            put("dimensions", value);
            return this;
        }

        /** 引出線。マイナーバージョン 81 から */
        public Long getLeaders() {
            return Json.read(json.get("leaders"), Json::integer);
        }

        /** {@link #getLeaders()} を書く。null ならフィールドを除く */
        public ElementCounts withLeaders(Long value) {
            put("leaders", value);
            return this;
        }

        /** 引出線つきの注記。マイナーバージョン 81 から */
        public Long getCallouts() {
            return Json.read(json.get("callouts"), Json::integer);
        }

        /** {@link #getCallouts()} を書く。null ならフィールドを除く */
        public ElementCounts withCallouts(Long value) {
            put("callouts", value);
            return this;
        }

        /** 表。マイナーバージョン 81 から */
        public Long getTables() {
            return Json.read(json.get("tables"), Json::integer);
        }

        /** {@link #getTables()} を書く。null ならフィールドを除く */
        public ElementCounts withTables(Long value) {
            put("tables", value);
            return this;
        }

        /** アンダーレイ。マイナーバージョン 81 から */
        public Long getUnderlays() {
            return Json.read(json.get("underlays"), Json::integer);
        }

        /** {@link #getUnderlays()} を書く。null ならフィールドを除く */
        public ElementCounts withUnderlays(Long value) {
            put("underlays", value);
            return this;
        }

        /** 記号の配置。中の要素を展開しない。マイナーバージョン 81 から */
        public Long getSymbols() {
            return Json.read(json.get("symbols"), Json::integer);
        }

        /** {@link #getSymbols()} を書く。null ならフィールドを除く */
        public ElementCounts withSymbols(Long value) {
            put("symbols", value);
            return this;
        }

        /** ハッチング。マイナーバージョン 81 から */
        public Long getHatches() {
            return Json.read(json.get("hatches"), Json::integer);
        }

        /** {@link #getHatches()} を書く。null ならフィールドを除く */
        public ElementCounts withHatches(Long value) {
            put("hatches", value);
            return this;
        }

        /** 点。マイナーバージョン 81 から */
        public Long getPoints() {
            return Json.read(json.get("points"), Json::integer);
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public ElementCounts withPoints(Long value) {
            put("points", value);
            return this;
        }
    }

    /** 2D のビュー。変換行列と切り抜きを保ち、尺度・向き・見えるモデル範囲を決定的に求める */
    public static final class ViewDetail extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ViewDetail(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ViewDetail of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ViewDetail(json);
        }

        /** 空のオブジェクトから作る */
        public ViewDetail() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 対象の実寸の空間の公開 ID */
        public String getSpace() {
            return Json.read(json.get("space"), Json::string);
        }

        /** {@link #getSpace()} を書く。null ならフィールドを除く */
        public ViewDetail withSpace(String value) {
            put("space", value);
            return this;
        }

        /** モデル座標から用紙の mm への [a,b,c,d,e,f]。点を (ax+by+c,dx+ey+f) に写す */
        public List<Double> getMatrix() {
            return Json.read(json.get("matrix"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getMatrix()} を書く。null ならフィールドを除く */
        public ViewDetail withMatrix(List<Double> value) {
            put("matrix", value);
            return this;
        }

        /** モデルの X 軸・Y 軸の 1 単位に対応する用紙の長さ [SX,SY]（mm）。回転・せん断・反転でも各軸の正の長さを返す */
        public List<Double> getScale() {
            return Json.read(json.get("scale"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getScale()} を書く。null ならフィールドを除く */
        public ViewDetail withScale(List<Double> value) {
            put("scale", value);
            return this;
        }

        /** モデル単位を mm に直した、各軸の縮尺の比 [SX,SY]。1:100 なら 0.01。単位不明なら持たない */
        public List<Double> getRatio() {
            return Json.read(json.get("ratio"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getRatio()} を書く。null ならフィールドを除く */
        public ViewDetail withRatio(List<Double> value) {
            put("ratio", value);
            return this;
        }

        /** 用紙の X 軸から見たモデルの X 軸の向き。度、反時計回り、-180〜180 */
        public Double getRotation() {
            return Json.read(json.get("rotation"), Json::number);
        }

        /** {@link #getRotation()} を書く。null ならフィールドを除く */
        public ViewDetail withRotation(Double value) {
            put("rotation", value);
            return this;
        }

        /** 変換が向きを反転する */
        public Boolean getMirrored() {
            return Json.read(json.get("mirrored"), Json::bool);
        }

        /** {@link #getMirrored()} を書く。null ならフィールドを除く */
        public ViewDetail withMirrored(Boolean value) {
            put("mirrored", value);
            return this;
        }

        /** 用紙の mm での切り抜きの頂点。元の順を保ち、空なら切り抜かない */
        public List<Point2> getClip() {
            return Json.read(json.get("clip"), v0 -> Json.list(v0, Point2::of));
        }

        /** {@link #getClip()} を書く。null ならフィールドを除く */
        public ViewDetail withClip(List<Point2> value) {
            put("clip", value);
            return this;
        }

        /** 同じ頂点を逆変換したモデル座標。元の順を保つ */
        public List<Point2> getModelClip() {
            return Json.read(json.get("model_clip"), v0 -> Json.list(v0, Point2::of));
        }

        /** {@link #getModelClip()} を書く。null ならフィールドを除く */
        public ViewDetail withModelClip(List<Point2> value) {
            put("model_clip", value);
            return this;
        }

        /** model_clip を囲む範囲。切り抜きが空なら持たない。モデルの単位 */
        public Extent getExtent() {
            return Json.read(json.get("extent"), Extent::of);
        }

        /** {@link #getExtent()} を書く。null ならフィールドを除く */
        public ViewDetail withExtent(Extent value) {
            put("extent", value);
            return this;
        }

        /** ビューの出所 */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public ViewDetail withSource(Source value) {
            put("source", value);
            return this;
        }
    }

    /** 点を囲む、軸に沿った長方形 */
    public static final class Extent extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Extent(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Extent of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Extent(json);
        }

        /** 空のオブジェクトから作る */
        public Extent() {
            super(new LinkedHashMap<String, Object>());
        }

        /** X の最小 */
        public Double getMinX() {
            return Json.read(json.get("min_x"), Json::number);
        }

        /** {@link #getMinX()} を書く。null ならフィールドを除く */
        public Extent withMinX(Double value) {
            put("min_x", value);
            return this;
        }

        /** Y の最小 */
        public Double getMinY() {
            return Json.read(json.get("min_y"), Json::number);
        }

        /** {@link #getMinY()} を書く。null ならフィールドを除く */
        public Extent withMinY(Double value) {
            put("min_y", value);
            return this;
        }

        /** X の最大 */
        public Double getMaxX() {
            return Json.read(json.get("max_x"), Json::number);
        }

        /** {@link #getMaxX()} を書く。null ならフィールドを除く */
        public Extent withMaxX(Double value) {
            put("max_x", value);
            return this;
        }

        /** Y の最大 */
        public Double getMaxY() {
            return Json.read(json.get("max_y"), Json::number);
        }

        /** {@link #getMaxY()} を書く。null ならフィールドを除く */
        public Extent withMaxY(Double value) {
            put("max_y", value);
            return this;
        }
    }

    /** 開いた文書を図面モデル（L2、決定 0022）に変換し、要素の一覧を返す。実寸の空間、用紙の順に、それぞれの要素を入力の順に並べる（決定 0117） */
    public static final class EntitiesRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EntitiesRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EntitiesRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EntitiesRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public EntitiesRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "entities");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public EntitiesRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public EntitiesRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public EntitiesRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public EntitiesRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public EntitiesRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public EntitiesRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で作ったもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public EntitiesRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** すべての条件で絞った後の、返す最初の要素の位置。前の応答の next_offset を渡す。書かなければ 0 */
        public Long getOffset() {
            return Json.read(json.get("offset"), Json::integer);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public EntitiesRequest withOffset(Long value) {
            put("offset", value);
            return this;
        }

        /** 返す要素の数の上限。書かなければ 1000 */
        public Long getLimit() {
            return Json.read(json.get("limit"), Json::integer);
        }

        /** {@link #getLimit()} を書く。null ならフィールドを除く */
        public EntitiesRequest withLimit(Long value) {
            put("limit", value);
            return this;
        }

        /** 返すフィールドの名前。1 つ以上で、重ねない。id は書かなくても返す。書かなければ id・kind・layer・source を返す（決定 0118） */
        public List<String> getFields() {
            return Json.read(json.get("fields"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getFields()} を書く。null ならフィールドを除く */
        public EntitiesRequest withFields(List<String> value) {
            put("fields", value);
            return this;
        }

        /** [最小の X, 最小の Y, 最大の X, 最大の Y]。範囲がこの長方形と重なるか接する要素だけを返す。空間か用紙それぞれの座標で比べる（決定 0118） */
        public List<Double> getRegion() {
            return Json.read(json.get("region"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getRegion()} を書く。null ならフィールドを除く */
        public EntitiesRequest withRegion(List<Double> value) {
            put("region", value);
            return this;
        }

        /** 空間か用紙の ID（space/0・sheet/h22 など）。書けば、その空間か用紙の要素だけを返す。記号の定義の空間（space/h1F など。BLOCK のハンドルから作る、決定 0156）も指せ、書かなければ定義の中の要素は返さない。ない ID なら要素を返さない。マイナーバージョン 31 から（決定 0177） */
        public String getPlace() {
            return Json.read(json.get("place"), Json::string);
        }

        /** {@link #getPlace()} を書く。null ならフィールドを除く */
        public EntitiesRequest withPlace(String value) {
            put("place", value);
            return this;
        }

        /** 要素の公開 ID の一覧。いずれかに一致する要素だけを返す。空なら要素を返さず、ない ID は無視する。重複しても要素を増やさない。ほかの条件とも合わせる。マイナーバージョン 80 から */
        public List<String> getIds() {
            return Json.read(json.get("ids"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getIds()} を書く。null ならフィールドを除く */
        public EntitiesRequest withIds(List<String> value) {
            put("ids", value);
            return this;
        }

        /** tables.layers の公開 ID の一覧。名前ではない。いずれかのレイヤの要素だけを返す。空なら要素を返さず、ない ID は無視する。ほかの条件とも合わせる。マイナーバージョン 80 から */
        public List<String> getLayers() {
            return Json.read(json.get("layers"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getLayers()} を書く。null ならフィールドを除く */
        public EntitiesRequest withLayers(List<String> value) {
            put("layers", value);
            return this;
        }

        /** 要素の種類の一覧。いずれかの種類だけを返す。空なら要素を返さず、重複しても要素を増やさない。ほかの条件とも合わせる。マイナーバージョン 80 から */
        public List<String> getKinds() {
            return Json.read(json.get("kinds"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getKinds()} を書く。null ならフィールドを除く */
        public EntitiesRequest withKinds(List<String> value) {
            put("kinds", value);
            return this;
        }

        /** 出所の条件。指定したすべての項目を満たす要素だけを返す。ほかの条件とも合わせる。マイナーバージョン 80 から */
        public EntitySourceFilter getSource() {
            return Json.read(json.get("source"), EntitySourceFilter::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public EntitiesRequest withSource(EntitySourceFilter value) {
            put("source", value);
            return this;
        }

        /** 結果の返し方。省略または json は従来どおり items に返す。arrow または tsv を指定すると items は空にし、blobs に表の blob を登録して blob に番号を返す。マイナーバージョン 118 から */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public EntitiesRequest withFormat(String value) {
            put("format", value);
            return this;
        }
    }

    /** 元の要素の出所による条件。空のオブジェクトなら制限しない。出所を持たない要素は指定した条件を満たさない */
    public static final class EntitySourceFilter extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EntitySourceFilter(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EntitySourceFilter of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EntitySourceFilter(json);
        }

        /** 空のオブジェクトから作る */
        public EntitySourceFilter() {
            super(new LinkedHashMap<String, Object>());
        }

        /** L1 のレコード番号と完全に一致する */
        public Long getRecord() {
            return Json.read(json.get("record"), Json::integer);
        }

        /** {@link #getRecord()} を書く。null ならフィールドを除く */
        public EntitySourceFilter withRecord(Long value) {
            put("record", value);
            return this;
        }

        /** L1 のバイト範囲との重なり。start を含み end を含まない、空でない範囲。境界が接するだけなら一致しない */
        public ByteRange getBytes() {
            return Json.read(json.get("bytes"), ByteRange::of);
        }

        /** {@link #getBytes()} を書く。null ならフィールドを除く */
        public EntitySourceFilter withBytes(ByteRange value) {
            put("bytes", value);
            return this;
        }

        /** AutoCAD のハンドル。接頭辞なし、1〜16 桁の 16 進の文字列。大文字と小文字を区別せず、数値で比べる。instance とは同時に指定できない */
        public String getHandle() {
            return Json.read(json.get("handle"), Json::string);
        }

        /** {@link #getHandle()} を書く。null ならフィールドを除く */
        public EntitySourceFilter withHandle(String value) {
            put("handle", value);
            return this;
        }

        /** SXF のインスタンス番号。1〜20 桁の符号なし 64 bit 整数の 10 進文字列。数値で比べる。handle とは同時に指定できない */
        public String getInstance() {
            return Json.read(json.get("instance"), Json::string);
        }

        /** {@link #getInstance()} を書く。null ならフィールドを除く */
        public EntitySourceFilter withInstance(String value) {
            put("instance", value);
            return this;
        }
    }

    /** 要素の一覧の一部。移さなかった図形と値は、診断で返す */
    public static final class EntitiesResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EntitiesResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EntitiesResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EntitiesResult(json);
        }

        /** 空のオブジェクトから作る */
        public EntitiesResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** offset から limit 個までの要素 */
        public List<Entity> getItems() {
            return Json.read(json.get("items"), v0 -> Json.list(v0, Entity::of));
        }

        /** {@link #getItems()} を書く。null ならフィールドを除く */
        public EntitiesResult withItems(List<Entity> value) {
            put("items", value);
            return this;
        }

        /** 全体の要素の数 */
        public Long getTotal() {
            return Json.read(json.get("total"), Json::integer);
        }

        /** {@link #getTotal()} を書く。null ならフィールドを除く */
        public EntitiesResult withTotal(Long value) {
            put("total", value);
            return this;
        }

        /** 続きの最初の要素の位置。続きがなければ持たない */
        public Long getNextOffset() {
            return Json.read(json.get("next_offset"), Json::integer);
        }

        /** {@link #getNextOffset()} を書く。null ならフィールドを除く */
        public EntitiesResult withNextOffset(Long value) {
            put("next_offset", value);
            return this;
        }

        /** format に arrow または tsv を指定したときの表の blob 番号。json または省略時は持たない。マイナーバージョン 118 から */
        public Long getBlob() {
            return Json.read(json.get("blob"), Json::integer);
        }

        /** {@link #getBlob()} を書く。null ならフィールドを除く */
        public EntitiesResult withBlob(Long value) {
            put("blob", value);
            return this;
        }
    }

    /** 図面モデルの要素 */
    public static final class Entity extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Entity(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Entity of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Entity(json);
        }

        /** 空のオブジェクトから作る */
        public Entity() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 空間か用紙と、出所で作る ID（space/0/h2F、space/0/r12、sheet/1/b4096 など）。出所の部分は、形式が持つキー（ハンドル）があればキーで作り、書き戻しても前の要素が増えても変わらない。同じバイト列には、どのバージョンでも同じ ID を返す（決定 0117・0156） */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public Entity withId(String value) {
            put("id", value);
            return this;
        }

        /** 形の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public Entity withKind(String value) {
            put("kind", value);
            return this;
        }

        /** レイヤの元の名前。翻訳しない。図面モデルにレイヤがなければ持たない */
        public String getLayer() {
            return Json.read(json.get("layer"), Json::string);
        }

        /** {@link #getLayer()} を書く。null ならフィールドを除く */
        public Entity withLayer(String value) {
            put("layer", value);
            return this;
        }

        /** 元の形式のレコード */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public Entity withSource(Source value) {
            put("source", value);
            return this;
        }

        /** 形の定義から求めた範囲。文字の字形・線の太さ・記号の中身は含めない。囲む点がなければ持たない（決定 0118） */
        public Extent getBbox() {
            return Json.read(json.get("bbox"), Extent::of);
        }

        /** {@link #getBbox()} を書く。null ならフィールドを除く */
        public Entity withBbox(Extent value) {
            put("bbox", value);
            return this;
        }

        /** 要素のレイヤ・スタイル・形のハッシュ。出所の位置は含めない。変更の前提条件に使う（v2: と 32 桁の 16 進、決定 0156） */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public Entity withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 形の値。線分・円・円弧・楕円・幅を持たない折れ線・1 点か 2 点の間に置く文字・書式つきの文字・ブロックの記号・制御点かフィット点で決まるスプライン・寸法・引出線（LEADER）・点・引出線つきの注記・表（ACAD_TABLE）だけが持つ。apply の replace と add に渡せる形（決定 0139）。マイナーバージョン 10 から */
        public Geometry getGeometry() {
            return Json.read(json.get("geometry"), Geometry::of);
        }

        /** {@link #getGeometry()} を書く。null ならフィールドを除く */
        public Entity withGeometry(Geometry value) {
            put("geometry", value);
            return this;
        }

        /** 要素自身のスタイル。fields に style を指定したときだけ返す。マイナーバージョン 79 から */
        public EntityStyle getStyle() {
            return Json.read(json.get("style"), EntityStyle::of);
        }

        /** {@link #getStyle()} を書く。null ならフィールドを除く */
        public Entity withStyle(EntityStyle value) {
            put("style", value);
            return this;
        }

        /** 要素に付く拡張の一覧。fields に extensions を指定したときだけ返し、拡張がなければ空の一覧。マイナーバージョン 79 から */
        public List<EntityExtension> getExtensions() {
            return Json.read(json.get("extensions"), v0 -> Json.list(v0, EntityExtension::of));
        }

        /** {@link #getExtensions()} を書く。null ならフィールドを除く */
        public Entity withExtensions(List<EntityExtension> value) {
            put("extensions", value);
            return this;
        }
    }

    /**
     * entities で返す要素のフィールド（決定 0118）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class EntityField {
        private EntityField() {}

        public static final String ID = "id";

        public static final String KIND = "kind";

        public static final String LAYER = "layer";

        public static final String SOURCE = "source";

        public static final String BBOX = "bbox";

        public static final String HASH = "hash";

        public static final String GEOMETRY = "geometry";

        public static final String STYLE = "style";

        public static final String EXTENSIONS = "extensions";
    }

    /** 要素自身が持つスタイル。継承は解かず、色表の RGB も補わない。色・線種・線幅の形は restyle と同じ。透過性は読むだけで、restyle の指定には含めない */
    public static final class EntityStyle extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EntityStyle(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EntityStyle of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EntityStyle(json);
        }

        /** 空のオブジェクトから作る */
        public EntityStyle() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 色の符号・図面内 RGB、または継承元 */
        public ColorChange getColor() {
            return Json.read(json.get("color"), ColorChange::of);
        }

        /** {@link #getColor()} を書く。null ならフィールドを除く */
        public EntityStyle withColor(ColorChange value) {
            put("color", value);
            return this;
        }

        /** 継承元か、tables が返す線種の公開 ID */
        public LineTypeChange getLineType() {
            return Json.read(json.get("line_type"), LineTypeChange::of);
        }

        /** {@link #getLineType()} を書く。null ならフィールドを除く */
        public EntityStyle withLineType(LineTypeChange value) {
            put("line_type", value);
            return this;
        }

        /** 要素自身の線種の倍率。文書や配置の倍率を掛けない */
        public Double getLineTypeScale() {
            return Json.read(json.get("line_type_scale"), Json::number);
        }

        /** {@link #getLineTypeScale()} を書く。null ならフィールドを除く */
        public EntityStyle withLineTypeScale(Double value) {
            put("line_type_scale", value);
            return this;
        }

        /** 線幅の指定。元の形式から読めていなければ持たない */
        public LineWeightChange getLineWeight() {
            return Json.read(json.get("line_weight"), LineWeightChange::of);
        }

        /** {@link #getLineWeight()} を書く。null ならフィールドを除く */
        public EntityStyle withLineWeight(LineWeightChange value) {
            put("line_weight", value);
            return this;
        }

        /** 透過性の指定 */
        public EntityTransparency getTransparency() {
            return Json.read(json.get("transparency"), EntityTransparency::of);
        }

        /** {@link #getTransparency()} を書く。null ならフィールドを除く */
        public EntityStyle withTransparency(EntityTransparency value) {
            put("transparency", value);
            return this;
        }
    }

    /** 透過性。inherit または alpha の一方を返す */
    public static final class EntityTransparency extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EntityTransparency(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EntityTransparency of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EntityTransparency(json);
        }

        /** 空のオブジェクトから作る */
        public EntityTransparency() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 継承元 */
        public String getInherit() {
            return Json.read(json.get("inherit"), Json::string);
        }

        /** {@link #getInherit()} を書く。null ならフィールドを除く */
        public EntityTransparency withInherit(String value) {
            put("inherit", value);
            return this;
        }

        /** 不透明度。0 は透明、255 は不透明 */
        public Long getAlpha() {
            return Json.read(json.get("alpha"), Json::integer);
        }

        /** {@link #getAlpha()} を書く。null ならフィールドを除く */
        public EntityTransparency withAlpha(Long value) {
            put("alpha", value);
            return this;
        }
    }

    /** 要素に付く形式固有の情報。元の順序を保ち、失効した値も current を偽にして返す。書き戻す操作ではない */
    public static final class EntityExtension extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EntityExtension(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EntityExtension of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EntityExtension(json);
        }

        /** 空のオブジェクトから作る */
        public EntityExtension() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 値の型を定める名前空間 */
        public String getNamespace() {
            return Json.read(json.get("namespace"), Json::string);
        }

        /** {@link #getNamespace()} を書く。null ならフィールドを除く */
        public EntityExtension withNamespace(String value) {
            put("namespace", value);
            return this;
        }

        /** 元の名前。翻訳しない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public EntityExtension withName(String value) {
            put("name", value);
            return this;
        }

        /** 元の形式のバージョン。不明なら持たない */
        public String getVersion() {
            return Json.read(json.get("version"), Json::string);
        }

        /** {@link #getVersion()} を書く。null ならフィールドを除く */
        public EntityExtension withVersion(String value) {
            put("version", value);
            return this;
        }

        /** 名前空間の値の型のバージョン */
        public Long getSchema() {
            return Json.read(json.get("schema"), Json::integer);
        }

        /** {@link #getSchema()} を書く。null ならフィールドを除く */
        public EntityExtension withSchema(Long value) {
            put("schema", value);
            return this;
        }

        /** 拡張が依存する元の要素のハッシュ。要素に依存するハッシュがなければ持たない */
        public String getBasis() {
            return Json.read(json.get("basis"), Json::string);
        }

        /** {@link #getBasis()} を書く。null ならフィールドを除く */
        public EntityExtension withBasis(String value) {
            put("basis", value);
            return this;
        }

        /** basis が現在の要素のハッシュと一致する */
        public Boolean getCurrent() {
            return Json.read(json.get("current"), Json::bool);
        }

        /** {@link #getCurrent()} を書く。null ならフィールドを除く */
        public EntityExtension withCurrent(Boolean value) {
            put("current", value);
            return this;
        }

        /** 元の順序と型を保つフィールド */
        public List<EntityExtensionField> getFields() {
            return Json.read(json.get("fields"), v0 -> Json.list(v0, EntityExtensionField::of));
        }

        /** {@link #getFields()} を書く。null ならフィールドを除く */
        public EntityExtension withFields(List<EntityExtensionField> value) {
            put("fields", value);
            return this;
        }

        /** 拡張の出所 */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public EntityExtension withSource(Source value) {
            put("source", value);
            return this;
        }
    }

    /** 拡張のフィールド。同じキーの重複と並びを保つ */
    public static final class EntityExtensionField extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EntityExtensionField(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EntityExtensionField of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EntityExtensionField(json);
        }

        /** 空のオブジェクトから作る */
        public EntityExtensionField() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元のキー */
        public String getKey() {
            return Json.read(json.get("key"), Json::string);
        }

        /** {@link #getKey()} を書く。null ならフィールドを除く */
        public EntityExtensionField withKey(String value) {
            put("key", value);
            return this;
        }

        /** 元の形式の値の番号。番号がなければ持たない */
        public Long getCode() {
            return Json.read(json.get("code"), Json::integer);
        }

        /** {@link #getCode()} を書く。null ならフィールドを除く */
        public EntityExtensionField withCode(Long value) {
            put("code", value);
            return this;
        }

        /** 型付きの値 */
        public EntityExtensionValue getValue() {
            return Json.read(json.get("value"), EntityExtensionValue::of);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public EntityExtensionField withValue(EntityExtensionValue value) {
            put("value", value);
            return this;
        }
    }

    /** 拡張の値。整数・ハンドル・バイト列は文字列で正確に返し、実数と点は有限値だけを返す */
    public static final class EntityExtensionValue extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EntityExtensionValue(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EntityExtensionValue of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EntityExtensionValue(json);
        }

        /** kind が text の形なら、そのビュー。違えば null */
        public EntityExtensionText asEntityExtensionText() {
            return "text".equals(json.get("kind")) ? new EntityExtensionText(json) : null;
        }

        /** kind が integer の形なら、そのビュー。違えば null */
        public EntityExtensionInteger asEntityExtensionInteger() {
            return "integer".equals(json.get("kind")) ? new EntityExtensionInteger(json) : null;
        }

        /** kind が real の形なら、そのビュー。違えば null */
        public EntityExtensionReal asEntityExtensionReal() {
            return "real".equals(json.get("kind")) ? new EntityExtensionReal(json) : null;
        }

        /** kind が point の形なら、そのビュー。違えば null */
        public EntityExtensionPoint asEntityExtensionPoint() {
            return "point".equals(json.get("kind")) ? new EntityExtensionPoint(json) : null;
        }

        /** kind が handle の形なら、そのビュー。違えば null */
        public EntityExtensionHandle asEntityExtensionHandle() {
            return "handle".equals(json.get("kind")) ? new EntityExtensionHandle(json) : null;
        }

        /** kind が bytes の形なら、そのビュー。違えば null */
        public EntityExtensionBytes asEntityExtensionBytes() {
            return "bytes".equals(json.get("kind")) ? new EntityExtensionBytes(json) : null;
        }
    }

    /** 元の文字列 */
    public static final class EntityExtensionText extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EntityExtensionText(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EntityExtensionText of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EntityExtensionText(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public EntityExtensionText() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "text");
        }

        /** 値の型 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public EntityExtensionText withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 文字列 */
        public String getValue() {
            return Json.read(json.get("value"), Json::string);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public EntityExtensionText withValue(String value) {
            put("value", value);
            return this;
        }
    }

    /** 符号付き 64 bit 整数 */
    public static final class EntityExtensionInteger extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EntityExtensionInteger(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EntityExtensionInteger of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EntityExtensionInteger(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public EntityExtensionInteger() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "integer");
        }

        /** 値の型 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public EntityExtensionInteger withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 10 進の文字列。負数以外には符号を付けず、先頭の 0 を付けない */
        public String getValue() {
            return Json.read(json.get("value"), Json::string);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public EntityExtensionInteger withValue(String value) {
            put("value", value);
            return this;
        }
    }

    /** 有限の実数 */
    public static final class EntityExtensionReal extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EntityExtensionReal(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EntityExtensionReal of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EntityExtensionReal(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public EntityExtensionReal() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "real");
        }

        /** 値の型 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public EntityExtensionReal withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 実数 */
        public Double getValue() {
            return Json.read(json.get("value"), Json::number);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public EntityExtensionReal withValue(Double value) {
            put("value", value);
            return this;
        }
    }

    /** 3 次元の点やベクトル。単位と空間は名前空間が定める */
    public static final class EntityExtensionPoint extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EntityExtensionPoint(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EntityExtensionPoint of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EntityExtensionPoint(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public EntityExtensionPoint() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "point");
        }

        /** 値の型 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public EntityExtensionPoint withKind(String value) {
            put("kind", value);
            return this;
        }

        /** [X, Y, Z] の有限値 */
        public List<Double> getValue() {
            return Json.read(json.get("value"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public EntityExtensionPoint withValue(List<Double> value) {
            put("value", value);
            return this;
        }
    }

    /** 元の形式のオブジェクトを指す符号なし 64 bit の値 */
    public static final class EntityExtensionHandle extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EntityExtensionHandle(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EntityExtensionHandle of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EntityExtensionHandle(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public EntityExtensionHandle() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "handle");
        }

        /** 値の型 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public EntityExtensionHandle withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 大文字の 16 進の文字列。接頭辞と先頭の 0 を付けない */
        public String getValue() {
            return Json.read(json.get("value"), Json::string);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public EntityExtensionHandle withValue(String value) {
            put("value", value);
            return this;
        }
    }

    /** 元のバイト列 */
    public static final class EntityExtensionBytes extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EntityExtensionBytes(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EntityExtensionBytes of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EntityExtensionBytes(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public EntityExtensionBytes() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "bytes");
        }

        /** 値の型 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public EntityExtensionBytes withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 1 バイトを小文字の 16 進 2 桁にした文字列。空も保つ */
        public String getValue() {
            return Json.read(json.get("value"), Json::string);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public EntityExtensionBytes withValue(String value) {
            put("value", value);
            return this;
        }
    }

    /** 形の値。点は要素の空間か用紙の座標、長さは同じ単位（実寸の空間は文書の単位、用紙は mm）、角度は度で反時計回り。shape の値で形が決まる */
    public static final class Geometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Geometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Geometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Geometry(json);
        }

        /** shape が line の形なら、そのビュー。違えば null */
        public LineGeometry asLineGeometry() {
            return "line".equals(json.get("shape")) ? new LineGeometry(json) : null;
        }

        /** shape が circle の形なら、そのビュー。違えば null */
        public CircleGeometry asCircleGeometry() {
            return "circle".equals(json.get("shape")) ? new CircleGeometry(json) : null;
        }

        /** shape が arc の形なら、そのビュー。違えば null */
        public ArcGeometry asArcGeometry() {
            return "arc".equals(json.get("shape")) ? new ArcGeometry(json) : null;
        }

        /** shape が ellipse の形なら、そのビュー。違えば null */
        public EllipseGeometry asEllipseGeometry() {
            return "ellipse".equals(json.get("shape")) ? new EllipseGeometry(json) : null;
        }

        /** shape が polyline の形なら、そのビュー。違えば null */
        public PolylineGeometry asPolylineGeometry() {
            return "polyline".equals(json.get("shape")) ? new PolylineGeometry(json) : null;
        }

        /** shape が text の形なら、そのビュー。違えば null */
        public TextGeometry asTextGeometry() {
            return "text".equals(json.get("shape")) ? new TextGeometry(json) : null;
        }

        /** shape が formatted_text の形なら、そのビュー。違えば null */
        public FormattedTextGeometry asFormattedTextGeometry() {
            return "formatted_text".equals(json.get("shape")) ? new FormattedTextGeometry(json) : null;
        }

        /** shape が symbol の形なら、そのビュー。違えば null */
        public SymbolGeometry asSymbolGeometry() {
            return "symbol".equals(json.get("shape")) ? new SymbolGeometry(json) : null;
        }

        /** shape が spline の形なら、そのビュー。違えば null */
        public SplineGeometry asSplineGeometry() {
            return "spline".equals(json.get("shape")) ? new SplineGeometry(json) : null;
        }

        /** shape が dimension の形なら、そのビュー。違えば null */
        public DimensionGeometry asDimensionGeometry() {
            return "dimension".equals(json.get("shape")) ? new DimensionGeometry(json) : null;
        }

        /** shape が leader の形なら、そのビュー。違えば null */
        public LeaderGeometry asLeaderGeometry() {
            return "leader".equals(json.get("shape")) ? new LeaderGeometry(json) : null;
        }

        /** shape が point の形なら、そのビュー。違えば null */
        public PointGeometry asPointGeometry() {
            return "point".equals(json.get("shape")) ? new PointGeometry(json) : null;
        }

        /** shape が callout の形なら、そのビュー。違えば null */
        public CalloutGeometry asCalloutGeometry() {
            return "callout".equals(json.get("shape")) ? new CalloutGeometry(json) : null;
        }

        /** shape が table の形なら、そのビュー。違えば null */
        public TableGeometry asTableGeometry() {
            return "table".equals(json.get("shape")) ? new TableGeometry(json) : null;
        }

        /** shape が hatch の形なら、そのビュー。違えば null */
        public HatchGeometry asHatchGeometry() {
            return "hatch".equals(json.get("shape")) ? new HatchGeometry(json) : null;
        }
    }

    /** 非連動のハッチング。閉じた折れ線（膨らみ付き）と円を境界にできる。塗りは単色か、線の定義を明示した模様。参照・勾配・自動検出した境界は扱わない。DXF と DWG に追加できる。置き換え・変換はまだ扱わない。entities は用紙上の模様を返さない。用紙への模様の追加は、原点が 0 で 1 単位が 1 mm のときに限る。マイナーバージョン 75 から */
    public static final class HatchGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public HatchGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static HatchGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new HatchGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public HatchGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "hatch");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public HatchGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 境界の輪。入力の順。1 つ以上 */
        public List<HatchLoop> getLoops() {
            return Json.read(json.get("loops"), v0 -> Json.list(v0, HatchLoop::of));
        }

        /** {@link #getLoops()} を書く。null ならフィールドを除く */
        public HatchGeometry withLoops(List<HatchLoop> value) {
            put("loops", value);
            return this;
        }

        /** 輪の中の輪の埋め方 */
        public String getIslands() {
            return Json.read(json.get("islands"), Json::string);
        }

        /** {@link #getIslands()} を書く。null ならフィールドを除く */
        public HatchGeometry withIslands(String value) {
            put("islands", value);
            return this;
        }

        /** 中を埋めるもの */
        public String getFill() {
            return Json.read(json.get("fill"), Json::string);
        }

        /** {@link #getFill()} を書く。null ならフィールドを除く */
        public HatchGeometry withFill(String value) {
            put("fill", value);
            return this;
        }

        /** fill が pattern のときだけ持つ模様の定義 */
        public HatchPattern getPattern() {
            return Json.read(json.get("pattern"), HatchPattern::of);
        }

        /** {@link #getPattern()} を書く。null ならフィールドを除く */
        public HatchGeometry withPattern(HatchPattern value) {
            put("pattern", value);
            return this;
        }

        /** 境界を探した点 [[X, Y], ...]。書かなければ空 */
        public List<List<Double>> getSeeds() {
            return Json.read(json.get("seeds"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getSeeds()} を書く。null ならフィールドを除く */
        public HatchGeometry withSeeds(List<List<Double>> value) {
            put("seeds", value);
            return this;
        }
    }

    /** ハッチングの境界の輪。参照を持たない */
    public static final class HatchLoop extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public HatchLoop(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static HatchLoop of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new HatchLoop(json);
        }

        /** 空のオブジェクトから作る */
        public HatchLoop() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 閉じた折れ線か円 */
        public HatchBoundary getBoundary() {
            return Json.read(json.get("boundary"), HatchBoundary::of);
        }

        /** {@link #getBoundary()} を書く。null ならフィールドを除く */
        public HatchLoop withBoundary(HatchBoundary value) {
            put("boundary", value);
            return this;
        }

        /** 外側の輪 */
        public Boolean getExternal() {
            return Json.read(json.get("external"), Json::bool);
        }

        /** {@link #getExternal()} を書く。null ならフィールドを除く */
        public HatchLoop withExternal(Boolean value) {
            put("external", value);
            return this;
        }

        /** いちばん外の輪 */
        public Boolean getOutermost() {
            return Json.read(json.get("outermost"), Json::bool);
        }

        /** {@link #getOutermost()} を書く。null ならフィールドを除く */
        public HatchLoop withOutermost(Boolean value) {
            put("outermost", value);
            return this;
        }
    }

    /** 輪の形。折れ線は closed が真で頂点が 2 つ以上。最後の点から最初の点へ結ぶ */
    public static final class HatchBoundary extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public HatchBoundary(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static HatchBoundary of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new HatchBoundary(json);
        }

        /** shape が polyline の形なら、そのビュー。違えば null */
        public PolylineGeometry asPolylineGeometry() {
            return "polyline".equals(json.get("shape")) ? new PolylineGeometry(json) : null;
        }

        /** shape が circle の形なら、そのビュー。違えば null */
        public CircleGeometry asCircleGeometry() {
            return "circle".equals(json.get("shape")) ? new CircleGeometry(json) : null;
        }
    }

    /**
     * nested は外から奇数番目の内側、outer はいちばん外と次の輪の間、ignore は内側の輪を無視して埋める
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class HatchIslands {
        private HatchIslands() {}

        public static final String NESTED = "nested";

        public static final String OUTER = "outer";

        public static final String IGNORE = "ignore";
    }

    /**
     * solid は要素の色で塗り、pattern は線の組で埋める
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class HatchFill {
        private HatchFill() {}

        public static final String SOLID = "solid";

        public static final String PATTERN = "pattern";
    }

    /** 模様の名前と線の定義。外部の定義ファイルを読まず、lines の値を使う */
    public static final class HatchPattern extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public HatchPattern(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static HatchPattern of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new HatchPattern(json);
        }

        /** 空のオブジェクトから作る */
        public HatchPattern() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の名前。空と制御文字を含むものは受けない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public HatchPattern withName(String value) {
            put("name", value);
            return this;
        }

        /** 定義の出どころ */
        public String getOrigin() {
            return Json.read(json.get("origin"), Json::string);
        }

        /** {@link #getOrigin()} を書く。null ならフィールドを除く */
        public HatchPattern withOrigin(String value) {
            put("origin", value);
            return this;
        }

        /** 定義に加えた回転（度） */
        public Double getAngle() {
            return Json.read(json.get("angle"), Json::number);
        }

        /** {@link #getAngle()} を書く。null ならフィールドを除く */
        public HatchPattern withAngle(Double value) {
            put("angle", value);
            return this;
        }

        /** 定義に掛けた尺度か、利用者が決めた線の間隔。0 より大きい */
        public Double getScale() {
            return Json.read(json.get("scale"), Json::number);
        }

        /** {@link #getScale()} を書く。null ならフィールドを除く */
        public HatchPattern withScale(Double value) {
            put("scale", value);
            return this;
        }

        /** 線の組を 90 度回して重ねる */
        public Boolean getDouble() {
            return Json.read(json.get("double"), Json::bool);
        }

        /** {@link #getDouble()} を書く。null ならフィールドを除く */
        public HatchPattern withDouble(Boolean value) {
            put("double", value);
            return this;
        }

        /** angle と scale を当てた後の線の組。1 つ以上 */
        public List<HatchPatternLine> getLines() {
            return Json.read(json.get("lines"), v0 -> Json.list(v0, HatchPatternLine::of));
        }

        /** {@link #getLines()} を書く。null ならフィールドを除く */
        public HatchPattern withLines(List<HatchPatternLine> value) {
            put("lines", value);
            return this;
        }
    }

    /**
     * user_defined は利用者が決めた平行線、predefined は形式が名前で決めた定義、custom は利用者の定義
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class HatchPatternOrigin {
        private HatchPatternOrigin() {}

        public static final String USER_DEFINED = "user_defined";

        public static final String PREDEFINED = "predefined";

        public static final String CUSTOM = "custom";
    }

    /** 1 組の平行線。基点・ずれ・線の長さは要素の座標と単位に従う */
    public static final class HatchPatternLine extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public HatchPatternLine(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static HatchPatternLine of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new HatchPatternLine(json);
        }

        /** 空のオブジェクトから作る */
        public HatchPatternLine() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 線の向き（度） */
        public Double getAngle() {
            return Json.read(json.get("angle"), Json::number);
        }

        /** {@link #getAngle()} を書く。null ならフィールドを除く */
        public HatchPatternLine withAngle(Double value) {
            put("angle", value);
            return this;
        }

        /** 1 本の線が通る点 [X, Y] */
        public List<Double> getBase() {
            return Json.read(json.get("base"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getBase()} を書く。null ならフィールドを除く */
        public HatchPatternLine withBase(List<Double> value) {
            put("base", value);
            return this;
        }

        /** 隣の線までのずれ [X, Y]。両方 0 にはしない */
        public List<Double> getOffset() {
            return Json.read(json.get("offset"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public HatchPatternLine withOffset(List<Double> value) {
            put("offset", value);
            return this;
        }

        /** 正は線、負は間、0 は点。空なら実線 */
        public List<Double> getDashes() {
            return Json.read(json.get("dashes"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getDashes()} を書く。null ならフィールドを除く */
        public HatchPatternLine withDashes(List<Double> value) {
            put("dashes", value);
            return this;
        }
    }

    /** 線分 */
    public static final class LineGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public LineGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static LineGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new LineGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public LineGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "line");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public LineGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 始点 [X, Y] */
        public List<Double> getStart() {
            return Json.read(json.get("start"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public LineGeometry withStart(List<Double> value) {
            put("start", value);
            return this;
        }

        /** 終点 [X, Y] */
        public List<Double> getEnd() {
            return Json.read(json.get("end"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public LineGeometry withEnd(List<Double> value) {
            put("end", value);
            return this;
        }
    }

    /** 円 */
    public static final class CircleGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CircleGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CircleGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CircleGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public CircleGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "circle");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public CircleGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 中心 [X, Y] */
        public List<Double> getCenter() {
            return Json.read(json.get("center"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getCenter()} を書く。null ならフィールドを除く */
        public CircleGeometry withCenter(List<Double> value) {
            put("center", value);
            return this;
        }

        /** 半径。0 より大きい */
        public Double getRadius() {
            return Json.read(json.get("radius"), Json::number);
        }

        /** {@link #getRadius()} を書く。null ならフィールドを除く */
        public CircleGeometry withRadius(Double value) {
            put("radius", value);
            return this;
        }
    }

    /** 円弧。始まりの角度から終わりの角度へ、反時計回りにたどる */
    public static final class ArcGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ArcGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ArcGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ArcGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public ArcGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "arc");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public ArcGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 中心 [X, Y] */
        public List<Double> getCenter() {
            return Json.read(json.get("center"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getCenter()} を書く。null ならフィールドを除く */
        public ArcGeometry withCenter(List<Double> value) {
            put("center", value);
            return this;
        }

        /** 半径。0 より大きい */
        public Double getRadius() {
            return Json.read(json.get("radius"), Json::number);
        }

        /** {@link #getRadius()} を書く。null ならフィールドを除く */
        public ArcGeometry withRadius(Double value) {
            put("radius", value);
            return this;
        }

        /** 始まりの角度（度） */
        public Double getStartAngle() {
            return Json.read(json.get("start_angle"), Json::number);
        }

        /** {@link #getStartAngle()} を書く。null ならフィールドを除く */
        public ArcGeometry withStartAngle(Double value) {
            put("start_angle", value);
            return this;
        }

        /** 終わりの角度（度） */
        public Double getEndAngle() {
            return Json.read(json.get("end_angle"), Json::number);
        }

        /** {@link #getEndAngle()} を書く。null ならフィールドを除く */
        public ArcGeometry withEndAngle(Double value) {
            put("end_angle", value);
            return this;
        }
    }

    /** 楕円か楕円の弧。始まりの角度から終わりの角度へ、反時計回りにたどる。閉じた楕円は 0 度から 360 度。マイナーバージョン 11 から */
    public static final class EllipseGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public EllipseGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static EllipseGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new EllipseGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public EllipseGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "ellipse");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public EllipseGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 中心 [X, Y] */
        public List<Double> getCenter() {
            return Json.read(json.get("center"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getCenter()} を書く。null ならフィールドを除く */
        public EllipseGeometry withCenter(List<Double> value) {
            put("center", value);
            return this;
        }

        /** 長軸の端の点 [X, Y]。中心と違う点 */
        public List<Double> getMajor() {
            return Json.read(json.get("major"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getMajor()} を書く。null ならフィールドを除く */
        public EllipseGeometry withMajor(List<Double> value) {
            put("major", value);
            return this;
        }

        /** 短軸の長軸に対する比。0 より大きく 1 以下 */
        public Double getRatio() {
            return Json.read(json.get("ratio"), Json::number);
        }

        /** {@link #getRatio()} を書く。null ならフィールドを除く */
        public EllipseGeometry withRatio(Double value) {
            put("ratio", value);
            return this;
        }

        /** 始まりの角度（度）。楕円を円に引き延ばしたときの角度 */
        public Double getStartAngle() {
            return Json.read(json.get("start_angle"), Json::number);
        }

        /** {@link #getStartAngle()} を書く。null ならフィールドを除く */
        public EllipseGeometry withStartAngle(Double value) {
            put("start_angle", value);
            return this;
        }

        /** 終わりの角度（度）。楕円を円に引き延ばしたときの角度 */
        public Double getEndAngle() {
            return Json.read(json.get("end_angle"), Json::number);
        }

        /** {@link #getEndAngle()} を書く。null ならフィールドを除く */
        public EllipseGeometry withEndAngle(Double value) {
            put("end_angle", value);
            return this;
        }
    }

    /** 頂点を結んだ折れ線。幅は持たない */
    public static final class PolylineGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PolylineGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PolylineGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PolylineGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public PolylineGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "polyline");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public PolylineGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 頂点の [X, Y] の並び。2 つ以上 */
        public List<List<Double>> getPoints() {
            return Json.read(json.get("points"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public PolylineGeometry withPoints(List<List<Double>> value) {
            put("points", value);
            return this;
        }

        /** 頂点ごとの、次の頂点への弧の膨らみ（中心角の 4 分の 1 の正接。正は反時計回り）。points と同じ数。書かなければどれも 0 */
        public List<Double> getBulges() {
            return Json.read(json.get("bulges"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getBulges()} を書く。null ならフィールドを除く */
        public PolylineGeometry withBulges(List<Double> value) {
            put("bulges", value);
            return this;
        }

        /** 最後の頂点から最初の頂点へ結ぶ */
        public Boolean getClosed() {
            return Json.read(json.get("closed"), Json::bool);
        }

        /** {@link #getClosed()} を書く。null ならフィールドを除く */
        public PolylineGeometry withClosed(Boolean value) {
            put("closed", value);
            return this;
        }
    }

    /** 1 点か 2 点の間に置く文字。置き換えるときは、位置合わせを元の値のままにし、書かない幅の倍率・斜体・反転も元の値を受け継ぐ。足すときは、2 点目がなければ書かない位置合わせを左の基準線にし、幅の倍率 1・斜体なし・反転なしにする */
    public static final class TextGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public TextGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static TextGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new TextGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public TextGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "text");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public TextGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 内容。1 行 */
        public String getContent() {
            return Json.read(json.get("content"), Json::string);
        }

        /** {@link #getContent()} を書く。null ならフィールドを除く */
        public TextGeometry withContent(String value) {
            put("content", value);
            return this;
        }

        /** 基点 [X, Y]。2 点の間に合わせる文字では 1 点目 */
        public List<Double> getPosition() {
            return Json.read(json.get("position"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public TextGeometry withPosition(List<Double> value) {
            put("position", value);
            return this;
        }

        /** 2 点の間に合わせる文字の 2 点目 [X, Y]。合わせ方（fit）と一緒に書く。置き換えでは、1 点に置く文字と 2 点の間に合わせる文字を入れ替えられない。マイナーバージョン 17 から */
        public List<Double> getEnd() {
            return Json.read(json.get("end"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public TextGeometry withEnd(List<Double> value) {
            put("end", value);
            return this;
        }

        /** 2 点の間への合わせ方。2 点目（end）と一緒に書く。マイナーバージョン 17 から */
        public String getFit() {
            return Json.read(json.get("fit"), Json::string);
        }

        /** {@link #getFit()} を書く。null ならフィールドを除く */
        public TextGeometry withFit(String value) {
            put("fit", value);
            return this;
        }

        /** 1 点に置く文字の水平の位置合わせ。left のときは entities が省き、足すときも省けば left。2 点の間に合わせる文字には書けない。置き換えるときは元と同じ値だけを受ける。マイナーバージョン 69 から */
        public String getHorizontal() {
            return Json.read(json.get("horizontal"), Json::string);
        }

        /** {@link #getHorizontal()} を書く。null ならフィールドを除く */
        public TextGeometry withHorizontal(String value) {
            put("horizontal", value);
            return this;
        }

        /** 1 点に置く文字の垂直の位置合わせ。baseline のときは entities が省き、足すときも省けば baseline。2 点の間に合わせる文字には書けない。置き換えるときは元と同じ値だけを受ける。マイナーバージョン 69 から */
        public String getVertical() {
            return Json.read(json.get("vertical"), Json::string);
        }

        /** {@link #getVertical()} を書く。null ならフィールドを除く */
        public TextGeometry withVertical(String value) {
            put("vertical", value);
            return this;
        }

        /** 高さ。0 より大きい */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public TextGeometry withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 高さ（height）を用紙の mm で表すか。実寸の空間の文字が用紙の長さで高さを持つとき（JWW）、entities は真を返す。足す・置き換えるときに真を書けば、高さを用紙の mm として渡す。偽のときは entities が省き、省けば高さを点と同じ単位とする。マイナーバージョン 93 から */
        public Boolean getHeightOnPaper() {
            return Json.read(json.get("height_on_paper"), Json::bool);
        }

        /** {@link #getHeightOnPaper()} を書く。null ならフィールドを除く */
        public TextGeometry withHeightOnPaper(Boolean value) {
            put("height_on_paper", value);
            return this;
        }

        /** 回転（度）。2 点の間に合わせる文字では、1 点目から 2 点目への向きと同じでなければならない */
        public Double getRotation() {
            return Json.read(json.get("rotation"), Json::number);
        }

        /** {@link #getRotation()} を書く。null ならフィールドを除く */
        public TextGeometry withRotation(Double value) {
            put("rotation", value);
            return this;
        }

        /** 幅の倍率。0 より大きい。1 のときは entities が省き、足すときも省けば 1、置き換えるときは省けば元の値を受け継ぐ。マイナーバージョン 69 から */
        public Double getWidthFactor() {
            return Json.read(json.get("width_factor"), Json::number);
        }

        /** {@link #getWidthFactor()} を書く。null ならフィールドを除く */
        public TextGeometry withWidthFactor(Double value) {
            put("width_factor", value);
            return this;
        }

        /** 斜体の角度（度）。0 のときは entities が省き、足すときも省けば 0、置き換えるときは省けば元の値を受け継ぐ。マイナーバージョン 69 から */
        public Double getOblique() {
            return Json.read(json.get("oblique"), Json::number);
        }

        /** {@link #getOblique()} を書く。null ならフィールドを除く */
        public TextGeometry withOblique(Double value) {
            put("oblique", value);
            return this;
        }

        /** 左右を裏返すか。偽のときは entities が省き、足すときも省けば偽、置き換えるときは省けば元の値を受け継ぐ。マイナーバージョン 69 から */
        public Boolean getBackward() {
            return Json.read(json.get("backward"), Json::bool);
        }

        /** {@link #getBackward()} を書く。null ならフィールドを除く */
        public TextGeometry withBackward(Boolean value) {
            put("backward", value);
            return this;
        }

        /** 上下を反転するか。偽のときは entities が省き、足すときも省けば偽、置き換えるときは省けば元の値を受け継ぐ。マイナーバージョン 69 から */
        public Boolean getUpsideDown() {
            return Json.read(json.get("upside_down"), Json::bool);
        }

        /** {@link #getUpsideDown()} を書く。null ならフィールドを除く */
        public TextGeometry withUpsideDown(Boolean value) {
            put("upside_down", value);
            return this;
        }

        /** 文字スタイルの元の名前。entities は返し、足すときは図面にある名前を指す（省けば Standard）。DXF に文字スタイルの定義がないときは Standard だけを受ける。置き換えるときは、省けば元の名前を保ち、DXF・DWG は定義のある別の文字スタイルも受ける。style_id と一緒に書くなら、同じ文字スタイルを指す。マイナーバージョン 12 から */
        public String getStyle() {
            return Json.read(json.get("style"), Json::string);
        }

        /** {@link #getStyle()} を書く。null ならフィールドを除く */
        public TextGeometry withStyle(String value) {
            put("style", value);
            return this;
        }

        /** 文字スタイルの ID。tables が返したもの。entities は、名前で引いた文字スタイルの ID を返す。足す・置き換えるときは、名前の代わりに書ける（名前より先に使う）。同じ名前（大文字と小文字を区別しない）の項目が複数あれば書き戻せない。マイナーバージョン 23 から */
        public String getStyleId() {
            return Json.read(json.get("style_id"), Json::string);
        }

        /** {@link #getStyleId()} を書く。null ならフィールドを除く */
        public TextGeometry withStyleId(String value) {
            put("style_id", value);
            return this;
        }
    }

    /**
     * 1 点に置く文字の水平の位置合わせ。middle は水平と垂直の両方を外形の中央に合わせる（DXF の 72 = 4）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class TextHorizontal {
        private TextHorizontal() {}

        public static final String LEFT = "left";

        public static final String CENTER = "center";

        public static final String RIGHT = "right";

        public static final String MIDDLE = "middle";
    }

    /**
     * 1 点に置く文字の垂直の位置合わせ
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class TextVertical {
        private TextVertical() {}

        public static final String BASELINE = "baseline";

        public static final String BOTTOM = "bottom";

        public static final String MIDDLE = "middle";

        public static final String TOP = "top";
    }

    /**
     * 2 点の間への合わせ方。aligned は縦横の比を保って高さも変え、fit は高さを保って幅だけを変える
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class TextFit {
        private TextFit() {}

        public static final String ALIGNED = "aligned";

        public static final String FIT = "fit";
    }

    /** 書式つきの文字（DXF の MTEXT）。置き換えるときは、枠の高さ・書き進める向き・行送り・背景・高さの意味を元の値のままにする。足すときは、枠の高さなし・左から右・行送り 1 倍・背景なしにする。マイナーバージョン 13 から */
    public static final class FormattedTextGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public FormattedTextGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static FormattedTextGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new FormattedTextGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public FormattedTextGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "formatted_text");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public FormattedTextGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 内容。書式の符号（\P の改行など）を含めた、元の形式の内容のまま */
        public String getContent() {
            return Json.read(json.get("content"), Json::string);
        }

        /** {@link #getContent()} を書く。null ならフィールドを除く */
        public FormattedTextGeometry withContent(String value) {
            put("content", value);
            return this;
        }

        /** 基点 [X, Y] */
        public List<Double> getPosition() {
            return Json.read(json.get("position"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public FormattedTextGeometry withPosition(List<Double> value) {
            put("position", value);
            return this;
        }

        /** 高さ。0 より大きい */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public FormattedTextGeometry withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 回転（度） */
        public Double getRotation() {
            return Json.read(json.get("rotation"), Json::number);
        }

        /** {@link #getRotation()} を書く。null ならフィールドを除く */
        public FormattedTextGeometry withRotation(Double value) {
            put("rotation", value);
            return this;
        }

        /** 基点に合わせる枠の位置 */
        public String getAttachment() {
            return Json.read(json.get("attachment"), Json::string);
        }

        /** {@link #getAttachment()} を書く。null ならフィールドを除く */
        public FormattedTextGeometry withAttachment(String value) {
            put("attachment", value);
            return this;
        }

        /** 折り返す枠の幅。0 より大きい。書かなければ折り返さない */
        public Double getWidth() {
            return Json.read(json.get("width"), Json::number);
        }

        /** {@link #getWidth()} を書く。null ならフィールドを除く */
        public FormattedTextGeometry withWidth(Double value) {
            put("width", value);
            return this;
        }

        /** 文字スタイルの元の名前。entities は返し、足すときは図面にある名前を指す（省けば Standard）。置き換えるときは、省けば元の名前を保ち、DXF・DWG は定義のある別の文字スタイルも受ける。style_id と一緒に書くなら、同じ文字スタイルを指す */
        public String getStyle() {
            return Json.read(json.get("style"), Json::string);
        }

        /** {@link #getStyle()} を書く。null ならフィールドを除く */
        public FormattedTextGeometry withStyle(String value) {
            put("style", value);
            return this;
        }

        /** 文字スタイルの ID。tables が返したもの。entities は、名前で引いた文字スタイルの ID を返す。足す・置き換えるときは、名前の代わりに書ける（名前より先に使う）。同じ名前（大文字と小文字を区別しない）の項目が複数あれば書き戻せない。マイナーバージョン 23 から */
        public String getStyleId() {
            return Json.read(json.get("style_id"), Json::string);
        }

        /** {@link #getStyleId()} を書く。null ならフィールドを除く */
        public FormattedTextGeometry withStyleId(String value) {
            put("style_id", value);
            return this;
        }
    }

    /** スプライン（NURBS）。制御点で決まるもの（マイナーバージョン 15 から）と、フィット点で決まるもの（マイナーバージョン 18 から）がある。フィット点で決まるものは、ノットと制御点を空にし、フィット点（fit）と、あれば両端の接線を持つ。元の図形に制御点やノットもあるときは形の値を返さず、置き換えない。置き換えでは、制御点で決まるものとフィット点で決まるものを入れ替えない */
    public static final class SplineGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SplineGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SplineGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SplineGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public SplineGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "spline");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public SplineGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 次数。1 以上 */
        public Long getDegree() {
            return Json.read(json.get("degree"), Json::integer);
        }

        /** {@link #getDegree()} を書く。null ならフィールドを除く */
        public SplineGeometry withDegree(Long value) {
            put("degree", value);
            return this;
        }

        /** ノットの並び。周期的でなければ、制御点の数と次数と 1 の和の数。フィット点で決まるものは空 */
        public List<Double> getKnots() {
            return Json.read(json.get("knots"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getKnots()} を書く。null ならフィールドを除く */
        public SplineGeometry withKnots(List<Double> value) {
            put("knots", value);
            return this;
        }

        /** 制御点の [X, Y] の並び。次数より多い。フィット点で決まるものは空 */
        public List<List<Double>> getControl() {
            return Json.read(json.get("control"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getControl()} を書く。null ならフィールドを除く */
        public SplineGeometry withControl(List<List<Double>> value) {
            put("control", value);
            return this;
        }

        /** 制御点ごとの重み。0 より大きい。有理のスプラインだけが持ち、書かなければ有理でない */
        public List<Double> getWeights() {
            return Json.read(json.get("weights"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getWeights()} を書く。null ならフィールドを除く */
        public SplineGeometry withWeights(List<Double> value) {
            put("weights", value);
            return this;
        }

        /** フィット点の [X, Y] の並び。2 つ以上。書けば、ノットと制御点は空で、重みは書かない。マイナーバージョン 18 から */
        public List<List<Double>> getFit() {
            return Json.read(json.get("fit"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getFit()} を書く。null ならフィールドを除く */
        public SplineGeometry withFit(List<List<Double>> value) {
            put("fit", value);
            return this;
        }

        /** フィット点で決まるスプラインの、始まりの接線の向き [X, Y]。0 でない。書かなければ読む側が決める。マイナーバージョン 18 から */
        public List<Double> getStartTangent() {
            return Json.read(json.get("start_tangent"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getStartTangent()} を書く。null ならフィールドを除く */
        public SplineGeometry withStartTangent(List<Double> value) {
            put("start_tangent", value);
            return this;
        }

        /** フィット点で決まるスプラインの、終わりの接線の向き [X, Y]。0 でない。書かなければ読む側が決める。マイナーバージョン 18 から */
        public List<Double> getEndTangent() {
            return Json.read(json.get("end_tangent"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getEndTangent()} を書く。null ならフィールドを除く */
        public SplineGeometry withEndTangent(List<Double> value) {
            put("end_tangent", value);
            return this;
        }

        /** 閉じている */
        public Boolean getClosed() {
            return Json.read(json.get("closed"), Json::bool);
        }

        /** {@link #getClosed()} を書く。null ならフィールドを除く */
        public SplineGeometry withClosed(Boolean value) {
            put("closed", value);
            return this;
        }

        /** 周期的 */
        public Boolean getPeriodic() {
            return Json.read(json.get("periodic"), Json::bool);
        }

        /** {@link #getPeriodic()} を書く。null ならフィールドを除く */
        public SplineGeometry withPeriodic(Boolean value) {
            put("periodic", value);
            return this;
        }
    }

    /** 寸法。種類（kind）ごとに、その種類の定義点のフィールドを持つ。測定値（measurement）は元の形式が保存した値で、定義点から測り直さない。寸法を描いた部品（ブロック）は形の値に含めない。置き換え（DXF と DWG の DIMENSION・対応する ARC_DIMENSION）では定義点と文字を書き直し、測定値を測り直して表示の部品を作り直す（マイナーバージョン 74 から。それまでは置き換えも change.edit.unsupported だった）。measurement は省くか元と同じ値を書く。通常寸法 7 種は対応する DXF・DWG に、弧長寸法は R2004 以降の対応形式に追加できる。DWG の弧長寸法には ARC_DIMENSION クラスが必要。マイナーバージョン 19 から */
    public static final class DimensionGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DimensionGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DimensionGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DimensionGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public DimensionGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "dimension");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public DimensionGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 寸法の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public DimensionGeometry withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 1 本目の補助線の点か、測る角度の 1 本目の線の点か、円弧の始めの点 [X, Y]。linear・aligned・angular・arc_length が持つ */
        public List<Double> getFirst() {
            return Json.read(json.get("first"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getFirst()} を書く。null ならフィールドを除く */
        public DimensionGeometry withFirst(List<Double> value) {
            put("first", value);
            return this;
        }

        /** 2 本目の補助線の点か、測る角度の 2 本目の線の点か、円弧の終わりの点 [X, Y]。linear・aligned・angular・arc_length が持つ */
        public List<Double> getSecond() {
            return Json.read(json.get("second"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getSecond()} を書く。null ならフィールドを除く */
        public DimensionGeometry withSecond(List<Double> value) {
            put("second", value);
            return this;
        }

        /** 寸法線が通る点 [X, Y]。linear・aligned が持つ */
        public List<Double> getLine() {
            return Json.read(json.get("line"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getLine()} を書く。null ならフィールドを除く */
        public DimensionGeometry withLine(List<Double> value) {
            put("line", value);
            return this;
        }

        /** 測る向き（度）。linear が持つ */
        public Double getRotation() {
            return Json.read(json.get("rotation"), Json::number);
        }

        /** {@link #getRotation()} を書く。null ならフィールドを除く */
        public DimensionGeometry withRotation(Double value) {
            put("rotation", value);
            return this;
        }

        /** 補助線の傾き（度）。傾けなければ 0。linear・aligned が持つ */
        public Double getOblique() {
            return Json.read(json.get("oblique"), Json::number);
        }

        /** {@link #getOblique()} を書く。null ならフィールドを除く */
        public DimensionGeometry withOblique(Double value) {
            put("oblique", value);
            return this;
        }

        /** 角度の頂点 [X, Y]。angular が持つ */
        public List<Double> getVertex() {
            return Json.read(json.get("vertex"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getVertex()} を書く。null ならフィールドを除く */
        public DimensionGeometry withVertex(List<Double> value) {
            put("vertex", value);
            return this;
        }

        /** 1 本目の線の始点と終点 [[X, Y], [X, Y]]。angular_lines が持つ */
        public List<List<Double>> getFirstLine() {
            return Json.read(json.get("first_line"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getFirstLine()} を書く。null ならフィールドを除く */
        public DimensionGeometry withFirstLine(List<List<Double>> value) {
            put("first_line", value);
            return this;
        }

        /** 2 本目の線の始点と終点 [[X, Y], [X, Y]]。angular_lines が持つ */
        public List<List<Double>> getSecondLine() {
            return Json.read(json.get("second_line"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getSecondLine()} を書く。null ならフィールドを除く */
        public DimensionGeometry withSecondLine(List<List<Double>> value) {
            put("second_line", value);
            return this;
        }

        /** 寸法の弧が通る点 [X, Y]。angular・angular_lines・arc_length が持つ */
        public List<Double> getArc() {
            return Json.read(json.get("arc"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getArc()} を書く。null ならフィールドを除く */
        public DimensionGeometry withArc(List<Double> value) {
            put("arc", value);
            return this;
        }

        /** 中心 [X, Y]。arc_length・radius が持つ */
        public List<Double> getCenter() {
            return Json.read(json.get("center"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getCenter()} を書く。null ならフィールドを除く */
        public DimensionGeometry withCenter(List<Double> value) {
            put("center", value);
            return this;
        }

        /** 円の上の点 [X, Y]。radius・diameter が持つ */
        public List<Double> getChord() {
            return Json.read(json.get("chord"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getChord()} を書く。null ならフィールドを除く */
        public DimensionGeometry withChord(List<Double> value) {
            put("chord", value);
            return this;
        }

        /** chord と向かい合う円の上の点 [X, Y]。diameter が持つ */
        public List<Double> getOpposite() {
            return Json.read(json.get("opposite"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getOpposite()} を書く。null ならフィールドを除く */
        public DimensionGeometry withOpposite(List<Double> value) {
            put("opposite", value);
            return this;
        }

        /** 引出線の長さ。radius・diameter が持つ */
        public Double getLeader() {
            return Json.read(json.get("leader"), Json::number);
        }

        /** {@link #getLeader()} を書く。null ならフィールドを除く */
        public DimensionGeometry withLeader(Double value) {
            put("leader", value);
            return this;
        }

        /** 原点 [X, Y]。ordinate が持つ */
        public List<Double> getOrigin() {
            return Json.read(json.get("origin"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getOrigin()} を書く。null ならフィールドを除く */
        public DimensionGeometry withOrigin(List<Double> value) {
            put("origin", value);
            return this;
        }

        /** 測る点 [X, Y]。ordinate が持つ */
        public List<Double> getFeature() {
            return Json.read(json.get("feature"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getFeature()} を書く。null ならフィールドを除く */
        public DimensionGeometry withFeature(List<Double> value) {
            put("feature", value);
            return this;
        }

        /** 引出線の終点 [X, Y]。ordinate が持つ */
        public List<Double> getLeaderEnd() {
            return Json.read(json.get("leader_end"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getLeaderEnd()} を書く。null ならフィールドを除く */
        public DimensionGeometry withLeaderEnd(List<Double> value) {
            put("leader_end", value);
            return this;
        }

        /** 測る座標の軸。ordinate が持つ */
        public String getAxis() {
            return Json.read(json.get("axis"), Json::string);
        }

        /** {@link #getAxis()} を書く。null ならフィールドを除く */
        public DimensionGeometry withAxis(String value) {
            put("axis", value);
            return this;
        }

        /** 寸法値の文字の書き方 */
        public String getLabel() {
            return Json.read(json.get("label"), Json::string);
        }

        /** {@link #getLabel()} を書く。null ならフィールドを除く */
        public DimensionGeometry withLabel(String value) {
            put("label", value);
            return this;
        }

        /** 利用者が書いた寸法値の文字の元の内容。label が override のときだけ持つ。測定値に置き換える符号（DXF の &lt;&gt;）と書式の符号もそのまま持つ */
        public String getContent() {
            return Json.read(json.get("content"), Json::string);
        }

        /** {@link #getContent()} を書く。null ならフィールドを除く */
        public DimensionGeometry withContent(String value) {
            put("content", value);
            return this;
        }

        /** 元の形式が保存した測定値。単位と倍率は measurement_key のフィールドに従う */
        public Double getMeasurement() {
            return Json.read(json.get("measurement"), Json::number);
        }

        /** {@link #getMeasurement()} を書く。null ならフィールドを除く */
        public DimensionGeometry withMeasurement(Double value) {
            put("measurement", value);
            return this;
        }

        /** measurement の形式とフィールドを指すキー（DXF の DIMENSION の 42 なら dxf.DIMENSION.42）。measurement と一緒に持つ */
        public String getMeasurementKey() {
            return Json.read(json.get("measurement_key"), Json::string);
        }

        /** {@link #getMeasurementKey()} を書く。null ならフィールドを除く */
        public DimensionGeometry withMeasurementKey(String value) {
            put("measurement_key", value);
            return this;
        }

        /** 寸法値の文字の中央の点 [X, Y]。元の形式が持たなければ書かない */
        public List<Double> getTextPosition() {
            return Json.read(json.get("text_position"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getTextPosition()} を書く。null ならフィールドを除く */
        public DimensionGeometry withTextPosition(List<Double> value) {
            put("text_position", value);
            return this;
        }

        /** 寸法値の文字の回転（度）。寸法線に沿わせるなら書かない */
        public Double getTextRotation() {
            return Json.read(json.get("text_rotation"), Json::number);
        }

        /** {@link #getTextRotation()} を書く。null ならフィールドを除く */
        public DimensionGeometry withTextRotation(Double value) {
            put("text_rotation", value);
            return this;
        }

        /** 寸法スタイルの元の名前 */
        public String getStyle() {
            return Json.read(json.get("style"), Json::string);
        }

        /** {@link #getStyle()} を書く。null ならフィールドを除く */
        public DimensionGeometry withStyle(String value) {
            put("style", value);
            return this;
        }

        /** 寸法スタイルの ID。tables が返したもの。名前で引いた寸法スタイルがなければ書かない。置き換えるときは、名前と同じ寸法スタイルを指す ID だけを受ける。マイナーバージョン 23 から */
        public String getStyleId() {
            return Json.read(json.get("style_id"), Json::string);
        }

        /** {@link #getStyleId()} を書く。null ならフィールドを除く */
        public DimensionGeometry withStyleId(String value) {
            put("style_id", value);
            return this;
        }
    }

    /** 引出線（DXF・DWG の LEADER、決定 0177）。注記（MTEXT など）は別の要素で、annotation がその ID を指す。置き換えるときは寸法スタイルと注記を変えず、経路・曲線か・矢印を書き直す。足すときの注記は、同じ空間か用紙の MTEXT だけを指せる（マイナーバージョン 36 から。それまでは注記を持てなかった）。DWG は置き換えと追加を書き戻すが、矢印のフラグを必ず持つので、arrow を書かない引出線は書けない（マイナーバージョン 36 から。それまでは R2004 までの置き換えだけ）。マイナーバージョン 31 から */
    public static final class LeaderGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public LeaderGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static LeaderGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new LeaderGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public LeaderGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "leader");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public LeaderGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 経路の頂点 [[X, Y], ...]。矢印の側から並べる。2 つ以上 */
        public List<List<Double>> getPath() {
            return Json.read(json.get("path"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getPath()} を書く。null ならフィールドを除く */
        public LeaderGeometry withPath(List<List<Double>> value) {
            put("path", value);
            return this;
        }

        /** 頂点を通る曲線で結ぶか。偽なら折れ線 */
        public Boolean getSpline() {
            return Json.read(json.get("spline"), Json::bool);
        }

        /** {@link #getSpline()} を書く。null ならフィールドを除く */
        public LeaderGeometry withSpline(Boolean value) {
            put("spline", value);
            return this;
        }

        /** 始点に矢印を付けるか。書かなければ寸法スタイルに従う */
        public Boolean getArrow() {
            return Json.read(json.get("arrow"), Json::bool);
        }

        /** {@link #getArrow()} を書く。null ならフィールドを除く */
        public LeaderGeometry withArrow(Boolean value) {
            put("arrow", value);
            return this;
        }

        /** 注記の要素の ID。同じ空間か用紙の要素で、entities が返したもの。注記がなければ書かない。置き換えるときは元と同じ ID だけを受ける。足すときは、同じ空間か用紙の書式つきの文字（MTEXT）を指す */
        public String getAnnotation() {
            return Json.read(json.get("annotation"), Json::string);
        }

        /** {@link #getAnnotation()} を書く。null ならフィールドを除く */
        public LeaderGeometry withAnnotation(String value) {
            put("annotation", value);
            return this;
        }

        /** 寸法スタイルの元の名前。足すときは図面にある寸法スタイルの名前を指す。置き換えるときは元と同じ名前だけを受ける */
        public String getStyle() {
            return Json.read(json.get("style"), Json::string);
        }

        /** {@link #getStyle()} を書く。null ならフィールドを除く */
        public LeaderGeometry withStyle(String value) {
            put("style", value);
            return this;
        }

        /** 寸法スタイルの ID。tables が返したもの。entities は、名前で引いた寸法スタイルの ID を返す。足す・置き換えるときは、名前と同じ寸法スタイルを指す ID だけを受ける */
        public String getStyleId() {
            return Json.read(json.get("style_id"), Json::string);
        }

        /** {@link #getStyleId()} を書く。null ならフィールドを除く */
        public LeaderGeometry withStyleId(String value) {
            put("style_id", value);
            return this;
        }
    }

    /** 引出線つきの注記（DXF・DWG の MULTILEADER、決定 0185）。注記は形の中にあり、content と text・symbol で種類と中身を示す。置き換えるときは枝の線の頂点・集まる点・折れ曲がりだけを変えられ、ほかのフィールドは元の値のままにする。DXF だけが置き換えを書き戻し、枝と線の数と、集まる点と折れ曲がりの有無は元と同じでなければならない。足すことと DWG の書き戻しは、まだしない。マイナーバージョン 36 から */
    public static final class CalloutGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CalloutGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CalloutGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CalloutGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public CalloutGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "callout");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public CalloutGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 枝。入力の順 */
        public List<CalloutBranch> getBranches() {
            return Json.read(json.get("branches"), v0 -> Json.list(v0, CalloutBranch::of));
        }

        /** {@link #getBranches()} を書く。null ならフィールドを除く */
        public CalloutGeometry withBranches(List<CalloutBranch> value) {
            put("branches", value);
            return this;
        }

        /** 線の引き方 */
        public String getPath() {
            return Json.read(json.get("path"), Json::string);
        }

        /** {@link #getPath()} を書く。null ならフィールドを除く */
        public CalloutGeometry withPath(String value) {
            put("path", value);
            return this;
        }

        /** 線を注記に、水平の線（ランディング）でつなぐか */
        public Boolean getLanding() {
            return Json.read(json.get("landing"), Json::bool);
        }

        /** {@link #getLanding()} を書く。null ならフィールドを除く */
        public CalloutGeometry withLanding(Boolean value) {
            put("landing", value);
            return this;
        }

        /** 端部記号の大きさ */
        public Double getArrowSize() {
            return Json.read(json.get("arrow_size"), Json::number);
        }

        /** {@link #getArrowSize()} を書く。null ならフィールドを除く */
        public CalloutGeometry withArrowSize(Double value) {
            put("arrow_size", value);
            return this;
        }

        /** 大きさに掛ける倍率 */
        public Double getScale() {
            return Json.read(json.get("scale"), Json::number);
        }

        /** {@link #getScale()} を書く。null ならフィールドを除く */
        public CalloutGeometry withScale(Double value) {
            put("scale", value);
            return this;
        }

        /** 注記の種類 */
        public String getContent() {
            return Json.read(json.get("content"), Json::string);
        }

        /** {@link #getContent()} を書く。null ならフィールドを除く */
        public CalloutGeometry withContent(String value) {
            put("content", value);
            return this;
        }

        /** 注記の書式つきの文字の元の内容。content が text のときだけ持つ */
        public String getText() {
            return Json.read(json.get("text"), Json::string);
        }

        /** {@link #getText()} を書く。null ならフィールドを除く */
        public CalloutGeometry withText(String value) {
            put("text", value);
            return this;
        }

        /** 注記の記号のブロックの名前。content が symbol のときだけ持つ */
        public String getSymbol() {
            return Json.read(json.get("symbol"), Json::string);
        }

        /** {@link #getSymbol()} を書く。null ならフィールドを除く */
        public CalloutGeometry withSymbol(String value) {
            put("symbol", value);
            return this;
        }
    }

    /** 引出線つきの注記の枝。何本かの線が 1 点に集まり、折れ曲がりで注記につながる */
    public static final class CalloutBranch extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CalloutBranch(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CalloutBranch of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CalloutBranch(json);
        }

        /** 空のオブジェクトから作る */
        public CalloutBranch() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 線ごとの頂点 [[[X, Y], ...], ...]。矢印の側から並べ、集まる点は含めない。線ごとに 1 つ以上 */
        public List<List<List<Double>>> getLines() {
            return Json.read(json.get("lines"), v0 -> Json.list(v0, v1 -> Json.list(v1, v2 -> Json.list(v2, Json::number))));
        }

        /** {@link #getLines()} を書く。null ならフィールドを除く */
        public CalloutBranch withLines(List<List<List<Double>>> value) {
            put("lines", value);
            return this;
        }

        /** 線が集まる点 [X, Y]。元の形式が持たなければ書かない */
        public List<Double> getEnd() {
            return Json.read(json.get("end"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public CalloutBranch withEnd(List<Double> value) {
            put("end", value);
            return this;
        }

        /** 集まる点から注記への折れ曲がり。なければ書かない */
        public CalloutDogleg getDogleg() {
            return Json.read(json.get("dogleg"), CalloutDogleg::of);
        }

        /** {@link #getDogleg()} を書く。null ならフィールドを除く */
        public CalloutBranch withDogleg(CalloutDogleg value) {
            put("dogleg", value);
            return this;
        }
    }

    /** 枝の折れ曲がり */
    public static final class CalloutDogleg extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CalloutDogleg(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CalloutDogleg of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CalloutDogleg(json);
        }

        /** 空のオブジェクトから作る */
        public CalloutDogleg() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 向き [X, Y]。長さは意味を持たない */
        public List<Double> getDirection() {
            return Json.read(json.get("direction"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getDirection()} を書く。null ならフィールドを除く */
        public CalloutDogleg withDirection(List<Double> value) {
            put("direction", value);
            return this;
        }

        /** 長さ */
        public Double getLength() {
            return Json.read(json.get("length"), Json::number);
        }

        /** {@link #getLength()} を書く。null ならフィールドを除く */
        public CalloutDogleg withLength(Double value) {
            put("length", value);
            return this;
        }
    }

    /**
     * 引出線つきの注記の線の引き方。straight は折れ線、spline は頂点を通る曲線、hidden は線を描かない
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class CalloutPath {
        private CalloutPath() {}

        public static final String STRAIGHT = "straight";

        public static final String SPLINE = "spline";

        public static final String HIDDEN = "hidden";
    }

    /**
     * 引出線つきの注記の中身の種類。none は注記を持たず、text は書式つきの文字、symbol は記号（バルーンなどの囲み）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class CalloutContent {
        private CalloutContent() {}

        public static final String NONE = "none";

        public static final String TEXT = "text";

        public static final String SYMBOL = "symbol";
    }

    /** 表（DXF・DWG の ACAD_TABLE、決定 0113）。挿入点・行の向き・行の高さ・列の幅と、行ごとのセルの並びを持つ。表のスタイル・セルの書式・型のある値・表示の部品（ブロック）は形の値に含めない。置き換え（DXF の ACAD_TABLE）では、行と列の数・セルの結合・文字でないセル（記号）を変えず、挿入点・行の向き・行の高さ・列の幅・文字と空のセルの内容と回転を書き直し、表示の部品を作り直す。R2004 以降の DXF で Standard スタイルを使って追加できる。R2004 DWG では ACAD_TABLE クラスと読み取れる Standard 表スタイルのある図面に、未結合・無回転の文字と空のセルの表を追加できる。既存の対応する DWG 表ではセル文字・行高さ・列幅・向きの変更と平行移動も扱う。マイナーバージョン 74 から */
    public static final class TableGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public TableGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static TableGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new TableGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public TableGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "table");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public TableGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 挿入点 [X, Y] */
        public List<Double> getPosition() {
            return Json.read(json.get("position"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public TableGeometry withPosition(List<Double> value) {
            put("position", value);
            return this;
        }

        /** 行の向き [X, Y]。0 でない */
        public List<Double> getDirection() {
            return Json.read(json.get("direction"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getDirection()} を書く。null ならフィールドを除く */
        public TableGeometry withDirection(List<Double> value) {
            put("direction", value);
            return this;
        }

        /** 上の行からの行の高さ。どれも 0 より大きい。1 つ以上 */
        public List<Double> getRowHeights() {
            return Json.read(json.get("row_heights"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getRowHeights()} を書く。null ならフィールドを除く */
        public TableGeometry withRowHeights(List<Double> value) {
            put("row_heights", value);
            return this;
        }

        /** 左の列からの列の幅。どれも 0 より大きい。1 つ以上 */
        public List<Double> getColumnWidths() {
            return Json.read(json.get("column_widths"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getColumnWidths()} を書く。null ならフィールドを除く */
        public TableGeometry withColumnWidths(List<Double> value) {
            put("column_widths", value);
            return this;
        }

        /** 上の行から、行ごとに左の列から並べたセル。数は行の数と列の数の積 */
        public List<TableCell> getCells() {
            return Json.read(json.get("cells"), v0 -> Json.list(v0, TableCell::of));
        }

        /** {@link #getCells()} を書く。null ならフィールドを除く */
        public TableGeometry withCells(List<TableCell> value) {
            put("cells", value);
            return this;
        }
    }

    /** 表の 1 つのセル */
    public static final class TableCell extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public TableCell(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static TableCell of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new TableCell(json);
        }

        /** 空のオブジェクトから作る */
        public TableCell() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 中身の種類 */
        public String getContent() {
            return Json.read(json.get("content"), Json::string);
        }

        /** {@link #getContent()} を書く。null ならフィールドを除く */
        public TableCell withContent(String value) {
            put("content", value);
            return this;
        }

        /** 書式の符号を含む元の文字列。空でない。content が text のときだけ持つ */
        public String getText() {
            return Json.read(json.get("text"), Json::string);
        }

        /** {@link #getText()} を書く。null ならフィールドを除く */
        public TableCell withText(String value) {
            put("text", value);
            return this;
        }

        /** 記号のブロックの名前。content が symbol のときだけ持つ */
        public String getSymbol() {
            return Json.read(json.get("symbol"), Json::string);
        }

        /** {@link #getSymbol()} を書く。null ならフィールドを除く */
        public TableCell withSymbol(String value) {
            put("symbol", value);
            return this;
        }

        /** 結合して広げる列と行の数 [列, 行]。結合しなければ [1, 1]（省けば [1, 1]） */
        public List<Long> getSpan() {
            return Json.read(json.get("span"), v0 -> Json.list(v0, Json::integer));
        }

        /** {@link #getSpan()} を書く。null ならフィールドを除く */
        public TableCell withSpan(List<Long> value) {
            put("span", value);
            return this;
        }

        /** ほかのセルに結合されて覆われるか。偽のときは省ける */
        public Boolean getCovered() {
            return Json.read(json.get("covered"), Json::bool);
        }

        /** {@link #getCovered()} を書く。null ならフィールドを除く */
        public TableCell withCovered(Boolean value) {
            put("covered", value);
            return this;
        }

        /** 文字か記号の回転。0 のときは省ける */
        public Double getRotation() {
            return Json.read(json.get("rotation"), Json::number);
        }

        /** {@link #getRotation()} を書く。null ならフィールドを除く */
        public TableCell withRotation(Double value) {
            put("rotation", value);
            return this;
        }
    }

    /**
     * 表のセルの中身の種類。empty は空、text は書式つきの文字、symbol は記号（ブロック）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class TableCellContent {
        private TableCellContent() {}

        public static final String EMPTY = "empty";

        public static final String TEXT = "text";

        public static final String SYMBOL = "symbol";
    }

    /** 点（決定 0160・0183）。marker がなければ文書の点の表し方（DXF・DWG の $PDMODE・$PDSIZE）に従う点で、DXF・DWG の POINT と JWW の記号でない点が当たる。marker があれば既定義のマーカーの点で、SFC の点マーカーと JWW の記号の点が当たる。置き換えるときは、描き方（marker があるか）を元のまま保つ。DXF・DWG は marker と construction を持つ点を書かず、JWW の記号でない点は角度 0 だけを、SXF は SFC の点マーカーだけを書く。マイナーバージョン 35 から */
    public static final class PointGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PointGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PointGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PointGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public PointGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "point");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public PointGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 位置 [X, Y] */
        public List<Double> getPosition() {
            return Json.read(json.get("position"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public PointGeometry withPosition(List<Double> value) {
            put("position", value);
            return this;
        }

        /** 回転（度） */
        public Double getRotation() {
            return Json.read(json.get("rotation"), Json::number);
        }

        /** {@link #getRotation()} を書く。null ならフィールドを除く */
        public PointGeometry withRotation(Double value) {
            put("rotation", value);
            return this;
        }

        /** 既定義のマーカー。書かなければ文書の点の表し方に従う */
        public PointMarker getMarker() {
            return Json.read(json.get("marker"), PointMarker::of);
        }

        /** {@link #getMarker()} を書く。null ならフィールドを除く */
        public PointGeometry withMarker(PointMarker value) {
            put("marker", value);
            return this;
        }

        /** 作図の補助の点（JWW の仮点）か。書かなければ偽 */
        public Boolean getConstruction() {
            return Json.read(json.get("construction"), Json::bool);
        }

        /** {@link #getConstruction()} を書く。null ならフィールドを除く */
        public PointGeometry withConstruction(Boolean value) {
            put("construction", value);
            return this;
        }
    }

    /** 既定義のマーカーの表のキーと尺度。マーカーの形は、表示する側がキーから引く */
    public static final class PointMarker extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PointMarker(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PointMarker of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PointMarker(json);
        }

        /** 空のオブジェクトから作る */
        public PointMarker() {
            super(new LinkedHashMap<String, Object>());
        }

        /** マーカーの表の名前空間。sxf.marker（SFC の点マーカー）か jww.point（JWW の記号の点） */
        public String getNamespace() {
            return Json.read(json.get("namespace"), Json::string);
        }

        /** {@link #getNamespace()} を書く。null ならフィールドを除く */
        public PointMarker withNamespace(String value) {
            put("namespace", value);
            return this;
        }

        /** 名前空間の中の元のコード */
        public String getCode() {
            return Json.read(json.get("code"), Json::string);
        }

        /** {@link #getCode()} を書く。null ならフィールドを除く */
        public PointMarker withCode(String value) {
            put("code", value);
            return this;
        }

        /** 尺度 */
        public Double getScale() {
            return Json.read(json.get("scale"), Json::number);
        }

        /** {@link #getScale()} を書く。null ならフィールドを除く */
        public PointMarker withScale(Double value) {
            put("scale", value);
            return this;
        }
    }

    /**
     * 寸法の種類。linear は 2 点を測る向きに、aligned は 2 点を結ぶ向きに測った長さ。angular は頂点から 2 点へ向かう線の、angular_lines は 2 本の線のなす角度。arc_length は円弧の長さ。radius は半径、diameter は直径。ordinate は原点からの X か Y の座標
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class DimensionKind {
        private DimensionKind() {}

        public static final String LINEAR = "linear";

        public static final String ALIGNED = "aligned";

        public static final String ANGULAR = "angular";

        public static final String ANGULAR_LINES = "angular_lines";

        public static final String ARC_LENGTH = "arc_length";

        public static final String RADIUS = "radius";

        public static final String DIAMETER = "diameter";

        public static final String ORDINATE = "ordinate";
    }

    /**
     * 座標の軸
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class DimensionAxis {
        private DimensionAxis() {}

        public static final String X = "x";

        public static final String Y = "y";
    }

    /**
     * 寸法値の文字の書き方。measurement は測定値を書き、override は利用者が書いた文字（content）を書き、hidden は書かない
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class DimensionLabel {
        private DimensionLabel() {}

        public static final String MEASUREMENT = "measurement";

        public static final String OVERRIDE = "override";

        public static final String HIDDEN = "hidden";
    }

    /** 記号（DXF・DWG のブロックの INSERT）。定義の点を、尺度・回転・移動の順に写す。切り抜きは形の値に含めない。置き換えるときは切り抜きを元のままにし、属性は値だけを変えられる。属性を持つ記号の置く点・尺度・回転は変えない（属性ごと動かすなら transform を使う）。足すときは切り抜きを持たない。マイナーバージョン 14 から */
    public static final class SymbolGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SymbolGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SymbolGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SymbolGeometry(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public SymbolGeometry() {
            super(new LinkedHashMap<String, Object>());
            json.put("shape", "symbol");
        }

        /** 形の種類 */
        public String getShape() {
            return Json.read(json.get("shape"), Json::string);
        }

        /** {@link #getShape()} を書く。null ならフィールドを除く */
        public SymbolGeometry withShape(String value) {
            put("shape", value);
            return this;
        }

        /** 記号の定義（ブロック）の元の名前。足すときは図面にある定義の名前を指す */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public SymbolGeometry withName(String value) {
            put("name", value);
            return this;
        }

        /** 定義の基点を置く点 [X, Y] */
        public List<Double> getPosition() {
            return Json.read(json.get("position"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public SymbolGeometry withPosition(List<Double> value) {
            put("position", value);
            return this;
        }

        /** X と Y の尺度 [X, Y]。0 でない。負なら反転する */
        public List<Double> getScale() {
            return Json.read(json.get("scale"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getScale()} を書く。null ならフィールドを除く */
        public SymbolGeometry withScale(List<Double> value) {
            put("scale", value);
            return this;
        }

        /** 回転（度） */
        public Double getRotation() {
            return Json.read(json.get("rotation"), Json::number);
        }

        /** {@link #getRotation()} を書く。null ならフィールドを除く */
        public SymbolGeometry withRotation(Double value) {
            put("rotation", value);
            return this;
        }

        /** 格子に並べて置く列と行。書かなければ 1 つだけ置く */
        public SymbolGrid getGrid() {
            return Json.read(json.get("grid"), SymbolGrid::of);
        }

        /** {@link #getGrid()} を書く。null ならフィールドを除く */
        public SymbolGeometry withGrid(SymbolGrid value) {
            put("grid", value);
            return this;
        }

        /** 属性のタグと値。entities は記号の属性を入力の順に返す。足すときは、定義の属性の定義（値が決まったものを除く）から属性を作り、ここに書いたタグの値で既定の値を替える。タグは大文字と小文字を区別せず、重複を受けない。必要な属性を作れなければ失敗する。置き換えるときは、元と同じ数・順・タグを受け、値を変えた属性の ATTRIB の値を書き直す（表題欄の項目の書き換えなど）。書式つきの値（複数行の属性）を持つ属性の値は変えられない。マイナーバージョン 16 から。置き換えで値を変えるのはマイナーバージョン 21 から */
        public List<SymbolAttribute> getAttributes() {
            return Json.read(json.get("attributes"), v0 -> Json.list(v0, SymbolAttribute::of));
        }

        /** {@link #getAttributes()} を書く。null ならフィールドを除く */
        public SymbolGeometry withAttributes(List<SymbolAttribute> value) {
            put("attributes", value);
            return this;
        }
    }

    /** 記号の属性のタグと値 */
    public static final class SymbolAttribute extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SymbolAttribute(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SymbolAttribute of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SymbolAttribute(json);
        }

        /** 空のオブジェクトから作る */
        public SymbolAttribute() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元のタグ */
        public String getTag() {
            return Json.read(json.get("tag"), Json::string);
        }

        /** {@link #getTag()} を書く。null ならフィールドを除く */
        public SymbolAttribute withTag(String value) {
            put("tag", value);
            return this;
        }

        /** 値。1 行 */
        public String getValue() {
            return Json.read(json.get("value"), Json::string);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public SymbolAttribute withValue(String value) {
            put("value", value);
            return this;
        }
    }

    /** 記号を格子に並べる列と行。間隔は、記号を回転する前の向きに測る。置き換えるときは、列と行の数を変えない */
    public static final class SymbolGrid extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SymbolGrid(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SymbolGrid of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SymbolGrid(json);
        }

        /** 空のオブジェクトから作る */
        public SymbolGrid() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 列の数。1 以上 */
        public Long getColumns() {
            return Json.read(json.get("columns"), Json::integer);
        }

        /** {@link #getColumns()} を書く。null ならフィールドを除く */
        public SymbolGrid withColumns(Long value) {
            put("columns", value);
            return this;
        }

        /** 行の数。1 以上。列と行がどちらも 1 の格子は持たない */
        public Long getRows() {
            return Json.read(json.get("rows"), Json::integer);
        }

        /** {@link #getRows()} を書く。null ならフィールドを除く */
        public SymbolGrid withRows(Long value) {
            put("rows", value);
            return this;
        }

        /** 列の間隔 */
        public Double getColumnSpacing() {
            return Json.read(json.get("column_spacing"), Json::number);
        }

        /** {@link #getColumnSpacing()} を書く。null ならフィールドを除く */
        public SymbolGrid withColumnSpacing(Double value) {
            put("column_spacing", value);
            return this;
        }

        /** 行の間隔 */
        public Double getRowSpacing() {
            return Json.read(json.get("row_spacing"), Json::number);
        }

        /** {@link #getRowSpacing()} を書く。null ならフィールドを除く */
        public SymbolGrid withRowSpacing(Double value) {
            put("row_spacing", value);
            return this;
        }
    }

    /**
     * 基点に合わせる枠の位置。entities は返し、足すときに書かなければ左上、置き換えるときに書かなければ元のまま
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class Attachment {
        private Attachment() {}

        public static final String TOP_LEFT = "top_left";

        public static final String TOP_CENTER = "top_center";

        public static final String TOP_RIGHT = "top_right";

        public static final String MIDDLE_LEFT = "middle_left";

        public static final String MIDDLE_CENTER = "middle_center";

        public static final String MIDDLE_RIGHT = "middle_right";

        public static final String BOTTOM_LEFT = "bottom_left";

        public static final String BOTTOM_CENTER = "bottom_center";

        public static final String BOTTOM_RIGHT = "bottom_right";
    }

    /**
     * 要素の形の種類（決定 0022）。point（点、決定 0160）はマイナーバージョン 32 から。それまで点は symbol だった
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class EntityKind {
        private EntityKind() {}

        public static final String LINE = "line";

        public static final String CIRCLE = "circle";

        public static final String CURVE = "curve";

        public static final String POLYLINE = "polyline";

        public static final String TEXT = "text";

        public static final String FORMATTED_TEXT = "formatted_text";

        public static final String DIMENSION = "dimension";

        public static final String LEADER = "leader";

        public static final String CALLOUT = "callout";

        public static final String TABLE = "table";

        public static final String UNDERLAY = "underlay";

        public static final String SYMBOL = "symbol";

        public static final String HATCH = "hatch";

        public static final String POINT = "point";
    }

    /** 開いた文書に、変更の一覧を当てて書き戻す（決定 0139・0156）。要素は、entities が返す ID とハッシュで指す。どれか 1 つでも当てられなければ、何も変えない。当てたら、文書を書き戻したものに替え、書き戻したファイルを blobs で返す。マイナーバージョン 7 から */
    public static final class ApplyRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ApplyRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ApplyRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ApplyRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public ApplyRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "apply");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public ApplyRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public ApplyRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public ApplyRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public ApplyRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public ApplyRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public ApplyRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で作ったもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public ApplyRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 読んだときの文書のハッシュ（drawing の hash）。書けば、今の文書と同じときだけ当てる */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public ApplyRequest withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 変更。並べた順に当てる */
        public List<Edit> getEdits() {
            return Json.read(json.get("edits"), v0 -> Json.list(v0, Edit::of));
        }

        /** {@link #getEdits()} を書く。null ならフィールドを除く */
        public ApplyRequest withEdits(List<Edit> value) {
            put("edits", value);
            return this;
        }
    }

    /** 当てた変更の結果。書き戻したファイルは blobs の file で返す */
    public static final class ApplyResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ApplyResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ApplyResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ApplyResult(json);
        }

        /** 空のオブジェクトから作る */
        public ApplyResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 変更ごとの結果。要求の edits と同じ順 */
        public List<Applied> getApplied() {
            return Json.read(json.get("applied"), v0 -> Json.list(v0, Applied::of));
        }

        /** {@link #getApplied()} を書く。null ならフィールドを除く */
        public ApplyResult withApplied(List<Applied> value) {
            put("applied", value);
            return this;
        }

        /** 書き戻した文書のハッシュ。次の apply の前提条件に使う */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public ApplyResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** true なら、変えていない要素の ID がずれた。キーを持たない形式（JWW）か、ハンドルを持たない DXF（R12 など）で、前の図形か表のレコードを除くか足したとき。ID を使う前に entities で読み直す。ずれないときは持たない。マイナーバージョン 30 から */
        public Boolean getIdsShifted() {
            return Json.read(json.get("ids_shifted"), Json::bool);
        }

        /** {@link #getIdsShifted()} を書く。null ならフィールドを除く */
        public ApplyResult withIdsShifted(Boolean value) {
            put("ids_shifted", value);
            return this;
        }
    }

    /** 入力なしで空の文書を作り、開く。dxf は R2004 の DXF で、既定のレイヤとスタイル、空のモデル空間と Layout1 を持つ。ifc は IFC のひな形で、プロジェクト・長さとラジアンの単位・3 次元の Model の文脈と Body の下位の文脈を持つ（#395）。書いたファイルは blobs で返す。マイナーバージョン 83 から。ifc はマイナーバージョン 109 から */
    public static final class CreateRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CreateRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CreateRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CreateRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public CreateRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "create");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public CreateRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public CreateRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public CreateRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public CreateRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public CreateRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public CreateRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 作る形式の名前。dxf か ifc */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public CreateRequest withFormat(String value) {
            put("format", value);
            return this;
        }

        /** 作る文書の名前。既存の文書と重ねない */
        public String getTo() {
            return Json.read(json.get("to"), Json::string);
        }

        /** {@link #getTo()} を書く。null ならフィールドを除く */
        public CreateRequest withTo(String value) {
            put("to", value);
            return this;
        }

        /** 実寸の空間の長さの単位。省略すると millimeter。unknown は単位なしで、ifc では書けない */
        public String getUnit() {
            return Json.read(json.get("unit"), Json::string);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public CreateRequest withUnit(String value) {
            put("unit", value);
            return this;
        }

        /** IFC を書く設定。format が ifc のときに必須で、ほかの形式では書けない。マイナーバージョン 109 から */
        public IfcOutput getIfc() {
            return Json.read(json.get("ifc"), IfcOutput::of);
        }

        /** {@link #getIfc()} を書く。null ならフィールドを除く */
        public CreateRequest withIfc(IfcOutput value) {
            put("ifc", value);
            return this;
        }
    }

    /** 作った空の文書。書いたファイルは blobs の file で返す */
    public static final class CreateResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CreateResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CreateResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CreateResult(json);
        }

        /** 空のオブジェクトから作る */
        public CreateResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 作った文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public CreateResult withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 書いた形式の名前 */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public CreateResult withFormat(String value) {
            put("format", value);
            return this;
        }

        /** 書いたファイルのハッシュ。apply の前提条件に使う */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public CreateResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 書いた要素の数。空なので 0 */
        public Long getElements() {
            return Json.read(json.get("elements"), Json::integer);
        }

        /** {@link #getElements()} を書く。null ならフィールドを除く */
        public CreateResult withElements(Long value) {
            put("elements", value);
            return this;
        }
    }

    /** 開いた文書から別の形式のファイルを作り、新しい文書として開く。図面からは DXF（対応する R2004 DWG の弧長寸法は共有オブジェクト表から、それ以外は図面モデルから。決定 0139・0206・0281）または SIMA（.sim）、土木モデル（J-LandXML・IFC4.3・SIMA）からは SIMA（.sim）、地理の領域モデルの文書（CityGML・基盤地図情報・拡張 DM・GeoJSON・SIMA・GeoTIFF）からは GeoJSON または SIMA（.sim）を書く。建物モデルの文書（IFC・ST-Bridge）からは、ifc で指定したバージョンの新しい IFC を書く（#395）。書けないデータは種類ごとの件数を診断で返す。書いたファイルは blobs で返す。マイナーバージョン 41 から。geojson はマイナーバージョン 71 から。sima はマイナーバージョン 72 から。ifc はマイナーバージョン 109 から */
    public static final class ConvertRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ConvertRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ConvertRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ConvertRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public ConvertRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "convert");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public ConvertRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public ConvertRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public ConvertRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public ConvertRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public ConvertRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public ConvertRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 書く元の文書の名前。open で作ったもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public ConvertRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 書く形式の名前（capabilities の formats の id）。dxf・sxf（P21）・jww・geojson・sima・ifc のいずれか。sxf・jww はマイナーバージョン 85 から */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public ConvertRequest withFormat(String value) {
            put("format", value);
            return this;
        }

        /** 作る文書の名前 */
        public String getTo() {
            return Json.read(json.get("to"), Json::string);
        }

        /** {@link #getTo()} を書く。null ならフィールドを除く */
        public ConvertRequest withTo(String value) {
            put("to", value);
            return this;
        }

        /** IFC を書く設定。format が ifc のときに必須で、ほかの形式では書けない。マイナーバージョン 109 から */
        public IfcOutput getIfc() {
            return Json.read(json.get("ifc"), IfcOutput::of);
        }

        /** {@link #getIfc()} を書く。null ならフィールドを除く */
        public ConvertRequest withIfc(IfcOutput value) {
            put("ifc", value);
            return this;
        }
    }

    /** 書いた文書。書いたファイルは blobs の file で返す */
    public static final class ConvertResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ConvertResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ConvertResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ConvertResult(json);
        }

        /** 空のオブジェクトから作る */
        public ConvertResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 作った文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public ConvertResult withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 書いた形式の名前 */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public ConvertResult withFormat(String value) {
            put("format", value);
            return this;
        }

        /** 書いたファイルのハッシュ。apply の前提条件に使う */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public ConvertResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 書いた要素の数。記号から離した属性の文字を含む */
        public Long getElements() {
            return Json.read(json.get("elements"), Json::integer);
        }

        /** {@link #getElements()} を書く。null ならフィールドを除く */
        public ConvertResult withElements(Long value) {
            put("elements", value);
            return this;
        }
    }

    /** 開いた文書を変換したときの忠実度と欠落を、convert と同じ書き手で見積もる。文書もファイルの blob も登録しない。図面から DXF・SXF（P21）・JWW、建物モデルの文書から IFC への変換に対応する。マイナーバージョン 66 から（SXF・JWW は 85 から、IFC は 109 から） */
    public static final class ConvertEstimateRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ConvertEstimateRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ConvertEstimateRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ConvertEstimateRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public ConvertEstimateRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "convert_estimate");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public ConvertEstimateRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public ConvertEstimateRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public ConvertEstimateRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public ConvertEstimateRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public ConvertEstimateRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public ConvertEstimateRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 書く元の文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public ConvertEstimateRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 書く形式の名前。dxf・sxf・jww・ifc */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public ConvertEstimateRequest withFormat(String value) {
            put("format", value);
            return this;
        }

        /** 予定する文書の名前。convert と同じ条件で検査するが、名前を確保しない */
        public String getTo() {
            return Json.read(json.get("to"), Json::string);
        }

        /** {@link #getTo()} を書く。null ならフィールドを除く */
        public ConvertEstimateRequest withTo(String value) {
            put("to", value);
            return this;
        }

        /** IFC を書く設定。format が ifc のときに必須で、ほかの形式では書けない。マイナーバージョン 109 から */
        public IfcOutput getIfc() {
            return Json.read(json.get("ifc"), IfcOutput::of);
        }

        /** {@link #getIfc()} を書く。null ならフィールドを除く */
        public ConvertEstimateRequest withIfc(IfcOutput value) {
            put("ifc", value);
            return this;
        }

        /** 書き手と読み取り段階のそれぞれで返す明細の最大件数。省略時は 100。総数と全件集計はこの上限によらない */
        public Long getLimit() {
            return Json.read(json.get("limit"), Json::integer);
        }

        /** {@link #getLimit()} を書く。null ならフィールドを除く */
        public ConvertEstimateRequest withLimit(Long value) {
            put("limit", value);
            return this;
        }
    }

    /** 新しい IFC を書く設定（#395）。コアは時計を読まないので、時刻は呼び出し元が渡す */
    public static final class IfcOutput extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public IfcOutput(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static IfcOutput of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new IfcOutput(json);
        }

        /** 空のオブジェクトから作る */
        public IfcOutput() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 書くバージョン */
        public String getVersion() {
            return Json.read(json.get("version"), Json::string);
        }

        /** {@link #getVersion()} を書く。null ならフィールドを除く */
        public IfcOutput withVersion(String value) {
            put("version", value);
            return this;
        }

        /** ヘッダー（FILE_DESCRIPTION と FILE_NAME）の値。書かなければ空の値で書く */
        public IfcHeader getHeader() {
            return Json.read(json.get("header"), IfcHeader::of);
        }

        /** {@link #getHeader()} を書く。null ならフィールドを除く */
        public IfcOutput withHeader(IfcHeader value) {
            put("header", value);
            return this;
        }

        /** 所有履歴（IfcOwnerHistory）の値。ifc2x3 では必須。ifc4 からは書いたときだけ書く */
        public IfcOwner getOwner() {
            return Json.read(json.get("owner"), IfcOwner::of);
        }

        /** {@link #getOwner()} を書く。null ならフィールドを除く */
        public IfcOutput withOwner(IfcOwner value) {
            put("owner", value);
            return this;
        }

        /** GlobalId を導く名前空間。書かなければ、convert は元の IfcProject の GlobalId（なければ元の文書のハッシュ）、create は作る文書の名前を使う。元の文書のハッシュでない名前空間なら、元を一部直して書き直しても、直していない要素の GlobalId は変わらない */
        public String getNamespace() {
            return Json.read(json.get("namespace"), Json::string);
        }

        /** {@link #getNamespace()} を書く。null ならフィールドを除く */
        public IfcOutput withNamespace(String value) {
            put("namespace", value);
            return this;
        }
    }

    /**
     * IFC のバージョン。ifc2x3 は IFC2X3 TC1、ifc4 は IFC4 ADD2 TC1、ifc4x3 は IFC4X3 ADD2
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class IfcVersion {
        private IfcVersion() {}

        public static final String IFC2X3 = "ifc2x3";

        public static final String IFC4 = "ifc4";

        public static final String IFC4X3 = "ifc4x3";
    }

    /** IFC のヘッダーの値。書かない値は空で書く */
    public static final class IfcHeader extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public IfcHeader(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static IfcHeader of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new IfcHeader(json);
        }

        /** 空のオブジェクトから作る */
        public IfcHeader() {
            super(new LinkedHashMap<String, Object>());
        }

        /** FILE_DESCRIPTION に ViewDefinition [&lt;値&gt;] として書く MVD の名前。書かなければ書かない */
        public String getViewDefinition() {
            return Json.read(json.get("view_definition"), Json::string);
        }

        /** {@link #getViewDefinition()} を書く。null ならフィールドを除く */
        public IfcHeader withViewDefinition(String value) {
            put("view_definition", value);
            return this;
        }

        /** FILE_NAME の name */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public IfcHeader withName(String value) {
            put("name", value);
            return this;
        }

        /** FILE_NAME の time_stamp。呼び出し元が書いた時刻 */
        public String getTimeStamp() {
            return Json.read(json.get("time_stamp"), Json::string);
        }

        /** {@link #getTimeStamp()} を書く。null ならフィールドを除く */
        public IfcHeader withTimeStamp(String value) {
            put("time_stamp", value);
            return this;
        }

        /** FILE_NAME の author */
        public List<String> getAuthor() {
            return Json.read(json.get("author"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getAuthor()} を書く。null ならフィールドを除く */
        public IfcHeader withAuthor(List<String> value) {
            put("author", value);
            return this;
        }

        /** FILE_NAME の organization */
        public List<String> getOrganization() {
            return Json.read(json.get("organization"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getOrganization()} を書く。null ならフィールドを除く */
        public IfcHeader withOrganization(List<String> value) {
            put("organization", value);
            return this;
        }

        /** FILE_NAME の preprocessor_version */
        public String getPreprocessorVersion() {
            return Json.read(json.get("preprocessor_version"), Json::string);
        }

        /** {@link #getPreprocessorVersion()} を書く。null ならフィールドを除く */
        public IfcHeader withPreprocessorVersion(String value) {
            put("preprocessor_version", value);
            return this;
        }

        /** FILE_NAME の originating_system */
        public String getOriginatingSystem() {
            return Json.read(json.get("originating_system"), Json::string);
        }

        /** {@link #getOriginatingSystem()} を書く。null ならフィールドを除く */
        public IfcHeader withOriginatingSystem(String value) {
            put("originating_system", value);
            return this;
        }

        /** FILE_NAME の authorization */
        public String getAuthorization() {
            return Json.read(json.get("authorization"), Json::string);
        }

        /** {@link #getAuthorization()} を書く。null ならフィールドを除く */
        public IfcHeader withAuthorization(String value) {
            put("authorization", value);
            return this;
        }
    }

    /** 所有履歴の値 */
    public static final class IfcOwner extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public IfcOwner(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static IfcOwner of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new IfcOwner(json);
        }

        /** 空のオブジェクトから作る */
        public IfcOwner() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 所有する人の IfcPerson の FamilyName */
        public String getPerson() {
            return Json.read(json.get("person"), Json::string);
        }

        /** {@link #getPerson()} を書く。null ならフィールドを除く */
        public IfcOwner withPerson(String value) {
            put("person", value);
            return this;
        }

        /** 所有する組織の IfcOrganization の Name */
        public String getOrganization() {
            return Json.read(json.get("organization"), Json::string);
        }

        /** {@link #getOrganization()} を書く。null ならフィールドを除く */
        public IfcOwner withOrganization(String value) {
            put("organization", value);
            return this;
        }

        /** 作ったソフトの開発元の IfcOrganization の Name */
        public String getDeveloper() {
            return Json.read(json.get("developer"), Json::string);
        }

        /** {@link #getDeveloper()} を書く。null ならフィールドを除く */
        public IfcOwner withDeveloper(String value) {
            put("developer", value);
            return this;
        }

        /** 作ったソフトの名前（IfcApplication の ApplicationFullName） */
        public String getApplication() {
            return Json.read(json.get("application"), Json::string);
        }

        /** {@link #getApplication()} を書く。null ならフィールドを除く */
        public IfcOwner withApplication(String value) {
            put("application", value);
            return this;
        }

        /** 作ったソフトのバージョン（IfcApplication の Version） */
        public String getVersion() {
            return Json.read(json.get("version"), Json::string);
        }

        /** {@link #getVersion()} を書く。null ならフィールドを除く */
        public IfcOwner withVersion(String value) {
            put("version", value);
            return this;
        }

        /** 作ったソフトの識別子（IfcApplication の ApplicationIdentifier） */
        public String getIdentifier() {
            return Json.read(json.get("identifier"), Json::string);
        }

        /** {@link #getIdentifier()} を書く。null ならフィールドを除く */
        public IfcOwner withIdentifier(String value) {
            put("identifier", value);
            return this;
        }

        /** 作った日時。1970-01-01T00:00:00Z からの秒（IfcTimeStamp） */
        public Long getCreated() {
            return Json.read(json.get("created"), Json::integer);
        }

        /** {@link #getCreated()} を書く。null ならフィールドを除く */
        public IfcOwner withCreated(Long value) {
            put("created", value);
            return this;
        }
    }

    /** 予定する変換の結果。元の文書・ID を保ち、ファイルの blob を返さない */
    public static final class ConvertEstimateResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ConvertEstimateResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ConvertEstimateResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ConvertEstimateResult(json);
        }

        /** 空のオブジェクトから作る */
        public ConvertEstimateResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 予定する出力と忠実度の全件集計・上限付き明細 */
        public ConversionEstimate getEstimate() {
            return Json.read(json.get("estimate"), ConversionEstimate::of);
        }

        /** {@link #getEstimate()} を書く。null ならフィールドを除く */
        public ConvertEstimateResult withEstimate(ConversionEstimate value) {
            put("estimate", value);
            return this;
        }
    }

    /** 実変換と同じ処理で準備した出力。doc と hash は未登録の予定値。元の入力・設定・予算が同じなら convert の値と一致する */
    public static final class ConversionEstimate extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ConversionEstimate(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ConversionEstimate of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ConversionEstimate(json);
        }

        /** 空のオブジェクトから作る */
        public ConversionEstimate() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 予定する文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public ConversionEstimate withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 予定する形式の名前 */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public ConversionEstimate withFormat(String value) {
            put("format", value);
            return this;
        }

        /** 予定する出力バイト列のハッシュ。未登録なので apply の前提条件には使えない */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public ConversionEstimate withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 予定する出力の要素数。記号から離す属性の文字を含む */
        public Long getElements() {
            return Json.read(json.get("elements"), Json::integer);
        }

        /** {@link #getElements()} を書く。null ならフィールドを除く */
        public ConversionEstimate withElements(Long value) {
            put("elements", value);
            return this;
        }

        /** 処理対象の出現数。同じ出所を持つ別の入力は別々に数え、診断の数では増やさない */
        public Long getTotal() {
            return Json.read(json.get("total"), Json::integer);
        }

        /** {@link #getTotal()} を書く。null ならフィールドを除く */
        public ConversionEstimate withTotal(Long value) {
            put("total", value);
            return this;
        }

        /** 種類と忠実度ごとの全件集計 */
        public List<ConversionCount> getCounts() {
            return Json.read(json.get("counts"), v0 -> Json.list(v0, ConversionCount::of));
        }

        /** {@link #getCounts()} を書く。null ならフィールドを除く */
        public ConversionEstimate withCounts(List<ConversionCount> value) {
            put("counts", value);
            return this;
        }

        /** 処理順の明細。limit 件まで返す */
        public List<ConversionDetail> getDetails() {
            return Json.read(json.get("details"), v0 -> Json.list(v0, ConversionDetail::of));
        }

        /** {@link #getDetails()} を書く。null ならフィールドを除く */
        public ConversionEstimate withDetails(List<ConversionDetail> value) {
            put("details", value);
            return this;
        }

        /** 明細の上限で返さなかった対象がある */
        public Boolean getTruncated() {
            return Json.read(json.get("truncated"), Json::bool);
        }

        /** {@link #getTruncated()} を書く。null ならフィールドを除く */
        public ConversionEstimate withTruncated(Boolean value) {
            put("truncated", value);
            return this;
        }

        /** 入力の表の読み取りと lift 中の、集約前の診断発生記録。書き手の項目の集計には含めない。マイナーバージョン 67 から */
        public ConversionInputDiagnostics getInputDiagnostics() {
            return Json.read(json.get("input_diagnostics"), ConversionInputDiagnostics::of);
        }

        /** {@link #getInputDiagnostics()} を書く。null ならフィールドを除く */
        public ConversionEstimate withInputDiagnostics(ConversionInputDiagnostics value) {
            put("input_diagnostics", value);
            return this;
        }
    }

    /** 読み取り段階の診断発生数。失った要素数ではなく、同じ要素の複数の診断もそれぞれ数える。忠実度を持たない診断も含む。open 時や書き手の診断は含まない */
    public static final class ConversionInputDiagnostics extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ConversionInputDiagnostics(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ConversionInputDiagnostics of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ConversionInputDiagnostics(json);
        }

        /** 空のオブジェクトから作る */
        public ConversionInputDiagnostics() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 診断の発生件数の合計。max_places と limit によらない */
        public Long getTotal() {
            return Json.read(json.get("total"), Json::integer);
        }

        /** {@link #getTotal()} を書く。null ならフィールドを除く */
        public ConversionInputDiagnostics withTotal(Long value) {
            put("total", value);
            return this;
        }

        /** 診断の code とカタログの group_by の値による全件集計。場所は持たず、値は最も早い入力位置の報告から取る */
        public List<Diagnostic> getCounts() {
            return Json.read(json.get("counts"), v0 -> Json.list(v0, Diagnostic::of));
        }

        /** {@link #getCounts()} を書く。null ならフィールドを除く */
        public ConversionInputDiagnostics withCounts(List<Diagnostic> value) {
            put("counts", value);
            return this;
        }

        /** 集約前の報告を入力位置順に limit 件まで返す。同じ位置は報告順。診断の場所は max_places で制限しない */
        public List<ConversionInputDiagnostic> getDetails() {
            return Json.read(json.get("details"), v0 -> Json.list(v0, ConversionInputDiagnostic::of));
        }

        /** {@link #getDetails()} を書く。null ならフィールドを除く */
        public ConversionInputDiagnostics withDetails(List<ConversionInputDiagnostic> value) {
            put("details", value);
            return this;
        }

        /** 明細の上限で返さなかった報告がある */
        public Boolean getTruncated() {
            return Json.read(json.get("truncated"), Json::bool);
        }

        /** {@link #getTruncated()} を書く。null ならフィールドを除く */
        public ConversionInputDiagnostics withTruncated(Boolean value) {
            put("truncated", value);
            return this;
        }
    }

    /** 集約前の診断と、その場所と同じ順序の出所。種類や失った値は診断の code と params からたどる */
    public static final class ConversionInputDiagnostic extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ConversionInputDiagnostic(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ConversionInputDiagnostic of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ConversionInputDiagnostic(json);
        }

        /** 空のオブジェクトから作る */
        public ConversionInputDiagnostic() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 集約前の診断。元の値と場所を保つ */
        public Diagnostic getDiagnostic() {
            return Json.read(json.get("diagnostic"), Diagnostic::of);
        }

        /** {@link #getDiagnostic()} を書く。null ならフィールドを除く */
        public ConversionInputDiagnostic withDiagnostic(Diagnostic value) {
            put("diagnostic", value);
            return this;
        }

        /** diagnostic.at と同じ順序のレコード・バイト範囲・ハンドル・インスタンス番号。ID は diagnostic.at にある */
        public List<Source> getSources() {
            return Json.read(json.get("sources"), v0 -> Json.list(v0, Source::of));
        }

        /** {@link #getSources()} を書く。null ならフィールドを除く */
        public ConversionInputDiagnostic withSources(List<Source> value) {
            put("sources", value);
            return this;
        }
    }

    /** 処理対象の種類と忠実度ごとの集計 */
    public static final class ConversionCount extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ConversionCount(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ConversionCount of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ConversionCount(json);
        }

        /** 空のオブジェクトから作る */
        public ConversionCount() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 処理対象の種類のキー */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public ConversionCount withKind(String value) {
            put("kind", value);
            return this;
        }

        /** その対象を移した結果の忠実度 */
        public String getFidelity() {
            return Json.read(json.get("fidelity"), Json::string);
        }

        /** {@link #getFidelity()} を書く。null ならフィールドを除く */
        public ConversionCount withFidelity(String value) {
            put("fidelity", value);
            return this;
        }

        /** 入力の出現数。1 つの入力が複数の出力になっても 1 件 */
        public Long getCount() {
            return Json.read(json.get("count"), Json::integer);
        }

        /** {@link #getCount()} を書く。null ならフィールドを除く */
        public ConversionCount withCount(Long value) {
            put("count", value);
            return this;
        }

        /** この対象から書いた図形の数。表や参照だけを移した場合は 0 */
        public Long getOutputElements() {
            return Json.read(json.get("output_elements"), Json::integer);
        }

        /** {@link #getOutputElements()} を書く。null ならフィールドを除く */
        public ConversionCount withOutputElements(Long value) {
            put("output_elements", value);
            return this;
        }
    }

    /** 処理対象の出現 1 つ。複数の欠落の診断が出ても 1 件として数える */
    public static final class ConversionDetail extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ConversionDetail(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ConversionDetail of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ConversionDetail(json);
        }

        /** 空のオブジェクトから作る */
        public ConversionDetail() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 処理対象の種類のキー */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public ConversionDetail withKind(String value) {
            put("kind", value);
            return this;
        }

        /** その対象を移した結果の忠実度 */
        public String getFidelity() {
            return Json.read(json.get("fidelity"), Json::string);
        }

        /** {@link #getFidelity()} を書く。null ならフィールドを除く */
        public ConversionDetail withFidelity(String value) {
            put("fidelity", value);
            return this;
        }

        /** 値や参照を変えた理由のキー。text_height_meaning は文字高の意味、relocated_shape は形の値、style_default はスタイルの既定値、detached_attribute は属性の文字への分離、baked_view はビューの焼き込み、reference_dropped は参照の欠落 */
        public List<String> getReasons() {
            return Json.read(json.get("reasons"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getReasons()} を書く。null ならフィールドを除く */
        public ConversionDetail withReasons(List<String> value) {
            put("reasons", value);
            return this;
        }

        /** 元の要素の ID。持つ対象だけで返す */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public ConversionDetail withId(String value) {
            put("id", value);
            return this;
        }

        /** 元の対象のレコード・バイト範囲・キー */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public ConversionDetail withSource(Source value) {
            put("source", value);
            return this;
        }

        /** この対象から書いた図形の数。表や参照だけを移した場合は 0 */
        public Long getOutputElements() {
            return Json.read(json.get("output_elements"), Json::integer);
        }

        /** {@link #getOutputElements()} を書く。null ならフィールドを除く */
        public ConversionDetail withOutputElements(Long value) {
            put("output_elements", value);
            return this;
        }
    }

    /**
     * 忠実度。`native` は元の値・参照を保持、`equivalent` は別の表現で同じ意味、`approximated` は近似、`drawn` は見た目だけ、`dropped` は欠落
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class ConversionFidelity {
        private ConversionFidelity() {}

        public static final String NATIVE = "native";

        public static final String EQUIVALENT = "equivalent";

        public static final String APPROXIMATED = "approximated";

        public static final String DRAWN = "drawn";

        public static final String DROPPED = "dropped";
    }

    /** 当てた変更 1 つの結果 */
    public static final class Applied extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Applied(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Applied of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Applied(json);
        }

        /** 空のオブジェクトから作る */
        public Applied() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 変えた要素（レイヤの変更では、そのレイヤ）の、書き戻した後の ID。除いたときと、ID を決められないときは持たない */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public Applied withId(String value) {
            put("id", value);
            return this;
        }

        /** 変えた要素（レイヤ）の、書き戻した後のハッシュ。id があるときに持つ */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public Applied withHash(String value) {
            put("hash", value);
            return this;
        }
    }

    /** 要素 1 つへの変更。kind の値で形が決まる */
    public static final class Edit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Edit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Edit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Edit(json);
        }

        /** kind が restyle の形なら、そのビュー。違えば null */
        public RestyleEdit asRestyleEdit() {
            return "restyle".equals(json.get("kind")) ? new RestyleEdit(json) : null;
        }

        /** kind が transform の形なら、そのビュー。違えば null */
        public TransformEdit asTransformEdit() {
            return "transform".equals(json.get("kind")) ? new TransformEdit(json) : null;
        }

        /** kind が copy の形なら、そのビュー。違えば null */
        public CopyEdit asCopyEdit() {
            return "copy".equals(json.get("kind")) ? new CopyEdit(json) : null;
        }

        /** kind が remove の形なら、そのビュー。違えば null */
        public RemoveEdit asRemoveEdit() {
            return "remove".equals(json.get("kind")) ? new RemoveEdit(json) : null;
        }

        /** kind が replace の形なら、そのビュー。違えば null */
        public ReplaceEdit asReplaceEdit() {
            return "replace".equals(json.get("kind")) ? new ReplaceEdit(json) : null;
        }

        /** kind が add の形なら、そのビュー。違えば null */
        public AddEdit asAddEdit() {
            return "add".equals(json.get("kind")) ? new AddEdit(json) : null;
        }

        /** kind が layer の形なら、そのビュー。違えば null */
        public LayerEdit asLayerEdit() {
            return "layer".equals(json.get("kind")) ? new LayerEdit(json) : null;
        }

        /** kind が add_layer の形なら、そのビュー。違えば null */
        public AddLayerEdit asAddLayerEdit() {
            return "add_layer".equals(json.get("kind")) ? new AddLayerEdit(json) : null;
        }

        /** kind が add_symbol の形なら、そのビュー。違えば null */
        public AddSymbolEdit asAddSymbolEdit() {
            return "add_symbol".equals(json.get("kind")) ? new AddSymbolEdit(json) : null;
        }

        /** kind が remove_layer の形なら、そのビュー。違えば null */
        public RemoveLayerEdit asRemoveLayerEdit() {
            return "remove_layer".equals(json.get("kind")) ? new RemoveLayerEdit(json) : null;
        }

        /** kind が text_style の形なら、そのビュー。違えば null */
        public TextStyleEdit asTextStyleEdit() {
            return "text_style".equals(json.get("kind")) ? new TextStyleEdit(json) : null;
        }

        /** kind が add_text_style の形なら、そのビュー。違えば null */
        public AddTextStyleEdit asAddTextStyleEdit() {
            return "add_text_style".equals(json.get("kind")) ? new AddTextStyleEdit(json) : null;
        }

        /** kind が remove_text_style の形なら、そのビュー。違えば null */
        public RemoveTextStyleEdit asRemoveTextStyleEdit() {
            return "remove_text_style".equals(json.get("kind")) ? new RemoveTextStyleEdit(json) : null;
        }

        /** kind が line_type の形なら、そのビュー。違えば null */
        public LineTypeEdit asLineTypeEdit() {
            return "line_type".equals(json.get("kind")) ? new LineTypeEdit(json) : null;
        }

        /** kind が add_line_type の形なら、そのビュー。違えば null */
        public AddLineTypeEdit asAddLineTypeEdit() {
            return "add_line_type".equals(json.get("kind")) ? new AddLineTypeEdit(json) : null;
        }

        /** kind が remove_line_type の形なら、そのビュー。違えば null */
        public RemoveLineTypeEdit asRemoveLineTypeEdit() {
            return "remove_line_type".equals(json.get("kind")) ? new RemoveLineTypeEdit(json) : null;
        }

        /** kind が dimension_style の形なら、そのビュー。違えば null */
        public DimensionStyleEdit asDimensionStyleEdit() {
            return "dimension_style".equals(json.get("kind")) ? new DimensionStyleEdit(json) : null;
        }

        /** kind が add_dimension_style の形なら、そのビュー。違えば null */
        public AddDimensionStyleEdit asAddDimensionStyleEdit() {
            return "add_dimension_style".equals(json.get("kind")) ? new AddDimensionStyleEdit(json) : null;
        }

        /** kind が remove_dimension_style の形なら、そのビュー。違えば null */
        public RemoveDimensionStyleEdit asRemoveDimensionStyleEdit() {
            return "remove_dimension_style".equals(json.get("kind")) ? new RemoveDimensionStyleEdit(json) : null;
        }

        /** kind が point_style の形なら、そのビュー。違えば null */
        public PointStyleEdit asPointStyleEdit() {
            return "point_style".equals(json.get("kind")) ? new PointStyleEdit(json) : null;
        }
    }

    /** 要素のレイヤ・色・線種・線種の倍率・線幅のうち、書いたものだけを変える。形は変えない。RGB の色は、DXF と DWG の R2004 から、線幅は R2000 から書ける（DWG の今ある図形のレイヤ・線種・線幅・RGB の色は、決定 0293 から変えられる） */
    public static final class RestyleEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RestyleEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RestyleEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RestyleEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public RestyleEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "restyle");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public RestyleEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 変える要素の ID。entities が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public RestyleEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの要素のハッシュ。entities が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public RestyleEdit withHash(String value) {
            put("hash", value);
            return this;
        }

        /** レイヤの元の名前。図面にあるレイヤで、名前が 1 つに決まるもの。layer_id と一緒には書かない */
        public String getLayer() {
            return Json.read(json.get("layer"), Json::string);
        }

        /** {@link #getLayer()} を書く。null ならフィールドを除く */
        public RestyleEdit withLayer(String value) {
            put("layer", value);
            return this;
        }

        /** レイヤの ID。tables が返したもの。同じ名前の項目が複数あるときは書き戻せない。マイナーバージョン 8 から */
        public String getLayerId() {
            return Json.read(json.get("layer_id"), Json::string);
        }

        /** {@link #getLayerId()} を書く。null ならフィールドを除く */
        public RestyleEdit withLayerId(String value) {
            put("layer_id", value);
            return this;
        }

        /** 色 */
        public ColorChange getColor() {
            return Json.read(json.get("color"), ColorChange::of);
        }

        /** {@link #getColor()} を書く。null ならフィールドを除く */
        public RestyleEdit withColor(ColorChange value) {
            put("color", value);
            return this;
        }

        /** 線種 */
        public LineTypeChange getLineType() {
            return Json.read(json.get("line_type"), LineTypeChange::of);
        }

        /** {@link #getLineType()} を書く。null ならフィールドを除く */
        public RestyleEdit withLineType(LineTypeChange value) {
            put("line_type", value);
            return this;
        }

        /** 要素の線種の倍率 */
        public Double getLineTypeScale() {
            return Json.read(json.get("line_type_scale"), Json::number);
        }

        /** {@link #getLineTypeScale()} を書く。null ならフィールドを除く */
        public RestyleEdit withLineTypeScale(Double value) {
            put("line_type_scale", value);
            return this;
        }

        /** 線幅 */
        public LineWeightChange getLineWeight() {
            return Json.read(json.get("line_weight"), LineWeightChange::of);
        }

        /** {@link #getLineWeight()} を書く。null ならフィールドを除く */
        public RestyleEdit withLineWeight(LineWeightChange value) {
            put("line_weight", value);
            return this;
        }
    }

    /** 要素を、アフィン変換で動かす。AutoCAD の系統では、図形とともに動く XDATA と記号の属性も同じ変換で直す。変換した形を元の種類で表せなければ当てない */
    public static final class TransformEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public TransformEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static TransformEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new TransformEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public TransformEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "transform");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public TransformEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 動かす要素の ID。entities が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public TransformEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの要素のハッシュ。entities が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public TransformEdit withHash(String value) {
            put("hash", value);
            return this;
        }

        /** [a, b, c, d, e, f]。要素の空間か用紙の点 (x, y) を (a x + b y + c, d x + e y + f) に写す */
        public List<Double> getMatrix() {
            return Json.read(json.get("matrix"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getMatrix()} を書く。null ならフィールドを除く */
        public TransformEdit withMatrix(List<Double> value) {
            put("matrix", value);
            return this;
        }
    }

    /** 要素を複写し、写しをアフィン変換で動かす。元の要素は変えない。写しは、元のレイヤ・色・線種・線種の倍率・線幅・透過性と形式固有の値（AutoCAD の系統の XDATA、JWW のフラグ・文字種・字間、SXF の文字幅・字間など）を保ち、図形とともに動く XDATA と記号の属性も同じ変換で直す。DXF の寸法・表は新しい匿名ブロックを作る。place で配置先の空間・用紙を、from_doc で複写元の文書を指定でき（マイナーバージョン 110 から）、単位・画層・線種・文字スタイル・寸法スタイル・記号定義・APPID の対応と名前の衝突を確かめる。保てない値・参照・対応を持つ要素は change.copy.unsupported で全体を拒む。applied は写しの ID とハッシュを返す。マイナーバージョン 100 から */
    public static final class CopyEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CopyEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CopyEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CopyEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public CopyEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "copy");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public CopyEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 複写する要素の ID。entities が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public CopyEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの要素のハッシュ。entities が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public CopyEdit withHash(String value) {
            put("hash", value);
            return this;
        }

        /** [a, b, c, d, e, f]。写しの点 (x, y) を (a x + b y + c, d x + e y + f) に写す。元の位置に写すなら [1, 0, 0, 0, 1, 0] */
        public List<Double> getMatrix() {
            return Json.read(json.get("matrix"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getMatrix()} を書く。null ならフィールドを除く */
        public CopyEdit withMatrix(List<Double> value) {
            put("matrix", value);
            return this;
        }

        /** 配置先の空間か用紙の ID。省けば元の要素と同じ場所 ID。マイナーバージョン 110 から */
        public String getPlace() {
            return Json.read(json.get("place"), Json::string);
        }

        /** {@link #getPlace()} を書く。null ならフィールドを除く */
        public CopyEdit withPlace(String value) {
            put("place", value);
            return this;
        }

        /** 複写元の文書の名前。open で作ったもの。省けば doc と同じ文書。マイナーバージョン 110 から */
        public String getFromDoc() {
            return Json.read(json.get("from_doc"), Json::string);
        }

        /** {@link #getFromDoc()} を書く。null ならフィールドを除く */
        public CopyEdit withFromDoc(String value) {
            put("from_doc", value);
            return this;
        }
    }

    /** 要素を除く */
    public static final class RemoveEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RemoveEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RemoveEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RemoveEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public RemoveEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "remove");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public RemoveEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 除く要素の ID。entities が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public RemoveEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの要素のハッシュ。entities が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public RemoveEdit withHash(String value) {
            put("hash", value);
            return this;
        }
    }

    /** 要素の形を、渡す値で置き換える。形の種類は変えない。レイヤと線のスタイルは変えない。DXF・DWG の文字と書式つきの文字は、定義のある文字スタイルへ指し替えられる。マイナーバージョン 10 から */
    public static final class ReplaceEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ReplaceEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ReplaceEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ReplaceEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public ReplaceEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "replace");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public ReplaceEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 置き換える要素の ID。entities が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public ReplaceEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの要素のハッシュ。entities が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public ReplaceEdit withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 新しい形。entities の geometry と同じ種類 */
        public Geometry getGeometry() {
            return Json.read(json.get("geometry"), Geometry::of);
        }

        /** {@link #getGeometry()} を書く。null ならフィールドを除く */
        public ReplaceEdit withGeometry(Geometry value) {
            put("geometry", value);
            return this;
        }
    }

    /** 空間か用紙に要素を足す。書かない色・線種・線幅はレイヤに従う。JWW と SXF の図形は色・線種・線幅を自分で持ち、レイヤかブロックに従う値を持たないので、JWW は色と線種を書き（点は色だけ）、SXF は色・線種・線幅を書く（点マーカーは色だけ）。書かないか、レイヤかブロックに従う値なら change.style.unsupported で断る。JWW の書かないかレイヤに従う線幅は、ペンの印刷の線幅に従う。足せる形は、形の値のどの種類も。マイナーバージョン 10 から */
    public static final class AddEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public AddEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static AddEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new AddEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public AddEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public AddEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 足す先の空間か用紙の ID（space/0・sheet/h22 など）。entities の ID の先頭の部分。マイナーバージョン 31 から、記号の定義の空間（space/h1F など）も指せる（決定 0177） */
        public String getPlace() {
            return Json.read(json.get("place"), Json::string);
        }

        /** {@link #getPlace()} を書く。null ならフィールドを除く */
        public AddEdit withPlace(String value) {
            put("place", value);
            return this;
        }

        /** レイヤの元の名前。図面にあるレイヤで、名前が 1 つに決まるもの。layer_id と一緒には書かない。どちらも書かなければレイヤ 0 */
        public String getLayer() {
            return Json.read(json.get("layer"), Json::string);
        }

        /** {@link #getLayer()} を書く。null ならフィールドを除く */
        public AddEdit withLayer(String value) {
            put("layer", value);
            return this;
        }

        /** レイヤの ID。tables が返したもの */
        public String getLayerId() {
            return Json.read(json.get("layer_id"), Json::string);
        }

        /** {@link #getLayerId()} を書く。null ならフィールドを除く */
        public AddEdit withLayerId(String value) {
            put("layer_id", value);
            return this;
        }

        /** 色。SXF と JWW はレイヤに従う色を書けないので、書く。SXF は、sxf の番号か、利用者定義色と同じ RGB を受ける。JWW は、jww の番号（0〜9 と、バージョン 420 からの拡張色 100〜356）か、ペン 1〜9 と、バージョン 420 からの 100〜356 のどれかと同じ RGB を受ける。書かないか、受けられない色なら断る。マイナーバージョン 29 から */
        public ColorChange getColor() {
            return Json.read(json.get("color"), ColorChange::of);
        }

        /** {@link #getColor()} を書く。null ならフィールドを除く */
        public AddEdit withColor(ColorChange value) {
            put("color", value);
            return this;
        }

        /** 線種。マイナーバージョン 29 から */
        public LineTypeChange getLineType() {
            return Json.read(json.get("line_type"), LineTypeChange::of);
        }

        /** {@link #getLineType()} を書く。null ならフィールドを除く */
        public AddEdit withLineType(LineTypeChange value) {
            put("line_type", value);
            return this;
        }

        /** 線幅。マイナーバージョン 29 から */
        public LineWeightChange getLineWeight() {
            return Json.read(json.get("line_weight"), LineWeightChange::of);
        }

        /** {@link #getLineWeight()} を書く。null ならフィールドを除く */
        public AddEdit withLineWeight(LineWeightChange value) {
            put("line_weight", value);
            return this;
        }

        /** 足す形 */
        public Geometry getGeometry() {
            return Json.read(json.get("geometry"), Geometry::of);
        }

        /** {@link #getGeometry()} を書く。null ならフィールドを除く */
        public AddEdit withGeometry(Geometry value) {
            put("geometry", value);
            return this;
        }
    }

    /** レイヤの名前・状態・色・線種・線幅のうち、書いたものだけを変える（決定 0162）。DXF は、名前を変えると、図形と今のレイヤ（$CLAYER）も新しい名前で指す。DWG の真の色は R2004 から書ける（今あるレイヤの線種と真の色は、決定 0293 から変えられる）。マイナーバージョン 22 から */
    public static final class LayerEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public LayerEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static LayerEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new LayerEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public LayerEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "layer");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public LayerEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 変えるレイヤの ID。tables が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public LayerEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときのレイヤのハッシュ。tables が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public LayerEdit withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 新しい名前。ほかのレイヤと重ならず（大文字と小文字を区別しない）、&lt; &gt; / \ " : ; ? * | = ` を含まないもの。0 と Defpoints の名前は変えられない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public LayerEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** 表示する。凍結するなら偽 */
        public Boolean getVisible() {
            return Json.read(json.get("visible"), Json::bool);
        }

        /** {@link #getVisible()} を書く。null ならフィールドを除く */
        public LayerEdit withVisible(Boolean value) {
            put("visible", value);
            return this;
        }

        /** 印刷する */
        public Boolean getPrintable() {
            return Json.read(json.get("printable"), Json::bool);
        }

        /** {@link #getPrintable()} を書く。null ならフィールドを除く */
        public LayerEdit withPrintable(Boolean value) {
            put("printable", value);
            return this;
        }

        /** 編集できる（ロックしない） */
        public Boolean getEditable() {
            return Json.read(json.get("editable"), Json::bool);
        }

        /** {@link #getEditable()} を書く。null ならフィールドを除く */
        public LayerEdit withEditable(Boolean value) {
            put("editable", value);
            return this;
        }

        /** 凍結する */
        public Boolean getFrozen() {
            return Json.read(json.get("frozen"), Json::bool);
        }

        /** {@link #getFrozen()} を書く。null ならフィールドを除く */
        public LayerEdit withFrozen(Boolean value) {
            put("frozen", value);
            return this;
        }

        /** 色。aci が要る。inherit は書けない */
        public ColorChange getColor() {
            return Json.read(json.get("color"), ColorChange::of);
        }

        /** {@link #getColor()} を書く。null ならフィールドを除く */
        public LayerEdit withColor(ColorChange value) {
            put("color", value);
            return this;
        }

        /** 線種。name か id で指す。inherit は書けない */
        public LineTypeChange getLineType() {
            return Json.read(json.get("line_type"), LineTypeChange::of);
        }

        /** {@link #getLineType()} を書く。null ならフィールドを除く */
        public LayerEdit withLineType(LineTypeChange value) {
            put("line_type", value);
            return this;
        }

        /** 線幅。mm か default。inherit は書けない */
        public LineWeightChange getLineWeight() {
            return Json.read(json.get("line_weight"), LineWeightChange::of);
        }

        /** {@link #getLineWeight()} を書く。null ならフィールドを除く */
        public LayerEdit withLineWeight(LineWeightChange value) {
            put("line_weight", value);
            return this;
        }
    }

    /** レイヤを除く（決定 0162）。要素・ほかのオブジェクト・今のレイヤ（$CLAYER）が指すレイヤと、0・Defpoints・外部参照に依るレイヤは除けない。同じ apply の要素の変更が指すレイヤも除けない。後ろにハンドルのないレイヤがあれば、その ID が変わるので除けない。除いたレイヤより後ろのレイヤと、その上の要素のハッシュは変わるので、読み直す。マイナーバージョン 24 から */
    public static final class RemoveLayerEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RemoveLayerEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RemoveLayerEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RemoveLayerEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public RemoveLayerEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "remove_layer");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public RemoveLayerEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 除くレイヤの ID。tables が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public RemoveLayerEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときのレイヤのハッシュ。tables が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public RemoveLayerEdit withHash(String value) {
            put("hash", value);
            return this;
        }
    }

    /** 文字スタイルの名前・フォント・高さ・幅の倍率・傾き・裏返し・上下反転・縦書きのうち、書いたものだけを変える（決定 0163）。DXF は、名前を変えると、文字と今の文字スタイル（$TEXTSTYLE）も新しい名前で指す。表の書式などの図形でないオブジェクトが名前で指す文字スタイルの名前は変えられない。マイナーバージョン 25 から */
    public static final class TextStyleEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public TextStyleEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static TextStyleEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new TextStyleEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public TextStyleEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "text_style");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public TextStyleEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 変える文字スタイルの ID。tables が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public TextStyleEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの文字スタイルのハッシュ。tables が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public TextStyleEdit withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 新しい名前。ほかの文字スタイルと重ならず（大文字と小文字を区別しない）、&lt; &gt; / \ " : ; ? * | = ` を含まないもの。Standard の名前は変えられない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public TextStyleEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** 主のフォント。形のファイル（shape）か、太字・斜体・文字集合・ピッチを持たない TrueType のファイル（named で、名前が .ttf・.ttc・.otf で終わるもの）。名前を空にすると除く。XDATA の書体の名前で指すフォントは変えられない */
        public Font getFont() {
            return Json.read(json.get("font"), Font::of);
        }

        /** {@link #getFont()} を書く。null ならフィールドを除く */
        public TextStyleEdit withFont(Font value) {
            put("font", value);
            return this;
        }

        /** 大きいフォント。形のファイル（shape）だけ。名前を空にすると除く */
        public Font getBigFont() {
            return Json.read(json.get("big_font"), Font::of);
        }

        /** {@link #getBigFont()} を書く。null ならフィールドを除く */
        public TextStyleEdit withBigFont(Font value) {
            put("big_font", value);
            return this;
        }

        /** 決まった高さ。文書の単位。0 なら決めない。負の数は書けない */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public TextStyleEdit withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 幅の倍率。正の数 */
        public Double getWidth() {
            return Json.read(json.get("width"), Json::number);
        }

        /** {@link #getWidth()} を書く。null ならフィールドを除く */
        public TextStyleEdit withWidth(Double value) {
            put("width", value);
            return this;
        }

        /** 傾き（度）。-85 から 85 まで */
        public Double getOblique() {
            return Json.read(json.get("oblique"), Json::number);
        }

        /** {@link #getOblique()} を書く。null ならフィールドを除く */
        public TextStyleEdit withOblique(Double value) {
            put("oblique", value);
            return this;
        }

        /** 左右を裏返す */
        public Boolean getBackward() {
            return Json.read(json.get("backward"), Json::bool);
        }

        /** {@link #getBackward()} を書く。null ならフィールドを除く */
        public TextStyleEdit withBackward(Boolean value) {
            put("backward", value);
            return this;
        }

        /** 上下を反転する */
        public Boolean getUpsideDown() {
            return Json.read(json.get("upside_down"), Json::bool);
        }

        /** {@link #getUpsideDown()} を書く。null ならフィールドを除く */
        public TextStyleEdit withUpsideDown(Boolean value) {
            put("upside_down", value);
            return this;
        }

        /** 縦書き */
        public Boolean getVertical() {
            return Json.read(json.get("vertical"), Json::bool);
        }

        /** {@link #getVertical()} を書く。null ならフィールドを除く */
        public TextStyleEdit withVertical(Boolean value) {
            put("vertical", value);
            return this;
        }
    }

    /** 文字スタイルを足す（決定 0163）。書かないフィールドは Standard と同じ。同じ apply の後ろの文字の追加・置き換えから、足した文字スタイルを名前で指せる。マイナーバージョン 25 から */
    public static final class AddTextStyleEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public AddTextStyleEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static AddTextStyleEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new AddTextStyleEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public AddTextStyleEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_text_style");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public AddTextStyleEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 名前。text_style の name と同じ決まり */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public AddTextStyleEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** 主のフォント。形のファイル（shape）か、太字・斜体・文字集合・ピッチを持たない TrueType のファイル（named で、名前が .ttf・.ttc・.otf で終わるもの）。名前を空にすると除く。XDATA の書体の名前で指すフォントは変えられない */
        public Font getFont() {
            return Json.read(json.get("font"), Font::of);
        }

        /** {@link #getFont()} を書く。null ならフィールドを除く */
        public AddTextStyleEdit withFont(Font value) {
            put("font", value);
            return this;
        }

        /** 大きいフォント。形のファイル（shape）だけ。名前を空にすると除く */
        public Font getBigFont() {
            return Json.read(json.get("big_font"), Font::of);
        }

        /** {@link #getBigFont()} を書く。null ならフィールドを除く */
        public AddTextStyleEdit withBigFont(Font value) {
            put("big_font", value);
            return this;
        }

        /** 決まった高さ。文書の単位。0 なら決めない。負の数は書けない */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public AddTextStyleEdit withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 幅の倍率。正の数 */
        public Double getWidth() {
            return Json.read(json.get("width"), Json::number);
        }

        /** {@link #getWidth()} を書く。null ならフィールドを除く */
        public AddTextStyleEdit withWidth(Double value) {
            put("width", value);
            return this;
        }

        /** 傾き（度）。-85 から 85 まで */
        public Double getOblique() {
            return Json.read(json.get("oblique"), Json::number);
        }

        /** {@link #getOblique()} を書く。null ならフィールドを除く */
        public AddTextStyleEdit withOblique(Double value) {
            put("oblique", value);
            return this;
        }

        /** 左右を裏返す */
        public Boolean getBackward() {
            return Json.read(json.get("backward"), Json::bool);
        }

        /** {@link #getBackward()} を書く。null ならフィールドを除く */
        public AddTextStyleEdit withBackward(Boolean value) {
            put("backward", value);
            return this;
        }

        /** 上下を反転する */
        public Boolean getUpsideDown() {
            return Json.read(json.get("upside_down"), Json::bool);
        }

        /** {@link #getUpsideDown()} を書く。null ならフィールドを除く */
        public AddTextStyleEdit withUpsideDown(Boolean value) {
            put("upside_down", value);
            return this;
        }

        /** 縦書き */
        public Boolean getVertical() {
            return Json.read(json.get("vertical"), Json::bool);
        }

        /** {@link #getVertical()} を書く。null ならフィールドを除く */
        public AddTextStyleEdit withVertical(Boolean value) {
            put("vertical", value);
            return this;
        }
    }

    /** 文字スタイルを除く（決定 0163）。要素・表の書式や寸法スタイルなどのほかのオブジェクト・今の文字スタイル（$TEXTSTYLE）が指すものと、Standard・外部参照に依るものは除けない。同じ apply で足す要素が指すものも除けない。後ろにハンドルのない文字スタイルがあれば、その ID が変わるので除けない。マイナーバージョン 25 から */
    public static final class RemoveTextStyleEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RemoveTextStyleEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RemoveTextStyleEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RemoveTextStyleEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public RemoveTextStyleEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "remove_text_style");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public RemoveTextStyleEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 除く文字スタイルの ID。tables が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public RemoveTextStyleEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの文字スタイルのハッシュ。tables が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public RemoveTextStyleEdit withHash(String value) {
            put("hash", value);
            return this;
        }
    }

    /** 線種の名前・説明・線と間の長さの列のうち、書いたものだけを変える（決定 0164）。DXF は、名前を変えると、要素・レイヤと今の線種（$CELTYPE）も新しい名前で指す。マルチラインスタイルなどの図形でないオブジェクトが名前で指す線種の名前は変えられない。形か文字を添える線種と DWG の線種は、列の要素の数を変えられない。マイナーバージョン 26 から */
    public static final class LineTypeEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public LineTypeEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static LineTypeEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new LineTypeEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public LineTypeEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "line_type");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public LineTypeEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 変える線種の ID。tables が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public LineTypeEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの線種のハッシュ。tables が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public LineTypeEdit withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 新しい名前。ほかの線種と重ならず（大文字と小文字を区別しない）、&lt; &gt; / \ " : ; ? * | = ` を含まないもの。ByLayer・ByBlock・Continuous と外部参照に依る線種の名前は変えられない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public LineTypeEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** 説明 */
        public String getDescription() {
            return Json.read(json.get("description"), Json::string);
        }

        /** {@link #getDescription()} を書く。null ならフィールドを除く */
        public LineTypeEdit withDescription(String value) {
            put("description", value);
            return this;
        }

        /** 線と間の長さの列。文書の単位。正は線、負は間、0 は点 */
        public List<Double> getPattern() {
            return Json.read(json.get("pattern"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getPattern()} を書く。null ならフィールドを除く */
        public LineTypeEdit withPattern(List<Double> value) {
            put("pattern", value);
            return this;
        }
    }

    /** 線種を足す（決定 0164）。書かないフィールドは Continuous と同じ。同じ apply の後ろの要素とレイヤの変更から、足した線種を名前で指せる。マイナーバージョン 26 から */
    public static final class AddLineTypeEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public AddLineTypeEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static AddLineTypeEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new AddLineTypeEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public AddLineTypeEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_line_type");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public AddLineTypeEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 名前。line_type の name と同じ決まり */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public AddLineTypeEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** 説明 */
        public String getDescription() {
            return Json.read(json.get("description"), Json::string);
        }

        /** {@link #getDescription()} を書く。null ならフィールドを除く */
        public AddLineTypeEdit withDescription(String value) {
            put("description", value);
            return this;
        }

        /** 線と間の長さの列。文書の単位。正は線、負は間、0 は点 */
        public List<Double> getPattern() {
            return Json.read(json.get("pattern"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getPattern()} を書く。null ならフィールドを除く */
        public AddLineTypeEdit withPattern(List<Double> value) {
            put("pattern", value);
            return this;
        }
    }

    /** 線種を除く（決定 0164）。要素・レイヤ・マルチラインスタイルなどのほかのオブジェクト・今の線種（$CELTYPE）が指すものと、ByLayer・ByBlock・Continuous・外部参照に依るものは除けない。同じ apply で足す・変える要素とレイヤが指すものも除けない。後ろにハンドルのない線種があれば、その ID が変わるので除けない。マイナーバージョン 26 から */
    public static final class RemoveLineTypeEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RemoveLineTypeEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RemoveLineTypeEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RemoveLineTypeEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public RemoveLineTypeEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "remove_line_type");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public RemoveLineTypeEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 除く線種の ID。tables が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public RemoveLineTypeEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの線種のハッシュ。tables が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public RemoveLineTypeEdit withHash(String value) {
            put("hash", value);
            return this;
        }
    }

    /** 寸法スタイルの名前・端部記号・その大きさ・斜線・倍率のうち、書いたものだけを変える（決定 0165）。DXF は、名前を変えると、寸法・引出線・公差と今の寸法スタイル（$DIMSTYLE）も新しい名前で指す。図形でないオブジェクトが名前で指す寸法スタイルの名前は変えられない。マイナーバージョン 27 から */
    public static final class DimensionStyleEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DimensionStyleEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DimensionStyleEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DimensionStyleEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public DimensionStyleEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "dimension_style");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public DimensionStyleEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 変える寸法スタイルの ID。tables が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public DimensionStyleEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの寸法スタイルのハッシュ。tables が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public DimensionStyleEdit withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 新しい名前。ほかの寸法スタイルと重ならず（大文字と小文字を区別しない）、$ と &lt; &gt; / \ " : ; ? * | = ` を含まないもの。Standard・子の寸法スタイル（名前に $ を持つもの）・子を持つ寸法スタイル・外部参照に依る寸法スタイルの名前は変えられない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public DimensionStyleEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** 寸法線の 1 本目と 2 本目の補助線の側の端部記号。2 つのブロックの名前で、空の名前は既定の矢印（塗りつぶした閉じた矢印）。DXF は R2000 から変えられる。DWG の端部記号は変えられない */
        public List<String> getEnds() {
            return Json.read(json.get("ends"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getEnds()} を書く。null ならフィールドを除く */
        public DimensionStyleEdit withEnds(List<String> value) {
            put("ends", value);
            return this;
        }

        /** 引出線の端部記号。ブロックの名前で、空の名前は既定の矢印。ends と同じ決まり */
        public String getLeader() {
            return Json.read(json.get("leader"), Json::string);
        }

        /** {@link #getLeader()} を書く。null ならフィールドを除く */
        public DimensionStyleEdit withLeader(String value) {
            put("leader", value);
            return this;
        }

        /** 端部記号の大きさ（DIMASZ）。文書の単位で、scale を掛ける前の値。負の数は書けない */
        public Double getSize() {
            return Json.read(json.get("size"), Json::number);
        }

        /** {@link #getSize()} を書く。null ならフィールドを除く */
        public DimensionStyleEdit withSize(Double value) {
            put("size", value);
            return this;
        }

        /** 端部記号の代わりに描く斜線の大きさ（DIMTSZ）。0 なら斜線を描かない。負の数は書けない */
        public Double getTick() {
            return Json.read(json.get("tick"), Json::number);
        }

        /** {@link #getTick()} を書く。null ならフィールドを除く */
        public DimensionStyleEdit withTick(Double value) {
            put("tick", value);
            return this;
        }

        /** 大きさに掛ける倍率（DIMSCALE）。0 はビューの縮尺から決める。負の数は書けない */
        public Double getScale() {
            return Json.read(json.get("scale"), Json::number);
        }

        /** {@link #getScale()} を書く。null ならフィールドを除く */
        public DimensionStyleEdit withScale(Double value) {
            put("scale", value);
            return this;
        }
    }

    /** 寸法スタイルを足す（決定 0165）。書かないフィールドは Standard と同じ。同じ apply の後ろの要素の追加から、足した寸法スタイルを名前で指せる。マイナーバージョン 27 から */
    public static final class AddDimensionStyleEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public AddDimensionStyleEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static AddDimensionStyleEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new AddDimensionStyleEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public AddDimensionStyleEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_dimension_style");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public AddDimensionStyleEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 名前。dimension_style の name と同じ決まり */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public AddDimensionStyleEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** 寸法線の 1 本目と 2 本目の補助線の側の端部記号。2 つのブロックの名前で、空の名前は既定の矢印（塗りつぶした閉じた矢印）。DXF は R2000 から変えられる。DWG の端部記号は変えられない */
        public List<String> getEnds() {
            return Json.read(json.get("ends"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getEnds()} を書く。null ならフィールドを除く */
        public AddDimensionStyleEdit withEnds(List<String> value) {
            put("ends", value);
            return this;
        }

        /** 引出線の端部記号。ブロックの名前で、空の名前は既定の矢印。ends と同じ決まり */
        public String getLeader() {
            return Json.read(json.get("leader"), Json::string);
        }

        /** {@link #getLeader()} を書く。null ならフィールドを除く */
        public AddDimensionStyleEdit withLeader(String value) {
            put("leader", value);
            return this;
        }

        /** 端部記号の大きさ（DIMASZ）。文書の単位で、scale を掛ける前の値。負の数は書けない */
        public Double getSize() {
            return Json.read(json.get("size"), Json::number);
        }

        /** {@link #getSize()} を書く。null ならフィールドを除く */
        public AddDimensionStyleEdit withSize(Double value) {
            put("size", value);
            return this;
        }

        /** 端部記号の代わりに描く斜線の大きさ（DIMTSZ）。0 なら斜線を描かない。負の数は書けない */
        public Double getTick() {
            return Json.read(json.get("tick"), Json::number);
        }

        /** {@link #getTick()} を書く。null ならフィールドを除く */
        public AddDimensionStyleEdit withTick(Double value) {
            put("tick", value);
            return this;
        }

        /** 大きさに掛ける倍率（DIMSCALE）。0 はビューの縮尺から決める。負の数は書けない */
        public Double getScale() {
            return Json.read(json.get("scale"), Json::number);
        }

        /** {@link #getScale()} を書く。null ならフィールドを除く */
        public AddDimensionStyleEdit withScale(Double value) {
            put("scale", value);
            return this;
        }
    }

    /** 寸法スタイルを除く（決定 0165）。寸法・引出線・公差などのほかのオブジェクト・今の寸法スタイル（$DIMSTYLE）が指すものと、Standard・子の寸法スタイル・子を持つ寸法スタイル・外部参照に依るものは除けない。後ろにハンドルのない寸法スタイルがあれば、その ID が変わるので除けない。マイナーバージョン 27 から */
    public static final class RemoveDimensionStyleEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RemoveDimensionStyleEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RemoveDimensionStyleEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RemoveDimensionStyleEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public RemoveDimensionStyleEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "remove_dimension_style");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public RemoveDimensionStyleEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 除く寸法スタイルの ID。tables が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public RemoveDimensionStyleEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの寸法スタイルのハッシュ。tables が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public RemoveDimensionStyleEdit withHash(String value) {
            put("hash", value);
            return this;
        }
    }

    /** 文書の点の表し方（marker を持たない点の見え方）を変える（決定 0190）。文書全体の設定なので要素を指さない。読んだときの文書は、apply の hash で確かめる。DXF・DWG はヘッダーの $PDMODE・$PDSIZE に書く。DWG は、変数を書く幅が変わる値（$PDMODE の 0 とほかの値の間の変更、$PDSIZE の 0・1 とほかの値の間の変更）を、マイナーバージョン 39 から書ける（決定 0193）。JWW・SXF は文書の点の表し方を持たないので断る。applied は id と hash を持たない。マイナーバージョン 38 から */
    public static final class PointStyleEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PointStyleEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PointStyleEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PointStyleEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public PointStyleEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "point_style");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public PointStyleEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 基本の形 */
        public String getMark() {
            return Json.read(json.get("mark"), Json::string);
        }

        /** {@link #getMark()} を書く。null ならフィールドを除く */
        public PointStyleEdit withMark(String value) {
            put("mark", value);
            return this;
        }

        /** 円で囲む。書かなければ偽 */
        public Boolean getCircle() {
            return Json.read(json.get("circle"), Json::bool);
        }

        /** {@link #getCircle()} を書く。null ならフィールドを除く */
        public PointStyleEdit withCircle(Boolean value) {
            put("circle", value);
            return this;
        }

        /** 四角で囲む。書かなければ偽 */
        public Boolean getSquare() {
            return Json.read(json.get("square"), Json::bool);
        }

        /** {@link #getSquare()} を書く。null ならフィールドを除く */
        public PointStyleEdit withSquare(Boolean value) {
            put("square", value);
            return this;
        }

        /** 大きさ。0 より大きい有限の数。意味は size_kind で決まる */
        public Double getSize() {
            return Json.read(json.get("size"), Json::number);
        }

        /** {@link #getSize()} を書く。null ならフィールドを除く */
        public PointStyleEdit withSize(Double value) {
            put("size", value);
            return this;
        }

        /** 大きさの意味 */
        public String getSizeKind() {
            return Json.read(json.get("size_kind"), Json::string);
        }

        /** {@link #getSizeKind()} を書く。null ならフィールドを除く */
        public PointStyleEdit withSizeKind(String value) {
            put("size_kind", value);
            return this;
        }
    }

    /**
     * 文書の点の基本の形。dot は小さな点、none はなし、plus は十字、cross はバツ、tick は上向きの短い線
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class PointMark {
        private PointMark() {}

        public static final String DOT = "dot";

        public static final String NONE = "none";

        public static final String PLUS = "plus";

        public static final String CROSS = "cross";

        public static final String TICK = "tick";
    }

    /**
     * 文書の点の大きさの意味。length は点のある空間の長さ、screen は画面の高さに対する百分率
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class PointSizeKind {
        private PointSizeKind() {}

        public static final String LENGTH = "length";

        public static final String SCREEN = "screen";
    }

    /** レイヤを足す（決定 0162）。書かないフィールドは、状態なら表示・印刷・編集でき凍結せず、色・線種・線幅ならレイヤ 0 と同じ。同じ apply の後ろの要素の変更から、足したレイヤを名前で指せる。マイナーバージョン 22 から */
    public static final class AddLayerEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public AddLayerEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static AddLayerEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new AddLayerEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public AddLayerEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_layer");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public AddLayerEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 名前。layer の name と同じ決まり */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public AddLayerEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** 表示する。凍結するなら偽 */
        public Boolean getVisible() {
            return Json.read(json.get("visible"), Json::bool);
        }

        /** {@link #getVisible()} を書く。null ならフィールドを除く */
        public AddLayerEdit withVisible(Boolean value) {
            put("visible", value);
            return this;
        }

        /** 印刷する */
        public Boolean getPrintable() {
            return Json.read(json.get("printable"), Json::bool);
        }

        /** {@link #getPrintable()} を書く。null ならフィールドを除く */
        public AddLayerEdit withPrintable(Boolean value) {
            put("printable", value);
            return this;
        }

        /** 編集できる（ロックしない） */
        public Boolean getEditable() {
            return Json.read(json.get("editable"), Json::bool);
        }

        /** {@link #getEditable()} を書く。null ならフィールドを除く */
        public AddLayerEdit withEditable(Boolean value) {
            put("editable", value);
            return this;
        }

        /** 凍結する */
        public Boolean getFrozen() {
            return Json.read(json.get("frozen"), Json::bool);
        }

        /** {@link #getFrozen()} を書く。null ならフィールドを除く */
        public AddLayerEdit withFrozen(Boolean value) {
            put("frozen", value);
            return this;
        }

        /** 色。aci が要る。inherit は書けない */
        public ColorChange getColor() {
            return Json.read(json.get("color"), ColorChange::of);
        }

        /** {@link #getColor()} を書く。null ならフィールドを除く */
        public AddLayerEdit withColor(ColorChange value) {
            put("color", value);
            return this;
        }

        /** 線種。name か id で指す。inherit は書けない */
        public LineTypeChange getLineType() {
            return Json.read(json.get("line_type"), LineTypeChange::of);
        }

        /** {@link #getLineType()} を書く。null ならフィールドを除く */
        public AddLayerEdit withLineType(LineTypeChange value) {
            put("line_type", value);
            return this;
        }

        /** 線幅。mm か default。inherit は書けない */
        public LineWeightChange getLineWeight() {
            return Json.read(json.get("line_weight"), LineWeightChange::of);
        }

        /** {@link #getLineWeight()} を書く。null ならフィールドを除く */
        public AddLayerEdit withLineWeight(LineWeightChange value) {
            put("line_weight", value);
            return this;
        }
    }

    /** 記号の定義（DXF・DWG のブロック）を足す（#684）。中の要素は、定義の空間に足す。足した定義は、同じ apply の後ろの add の記号から名前で指せる。属性の定義・名前のない定義・外部参照は足せない。結果は id と hash を持たない。足した定義は tables の symbols から名前で引く。マイナーバージョン 99 から */
    public static final class AddSymbolEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public AddSymbolEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static AddSymbolEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new AddSymbolEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public AddSymbolEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_symbol");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public AddSymbolEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 定義の名前。図面にない名前で、layer の name と同じ決まり（DXF・DWG のブロックの名前で書けない文字を含まない）。大文字と小文字は区別しない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public AddSymbolEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** 定義の基点 [X, Y]。記号を置く点に重ねる。書かなければ [0, 0] */
        public List<Double> getBase() {
            return Json.read(json.get("base"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getBase()} を書く。null ならフィールドを除く */
        public AddSymbolEdit withBase(List<Double> value) {
            put("base", value);
            return this;
        }

        /** 中の要素。点は定義の空間の座標で書く。並べた順に足す */
        public List<SymbolElement> getElements() {
            return Json.read(json.get("elements"), v0 -> Json.list(v0, SymbolElement::of));
        }

        /** {@link #getElements()} を書く。null ならフィールドを除く */
        public AddSymbolEdit withElements(List<SymbolElement> value) {
            put("elements", value);
            return this;
        }
    }

    /** 足す記号の定義の中の要素。フィールドは add と同じ意味で、place と kind を持たない。引出線の注記は指せない。マイナーバージョン 99 から */
    public static final class SymbolElement extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SymbolElement(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SymbolElement of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SymbolElement(json);
        }

        /** 空のオブジェクトから作る */
        public SymbolElement() {
            super(new LinkedHashMap<String, Object>());
        }

        /** レイヤの元の名前。layer_id と一緒には書かない。どちらも書かなければレイヤ 0 */
        public String getLayer() {
            return Json.read(json.get("layer"), Json::string);
        }

        /** {@link #getLayer()} を書く。null ならフィールドを除く */
        public SymbolElement withLayer(String value) {
            put("layer", value);
            return this;
        }

        /** レイヤの ID。tables が返したもの */
        public String getLayerId() {
            return Json.read(json.get("layer_id"), Json::string);
        }

        /** {@link #getLayerId()} を書く。null ならフィールドを除く */
        public SymbolElement withLayerId(String value) {
            put("layer_id", value);
            return this;
        }

        /** 色 */
        public ColorChange getColor() {
            return Json.read(json.get("color"), ColorChange::of);
        }

        /** {@link #getColor()} を書く。null ならフィールドを除く */
        public SymbolElement withColor(ColorChange value) {
            put("color", value);
            return this;
        }

        /** 線種 */
        public LineTypeChange getLineType() {
            return Json.read(json.get("line_type"), LineTypeChange::of);
        }

        /** {@link #getLineType()} を書く。null ならフィールドを除く */
        public SymbolElement withLineType(LineTypeChange value) {
            put("line_type", value);
            return this;
        }

        /** 線幅 */
        public LineWeightChange getLineWeight() {
            return Json.read(json.get("line_weight"), LineWeightChange::of);
        }

        /** {@link #getLineWeight()} を書く。null ならフィールドを除く */
        public SymbolElement withLineWeight(LineWeightChange value) {
            put("line_weight", value);
            return this;
        }

        /** 足す形 */
        public Geometry getGeometry() {
            return Json.read(json.get("geometry"), Geometry::of);
        }

        /** {@link #getGeometry()} を書く。null ならフィールドを除く */
        public SymbolElement withGeometry(Geometry value) {
            put("geometry", value);
            return this;
        }
    }

    /**
     * 値を継承する先。layer はレイヤから、block は要素を置いた記号の配置から
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class Inherit {
        private Inherit() {}

        public static final String LAYER = "layer";

        public static final String BLOCK = "block";
    }

    /** 新しい色。inherit か、aci・sxf・jww・rgb の少なくとも 1 つのどちらかを書く。aci・sxf・jww は 1 つだけ書く */
    public static final class ColorChange extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ColorChange(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ColorChange of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ColorChange(json);
        }

        /** 空のオブジェクトから作る */
        public ColorChange() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 継承する先 */
        public String getInherit() {
            return Json.read(json.get("inherit"), Json::string);
        }

        /** {@link #getInherit()} を書く。null ならフィールドを除く */
        public ColorChange withInherit(String value) {
            put("inherit", value);
            return this;
        }

        /** AutoCAD の色の番号（1〜255） */
        public Long getAci() {
            return Json.read(json.get("aci"), Json::integer);
        }

        /** {@link #getAci()} を書く。null ならフィールドを除く */
        public ColorChange withAci(Long value) {
            put("aci", value);
            return this;
        }

        /** SXF の色のコード。1〜16 は既定義色、17 からは利用者定義色を定義の順に数えたもの。マイナーバージョン 29 から */
        public Long getSxf() {
            return Json.read(json.get("sxf"), Json::integer);
        }

        /** {@link #getSxf()} を書く。null ならフィールドを除く */
        public ColorChange withSxf(Long value) {
            put("sxf", value);
            return this;
        }

        /** Jw_cad のペンの番号。0〜9 と、バージョン 420 からの SXF の拡張色 100〜356。マイナーバージョン 30 から */
        public Long getJww() {
            return Json.read(json.get("jww"), Json::integer);
        }

        /** {@link #getJww()} を書く。null ならフィールドを除く */
        public ColorChange withJww(Long value) {
            put("jww", value);
            return this;
        }

        /** [赤, 緑, 青]。それぞれ 0〜255 */
        public List<Long> getRgb() {
            return Json.read(json.get("rgb"), v0 -> Json.list(v0, Json::integer));
        }

        /** {@link #getRgb()} を書く。null ならフィールドを除く */
        public ColorChange withRgb(List<Long> value) {
            put("rgb", value);
            return this;
        }
    }

    /** 新しい線種。inherit・name・id のどれか 1 つを書く */
    public static final class LineTypeChange extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public LineTypeChange(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static LineTypeChange of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new LineTypeChange(json);
        }

        /** 空のオブジェクトから作る */
        public LineTypeChange() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 継承する先 */
        public String getInherit() {
            return Json.read(json.get("inherit"), Json::string);
        }

        /** {@link #getInherit()} を書く。null ならフィールドを除く */
        public LineTypeChange withInherit(String value) {
            put("inherit", value);
            return this;
        }

        /** 線種の元の名前。図面にある線種で、名前が 1 つに決まるもの */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public LineTypeChange withName(String value) {
            put("name", value);
            return this;
        }

        /** 線種の ID。tables が返したもの。同じ名前の項目が複数あるときは書き戻せない。マイナーバージョン 8 から */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public LineTypeChange withId(String value) {
            put("id", value);
            return this;
        }
    }

    /** 新しい線幅。inherit・mm・default のどれか 1 つを書く */
    public static final class LineWeightChange extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public LineWeightChange(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static LineWeightChange of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new LineWeightChange(json);
        }

        /** 空のオブジェクトから作る */
        public LineWeightChange() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 継承する先 */
        public String getInherit() {
            return Json.read(json.get("inherit"), Json::string);
        }

        /** {@link #getInherit()} を書く。null ならフィールドを除く */
        public LineWeightChange withInherit(String value) {
            put("inherit", value);
            return this;
        }

        /** 用紙の上の幅（mm）。0 以上 */
        public Double getMm() {
            return Json.read(json.get("mm"), Json::number);
        }

        /** {@link #getMm()} を書く。null ならフィールドを除く */
        public LineWeightChange withMm(Double value) {
            put("mm", value);
            return this;
        }

        /** true なら、文書の既定の線幅 */
        public Boolean getDefault() {
            return Json.read(json.get("default"), Json::bool);
        }

        /** {@link #getDefault()} を書く。null ならフィールドを除く */
        public LineWeightChange withDefault(Boolean value) {
            put("default", value);
            return this;
        }
    }

    /** 開いた文書を図面モデル（L2）に変換し、レイヤと線種の表の項目を返す（決定 0156）。マイナーバージョン 8 から */
    public static final class TablesRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public TablesRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static TablesRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new TablesRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public TablesRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "tables");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public TablesRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public TablesRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public TablesRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public TablesRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public TablesRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public TablesRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で作ったもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public TablesRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 結果の返し方。省略または json は従来どおり各表の配列に返す。arrow または tsv を指定すると各配列は空にし、blobs に 5 つの表の blob を登録して table_blobs に番号を返す。マイナーバージョン 118 から */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public TablesRequest withFormat(String value) {
            put("format", value);
            return this;
        }
    }

    /** 表の項目。図面モデルの順 */
    public static final class TablesResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public TablesResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static TablesResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new TablesResult(json);
        }

        /** 空のオブジェクトから作る */
        public TablesResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** レイヤ */
        public List<LayerItem> getLayers() {
            return Json.read(json.get("layers"), v0 -> Json.list(v0, LayerItem::of));
        }

        /** {@link #getLayers()} を書く。null ならフィールドを除く */
        public TablesResult withLayers(List<LayerItem> value) {
            put("layers", value);
            return this;
        }

        /** 線種。マイナーバージョン 26 から、定義を持つ */
        public List<LineTypeItem> getLineTypes() {
            return Json.read(json.get("line_types"), v0 -> Json.list(v0, LineTypeItem::of));
        }

        /** {@link #getLineTypes()} を書く。null ならフィールドを除く */
        public TablesResult withLineTypes(List<LineTypeItem> value) {
            put("line_types", value);
            return this;
        }

        /** 寸法スタイル。マイナーバージョン 27 から、端部記号と大きさを持つ */
        public List<DimensionStyleItem> getDimensionStyles() {
            return Json.read(json.get("dimension_styles"), v0 -> Json.list(v0, DimensionStyleItem::of));
        }

        /** {@link #getDimensionStyles()} を書く。null ならフィールドを除く */
        public TablesResult withDimensionStyles(List<DimensionStyleItem> value) {
            put("dimension_styles", value);
            return this;
        }

        /** 文字スタイル（決定 0158）。要素が名前で指すだけで、ファイルに定義がないものは、定義のフィールドを持たない項目として後ろに並ぶ。マイナーバージョン 20 から */
        public List<TextStyleItem> getTextStyles() {
            return Json.read(json.get("text_styles"), v0 -> Json.list(v0, TextStyleItem::of));
        }

        /** {@link #getTextStyles()} を書く。null ならフィールドを除く */
        public TablesResult withTextStyles(List<TextStyleItem> value) {
            put("text_styles", value);
            return this;
        }

        /** 記号の定義。配置されていないものも含む。マイナーバージョン 81 から */
        public List<SymbolDefinitionItem> getSymbols() {
            return Json.read(json.get("symbols"), v0 -> Json.list(v0, SymbolDefinitionItem::of));
        }

        /** {@link #getSymbols()} を書く。null ならフィールドを除く */
        public TablesResult withSymbols(List<SymbolDefinitionItem> value) {
            put("symbols", value);
            return this;
        }

        /** format に arrow または tsv を指定したときの表ごとの blob 番号。json または省略時は持たない。マイナーバージョン 118 から */
        public TableBlobs getTableBlobs() {
            return Json.read(json.get("table_blobs"), TableBlobs::of);
        }

        /** {@link #getTableBlobs()} を書く。null ならフィールドを除く */
        public TablesResult withTableBlobs(TableBlobs value) {
            put("table_blobs", value);
            return this;
        }
    }

    /** 記号の定義。要素と属性の配置や書式は元の定義に保ち、名前と属性の既定値を一覧にする */
    public static final class SymbolDefinitionItem extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SymbolDefinitionItem(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SymbolDefinitionItem of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SymbolDefinitionItem(json);
        }

        /** 空のオブジェクトから作る */
        public SymbolDefinitionItem() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 定義の空間の公開 ID。entities.place と同じ */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public SymbolDefinitionItem withId(String value) {
            put("id", value);
            return this;
        }

        /** 定義を識別する名前空間 */
        public String getNamespace() {
            return Json.read(json.get("namespace"), Json::string);
        }

        /** {@link #getNamespace()} を書く。null ならフィールドを除く */
        public SymbolDefinitionItem withNamespace(String value) {
            put("namespace", value);
            return this;
        }

        /** 元の名前。add の記号の name に使う */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public SymbolDefinitionItem withName(String value) {
            put("name", value);
            return this;
        }

        /** 定義の基点。定義の空間の座標と単位。不明なら持たない */
        public Point2 getBase() {
            return Json.read(json.get("base"), Point2::of);
        }

        /** {@link #getBase()} を書く。null ならフィールドを除く */
        public SymbolDefinitionItem withBase(Point2 value) {
            put("base", value);
            return this;
        }

        /** 属性のタグ・既定値・入力の指定。元の順を保つ */
        public List<SymbolAttributeDefinition> getAttributes() {
            return Json.read(json.get("attributes"), v0 -> Json.list(v0, SymbolAttributeDefinition::of));
        }

        /** {@link #getAttributes()} を書く。null ならフィールドを除く */
        public SymbolDefinitionItem withAttributes(List<SymbolAttributeDefinition> value) {
            put("attributes", value);
            return this;
        }

        /** 寸法などが作った無名の定義である */
        public Boolean getAnonymous() {
            return Json.read(json.get("anonymous"), Json::bool);
        }

        /** {@link #getAnonymous()} を書く。null ならフィールドを除く */
        public SymbolDefinitionItem withAnonymous(Boolean value) {
            put("anonymous", value);
            return this;
        }

        /** 外部参照の元のパス。参照先を開かない。外部参照でなければ持たない */
        public String getExternal() {
            return Json.read(json.get("external"), Json::string);
        }

        /** {@link #getExternal()} を書く。null ならフィールドを除く */
        public SymbolDefinitionItem withExternal(String value) {
            put("external", value);
            return this;
        }

        /** 定義の出所 */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public SymbolDefinitionItem withSource(Source value) {
            put("source", value);
            return this;
        }
    }

    /** 記号の属性の定義。タグと値は翻訳しない。配置・書式・スタイルは一覧には含めない */
    public static final class SymbolAttributeDefinition extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SymbolAttributeDefinition(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SymbolAttributeDefinition of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SymbolAttributeDefinition(json);
        }

        /** 空のオブジェクトから作る */
        public SymbolAttributeDefinition() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元のタグ */
        public String getTag() {
            return Json.read(json.get("tag"), Json::string);
        }

        /** {@link #getTag()} を書く。null ならフィールドを除く */
        public SymbolAttributeDefinition withTag(String value) {
            put("tag", value);
            return this;
        }

        /** 既定の 1 行の値 */
        public String getValue() {
            return Json.read(json.get("value"), Json::string);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public SymbolAttributeDefinition withValue(String value) {
            put("value", value);
            return this;
        }

        /** 複数行の値があるとき、その元の書式つきの文字列。読むための値 */
        public String getFormattedValue() {
            return Json.read(json.get("formatted_value"), Json::string);
        }

        /** {@link #getFormattedValue()} を書く。null ならフィールドを除く */
        public SymbolAttributeDefinition withFormattedValue(String value) {
            put("formatted_value", value);
            return this;
        }

        /** 値を尋ねる文 */
        public String getPrompt() {
            return Json.read(json.get("prompt"), Json::string);
        }

        /** {@link #getPrompt()} を書く。null ならフィールドを除く */
        public SymbolAttributeDefinition withPrompt(String value) {
            put("prompt", value);
            return this;
        }

        /** 値が決まっていて、配置ごとに変えない */
        public Boolean getConstant() {
            return Json.read(json.get("constant"), Json::bool);
        }

        /** {@link #getConstant()} を書く。null ならフィールドを除く */
        public SymbolAttributeDefinition withConstant(Boolean value) {
            put("constant", value);
            return this;
        }

        /** 入力した値を確かめる指定 */
        public Boolean getVerify() {
            return Json.read(json.get("verify"), Json::bool);
        }

        /** {@link #getVerify()} を書く。null ならフィールドを除く */
        public SymbolAttributeDefinition withVerify(Boolean value) {
            put("verify", value);
            return this;
        }

        /** 尋ねずに既定の値を使う指定 */
        public Boolean getPreset() {
            return Json.read(json.get("preset"), Json::bool);
        }

        /** {@link #getPreset()} を書く。null ならフィールドを除く */
        public SymbolAttributeDefinition withPreset(Boolean value) {
            put("preset", value);
            return this;
        }

        /** 属性を表示しない */
        public Boolean getHidden() {
            return Json.read(json.get("hidden"), Json::bool);
        }

        /** {@link #getHidden()} を書く。null ならフィールドを除く */
        public SymbolAttributeDefinition withHidden(Boolean value) {
            put("hidden", value);
            return this;
        }

        /** 属性の出所 */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public SymbolAttributeDefinition withSource(Source value) {
            put("source", value);
            return this;
        }
    }

    /** 開いた文書を図面モデル（L2）に変換し、起点から配置をたどって、2D のシーンを blob で返す（決定 0172）。シーンの配置は schema/scene.toml にある。マイナーバージョン 33 から */
    public static final class SceneRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SceneRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SceneRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SceneRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public SceneRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "scene");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public SceneRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public SceneRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public SceneRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public SceneRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public SceneRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public SceneRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で作ったもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public SceneRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 起点。実寸の空間・記号の定義の空間・用紙の ID（drawing と entities が返すもの） */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public SceneRequest withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 起点の用紙のビューの番号。用紙のビューの並びの順で、0 から数える。書けば、そのビューを通した空間の要素だけを描く。from が用紙のときだけ書ける */
        public Long getView() {
            return Json.read(json.get("view"), Json::integer);
        }

        /** {@link #getView()} を書く。null ならフィールドを除く */
        public SceneRequest withView(Long value) {
            put("view", value);
            return this;
        }

        /** [x の最小, y の最小, x の最大, y の最大]。起点の座標の長方形。範囲の重なる塊だけを返す */
        public List<Double> getRegion() {
            return Json.read(json.get("region"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getRegion()} を書く。null ならフィールドを除く */
        public SceneRequest withRegion(List<Double> value) {
            put("region", value);
            return this;
        }

        /** 弦の誤差（起点の長さ）。0 より大きい。書かなければ、用紙からは 0.02 mm、空間からは要素の範囲の対角線の 1/50000 */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public SceneRequest withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** true なら印刷する要素を、書かないか false なら表示する要素を描く */
        public Boolean getPrint() {
            return Json.read(json.get("print"), Json::bool);
        }

        /** {@link #getPrint()} を書く。null ならフィールドを除く */
        public SceneRequest withPrint(Boolean value) {
            put("print", value);
            return this;
        }

        /** 色の表の入力の名前（zm_push で渡したもの）、または組み込みの表 builtin:cad-v1。プロファイルの色の語彙と同じ形の JSON で、values に rgb（#rrggbb）と aci・sxf・jww の符号を並べる（決定 0138・0178）。書かなければ、ファイルが RGB を持たない色は未解決のフラグを立てる */
        public String getPalette() {
            return Json.read(json.get("palette"), Json::string);
        }

        /** {@link #getPalette()} を書く。null ならフィールドを除く */
        public SceneRequest withPalette(String value) {
            put("palette", value);
            return this;
        }

        /** 文字を置くフォント（決定 0188）。書けば、文字を字形で置き、シーンの字形のセクションに形と変換を返す。文字スタイルと書式の区間のフォントの名前（シーンの font_names）で引き、同じ名前、なければ ASCII の大文字と小文字を区別しない名前で合わせる。合うものがなければ名前のないフォントで置く。マイナーバージョン 37 から */
        public List<SceneFont> getFonts() {
            return Json.read(json.get("fonts"), v0 -> Json.list(v0, SceneFont::of));
        }

        /** {@link #getFonts()} を書く。null ならフィールドを除く */
        public SceneRequest withFonts(List<SceneFont> value) {
            put("fonts", value);
            return this;
        }

        /** 形式の宣言値の高さ（キーは dxf.TEXT.40・dxf.MTEXT.40・jww.moji.size_y など）が、フォントのどの寸法に当たるか（決定 0176・0188）。書かないキーは、表示と比べて決めた意味（dxf.TEXT.40 は capital_a。マイナーバージョン 59 から）にし、それもなければ大文字の高さとみなす。fonts を書いたときだけ使う。マイナーバージョン 37 から */
        public Map<String, String> getHeights() {
            return Json.read(json.get("heights"), v0 -> Json.map(v0, Json::string));
        }

        /** {@link #getHeights()} を書く。null ならフィールドを除く */
        public SceneRequest withHeights(Map<String, String> value) {
            put("heights", value);
            return this;
        }
    }

    /** 建物モデルを開口付きの 3D シーンにし、ZMS3 の blob で返す。86 から地物の面と高さのある線・面も扱う。階・クラス・ID の各条件の中は和、条件どうしは積。箱は要素の重なりで選び、メッシュを切らない。88 から点群を元の八分木の節ごとの点の区画（ZMS3 1.1）で返す。点群の点は pointcloud と同じ節の順で選び、座標系と高さの基準を変換しない。94 から平面直角座標系の GeoTIFF の DEM も、外枠の地物でなく標高格子を点群と同じ点の区画で返す。105 から surface で、DEM を地形の面（セル代表点を頂点にした三角形のメッシュ）で返す。マイナーバージョン 82 から */
    public static final class Scene3dRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Scene3dRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Scene3dRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Scene3dRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public Scene3dRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "scene3d");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public Scene3dRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public Scene3dRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public Scene3dRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public Scene3dRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public Scene3dRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public Scene3dRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** open で作った建物・地物・点群の文書名。点群は 88 から */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public Scene3dRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 所属する階の要素の ID。省略は全階、空の配列は何も選ばない。地物と点群には指定できない */
        public List<String> getStoreys() {
            return Json.read(json.get("storeys"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getStoreys()} を書く。null ならフィールドを除く */
        public Scene3dRequest withStoreys(List<String> value) {
            put("storeys", value);
            return this;
        }

        /** 建物のクラス名か地物の型。大文字・小文字を区別する。省略は全種類、空の配列は何も選ばない。点群には指定できない */
        public List<String> getClasses() {
            return Json.read(json.get("classes"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getClasses()} を書く。null ならフィールドを除く */
        public Scene3dRequest withClasses(List<String> value) {
            put("classes", value);
            return this;
        }

        /** 建物の要素か元の地物の ID。省略は全要素、空の配列は何も選ばない。建物では参照する階の行も返す。点群には指定できない */
        public List<String> getIds() {
            return Json.read(json.get("ids"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getIds()} を書く。null ならフィールドを除く */
        public Scene3dRequest withIds(List<String> value) {
            put("ids", value);
            return this;
        }

        /** 地物だけに指定する投影先の平面直角座標系の系（1〜19）。省略時は元の系、経緯度では範囲の中心から計算用の系を仮定して診断する。86 から */
        public Long getZone() {
            return Json.read(json.get("zone"), Json::integer);
        }

        /** {@link #getZone()} を書く。null ならフィールドを除く */
        public Scene3dRequest withZone(Long value) {
            put("zone", value);
            return this;
        }

        /** 地物だけに指定する LOD（0〜4）。省略時は選択した地物にある最大の LOD を 1 段選ぶ。LOD のない形は含める。86 から */
        public Long getLod() {
            return Json.read(json.get("lod"), Json::integer);
        }

        /** {@link #getLod()} を書く。null ならフィールドを除く */
        public Scene3dRequest withLod(Long value) {
            put("lod", value);
            return this;
        }

        /** プロジェクト空間の文書単位の箱。重なる要素を選び、形のない要素も残す。切り抜きは読み手が行う */
        public Scene3dBox getBox() {
            return Json.read(json.get("box"), Scene3dBox::of);
        }

        /** {@link #getBox()} を書く。null ならフィールドを除く */
        public Scene3dRequest withBox(Scene3dBox value) {
            put("box", value);
            return this;
        }

        /** 点群だけに指定する返す点の数の上限。省略時は選んだすべての点。88 から。DEM を surface で返すときは、頂点にする格子点の数の上限。超えれば間引く間隔を 2 倍ずつ広げ、それでも超えれば何も返さない */
        public Long getLimit() {
            return Json.read(json.get("limit"), Json::integer);
        }

        /** {@link #getLimit()} を書く。null ならフィールドを除く */
        public Scene3dRequest withLimit(Long value) {
            put("limit", value);
            return this;
        }

        /** 平面直角座標系の GeoTIFF の DEM だけに指定する。真なら標高格子を点でなく地形の面で返す。セル代表点を頂点にし、隣り合う 4 つの格子点が点にできれば 2 個、3 つなら 1 個の三角形を作る。nodata などのセルは面に含めない。面は 128 間隔四方の区画ごとの要素（ID は区画の初めの行と列の r&lt;行&gt;c&lt;列&gt;、クラスは dem）に分け、隣の区画と縁の頂点を共有する。座標系と高さの基準は変換しない。偽か省略なら点で返す。105 から */
        public Boolean getSurface() {
            return Json.read(json.get("surface"), Json::bool);
        }

        /** {@link #getSurface()} を書く。null ならフィールドを除く */
        public Scene3dRequest withSurface(Boolean value) {
            put("surface", value);
            return this;
        }

        /** 文書単位の正の有限値。点群では点の間隔（メートル）で、これより細かい段の節を選ばない。DEM の面では頂点の間隔（メートル）で、セル代表点の間隔の整数倍のうち、これ以上でもっとも細かい間隔に間引く。建物では曲線を分ける弦の誤差。地物では f32 の座標の丸めをこの値の 1/4 までに制限し、投影した辺全体の誤差は含めない。省略時は対象範囲の対角線の 1/50000、空か点だけなら 1 mm 相当。建物の範囲は 1 mm の予備評価で求める */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public Scene3dRequest withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }
    }

    /** 建物ではプロジェクト空間の文書単位、地物では投影先の、点群では元の座標系の東・北・高さのメートルの箱。Z が上 */
    public static final class Scene3dBox extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Scene3dBox(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Scene3dBox of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Scene3dBox(json);
        }

        /** 空のオブジェクトから作る */
        public Scene3dBox() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 最小の X・Y・Z の 3 値 */
        public List<Double> getMin() {
            return Json.read(json.get("min"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getMin()} を書く。null ならフィールドを除く */
        public Scene3dBox withMin(List<Double> value) {
            put("min", value);
            return this;
        }

        /** 最大の X・Y・Z の 3 値 */
        public List<Double> getMax() {
            return Json.read(json.get("max"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getMax()} を書く。null ならフィールドを除く */
        public Scene3dBox withMax(List<Double> value) {
            put("max", value);
            return this;
        }
    }

    /** 建物では文書が持つ地図への変換の元値で、シーンの座標へ適用していない。地物では投影先の EPSG 名と恒等変換を返し、シーンの X・Y は既に東・北のメートル */
    public static final class Scene3dMap extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Scene3dMap(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Scene3dMap of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Scene3dMap(json);
        }

        /** 空のオブジェクトから作る */
        public Scene3dMap() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 地図の座標系の名前。未指定なら持たない */
        public String getCrsName() {
            return Json.read(json.get("crs_name"), Json::string);
        }

        /** {@link #getCrsName()} を書く。null ならフィールドを除く */
        public Scene3dMap withCrsName(String value) {
            put("crs_name", value);
            return this;
        }

        /** 東への移動 */
        public Double getEastings() {
            return Json.read(json.get("eastings"), Json::number);
        }

        /** {@link #getEastings()} を書く。null ならフィールドを除く */
        public Scene3dMap withEastings(Double value) {
            put("eastings", value);
            return this;
        }

        /** 北への移動 */
        public Double getNorthings() {
            return Json.read(json.get("northings"), Json::number);
        }

        /** {@link #getNorthings()} を書く。null ならフィールドを除く */
        public Scene3dMap withNorthings(Double value) {
            put("northings", value);
            return this;
        }

        /** 高さの移動 */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public Scene3dMap withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 地図の X 軸の横の成分の元値 */
        public Double getXAxisAbscissa() {
            return Json.read(json.get("x_axis_abscissa"), Json::number);
        }

        /** {@link #getXAxisAbscissa()} を書く。null ならフィールドを除く */
        public Scene3dMap withXAxisAbscissa(Double value) {
            put("x_axis_abscissa", value);
            return this;
        }

        /** 地図の X 軸の縦の成分の元値 */
        public Double getXAxisOrdinate() {
            return Json.read(json.get("x_axis_ordinate"), Json::number);
        }

        /** {@link #getXAxisOrdinate()} を書く。null ならフィールドを除く */
        public Scene3dMap withXAxisOrdinate(Double value) {
            put("x_axis_ordinate", value);
            return this;
        }

        /** 地図への尺度の元値 */
        public Double getScale() {
            return Json.read(json.get("scale"), Json::number);
        }

        /** {@link #getScale()} を書く。null ならフィールドを除く */
        public Scene3dMap withScale(Double value) {
            put("scale", value);
            return this;
        }
    }

    /** 返した 3D シーンの列の行数。共有するメッシュの点と面は 1 回だけ数える */
    public static final class Scene3dCounts extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Scene3dCounts(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Scene3dCounts of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Scene3dCounts(json);
        }

        /** 空のオブジェクトから作る */
        public Scene3dCounts() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 塊 */
        public Long getChunks() {
            return Json.read(json.get("chunks"), Json::integer);
        }

        /** {@link #getChunks()} を書く。null ならフィールドを除く */
        public Scene3dCounts withChunks(Long value) {
            put("chunks", value);
            return this;
        }

        /** 共有するメッシュ */
        public Long getMeshes() {
            return Json.read(json.get("meshes"), Json::integer);
        }

        /** {@link #getMeshes()} を書く。null ならフィールドを除く */
        public Scene3dCounts withMeshes(Long value) {
            put("meshes", value);
            return this;
        }

        /** メッシュの配置 */
        public Long getInstances() {
            return Json.read(json.get("instances"), Json::integer);
        }

        /** {@link #getInstances()} を書く。null ならフィールドを除く */
        public Scene3dCounts withInstances(Long value) {
            put("instances", value);
            return this;
        }

        /** 要素と参照先の階。形のない行も含む */
        public Long getElements() {
            return Json.read(json.get("elements"), Json::integer);
        }

        /** {@link #getElements()} を書く。null ならフィールドを除く */
        public Scene3dCounts withElements(Long value) {
            put("elements", value);
            return this;
        }

        /** 色 */
        public Long getColors() {
            return Json.read(json.get("colors"), Json::integer);
        }

        /** {@link #getColors()} を書く。null ならフィールドを除く */
        public Scene3dCounts withColors(Long value) {
            put("colors", value);
            return this;
        }

        /** 局所の頂点 */
        public Long getVertices() {
            return Json.read(json.get("vertices"), Json::integer);
        }

        /** {@link #getVertices()} を書く。null ならフィールドを除く */
        public Scene3dCounts withVertices(Long value) {
            put("vertices", value);
            return this;
        }

        /** 三角形 */
        public Long getTriangles() {
            return Json.read(json.get("triangles"), Json::integer);
        }

        /** {@link #getTriangles()} を書く。null ならフィールドを除く */
        public Scene3dCounts withTriangles(Long value) {
            put("triangles", value);
            return this;
        }

        /** 形の稜線 */
        public Long getEdges() {
            return Json.read(json.get("edges"), Json::integer);
        }

        /** {@link #getEdges()} を書く。null ならフィールドを除く */
        public Scene3dCounts withEdges(Long value) {
            put("edges", value);
            return this;
        }

        /** 点群の点。点群のシーンだけが持つ。88 から */
        public Long getPoints() {
            return Json.read(json.get("points"), Json::integer);
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public Scene3dCounts withPoints(Long value) {
            put("points", value);
            return this;
        }
    }

    /** 3D シーンの座標・許容差・行数と blob の番号 */
    public static final class Scene3dResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Scene3dResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Scene3dResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Scene3dResult(json);
        }

        /** 空のオブジェクトから作る */
        public Scene3dResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の建物か地物の文書名 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public Scene3dResult withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** シーンの座標と許容差の長さの単位 */
        public BuildingUnit getUnit() {
            return Json.read(json.get("unit"), BuildingUnit::of);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public Scene3dResult withUnit(BuildingUnit value) {
            put("unit", value);
            return this;
        }

        /** 文書の地図への変換。なければ持たない */
        public Scene3dMap getMap() {
            return Json.read(json.get("map"), Scene3dMap::of);
        }

        /** {@link #getMap()} を書く。null ならフィールドを除く */
        public Scene3dResult withMap(Scene3dMap value) {
            put("map", value);
            return this;
        }

        /** 地物の高さの基準と成果を表す EPSG。元が不明なら持たない。86 から */
        public Long getHeightCrs() {
            return Json.read(json.get("height_crs"), Json::integer);
        }

        /** {@link #getHeightCrs()} を書く。null ならフィールドを除く */
        public Scene3dResult withHeightCrs(Long value) {
            put("height_crs", value);
            return this;
        }

        /** 地物で選択した LOD。LOD のない形だけなら持たない。86 から */
        public Long getLod() {
            return Json.read(json.get("lod"), Json::integer);
        }

        /** {@link #getLod()} を書く。null ならフィールドを除く */
        public Scene3dResult withLod(Long value) {
            put("lod", value);
            return this;
        }

        /** 使った文書単位の許容差。建物では曲線の弦の誤差、地物では f32 の丸めの上限の 4 倍。点群では要求の点の間隔、省略時は返したもっとも深い段の点の間隔。DEM の面では使った頂点の間隔。丸めのずれは別の診断で返す */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public Scene3dResult withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 点群で上限のために返さなかった点がある。DEM の面では、上限のために面を返さなかった。点群と DEM のシーンだけが持つ。88 から */
        public Boolean getTruncated() {
            return Json.read(json.get("truncated"), Json::bool);
        }

        /** {@link #getTruncated()} を書く。null ならフィールドを除く */
        public Scene3dResult withTruncated(Boolean value) {
            put("truncated", value);
            return this;
        }

        /** 要求の断面の箱。なければ持たない */
        public Scene3dBox getBox() {
            return Json.read(json.get("box"), Scene3dBox::of);
        }

        /** {@link #getBox()} を書く。null ならフィールドを除く */
        public Scene3dResult withBox(Scene3dBox value) {
            put("box", value);
            return this;
        }

        /** 返した塊の文書単位の範囲。形がなければ持たない */
        public Scene3dBox getExtent() {
            return Json.read(json.get("extent"), Scene3dBox::of);
        }

        /** {@link #getExtent()} を書く。null ならフィールドを除く */
        public Scene3dResult withExtent(Scene3dBox value) {
            put("extent", value);
            return this;
        }

        /** シーンの行数 */
        public Scene3dCounts getCounts() {
            return Json.read(json.get("counts"), Scene3dCounts::of);
        }

        /** {@link #getCounts()} を書く。null ならフィールドを除く */
        public Scene3dResult withCounts(Scene3dCounts value) {
            put("counts", value);
            return this;
        }

        /** 種類が scene3d の blob の番号。zm_take で取り出す */
        public Long getBlob() {
            return Json.read(json.get("blob"), Json::integer);
        }

        /** {@link #getBlob()} を書く。null ならフィールドを除く */
        public Scene3dResult withBlob(Long value) {
            put("blob", value);
            return this;
        }
    }

    /** 開いた文書を scene と同じ起点・配置・フォントで 2D のシーンにし、画像を blob で返す（決定 0272・0275・0277）。字形の輪郭だけを描き、字形のない空でない文字・外部画像・名前付きの点記号は元の ID と unit を診断して描かない。シーン生成と描画で同じ予算と中断の合図を使い、失敗では画像を返さない。PNG は最大 16777216 画素で、変換後の座標は絶対値 2^31 ピクセル以内。SVG はマイナーバージョン 64、PNG は 65 から */
    public static final class RenderRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RenderRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RenderRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RenderRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public RenderRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "render");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public RenderRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public RenderRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public RenderRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public RenderRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public RenderRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public RenderRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で作ったもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public RenderRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** scene と同じ起点。実寸の空間・記号の定義の空間・用紙の ID */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public RenderRequest withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 起点の用紙のビューの番号。0 から数える。from が用紙のときだけ書ける。scene と同じ意味 */
        public Long getView() {
            return Json.read(json.get("view"), Json::integer);
        }

        /** {@link #getView()} を書く。null ならフィールドを除く */
        public RenderRequest withView(Long value) {
            put("view", value);
            return this;
        }

        /** 画像の出力形式 */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public RenderRequest withFormat(String value) {
            put("format", value);
            return this;
        }

        /** 出力の幅（ピクセル） */
        public Long getWidth() {
            return Json.read(json.get("width"), Json::integer);
        }

        /** {@link #getWidth()} を書く。null ならフィールドを除く */
        public RenderRequest withWidth(Long value) {
            put("width", value);
            return this;
        }

        /** 出力の高さ（ピクセル） */
        public Long getHeight() {
            return Json.read(json.get("height"), Json::integer);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public RenderRequest withHeight(Long value) {
            put("height", value);
            return this;
        }

        /** [x の最小, y の最小, x の最大, y の最大]。起点の座標で、幅と高さが正の有限値になる範囲を明示する。scene の範囲の絞り込みにも使い、縦横同率で中央に収めて範囲外を切る。縦横比の違いによる余白は背景色にする */
        public List<Double> getRegion() {
            return Json.read(json.get("region"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getRegion()} を書く。null ならフィールドを除く */
        public RenderRequest withRegion(List<Double> value) {
            put("region", value);
            return this;
        }

        /** 用紙 mm の線幅をピクセルへ直す DPI。正の有限値。座標の単位を mm と推測しない。線幅 0 は 1 ピクセル */
        public Double getDpi() {
            return Json.read(json.get("dpi"), Json::number);
        }

        /** {@link #getDpi()} を書く。null ならフィールドを除く */
        public RenderRequest withDpi(Double value) {
            put("dpi", value);
            return this;
        }

        /** 背景の sRGB と alpha。[r, g, b, a] の 4 値を 0〜255 で明示する */
        public List<Long> getBackground() {
            return Json.read(json.get("background"), v0 -> Json.list(v0, Json::integer));
        }

        /** {@link #getBackground()} を書く。null ならフィールドを除く */
        public RenderRequest withBackground(List<Long> value) {
            put("background", value);
            return this;
        }

        /** ACI 7 と未解決の色に使う sRGB と alpha。[r, g, b, a] の 4 値を 0〜255 で明示する。未解決の色は診断する */
        public List<Long> getForeground() {
            return Json.read(json.get("foreground"), v0 -> Json.list(v0, Json::integer));
        }

        /** {@link #getForeground()} を書く。null ならフィールドを除く */
        public RenderRequest withForeground(List<Long> value) {
            put("foreground", value);
            return this;
        }

        /** scene と同じ弦の誤差（起点の長さ）。0 より大きい。書かなければ用紙は 0.02 mm、空間は要素の範囲の対角線の 1/50000 */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public RenderRequest withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** scene と同じ指定。true は印刷する要素、書かないか false は表示する要素を描く */
        public Boolean getPrint() {
            return Json.read(json.get("print"), Json::bool);
        }

        /** {@link #getPrint()} を書く。null ならフィールドを除く */
        public RenderRequest withPrint(Boolean value) {
            put("print", value);
            return this;
        }

        /** 隠すレイヤの公開 ID の一覧。scene の layer_ids と同じ値で描画単位を除く。未知の ID は失敗、省略または空なら従来どおり描く */
        public List<String> getHiddenLayers() {
            return Json.read(json.get("hidden_layers"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getHiddenLayers()} を書く。null ならフィールドを除く */
        public RenderRequest withHiddenLayers(List<String> value) {
            put("hidden_layers", value);
            return this;
        }

        /** scene と同じ色の表の入力の名前、または組み込みの表 builtin:cad-v1。zm_push で渡した JSON の values に rgb と aci・sxf・jww の符号を並べる */
        public String getPalette() {
            return Json.read(json.get("palette"), Json::string);
        }

        /** {@link #getPalette()} を書く。null ならフィールドを除く */
        public RenderRequest withPalette(String value) {
            put("palette", value);
            return this;
        }

        /** scene と同じフォントの指定。名前を合わせ、なければ名前のないフォントを使う。字形の輪郭を作るため、zm_push でフォントのバイト列を渡す。OS のフォントは探索しない */
        public List<SceneFont> getFonts() {
            return Json.read(json.get("fonts"), v0 -> Json.list(v0, SceneFont::of));
        }

        /** {@link #getFonts()} を書く。null ならフィールドを除く */
        public RenderRequest withFonts(List<SceneFont> value) {
            put("fonts", value);
            return this;
        }

        /** scene と同じ宣言値の高さの意味。fonts を書いたときだけ使う。書かないキーは既定の意味に従う（決定 0176・0188） */
        public Map<String, String> getHeights() {
            return Json.read(json.get("heights"), v0 -> Json.map(v0, Json::string));
        }

        /** {@link #getHeights()} を書く。null ならフィールドを除く */
        public RenderRequest withHeights(Map<String, String> value) {
            put("heights", value);
            return this;
        }
    }

    /**
     * 画像の出力形式。svg は SVG 1.1（image/svg+xml）、png は RGBA8・非インターレースの PNG（image/png、マイナーバージョン 65 から）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class RenderFormat {
        private RenderFormat() {}

        public static final String SVG = "svg";

        public static final String PNG = "png";
    }

    /** 画像の形式・サイズと、シーンの起点・単位・許容差、画像の blob の番号 */
    public static final class RenderResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RenderResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RenderResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RenderResult(json);
        }

        /** 空のオブジェクトから作る */
        public RenderResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 画像の出力形式 */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public RenderResult withFormat(String value) {
            put("format", value);
            return this;
        }

        /** 出力の幅（ピクセル） */
        public Long getWidth() {
            return Json.read(json.get("width"), Json::integer);
        }

        /** {@link #getWidth()} を書く。null ならフィールドを除く */
        public RenderResult withWidth(Long value) {
            put("width", value);
            return this;
        }

        /** 出力の高さ（ピクセル） */
        public Long getHeight() {
            return Json.read(json.get("height"), Json::integer);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public RenderResult withHeight(Long value) {
            put("height", value);
            return this;
        }

        /** シーンの起点の ID */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public RenderResult withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 起点のビューの番号。ビューでなければ持たない */
        public Long getView() {
            return Json.read(json.get("view"), Json::integer);
        }

        /** {@link #getView()} を書く。null ならフィールドを除く */
        public RenderResult withView(Long value) {
            put("view", value);
            return this;
        }

        /** 起点の座標の単位。用紙とビューからは millimeter */
        public String getUnit() {
            return Json.read(json.get("unit"), Json::string);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public RenderResult withUnit(String value) {
            put("unit", value);
            return this;
        }

        /** シーンで使った弦の誤差（起点の長さ） */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public RenderResult withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 画像の blob の番号（種類は image）。zm_take で取り出す */
        public Long getBlob() {
            return Json.read(json.get("blob"), Json::integer);
        }

        /** {@link #getBlob()} を書く。null ならフィールドを除く */
        public RenderResult withBlob(Long value) {
            put("blob", value);
            return this;
        }
    }

    /** 開いた TIFF・GeoTIFF の指定ページの画素を RGBA8・非インターレースの PNG に復号し、画像の blob で返す（#877）。複数ページの TIFF は page で 1 から数えるページ番号を選ぶ（書かなければ 1）。max_side を指定すると、長辺が max_side 以下になるよう縦横比を保って縮小して返す（最大 16777216 画素）。マイナーバージョン 73 から */
    public static final class RasterRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RasterRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RasterRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RasterRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public RasterRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "raster");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public RasterRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public RasterRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public RasterRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public RasterRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public RasterRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public RasterRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で作ったもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public RasterRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** ページ番号（IFD の 1 から始まる番号）。書かなければ 1 */
        public Long getPage() {
            return Json.read(json.get("page"), Json::integer);
        }

        /** {@link #getPage()} を書く。null ならフィールドを除く */
        public RasterRequest withPage(Long value) {
            put("page", value);
            return this;
        }

        /** 出力の長辺の最大ピクセル数。元の長辺がこれを超えるときだけ縦横比を保って縮小する */
        public Long getMaxSide() {
            return Json.read(json.get("max_side"), Json::integer);
        }

        /** {@link #getMaxSide()} を書く。null ならフィールドを除く */
        public RasterRequest withMaxSide(Long value) {
            put("max_side", value);
            return this;
        }
    }

    /** 復号した PNG 画像のサイズ・元のページサイズ・総ページ数と、画像の blob の番号 */
    public static final class RasterResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RasterResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RasterResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RasterResult(json);
        }

        /** 空のオブジェクトから作る */
        public RasterResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 出力した PNG の幅（ピクセル） */
        public Long getWidth() {
            return Json.read(json.get("width"), Json::integer);
        }

        /** {@link #getWidth()} を書く。null ならフィールドを除く */
        public RasterResult withWidth(Long value) {
            put("width", value);
            return this;
        }

        /** 出力した PNG の高さ（ピクセル） */
        public Long getHeight() {
            return Json.read(json.get("height"), Json::integer);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public RasterResult withHeight(Long value) {
            put("height", value);
            return this;
        }

        /** 元のページの幅（ピクセル） */
        public Long getSourceWidth() {
            return Json.read(json.get("source_width"), Json::integer);
        }

        /** {@link #getSourceWidth()} を書く。null ならフィールドを除く */
        public RasterResult withSourceWidth(Long value) {
            put("source_width", value);
            return this;
        }

        /** 元のページの高さ（ピクセル） */
        public Long getSourceHeight() {
            return Json.read(json.get("source_height"), Json::integer);
        }

        /** {@link #getSourceHeight()} を書く。null ならフィールドを除く */
        public RasterResult withSourceHeight(Long value) {
            put("source_height", value);
            return this;
        }

        /** 復号したページ番号（1 から） */
        public Long getPage() {
            return Json.read(json.get("page"), Json::integer);
        }

        /** {@link #getPage()} を書く。null ならフィールドを除く */
        public RasterResult withPage(Long value) {
            put("page", value);
            return this;
        }

        /** 文書に含まれる総ページ（IFD）数 */
        public Long getPages() {
            return Json.read(json.get("pages"), Json::integer);
        }

        /** {@link #getPages()} を書く。null ならフィールドを除く */
        public RasterResult withPages(Long value) {
            put("pages", value);
            return this;
        }

        /** PNG 画像の blob の番号（種類は image）。zm_take で取り出す */
        public Long getBlob() {
            return Json.read(json.get("blob"), Json::integer);
        }

        /** {@link #getBlob()} を書く。null ならフィールドを除く */
        public RasterResult withBlob(Long value) {
            put("blob", value);
            return this;
        }
    }

    /** シーンの文字を置くフォント（決定 0188） */
    public static final class SceneFont extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SceneFont(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SceneFont of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SceneFont(json);
        }

        /** 空のオブジェクトから作る */
        public SceneFont() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 文字が指すフォントの名前（ファイルに書かれた元の名前）。書かなければ、名前の合わない文字に使う既定のフォント。同じ名前と、名前のないものは 1 つまで */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public SceneFont withName(String value) {
            put("name", value);
            return this;
        }

        /** TrueType・OpenType（CFF・CFF2 を含む）のファイルの入力の名前（zm_push で渡したもの） */
        public String getInput() {
            return Json.read(json.get("input"), Json::string);
        }

        /** {@link #getInput()} を書く。null ならフィールドを除く */
        public SceneFont withInput(String value) {
            put("input", value);
            return this;
        }

        /** フォントのコレクション（TTC）の中の番号。書かなければ 0 */
        public Long getIndex() {
            return Json.read(json.get("index"), Json::integer);
        }

        /** {@link #getIndex()} を書く。null ならフィールドを除く */
        public SceneFont withIndex(Long value) {
            put("index", value);
            return this;
        }
    }

    /**
     * 宣言された高さが当たるフォントの寸法。cap_height は大文字の高さ、em は em、frame はアセンダーとディセンダーを合わせた高さ、capital_a は A の字形の外形の上（A がなければ大文字の高さ。マイナーバージョン 59 から）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class HeightReference {
        private HeightReference() {}

        public static final String CAP_HEIGHT = "cap_height";

        public static final String EM = "em";

        public static final String FRAME = "frame";

        public static final String CAPITAL_A = "capital_a";
    }

    /** シーンの要約と、シーンの blob の番号 */
    public static final class SceneResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SceneResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SceneResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SceneResult(json);
        }

        /** 空のオブジェクトから作る */
        public SceneResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 起点の ID */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public SceneResult withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 起点のビューの番号。ビューでなければ持たない */
        public Long getView() {
            return Json.read(json.get("view"), Json::integer);
        }

        /** {@link #getView()} を書く。null ならフィールドを除く */
        public SceneResult withView(Long value) {
            put("view", value);
            return this;
        }

        /** 起点の座標の単位。用紙とビューからは millimeter */
        public String getUnit() {
            return Json.read(json.get("unit"), Json::string);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public SceneResult withUnit(String value) {
            put("unit", value);
            return this;
        }

        /** 使った弦の誤差（起点の長さ） */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public SceneResult withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 返した描くものの数 */
        public SceneCounts getCounts() {
            return Json.read(json.get("counts"), SceneCounts::of);
        }

        /** {@link #getCounts()} を書く。null ならフィールドを除く */
        public SceneResult withCounts(SceneCounts value) {
            put("counts", value);
            return this;
        }

        /** 返した塊の範囲。起点の座標。塊がなければ持たない */
        public Extent getExtent() {
            return Json.read(json.get("extent"), Extent::of);
        }

        /** {@link #getExtent()} を書く。null ならフィールドを除く */
        public SceneResult withExtent(Extent value) {
            put("extent", value);
            return this;
        }

        /** シーンの blob の番号（種類は scene）。zm_take で取り出す */
        public Long getBlob() {
            return Json.read(json.get("blob"), Json::integer);
        }

        /** {@link #getBlob()} を書く。null ならフィールドを除く */
        public SceneResult withBlob(Long value) {
            put("blob", value);
            return this;
        }
    }

    /** シーンの描くものの種類ごとの数 */
    public static final class SceneCounts extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SceneCounts(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SceneCounts of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SceneCounts(json);
        }

        /** 空のオブジェクトから作る */
        public SceneCounts() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 塊 */
        public Long getChunks() {
            return Json.read(json.get("chunks"), Json::integer);
        }

        /** {@link #getChunks()} を書く。null ならフィールドを除く */
        public SceneCounts withChunks(Long value) {
            put("chunks", value);
            return this;
        }

        /** 線（折れ線） */
        public Long getLines() {
            return Json.read(json.get("lines"), Json::integer);
        }

        /** {@link #getLines()} を書く。null ならフィールドを除く */
        public SceneCounts withLines(Long value) {
            put("lines", value);
            return this;
        }

        /** 線と面の頂点 */
        public Long getVertices() {
            return Json.read(json.get("vertices"), Json::integer);
        }

        /** {@link #getVertices()} を書く。null ならフィールドを除く */
        public SceneCounts withVertices(Long value) {
            put("vertices", value);
            return this;
        }

        /** 面 */
        public Long getFaces() {
            return Json.read(json.get("faces"), Json::integer);
        }

        /** {@link #getFaces()} を書く。null ならフィールドを除く */
        public SceneCounts withFaces(Long value) {
            put("faces", value);
            return this;
        }

        /** 文字 */
        public Long getTexts() {
            return Json.read(json.get("texts"), Json::integer);
        }

        /** {@link #getTexts()} を書く。null ならフィールドを除く */
        public SceneCounts withTexts(Long value) {
            put("texts", value);
            return this;
        }

        /** 点 */
        public Long getPoints() {
            return Json.read(json.get("points"), Json::integer);
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public SceneCounts withPoints(Long value) {
            put("points", value);
            return this;
        }

        /** 画像 */
        public Long getImages() {
            return Json.read(json.get("images"), Json::integer);
        }

        /** {@link #getImages()} を書く。null ならフィールドを除く */
        public SceneCounts withImages(Long value) {
            put("images", value);
            return this;
        }

        /** 置いた字形。fonts を書かなければ 0。マイナーバージョン 37 から */
        public Long getGlyphs() {
            return Json.read(json.get("glyphs"), Json::integer);
        }

        /** {@link #getGlyphs()} を書く。null ならフィールドを除く */
        public SceneCounts withGlyphs(Long value) {
            put("glyphs", value);
            return this;
        }
    }

    /** 開いた文書を図面モデル（L2）に変換し、起点から配置をたどって、プロファイルの規則と語彙で照合する（決定 0138・0173・0179）。マイナーバージョン 34 から */
    public static final class CheckRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CheckRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CheckRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CheckRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public CheckRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "check");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public CheckRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public CheckRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public CheckRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public CheckRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public CheckRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public CheckRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で作ったもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public CheckRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** プロファイルの入力の名前の列（zm_push で渡した profile.json）。extends で指す先も、すべて渡す */
        public List<String> getProfiles() {
            return Json.read(json.get("profiles"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getProfiles()} を書く。null ならフィールドを除く */
        public CheckRequest withProfiles(List<String> value) {
            put("profiles", value);
            return this;
        }

        /** 照合に使うプロファイル。profiles の中から選ぶ */
        public ProfileRef getProfile() {
            return Json.read(json.get("profile"), ProfileRef::of);
        }

        /** {@link #getProfile()} を書く。null ならフィールドを除く */
        public CheckRequest withProfile(ProfileRef value) {
            put("profile", value);
            return this;
        }

        /** たどる起点。実寸の空間・記号の定義の空間・用紙の ID。書かなければ、すべての用紙から、用紙がなければ実寸の空間からたどる */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public CheckRequest withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 起点の用紙のビューの番号。用紙のビューの並びの順で、0 から数える。書けば、そのビューを通した要素と、そのビューの縮尺だけを照合する。from が用紙のときだけ書ける */
        public Long getView() {
            return Json.read(json.get("view"), Json::integer);
        }

        /** {@link #getView()} を書く。null ならフィールドを除く */
        public CheckRequest withView(Long value) {
            put("view", value);
            return this;
        }

        /** 照合するファイルの名前（拡張子を含み、フォルダーを含まない）。file-name の規則で比べる。書かなければ、file-name の規則は照合できない（決定 0204）。マイナーバージョン 40 から */
        public String getFileName() {
            return Json.read(json.get("file_name"), Json::string);
        }

        /** {@link #getFileName()} を書く。null ならフィールドを除く */
        public CheckRequest withFileName(String value) {
            put("file_name", value);
            return this;
        }

        /** 返す最初の指摘の位置。前の応答の next_offset を渡す。書かなければ 0 */
        public Long getOffset() {
            return Json.read(json.get("offset"), Json::integer);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public CheckRequest withOffset(Long value) {
            put("offset", value);
            return this;
        }

        /** 返す指摘の数の上限。書かなければ 1000 */
        public Long getLimit() {
            return Json.read(json.get("limit"), Json::integer);
        }

        /** {@link #getLimit()} を書く。null ならフィールドを除く */
        public CheckRequest withLimit(Long value) {
            put("limit", value);
            return this;
        }

        /** 色の表の入力の名前（zm_push で渡したもの）、または組み込みの表 builtin:cad-v1。scene の palette と同じ形。ファイルが RGB を持たない色の RGB を引く */
        public String getPalette() {
            return Json.read(json.get("palette"), Json::string);
        }

        /** {@link #getPalette()} を書く。null ならフィールドを除く */
        public CheckRequest withPalette(String value) {
            put("palette", value);
            return this;
        }
    }

    /** プロファイルの識別（決定 0138） */
    public static final class ProfileRef extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ProfileRef(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ProfileRef of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ProfileRef(json);
        }

        /** 空のオブジェクトから作る */
        public ProfileRef() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 基準の系統（mlit-cad など） */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public ProfileRef withId(String value) {
            put("id", value);
            return this;
        }

        /** 基準の版（2025-12 など） */
        public String getEdition() {
            return Json.read(json.get("edition"), Json::string);
        }

        /** {@link #getEdition()} を書く。null ならフィールドを除く */
        public ProfileRef withEdition(String value) {
            put("edition", value);
            return this;
        }
    }

    /** 照合の結果。指摘は offset から limit 個まで */
    public static final class CheckResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CheckResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CheckResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CheckResult(json);
        }

        /** 空のオブジェクトから作る */
        public CheckResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 照合に使ったプロファイルの鎖。extends の基から順 */
        public List<ProfileIdentity> getChain() {
            return Json.read(json.get("chain"), v0 -> Json.list(v0, ProfileIdentity::of));
        }

        /** {@link #getChain()} を書く。null ならフィールドを除く */
        public CheckResult withChain(List<ProfileIdentity> value) {
            put("chain", value);
            return this;
        }

        /** 照合した規則ごとの数。プロファイルの順。使えない規則は持たず、profile.rule.unsupported の診断で返す */
        public List<CheckRule> getRules() {
            return Json.read(json.get("rules"), v0 -> Json.list(v0, CheckRule::of));
        }

        /** {@link #getRules()} を書く。null ならフィールドを除く */
        public CheckResult withRules(List<CheckRule> value) {
            put("rules", value);
            return this;
        }

        /** 指摘。規則の順に、規則ごとにたどった順 */
        public List<CheckFinding> getFindings() {
            return Json.read(json.get("findings"), v0 -> Json.list(v0, CheckFinding::of));
        }

        /** {@link #getFindings()} を書く。null ならフィールドを除く */
        public CheckResult withFindings(List<CheckFinding> value) {
            put("findings", value);
            return this;
        }

        /** 全体の指摘の数 */
        public Long getTotal() {
            return Json.read(json.get("total"), Json::integer);
        }

        /** {@link #getTotal()} を書く。null ならフィールドを除く */
        public CheckResult withTotal(Long value) {
            put("total", value);
            return this;
        }

        /** 続きの最初の指摘の位置。続きがなければ持たない */
        public Long getNextOffset() {
            return Json.read(json.get("next_offset"), Json::integer);
        }

        /** {@link #getNextOffset()} を書く。null ならフィールドを除く */
        public CheckResult withNextOffset(Long value) {
            put("next_offset", value);
            return this;
        }
    }

    /** 照合に使ったプロファイルの識別と、データの直し */
    public static final class ProfileIdentity extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ProfileIdentity(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ProfileIdentity of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ProfileIdentity(json);
        }

        /** 空のオブジェクトから作る */
        public ProfileIdentity() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 基準の系統 */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public ProfileIdentity withId(String value) {
            put("id", value);
            return this;
        }

        /** 基準の版 */
        public String getEdition() {
            return Json.read(json.get("edition"), Json::string);
        }

        /** {@link #getEdition()} を書く。null ならフィールドを除く */
        public ProfileIdentity withEdition(String value) {
            put("edition", value);
            return this;
        }

        /** このデータの直し。1 から */
        public Long getRevision() {
            return Json.read(json.get("revision"), Json::integer);
        }

        /** {@link #getRevision()} を書く。null ならフィールドを除く */
        public ProfileIdentity withRevision(Long value) {
            put("revision", value);
            return this;
        }
    }

    /** 規則ごとの数 */
    public static final class CheckRule extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CheckRule(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CheckRule of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CheckRule(json);
        }

        /** 空のオブジェクトから作る */
        public CheckRule() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 規則の id */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public CheckRule withId(String value) {
            put("id", value);
            return this;
        }

        /** 照合の種類（layer-name など） */
        public String getCheck() {
            return Json.read(json.get("check"), Json::string);
        }

        /** {@link #getCheck()} を書く。null ならフィールドを除く */
        public CheckRule withCheck(String value) {
            put("check", value);
            return this;
        }

        /** 指摘の数。照合できなかったものを除く */
        public Long getFindings() {
            return Json.read(json.get("findings"), Json::integer);
        }

        /** {@link #getFindings()} を書く。null ならフィールドを除く */
        public CheckRule withFindings(Long value) {
            put("findings", value);
            return this;
        }

        /** 照合できなかった数 */
        public Long getUnsupported() {
            return Json.read(json.get("unsupported"), Json::integer);
        }

        /** {@link #getUnsupported()} を書く。null ならフィールドを除く */
        public CheckRule withUnsupported(Long value) {
            put("unsupported", value);
            return this;
        }
    }

    /** 指摘。diagnostic は診断と同じ形で、describe で文にできる。severity は規則の level で、照合できない値（profile.&lt;種類&gt;.unsupported）は info。count は 1 */
    public static final class CheckFinding extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CheckFinding(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CheckFinding of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CheckFinding(json);
        }

        /** 空のオブジェクトから作る */
        public CheckFinding() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 規則の id */
        public String getRule() {
            return Json.read(json.get("rule"), Json::string);
        }

        /** {@link #getRule()} を書く。null ならフィールドを除く */
        public CheckFinding withRule(String value) {
            put("rule", value);
            return this;
        }

        /** code・重要度・場所（要素・実効のレイヤ・用紙の ID）・見つけた値 */
        public Diagnostic getDiagnostic() {
            return Json.read(json.get("diagnostic"), Diagnostic::of);
        }

        /** {@link #getDiagnostic()} を書く。null ならフィールドを除く */
        public CheckFinding withDiagnostic(Diagnostic value) {
            put("diagnostic", value);
            return this;
        }
    }

    /** zm_push で渡した IFC（IFC-SPF か ifcZIP）を、zm_push で渡した EXPRESS のスキーマに照らしてチェックする（決定 0207・0216）。インスタンスの実体の名前・抽象・属性の数・値の型・省略を見る。WHERE・UNIQUE・RULE の規則は評価せず、数を返す。zumen は EXPRESS を同梱しない。マイナーバージョン 42 から */
    public static final class ValidateRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ValidateRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ValidateRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ValidateRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public ValidateRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "validate");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public ValidateRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public ValidateRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public ValidateRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public ValidateRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public ValidateRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public ValidateRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** IFC の入力の名前（zm_push で渡した .ifc か .ifczip） */
        public String getInput() {
            return Json.read(json.get("input"), Json::string);
        }

        /** {@link #getInput()} を書く。null ならフィールドを除く */
        public ValidateRequest withInput(String value) {
            put("input", value);
            return this;
        }

        /** EXPRESS の入力の名前（zm_push で渡した .exp） */
        public String getExpress() {
            return Json.read(json.get("express"), Json::string);
        }

        /** {@link #getExpress()} を書く。null ならフィールドを除く */
        public ValidateRequest withExpress(String value) {
            put("express", value);
            return this;
        }

        /** 返す最初の指摘の位置。前の応答の next_offset を渡す。書かなければ 0 */
        public Long getOffset() {
            return Json.read(json.get("offset"), Json::integer);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public ValidateRequest withOffset(Long value) {
            put("offset", value);
            return this;
        }

        /** 返す指摘の数の上限。書かなければ 1000 */
        public Long getLimit() {
            return Json.read(json.get("limit"), Json::integer);
        }

        /** {@link #getLimit()} を書く。null ならフィールドを除く */
        public ValidateRequest withLimit(Long value) {
            put("limit", value);
            return this;
        }
    }

    /** スキーマに照らしたチェックの結果。指摘は offset から limit 個まで。スキーマの名前の違いと評価しない規則は、診断で返す */
    public static final class ValidateResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ValidateResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ValidateResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ValidateResult(json);
        }

        /** 空のオブジェクトから作る */
        public ValidateResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** EXPRESS のスキーマの名前（大文字） */
        public String getSchema() {
            return Json.read(json.get("schema"), Json::string);
        }

        /** {@link #getSchema()} を書く。null ならフィールドを除く */
        public ValidateResult withSchema(String value) {
            put("schema", value);
            return this;
        }

        /** IFC の FILE_SCHEMA の名前 */
        public String getFileSchema() {
            return Json.read(json.get("file_schema"), Json::string);
        }

        /** {@link #getFileSchema()} を書く。null ならフィールドを除く */
        public ValidateResult withFileSchema(String value) {
            put("file_schema", value);
            return this;
        }

        /** EXPRESS のバイト列のハッシュ（v2: と 32 桁の 16 進）。どの EXPRESS でチェックしたかを残す */
        public String getExpressHash() {
            return Json.read(json.get("express_hash"), Json::string);
        }

        /** {@link #getExpressHash()} を書く。null ならフィールドを除く */
        public ValidateResult withExpressHash(String value) {
            put("express_hash", value);
            return this;
        }

        /** 評価しなかった規則（WHERE・UNIQUE・RULE）の数。確認できなかった項目 */
        public Long getRulesNotEvaluated() {
            return Json.read(json.get("rules_not_evaluated"), Json::integer);
        }

        /** {@link #getRulesNotEvaluated()} を書く。null ならフィールドを除く */
        public ValidateResult withRulesNotEvaluated(Long value) {
            put("rules_not_evaluated", value);
            return this;
        }

        /** 指摘。インスタンスの番号の順に、属性の順。診断と同じ形で、describe で文にできる。count は 1 */
        public List<Diagnostic> getFindings() {
            return Json.read(json.get("findings"), v0 -> Json.list(v0, Diagnostic::of));
        }

        /** {@link #getFindings()} を書く。null ならフィールドを除く */
        public ValidateResult withFindings(List<Diagnostic> value) {
            put("findings", value);
            return this;
        }

        /** 全体の指摘の数 */
        public Long getTotal() {
            return Json.read(json.get("total"), Json::integer);
        }

        /** {@link #getTotal()} を書く。null ならフィールドを除く */
        public ValidateResult withTotal(Long value) {
            put("total", value);
            return this;
        }

        /** 続きの最初の指摘の位置。続きがなければ持たない */
        public Long getNextOffset() {
            return Json.read(json.get("next_offset"), Json::integer);
        }

        /** {@link #getNextOffset()} を書く。null ならフィールドを除く */
        public ValidateResult withNextOffset(Long value) {
            put("next_offset", value);
            return this;
        }
    }

    /** レビューの文書（決定 0214・0218）の 1 つの対象を、開いた図面の文書のバージョンへ移す。要素の参照を図面の要素の ID で引き、参照ごとに unchanged・changed・removed を返す。場所と図形に元のバージョンのハッシュと状態を書き、対象のハッシュを文書のハッシュにする。2D の点は動かさない。移した文書は blobs の file で返す。マイナーバージョン 43 から */
    public static final class ReviewCarryRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ReviewCarryRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ReviewCarryRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ReviewCarryRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public ReviewCarryRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "review_carry");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public ReviewCarryRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public ReviewCarryRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public ReviewCarryRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public ReviewCarryRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public ReviewCarryRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public ReviewCarryRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 新しいバージョンの文書の名前。open で作ったもの。マイナーバージョン 44 から、IFC の建物モデルの文書も渡せ、要素の参照を建物モデルの要素の ID とハッシュで引く */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public ReviewCarryRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** レビューの文書の入力の名前（zm_push で渡した JSON） */
        public String getReview() {
            return Json.read(json.get("review"), Json::string);
        }

        /** {@link #getReview()} を書く。null ならフィールドを除く */
        public ReviewCarryRequest withReview(String value) {
            put("review", value);
            return this;
        }

        /** 移す対象の ID。レビューの文書の targets の id */
        public String getTarget() {
            return Json.read(json.get("target"), Json::string);
        }

        /** {@link #getTarget()} を書く。null ならフィールドを除く */
        public ReviewCarryRequest withTarget(String value) {
            put("target", value);
            return this;
        }

        /** 返す最初の参照の位置。前の応答の next_offset を渡す。書かなければ 0 */
        public Long getOffset() {
            return Json.read(json.get("offset"), Json::integer);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public ReviewCarryRequest withOffset(Long value) {
            put("offset", value);
            return this;
        }

        /** 返す参照の数の上限。書かなければ 1000 */
        public Long getLimit() {
            return Json.read(json.get("limit"), Json::integer);
        }

        /** {@link #getLimit()} を書く。null ならフィールドを除く */
        public ReviewCarryRequest withLimit(Long value) {
            put("limit", value);
            return this;
        }
    }

    /** 移した結果。参照は offset から limit 個まで。移した文書は blobs の file で返す */
    public static final class ReviewCarryResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ReviewCarryResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ReviewCarryResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ReviewCarryResult(json);
        }

        /** 空のオブジェクトから作る */
        public ReviewCarryResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 移す前の対象のハッシュ */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public ReviewCarryResult withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 移した後の対象のハッシュ。文書のハッシュ */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public ReviewCarryResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 要素の参照ごとの状態。指摘の順に、場所の順、参照の順 */
        public List<CarriedReference> getReferences() {
            return Json.read(json.get("references"), v0 -> Json.list(v0, CarriedReference::of));
        }

        /** {@link #getReferences()} を書く。null ならフィールドを除く */
        public ReviewCarryResult withReferences(List<CarriedReference> value) {
            put("references", value);
            return this;
        }

        /** 全体の参照の数 */
        public Long getTotal() {
            return Json.read(json.get("total"), Json::integer);
        }

        /** {@link #getTotal()} を書く。null ならフィールドを除く */
        public ReviewCarryResult withTotal(Long value) {
            put("total", value);
            return this;
        }

        /** 続きの最初の参照の位置。続きがなければ持たない */
        public Long getNextOffset() {
            return Json.read(json.get("next_offset"), Json::integer);
        }

        /** {@link #getNextOffset()} を書く。null ならフィールドを除く */
        public ReviewCarryResult withNextOffset(Long value) {
            put("next_offset", value);
            return this;
        }
    }

    /** 移した要素の参照 */
    public static final class CarriedReference extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CarriedReference(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CarriedReference of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CarriedReference(json);
        }

        /** 空のオブジェクトから作る */
        public CarriedReference() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 指摘の ID */
        public String getTopic() {
            return Json.read(json.get("topic"), Json::string);
        }

        /** {@link #getTopic()} を書く。null ならフィールドを除く */
        public CarriedReference withTopic(String value) {
            put("topic", value);
            return this;
        }

        /** 場所の ID */
        public String getLocation() {
            return Json.read(json.get("location"), Json::string);
        }

        /** {@link #getLocation()} を書く。null ならフィールドを除く */
        public CarriedReference withLocation(String value) {
            put("location", value);
            return this;
        }

        /** 要素の ID */
        public String getElement() {
            return Json.read(json.get("element"), Json::string);
        }

        /** {@link #getElement()} を書く。null ならフィールドを除く */
        public CarriedReference withElement(String value) {
            put("element", value);
            return this;
        }

        /** 状態 */
        public String getState() {
            return Json.read(json.get("state"), Json::string);
        }

        /** {@link #getState()} を書く。null ならフィールドを除く */
        public CarriedReference withState(String value) {
            put("state", value);
            return this;
        }
    }

    /**
     * 移したときの状態（決定 0214）。unchanged は要素のハッシュが同じ、changed は違うか元のハッシュがない、removed は新しいバージョンに要素がない
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class CarriedState {
        private CarriedState() {}

        public static final String UNCHANGED = "unchanged";

        public static final String CHANGED = "changed";

        public static final String REMOVED = "removed";
    }

    /** 開いた文書を check と同じに照合し、選んだ指摘だけを開いた指摘としてレビューの文書（決定 0214・0218）に足す。指摘の ID は対象のハッシュ・規則・診断から決め、取り込み済みの指摘は足さない。足した文書は blobs の file で返す。マイナーバージョン 43 から */
    public static final class ReviewAdoptRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ReviewAdoptRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ReviewAdoptRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ReviewAdoptRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public ReviewAdoptRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "review_adopt");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 照合する文書の名前。open で作ったもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** プロファイルの入力の名前の列（zm_push で渡した profile.json）。extends で指す先も、すべて渡す */
        public List<String> getProfiles() {
            return Json.read(json.get("profiles"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getProfiles()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withProfiles(List<String> value) {
            put("profiles", value);
            return this;
        }

        /** 照合に使うプロファイル。profiles の中から選ぶ */
        public ProfileRef getProfile() {
            return Json.read(json.get("profile"), ProfileRef::of);
        }

        /** {@link #getProfile()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withProfile(ProfileRef value) {
            put("profile", value);
            return this;
        }

        /** たどる起点。実寸の空間・記号の定義の空間・用紙の ID。書かなければ、すべての用紙から、用紙がなければ実寸の空間からたどる */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 起点の用紙のビューの番号。用紙のビューの並びの順で、0 から数える。書けば、そのビューを通した要素と、そのビューの縮尺だけを照合する。from が用紙のときだけ書ける */
        public Long getView() {
            return Json.read(json.get("view"), Json::integer);
        }

        /** {@link #getView()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withView(Long value) {
            put("view", value);
            return this;
        }

        /** 照合するファイルの名前（拡張子を含み、フォルダーを含まない）。file-name の規則で比べる。書かなければ、file-name の規則は照合できない（決定 0204）。マイナーバージョン 40 から */
        public String getFileName() {
            return Json.read(json.get("file_name"), Json::string);
        }

        /** {@link #getFileName()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withFileName(String value) {
            put("file_name", value);
            return this;
        }

        /** 色の表の入力の名前（zm_push で渡したもの）、または組み込みの表 builtin:cad-v1。scene の palette と同じ形。ファイルが RGB を持たない色の RGB を引く */
        public String getPalette() {
            return Json.read(json.get("palette"), Json::string);
        }

        /** {@link #getPalette()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withPalette(String value) {
            put("palette", value);
            return this;
        }

        /** 足す先のレビューの文書の入力の名前（zm_push で渡した JSON）。書かなければ空の文書に足す */
        public String getReview() {
            return Json.read(json.get("review"), Json::string);
        }

        /** {@link #getReview()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withReview(String value) {
            put("review", value);
            return this;
        }

        /** 指摘が指す対象の ID。文書になければ、文書の形式とハッシュで足す */
        public String getTarget() {
            return Json.read(json.get("target"), Json::string);
        }

        /** {@link #getTarget()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withTarget(String value) {
            put("target", value);
            return this;
        }

        /** 取り込む指摘の番号の列。check の指摘の並びの順で、0 から数える */
        public List<Long> getFindings() {
            return Json.read(json.get("findings"), v0 -> Json.list(v0, Json::integer));
        }

        /** {@link #getFindings()} を書く。null ならフィールドを除く */
        public ReviewAdoptRequest withFindings(List<Long> value) {
            put("findings", value);
            return this;
        }
    }

    /** 取り込んだ結果。足した文書は blobs の file で返す */
    public static final class ReviewAdoptResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ReviewAdoptResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ReviewAdoptResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ReviewAdoptResult(json);
        }

        /** 空のオブジェクトから作る */
        public ReviewAdoptResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 足した指摘の ID。取り込み済みで足さなかった指摘は持たない */
        public List<String> getAdded() {
            return Json.read(json.get("added"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getAdded()} を書く。null ならフィールドを除く */
        public ReviewAdoptResult withAdded(List<String> value) {
            put("added", value);
            return this;
        }

        /** 足した後の文書の指摘の数 */
        public Long getTopics() {
            return Json.read(json.get("topics"), Json::integer);
        }

        /** {@link #getTopics()} を書く。null ならフィールドを除く */
        public ReviewAdoptResult withTopics(Long value) {
            put("topics", value);
            return this;
        }
    }

    /** レビューの文書（決定 0214・0295）の 1 つの対象の図形と指摘の場所を、開いた図面の起点で、図面とは別の 2D のシーンにして blob で返す。対象の形式とハッシュは開いた文書から作り、文書の対象と合わなければ描かない。シーンの配置は scene と同じ schema/scene.toml。色・線幅・寸法は style で明示し、文書の値から推測しない。レビューの文書と図面は変えない。マイナーバージョン 95 から */
    public static final class ReviewSceneRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ReviewSceneRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ReviewSceneRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ReviewSceneRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public ReviewSceneRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "review_scene");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 対象の図面の文書の名前。open で作ったもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** レビューの文書の入力の名前（zm_push で渡した JSON） */
        public String getReview() {
            return Json.read(json.get("review"), Json::string);
        }

        /** {@link #getReview()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withReview(String value) {
            put("review", value);
            return this;
        }

        /** 描く対象の ID。レビューの文書の targets の id */
        public String getTarget() {
            return Json.read(json.get("target"), Json::string);
        }

        /** {@link #getTarget()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withTarget(String value) {
            put("target", value);
            return this;
        }

        /** 起点。実寸の空間・記号の定義の空間・用紙の ID（scene と同じ）。文書の図形・場所の view がこの起点を指すものだけを描く */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 起点の用紙のビューの番号。0 から数える。from が用紙のときだけ書ける。書けば、文書の view が用紙の ID に /view/&lt;番号&gt; を足した値の項目だけを描く */
        public Long getView() {
            return Json.read(json.get("view"), Json::integer);
        }

        /** {@link #getView()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withView(Long value) {
            put("view", value);
            return this;
        }

        /** [x の最小, y の最小, x の最大, y の最大]。起点の座標の長方形。範囲の重なる塊だけを返す */
        public List<Double> getRegion() {
            return Json.read(json.get("region"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getRegion()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withRegion(List<Double> value) {
            put("region", value);
            return this;
        }

        /** 弦の誤差（起点の長さ）。0 より大きい有限値。既定値を補わない */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 文字を置くフォント（scene と同じ）。style の font の名前で引く。書かなければ字形を置かず、注記の枠を文字高と字数から概算して診断する */
        public List<SceneFont> getFonts() {
            return Json.read(json.get("fonts"), v0 -> Json.list(v0, SceneFont::of));
        }

        /** {@link #getFonts()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withFonts(List<SceneFont> value) {
            put("fonts", value);
            return this;
        }

        /** 選んだ項目に共通で当てる色と寸法 */
        public ReviewSceneStyle getStyle() {
            return Json.read(json.get("style"), ReviewSceneStyle::of);
        }

        /** {@link #getStyle()} を書く。null ならフィールドを除く */
        public ReviewSceneRequest withStyle(ReviewSceneStyle value) {
            put("style", value);
            return this;
        }
    }

    /** レビューの図形の色と寸法。幾何の寸法は起点の単位、線幅だけは用紙の mm。文書には保存しない */
    public static final class ReviewSceneStyle extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ReviewSceneStyle(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ReviewSceneStyle of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ReviewSceneStyle(json);
        }

        /** 空のオブジェクトから作る */
        public ReviewSceneStyle() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 線・面・文字の色。#rrggbb */
        public String getColor() {
            return Json.read(json.get("color"), Json::string);
        }

        /** {@link #getColor()} を書く。null ならフィールドを除く */
        public ReviewSceneStyle withColor(String value) {
            put("color", value);
            return this;
        }

        /** 用紙の mm の線幅。0 以上の有限値。0 はもっとも細い線 */
        public Double getLineWeight() {
            return Json.read(json.get("line_weight"), Json::number);
        }

        /** {@link #getLineWeight()} を書く。null ならフィールドを除く */
        public ReviewSceneStyle withLineWeight(Double value) {
            put("line_weight", value);
            return this;
        }

        /** 起点の単位での文字の高さ。正の有限値 */
        public Double getTextHeight() {
            return Json.read(json.get("text_height"), Json::number);
        }

        /** {@link #getTextHeight()} を書く。null ならフィールドを除く */
        public ReviewSceneStyle withTextHeight(Double value) {
            put("text_height", value);
            return this;
        }

        /** 起点の単位での注記の枠の余白。0 以上の有限値 */
        public Double getTextPadding() {
            return Json.read(json.get("text_padding"), Json::number);
        }

        /** {@link #getTextPadding()} を書く。null ならフィールドを除く */
        public ReviewSceneStyle withTextPadding(Double value) {
            put("text_padding", value);
            return this;
        }

        /** 起点の単位での矢じりの長さ。正の有限値 */
        public Double getArrowLength() {
            return Json.read(json.get("arrow_length"), Json::number);
        }

        /** {@link #getArrowLength()} を書く。null ならフィールドを除く */
        public ReviewSceneStyle withArrowLength(Double value) {
            put("arrow_length", value);
            return this;
        }

        /** 赤線の矢じりを置く端 */
        public String getArrows() {
            return Json.read(json.get("arrows"), Json::string);
        }

        /** {@link #getArrows()} を書く。null ならフィールドを除く */
        public ReviewSceneStyle withArrows(String value) {
            put("arrows", value);
            return this;
        }

        /** 雲の円弧の弦の長さの上限。起点の単位の正の有限値 */
        public Double getCloudPitch() {
            return Json.read(json.get("cloud_pitch"), Json::number);
        }

        /** {@link #getCloudPitch()} を書く。null ならフィールドを除く */
        public ReviewSceneStyle withCloudPitch(Double value) {
            put("cloud_pitch", value);
            return this;
        }

        /** 写真と指摘の位置の記号の直径。起点の単位の正の有限値 */
        public Double getMarkerSize() {
            return Json.read(json.get("marker_size"), Json::number);
        }

        /** {@link #getMarkerSize()} を書く。null ならフィールドを除く */
        public ReviewSceneStyle withMarkerSize(Double value) {
            put("marker_size", value);
            return this;
        }

        /** fonts から引くフォントの名前。書かなければ名前のないフォント */
        public String getFont() {
            return Json.read(json.get("font"), Json::string);
        }

        /** {@link #getFont()} を書く。null ならフィールドを除く */
        public ReviewSceneStyle withFont(String value) {
            put("font", value);
            return this;
        }
    }

    /**
     * 赤線の矢じりを置く端。none は置かない、start は最初の端点、end は最後の端点、both は両端
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class ReviewArrows {
        private ReviewArrows() {}

        public static final String NONE = "none";

        public static final String START = "start";

        public static final String END = "end";

        public static final String BOTH = "both";
    }

    /** レビューのシーンの要約と、シーンの blob の番号、シーンの ID から元の図形・場所への対応 */
    public static final class ReviewSceneResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ReviewSceneResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ReviewSceneResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ReviewSceneResult(json);
        }

        /** 空のオブジェクトから作る */
        public ReviewSceneResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 起点の ID */
        public String getFrom() {
            return Json.read(json.get("from"), Json::string);
        }

        /** {@link #getFrom()} を書く。null ならフィールドを除く */
        public ReviewSceneResult withFrom(String value) {
            put("from", value);
            return this;
        }

        /** 起点のビューの番号。ビューでなければ持たない */
        public Long getView() {
            return Json.read(json.get("view"), Json::integer);
        }

        /** {@link #getView()} を書く。null ならフィールドを除く */
        public ReviewSceneResult withView(Long value) {
            put("view", value);
            return this;
        }

        /** 起点の座標の単位。用紙とビューからは millimeter。単位の不明な空間は unknown のまま */
        public String getUnit() {
            return Json.read(json.get("unit"), Json::string);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public ReviewSceneResult withUnit(String value) {
            put("unit", value);
            return this;
        }

        /** 使った弦の誤差（起点の長さ） */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public ReviewSceneResult withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 返した描くものの数 */
        public SceneCounts getCounts() {
            return Json.read(json.get("counts"), SceneCounts::of);
        }

        /** {@link #getCounts()} を書く。null ならフィールドを除く */
        public ReviewSceneResult withCounts(SceneCounts value) {
            put("counts", value);
            return this;
        }

        /** 返した塊の範囲。起点の座標。塊がなければ持たない */
        public Extent getExtent() {
            return Json.read(json.get("extent"), Extent::of);
        }

        /** {@link #getExtent()} を書く。null ならフィールドを除く */
        public ReviewSceneResult withExtent(Extent value) {
            put("extent", value);
            return this;
        }

        /** 描いた図形・場所ごとの対応。描く順（文書の markups の順、続いて topics と各指摘の locations の順） */
        public List<ReviewSceneSource> getSources() {
            return Json.read(json.get("sources"), v0 -> Json.list(v0, ReviewSceneSource::of));
        }

        /** {@link #getSources()} を書く。null ならフィールドを除く */
        public ReviewSceneResult withSources(List<ReviewSceneSource> value) {
            put("sources", value);
            return this;
        }

        /** シーンの blob の番号（種類は scene）。zm_take で取り出す */
        public Long getBlob() {
            return Json.read(json.get("blob"), Json::integer);
        }

        /** {@link #getBlob()} を書く。null ならフィールドを除く */
        public ReviewSceneResult withBlob(Long value) {
            put("blob", value);
            return this;
        }
    }

    /** シーンの ID（シーンの entity_ids）から、元のレビューの文書の図形か指摘の場所へ戻す対応 */
    public static final class ReviewSceneSource extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ReviewSceneSource(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ReviewSceneSource of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ReviewSceneSource(json);
        }

        /** 空のオブジェクトから作る */
        public ReviewSceneSource() {
            super(new LinkedHashMap<String, Object>());
        }

        /** シーンの ID。review/markup/&lt;hex&gt; か review/location/&lt;hex&gt;/&lt;hex&gt; */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public ReviewSceneSource withId(String value) {
            put("id", value);
            return this;
        }

        /** 元の項目の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public ReviewSceneSource withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 元の図形の ID。kind が markup のときだけ持つ */
        public String getMarkup() {
            return Json.read(json.get("markup"), Json::string);
        }

        /** {@link #getMarkup()} を書く。null ならフィールドを除く */
        public ReviewSceneSource withMarkup(String value) {
            put("markup", value);
            return this;
        }

        /** 元の指摘の ID。kind が location のときだけ持つ */
        public String getTopic() {
            return Json.read(json.get("topic"), Json::string);
        }

        /** {@link #getTopic()} を書く。null ならフィールドを除く */
        public ReviewSceneSource withTopic(String value) {
            put("topic", value);
            return this;
        }

        /** 元の場所の ID。kind が location のときだけ持つ */
        public String getLocation() {
            return Json.read(json.get("location"), Json::string);
        }

        /** {@link #getLocation()} を書く。null ならフィールドを除く */
        public ReviewSceneSource withLocation(String value) {
            put("location", value);
            return this;
        }
    }

    /**
     * シーンの ID の元の項目の種類。markup はレビューの文書の図形、location は指摘の中の場所
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class ReviewSceneSourceKind {
        private ReviewSceneSourceKind() {}

        public static final String MARKUP = "markup";

        public static final String LOCATION = "location";
    }

    /** 開いた IFC から階の平面図、または指定した鉛直面の断面図・立面図を作る。平面は storey と height、鉛直面は vertical を指定する */
    public static final class BuildingDrawingRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingDrawingRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingDrawingRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingDrawingRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingDrawingRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "building_drawing");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 開いた IFC の文書名 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 作る図面の文書名 */
        public String getTo() {
            return Json.read(json.get("to"), Json::string);
        }

        /** {@link #getTo()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withTo(String value) {
            put("to", value);
            return this;
        }

        /** プロジェクト座標系の鉛直面。マイナーバージョン 117 から */
        public BuildingVerticalView getVertical() {
            return Json.read(json.get("vertical"), BuildingVerticalView::of);
        }

        /** {@link #getVertical()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withVertical(BuildingVerticalView value) {
            put("vertical", value);
            return this;
        }

        /** 切る高さの基準となる階の要素 ID */
        public String getStorey() {
            return Json.read(json.get("storey"), Json::string);
        }

        /** {@link #getStorey()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withStorey(String value) {
            put("storey", value);
            return this;
        }

        /** 切る高さ・見る深さ・許容差・弦の誤差の長さの単位。unknown は使えない */
        public String getUnit() {
            return Json.read(json.get("unit"), Json::string);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withUnit(String value) {
            put("unit", value);
            return this;
        }

        /** 階から切る面までの高さ */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 切る面から向こうに見る深さ。正の値 */
        public Double getDepth() {
            return Json.read(json.get("depth"), Json::number);
        }

        /** {@link #getDepth()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withDepth(Double value) {
            put("depth", value);
            return this;
        }

        /** 用紙の縮尺の分母。正の値 */
        public Double getScale() {
            return Json.read(json.get("scale"), Json::number);
        }

        /** {@link #getScale()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withScale(Double value) {
            put("scale", value);
            return this;
        }

        /** 同じ点とみなす格子の幅。正の値 */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 曲線の近似に使う弦の誤差。正の値 */
        public Double getChord() {
            return Json.read(json.get("chord"), Json::number);
        }

        /** {@link #getChord()} を書く。null ならフィールドを除く */
        public BuildingDrawingRequest withChord(Double value) {
            put("chord", value);
            return this;
        }
    }

    /** プロジェクト座標系の 2 点を結ぶ鉛直面。図面の縦は上向き、原点は始点。長さは要求の unit */
    public static final class BuildingVerticalView extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingVerticalView(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingVerticalView of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingVerticalView(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingVerticalView() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 図面の原点 [x,y,z] */
        public List<Double> getStart() {
            return Json.read(json.get("start"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public BuildingVerticalView withStart(List<Double> value) {
            put("start", value);
            return this;
        }

        /** 横軸の方向を決める終点 [x,y,z]。始点と同じ z で、xy は異なる */
        public List<Double> getEnd() {
            return Json.read(json.get("end"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public BuildingVerticalView withEnd(List<Double> value) {
            put("end", value);
            return this;
        }

        /** 始点から終点へ向かって見る側 */
        public String getSide() {
            return Json.read(json.get("side"), Json::string);
        }

        /** {@link #getSide()} を書く。null ならフィールドを除く */
        public BuildingVerticalView withSide(String value) {
            put("side", value);
            return this;
        }

        /** 断面図か立面図 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingVerticalView withKind(String value) {
            put("kind", value);
            return this;
        }
    }

    /**
     * 始点から終点に向かって左側・右側のどちらから見るか
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class BuildingViewSide {
        private BuildingViewSide() {}

        public static final String LEFT = "left";

        public static final String RIGHT = "right";
    }

    /**
     * section は切断線と見え掛かり、elevation は見え掛かりを出す
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class BuildingVerticalKind {
        private BuildingVerticalKind() {}

        public static final String SECTION = "section";

        public static final String ELEVATION = "elevation";
    }

    /** 実寸の線と用紙のビューを持つ図面。線の拡張 zumen.building.drawing に派生 ID・役割・元の要素と形の出所を持つ */
    public static final class BuildingDrawingResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingDrawingResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingDrawingResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingDrawingResult(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingDrawingResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 作った図面の文書名 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public BuildingDrawingResult withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 図面モデルのバイナリの blob 番号。種類は drawing */
        public Long getBlob() {
            return Json.read(json.get("blob"), Json::integer);
        }

        /** {@link #getBlob()} を書く。null ならフィールドを除く */
        public BuildingDrawingResult withBlob(Long value) {
            put("blob", value);
            return this;
        }

        /** 図面に書いた線の数 */
        public Long getLines() {
            return Json.read(json.get("lines"), Json::integer);
        }

        /** {@link #getLines()} を書く。null ならフィールドを除く */
        public BuildingDrawingResult withLines(Long value) {
            put("lines", value);
            return this;
        }

        /** 切り出しで形状の欠落がなかったか */
        public Boolean getComplete() {
            return Json.read(json.get("complete"), Json::bool);
        }

        /** {@link #getComplete()} を書く。null ならフィールドを除く */
        public BuildingDrawingResult withComplete(Boolean value) {
            put("complete", value);
            return this;
        }

        /** 形状の評価が完全でなかった要素の数 */
        public Long getEvaluationFailures() {
            return Json.read(json.get("evaluation_failures"), Json::integer);
        }

        /** {@link #getEvaluationFailures()} を書く。null ならフィールドを除く */
        public BuildingDrawingResult withEvaluationFailures(Long value) {
            put("evaluation_failures", value);
            return this;
        }

        /** 投影や切り口の計算に失敗した部品の数 */
        public Long getProjectionFailures() {
            return Json.read(json.get("projection_failures"), Json::integer);
        }

        /** {@link #getProjectionFailures()} を書く。null ならフィールドを除く */
        public BuildingDrawingResult withProjectionFailures(Long value) {
            put("projection_failures", value);
            return this;
        }

        /** 格子で点などへ縮んだ辺や輪郭の数 */
        public Long getCollapsed() {
            return Json.read(json.get("collapsed"), Json::integer);
        }

        /** {@link #getCollapsed()} を書く。null ならフィールドを除く */
        public BuildingDrawingResult withCollapsed(Long value) {
            put("collapsed", value);
            return this;
        }
    }

    /** 開いた IFC の建物モデル（決定 0207・0219）の要約を返す。マイナーバージョン 44 から */
    public static final class BuildingRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "building");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public BuildingRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public BuildingRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public BuildingRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public BuildingRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public BuildingRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public BuildingRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で IFC を開いたもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public BuildingRequest withDoc(String value) {
            put("doc", value);
            return this;
        }
    }

    /** 建物モデルの要約 */
    public static final class BuildingResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingResult(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** IFC のスキーマの名前（FILE_SCHEMA の最初） */
        public String getSchema() {
            return Json.read(json.get("schema"), Json::string);
        }

        /** {@link #getSchema()} を書く。null ならフィールドを除く */
        public BuildingResult withSchema(String value) {
            put("schema", value);
            return this;
        }

        /** 入力のバイト列のハッシュ。review_carry の対象のバージョンに使う */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public BuildingResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** プロジェクトの要素の ID。なければ持たない */
        public String getProject() {
            return Json.read(json.get("project"), Json::string);
        }

        /** {@link #getProject()} を書く。null ならフィールドを除く */
        public BuildingResult withProject(String value) {
            put("project", value);
            return this;
        }

        /** プロジェクトの名前。なければ持たない */
        public String getProjectName() {
            return Json.read(json.get("project_name"), Json::string);
        }

        /** {@link #getProjectName()} を書く。null ならフィールドを除く */
        public BuildingResult withProjectName(String value) {
            put("project_name", value);
            return this;
        }

        /** プロジェクトの単位 */
        public List<BuildingUnit> getUnits() {
            return Json.read(json.get("units"), v0 -> Json.list(v0, BuildingUnit::of));
        }

        /** {@link #getUnits()} を書く。null ならフィールドを除く */
        public BuildingResult withUnits(List<BuildingUnit> value) {
            put("units", value);
            return this;
        }

        /** 要素の数 */
        public Long getElements() {
            return Json.read(json.get("elements"), Json::integer);
        }

        /** {@link #getElements()} を書く。null ならフィールドを除く */
        public BuildingResult withElements(Long value) {
            put("elements", value);
            return this;
        }

        /** クラスごとの要素の数。クラスの名前の順 */
        public List<ClassCount> getClasses() {
            return Json.read(json.get("classes"), v0 -> Json.list(v0, ClassCount::of));
        }

        /** {@link #getClasses()} を書く。null ならフィールドを除く */
        public BuildingResult withClasses(List<ClassCount> value) {
            put("classes", value);
            return this;
        }
    }

    /** 単位 */
    public static final class BuildingUnit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingUnit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingUnit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingUnit(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingUnit() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 単位の種類（LENGTHUNIT・AREAUNIT など） */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingUnit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** SI の接頭辞（MILLI など） */
        public String getPrefix() {
            return Json.read(json.get("prefix"), Json::string);
        }

        /** {@link #getPrefix()} を書く。null ならフィールドを除く */
        public BuildingUnit withPrefix(String value) {
            put("prefix", value);
            return this;
        }

        /** 単位の名前（METRE、換算する単位なら inch など） */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingUnit withName(String value) {
            put("name", value);
            return this;
        }

        /** 換算する単位の、SI の単位での大きさ。SI の単位は持たない */
        public Double getScale() {
            return Json.read(json.get("scale"), Json::number);
        }

        /** {@link #getScale()} を書く。null ならフィールドを除く */
        public BuildingUnit withScale(Double value) {
            put("scale", value);
            return this;
        }
    }

    /** クラスの要素の数 */
    public static final class ClassCount extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ClassCount(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ClassCount of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ClassCount(json);
        }

        /** 空のオブジェクトから作る */
        public ClassCount() {
            super(new LinkedHashMap<String, Object>());
        }

        /** IFC のクラスの名前（IfcWall など） */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public ClassCount withName(String value) {
            put("name", value);
            return this;
        }

        /** 要素の数 */
        public Long getCount() {
            return Json.read(json.get("count"), Json::integer);
        }

        /** {@link #getCount()} を書く。null ならフィールドを除く */
        public ClassCount withCount(Long value) {
            put("count", value);
            return this;
        }
    }

    /** 開いた IFC の建物モデルの要素を、書いた順に返す。コンポーネントは components で選ぶ（決定 0207・0219）。マイナーバージョン 44 から */
    public static final class BuildingElementsRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingElementsRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingElementsRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingElementsRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingElementsRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "building_elements");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public BuildingElementsRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public BuildingElementsRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public BuildingElementsRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public BuildingElementsRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public BuildingElementsRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public BuildingElementsRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で IFC を開いたもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public BuildingElementsRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 返す要素の ID。書けば、その要素だけを、書いた順に返す。ない ID は返さない */
        public List<String> getIds() {
            return Json.read(json.get("ids"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getIds()} を書く。null ならフィールドを除く */
        public BuildingElementsRequest withIds(List<String> value) {
            put("ids", value);
            return this;
        }

        /** IFC のクラスの名前。書けば、そのクラスの要素だけを返す。大文字と小文字を区別しない */
        public String getClassValue() {
            return Json.read(json.get("class"), Json::string);
        }

        /** {@link #getClassValue()} を書く。null ならフィールドを除く */
        public BuildingElementsRequest withClassValue(String value) {
            put("class", value);
            return this;
        }

        /** 返すコンポーネントの名前。1 つ以上で、重ねない。書かなければ class と identity を返す */
        public List<String> getComponents() {
            return Json.read(json.get("components"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getComponents()} を書く。null ならフィールドを除く */
        public BuildingElementsRequest withComponents(List<String> value) {
            put("components", value);
            return this;
        }

        /** 返す最初の位置。前の応答の next_offset を渡す。書かなければ 0 */
        public Long getOffset() {
            return Json.read(json.get("offset"), Json::integer);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public BuildingElementsRequest withOffset(Long value) {
            put("offset", value);
            return this;
        }

        /** 返す数の上限。書かなければ 1000 */
        public Long getLimit() {
            return Json.read(json.get("limit"), Json::integer);
        }

        /** {@link #getLimit()} を書く。null ならフィールドを除く */
        public BuildingElementsRequest withLimit(Long value) {
            put("limit", value);
            return this;
        }

        /** 結果の返し方。省略または json は従来どおり elements に返す。arrow または tsv を指定すると elements は空にし、blobs に表の blob を登録して blob に番号を返す。マイナーバージョン 118 から */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public BuildingElementsRequest withFormat(String value) {
            put("format", value);
            return this;
        }
    }

    /**
     * building_elements で返すコンポーネント（決定 0207）。relations は索引から求める子・参照・型の実例・開口・埋める要素・構成員
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class BuildingComponent {
        private BuildingComponent() {}

        public static final String IDENTITY = "identity";

        public static final String CLASS = "class";

        public static final String CLASSIFICATION = "classification";

        public static final String SPATIAL = "spatial";

        public static final String PARENT = "parent";

        public static final String PLACEMENT = "placement";

        public static final String TYPE_OF = "type_of";

        public static final String PROPERTIES = "properties";

        public static final String QUANTITIES = "quantities";

        public static final String MATERIAL = "material";

        public static final String OPENING = "opening";

        public static final String JOINERY = "joinery";

        public static final String GROUP = "group";

        public static final String CONNECTION = "connection";

        public static final String LEVEL = "level";

        public static final String ZONE = "zone";

        public static final String STYLE = "style";

        public static final String RELATIONS = "relations";
    }

    /** 要素の一覧。offset から limit 個まで */
    public static final class BuildingElementsResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingElementsResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingElementsResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingElementsResult(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingElementsResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 要素 */
        public List<BuildingElement> getElements() {
            return Json.read(json.get("elements"), v0 -> Json.list(v0, BuildingElement::of));
        }

        /** {@link #getElements()} を書く。null ならフィールドを除く */
        public BuildingElementsResult withElements(List<BuildingElement> value) {
            put("elements", value);
            return this;
        }

        /** 選んだ要素の数 */
        public Long getTotal() {
            return Json.read(json.get("total"), Json::integer);
        }

        /** {@link #getTotal()} を書く。null ならフィールドを除く */
        public BuildingElementsResult withTotal(Long value) {
            put("total", value);
            return this;
        }

        /** 続きの最初の位置。続きがなければ持たない */
        public Long getNextOffset() {
            return Json.read(json.get("next_offset"), Json::integer);
        }

        /** {@link #getNextOffset()} を書く。null ならフィールドを除く */
        public BuildingElementsResult withNextOffset(Long value) {
            put("next_offset", value);
            return this;
        }

        /** format に arrow または tsv を指定したときの表の blob 番号。json または省略時は持たない。マイナーバージョン 118 から */
        public Long getBlob() {
            return Json.read(json.get("blob"), Json::integer);
        }

        /** {@link #getBlob()} を書く。null ならフィールドを除く */
        public BuildingElementsResult withBlob(Long value) {
            put("blob", value);
            return this;
        }
    }

    /** 建物モデルの要素。コンポーネントは、選んだもののうち要素が持つものだけを持つ */
    public static final class BuildingElement extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingElement(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingElement of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingElement(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingElement() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 要素の ID（GlobalId か、i と番号） */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public BuildingElement withId(String value) {
            put("id", value);
            return this;
        }

        /** 要素のコンポーネントのハッシュ（v1: と 32 桁の 16 進、決定 0207） */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public BuildingElement withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 名前・説明・タグ・長い名前 */
        public IdentityComponent getIdentity() {
            return Json.read(json.get("identity"), IdentityComponent::of);
        }

        /** {@link #getIdentity()} を書く。null ならフィールドを除く */
        public BuildingElement withIdentity(IdentityComponent value) {
            put("identity", value);
            return this;
        }

        /** クラス */
        public ClassComponent getClassValue() {
            return Json.read(json.get("class"), ClassComponent::of);
        }

        /** {@link #getClassValue()} を書く。null ならフィールドを除く */
        public BuildingElement withClassValue(ClassComponent value) {
            put("class", value);
            return this;
        }

        /** 分類の参照 */
        public List<ClassificationReference> getClassification() {
            return Json.read(json.get("classification"), v0 -> Json.list(v0, ClassificationReference::of));
        }

        /** {@link #getClassification()} を書く。null ならフィールドを除く */
        public BuildingElement withClassification(List<ClassificationReference> value) {
            put("classification", value);
            return this;
        }

        /** 空間の要素の種類と高さ */
        public SpatialComponent getSpatial() {
            return Json.read(json.get("spatial"), SpatialComponent::of);
        }

        /** {@link #getSpatial()} を書く。null ならフィールドを除く */
        public BuildingElement withSpatial(SpatialComponent value) {
            put("spatial", value);
            return this;
        }

        /** 親と、参照される空間 */
        public ParentComponent getParent() {
            return Json.read(json.get("parent"), ParentComponent::of);
        }

        /** {@link #getParent()} を書く。null ならフィールドを除く */
        public BuildingElement withParent(ParentComponent value) {
            put("parent", value);
            return this;
        }

        /** 配置 */
        public PlacementComponent getPlacement() {
            return Json.read(json.get("placement"), PlacementComponent::of);
        }

        /** {@link #getPlacement()} を書く。null ならフィールドを除く */
        public BuildingElement withPlacement(PlacementComponent value) {
            put("placement", value);
            return this;
        }

        /** 型の要素の ID */
        public String getTypeOf() {
            return Json.read(json.get("type_of"), Json::string);
        }

        /** {@link #getTypeOf()} を書く。null ならフィールドを除く */
        public BuildingElement withTypeOf(String value) {
            put("type_of", value);
            return this;
        }

        /** プロパティのセット */
        public List<PropertySet> getProperties() {
            return Json.read(json.get("properties"), v0 -> Json.list(v0, PropertySet::of));
        }

        /** {@link #getProperties()} を書く。null ならフィールドを除く */
        public BuildingElement withProperties(List<PropertySet> value) {
            put("properties", value);
            return this;
        }

        /** 数量のセット */
        public List<QuantitySet> getQuantities() {
            return Json.read(json.get("quantities"), v0 -> Json.list(v0, QuantitySet::of));
        }

        /** {@link #getQuantities()} を書く。null ならフィールドを除く */
        public BuildingElement withQuantities(List<QuantitySet> value) {
            put("quantities", value);
            return this;
        }

        /** 材料 */
        public MaterialComponent getMaterial() {
            return Json.read(json.get("material"), MaterialComponent::of);
        }

        /** {@link #getMaterial()} を書く。null ならフィールドを除く */
        public BuildingElement withMaterial(MaterialComponent value) {
            put("material", value);
            return this;
        }

        /** 建具の元の全幅と全高。開口や数量からの推定は含まない */
        public JoineryComponent getJoinery() {
            return Json.read(json.get("joinery"), JoineryComponent::of);
        }

        /** {@link #getJoinery()} を書く。null ならフィールドを除く */
        public BuildingElement withJoinery(JoineryComponent value) {
            put("joinery", value);
            return this;
        }

        /** 開口と、埋める要素 */
        public OpeningComponent getOpening() {
            return Json.read(json.get("opening"), OpeningComponent::of);
        }

        /** {@link #getOpening()} を書く。null ならフィールドを除く */
        public BuildingElement withOpening(OpeningComponent value) {
            put("opening", value);
            return this;
        }

        /** 属するグループの要素の ID */
        public List<String> getGroup() {
            return Json.read(json.get("group"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getGroup()} を書く。null ならフィールドを除く */
        public BuildingElement withGroup(List<String> value) {
            put("group", value);
            return this;
        }

        /** 接続 */
        public List<ConnectionLink> getConnection() {
            return Json.read(json.get("connection"), v0 -> Json.list(v0, ConnectionLink::of));
        }

        /** {@link #getConnection()} を書く。null ならフィールドを除く */
        public BuildingElement withConnection(List<ConnectionLink> value) {
            put("connection", value);
            return this;
        }

        /** レベル */
        public LevelComponent getLevel() {
            return Json.read(json.get("level"), LevelComponent::of);
        }

        /** {@link #getLevel()} を書く。null ならフィールドを除く */
        public BuildingElement withLevel(LevelComponent value) {
            put("level", value);
            return this;
        }

        /** 区画 */
        public ZoneComponent getZone() {
            return Json.read(json.get("zone"), ZoneComponent::of);
        }

        /** {@link #getZone()} を書く。null ならフィールドを除く */
        public BuildingElement withZone(ZoneComponent value) {
            put("zone", value);
            return this;
        }

        /** 表示のスタイル */
        public StyleComponent getStyle() {
            return Json.read(json.get("style"), StyleComponent::of);
        }

        /** {@link #getStyle()} を書く。null ならフィールドを除く */
        public BuildingElement withStyle(StyleComponent value) {
            put("style", value);
            return this;
        }

        /** 索引から求める関係 */
        public RelationsComponent getRelations() {
            return Json.read(json.get("relations"), RelationsComponent::of);
        }

        /** {@link #getRelations()} を書く。null ならフィールドを除く */
        public BuildingElement withRelations(RelationsComponent value) {
            put("relations", value);
            return this;
        }
    }

    /** 名前・説明・タグ・長い名前 */
    public static final class IdentityComponent extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public IdentityComponent(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static IdentityComponent of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new IdentityComponent(json);
        }

        /** 空のオブジェクトから作る */
        public IdentityComponent() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public IdentityComponent withName(String value) {
            put("name", value);
            return this;
        }

        /** 説明 */
        public String getDescription() {
            return Json.read(json.get("description"), Json::string);
        }

        /** {@link #getDescription()} を書く。null ならフィールドを除く */
        public IdentityComponent withDescription(String value) {
            put("description", value);
            return this;
        }

        /** タグ */
        public String getTag() {
            return Json.read(json.get("tag"), Json::string);
        }

        /** {@link #getTag()} を書く。null ならフィールドを除く */
        public IdentityComponent withTag(String value) {
            put("tag", value);
            return this;
        }

        /** 長い名前 */
        public String getLongName() {
            return Json.read(json.get("long_name"), Json::string);
        }

        /** {@link #getLongName()} を書く。null ならフィールドを除く */
        public IdentityComponent withLongName(String value) {
            put("long_name", value);
            return this;
        }
    }

    /** クラス */
    public static final class ClassComponent extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ClassComponent(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ClassComponent of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ClassComponent(json);
        }

        /** 空のオブジェクトから作る */
        public ClassComponent() {
            super(new LinkedHashMap<String, Object>());
        }

        /** IFC4 のクラスの名前。IFC2X3 の StandardCase などは、元の名前を original に残して直す */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public ClassComponent withName(String value) {
            put("name", value);
            return this;
        }

        /** PredefinedType */
        public String getPredefined() {
            return Json.read(json.get("predefined"), Json::string);
        }

        /** {@link #getPredefined()} を書く。null ならフィールドを除く */
        public ClassComponent withPredefined(String value) {
            put("predefined", value);
            return this;
        }

        /** ObjectType など、USERDEFINED のときの名前 */
        public String getUserDefined() {
            return Json.read(json.get("user_defined"), Json::string);
        }

        /** {@link #getUserDefined()} を書く。null ならフィールドを除く */
        public ClassComponent withUserDefined(String value) {
            put("user_defined", value);
            return this;
        }

        /** ファイルに書いた実体の名前 */
        public String getOriginal() {
            return Json.read(json.get("original"), Json::string);
        }

        /** {@link #getOriginal()} を書く。null ならフィールドを除く */
        public ClassComponent withOriginal(String value) {
            put("original", value);
            return this;
        }
    }

    /** 分類の参照 */
    public static final class ClassificationReference extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ClassificationReference(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ClassificationReference of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ClassificationReference(json);
        }

        /** 空のオブジェクトから作る */
        public ClassificationReference() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 分類の体系の名前 */
        public String getSystem() {
            return Json.read(json.get("system"), Json::string);
        }

        /** {@link #getSystem()} を書く。null ならフィールドを除く */
        public ClassificationReference withSystem(String value) {
            put("system", value);
            return this;
        }

        /** 体系のバージョン */
        public String getEdition() {
            return Json.read(json.get("edition"), Json::string);
        }

        /** {@link #getEdition()} を書く。null ならフィールドを除く */
        public ClassificationReference withEdition(String value) {
            put("edition", value);
            return this;
        }

        /** 分類の記号 */
        public String getCode() {
            return Json.read(json.get("code"), Json::string);
        }

        /** {@link #getCode()} を書く。null ならフィールドを除く */
        public ClassificationReference withCode(String value) {
            put("code", value);
            return this;
        }

        /** 分類の名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public ClassificationReference withName(String value) {
            put("name", value);
            return this;
        }
    }

    /** 単位とともに持つ値 */
    public static final class Measured extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Measured(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Measured of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Measured(json);
        }

        /** 空のオブジェクトから作る */
        public Measured() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 値 */
        public Double getValue() {
            return Json.read(json.get("value"), Json::number);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public Measured withValue(Double value) {
            put("value", value);
            return this;
        }

        /** 単位。解けなければ持たない */
        public BuildingUnit getUnit() {
            return Json.read(json.get("unit"), BuildingUnit::of);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public Measured withUnit(BuildingUnit value) {
            put("unit", value);
            return this;
        }
    }

    /** 空間の要素 */
    public static final class SpatialComponent extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SpatialComponent(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SpatialComponent of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SpatialComponent(json);
        }

        /** 空のオブジェクトから作る */
        public SpatialComponent() {
            super(new LinkedHashMap<String, Object>());
        }

        /** site・building・storey・space・spatial_zone か、元の実体の名前 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public SpatialComponent withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 高さ */
        public Measured getElevation() {
            return Json.read(json.get("elevation"), Measured::of);
        }

        /** {@link #getElevation()} を書く。null ならフィールドを除く */
        public SpatialComponent withElevation(Measured value) {
            put("elevation", value);
            return this;
        }

        /** 基準の高さ */
        public Measured getRefElevation() {
            return Json.read(json.get("ref_elevation"), Measured::of);
        }

        /** {@link #getRefElevation()} を書く。null ならフィールドを除く */
        public SpatialComponent withRefElevation(Measured value) {
            put("ref_elevation", value);
            return this;
        }
    }

    /** 親 */
    public static final class ParentComponent extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ParentComponent(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ParentComponent of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ParentComponent(json);
        }

        /** 空のオブジェクトから作る */
        public ParentComponent() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 親の要素 */
        public Membership getOf() {
            return Json.read(json.get("of"), Membership::of);
        }

        /** {@link #getOf()} を書く。null ならフィールドを除く */
        public ParentComponent withOf(Membership value) {
            put("of", value);
            return this;
        }

        /** 参照される空間の要素の ID */
        public List<String> getReferencedIn() {
            return Json.read(json.get("referenced_in"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getReferencedIn()} を書く。null ならフィールドを除く */
        public ParentComponent withReferencedIn(List<String> value) {
            put("referenced_in", value);
            return this;
        }
    }

    /** 親との関係 */
    public static final class Membership extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Membership(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Membership of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Membership(json);
        }

        /** 空のオブジェクトから作る */
        public Membership() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 親の要素の ID */
        public String getTarget() {
            return Json.read(json.get("target"), Json::string);
        }

        /** {@link #getTarget()} を書く。null ならフィールドを除く */
        public Membership withTarget(String value) {
            put("target", value);
            return this;
        }

        /** 関係の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public Membership withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 入れ子の順。0 から */
        public Long getOrder() {
            return Json.read(json.get("order"), Json::integer);
        }

        /** {@link #getOrder()} を書く。null ならフィールドを除く */
        public Membership withOrder(Long value) {
            put("order", value);
            return this;
        }
    }

    /** 配置 */
    public static final class PlacementComponent extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PlacementComponent(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PlacementComponent of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PlacementComponent(json);
        }

        /** 空のオブジェクトから作る */
        public PlacementComponent() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 配置の親の要素の ID */
        public String getRelativeTo() {
            return Json.read(json.get("relative_to"), Json::string);
        }

        /** {@link #getRelativeTo()} を書く。null ならフィールドを除く */
        public PlacementComponent withRelativeTo(String value) {
            put("relative_to", value);
            return this;
        }

        /** 親をたどった世界の変換。3 行 4 列（回転と移動）。解けなければ持たない */
        public List<List<Double>> getWorld() {
            return Json.read(json.get("world"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getWorld()} を書く。null ならフィールドを除く */
        public PlacementComponent withWorld(List<List<Double>> value) {
            put("world", value);
            return this;
        }

        /** 解けなかった配置の実体の名前 */
        public String getUnsupported() {
            return Json.read(json.get("unsupported"), Json::string);
        }

        /** {@link #getUnsupported()} を書く。null ならフィールドを除く */
        public PlacementComponent withUnsupported(String value) {
            put("unsupported", value);
            return this;
        }
    }

    /** 値 */
    public static final class BuildingValue extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingValue(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingValue of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingValue(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingValue() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 値の型の名前（IfcLengthMeasure・IfcLabel など） */
        public String getTypeName() {
            return Json.read(json.get("type_name"), Json::string);
        }

        /** {@link #getTypeName()} を書く。null ならフィールドを除く */
        public BuildingValue withTypeName(String value) {
            put("type_name", value);
            return this;
        }

        /** 値の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingValue withKind(String value) {
            put("kind", value);
            return this;
        }

        /** real と、2^53 − 1 までの integer の値 */
        public Double getNumber() {
            return Json.read(json.get("number"), Json::number);
        }

        /** {@link #getNumber()} を書く。null ならフィールドを除く */
        public BuildingValue withNumber(Double value) {
            put("number", value);
            return this;
        }

        /** text と enumeration の値と、2^53 − 1 を超える integer の値 */
        public String getText() {
            return Json.read(json.get("text"), Json::string);
        }

        /** {@link #getText()} を書く。null ならフィールドを除く */
        public BuildingValue withText(String value) {
            put("text", value);
            return this;
        }

        /** boolean と logical の値。logical の不明は持たない */
        public Boolean getBoolean() {
            return Json.read(json.get("boolean"), Json::bool);
        }

        /** {@link #getBoolean()} を書く。null ならフィールドを除く */
        public BuildingValue withBoolean(Boolean value) {
            put("boolean", value);
            return this;
        }

        /** element の要素の ID */
        public String getElement() {
            return Json.read(json.get("element"), Json::string);
        }

        /** {@link #getElement()} を書く。null ならフィールドを除く */
        public BuildingValue withElement(String value) {
            put("element", value);
            return this;
        }

        /** list の値 */
        public List<BuildingValue> getItems() {
            return Json.read(json.get("items"), v0 -> Json.list(v0, BuildingValue::of));
        }

        /** {@link #getItems()} を書く。null ならフィールドを除く */
        public BuildingValue withItems(List<BuildingValue> value) {
            put("items", value);
            return this;
        }
    }

    /** プロパティのセット */
    public static final class PropertySet extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PropertySet(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PropertySet of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PropertySet(json);
        }

        /** 空のオブジェクトから作る */
        public PropertySet() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public PropertySet withName(String value) {
            put("name", value);
            return this;
        }

        /** プロパティ */
        public List<Property> getProperties() {
            return Json.read(json.get("properties"), v0 -> Json.list(v0, Property::of));
        }

        /** {@link #getProperties()} を書く。null ならフィールドを除く */
        public PropertySet withProperties(List<Property> value) {
            put("properties", value);
            return this;
        }
    }

    /** プロパティ */
    public static final class Property extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Property(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Property of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Property(json);
        }

        /** 空のオブジェクトから作る */
        public Property() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public Property withName(String value) {
            put("name", value);
            return this;
        }

        /** 値。値がなければ持たない */
        public BuildingValue getValue() {
            return Json.read(json.get("value"), BuildingValue::of);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public Property withValue(BuildingValue value) {
            put("value", value);
            return this;
        }

        /** 単位 */
        public BuildingUnit getUnit() {
            return Json.read(json.get("unit"), BuildingUnit::of);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public Property withUnit(BuildingUnit value) {
            put("unit", value);
            return this;
        }
    }

    /** 数量のセット */
    public static final class QuantitySet extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public QuantitySet(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static QuantitySet of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new QuantitySet(json);
        }

        /** 空のオブジェクトから作る */
        public QuantitySet() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public QuantitySet withName(String value) {
            put("name", value);
            return this;
        }

        /** 計測の方法 */
        public String getMethod() {
            return Json.read(json.get("method"), Json::string);
        }

        /** {@link #getMethod()} を書く。null ならフィールドを除く */
        public QuantitySet withMethod(String value) {
            put("method", value);
            return this;
        }

        /** 数量 */
        public List<Quantity> getQuantities() {
            return Json.read(json.get("quantities"), v0 -> Json.list(v0, Quantity::of));
        }

        /** {@link #getQuantities()} を書く。null ならフィールドを除く */
        public QuantitySet withQuantities(List<Quantity> value) {
            put("quantities", value);
            return this;
        }
    }

    /** 数量 */
    public static final class Quantity extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Quantity(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Quantity of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Quantity(json);
        }

        /** 空のオブジェクトから作る */
        public Quantity() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public Quantity withName(String value) {
            put("name", value);
            return this;
        }

        /** 種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public Quantity withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 値 */
        public Measured getValue() {
            return Json.read(json.get("value"), Measured::of);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public Quantity withValue(Measured value) {
            put("value", value);
            return this;
        }

        /** 式 */
        public String getFormula() {
            return Json.read(json.get("formula"), Json::string);
        }

        /** {@link #getFormula()} を書く。null ならフィールドを除く */
        public Quantity withFormula(String value) {
            put("formula", value);
            return this;
        }
    }

    /** 材料 */
    public static final class MaterialComponent extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public MaterialComponent(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static MaterialComponent of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new MaterialComponent(json);
        }

        /** 空のオブジェクトから作る */
        public MaterialComponent() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 材料の組み方 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public MaterialComponent withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 部分 */
        public List<MaterialPart> getParts() {
            return Json.read(json.get("parts"), v0 -> Json.list(v0, MaterialPart::of));
        }

        /** {@link #getParts()} を書く。null ならフィールドを除く */
        public MaterialComponent withParts(List<MaterialPart> value) {
            put("parts", value);
            return this;
        }

        /** 層の向き */
        public String getDirection() {
            return Json.read(json.get("direction"), Json::string);
        }

        /** {@link #getDirection()} を書く。null ならフィールドを除く */
        public MaterialComponent withDirection(String value) {
            put("direction", value);
            return this;
        }

        /** 層の基準からのずれ */
        public Measured getOffset() {
            return Json.read(json.get("offset"), Measured::of);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public MaterialComponent withOffset(Measured value) {
            put("offset", value);
            return this;
        }
    }

    /** 材料の部分 */
    public static final class MaterialPart extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public MaterialPart(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static MaterialPart of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new MaterialPart(json);
        }

        /** 空のオブジェクトから作る */
        public MaterialPart() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 材料の要素の ID */
        public String getMaterial() {
            return Json.read(json.get("material"), Json::string);
        }

        /** {@link #getMaterial()} を書く。null ならフィールドを除く */
        public MaterialPart withMaterial(String value) {
            put("material", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public MaterialPart withName(String value) {
            put("name", value);
            return this;
        }

        /** 厚さ */
        public Measured getThickness() {
            return Json.read(json.get("thickness"), Measured::of);
        }

        /** {@link #getThickness()} を書く。null ならフィールドを除く */
        public MaterialPart withThickness(Measured value) {
            put("thickness", value);
            return this;
        }
    }

    /** 建具の実例に直接記録された寸法。値を持たない属性は省く */
    public static final class JoineryComponent extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public JoineryComponent(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static JoineryComponent of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new JoineryComponent(json);
        }

        /** 空のオブジェクトから作る */
        public JoineryComponent() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 建具自体の全幅。IFC の OverallWidth */
        public Measured getOverallWidth() {
            return Json.read(json.get("overall_width"), Measured::of);
        }

        /** {@link #getOverallWidth()} を書く。null ならフィールドを除く */
        public JoineryComponent withOverallWidth(Measured value) {
            put("overall_width", value);
            return this;
        }

        /** 建具自体の全高。IFC の OverallHeight */
        public Measured getOverallHeight() {
            return Json.read(json.get("overall_height"), Measured::of);
        }

        /** {@link #getOverallHeight()} を書く。null ならフィールドを除く */
        public JoineryComponent withOverallHeight(Measured value) {
            put("overall_height", value);
            return this;
        }
    }

    /** 開口 */
    public static final class OpeningComponent extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public OpeningComponent(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static OpeningComponent of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new OpeningComponent(json);
        }

        /** 空のオブジェクトから作る */
        public OpeningComponent() {
            super(new LinkedHashMap<String, Object>());
        }

        /** この開口が穴を開ける要素の ID */
        public String getVoids() {
            return Json.read(json.get("voids"), Json::string);
        }

        /** {@link #getVoids()} を書く。null ならフィールドを除く */
        public OpeningComponent withVoids(String value) {
            put("voids", value);
            return this;
        }

        /** この要素が埋める開口の要素の ID */
        public String getFills() {
            return Json.read(json.get("fills"), Json::string);
        }

        /** {@link #getFills()} を書く。null ならフィールドを除く */
        public OpeningComponent withFills(String value) {
            put("fills", value);
            return this;
        }
    }

    /** 接続 */
    public static final class ConnectionLink extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ConnectionLink(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ConnectionLink of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ConnectionLink(json);
        }

        /** 空のオブジェクトから作る */
        public ConnectionLink() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 関係の実体の名前 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public ConnectionLink withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 接続する要素の ID */
        public String getTarget() {
            return Json.read(json.get("target"), Json::string);
        }

        /** {@link #getTarget()} を書く。null ならフィールドを除く */
        public ConnectionLink withTarget(String value) {
            put("target", value);
            return this;
        }
    }

    /** レベル */
    public static final class LevelComponent extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public LevelComponent(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static LevelComponent of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new LevelComponent(json);
        }

        /** 空のオブジェクトから作る */
        public LevelComponent() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public LevelComponent withName(String value) {
            put("name", value);
            return this;
        }

        /** 種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public LevelComponent withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 高さ */
        public Measured getHeight() {
            return Json.read(json.get("height"), Measured::of);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public LevelComponent withHeight(Measured value) {
            put("height", value);
            return this;
        }

        /** 基準 */
        public String getDatum() {
            return Json.read(json.get("datum"), Json::string);
        }

        /** {@link #getDatum()} を書く。null ならフィールドを除く */
        public LevelComponent withDatum(String value) {
            put("datum", value);
            return this;
        }
    }

    /** 区画 */
    public static final class ZoneComponent extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ZoneComponent(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ZoneComponent of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ZoneComponent(json);
        }

        /** 空のオブジェクトから作る */
        public ZoneComponent() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 区画の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public ZoneComponent withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 構成する要素の ID */
        public List<String> getMembers() {
            return Json.read(json.get("members"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getMembers()} を書く。null ならフィールドを除く */
        public ZoneComponent withMembers(List<String> value) {
            put("members", value);
            return this;
        }
    }

    /** 表示のスタイル */
    public static final class StyleComponent extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public StyleComponent(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static StyleComponent of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new StyleComponent(json);
        }

        /** 空のオブジェクトから作る */
        public StyleComponent() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 面の色の RGB（0 から 1） */
        public List<Double> getSurfaceColor() {
            return Json.read(json.get("surface_color"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getSurfaceColor()} を書く。null ならフィールドを除く */
        public StyleComponent withSurfaceColor(List<Double> value) {
            put("surface_color", value);
            return this;
        }

        /** 透明度（0 から 1） */
        public Double getTransparency() {
            return Json.read(json.get("transparency"), Json::number);
        }

        /** {@link #getTransparency()} を書く。null ならフィールドを除く */
        public StyleComponent withTransparency(Double value) {
            put("transparency", value);
            return this;
        }

        /** 線の色の RGB（0 から 1） */
        public List<Double> getCurveColor() {
            return Json.read(json.get("curve_color"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getCurveColor()} を書く。null ならフィールドを除く */
        public StyleComponent withCurveColor(List<Double> value) {
            put("curve_color", value);
            return this;
        }

        /** 提示のレイヤの名前 */
        public List<String> getLayers() {
            return Json.read(json.get("layers"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getLayers()} を書く。null ならフィールドを除く */
        public StyleComponent withLayers(List<String> value) {
            put("layers", value);
            return this;
        }
    }

    /** 索引から求める関係。要素の ID の列 */
    public static final class RelationsComponent extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public RelationsComponent(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static RelationsComponent of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new RelationsComponent(json);
        }

        /** 空のオブジェクトから作る */
        public RelationsComponent() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 子（集約・入れ子・包含） */
        public List<String> getChildren() {
            return Json.read(json.get("children"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getChildren()} を書く。null ならフィールドを除く */
        public RelationsComponent withChildren(List<String> value) {
            put("children", value);
            return this;
        }

        /** 参照する要素 */
        public List<String> getReferenced() {
            return Json.read(json.get("referenced"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getReferenced()} を書く。null ならフィールドを除く */
        public RelationsComponent withReferenced(List<String> value) {
            put("referenced", value);
            return this;
        }

        /** 型の実例 */
        public List<String> getInstances() {
            return Json.read(json.get("instances"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getInstances()} を書く。null ならフィールドを除く */
        public RelationsComponent withInstances(List<String> value) {
            put("instances", value);
            return this;
        }

        /** 開口 */
        public List<String> getOpenings() {
            return Json.read(json.get("openings"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getOpenings()} を書く。null ならフィールドを除く */
        public RelationsComponent withOpenings(List<String> value) {
            put("openings", value);
            return this;
        }

        /** 開口を埋める要素 */
        public List<String> getFillings() {
            return Json.read(json.get("fillings"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getFillings()} を書く。null ならフィールドを除く */
        public RelationsComponent withFillings(List<String> value) {
            put("fillings", value);
            return this;
        }

        /** グループ・システム・区画の構成員 */
        public List<String> getMembers() {
            return Json.read(json.get("members"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getMembers()} を書く。null ならフィールドを除く */
        public RelationsComponent withMembers(List<String> value) {
            put("members", value);
            return this;
        }
    }

    /**
     * 親との関係の種類。集約・入れ子・包含
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class ParentKind {
        private ParentKind() {}

        public static final String AGGREGATES = "aggregates";

        public static final String NESTS = "nests";

        public static final String CONTAINED = "contained";
    }

    /**
     * 値の種類
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class BuildingValueKind {
        private BuildingValueKind() {}

        public static final String REAL = "real";

        public static final String INTEGER = "integer";

        public static final String TEXT = "text";

        public static final String BOOLEAN = "boolean";

        public static final String LOGICAL = "logical";

        public static final String ENUMERATION = "enumeration";

        public static final String ELEMENT = "element";

        public static final String LIST = "list";
    }

    /**
     * 数量の種類
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class QuantityKind {
        private QuantityKind() {}

        public static final String LENGTH = "length";

        public static final String AREA = "area";

        public static final String VOLUME = "volume";

        public static final String COUNT = "count";

        public static final String WEIGHT = "weight";

        public static final String TIME = "time";
    }

    /**
     * 材料の組み方。単一・層・断面・構成・一覧
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class MaterialKind {
        private MaterialKind() {}

        public static final String SINGLE = "single";

        public static final String LAYERS = "layers";

        public static final String PROFILES = "profiles";

        public static final String CONSTITUENTS = "constituents";

        public static final String LIST = "list";
    }

    /**
     * 仕様の結果。unknown は確かめられない facet があった
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class IdsStatus {
        private IdsStatus() {}

        public static final String PASSED = "passed";

        public static final String FAILED = "failed";

        public static final String UNKNOWN = "unknown";
    }

    /** 開いた IFC に、変更の一覧を当てて書き戻す（決定 0207・0244）。要素は、building_elements が返す ID とハッシュで指す。どれか 1 つでも当てられなければ、何も変えない。当てたら、文書を書き戻したものに替え、書き戻したファイル（ifcZIP で開いたものは ifcZIP）を blobs の file で返す。名前を挙げないインスタンスは、元のバイト列のまま書く。マイナーバージョン 58 から */
    public static final class BuildingApplyRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingApplyRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingApplyRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingApplyRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingApplyRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "building_apply");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public BuildingApplyRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public BuildingApplyRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public BuildingApplyRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public BuildingApplyRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public BuildingApplyRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public BuildingApplyRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で IFC を開いたもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public BuildingApplyRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 読んだときの文書のハッシュ（building の hash）。書けば、今の文書と同じときだけ当てる */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public BuildingApplyRequest withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 変更。並べた順に当てる */
        public List<BuildingEdit> getEdits() {
            return Json.read(json.get("edits"), v0 -> Json.list(v0, BuildingEdit::of));
        }

        /** {@link #getEdits()} を書く。null ならフィールドを除く */
        public BuildingApplyRequest withEdits(List<BuildingEdit> value) {
            put("edits", value);
            return this;
        }
    }

    /** 建物の要素 1 つへの変更。kind の値で形が決まる。add_space・add_element・remove・place・contain・type・void・fill はマイナーバージョン 96 から、add_wall はマイナーバージョン 97 から、add_slab・add_column・add_beam・add_opening・add_door・add_window はマイナーバージョン 98 から */
    public static final class BuildingEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingEdit(json);
        }

        /** kind が property の形なら、そのビュー。違えば null */
        public BuildingPropertyEdit asBuildingPropertyEdit() {
            return "property".equals(json.get("kind")) ? new BuildingPropertyEdit(json) : null;
        }

        /** kind が attribute の形なら、そのビュー。違えば null */
        public BuildingAttributeEdit asBuildingAttributeEdit() {
            return "attribute".equals(json.get("kind")) ? new BuildingAttributeEdit(json) : null;
        }

        /** kind が add_space の形なら、そのビュー。違えば null */
        public BuildingAddSpaceEdit asBuildingAddSpaceEdit() {
            return "add_space".equals(json.get("kind")) ? new BuildingAddSpaceEdit(json) : null;
        }

        /** kind が add_element の形なら、そのビュー。違えば null */
        public BuildingAddElementEdit asBuildingAddElementEdit() {
            return "add_element".equals(json.get("kind")) ? new BuildingAddElementEdit(json) : null;
        }

        /** kind が remove の形なら、そのビュー。違えば null */
        public BuildingRemoveEdit asBuildingRemoveEdit() {
            return "remove".equals(json.get("kind")) ? new BuildingRemoveEdit(json) : null;
        }

        /** kind が place の形なら、そのビュー。違えば null */
        public BuildingPlaceEdit asBuildingPlaceEdit() {
            return "place".equals(json.get("kind")) ? new BuildingPlaceEdit(json) : null;
        }

        /** kind が contain の形なら、そのビュー。違えば null */
        public BuildingContainEdit asBuildingContainEdit() {
            return "contain".equals(json.get("kind")) ? new BuildingContainEdit(json) : null;
        }

        /** kind が type の形なら、そのビュー。違えば null */
        public BuildingTypeEdit asBuildingTypeEdit() {
            return "type".equals(json.get("kind")) ? new BuildingTypeEdit(json) : null;
        }

        /** kind が void の形なら、そのビュー。違えば null */
        public BuildingVoidEdit asBuildingVoidEdit() {
            return "void".equals(json.get("kind")) ? new BuildingVoidEdit(json) : null;
        }

        /** kind が fill の形なら、そのビュー。違えば null */
        public BuildingFillEdit asBuildingFillEdit() {
            return "fill".equals(json.get("kind")) ? new BuildingFillEdit(json) : null;
        }

        /** kind が add_wall の形なら、そのビュー。違えば null */
        public BuildingAddWallEdit asBuildingAddWallEdit() {
            return "add_wall".equals(json.get("kind")) ? new BuildingAddWallEdit(json) : null;
        }

        /** kind が add_slab の形なら、そのビュー。違えば null */
        public BuildingAddSlabEdit asBuildingAddSlabEdit() {
            return "add_slab".equals(json.get("kind")) ? new BuildingAddSlabEdit(json) : null;
        }

        /** kind が add_column の形なら、そのビュー。違えば null */
        public BuildingAddColumnEdit asBuildingAddColumnEdit() {
            return "add_column".equals(json.get("kind")) ? new BuildingAddColumnEdit(json) : null;
        }

        /** kind が add_beam の形なら、そのビュー。違えば null */
        public BuildingAddBeamEdit asBuildingAddBeamEdit() {
            return "add_beam".equals(json.get("kind")) ? new BuildingAddBeamEdit(json) : null;
        }

        /** kind が add_opening の形なら、そのビュー。違えば null */
        public BuildingAddOpeningEdit asBuildingAddOpeningEdit() {
            return "add_opening".equals(json.get("kind")) ? new BuildingAddOpeningEdit(json) : null;
        }

        /** kind が add_door の形なら、そのビュー。違えば null */
        public BuildingAddDoorEdit asBuildingAddDoorEdit() {
            return "add_door".equals(json.get("kind")) ? new BuildingAddDoorEdit(json) : null;
        }

        /** kind が add_window の形なら、そのビュー。違えば null */
        public BuildingAddWindowEdit asBuildingAddWindowEdit() {
            return "add_window".equals(json.get("kind")) ? new BuildingAddWindowEdit(json) : null;
        }

        /** kind が add_grid の形なら、そのビュー。違えば null */
        public BuildingAddGridEdit asBuildingAddGridEdit() {
            return "add_grid".equals(json.get("kind")) ? new BuildingAddGridEdit(json) : null;
        }

        /** kind が elevation の形なら、そのビュー。違えば null */
        public BuildingElevationEdit asBuildingElevationEdit() {
            return "elevation".equals(json.get("kind")) ? new BuildingElevationEdit(json) : null;
        }

        /** kind が wall_shape の形なら、そのビュー。違えば null */
        public BuildingWallShapeEdit asBuildingWallShapeEdit() {
            return "wall_shape".equals(json.get("kind")) ? new BuildingWallShapeEdit(json) : null;
        }

        /** kind が opening_shape の形なら、そのビュー。違えば null */
        public BuildingOpeningShapeEdit asBuildingOpeningShapeEdit() {
            return "opening_shape".equals(json.get("kind")) ? new BuildingOpeningShapeEdit(json) : null;
        }

        /** kind が add_type の形なら、そのビュー。違えば null */
        public BuildingAddTypeEdit asBuildingAddTypeEdit() {
            return "add_type".equals(json.get("kind")) ? new BuildingAddTypeEdit(json) : null;
        }

        /** kind が quantity の形なら、そのビュー。違えば null */
        public BuildingQuantityEdit asBuildingQuantityEdit() {
            return "quantity".equals(json.get("kind")) ? new BuildingQuantityEdit(json) : null;
        }

        /** kind が add_unit の形なら、そのビュー。違えば null */
        public BuildingAddUnitEdit asBuildingAddUnitEdit() {
            return "add_unit".equals(json.get("kind")) ? new BuildingAddUnitEdit(json) : null;
        }

        /** kind が material の形なら、そのビュー。違えば null */
        public BuildingMaterialEdit asBuildingMaterialEdit() {
            return "material".equals(json.get("kind")) ? new BuildingMaterialEdit(json) : null;
        }

        /** kind が shape の形なら、そのビュー。違えば null */
        public BuildingShapeEdit asBuildingShapeEdit() {
            return "shape".equals(json.get("kind")) ? new BuildingShapeEdit(json) : null;
        }
    }

    /** 要素のプロパティのセットの、プロパティ（IfcPropertySingleValue）の値を変える。セットかプロパティがなければ足す。ほかの要素と共有するセットは、写しを作って、この要素だけに付け替える。型の要素では、型のセット（HasPropertySets）を変える */
    public static final class BuildingPropertyEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingPropertyEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingPropertyEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingPropertyEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingPropertyEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "property");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingPropertyEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 変える要素の ID。building_elements が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public BuildingPropertyEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの要素のハッシュ。building_elements が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public BuildingPropertyEdit withHash(String value) {
            put("hash", value);
            return this;
        }

        /** プロパティのセットの名前（Pset_WallCommon など） */
        public String getSet() {
            return Json.read(json.get("set"), Json::string);
        }

        /** {@link #getSet()} を書く。null ならフィールドを除く */
        public BuildingPropertyEdit withSet(String value) {
            put("set", value);
            return this;
        }

        /** プロパティの名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingPropertyEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** 値。type_name は要る。kind は real・integer・text・boolean・logical のどれか */
        public BuildingValue getValue() {
            return Json.read(json.get("value"), BuildingValue::of);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public BuildingPropertyEdit withValue(BuildingValue value) {
            put("value", value);
            return this;
        }
    }

    /** 要素（IfcRoot）の名前か説明を変える */
    public static final class BuildingAttributeEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingAttributeEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingAttributeEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingAttributeEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingAttributeEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "attribute");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingAttributeEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 変える要素の ID。building_elements が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public BuildingAttributeEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの要素のハッシュ。building_elements が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public BuildingAttributeEdit withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 変える属性 */
        public String getAttribute() {
            return Json.read(json.get("attribute"), Json::string);
        }

        /** {@link #getAttribute()} を書く。null ならフィールドを除く */
        public BuildingAttributeEdit withAttribute(String value) {
            put("attribute", value);
            return this;
        }

        /** 値。書かなければ、値をなくす */
        public String getValue() {
            return Json.read(json.get("value"), Json::string);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public BuildingAttributeEdit withValue(String value) {
            put("value", value);
            return this;
        }
    }

    /**
     * 変えられる IfcRoot の属性。name は Name、description は Description
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class BuildingAttribute {
        private BuildingAttribute() {}

        public static final String NAME = "name";

        public static final String DESCRIPTION = "description";
    }

    /** 変更が指す要素。id と hash を書くか、added だけを書く */
    public static final class BuildingRef extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingRef(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingRef of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingRef(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingRef() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 要素の ID。building_elements が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public BuildingRef withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの要素のハッシュ。building_elements が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public BuildingRef withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 同じ要求の edits の、前にある要素を足す変更（add_ で始まる種類）の位置（0 から）。その変更で足した要素を指す */
        public Long getAdded() {
            return Json.read(json.get("added"), Json::integer);
        }

        /** {@link #getAdded()} を書く。null ならフィールドを除く */
        public BuildingRef withAdded(Long value) {
            put("added", value);
            return this;
        }
    }

    /** 要素の配置（IfcLocalPlacement）。relative_to の要素の配置からの相対で、書かなければプロジェクトの空間に置く */
    public static final class BuildingPlacementChange extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingPlacementChange(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingPlacementChange of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingPlacementChange(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingPlacementChange() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 配置の親の要素 */
        public BuildingRef getRelativeTo() {
            return Json.read(json.get("relative_to"), BuildingRef::of);
        }

        /** {@link #getRelativeTo()} を書く。null ならフィールドを除く */
        public BuildingPlacementChange withRelativeTo(BuildingRef value) {
            put("relative_to", value);
            return this;
        }

        /** 局所の変換。3 行 4 列（回転と移動。building_elements の placement の world と同じ形）。回転は正規直交で行列式が 1、移動は文書の長さの単位 */
        public List<List<Double>> getMatrix() {
            return Json.read(json.get("matrix"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getMatrix()} を書く。null ならフィールドを除く */
        public BuildingPlacementChange withMatrix(List<List<Double>> value) {
            put("matrix", value);
            return this;
        }
    }

    /**
     * 足す空間の種類。site は IfcSite、building は IfcBuilding、storey は IfcBuildingStorey
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class BuildingSpaceKind {
        private BuildingSpaceKind() {}

        public static final String SITE = "site";

        public static final String BUILDING = "building";

        public static final String STOREY = "storey";
    }

    /** 敷地・建物・階を足し、IfcRelAggregates で親に結ぶ。結果の id は足した空間の ID。マイナーバージョン 96 から */
    public static final class BuildingAddSpaceEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingAddSpaceEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingAddSpaceEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingAddSpaceEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingAddSpaceEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_space");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingAddSpaceEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 空間の種類 */
        public String getSpace() {
            return Json.read(json.get("space"), Json::string);
        }

        /** {@link #getSpace()} を書く。null ならフィールドを除く */
        public BuildingAddSpaceEdit withSpace(String value) {
            put("space", value);
            return this;
        }

        /** 親。敷地はプロジェクトか敷地、建物はプロジェクト・敷地・建物、階は建物か階。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getParent() {
            return Json.read(json.get("parent"), BuildingRef::of);
        }

        /** {@link #getParent()} を書く。null ならフィールドを除く */
        public BuildingAddSpaceEdit withParent(BuildingRef value) {
            put("parent", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingAddSpaceEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** 配置。書かなければ、親の配置に重ねる */
        public BuildingPlacementChange getPlacement() {
            return Json.read(json.get("placement"), BuildingPlacementChange::of);
        }

        /** {@link #getPlacement()} を書く。null ならフィールドを除く */
        public BuildingAddSpaceEdit withPlacement(BuildingPlacementChange value) {
            put("placement", value);
            return this;
        }

        /** 高さ。敷地は RefElevation、建物は ElevationOfRefHeight、階は Elevation に書く。文書の長さの単位 */
        public Double getElevation() {
            return Json.read(json.get("elevation"), Json::number);
        }

        /** {@link #getElevation()} を書く。null ならフィールドを除く */
        public BuildingAddSpaceEdit withElevation(Double value) {
            put("elevation", value);
            return this;
        }

        /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
        public String getGlobalId() {
            return Json.read(json.get("global_id"), Json::string);
        }

        /** {@link #getGlobalId()} を書く。null ならフィールドを除く */
        public BuildingAddSpaceEdit withGlobalId(String value) {
            put("global_id", value);
            return this;
        }
    }

    /** 要素を足し、container があれば IfcRelContainedInSpatialStructure で空間に結ぶ。足せるのは、壁・床・柱・梁・部材・板・被覆・手すり・屋根・階段・斜路・基礎・杭・扉・窓・開口・代理要素（IfcBuildingElementProxy）。結果の id は足した要素の ID。マイナーバージョン 96 から */
    public static final class BuildingAddElementEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingAddElementEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingAddElementEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingAddElementEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingAddElementEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_element");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingAddElementEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** IFC の実体の名前（IfcWall など）。文書のバージョンにあるもの */
        public String getClassValue() {
            return Json.read(json.get("class"), Json::string);
        }

        /** {@link #getClassValue()} を書く。null ならフィールドを除く */
        public BuildingAddElementEdit withClassValue(String value) {
            put("class", value);
            return this;
        }

        /** PredefinedType の列挙の値（SOLIDWALL など）。バージョンが持たない実体では書けない */
        public String getPredefined() {
            return Json.read(json.get("predefined"), Json::string);
        }

        /** {@link #getPredefined()} を書く。null ならフィールドを除く */
        public BuildingAddElementEdit withPredefined(String value) {
            put("predefined", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingAddElementEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** 包含する空間（敷地・建物・階・室）。開口には書けない。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getContainer() {
            return Json.read(json.get("container"), BuildingRef::of);
        }

        /** {@link #getContainer()} を書く。null ならフィールドを除く */
        public BuildingAddElementEdit withContainer(BuildingRef value) {
            put("container", value);
            return this;
        }

        /** 配置。書かなければ、空間の配置に重ねる（空間もなければ原点） */
        public BuildingPlacementChange getPlacement() {
            return Json.read(json.get("placement"), BuildingPlacementChange::of);
        }

        /** {@link #getPlacement()} を書く。null ならフィールドを除く */
        public BuildingAddElementEdit withPlacement(BuildingPlacementChange value) {
            put("placement", value);
            return this;
        }

        /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
        public String getGlobalId() {
            return Json.read(json.get("global_id"), Json::string);
        }

        /** {@link #getGlobalId()} を書く。null ならフィールドを除く */
        public BuildingAddElementEdit withGlobalId(String value) {
            put("global_id", value);
            return this;
        }
    }

    /** 要素を除く。関係からも外し、空になった関係を除く。壁の開口は一緒に除く。子のある空間と、関係のほかから指される要素は除けない。結果は id を持たない。マイナーバージョン 96 から */
    public static final class BuildingRemoveEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingRemoveEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingRemoveEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingRemoveEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingRemoveEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "remove");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingRemoveEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 除く要素の ID。building_elements が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public BuildingRemoveEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの要素のハッシュ。building_elements が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public BuildingRemoveEdit withHash(String value) {
            put("hash", value);
            return this;
        }
    }

    /** 要素の配置を置き直す。ほかの要素と共有しない配置はその場で書き換え、共有する配置は新しく作る。配置の親をたどって輪になる配置は断る。マイナーバージョン 96 から */
    public static final class BuildingPlaceEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingPlaceEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingPlaceEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingPlaceEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingPlaceEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "place");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingPlaceEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 置き直す要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getElement() {
            return Json.read(json.get("element"), BuildingRef::of);
        }

        /** {@link #getElement()} を書く。null ならフィールドを除く */
        public BuildingPlaceEdit withElement(BuildingRef value) {
            put("element", value);
            return this;
        }

        /** 新しい配置 */
        public BuildingPlacementChange getPlacement() {
            return Json.read(json.get("placement"), BuildingPlacementChange::of);
        }

        /** {@link #getPlacement()} を書く。null ならフィールドを除く */
        public BuildingPlaceEdit withPlacement(BuildingPlacementChange value) {
            put("placement", value);
            return this;
        }
    }

    /** 要素を空間に移す。空間は IfcRelAggregates、要素は IfcRelContainedInSpatialStructure で結び、前の関係から外す。マイナーバージョン 96 から */
    public static final class BuildingContainEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingContainEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingContainEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingContainEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingContainEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "contain");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingContainEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 移す要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getElement() {
            return Json.read(json.get("element"), BuildingRef::of);
        }

        /** {@link #getElement()} を書く。null ならフィールドを除く */
        public BuildingContainEdit withElement(BuildingRef value) {
            put("element", value);
            return this;
        }

        /** 移す先の空間。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getSpace() {
            return Json.read(json.get("space"), BuildingRef::of);
        }

        /** {@link #getSpace()} を書く。null ならフィールドを除く */
        public BuildingContainEdit withSpace(BuildingRef value) {
            put("space", value);
            return this;
        }
    }

    /** 要素の型を IfcRelDefinesByType で付け替える。element_type を書かなければ、型を外す。マイナーバージョン 96 から */
    public static final class BuildingTypeEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingTypeEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingTypeEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingTypeEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingTypeEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "type");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingTypeEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 型を変える要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getElement() {
            return Json.read(json.get("element"), BuildingRef::of);
        }

        /** {@link #getElement()} を書く。null ならフィールドを除く */
        public BuildingTypeEdit withElement(BuildingRef value) {
            put("element", value);
            return this;
        }

        /** 型の要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getElementType() {
            return Json.read(json.get("element_type"), BuildingRef::of);
        }

        /** {@link #getElementType()} を書く。null ならフィールドを除く */
        public BuildingTypeEdit withElementType(BuildingRef value) {
            put("element_type", value);
            return this;
        }
    }

    /** 開口（IfcOpeningElement）を要素に IfcRelVoidsElement で結ぶ。1 つの開口は 1 つの要素だけに結ぶ。マイナーバージョン 96 から */
    public static final class BuildingVoidEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingVoidEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingVoidEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingVoidEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingVoidEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "void");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingVoidEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 開口を持つ要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getHost() {
            return Json.read(json.get("host"), BuildingRef::of);
        }

        /** {@link #getHost()} を書く。null ならフィールドを除く */
        public BuildingVoidEdit withHost(BuildingRef value) {
            put("host", value);
            return this;
        }

        /** 開口。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getOpening() {
            return Json.read(json.get("opening"), BuildingRef::of);
        }

        /** {@link #getOpening()} を書く。null ならフィールドを除く */
        public BuildingVoidEdit withOpening(BuildingRef value) {
            put("opening", value);
            return this;
        }
    }

    /** 材料の層 */
    public static final class BuildingWallLayer extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingWallLayer(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingWallLayer of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingWallLayer(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingWallLayer() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 材料の名前（IfcMaterial の Name）。同じ要素の中で同じ名前の層は、同じ材料を指す */
        public String getMaterial() {
            return Json.read(json.get("material"), Json::string);
        }

        /** {@link #getMaterial()} を書く。null ならフィールドを除く */
        public BuildingWallLayer withMaterial(String value) {
            put("material", value);
            return this;
        }

        /** 層の厚さ。文書の長さの単位で、正の値 */
        public Double getThickness() {
            return Json.read(json.get("thickness"), Json::number);
        }

        /** {@link #getThickness()} を書く。null ならフィールドを除く */
        public BuildingWallLayer withThickness(Double value) {
            put("thickness", value);
            return this;
        }
    }

    /** 芯の 2 点・高さ・材料の層か型で壁を足し、空間に IfcRelContainedInSpatialStructure で結ぶ。配置（芯の始点を原点、芯の向きを x 軸）・Axis と Body の表現・IfcMaterialLayerSetUsage はコアが書く。layers を省けば element_type の IfcMaterialLayerSet を使う。IFC2X3 は IfcWallStandardCase、IFC4 と IFC4X3 は IfcWall。結果の id は足した壁の ID。マイナーバージョン 97 から（element_type は 110 から） */
    public static final class BuildingAddWallEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingAddWallEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingAddWallEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingAddWallEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingAddWallEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_wall");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingAddWallEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 所属する空間（階など）。壁はこの空間の配置からの相対に置く。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getStorey() {
            return Json.read(json.get("storey"), BuildingRef::of);
        }

        /** {@link #getStorey()} を書く。null ならフィールドを除く */
        public BuildingAddWallEdit withStorey(BuildingRef value) {
            put("storey", value);
            return this;
        }

        /** 芯の始点。空間の配置の [x, y] で、文書の長さの単位 */
        public List<Double> getStart() {
            return Json.read(json.get("start"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public BuildingAddWallEdit withStart(List<Double> value) {
            put("start", value);
            return this;
        }

        /** 芯の終点。始点と違う [x, y] */
        public List<Double> getEnd() {
            return Json.read(json.get("end"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public BuildingAddWallEdit withEnd(List<Double> value) {
            put("end", value);
            return this;
        }

        /** 高さ。文書の長さの単位で、正の値 */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public BuildingAddWallEdit withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 材料の層。始点から終点を見て、芯の右から左へ並べる。省くか空なら element_type の材料の層を使う */
        public List<BuildingWallLayer> getLayers() {
            return Json.read(json.get("layers"), v0 -> Json.list(v0, BuildingWallLayer::of));
        }

        /** {@link #getLayers()} を書く。null ならフィールドを除く */
        public BuildingAddWallEdit withLayers(List<BuildingWallLayer> value) {
            put("layers", value);
            return this;
        }

        /** 芯から最初の層の面までのずれ（OffsetFromReferenceLine、左が正）。書かなければ厚さの合計の半分を負にして、芯を厚さの中央にする */
        public Double getOffset() {
            return Json.read(json.get("offset"), Json::number);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public BuildingAddWallEdit withOffset(Double value) {
            put("offset", value);
            return this;
        }

        /** 結ぶ壁の型（IfcWallType）。マイナーバージョン 110 から */
        public BuildingRef getElementType() {
            return Json.read(json.get("element_type"), BuildingRef::of);
        }

        /** {@link #getElementType()} を書く。null ならフィールドを除く */
        public BuildingAddWallEdit withElementType(BuildingRef value) {
            put("element_type", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingAddWallEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
        public String getGlobalId() {
            return Json.read(json.get("global_id"), Json::string);
        }

        /** {@link #getGlobalId()} を書く。null ならフィールドを除く */
        public BuildingAddWallEdit withGlobalId(String value) {
            put("global_id", value);
            return this;
        }
    }

    /** 矩形の断面 */
    public static final class BuildingSection extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingSection(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingSection of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingSection(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingSection() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 幅。文書の長さの単位で、正の値 */
        public Double getWidth() {
            return Json.read(json.get("width"), Json::number);
        }

        /** {@link #getWidth()} を書く。null ならフィールドを除く */
        public BuildingSection withWidth(Double value) {
            put("width", value);
            return this;
        }

        /** せい。文書の長さの単位で、正の値 */
        public Double getDepth() {
            return Json.read(json.get("depth"), Json::number);
        }

        /** {@link #getDepth()} を書く。null ならフィールドを除く */
        public BuildingSection withDepth(Double value) {
            put("depth", value);
            return this;
        }
    }

    /** 外形・材料の層か型で床を足し、空間に包含で結ぶ。上の面を配置の原点にし、層の厚さの合計だけ下へ押し出す Body と、IfcSlab（型が PredefinedType を持たなければ FLOOR）、IfcMaterialLayerSetUsage（AXIS3・NEGATIVE）をコアが書く。layers を省けば element_type の IfcMaterialLayerSet を使う。結果の id は足した床の ID。マイナーバージョン 98 から（element_type は 110 から） */
    public static final class BuildingAddSlabEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingAddSlabEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingAddSlabEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingAddSlabEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingAddSlabEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_slab");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingAddSlabEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 所属する空間（階など）。床はこの空間の配置からの相対に置く。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getStorey() {
            return Json.read(json.get("storey"), BuildingRef::of);
        }

        /** {@link #getStorey()} を書く。null ならフィールドを除く */
        public BuildingAddSlabEdit withStorey(BuildingRef value) {
            put("storey", value);
            return this;
        }

        /** 外形の頂点。空間の配置の [x, y] の並びで、3 つ以上。最後の点が最初の点と同じなら、その点は除く */
        public List<List<Double>> getOutline() {
            return Json.read(json.get("outline"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getOutline()} を書く。null ならフィールドを除く */
        public BuildingAddSlabEdit withOutline(List<List<Double>> value) {
            put("outline", value);
            return this;
        }

        /** 材料の層。上から下へ並べる。省くか空なら element_type の材料の層を使う */
        public List<BuildingWallLayer> getLayers() {
            return Json.read(json.get("layers"), v0 -> Json.list(v0, BuildingWallLayer::of));
        }

        /** {@link #getLayers()} を書く。null ならフィールドを除く */
        public BuildingAddSlabEdit withLayers(List<BuildingWallLayer> value) {
            put("layers", value);
            return this;
        }

        /** 上の面の高さ（空間の配置の z）。書かなければ 0 */
        public Double getElevation() {
            return Json.read(json.get("elevation"), Json::number);
        }

        /** {@link #getElevation()} を書く。null ならフィールドを除く */
        public BuildingAddSlabEdit withElevation(Double value) {
            put("elevation", value);
            return this;
        }

        /** 結ぶ床の型（IfcSlabType）。マイナーバージョン 110 から */
        public BuildingRef getElementType() {
            return Json.read(json.get("element_type"), BuildingRef::of);
        }

        /** {@link #getElementType()} を書く。null ならフィールドを除く */
        public BuildingAddSlabEdit withElementType(BuildingRef value) {
            put("element_type", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingAddSlabEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
        public String getGlobalId() {
            return Json.read(json.get("global_id"), Json::string);
        }

        /** {@link #getGlobalId()} を書く。null ならフィールドを除く */
        public BuildingAddSlabEdit withGlobalId(String value) {
            put("global_id", value);
            return this;
        }
    }

    /** 位置・高さ・矩形の断面で柱を足し、空間に包含で結ぶ。断面の中心を配置の原点にして上へ押し出す Body と IfcColumn をコアが書く。結果の id は足した柱の ID。マイナーバージョン 98 から（element_type は 110 から） */
    public static final class BuildingAddColumnEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingAddColumnEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingAddColumnEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingAddColumnEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingAddColumnEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_column");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingAddColumnEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 所属する空間（階など）。柱はこの空間の配置からの相対に置く。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getStorey() {
            return Json.read(json.get("storey"), BuildingRef::of);
        }

        /** {@link #getStorey()} を書く。null ならフィールドを除く */
        public BuildingAddColumnEdit withStorey(BuildingRef value) {
            put("storey", value);
            return this;
        }

        /** 断面の中心。空間の配置の [x, y] */
        public List<Double> getPosition() {
            return Json.read(json.get("position"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public BuildingAddColumnEdit withPosition(List<Double> value) {
            put("position", value);
            return this;
        }

        /** 柱の脚の高さ（空間の配置の z）。書かなければ 0 */
        public Double getBase() {
            return Json.read(json.get("base"), Json::number);
        }

        /** {@link #getBase()} を書く。null ならフィールドを除く */
        public BuildingAddColumnEdit withBase(Double value) {
            put("base", value);
            return this;
        }

        /** 高さ。文書の長さの単位で、正の値 */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public BuildingAddColumnEdit withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 断面。幅は柱の x 軸、せいは y 軸の向き */
        public BuildingSection getSection() {
            return Json.read(json.get("section"), BuildingSection::of);
        }

        /** {@link #getSection()} を書く。null ならフィールドを除く */
        public BuildingAddColumnEdit withSection(BuildingSection value) {
            put("section", value);
            return this;
        }

        /** 柱の x 軸の向き。空間の配置の [x, y]。書かなければ空間の x 軸 */
        public List<Double> getDirection() {
            return Json.read(json.get("direction"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getDirection()} を書く。null ならフィールドを除く */
        public BuildingAddColumnEdit withDirection(List<Double> value) {
            put("direction", value);
            return this;
        }

        /** 材料の名前（IfcMaterial の Name）。書けば IfcRelAssociatesMaterial で結ぶ */
        public String getMaterial() {
            return Json.read(json.get("material"), Json::string);
        }

        /** {@link #getMaterial()} を書く。null ならフィールドを除く */
        public BuildingAddColumnEdit withMaterial(String value) {
            put("material", value);
            return this;
        }

        /** 結ぶ柱の型（IfcColumnType）。マイナーバージョン 110 から */
        public BuildingRef getElementType() {
            return Json.read(json.get("element_type"), BuildingRef::of);
        }

        /** {@link #getElementType()} を書く。null ならフィールドを除く */
        public BuildingAddColumnEdit withElementType(BuildingRef value) {
            put("element_type", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingAddColumnEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
        public String getGlobalId() {
            return Json.read(json.get("global_id"), Json::string);
        }

        /** {@link #getGlobalId()} を書く。null ならフィールドを除く */
        public BuildingAddColumnEdit withGlobalId(String value) {
            put("global_id", value);
            return this;
        }
    }

    /** 天端の芯の 2 点・矩形の断面で梁を足し、空間に包含で結ぶ。始点を配置の原点、芯の向きを x 軸、水平で芯の左を y 軸にし、断面を芯に沿って押し出す Body と IfcBeam をコアが書く。鉛直の芯は断る。結果の id は足した梁の ID。マイナーバージョン 98 から（element_type は 110 から） */
    public static final class BuildingAddBeamEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingAddBeamEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingAddBeamEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingAddBeamEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingAddBeamEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_beam");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingAddBeamEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 所属する空間（階など）。梁はこの空間の配置からの相対に置く。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getStorey() {
            return Json.read(json.get("storey"), BuildingRef::of);
        }

        /** {@link #getStorey()} を書く。null ならフィールドを除く */
        public BuildingAddBeamEdit withStorey(BuildingRef value) {
            put("storey", value);
            return this;
        }

        /** 天端の芯の始点。空間の配置の [x, y, z] */
        public List<Double> getStart() {
            return Json.read(json.get("start"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public BuildingAddBeamEdit withStart(List<Double> value) {
            put("start", value);
            return this;
        }

        /** 天端の芯の終点。始点と x か y が違う [x, y, z] */
        public List<Double> getEnd() {
            return Json.read(json.get("end"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public BuildingAddBeamEdit withEnd(List<Double> value) {
            put("end", value);
            return this;
        }

        /** 断面。幅は芯の左右、せいは天端から下へ */
        public BuildingSection getSection() {
            return Json.read(json.get("section"), BuildingSection::of);
        }

        /** {@link #getSection()} を書く。null ならフィールドを除く */
        public BuildingAddBeamEdit withSection(BuildingSection value) {
            put("section", value);
            return this;
        }

        /** 材料の名前（IfcMaterial の Name）。書けば IfcRelAssociatesMaterial で結ぶ */
        public String getMaterial() {
            return Json.read(json.get("material"), Json::string);
        }

        /** {@link #getMaterial()} を書く。null ならフィールドを除く */
        public BuildingAddBeamEdit withMaterial(String value) {
            put("material", value);
            return this;
        }

        /** 結ぶ梁の型（IfcBeamType）。マイナーバージョン 110 から */
        public BuildingRef getElementType() {
            return Json.read(json.get("element_type"), BuildingRef::of);
        }

        /** {@link #getElementType()} を書く。null ならフィールドを除く */
        public BuildingAddBeamEdit withElementType(BuildingRef value) {
            put("element_type", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingAddBeamEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
        public String getGlobalId() {
            return Json.read(json.get("global_id"), Json::string);
        }

        /** {@link #getGlobalId()} を書く。null ならフィールドを除く */
        public BuildingAddBeamEdit withGlobalId(String value) {
            put("global_id", value);
            return this;
        }
    }

    /** 壁の芯に沿う位置・下端・矩形の大きさで開口を足し、IfcRelVoidsElement で壁に穴をあける。開口は壁の配置からの相対に置き、壁の材料の層の使い方（AXIS2）の厚さだけ押し出す Body と IfcOpeningElement をコアが書く。空間には所属させない。層の使い方を持たない要素は断る。結果の id は足した開口の ID。マイナーバージョン 98 から */
    public static final class BuildingAddOpeningEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingAddOpeningEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingAddOpeningEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingAddOpeningEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingAddOpeningEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_opening");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingAddOpeningEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 穴をあける壁。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getHost() {
            return Json.read(json.get("host"), BuildingRef::of);
        }

        /** {@link #getHost()} を書く。null ならフィールドを除く */
        public BuildingAddOpeningEdit withHost(BuildingRef value) {
            put("host", value);
            return this;
        }

        /** 壁の配置の x 軸に沿う、壁の原点から開口の端までの距離 */
        public Double getDistance() {
            return Json.read(json.get("distance"), Json::number);
        }

        /** {@link #getDistance()} を書く。null ならフィールドを除く */
        public BuildingAddOpeningEdit withDistance(Double value) {
            put("distance", value);
            return this;
        }

        /** 壁の下端から開口の下端までの高さ */
        public Double getSill() {
            return Json.read(json.get("sill"), Json::number);
        }

        /** {@link #getSill()} を書く。null ならフィールドを除く */
        public BuildingAddOpeningEdit withSill(Double value) {
            put("sill", value);
            return this;
        }

        /** 幅。文書の長さの単位で、正の値 */
        public Double getWidth() {
            return Json.read(json.get("width"), Json::number);
        }

        /** {@link #getWidth()} を書く。null ならフィールドを除く */
        public BuildingAddOpeningEdit withWidth(Double value) {
            put("width", value);
            return this;
        }

        /** 高さ。文書の長さの単位で、正の値 */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public BuildingAddOpeningEdit withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingAddOpeningEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
        public String getGlobalId() {
            return Json.read(json.get("global_id"), Json::string);
        }

        /** {@link #getGlobalId()} を書く。null ならフィールドを除く */
        public BuildingAddOpeningEdit withGlobalId(String value) {
            put("global_id", value);
            return this;
        }
    }

    /** 開口を扉で埋める。扉は開口の配置に置き、壁の層の中央に厚さの 4 分の 1 の板を押し出す Body と、IfcDoor（IFC4 と IFC4X3 で型が PredefinedType を持たなければ DOOR）を IfcRelFillsElement で開口に、包含で壁と同じ空間に結ぶ。もう埋まった開口は断る。結果の id は足した扉の ID。マイナーバージョン 98 から（Body と element_type は 110 から） */
    public static final class BuildingAddDoorEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingAddDoorEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingAddDoorEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingAddDoorEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingAddDoorEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_door");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingAddDoorEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 埋める開口（IfcOpeningElement）。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getOpening() {
            return Json.read(json.get("opening"), BuildingRef::of);
        }

        /** {@link #getOpening()} を書く。null ならフィールドを除く */
        public BuildingAddDoorEdit withOpening(BuildingRef value) {
            put("opening", value);
            return this;
        }

        /** 全体の幅（OverallWidth）。文書の長さの単位で、正の値。書かなければ Body は開口の幅を使う */
        public Double getWidth() {
            return Json.read(json.get("width"), Json::number);
        }

        /** {@link #getWidth()} を書く。null ならフィールドを除く */
        public BuildingAddDoorEdit withWidth(Double value) {
            put("width", value);
            return this;
        }

        /** 全体の高さ（OverallHeight）。文書の長さの単位で、正の値。書かなければ Body は開口の高さを使う */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public BuildingAddDoorEdit withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 結ぶ扉の型（IFC4 からの IfcDoorType、IFC2X3 の IfcDoorStyle）。マイナーバージョン 110 から */
        public BuildingRef getElementType() {
            return Json.read(json.get("element_type"), BuildingRef::of);
        }

        /** {@link #getElementType()} を書く。null ならフィールドを除く */
        public BuildingAddDoorEdit withElementType(BuildingRef value) {
            put("element_type", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingAddDoorEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
        public String getGlobalId() {
            return Json.read(json.get("global_id"), Json::string);
        }

        /** {@link #getGlobalId()} を書く。null ならフィールドを除く */
        public BuildingAddDoorEdit withGlobalId(String value) {
            put("global_id", value);
            return this;
        }
    }

    /** 開口を窓で埋める。窓は開口の配置に置き、壁の層の中央に厚さの 4 分の 1 の板を押し出す Body と、IfcWindow（IFC4 と IFC4X3 で型が PredefinedType を持たなければ WINDOW）を IfcRelFillsElement で開口に、包含で壁と同じ空間に結ぶ。もう埋まった開口は断る。結果の id は足した窓の ID。マイナーバージョン 98 から（Body と element_type は 110 から） */
    public static final class BuildingAddWindowEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingAddWindowEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingAddWindowEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingAddWindowEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingAddWindowEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_window");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingAddWindowEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 埋める開口（IfcOpeningElement）。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getOpening() {
            return Json.read(json.get("opening"), BuildingRef::of);
        }

        /** {@link #getOpening()} を書く。null ならフィールドを除く */
        public BuildingAddWindowEdit withOpening(BuildingRef value) {
            put("opening", value);
            return this;
        }

        /** 全体の幅（OverallWidth）。文書の長さの単位で、正の値。書かなければ Body は開口の幅を使う */
        public Double getWidth() {
            return Json.read(json.get("width"), Json::number);
        }

        /** {@link #getWidth()} を書く。null ならフィールドを除く */
        public BuildingAddWindowEdit withWidth(Double value) {
            put("width", value);
            return this;
        }

        /** 全体の高さ（OverallHeight）。文書の長さの単位で、正の値。書かなければ Body は開口の高さを使う */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public BuildingAddWindowEdit withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 結ぶ窓の型（IFC4 からの IfcWindowType、IFC2X3 の IfcWindowStyle）。マイナーバージョン 110 から */
        public BuildingRef getElementType() {
            return Json.read(json.get("element_type"), BuildingRef::of);
        }

        /** {@link #getElementType()} を書く。null ならフィールドを除く */
        public BuildingAddWindowEdit withElementType(BuildingRef value) {
            put("element_type", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingAddWindowEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
        public String getGlobalId() {
            return Json.read(json.get("global_id"), Json::string);
        }

        /** {@link #getGlobalId()} を書く。null ならフィールドを除く */
        public BuildingAddWindowEdit withGlobalId(String value) {
            put("global_id", value);
            return this;
        }
    }

    /** 通り芯の軸。2 点の折れ線の IfcGridAxis に書く。マイナーバージョン 101 から */
    public static final class BuildingGridAxis extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingGridAxis(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingGridAxis of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingGridAxis(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingGridAxis() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 軸の名前（AxisTag）。同じ通り芯の中で重ならない */
        public String getTag() {
            return Json.read(json.get("tag"), Json::string);
        }

        /** {@link #getTag()} を書く。null ならフィールドを除く */
        public BuildingGridAxis withTag(String value) {
            put("tag", value);
            return this;
        }

        /** 始点。通り芯の配置の [x, y] */
        public List<Double> getStart() {
            return Json.read(json.get("start"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public BuildingGridAxis withStart(List<Double> value) {
            put("start", value);
            return this;
        }

        /** 終点。始点と違う [x, y] */
        public List<Double> getEnd() {
            return Json.read(json.get("end"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public BuildingGridAxis withEnd(List<Double> value) {
            put("end", value);
            return this;
        }
    }

    /** U と V の軸で通り芯（IfcGrid）を足し、空間に包含で結ぶ。通り芯は空間の配置からの相対に置く。U か V が空・同じ名前の軸・始点と終点が同じ軸は断る。結果の id は足した通り芯の ID。マイナーバージョン 101 から */
    public static final class BuildingAddGridEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingAddGridEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingAddGridEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingAddGridEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingAddGridEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_grid");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingAddGridEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 所属する空間（階など）。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getStorey() {
            return Json.read(json.get("storey"), BuildingRef::of);
        }

        /** {@link #getStorey()} を書く。null ならフィールドを除く */
        public BuildingAddGridEdit withStorey(BuildingRef value) {
            put("storey", value);
            return this;
        }

        /** U の軸。1 つ以上 */
        public List<BuildingGridAxis> getU() {
            return Json.read(json.get("u"), v0 -> Json.list(v0, BuildingGridAxis::of));
        }

        /** {@link #getU()} を書く。null ならフィールドを除く */
        public BuildingAddGridEdit withU(List<BuildingGridAxis> value) {
            put("u", value);
            return this;
        }

        /** V の軸。1 つ以上 */
        public List<BuildingGridAxis> getV() {
            return Json.read(json.get("v"), v0 -> Json.list(v0, BuildingGridAxis::of));
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public BuildingAddGridEdit withV(List<BuildingGridAxis> value) {
            put("v", value);
            return this;
        }

        /** 高さ（空間の配置の z）。書かなければ 0 */
        public Double getElevation() {
            return Json.read(json.get("elevation"), Json::number);
        }

        /** {@link #getElevation()} を書く。null ならフィールドを除く */
        public BuildingAddGridEdit withElevation(Double value) {
            put("elevation", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingAddGridEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
        public String getGlobalId() {
            return Json.read(json.get("global_id"), Json::string);
        }

        /** {@link #getGlobalId()} を書く。null ならフィールドを除く */
        public BuildingAddGridEdit withGlobalId(String value) {
            put("global_id", value);
            return this;
        }
    }

    /** 階の高さ（IfcBuildingStorey の Elevation）を直し、階の配置の z を高さの差だけ動かす。今の高さがなければ、配置の z を今の高さとみなす。階に属する要素は配置の相対で付いてくる。結果の id は直した階の ID。マイナーバージョン 103 から */
    public static final class BuildingElevationEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingElevationEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingElevationEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingElevationEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingElevationEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "elevation");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingElevationEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 直す階。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getStorey() {
            return Json.read(json.get("storey"), BuildingRef::of);
        }

        /** {@link #getStorey()} を書く。null ならフィールドを除く */
        public BuildingElevationEdit withStorey(BuildingRef value) {
            put("storey", value);
            return this;
        }

        /** 新しい高さ。文書の長さの単位 */
        public Double getElevation() {
            return Json.read(json.get("elevation"), Json::number);
        }

        /** {@link #getElevation()} を書く。null ならフィールドを除く */
        public BuildingElevationEdit withElevation(Double value) {
            put("elevation", value);
            return this;
        }
    }

    /** 壁の芯・高さ・材料の層か型を、add_wall と同じ値で直す。配置・表現・材料の層の使い方を書き直し、同じ名前の層は元の IfcMaterial を使う。開口と建具は壁の配置からの相対のまま付いてきて、開口と建具の Body の押し出しを新しい層の範囲に合わせる。合わせられない開口があれば断る。結果の id は直した壁の ID。マイナーバージョン 103 から（element_type は 110 から） */
    public static final class BuildingWallShapeEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingWallShapeEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingWallShapeEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingWallShapeEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingWallShapeEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "wall_shape");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingWallShapeEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 直す壁（IfcWall か IfcWallStandardCase）。材料の層の使い方（AXIS2）を持つもの。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getWall() {
            return Json.read(json.get("wall"), BuildingRef::of);
        }

        /** {@link #getWall()} を書く。null ならフィールドを除く */
        public BuildingWallShapeEdit withWall(BuildingRef value) {
            put("wall", value);
            return this;
        }

        /** 芯の始点。壁の配置の親の配置の [x, y] */
        public List<Double> getStart() {
            return Json.read(json.get("start"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public BuildingWallShapeEdit withStart(List<Double> value) {
            put("start", value);
            return this;
        }

        /** 芯の終点。始点と違う [x, y] */
        public List<Double> getEnd() {
            return Json.read(json.get("end"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public BuildingWallShapeEdit withEnd(List<Double> value) {
            put("end", value);
            return this;
        }

        /** 高さ。文書の長さの単位で、正の値 */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public BuildingWallShapeEdit withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 材料の層。始点から終点を見て、芯の右から左へ並べる。省くか空なら element_type（なければ今の壁の型）の材料の層を使う */
        public List<BuildingWallLayer> getLayers() {
            return Json.read(json.get("layers"), v0 -> Json.list(v0, BuildingWallLayer::of));
        }

        /** {@link #getLayers()} を書く。null ならフィールドを除く */
        public BuildingWallShapeEdit withLayers(List<BuildingWallLayer> value) {
            put("layers", value);
            return this;
        }

        /** 芯から最初の層の面までのずれ（左が正）。書かなければ厚さの合計の半分を負にして、芯を壁の厚さの中央にする */
        public Double getOffset() {
            return Json.read(json.get("offset"), Json::number);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public BuildingWallShapeEdit withOffset(Double value) {
            put("offset", value);
            return this;
        }

        /** 付け替える壁の型（IfcWallType）。マイナーバージョン 110 から */
        public BuildingRef getElementType() {
            return Json.read(json.get("element_type"), BuildingRef::of);
        }

        /** {@link #getElementType()} を書く。null ならフィールドを除く */
        public BuildingWallShapeEdit withElementType(BuildingRef value) {
            put("element_type", value);
            return this;
        }
    }

    /** 開口の位置と大きさを、add_opening と同じ値で直す。配置と Body を書き直し、埋める扉と窓の Body と全体の高さ・幅（OverallHeight・OverallWidth）を合わせる。結果の id は直した開口の ID。マイナーバージョン 103 から */
    public static final class BuildingOpeningShapeEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingOpeningShapeEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingOpeningShapeEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingOpeningShapeEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingOpeningShapeEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "opening_shape");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingOpeningShapeEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 直す開口（IfcOpeningElement）。材料の層の使い方を持つ要素に穴をあけるもの。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getOpening() {
            return Json.read(json.get("opening"), BuildingRef::of);
        }

        /** {@link #getOpening()} を書く。null ならフィールドを除く */
        public BuildingOpeningShapeEdit withOpening(BuildingRef value) {
            put("opening", value);
            return this;
        }

        /** 穴をあけた要素の配置の x 軸に沿う、要素の原点から開口の端までの距離 */
        public Double getDistance() {
            return Json.read(json.get("distance"), Json::number);
        }

        /** {@link #getDistance()} を書く。null ならフィールドを除く */
        public BuildingOpeningShapeEdit withDistance(Double value) {
            put("distance", value);
            return this;
        }

        /** 要素の下端から開口の下端までの高さ */
        public Double getSill() {
            return Json.read(json.get("sill"), Json::number);
        }

        /** {@link #getSill()} を書く。null ならフィールドを除く */
        public BuildingOpeningShapeEdit withSill(Double value) {
            put("sill", value);
            return this;
        }

        /** 幅。文書の長さの単位で、正の値 */
        public Double getWidth() {
            return Json.read(json.get("width"), Json::number);
        }

        /** {@link #getWidth()} を書く。null ならフィールドを除く */
        public BuildingOpeningShapeEdit withWidth(Double value) {
            put("width", value);
            return this;
        }

        /** 高さ。文書の長さの単位で、正の値 */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public BuildingOpeningShapeEdit withHeight(Double value) {
            put("height", value);
            return this;
        }
    }

    /** 型を足す。配置と表現は持たず、要素とは type で結ぶ。足せるのは、壁・床・柱・梁・部材・板・被覆・手すり・代理要素の型と、IFC4 からの屋根・階段・斜路・基礎・杭・扉・窓の型。PredefinedType を書かなければ NOTDEFINED を書き、扉と窓の型の OperationType・PartitioningType も NOTDEFINED にする。結果の id は足した型の ID。マイナーバージョン 106 から */
    public static final class BuildingAddTypeEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingAddTypeEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingAddTypeEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingAddTypeEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingAddTypeEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_type");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingAddTypeEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** IFC の型の実体の名前（IfcWallType など）。文書のバージョンにあるもの */
        public String getClassValue() {
            return Json.read(json.get("class"), Json::string);
        }

        /** {@link #getClassValue()} を書く。null ならフィールドを除く */
        public BuildingAddTypeEdit withClassValue(String value) {
            put("class", value);
            return this;
        }

        /** PredefinedType の列挙の値（SOLIDWALL など） */
        public String getPredefined() {
            return Json.read(json.get("predefined"), Json::string);
        }

        /** {@link #getPredefined()} を書く。null ならフィールドを除く */
        public BuildingAddTypeEdit withPredefined(String value) {
            put("predefined", value);
            return this;
        }

        /** 利用者が決めた種類（ElementType） */
        public String getElementType() {
            return Json.read(json.get("element_type"), Json::string);
        }

        /** {@link #getElementType()} を書く。null ならフィールドを除く */
        public BuildingAddTypeEdit withElementType(String value) {
            put("element_type", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingAddTypeEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
        public String getGlobalId() {
            return Json.read(json.get("global_id"), Json::string);
        }

        /** {@link #getGlobalId()} を書く。null ならフィールドを除く */
        public BuildingAddTypeEdit withGlobalId(String value) {
            put("global_id", value);
            return this;
        }
    }

    /** 要素の数量のセット（IfcElementQuantity）の数量の値を変える。セットか数量がなければ足す。ほかの要素と共有するセットは、写しを作って、この要素だけに付け替える。型の要素では、型のセット（HasPropertySets）を変える。単位は書かず、文書の単位の割り当てに従う。結果の id は要素の ID。マイナーバージョン 106 から */
    public static final class BuildingQuantityEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingQuantityEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingQuantityEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingQuantityEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingQuantityEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "quantity");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingQuantityEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 変える要素の ID。building_elements が返したもの */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public BuildingQuantityEdit withId(String value) {
            put("id", value);
            return this;
        }

        /** 読んだときの要素のハッシュ。building_elements が返したもの */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public BuildingQuantityEdit withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 数量のセットの名前（Qto_WallBaseQuantities など） */
        public String getSet() {
            return Json.read(json.get("set"), Json::string);
        }

        /** {@link #getSet()} を書く。null ならフィールドを除く */
        public BuildingQuantityEdit withSet(String value) {
            put("set", value);
            return this;
        }

        /** セットを足すときの測り方（MethodOfMeasurement） */
        public String getMethod() {
            return Json.read(json.get("method"), Json::string);
        }

        /** {@link #getMethod()} を書く。null ならフィールドを除く */
        public BuildingQuantityEdit withMethod(String value) {
            put("method", value);
            return this;
        }

        /** 数量の名前（Length など） */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingQuantityEdit withName(String value) {
            put("name", value);
            return this;
        }

        /** 数量の種類。IfcQuantityLength・IfcQuantityArea・IfcQuantityVolume・IfcQuantityCount・IfcQuantityWeight・IfcQuantityTime のどれを書くか */
        public String getQuantity() {
            return Json.read(json.get("quantity"), Json::string);
        }

        /** {@link #getQuantity()} を書く。null ならフィールドを除く */
        public BuildingQuantityEdit withQuantity(String value) {
            put("quantity", value);
            return this;
        }

        /** 値。文書の単位で、有限の負でない値。IFC4X3 の個数は整数 */
        public Double getValue() {
            return Json.read(json.get("value"), Json::number);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public BuildingQuantityEdit withValue(Double value) {
            put("value", value);
            return this;
        }

        /** 式（Formula）。IFC2X3 は持たないので、書けば断る */
        public String getFormula() {
            return Json.read(json.get("formula"), Json::string);
        }

        /** {@link #getFormula()} を書く。null ならフィールドを除く */
        public BuildingQuantityEdit withFormula(String value) {
            put("formula", value);
            return this;
        }
    }

    /** プロジェクトの単位の割り当て（IfcUnitAssignment）に SI の単位（IfcSIUnit）を足す。長さと平面角の単位は受けず、同じ種類の単位があれば断る。結果は id を持たない。マイナーバージョン 106 から */
    public static final class BuildingAddUnitEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingAddUnitEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingAddUnitEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingAddUnitEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingAddUnitEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "add_unit");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingAddUnitEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 単位の種類（IfcUnitEnum の AREAUNIT など） */
        public String getUnit() {
            return Json.read(json.get("unit"), Json::string);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public BuildingAddUnitEdit withUnit(String value) {
            put("unit", value);
            return this;
        }

        /** SI の接頭辞（IfcSIPrefix の MILLI など） */
        public String getPrefix() {
            return Json.read(json.get("prefix"), Json::string);
        }

        /** {@link #getPrefix()} を書く。null ならフィールドを除く */
        public BuildingAddUnitEdit withPrefix(String value) {
            put("prefix", value);
            return this;
        }

        /** SI の単位の名前（IfcSIUnitName の SQUARE_METRE など）。単位の種類に合うもの */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingAddUnitEdit withName(String value) {
            put("name", value);
            return this;
        }
    }

    /** 要素か型に材料の構成を IfcRelAssociatesMaterial で結ぶ。結んであった材料は外す。同じ名前の材料（IfcMaterial）は文書のものを使う。結果の id は要素の ID。マイナーバージョン 106 から */
    public static final class BuildingMaterialEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingMaterialEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingMaterialEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingMaterialEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingMaterialEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "material");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingMaterialEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 材料を結ぶ要素か型。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getElement() {
            return Json.read(json.get("element"), BuildingRef::of);
        }

        /** {@link #getElement()} を書く。null ならフィールドを除く */
        public BuildingMaterialEdit withElement(BuildingRef value) {
            put("element", value);
            return this;
        }

        /** 材料の構成 */
        public BuildingMaterialChange getMaterial() {
            return Json.read(json.get("material"), BuildingMaterialChange::of);
        }

        /** {@link #getMaterial()} を書く。null ならフィールドを除く */
        public BuildingMaterialEdit withMaterial(BuildingMaterialChange value) {
            put("material", value);
            return this;
        }
    }

    /** 結ぶ材料の構成。kind に合うフィールドだけを書く。single は name、list は names、layers は layers と usage、constituents は constituents */
    public static final class BuildingMaterialChange extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingMaterialChange(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingMaterialChange of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingMaterialChange(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingMaterialChange() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 構成の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingMaterialChange withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 単一の材料の名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingMaterialChange withName(String value) {
            put("name", value);
            return this;
        }

        /** 材料の並びの名前。1 つ以上 */
        public List<String> getNames() {
            return Json.read(json.get("names"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getNames()} を書く。null ならフィールドを除く */
        public BuildingMaterialChange withNames(List<String> value) {
            put("names", value);
            return this;
        }

        /** 材料の層。1 つ以上 */
        public List<BuildingMaterialLayer> getLayers() {
            return Json.read(json.get("layers"), v0 -> Json.list(v0, BuildingMaterialLayer::of));
        }

        /** {@link #getLayers()} を書く。null ならフィールドを除く */
        public BuildingMaterialChange withLayers(List<BuildingMaterialLayer> value) {
            put("layers", value);
            return this;
        }

        /** 層の使い方（IfcMaterialLayerSetUsage）。書かなければ、層の組（IfcMaterialLayerSet）をそのまま結ぶ */
        public BuildingLayerUsage getUsage() {
            return Json.read(json.get("usage"), BuildingLayerUsage::of);
        }

        /** {@link #getUsage()} を書く。null ならフィールドを除く */
        public BuildingMaterialChange withUsage(BuildingLayerUsage value) {
            put("usage", value);
            return this;
        }

        /** 構成要素。1 つ以上 */
        public List<BuildingMaterialConstituent> getConstituents() {
            return Json.read(json.get("constituents"), v0 -> Json.list(v0, BuildingMaterialConstituent::of));
        }

        /** {@link #getConstituents()} を書く。null ならフィールドを除く */
        public BuildingMaterialChange withConstituents(List<BuildingMaterialConstituent> value) {
            put("constituents", value);
            return this;
        }
    }

    /**
     * 結ぶ材料の構成の種類。single は IfcMaterial、list は IfcMaterialList（IFC2X3 だけ。IFC4 からは非推奨なので断る）、layers は IfcMaterialLayerSet、constituents は IfcMaterialConstituentSet（IFC4 から）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class BuildingMaterialChangeKind {
        private BuildingMaterialChangeKind() {}

        public static final String SINGLE = "single";

        public static final String LIST = "list";

        public static final String LAYERS = "layers";

        public static final String CONSTITUENTS = "constituents";
    }

    /** 材料の層 */
    public static final class BuildingMaterialLayer extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingMaterialLayer(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingMaterialLayer of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingMaterialLayer(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingMaterialLayer() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 材料の名前。書かなければ、材料のない層（空気層など） */
        public String getMaterial() {
            return Json.read(json.get("material"), Json::string);
        }

        /** {@link #getMaterial()} を書く。null ならフィールドを除く */
        public BuildingMaterialLayer withMaterial(String value) {
            put("material", value);
            return this;
        }

        /** 層の厚さ。文書の長さの単位で、IFC2X3 は正、IFC4 からは負でない値 */
        public Double getThickness() {
            return Json.read(json.get("thickness"), Json::number);
        }

        /** {@link #getThickness()} を書く。null ならフィールドを除く */
        public BuildingMaterialLayer withThickness(Double value) {
            put("thickness", value);
            return this;
        }

        /** 層の名前。IFC2X3 は持たないので、書けば断る */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingMaterialLayer withName(String value) {
            put("name", value);
            return this;
        }
    }

    /** 材料の層の使い方 */
    public static final class BuildingLayerUsage extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingLayerUsage(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingLayerUsage of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingLayerUsage(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingLayerUsage() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 層を重ねる向き */
        public String getDirection() {
            return Json.read(json.get("direction"), Json::string);
        }

        /** {@link #getDirection()} を書く。null ならフィールドを除く */
        public BuildingLayerUsage withDirection(String value) {
            put("direction", value);
            return this;
        }

        /** true なら負の向きに重ねる（NEGATIVE）。書かなければ正の向き */
        public Boolean getNegative() {
            return Json.read(json.get("negative"), Json::bool);
        }

        /** {@link #getNegative()} を書く。null ならフィールドを除く */
        public BuildingLayerUsage withNegative(Boolean value) {
            put("negative", value);
            return this;
        }

        /** 基準線からのずれ。文書の長さの単位 */
        public Double getOffset() {
            return Json.read(json.get("offset"), Json::number);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public BuildingLayerUsage withOffset(Double value) {
            put("offset", value);
            return this;
        }
    }

    /**
     * 層を重ねる向き（IfcLayerSetDirectionEnum）。axis1 は AXIS1、axis2 は AXIS2、axis3 は AXIS3
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class BuildingLayerDirection {
        private BuildingLayerDirection() {}

        public static final String AXIS1 = "axis1";

        public static final String AXIS2 = "axis2";

        public static final String AXIS3 = "axis3";
    }

    /** 材料の構成要素 */
    public static final class BuildingMaterialConstituent extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingMaterialConstituent(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingMaterialConstituent of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingMaterialConstituent(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingMaterialConstituent() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 材料の名前 */
        public String getMaterial() {
            return Json.read(json.get("material"), Json::string);
        }

        /** {@link #getMaterial()} を書く。null ならフィールドを除く */
        public BuildingMaterialConstituent withMaterial(String value) {
            put("material", value);
            return this;
        }

        /** 構成要素の名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingMaterialConstituent withName(String value) {
            put("name", value);
            return this;
        }
    }

    /** 要素の形（Axis と Body の表現）を置き換える。項目は items に並べ、Body に置く項目を body の位置で挙げる。集合演算と写像は、items の前にある項目を位置で指し、同じ項目を何度指してもよい（それぞれに写して書く）。表現の種類（SweptSolid・AdvancedSweptSolid・Brep・SolidModel・Tessellation・Clipping・CSG・MappedRepresentation）はコアが決め、決まらない組み合わせ・表現に直接置く半空間・16 段を超える入れ子・写して 10,000 項目を超える Body は断る。使われなくなった元の表現は除く。要素は配置を持つこと。結果の id は要素の ID。マイナーバージョン 107 から */
    public static final class BuildingShapeEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingShapeEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingShapeEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingShapeEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingShapeEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "shape");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingShapeEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 形を置き換える要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getElement() {
            return Json.read(json.get("element"), BuildingRef::of);
        }

        /** {@link #getElement()} を書く。null ならフィールドを除く */
        public BuildingShapeEdit withElement(BuildingRef value) {
            put("element", value);
            return this;
        }

        /** 芯の線（Axis の IfcPolyline）。要素の配置の [x, y] を 2 点以上。書かなければ Axis を書かない */
        public List<List<Double>> getAxis() {
            return Json.read(json.get("axis"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getAxis()} を書く。null ならフィールドを除く */
        public BuildingShapeEdit withAxis(List<List<Double>> value) {
            put("axis", value);
            return this;
        }

        /** 形の項目の表 */
        public List<BuildingShapeItem> getItems() {
            return Json.read(json.get("items"), v0 -> Json.list(v0, BuildingShapeItem::of));
        }

        /** {@link #getItems()} を書く。null ならフィールドを除く */
        public BuildingShapeEdit withItems(List<BuildingShapeItem> value) {
            put("items", value);
            return this;
        }

        /** Body の表現に置く項目の、items の位置（0 から）。空なら Body を書かない */
        public List<Long> getBody() {
            return Json.read(json.get("body"), v0 -> Json.list(v0, Json::integer));
        }

        /** {@link #getBody()} を書く。null ならフィールドを除く */
        public BuildingShapeEdit withBody(List<Long> value) {
            put("body", value);
            return this;
        }
    }

    /** 形の項目。kind に合うフィールドだけを書く。extrusion は profile・position・direction・depth、revolution は profile・position・axis・angle、swept_disk は directrix・radius・inner_radius・start・end、faces は points・faces・closed、boolean は operation・first・second、half_space は plane・agreement・box か polygon、mapped は origin・target・members。長さは文書の長さの単位 */
    public static final class BuildingShapeItem extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingShapeItem(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingShapeItem of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingShapeItem(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingShapeItem() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 項目の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 押し出す・回す断面 */
        public BuildingShapeProfile getProfile() {
            return Json.read(json.get("profile"), BuildingShapeProfile::of);
        }

        /** {@link #getProfile()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withProfile(BuildingShapeProfile value) {
            put("profile", value);
            return this;
        }

        /** 押し出し・回転の局所の配置。書かなければ要素の配置のまま */
        public BuildingAxis3 getPosition() {
            return Json.read(json.get("position"), BuildingAxis3::of);
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withPosition(BuildingAxis3 value) {
            put("position", value);
            return this;
        }

        /** 局所の押し出す向き [x, y, z]。z は 0 にできない。書かなければ [0, 0, 1] */
        public List<Double> getDirection() {
            return Json.read(json.get("direction"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getDirection()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withDirection(List<Double> value) {
            put("direction", value);
            return this;
        }

        /** 押し出す深さ。正の値 */
        public Double getDepth() {
            return Json.read(json.get("depth"), Json::number);
        }

        /** {@link #getDepth()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withDepth(Double value) {
            put("depth", value);
            return this;
        }

        /** 断面を回す軸。断面の平面（局所の XY 平面）にある。マイナーバージョン 108 から */
        public BuildingShapeRevolutionAxis getAxis() {
            return Json.read(json.get("axis"), BuildingShapeRevolutionAxis::of);
        }

        /** {@link #getAxis()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withAxis(BuildingShapeRevolutionAxis value) {
            put("axis", value);
            return this;
        }

        /** 回す角度（ラジアン）。0 より大きく 2π 以下。文書の平面角の単位に直して書くので、文書は平面角の単位を持つこと。マイナーバージョン 108 から */
        public Double getAngle() {
            return Json.read(json.get("angle"), Json::number);
        }

        /** {@link #getAngle()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withAngle(Double value) {
            put("angle", value);
            return this;
        }

        /** 円盤を沿わせる折れ線の [x, y, z] を 2 点以上。続く点は重ならない。マイナーバージョン 108 から */
        public List<List<Double>> getDirectrix() {
            return Json.read(json.get("directrix"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getDirectrix()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withDirectrix(List<List<Double>> value) {
            put("directrix", value);
            return this;
        }

        /** 円盤の半径。正の値。マイナーバージョン 108 から */
        public Double getRadius() {
            return Json.read(json.get("radius"), Json::number);
        }

        /** {@link #getRadius()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withRadius(Double value) {
            put("radius", value);
            return this;
        }

        /** 管の内側の半径。正で radius より小さい。書かなければ中実。マイナーバージョン 108 から */
        public Double getInnerRadius() {
            return Json.read(json.get("inner_radius"), Json::number);
        }

        /** {@link #getInnerRadius()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withInnerRadius(Double value) {
            put("inner_radius", value);
            return this;
        }

        /** 掃引を始める折れ線のパラメーター（1 区間で 1 進む）。書かなければ始点。IFC2X3 では書かなければ 0 を書く。マイナーバージョン 108 から */
        public Double getStart() {
            return Json.read(json.get("start"), Json::number);
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withStart(Double value) {
            put("start", value);
            return this;
        }

        /** 掃引を終える折れ線のパラメーター。start より大きく区間の数以下。書かなければ終点。IFC2X3 では書かなければ区間の数を書く。マイナーバージョン 108 から */
        public Double getEnd() {
            return Json.read(json.get("end"), Json::number);
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withEnd(Double value) {
            put("end", value);
            return this;
        }

        /** 面集合の点 [x, y, z] */
        public List<List<Double>> getPoints() {
            return Json.read(json.get("points"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withPoints(List<List<Double>> value) {
            put("points", value);
            return this;
        }

        /** 面集合の面 */
        public List<BuildingShapeFace> getFaces() {
            return Json.read(json.get("faces"), v0 -> Json.list(v0, BuildingShapeFace::of));
        }

        /** {@link #getFaces()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withFaces(List<BuildingShapeFace> value) {
            put("faces", value);
            return this;
        }

        /** true なら閉殻（立体。IfcFacetedBrep）。false か書かなければ開殻の面（IFC2X3 は IfcShellBasedSurfaceModel、IFC4 からは IfcPolygonalFaceSet） */
        public Boolean getClosed() {
            return Json.read(json.get("closed"), Json::bool);
        }

        /** {@link #getClosed()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withClosed(Boolean value) {
            put("closed", value);
            return this;
        }

        /** 集合演算 */
        public String getOperation() {
            return Json.read(json.get("operation"), Json::string);
        }

        /** {@link #getOperation()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withOperation(String value) {
            put("operation", value);
            return this;
        }

        /** 集合演算の第 1 の対象。items の前にある項目の位置 */
        public Long getFirst() {
            return Json.read(json.get("first"), Json::integer);
        }

        /** {@link #getFirst()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withFirst(Long value) {
            put("first", value);
            return this;
        }

        /** 集合演算の第 2 の対象。差では第 1 から取り除く。items の前にある項目の位置 */
        public Long getSecond() {
            return Json.read(json.get("second"), Json::integer);
        }

        /** {@link #getSecond()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withSecond(Long value) {
            put("second", value);
            return this;
        }

        /** 半空間の基準面の配置。局所の z 軸が面の法線 */
        public BuildingAxis3 getPlane() {
            return Json.read(json.get("plane"), BuildingAxis3::of);
        }

        /** {@link #getPlane()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withPlane(BuildingAxis3 value) {
            put("plane", value);
            return this;
        }

        /** true なら法線と逆の側、false か書かなければ法線の向く側を内部とする */
        public Boolean getAgreement() {
            return Json.read(json.get("agreement"), Json::bool);
        }

        /** {@link #getAgreement()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withAgreement(Boolean value) {
            put("agreement", value);
            return this;
        }

        /** 半空間の計算用の囲みの箱（IfcBoxedHalfSpace）。座標系は IFC2X3 では基準面、IFC4 からは要素 */
        public BuildingShapeBox getBox() {
            return Json.read(json.get("box"), BuildingShapeBox::of);
        }

        /** {@link #getBox()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withBox(BuildingShapeBox value) {
            put("box", value);
            return this;
        }

        /** 半空間を制限する多角形（IfcPolygonalBoundedHalfSpace） */
        public BuildingShapePolygon getPolygon() {
            return Json.read(json.get("polygon"), BuildingShapePolygon::of);
        }

        /** {@link #getPolygon()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withPolygon(BuildingShapePolygon value) {
            put("polygon", value);
            return this;
        }

        /** 写像元の基準位置。書かなければ原点 */
        public BuildingAxis3 getOrigin() {
            return Json.read(json.get("origin"), BuildingAxis3::of);
        }

        /** {@link #getOrigin()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withOrigin(BuildingAxis3 value) {
            put("origin", value);
            return this;
        }

        /** 写像先の変換 */
        public BuildingShapeMapping getTarget() {
            return Json.read(json.get("target"), BuildingShapeMapping::of);
        }

        /** {@link #getTarget()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withTarget(BuildingShapeMapping value) {
            put("target", value);
            return this;
        }

        /** 写像元の表現の項目。items の前にある項目の位置で、1 つ以上 */
        public List<Long> getMembers() {
            return Json.read(json.get("members"), v0 -> Json.list(v0, Json::integer));
        }

        /** {@link #getMembers()} を書く。null ならフィールドを除く */
        public BuildingShapeItem withMembers(List<Long> value) {
            put("members", value);
            return this;
        }
    }

    /**
     * 形の項目の種類。extrusion は断面の押し出し（IfcExtrudedAreaSolid）、faces は面集合、boolean は集合演算（IfcBooleanResult。差で第 2 が半空間なら IfcBooleanClippingResult）、half_space は平面の半空間（集合演算の対象にだけ置く）、mapped は写像（IfcMappedItem）。revolution は断面の回転（IfcRevolvedAreaSolid）、swept_disk は円盤の掃引（IfcSweptDiskSolid）で、マイナーバージョン 108 から
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class BuildingShapeItemKind {
        private BuildingShapeItemKind() {}

        public static final String EXTRUSION = "extrusion";

        public static final String FACES = "faces";

        public static final String BOOLEAN = "boolean";

        public static final String HALF_SPACE = "half_space";

        public static final String MAPPED = "mapped";

        public static final String REVOLUTION = "revolution";

        public static final String SWEPT_DISK = "swept_disk";
    }

    /** 断面を回す軸（IfcAxis1Placement）。断面の平面にある */
    public static final class BuildingShapeRevolutionAxis extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingShapeRevolutionAxis(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingShapeRevolutionAxis of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingShapeRevolutionAxis(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingShapeRevolutionAxis() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 軸の通る点 [x, y] */
        public List<Double> getLocation() {
            return Json.read(json.get("location"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getLocation()} を書く。null ならフィールドを除く */
        public BuildingShapeRevolutionAxis withLocation(List<Double> value) {
            put("location", value);
            return this;
        }

        /** 軸の向き [x, y]。0 にできない */
        public List<Double> getDirection() {
            return Json.read(json.get("direction"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getDirection()} を書く。null ならフィールドを除く */
        public BuildingShapeRevolutionAxis withDirection(List<Double> value) {
            put("direction", value);
            return this;
        }
    }

    /**
     * 集合演算。union は和、intersection は積、difference は差
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class BuildingBooleanOperation {
        private BuildingBooleanOperation() {}

        public static final String UNION = "union";

        public static final String INTERSECTION = "intersection";

        public static final String DIFFERENCE = "difference";
    }

    /** 3 次元の局所の配置 */
    public static final class BuildingAxis3 extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingAxis3(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingAxis3 of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingAxis3(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingAxis3() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 原点 [x, y, z] */
        public List<Double> getLocation() {
            return Json.read(json.get("location"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getLocation()} を書く。null ならフィールドを除く */
        public BuildingAxis3 withLocation(List<Double> value) {
            put("location", value);
            return this;
        }

        /** 局所の z 軸 [x, y, z] */
        public List<Double> getAxis() {
            return Json.read(json.get("axis"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getAxis()} を書く。null ならフィールドを除く */
        public BuildingAxis3 withAxis(List<Double> value) {
            put("axis", value);
            return this;
        }

        /** 局所の x 軸の参照方向 [x, y, z] */
        public List<Double> getReference() {
            return Json.read(json.get("reference"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getReference()} を書く。null ならフィールドを除く */
        public BuildingAxis3 withReference(List<Double> value) {
            put("reference", value);
            return this;
        }
    }

    /** 押し出す断面。rectangle は x と y、circle は radius、polygon は outer と holes を書く */
    public static final class BuildingShapeProfile extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingShapeProfile(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingShapeProfile of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingShapeProfile(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingShapeProfile() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 断面の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingShapeProfile withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 断面の名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BuildingShapeProfile withName(String value) {
            put("name", value);
            return this;
        }

        /** 矩形の局所の x の全幅。正の値 */
        public Double getX() {
            return Json.read(json.get("x"), Json::number);
        }

        /** {@link #getX()} を書く。null ならフィールドを除く */
        public BuildingShapeProfile withX(Double value) {
            put("x", value);
            return this;
        }

        /** 矩形の局所の y の全高。正の値 */
        public Double getY() {
            return Json.read(json.get("y"), Json::number);
        }

        /** {@link #getY()} を書く。null ならフィールドを除く */
        public BuildingShapeProfile withY(Double value) {
            put("y", value);
            return this;
        }

        /** 円の半径。正の値 */
        public Double getRadius() {
            return Json.read(json.get("radius"), Json::number);
        }

        /** {@link #getRadius()} を書く。null ならフィールドを除く */
        public BuildingShapeProfile withRadius(Double value) {
            put("radius", value);
            return this;
        }

        /** 矩形と円の中心 [x, y]。書かなければ原点 */
        public List<Double> getLocation() {
            return Json.read(json.get("location"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getLocation()} を書く。null ならフィールドを除く */
        public BuildingShapeProfile withLocation(List<Double> value) {
            put("location", value);
            return this;
        }

        /** 矩形と円の局所の x 軸の参照方向 [x, y]。location と一緒に書く */
        public List<Double> getReference() {
            return Json.read(json.get("reference"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getReference()} を書く。null ならフィールドを除く */
        public BuildingShapeProfile withReference(List<Double> value) {
            put("reference", value);
            return this;
        }

        /** 多角形の外輪の [x, y] を 3 点以上。始点に戻る点は書かない */
        public List<List<Double>> getOuter() {
            return Json.read(json.get("outer"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getOuter()} を書く。null ならフィールドを除く */
        public BuildingShapeProfile withOuter(List<List<Double>> value) {
            put("outer", value);
            return this;
        }

        /** 多角形の内輪 */
        public List<List<List<Double>>> getHoles() {
            return Json.read(json.get("holes"), v0 -> Json.list(v0, v1 -> Json.list(v1, v2 -> Json.list(v2, Json::number))));
        }

        /** {@link #getHoles()} を書く。null ならフィールドを除く */
        public BuildingShapeProfile withHoles(List<List<List<Double>>> value) {
            put("holes", value);
            return this;
        }
    }

    /**
     * 断面の種類。rectangle は IfcRectangleProfileDef、circle は IfcCircleProfileDef、polygon は IfcArbitraryClosedProfileDef（内輪があれば IfcArbitraryProfileDefWithVoids）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class BuildingShapeProfileKind {
        private BuildingShapeProfileKind() {}

        public static final String RECTANGLE = "rectangle";

        public static final String CIRCLE = "circle";

        public static final String POLYGON = "polygon";
    }

    /** 面集合の面。points の位置（0 から）で外輪と内輪を書く */
    public static final class BuildingShapeFace extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingShapeFace(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingShapeFace of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingShapeFace(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingShapeFace() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 外輪の点の位置。3 つ以上 */
        public List<Long> getBoundary() {
            return Json.read(json.get("boundary"), v0 -> Json.list(v0, Json::integer));
        }

        /** {@link #getBoundary()} を書く。null ならフィールドを除く */
        public BuildingShapeFace withBoundary(List<Long> value) {
            put("boundary", value);
            return this;
        }

        /** 内輪ごとの点の位置 */
        public List<List<Long>> getHoles() {
            return Json.read(json.get("holes"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::integer)));
        }

        /** {@link #getHoles()} を書く。null ならフィールドを除く */
        public BuildingShapeFace withHoles(List<List<Long>> value) {
            put("holes", value);
            return this;
        }
    }

    /** 囲みの箱 */
    public static final class BuildingShapeBox extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingShapeBox(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingShapeBox of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingShapeBox(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingShapeBox() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 箱の隅 [x, y, z] */
        public List<Double> getCorner() {
            return Json.read(json.get("corner"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getCorner()} を書く。null ならフィールドを除く */
        public BuildingShapeBox withCorner(List<Double> value) {
            put("corner", value);
            return this;
        }

        /** 各軸の長さ [x, y, z]。正の値 */
        public List<Double> getDimensions() {
            return Json.read(json.get("dimensions"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getDimensions()} を書く。null ならフィールドを除く */
        public BuildingShapeBox withDimensions(List<Double> value) {
            put("dimensions", value);
            return this;
        }
    }

    /** 半空間を制限する多角形 */
    public static final class BuildingShapePolygon extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingShapePolygon(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingShapePolygon of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingShapePolygon(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingShapePolygon() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 境界の配置 */
        public BuildingAxis3 getPosition() {
            return Json.read(json.get("position"), BuildingAxis3::of);
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public BuildingShapePolygon withPosition(BuildingAxis3 value) {
            put("position", value);
            return this;
        }

        /** 境界の局所の XY 平面の [x, y] を 3 点以上。始点に戻る点は書かない */
        public List<List<Double>> getBoundary() {
            return Json.read(json.get("boundary"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getBoundary()} を書く。null ならフィールドを除く */
        public BuildingShapePolygon withBoundary(List<List<Double>> value) {
            put("boundary", value);
            return this;
        }
    }

    /** 写像先の変換（IfcCartesianTransformationOperator3D）。scales を書けば軸ごとの尺度（NonUniform） */
    public static final class BuildingShapeMapping extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingShapeMapping(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingShapeMapping of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingShapeMapping(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingShapeMapping() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 写像先の原点 [x, y, z]。要素の座標系 */
        public List<Double> getOrigin() {
            return Json.read(json.get("origin"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getOrigin()} を書く。null ならフィールドを除く */
        public BuildingShapeMapping withOrigin(List<Double> value) {
            put("origin", value);
            return this;
        }

        /** x 軸を導く方向 [x, y, z] */
        public List<Double> getAxis1() {
            return Json.read(json.get("axis1"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getAxis1()} を書く。null ならフィールドを除く */
        public BuildingShapeMapping withAxis1(List<Double> value) {
            put("axis1", value);
            return this;
        }

        /** y 軸を導く方向 [x, y, z] */
        public List<Double> getAxis2() {
            return Json.read(json.get("axis2"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getAxis2()} を書く。null ならフィールドを除く */
        public BuildingShapeMapping withAxis2(List<Double> value) {
            put("axis2", value);
            return this;
        }

        /** z 軸を定める方向 [x, y, z] */
        public List<Double> getAxis3() {
            return Json.read(json.get("axis3"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getAxis3()} を書く。null ならフィールドを除く */
        public BuildingShapeMapping withAxis3(List<Double> value) {
            put("axis3", value);
            return this;
        }

        /** 一様な尺度。正の値で、書かなければ 1 */
        public Double getScale() {
            return Json.read(json.get("scale"), Json::number);
        }

        /** {@link #getScale()} を書く。null ならフィールドを除く */
        public BuildingShapeMapping withScale(Double value) {
            put("scale", value);
            return this;
        }

        /** 軸ごとの尺度 [x, y, z]。正の値。scale とは一緒に書けない */
        public List<Double> getScales() {
            return Json.read(json.get("scales"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getScales()} を書く。null ならフィールドを除く */
        public BuildingShapeMapping withScales(List<Double> value) {
            put("scales", value);
            return this;
        }
    }

    /** 扉や窓を開口（IfcOpeningElement）に IfcRelFillsElement で結ぶ。1 つの開口は 1 つの要素だけで埋める。マイナーバージョン 96 から */
    public static final class BuildingFillEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingFillEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingFillEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingFillEdit(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BuildingFillEdit() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "fill");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BuildingFillEdit withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 開口。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getOpening() {
            return Json.read(json.get("opening"), BuildingRef::of);
        }

        /** {@link #getOpening()} を書く。null ならフィールドを除く */
        public BuildingFillEdit withOpening(BuildingRef value) {
            put("opening", value);
            return this;
        }

        /** 埋める要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
        public BuildingRef getFiller() {
            return Json.read(json.get("filler"), BuildingRef::of);
        }

        /** {@link #getFiller()} を書く。null ならフィールドを除く */
        public BuildingFillEdit withFiller(BuildingRef value) {
            put("filler", value);
            return this;
        }
    }

    /** 当てた変更の結果。書き戻したファイルは blobs の file で返す */
    public static final class BuildingApplyResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BuildingApplyResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BuildingApplyResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BuildingApplyResult(json);
        }

        /** 空のオブジェクトから作る */
        public BuildingApplyResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 変更ごとの結果。要求の edits と同じ順 */
        public List<Applied> getApplied() {
            return Json.read(json.get("applied"), v0 -> Json.list(v0, Applied::of));
        }

        /** {@link #getApplied()} を書く。null ならフィールドを除く */
        public BuildingApplyResult withApplied(List<Applied> value) {
            put("applied", value);
            return this;
        }

        /** 書き戻した文書のハッシュ。次の building_apply の前提条件に使う */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public BuildingApplyResult withHash(String value) {
            put("hash", value);
            return this;
        }
    }

    /** 開いた図面の文書を図面モデル（L2）に変換し、図面モデルのバイナリ（決定 0247）を blob で返す。配置は schema/drawing.toml にあり、元の文書の形式・系統・ハッシュも持つ。プラグインのモジュールが読んだ図面は、これを図面のモジュールの open に渡すと、元の形式とハッシュの読むだけの文書になる。マイナーバージョン 60 から */
    public static final class LiftRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public LiftRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static LiftRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new LiftRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public LiftRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "lift");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public LiftRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public LiftRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public LiftRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public LiftRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public LiftRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public LiftRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で図面を開いたもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public LiftRequest withDoc(String value) {
            put("doc", value);
            return this;
        }
    }

    /** 図面モデルのバイナリの blob の番号 */
    public static final class LiftResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public LiftResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static LiftResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new LiftResult(json);
        }

        /** 空のオブジェクトから作る */
        public LiftResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 図面モデルのバイナリの blob の番号（種類は drawing）。zm_take で取り出す */
        public Long getBlob() {
            return Json.read(json.get("blob"), Json::integer);
        }

        /** {@link #getBlob()} を書く。null ならフィールドを除く */
        public LiftResult withBlob(Long value) {
            put("blob", value);
            return this;
        }
    }

    /** 開いた IFC の建物モデルを、zm_push で渡した IDS で照合する（決定 0217・0219）。確かめられない facet は、指摘と分けて info の指摘で返す。マイナーバージョン 44 から */
    public static final class IdsCheckRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public IdsCheckRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static IdsCheckRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new IdsCheckRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public IdsCheckRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "ids_check");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public IdsCheckRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public IdsCheckRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public IdsCheckRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public IdsCheckRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public IdsCheckRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public IdsCheckRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で IFC を開いたもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public IdsCheckRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** IDS の入力の名前（zm_push で渡した .ids） */
        public String getIds() {
            return Json.read(json.get("ids"), Json::string);
        }

        /** {@link #getIds()} を書く。null ならフィールドを除く */
        public IdsCheckRequest withIds(String value) {
            put("ids", value);
            return this;
        }

        /** EXPRESS の入力の名前（zm_push で渡した .exp）。渡せば、IFC の属性の全体を EXPRESS の名前で照らす。渡さなければ、建物モデルのコンポーネントにある属性だけを照らす */
        public String getExpress() {
            return Json.read(json.get("express"), Json::string);
        }

        /** {@link #getExpress()} を書く。null ならフィールドを除く */
        public IdsCheckRequest withExpress(String value) {
            put("express", value);
            return this;
        }

        /** 返す最初の位置。前の応答の next_offset を渡す。書かなければ 0 */
        public Long getOffset() {
            return Json.read(json.get("offset"), Json::integer);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public IdsCheckRequest withOffset(Long value) {
            put("offset", value);
            return this;
        }

        /** 返す数の上限。書かなければ 1000 */
        public Long getLimit() {
            return Json.read(json.get("limit"), Json::integer);
        }

        /** {@link #getLimit()} を書く。null ならフィールドを除く */
        public IdsCheckRequest withLimit(Long value) {
            put("limit", value);
            return this;
        }
    }

    /** 照合の結果。指摘は offset から limit 個まで */
    public static final class IdsCheckResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public IdsCheckResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static IdsCheckResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new IdsCheckResult(json);
        }

        /** 空のオブジェクトから作る */
        public IdsCheckResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** IDS の題 */
        public String getTitle() {
            return Json.read(json.get("title"), Json::string);
        }

        /** {@link #getTitle()} を書く。null ならフィールドを除く */
        public IdsCheckResult withTitle(String value) {
            put("title", value);
            return this;
        }

        /** 仕様ごとの結果。IDS の順 */
        public List<IdsSpecification> getSpecifications() {
            return Json.read(json.get("specifications"), v0 -> Json.list(v0, IdsSpecification::of));
        }

        /** {@link #getSpecifications()} を書く。null ならフィールドを除く */
        public IdsCheckResult withSpecifications(List<IdsSpecification> value) {
            put("specifications", value);
            return this;
        }

        /** 指摘。仕様の順 */
        public List<IdsFinding> getFindings() {
            return Json.read(json.get("findings"), v0 -> Json.list(v0, IdsFinding::of));
        }

        /** {@link #getFindings()} を書く。null ならフィールドを除く */
        public IdsCheckResult withFindings(List<IdsFinding> value) {
            put("findings", value);
            return this;
        }

        /** 全体の指摘の数 */
        public Long getTotal() {
            return Json.read(json.get("total"), Json::integer);
        }

        /** {@link #getTotal()} を書く。null ならフィールドを除く */
        public IdsCheckResult withTotal(Long value) {
            put("total", value);
            return this;
        }

        /** 続きの最初の位置。続きがなければ持たない */
        public Long getNextOffset() {
            return Json.read(json.get("next_offset"), Json::integer);
        }

        /** {@link #getNextOffset()} を書く。null ならフィールドを除く */
        public IdsCheckResult withNextOffset(Long value) {
            put("next_offset", value);
            return this;
        }
    }

    /** 仕様の結果 */
    public static final class IdsSpecification extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public IdsSpecification(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static IdsSpecification of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new IdsSpecification(json);
        }

        /** 空のオブジェクトから作る */
        public IdsSpecification() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public IdsSpecification withName(String value) {
            put("name", value);
            return this;
        }

        /** 識別子 */
        public String getIdentifier() {
            return Json.read(json.get("identifier"), Json::string);
        }

        /** {@link #getIdentifier()} を書く。null ならフィールドを除く */
        public IdsSpecification withIdentifier(String value) {
            put("identifier", value);
            return this;
        }

        /** 結果 */
        public String getStatus() {
            return Json.read(json.get("status"), Json::string);
        }

        /** {@link #getStatus()} を書く。null ならフィールドを除く */
        public IdsSpecification withStatus(String value) {
            put("status", value);
            return this;
        }

        /** 適用の条件に合う要素の数 */
        public Long getApplicable() {
            return Json.read(json.get("applicable"), Json::integer);
        }

        /** {@link #getApplicable()} を書く。null ならフィールドを除く */
        public IdsSpecification withApplicable(Long value) {
            put("applicable", value);
            return this;
        }

        /** 要件を満たさない要素の数 */
        public Long getFailed() {
            return Json.read(json.get("failed"), Json::integer);
        }

        /** {@link #getFailed()} を書く。null ならフィールドを除く */
        public IdsSpecification withFailed(Long value) {
            put("failed", value);
            return this;
        }

        /** 確かめられなかった要素の数 */
        public Long getUnsupported() {
            return Json.read(json.get("unsupported"), Json::integer);
        }

        /** {@link #getUnsupported()} を書く。null ならフィールドを除く */
        public IdsSpecification withUnsupported(Long value) {
            put("unsupported", value);
            return this;
        }
    }

    /** 指摘。diagnostic は診断と同じ形で、describe で文にできる */
    public static final class IdsFinding extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public IdsFinding(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static IdsFinding of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new IdsFinding(json);
        }

        /** 空のオブジェクトから作る */
        public IdsFinding() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 仕様の名前 */
        public String getSpecification() {
            return Json.read(json.get("specification"), Json::string);
        }

        /** {@link #getSpecification()} を書く。null ならフィールドを除く */
        public IdsFinding withSpecification(String value) {
            put("specification", value);
            return this;
        }

        /** code・重要度・場所（要素の ID）・値 */
        public Diagnostic getDiagnostic() {
            return Json.read(json.get("diagnostic"), Diagnostic::of);
        }

        /** {@link #getDiagnostic()} を書く。null ならフィールドを除く */
        public IdsFinding withDiagnostic(Diagnostic value) {
            put("diagnostic", value);
            return this;
        }
    }

    /** 開いた IFC を ids_check と同じに照合し、選んだ指摘だけを開いた指摘としてレビューの文書（決定 0218・0219）に足す。足した文書は blobs の file で返す。マイナーバージョン 44 から */
    public static final class ReviewAdoptIdsRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ReviewAdoptIdsRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ReviewAdoptIdsRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ReviewAdoptIdsRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public ReviewAdoptIdsRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "review_adopt_ids");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public ReviewAdoptIdsRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public ReviewAdoptIdsRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public ReviewAdoptIdsRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public ReviewAdoptIdsRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public ReviewAdoptIdsRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public ReviewAdoptIdsRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 文書の名前。open で IFC を開いたもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public ReviewAdoptIdsRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** IDS の入力の名前（zm_push で渡した .ids） */
        public String getIds() {
            return Json.read(json.get("ids"), Json::string);
        }

        /** {@link #getIds()} を書く。null ならフィールドを除く */
        public ReviewAdoptIdsRequest withIds(String value) {
            put("ids", value);
            return this;
        }

        /** EXPRESS の入力の名前（zm_push で渡した .exp）。渡せば、IFC の属性の全体を EXPRESS の名前で照らす。渡さなければ、建物モデルのコンポーネントにある属性だけを照らす */
        public String getExpress() {
            return Json.read(json.get("express"), Json::string);
        }

        /** {@link #getExpress()} を書く。null ならフィールドを除く */
        public ReviewAdoptIdsRequest withExpress(String value) {
            put("express", value);
            return this;
        }

        /** 足す先のレビューの文書の入力の名前（zm_push で渡した JSON）。書かなければ空の文書に足す */
        public String getReview() {
            return Json.read(json.get("review"), Json::string);
        }

        /** {@link #getReview()} を書く。null ならフィールドを除く */
        public ReviewAdoptIdsRequest withReview(String value) {
            put("review", value);
            return this;
        }

        /** 指摘が指す対象の ID。文書になければ、文書の形式とハッシュで足す */
        public String getTarget() {
            return Json.read(json.get("target"), Json::string);
        }

        /** {@link #getTarget()} を書く。null ならフィールドを除く */
        public ReviewAdoptIdsRequest withTarget(String value) {
            put("target", value);
            return this;
        }

        /** 取り込む指摘の番号の列。ids_check の指摘の並びの順で、0 から数える */
        public List<Long> getFindings() {
            return Json.read(json.get("findings"), v0 -> Json.list(v0, Json::integer));
        }

        /** {@link #getFindings()} を書く。null ならフィールドを除く */
        public ReviewAdoptIdsRequest withFindings(List<Long> value) {
            put("findings", value);
            return this;
        }
    }

    /** zm_push で渡した BCF 2.1 か 3.0 の bcfzip を読み、開いた IFC を対象にしたレビューの文書（決定 0214・0220）にする。topic は指摘に、comment はコメントに、viewpoint は 3D の場所に写し、要素の参照のハッシュは建物モデルの要素のハッシュで埋める。文書は blobs の file で返す。マイナーバージョン 45 から */
    public static final class BcfReadRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BcfReadRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BcfReadRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BcfReadRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BcfReadRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "bcf_read");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public BcfReadRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public BcfReadRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public BcfReadRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public BcfReadRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public BcfReadRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public BcfReadRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** BCF が指す建物モデルの文書の名前。open で IFC を開いたもの */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public BcfReadRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** bcfzip の入力の名前（zm_push で渡した .bcf） */
        public String getInput() {
            return Json.read(json.get("input"), Json::string);
        }

        /** {@link #getInput()} を書く。null ならフィールドを除く */
        public BcfReadRequest withInput(String value) {
            put("input", value);
            return this;
        }

        /** レビューの文書の対象の ID */
        public String getTarget() {
            return Json.read(json.get("target"), Json::string);
        }

        /** {@link #getTarget()} を書く。null ならフィールドを除く */
        public BcfReadRequest withTarget(String value) {
            put("target", value);
            return this;
        }

        /** 指摘の状態と BCF の TopicStatus の文字列の対応の表。書かなければ Open・Resolved・Closed。読むとき、表にない文字列は open にし、元の文字列を status_label に残す */
        public List<BcfStatus> getStatuses() {
            return Json.read(json.get("statuses"), v0 -> Json.list(v0, BcfStatus::of));
        }

        /** {@link #getStatuses()} を書く。null ならフィールドを除く */
        public BcfReadRequest withStatuses(List<BcfStatus> value) {
            put("statuses", value);
            return this;
        }
    }

    /** 状態の対応 */
    public static final class BcfStatus extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BcfStatus(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BcfStatus of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BcfStatus(json);
        }

        /** 空のオブジェクトから作る */
        public BcfStatus() {
            super(new LinkedHashMap<String, Object>());
        }

        /** BCF の TopicStatus の文字列 */
        public String getText() {
            return Json.read(json.get("text"), Json::string);
        }

        /** {@link #getText()} を書く。null ならフィールドを除く */
        public BcfStatus withText(String value) {
            put("text", value);
            return this;
        }

        /** 指摘の状態 */
        public String getStatus() {
            return Json.read(json.get("status"), Json::string);
        }

        /** {@link #getStatus()} を書く。null ならフィールドを除く */
        public BcfStatus withStatus(String value) {
            put("status", value);
            return this;
        }
    }

    /**
     * 指摘の状態（決定 0214）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class ReviewStatus {
        private ReviewStatus() {}

        public static final String OPEN = "open";

        public static final String RESOLVED = "resolved";

        public static final String CLOSED = "closed";
    }

    /** 読んだ bcfzip */
    public static final class BcfReadResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BcfReadResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BcfReadResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BcfReadResult(json);
        }

        /** 空のオブジェクトから作る */
        public BcfReadResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** BCF のバージョン */
        public String getVersion() {
            return Json.read(json.get("version"), Json::string);
        }

        /** {@link #getVersion()} を書く。null ならフィールドを除く */
        public BcfReadResult withVersion(String value) {
            put("version", value);
            return this;
        }

        /** 指摘の数 */
        public Long getTopics() {
            return Json.read(json.get("topics"), Json::integer);
        }

        /** {@link #getTopics()} を書く。null ならフィールドを除く */
        public BcfReadResult withTopics(Long value) {
            put("topics", value);
            return this;
        }
    }

    /** zm_push で渡したレビューの文書を、BCF の bcfzip に書く（決定 0214・0220）。バージョンは version で選ぶ（マイナーバージョン 61 から。それまでは 3.0 だけ）。target を対象にした 3D の場所を viewpoint にし、2D の場所と図形は書かずに診断する。original を渡せば、変えていない topic を元のバイト列のまま書き、変えた topic でも写さない要素と知らない要素を保つ。bcfzip は blobs の file で返す。マイナーバージョン 45 から */
    public static final class BcfWriteRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BcfWriteRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BcfWriteRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BcfWriteRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BcfWriteRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "bcf_write");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public BcfWriteRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public BcfWriteRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public BcfWriteRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public BcfWriteRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public BcfWriteRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public BcfWriteRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** レビューの文書の入力の名前（zm_push で渡した JSON） */
        public String getReview() {
            return Json.read(json.get("review"), Json::string);
        }

        /** {@link #getReview()} を書く。null ならフィールドを除く */
        public BcfWriteRequest withReview(String value) {
            put("review", value);
            return this;
        }

        /** viewpoint にする 3D の場所の対象の ID */
        public String getTarget() {
            return Json.read(json.get("target"), Json::string);
        }

        /** {@link #getTarget()} を書く。null ならフィールドを除く */
        public BcfWriteRequest withTarget(String value) {
            put("target", value);
            return this;
        }

        /** 元の bcfzip の入力の名前（zm_push で渡した .bcf）。書かなければ新しく書く */
        public String getOriginal() {
            return Json.read(json.get("original"), Json::string);
        }

        /** {@link #getOriginal()} を書く。null ならフィールドを除く */
        public BcfWriteRequest withOriginal(String value) {
            put("original", value);
            return this;
        }

        /** 指摘の状態と BCF の TopicStatus の文字列の対応の表。書かなければ Open・Resolved・Closed。読むとき、表にない文字列は open にし、元の文字列を status_label に残す */
        public List<BcfStatus> getStatuses() {
            return Json.read(json.get("statuses"), v0 -> Json.list(v0, BcfStatus::of));
        }

        /** {@link #getStatuses()} を書く。null ならフィールドを除く */
        public BcfWriteRequest withStatuses(List<BcfStatus> value) {
            put("statuses", value);
            return this;
        }

        /** 種類のない指摘に書く TopicType */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public BcfWriteRequest withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 作者のない指摘とコメントに書く作者 */
        public String getAuthor() {
            return Json.read(json.get("author"), Json::string);
        }

        /** {@link #getAuthor()} を書く。null ならフィールドを除く */
        public BcfWriteRequest withAuthor(String value) {
            put("author", value);
            return this;
        }

        /** 日時のない指摘とコメントに書く日時（RFC 3339） */
        public String getDate() {
            return Json.read(json.get("date"), Json::string);
        }

        /** {@link #getDate()} を書く。null ならフィールドを除く */
        public BcfWriteRequest withDate(String value) {
            put("date", value);
            return this;
        }

        /** 書く BCF のバージョン。2.1 か 3.0。書かなければ、original のバージョンか 3.0。original と違うバージョンでは書かず、bcf.conversion.unsupported で失敗する。ほかの値は call.value.invalid。マイナーバージョン 61 から */
        public String getVersion() {
            return Json.read(json.get("version"), Json::string);
        }

        /** {@link #getVersion()} を書く。null ならフィールドを除く */
        public BcfWriteRequest withVersion(String value) {
            put("version", value);
            return this;
        }
    }

    /** 書いた bcfzip */
    public static final class BcfWriteResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BcfWriteResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BcfWriteResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BcfWriteResult(json);
        }

        /** 空のオブジェクトから作る */
        public BcfWriteResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 書いた指摘の数 */
        public Long getTopics() {
            return Json.read(json.get("topics"), Json::integer);
        }

        /** {@link #getTopics()} を書く。null ならフィールドを除く */
        public BcfWriteResult withTopics(Long value) {
            put("topics", value);
            return this;
        }
    }

    /** 表の項目 */
    public static final class TableItem extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public TableItem(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static TableItem of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new TableItem(json);
        }

        /** 空のオブジェクトから作る */
        public TableItem() {
            super(new LinkedHashMap<String, Object>());
        }

        /** ID。表のレコードがハンドルを持てば layer/h10・line-type/h14、なければ読んだ順の番号（layer/2）。寸法スタイルは dimension-style/h1A か、寸法スタイルの並びの中の順（dimension-style/0）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156） */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public TableItem withId(String value) {
            put("id", value);
            return this;
        }

        /** 元の名前。翻訳しない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public TableItem withName(String value) {
            put("name", value);
            return this;
        }

        /** 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156） */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public TableItem withHash(String value) {
            put("hash", value);
            return this;
        }
    }

    /** レイヤの表の項目（決定 0162）。マイナーバージョン 22 から、状態とスタイルを持つ */
    public static final class LayerItem extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public LayerItem(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static LayerItem of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new LayerItem(json);
        }

        /** 空のオブジェクトから作る */
        public LayerItem() {
            super(new LinkedHashMap<String, Object>());
        }

        /** ID。表のレコードがハンドルを持てば layer/h10、なければ読んだ順の番号（layer/2）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156） */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public LayerItem withId(String value) {
            put("id", value);
            return this;
        }

        /** 元の名前。翻訳しない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public LayerItem withName(String value) {
            put("name", value);
            return this;
        }

        /** 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156） */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public LayerItem withHash(String value) {
            put("hash", value);
            return this;
        }

        /** ファイルに定義がある。偽なら、要素が名前で指すだけのレイヤで、ほかのフィールドを持たない。マイナーバージョン 22 から */
        public Boolean getDefined() {
            return Json.read(json.get("defined"), Json::bool);
        }

        /** {@link #getDefined()} を書く。null ならフィールドを除く */
        public LayerItem withDefined(Boolean value) {
            put("defined", value);
            return this;
        }

        /** 表示する。マイナーバージョン 22 から */
        public Boolean getVisible() {
            return Json.read(json.get("visible"), Json::bool);
        }

        /** {@link #getVisible()} を書く。null ならフィールドを除く */
        public LayerItem withVisible(Boolean value) {
            put("visible", value);
            return this;
        }

        /** 印刷する。マイナーバージョン 22 から */
        public Boolean getPrintable() {
            return Json.read(json.get("printable"), Json::bool);
        }

        /** {@link #getPrintable()} を書く。null ならフィールドを除く */
        public LayerItem withPrintable(Boolean value) {
            put("printable", value);
            return this;
        }

        /** 編集できる。マイナーバージョン 22 から */
        public Boolean getEditable() {
            return Json.read(json.get("editable"), Json::bool);
        }

        /** {@link #getEditable()} を書く。null ならフィールドを除く */
        public LayerItem withEditable(Boolean value) {
            put("editable", value);
            return this;
        }

        /** 凍結する。マイナーバージョン 22 から */
        public Boolean getFrozen() {
            return Json.read(json.get("frozen"), Json::bool);
        }

        /** {@link #getFrozen()} を書く。null ならフィールドを除く */
        public LayerItem withFrozen(Boolean value) {
            put("frozen", value);
            return this;
        }

        /** 色。inherit を持たない。定義が色を持たなければ書かない。マイナーバージョン 22 から */
        public ColorChange getColor() {
            return Json.read(json.get("color"), ColorChange::of);
        }

        /** {@link #getColor()} を書く。null ならフィールドを除く */
        public LayerItem withColor(ColorChange value) {
            put("color", value);
            return this;
        }

        /** 線種の ID。定義が線種を持たなければ書かない。マイナーバージョン 22 から */
        public String getLineTypeId() {
            return Json.read(json.get("line_type_id"), Json::string);
        }

        /** {@link #getLineTypeId()} を書く。null ならフィールドを除く */
        public LayerItem withLineTypeId(String value) {
            put("line_type_id", value);
            return this;
        }

        /** 線幅。inherit を持たない。定義が線幅を持たなければ書かない。マイナーバージョン 22 から */
        public LineWeightChange getLineWeight() {
            return Json.read(json.get("line_weight"), LineWeightChange::of);
        }

        /** {@link #getLineWeight()} を書く。null ならフィールドを除く */
        public LayerItem withLineWeight(LineWeightChange value) {
            put("line_weight", value);
            return this;
        }
    }

    /** 線種の表の項目（決定 0164）。マイナーバージョン 26 から、定義を持つ */
    public static final class LineTypeItem extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public LineTypeItem(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static LineTypeItem of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new LineTypeItem(json);
        }

        /** 空のオブジェクトから作る */
        public LineTypeItem() {
            super(new LinkedHashMap<String, Object>());
        }

        /** ID。表のレコードがハンドルを持てば line-type/h14、なければ読んだ順の番号（line-type/2）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156） */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public LineTypeItem withId(String value) {
            put("id", value);
            return this;
        }

        /** 元の名前。翻訳しない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public LineTypeItem withName(String value) {
            put("name", value);
            return this;
        }

        /** 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156） */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public LineTypeItem withHash(String value) {
            put("hash", value);
            return this;
        }

        /** ファイルに定義がある。偽なら、要素が名前で指すだけの線種で、ほかのフィールドを持たない。マイナーバージョン 26 から */
        public Boolean getDefined() {
            return Json.read(json.get("defined"), Json::bool);
        }

        /** {@link #getDefined()} を書く。null ならフィールドを除く */
        public LineTypeItem withDefined(Boolean value) {
            put("defined", value);
            return this;
        }

        /** 元の説明。マイナーバージョン 26 から */
        public String getDescription() {
            return Json.read(json.get("description"), Json::string);
        }

        /** {@link #getDescription()} を書く。null ならフィールドを除く */
        public LineTypeItem withDescription(String value) {
            put("description", value);
            return this;
        }

        /** 線と間の長さの列。正は線、負は間、0 は点。空なら実線。長さの単位は paper が決める。マイナーバージョン 26 から */
        public List<Double> getPattern() {
            return Json.read(json.get("pattern"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getPattern()} を書く。null ならフィールドを除く */
        public LineTypeItem withPattern(List<Double> value) {
            put("pattern", value);
            return this;
        }

        /** 列の長さが用紙の mm なら真、文書の単位なら偽。用紙の mm の列は line_type で変えられない。マイナーバージョン 26 から */
        public Boolean getPaper() {
            return Json.read(json.get("paper"), Json::bool);
        }

        /** {@link #getPaper()} を書く。null ならフィールドを除く */
        public LineTypeItem withPaper(Boolean value) {
            put("paper", value);
            return this;
        }

        /** 列の要素に形か文字を添える。添えれば、line_type で列の要素の数を変えられない。マイナーバージョン 26 から */
        public Boolean getMarked() {
            return Json.read(json.get("marked"), Json::bool);
        }

        /** {@link #getMarked()} を書く。null ならフィールドを除く */
        public LineTypeItem withMarked(Boolean value) {
            put("marked", value);
            return this;
        }

        /** 列の要素に添える形と文字（決定 0150・0166）。添えなければ空。マイナーバージョン 28 から */
        public List<LineTypeMark> getMarks() {
            return Json.read(json.get("marks"), v0 -> Json.list(v0, LineTypeMark::of));
        }

        /** {@link #getMarks()} を書く。null ならフィールドを除く */
        public LineTypeItem withMarks(List<LineTypeMark> value) {
            put("marks", value);
            return this;
        }
    }

    /** 寸法スタイルの表の項目（決定 0165）。マイナーバージョン 27 から、端部記号と大きさを持つ */
    public static final class DimensionStyleItem extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DimensionStyleItem(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DimensionStyleItem of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DimensionStyleItem(json);
        }

        /** 空のオブジェクトから作る */
        public DimensionStyleItem() {
            super(new LinkedHashMap<String, Object>());
        }

        /** ID。寸法スタイルのレコードがハンドルを持てば dimension-style/h1A、なければ寸法スタイルの並びの中の順（dimension-style/0）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156） */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public DimensionStyleItem withId(String value) {
            put("id", value);
            return this;
        }

        /** 元の名前。翻訳しない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public DimensionStyleItem withName(String value) {
            put("name", value);
            return this;
        }

        /** 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156） */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public DimensionStyleItem withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 寸法線の 1 本目と 2 本目の補助線の側の端部記号の、ブロックの名前。空の名前は既定の矢印。マイナーバージョン 27 から */
        public List<String> getEnds() {
            return Json.read(json.get("ends"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getEnds()} を書く。null ならフィールドを除く */
        public DimensionStyleItem withEnds(List<String> value) {
            put("ends", value);
            return this;
        }

        /** 引出線の端部記号の、ブロックの名前。空の名前は既定の矢印。マイナーバージョン 27 から */
        public String getLeader() {
            return Json.read(json.get("leader"), Json::string);
        }

        /** {@link #getLeader()} を書く。null ならフィールドを除く */
        public DimensionStyleItem withLeader(String value) {
            put("leader", value);
            return this;
        }

        /** 端部記号の大きさ。文書の単位で、scale を掛ける前の値。マイナーバージョン 27 から */
        public Double getSize() {
            return Json.read(json.get("size"), Json::number);
        }

        /** {@link #getSize()} を書く。null ならフィールドを除く */
        public DimensionStyleItem withSize(Double value) {
            put("size", value);
            return this;
        }

        /** 端部記号の代わりに描く斜線の大きさ。0 なら斜線を描かない。マイナーバージョン 27 から */
        public Double getTick() {
            return Json.read(json.get("tick"), Json::number);
        }

        /** {@link #getTick()} を書く。null ならフィールドを除く */
        public DimensionStyleItem withTick(Double value) {
            put("tick", value);
            return this;
        }

        /** 大きさに掛ける倍率。0 はビューの縮尺から決める。マイナーバージョン 27 から */
        public Double getScale() {
            return Json.read(json.get("scale"), Json::number);
        }

        /** {@link #getScale()} を書く。null ならフィールドを除く */
        public DimensionStyleItem withScale(Double value) {
            put("scale", value);
            return this;
        }
    }

    /** 線種の列の要素に添える形か文字（決定 0150・0166）。要素の始まりに、線の向きとずれで置く。マイナーバージョン 28 から */
    public static final class LineTypeMark extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public LineTypeMark(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static LineTypeMark of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new LineTypeMark(json);
        }

        /** 空のオブジェクトから作る */
        public LineTypeMark() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 添える列の要素の番号（pattern の添字） */
        public Long getIndex() {
            return Json.read(json.get("index"), Json::integer);
        }

        /** {@link #getIndex()} を書く。null ならフィールドを除く */
        public LineTypeMark withIndex(Long value) {
            put("index", value);
            return this;
        }

        /** 形（shape）か文字（text） */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public LineTypeMark withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 形の形のファイル。元の形式が指す文字スタイルがなければ書かない */
        public Font getFont() {
            return Json.read(json.get("font"), Font::of);
        }

        /** {@link #getFont()} を書く。null ならフィールドを除く */
        public LineTypeMark withFont(Font value) {
            put("font", value);
            return this;
        }

        /** 形の番号 */
        public Long getNumber() {
            return Json.read(json.get("number"), Json::integer);
        }

        /** {@link #getNumber()} を書く。null ならフィールドを除く */
        public LineTypeMark withNumber(Long value) {
            put("number", value);
            return this;
        }

        /** 文字の文字列 */
        public String getText() {
            return Json.read(json.get("text"), Json::string);
        }

        /** {@link #getText()} を書く。null ならフィールドを除く */
        public LineTypeMark withText(String value) {
            put("text", value);
            return this;
        }

        /** 文字の文字スタイルの元の名前。元の形式が指す文字スタイルがなければ書かない */
        public String getStyle() {
            return Json.read(json.get("style"), Json::string);
        }

        /** {@link #getStyle()} を書く。null ならフィールドを除く */
        public LineTypeMark withStyle(String value) {
            put("style", value);
            return this;
        }

        /** 文字の文字スタイルの ID。tables の text_styles の ID で、名前で引いたもの（大文字と小文字を区別せず、同じ名前があれば先の項目） */
        public String getStyleId() {
            return Json.read(json.get("style_id"), Json::string);
        }

        /** {@link #getStyleId()} を書く。null ならフィールドを除く */
        public LineTypeMark withStyleId(String value) {
            put("style_id", value);
            return this;
        }

        /** 文字の高さ。文字スタイルが決まった高さを持てば、それに scale を掛けたもの。持たなければ scale。単位は pattern と同じ */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public LineTypeMark withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 倍率。文字なら、文字スタイルの高さへの倍率 */
        public Double getScale() {
            return Json.read(json.get("scale"), Json::number);
        }

        /** {@link #getScale()} を書く。null ならフィールドを除く */
        public LineTypeMark withScale(Double value) {
            put("scale", value);
            return this;
        }

        /** 回転（度、反時計回り） */
        public Double getRotation() {
            return Json.read(json.get("rotation"), Json::number);
        }

        /** {@link #getRotation()} を書く。null ならフィールドを除く */
        public LineTypeMark withRotation(Double value) {
            put("rotation", value);
            return this;
        }

        /** 回転の基準 */
        public String getRotationBasis() {
            return Json.read(json.get("rotation_basis"), Json::string);
        }

        /** {@link #getRotationBasis()} を書く。null ならフィールドを除く */
        public LineTypeMark withRotationBasis(String value) {
            put("rotation_basis", value);
            return this;
        }

        /** 置く位置のずれ（x・y）。線の向きを x とする。単位は pattern と同じ */
        public List<Double> getOffset() {
            return Json.read(json.get("offset"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public LineTypeMark withOffset(List<Double> value) {
            put("offset", value);
            return this;
        }
    }

    /**
     * 線種に添えるものの種類。shape は形のファイルの形、text は文字
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class LineTypeMarkKind {
        private LineTypeMarkKind() {}

        public static final String SHAPE = "shape";

        public static final String TEXT = "text";
    }

    /**
     * 回転の基準。relative は線の向きから、absolute は文書の x 軸から測る。upright は線の向きから測り、文字が逆さに見えるなら半回転する
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class MarkRotation {
        private MarkRotation() {}

        public static final String RELATIVE = "relative";

        public static final String ABSOLUTE = "absolute";

        public static final String UPRIGHT = "upright";
    }

    /** 文字スタイルの表の項目（決定 0158）。フォントと縦書きは、この文字スタイルを指す文字に効く。高さ・幅の倍率・傾き・裏返し・上下反転は、新しく作る文字の既定の値で、今の文字はそれぞれの値を持つ。マイナーバージョン 20 から */
    public static final class TextStyleItem extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public TextStyleItem(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static TextStyleItem of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new TextStyleItem(json);
        }

        /** 空のオブジェクトから作る */
        public TextStyleItem() {
            super(new LinkedHashMap<String, Object>());
        }

        /** ID。表のレコードがハンドルを持てば text-style/h11、なければ文字スタイルの並びの中の順（text-style/0）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156） */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public TextStyleItem withId(String value) {
            put("id", value);
            return this;
        }

        /** 元の名前。翻訳しない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public TextStyleItem withName(String value) {
            put("name", value);
            return this;
        }

        /** 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156） */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public TextStyleItem withHash(String value) {
            put("hash", value);
            return this;
        }

        /** ファイルに定義がある。偽なら、ほかのフィールドを持たない */
        public Boolean getDefined() {
            return Json.read(json.get("defined"), Json::bool);
        }

        /** {@link #getDefined()} を書く。null ならフィールドを除く */
        public TextStyleItem withDefined(Boolean value) {
            put("defined", value);
            return this;
        }

        /** 主のフォント。ファイルが決めていなければ書かない */
        public Font getFont() {
            return Json.read(json.get("font"), Font::of);
        }

        /** {@link #getFont()} を書く。null ならフィールドを除く */
        public TextStyleItem withFont(Font value) {
            put("font", value);
            return this;
        }

        /** 大きいフォント（漢字などの形のファイル）。なければ書かない */
        public Font getBigFont() {
            return Json.read(json.get("big_font"), Font::of);
        }

        /** {@link #getBigFont()} を書く。null ならフィールドを除く */
        public TextStyleItem withBigFont(Font value) {
            put("big_font", value);
            return this;
        }

        /** 決まった高さ。文書の単位。決めなければ書かない */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public TextStyleItem withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 幅の倍率 */
        public Double getWidth() {
            return Json.read(json.get("width"), Json::number);
        }

        /** {@link #getWidth()} を書く。null ならフィールドを除く */
        public TextStyleItem withWidth(Double value) {
            put("width", value);
            return this;
        }

        /** 傾き（度） */
        public Double getOblique() {
            return Json.read(json.get("oblique"), Json::number);
        }

        /** {@link #getOblique()} を書く。null ならフィールドを除く */
        public TextStyleItem withOblique(Double value) {
            put("oblique", value);
            return this;
        }

        /** 左右を裏返す */
        public Boolean getBackward() {
            return Json.read(json.get("backward"), Json::bool);
        }

        /** {@link #getBackward()} を書く。null ならフィールドを除く */
        public TextStyleItem withBackward(Boolean value) {
            put("backward", value);
            return this;
        }

        /** 上下を反転する */
        public Boolean getUpsideDown() {
            return Json.read(json.get("upside_down"), Json::bool);
        }

        /** {@link #getUpsideDown()} を書く。null ならフィールドを除く */
        public TextStyleItem withUpsideDown(Boolean value) {
            put("upside_down", value);
            return this;
        }

        /** 縦書き */
        public Boolean getVertical() {
            return Json.read(json.get("vertical"), Json::bool);
        }

        /** {@link #getVertical()} を書く。null ならフィールドを除く */
        public TextStyleItem withVertical(Boolean value) {
            put("vertical", value);
            return this;
        }
    }

    /** フォントの指定。取得と字形の評価は使い手が行う */
    public static final class Font extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Font(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Font of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Font(json);
        }

        /** 空のオブジェクトから作る */
        public Font() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の名前。形のファイルならファイルの名前、名前で指すフォントなら書体の名前。翻訳しない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public Font withName(String value) {
            put("name", value);
            return this;
        }

        /** 種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public Font withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 太字。名前で指すフォントだけ */
        public Boolean getBold() {
            return Json.read(json.get("bold"), Json::bool);
        }

        /** {@link #getBold()} を書く。null ならフィールドを除く */
        public Font withBold(Boolean value) {
            put("bold", value);
            return this;
        }

        /** 斜体。名前で指すフォントだけ */
        public Boolean getItalic() {
            return Json.read(json.get("italic"), Json::bool);
        }

        /** {@link #getItalic()} を書く。null ならフィールドを除く */
        public Font withItalic(Boolean value) {
            put("italic", value);
            return this;
        }

        /** 文字集合の番号（128 は Shift_JIS）。名前で指すフォントで、元の形式が決めていれば */
        public Long getCharset() {
            return Json.read(json.get("charset"), Json::integer);
        }

        /** {@link #getCharset()} を書く。null ならフィールドを除く */
        public Font withCharset(Long value) {
            put("charset", value);
            return this;
        }

        /** ピッチと系統の番号。名前で指すフォントで、元の形式が決めていれば */
        public Long getPitch() {
            return Json.read(json.get("pitch"), Json::integer);
        }

        /** {@link #getPitch()} を書く。null ならフィールドを除く */
        public Font withPitch(Long value) {
            put("pitch", value);
            return this;
        }
    }

    /**
     * フォントの種類。shape は形のファイル（SHX など）、named は名前で指すフォント（TrueType など）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class FontKind {
        private FontKind() {}

        public static final String SHAPE = "shape";

        public static final String NAMED = "named";
    }

    /** 要素の出所。L1 のレコードの番号かバイト範囲（決定 0008）と、形式が持つキー（決定 0156）。ファイルから読んでいない要素は、レコードの番号もバイト範囲も持たない */
    public static final class Source extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Source(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Source of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Source(json);
        }

        /** 空のオブジェクトから作る */
        public Source() {
            super(new LinkedHashMap<String, Object>());
        }

        /** L1 のレコードの番号 */
        public Long getRecord() {
            return Json.read(json.get("record"), Json::integer);
        }

        /** {@link #getRecord()} を書く。null ならフィールドを除く */
        public Source withRecord(Long value) {
            put("record", value);
            return this;
        }

        /** L1 のバイト範囲 */
        public ByteRange getBytes() {
            return Json.read(json.get("bytes"), ByteRange::of);
        }

        /** {@link #getBytes()} を書く。null ならフィールドを除く */
        public Source withBytes(ByteRange value) {
            put("bytes", value);
            return this;
        }

        /** AutoCAD の系統のハンドル。大文字の 16 進。書き戻しても変わらない */
        public String getHandle() {
            return Json.read(json.get("handle"), Json::string);
        }

        /** {@link #getHandle()} を書く。null ならフィールドを除く */
        public Source withHandle(String value) {
            put("handle", value);
            return this;
        }

        /** SXF のインスタンスの番号（#n の n）。10 進の文字列。マイナーバージョン 6 から */
        public String getInstance() {
            return Json.read(json.get("instance"), Json::string);
        }

        /** {@link #getInstance()} を書く。null ならフィールドを除く */
        public Source withInstance(String value) {
            put("instance", value);
            return this;
        }
    }

    /** 応答。失敗したときも同じ形で、result を持たない */
    public static final class Response extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Response(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Response of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Response(json);
        }

        /** メッセージのスキーマのメジャーバージョン */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public Response withV(Long value) {
            put("v", value);
            return this;
        }

        /** 診断。入力の順 */
        public List<Diagnostic> getDiagnostics() {
            return Json.read(json.get("diagnostics"), v0 -> Json.list(v0, Diagnostic::of));
        }

        /** {@link #getDiagnostics()} を書く。null ならフィールドを除く */
        public Response withDiagnostics(List<Diagnostic> value) {
            put("diagnostics", value);
            return this;
        }

        /** バイナリの結果。take で取り出す。次の call で捨てる */
        public List<Blob> getBlobs() {
            return Json.read(json.get("blobs"), v0 -> Json.list(v0, Blob::of));
        }

        /** {@link #getBlobs()} を書く。null ならフィールドを除く */
        public Response withBlobs(List<Blob> value) {
            put("blobs", value);
            return this;
        }

        /** op ごとの結果（{@code <op>_result} の形の JSON のオブジェクト）。失敗したときは null */
        public Map<String, Object> getResult() {
            return Json.object(json.get("result"));
        }

        /**
         * op ごとの結果を、その op の結果の型で読む（例: {@code response.result(OpenResult::of)}）
         *
         * 失敗したときは null
         */
        public <T> T result(java.util.function.Function<Object, T> read) {
            return Json.read(json.get("result"), read);
        }
    }

    /** 診断。人向けの文は持たず、文は describe で組み立てる（決定 0009） */
    public static final class Diagnostic extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Diagnostic(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Diagnostic of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Diagnostic(json);
        }

        /** 空のオブジェクトから作る */
        public Diagnostic() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 変わらない名前（budget.records.exceeded など）。catalog/codes.toml にある */
        public String getCode() {
            return Json.read(json.get("code"), Json::string);
        }

        /** {@link #getCode()} を書く。null ならフィールドを除く */
        public Diagnostic withCode(String value) {
            put("code", value);
            return this;
        }

        /** 重さ。code ごとに決まる */
        public String getSeverity() {
            return Json.read(json.get("severity"), Json::string);
        }

        /** {@link #getSeverity()} を書く。null ならフィールドを除く */
        public Diagnostic withSeverity(String value) {
            put("severity", value);
            return this;
        }

        /** 変換の結果の段。code ごとに決まる。変換の結果を表さない code では持たない */
        public String getFidelity() {
            return Json.read(json.get("fidelity"), Json::string);
        }

        /** {@link #getFidelity()} を書く。null ならフィールドを除く */
        public Diagnostic withFidelity(String value) {
            put("fidelity", value);
            return this;
        }

        /** まとめた件数 */
        public Long getCount() {
            return Json.read(json.get("count"), Json::integer);
        }

        /** {@link #getCount()} を書く。null ならフィールドを除く */
        public Diagnostic withCount(Long value) {
            put("count", value);
            return this;
        }

        /** 場所。入力の順に先頭の数件 */
        public List<Place> getAt() {
            return Json.read(json.get("at"), v0 -> Json.list(v0, Place::of));
        }

        /** {@link #getAt()} を書く。null ならフィールドを除く */
        public Diagnostic withAt(List<Place> value) {
            put("at", value);
            return this;
        }

        /** 仕様の節 */
        public Cite getCite() {
            return Json.read(json.get("cite"), Cite::of);
        }

        /** {@link #getCite()} を書く。null ならフィールドを除く */
        public Diagnostic withCite(Cite value) {
            put("cite", value);
            return this;
        }

        /** 文に差し込む値。名前と型は code ごとに台帳が決める。2^53 − 1 を超える整数は文字列にする */
        public Map<String, Object> getParams() {
            return Json.read(json.get("params"), v0 -> Json.map(v0, Json::value));
        }

        /** {@link #getParams()} を書く。null ならフィールドを除く */
        public Diagnostic withParams(Map<String, Object> value) {
            put("params", value);
            return this;
        }
    }

    /**
     * 診断の重さ（決定 0009）。info は何も失っていない、warning は結果を使える、error は失敗した
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class Severity {
        private Severity() {}

        public static final String INFO = "info";

        public static final String WARNING = "warning";

        public static final String ERROR = "error";
    }

    /**
     * 変換の結果の段のうち、`native` 以外のもの（決定 0009）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class Fidelity {
        private Fidelity() {}

        public static final String EQUIVALENT = "equivalent";

        public static final String APPROXIMATED = "approximated";

        public static final String DRAWN = "drawn";

        public static final String DROPPED = "dropped";
    }

    /** 診断の場所。ID と、L1 のレコード・バイト範囲（決定 0008 の出所） */
    public static final class Place extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Place(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Place of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Place(json);
        }

        /** 空のオブジェクトから作る */
        public Place() {
            super(new LinkedHashMap<String, Object>());
        }

        /** ID */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public Place withId(String value) {
            put("id", value);
            return this;
        }

        /** L1 のレコードの番号 */
        public Long getRecord() {
            return Json.read(json.get("record"), Json::integer);
        }

        /** {@link #getRecord()} を書く。null ならフィールドを除く */
        public Place withRecord(Long value) {
            put("record", value);
            return this;
        }

        /** L1 のバイト範囲 */
        public ByteRange getBytes() {
            return Json.read(json.get("bytes"), ByteRange::of);
        }

        /** {@link #getBytes()} を書く。null ならフィールドを除く */
        public Place withBytes(ByteRange value) {
            put("bytes", value);
            return this;
        }
    }

    /** バイト範囲（start から end の手前まで） */
    public static final class ByteRange extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public ByteRange(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static ByteRange of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new ByteRange(json);
        }

        /** 空のオブジェクトから作る */
        public ByteRange() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 先頭の位置 */
        public Long getStart() {
            return Json.read(json.get("start"), Json::integer);
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public ByteRange withStart(Long value) {
            put("start", value);
            return this;
        }

        /** 終わりの位置（含まない） */
        public Long getEnd() {
            return Json.read(json.get("end"), Json::integer);
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public ByteRange withEnd(Long value) {
            put("end", value);
            return this;
        }
    }

    /** 仕様の節。仕様の本文は写さない */
    public static final class Cite extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Cite(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Cite of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Cite(json);
        }

        /** 空のオブジェクトから作る */
        public Cite() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 仕様の一覧での名前 */
        public String getSpec() {
            return Json.read(json.get("spec"), Json::string);
        }

        /** {@link #getSpec()} を書く。null ならフィールドを除く */
        public Cite withSpec(String value) {
            put("spec", value);
            return this;
        }

        /** 節 */
        public String getSection() {
            return Json.read(json.get("section"), Json::string);
        }

        /** {@link #getSection()} を書く。null ならフィールドを除く */
        public Cite withSection(String value) {
            put("section", value);
            return this;
        }
    }

    /** バイナリの結果 */
    public static final class Blob extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Blob(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Blob of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Blob(json);
        }

        /** 空のオブジェクトから作る */
        public Blob() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 番号。zm_take に渡す */
        public Long getId() {
            return Json.read(json.get("id"), Json::integer);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public Blob withId(Long value) {
            put("id", value);
            return this;
        }

        /** 種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public Blob withKind(String value) {
            put("kind", value);
            return this;
        }

        /** バイト数 */
        public Long getSize() {
            return Json.read(json.get("size"), Json::integer);
        }

        /** {@link #getSize()} を書く。null ならフィールドを除く */
        public Blob withSize(Long value) {
            put("size", value);
            return this;
        }
    }

    /**
     * バイナリの結果の種類。file は書き出したファイル、image は描いた画像、scene は 2D のシーン（schema/scene.toml の配置、決定 0137・0172）、scene3d は 3D のシーン（schema/scene3d.toml の配置）、arrow は表（Arrow の IPC ストリーム。ネイティブでは zm_take_arrow でも取り出せる）、drawing は図面モデルのバイナリ（schema/drawing.toml の配置、決定 0247。マイナーバージョン 60 から）、tsv は表（UTF-8 の TSV。1 行目が列のキーで、タブ・改行・バックスラッシュをエスケープする。マイナーバージョン 118 から）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class BlobKind {
        private BlobKind() {}

        public static final String FILE = "file";

        public static final String IMAGE = "image";

        public static final String SCENE = "scene";

        public static final String ARROW = "arrow";

        public static final String DRAWING = "drawing";

        public static final String SCENE3D = "scene3d";

        public static final String TSV = "tsv";
    }

    /**
     * 表形式の結果の返し方。省略または json は応答の JSON に配列で返す。arrow は blobs に kind が arrow の blob（Arrow IPC ストリーム。ネイティブでは zm_take_arrow で C Stream Interface としても取り出せる）を返し、tsv は kind が tsv の UTF-8 の TSV を返す。マイナーバージョン 118 から
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class TableFormat {
        private TableFormat() {}

        public static final String JSON = "json";

        public static final String ARROW = "arrow";

        public static final String TSV = "tsv";
    }

    /** tables で format に arrow または tsv を指定したときの、表ごとの blob 番号。layers・line_types・dimension_styles・text_styles・symbols の順に登録する。マイナーバージョン 118 から */
    public static final class TableBlobs extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public TableBlobs(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static TableBlobs of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new TableBlobs(json);
        }

        /** 空のオブジェクトから作る */
        public TableBlobs() {
            super(new LinkedHashMap<String, Object>());
        }

        /** レイヤの表の blob 番号 */
        public Long getLayers() {
            return Json.read(json.get("layers"), Json::integer);
        }

        /** {@link #getLayers()} を書く。null ならフィールドを除く */
        public TableBlobs withLayers(Long value) {
            put("layers", value);
            return this;
        }

        /** 線種の表の blob 番号 */
        public Long getLineTypes() {
            return Json.read(json.get("line_types"), Json::integer);
        }

        /** {@link #getLineTypes()} を書く。null ならフィールドを除く */
        public TableBlobs withLineTypes(Long value) {
            put("line_types", value);
            return this;
        }

        /** 寸法スタイルの表の blob 番号 */
        public Long getDimensionStyles() {
            return Json.read(json.get("dimension_styles"), Json::integer);
        }

        /** {@link #getDimensionStyles()} を書く。null ならフィールドを除く */
        public TableBlobs withDimensionStyles(Long value) {
            put("dimension_styles", value);
            return this;
        }

        /** 文字スタイルの表の blob 番号 */
        public Long getTextStyles() {
            return Json.read(json.get("text_styles"), Json::integer);
        }

        /** {@link #getTextStyles()} を書く。null ならフィールドを除く */
        public TableBlobs withTextStyles(Long value) {
            put("text_styles", value);
            return this;
        }

        /** 記号の定義の表の blob 番号 */
        public Long getSymbols() {
            return Json.read(json.get("symbols"), Json::integer);
        }

        /** {@link #getSymbols()} を書く。null ならフィールドを除く */
        public TableBlobs withSymbols(Long value) {
            put("symbols", value);
            return this;
        }
    }

    /** zm_session_new に渡す設定。渡さなければ既定の設定 */
    public static final class SessionOptions extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public SessionOptions(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static SessionOptions of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new SessionOptions(json);
        }

        /** 空のオブジェクトから作る */
        public SessionOptions() {
            super(new LinkedHashMap<String, Object>());
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public SessionOptions withV(Long value) {
            put("v", value);
            return this;
        }

        /** 実行の形態。書かなければ、ネイティブのライブラリでは `native`、wasm のモジュールでは `wasm`（決定 0013） */
        public String getEngine() {
            return Json.read(json.get("engine"), Json::string);
        }

        /** {@link #getEngine()} を書く。null ならフィールドを除く */
        public SessionOptions withEngine(String value) {
            put("engine", value);
            return this;
        }

        /** engine が `process` のときの、子プロセスにする CLI（zumen）の実行ファイルのパス。書かなければ、ライブラリと同じフォルダーの zumen を使う（決定 0013・0200） */
        public String getProcessPath() {
            return Json.read(json.get("process_path"), Json::string);
        }

        /** {@link #getProcessPath()} を書く。null ならフィールドを除く */
        public SessionOptions withProcessPath(String value) {
            put("process_path", value);
            return this;
        }
    }

    /**
     * 実行の形態（決定 0013）。`native` はプロセスの中でコアを動かす、`process` は子プロセスの CLI に送る、`wasm` は wasm のモジュールで動かす
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class Engine {
        private Engine() {}

        public static final String NATIVE = "native";

        public static final String PROCESS = "process";

        public static final String WASM = "wasm";
    }

    /** 線形（決定 0230）の上の所を、追加距離か測点の表記から求め、点・方向角・高さ・勾配を返す。線形は、要求に書く（alignment）か、open で開いた J-LandXML・IFC4.3・SIMA の文書（doc）の線形を id で指す。distances・stations・interval の所を、この順に並べて返す。求められない所は、理由を診断して除く。doc を渡せば、文書の線形と地表面の要約も返す。図面・BIM・土木地理・点群のモジュールに置く（決定 0253）。マイナーバージョン 46 から（doc と id はマイナーバージョン 47 から） */
    public static final class CivilRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public CivilRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "civil");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public CivilRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public CivilRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public CivilRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public CivilRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public CivilRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** doc の座標点・高さ基準と、選んだ線形の IP・地盤縦断・片勾配・横断の値を返す。複数の線形があれば id が必要。省略は false。マイナーバージョン 87 から */
        public Boolean getDetails() {
            return Json.read(json.get("details"), Json::bool);
        }

        /** {@link #getDetails()} を書く。null ならフィールドを除く */
        public CivilRequest withDetails(Boolean value) {
            put("details", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public CivilRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 線形。doc と一緒には書かない */
        public CivilAlignment getAlignment() {
            return Json.read(json.get("alignment"), CivilAlignment::of);
        }

        /** {@link #getAlignment()} を書く。null ならフィールドを除く */
        public CivilRequest withAlignment(CivilAlignment value) {
            put("alignment", value);
            return this;
        }

        /** open で開いた J-LandXML・IFC4.3・SIMA の文書の名前。マイナーバージョン 47 から */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public CivilRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** doc の線形の ID。文書に線形が 1 つなら書かなくてよい。マイナーバージョン 47 から */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public CivilRequest withId(String value) {
            put("id", value);
            return this;
        }

        /** 追加距離（メートル）の列 */
        public List<Double> getDistances() {
            return Json.read(json.get("distances"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getDistances()} を書く。null ならフィールドを除く */
        public CivilRequest withDistances(List<Double> value) {
            put("distances", value);
            return this;
        }

        /** 測点の表記（No.12+5.000・No.12+5・No.12）の列。測点の不連続のために同じ値が何か所にもあれば、最初の所にして診断する */
        public List<String> getStations() {
            return Json.read(json.get("stations"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getStations()} を書く。null ならフィールドを除く */
        public CivilRequest withStations(List<String> value) {
            put("stations", value);
            return this;
        }

        /** 線形の初めから終わりまで、この間隔（メートル）ごとの所を足す。終わりの所も足す */
        public Double getInterval() {
            return Json.read(json.get("interval"), Json::number);
        }

        /** {@link #getInterval()} を書く。null ならフィールドを除く */
        public CivilRequest withInterval(Double value) {
            put("interval", value);
            return this;
        }

        /** 測点の間隔（メートル）。書かなければ 20 */
        public Double getPitch() {
            return Json.read(json.get("pitch"), Json::number);
        }

        /** {@link #getPitch()} を書く。null ならフィールドを除く */
        public CivilRequest withPitch(Double value) {
            put("pitch", value);
            return this;
        }

        /** 測点の表記の端数の小数の桁数。書かなければ 3 */
        public Long getDigits() {
            return Json.read(json.get("digits"), Json::integer);
        }

        /** {@link #getDigits()} を書く。null ならフィールドを除く */
        public CivilRequest withDigits(Long value) {
            put("digits", value);
            return this;
        }
    }

    /** 線形。点は地図の空間（北と東、メートル）に置き、方向角は北から時計回りのラジアンにする。半径は、右へ曲がるものを正にする（決定 0230） */
    public static final class CivilAlignment extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilAlignment(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilAlignment of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilAlignment(json);
        }

        /** 空のオブジェクトから作る */
        public CivilAlignment() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 平面線形の区間。線形の初めから順に並べる */
        public List<CivilHorizontal> getHorizontal() {
            return Json.read(json.get("horizontal"), v0 -> Json.list(v0, CivilHorizontal::of));
        }

        /** {@link #getHorizontal()} を書く。null ならフィールドを除く */
        public CivilAlignment withHorizontal(List<CivilHorizontal> value) {
            put("horizontal", value);
            return this;
        }

        /** 縦断線形の区間。書かなければ高さを返さない */
        public List<CivilVertical> getVertical() {
            return Json.read(json.get("vertical"), v0 -> Json.list(v0, CivilVertical::of));
        }

        /** {@link #getVertical()} を書く。null ならフィールドを除く */
        public CivilAlignment withVertical(List<CivilVertical> value) {
            put("vertical", value);
            return this;
        }

        /** 線形の初めの測点の値（メートル）。書かなければ 0 */
        public Double getStartStation() {
            return Json.read(json.get("start_station"), Json::number);
        }

        /** {@link #getStartStation()} を書く。null ならフィールドを除く */
        public CivilAlignment withStartStation(Double value) {
            put("start_station", value);
            return this;
        }

        /** 測点の不連続。追加距離の順に並べる */
        public List<CivilStationBreak> getBreaks() {
            return Json.read(json.get("breaks"), v0 -> Json.list(v0, CivilStationBreak::of));
        }

        /** {@link #getBreaks()} を書く。null ならフィールドを除く */
        public CivilAlignment withBreaks(List<CivilStationBreak> value) {
            put("breaks", value);
            return this;
        }
    }

    /** 平面線形の区間 */
    public static final class CivilHorizontal extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilHorizontal(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilHorizontal of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilHorizontal(json);
        }

        /** 空のオブジェクトから作る */
        public CivilHorizontal() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 区間の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public CivilHorizontal withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 初めの点の北（メートル） */
        public Double getNorthing() {
            return Json.read(json.get("northing"), Json::number);
        }

        /** {@link #getNorthing()} を書く。null ならフィールドを除く */
        public CivilHorizontal withNorthing(Double value) {
            put("northing", value);
            return this;
        }

        /** 初めの点の東（メートル） */
        public Double getEasting() {
            return Json.read(json.get("easting"), Json::number);
        }

        /** {@link #getEasting()} を書く。null ならフィールドを除く */
        public CivilHorizontal withEasting(Double value) {
            put("easting", value);
            return this;
        }

        /** 初めの方向角（北から時計回りのラジアン） */
        public Double getDirection() {
            return Json.read(json.get("direction"), Json::number);
        }

        /** {@link #getDirection()} を書く。null ならフィールドを除く */
        public CivilHorizontal withDirection(Double value) {
            put("direction", value);
            return this;
        }

        /** 長さ（メートル） */
        public Double getLength() {
            return Json.read(json.get("length"), Json::number);
        }

        /** {@link #getLength()} を書く。null ならフィールドを除く */
        public CivilHorizontal withLength(Double value) {
            put("length", value);
            return this;
        }

        /** 円弧の半径（メートル）。arc に書く */
        public Double getRadius() {
            return Json.read(json.get("radius"), Json::number);
        }

        /** {@link #getRadius()} を書く。null ならフィールドを除く */
        public CivilHorizontal withRadius(Double value) {
            put("radius", value);
            return this;
        }

        /** 緩和曲線の初めの半径（メートル）。直線の側は書かない */
        public Double getStartRadius() {
            return Json.read(json.get("start_radius"), Json::number);
        }

        /** {@link #getStartRadius()} を書く。null ならフィールドを除く */
        public CivilHorizontal withStartRadius(Double value) {
            put("start_radius", value);
            return this;
        }

        /** 緩和曲線の終わりの半径（メートル）。直線の側は書かない */
        public Double getEndRadius() {
            return Json.read(json.get("end_radius"), Json::number);
        }

        /** {@link #getEndRadius()} を書く。null ならフィールドを除く */
        public CivilHorizontal withEndRadius(Double value) {
            put("end_radius", value);
            return this;
        }

        /** 緩和曲線の種類。transition に書き、書かなければ clothoid */
        public String getCurve() {
            return Json.read(json.get("curve"), Json::string);
        }

        /** {@link #getCurve()} を書く。null ならフィールドを除く */
        public CivilHorizontal withCurve(String value) {
            put("curve", value);
            return this;
        }
    }

    /** 縦断線形の区間 */
    public static final class CivilVertical extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilVertical(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilVertical of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilVertical(json);
        }

        /** 空のオブジェクトから作る */
        public CivilVertical() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 区間の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public CivilVertical withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 初めの追加距離（メートル） */
        public Double getStartDistance() {
            return Json.read(json.get("start_distance"), Json::number);
        }

        /** {@link #getStartDistance()} を書く。null ならフィールドを除く */
        public CivilVertical withStartDistance(Double value) {
            put("start_distance", value);
            return this;
        }

        /** 初めの高さ（メートル） */
        public Double getStartHeight() {
            return Json.read(json.get("start_height"), Json::number);
        }

        /** {@link #getStartHeight()} を書く。null ならフィールドを除く */
        public CivilVertical withStartHeight(Double value) {
            put("start_height", value);
            return this;
        }

        /** 初めの勾配（高さ ÷ 平面の距離） */
        public Double getStartGradient() {
            return Json.read(json.get("start_gradient"), Json::number);
        }

        /** {@link #getStartGradient()} を書く。null ならフィールドを除く */
        public CivilVertical withStartGradient(Double value) {
            put("start_gradient", value);
            return this;
        }

        /** 平面の距離での長さ（メートル） */
        public Double getLength() {
            return Json.read(json.get("length"), Json::number);
        }

        /** {@link #getLength()} を書く。null ならフィールドを除く */
        public CivilVertical withLength(Double value) {
            put("length", value);
            return this;
        }

        /** 放物線の終わりの勾配。parabola に書く */
        public Double getEndGradient() {
            return Json.read(json.get("end_gradient"), Json::number);
        }

        /** {@link #getEndGradient()} を書く。null ならフィールドを除く */
        public CivilVertical withEndGradient(Double value) {
            put("end_gradient", value);
            return this;
        }

        /** 円弧の半径（メートル）。上に凸のものを正にする。circular_arc に書く */
        public Double getRadius() {
            return Json.read(json.get("radius"), Json::number);
        }

        /** {@link #getRadius()} を書く。null ならフィールドを除く */
        public CivilVertical withRadius(Double value) {
            put("radius", value);
            return this;
        }
    }

    /**
     * 平面線形の区間の種類。直線・円弧・緩和曲線
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class CivilHorizontalKind {
        private CivilHorizontalKind() {}

        public static final String LINE = "line";

        public static final String ARC = "arc";

        public static final String TRANSITION = "transition";
    }

    /**
     * 緩和曲線の種類。クロソイド・3 次放物線・サイン半波長逓減曲線・コサイン曲線・ブロス曲線・ヘルマート曲線・ウィーン曲線
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class CivilTransitionCurve {
        private CivilTransitionCurve() {}

        public static final String CLOTHOID = "clothoid";

        public static final String CUBIC_PARABOLA = "cubic_parabola";

        public static final String SINE_HALF_WAVE = "sine_half_wave";

        public static final String COSINE = "cosine";

        public static final String BLOSS = "bloss";

        public static final String HELMERT = "helmert";

        public static final String VIENNESE = "viennese";
    }

    /**
     * 縦断線形の区間の種類。一定の勾配・2 次放物線・円弧
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class CivilVerticalKind {
        private CivilVerticalKind() {}

        public static final String CONSTANT_GRADIENT = "constant_gradient";

        public static final String PARABOLA = "parabola";

        public static final String CIRCULAR_ARC = "circular_arc";
    }

    /** 測点の不連続 */
    public static final class CivilStationBreak extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilStationBreak(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilStationBreak of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilStationBreak(json);
        }

        /** 空のオブジェクトから作る */
        public CivilStationBreak() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 追加距離（メートル） */
        public Double getDistance() {
            return Json.read(json.get("distance"), Json::number);
        }

        /** {@link #getDistance()} を書く。null ならフィールドを除く */
        public CivilStationBreak withDistance(Double value) {
            put("distance", value);
            return this;
        }

        /** 戻りの測点の値（不連続の手前から数えた値） */
        public Double getBack() {
            return Json.read(json.get("back"), Json::number);
        }

        /** {@link #getBack()} を書く。null ならフィールドを除く */
        public CivilStationBreak withBack(Double value) {
            put("back", value);
            return this;
        }

        /** 進みの測点の値（不連続の先で数え直す値） */
        public Double getAhead() {
            return Json.read(json.get("ahead"), Json::number);
        }

        /** {@link #getAhead()} を書く。null ならフィールドを除く */
        public CivilStationBreak withAhead(Double value) {
            put("ahead", value);
            return this;
        }
    }

    /** 線形の上の所 */
    public static final class CivilResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilResult(json);
        }

        /** 空のオブジェクトから作る */
        public CivilResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** details を求めた場合の保持値。マイナーバージョン 87 から */
        public CivilDetails getDetails() {
            return Json.read(json.get("details"), CivilDetails::of);
        }

        /** {@link #getDetails()} を書く。null ならフィールドを除く */
        public CivilResult withDetails(CivilDetails value) {
            put("details", value);
            return this;
        }

        /** 平面線形の長さ（メートル） */
        public Double getLength() {
            return Json.read(json.get("length"), Json::number);
        }

        /** {@link #getLength()} を書く。null ならフィールドを除く */
        public CivilResult withLength(Double value) {
            put("length", value);
            return this;
        }

        /** 求めた所 */
        public List<CivilPosition> getPositions() {
            return Json.read(json.get("positions"), v0 -> Json.list(v0, CivilPosition::of));
        }

        /** {@link #getPositions()} を書く。null ならフィールドを除く */
        public CivilResult withPositions(List<CivilPosition> value) {
            put("positions", value);
            return this;
        }

        /** 所を求めた doc の線形の ID。マイナーバージョン 47 から */
        public String getAlignment() {
            return Json.read(json.get("alignment"), Json::string);
        }

        /** {@link #getAlignment()} を書く。null ならフィールドを除く */
        public CivilResult withAlignment(String value) {
            put("alignment", value);
            return this;
        }

        /** doc の線形の要約。doc を渡したときに返す。マイナーバージョン 47 から */
        public List<CivilAlignmentSummary> getAlignments() {
            return Json.read(json.get("alignments"), v0 -> Json.list(v0, CivilAlignmentSummary::of));
        }

        /** {@link #getAlignments()} を書く。null ならフィールドを除く */
        public CivilResult withAlignments(List<CivilAlignmentSummary> value) {
            put("alignments", value);
            return this;
        }

        /** doc の地表面（TIN）の要約。doc を渡したときに返す。マイナーバージョン 47 から */
        public List<CivilSurfaceSummary> getSurfaces() {
            return Json.read(json.get("surfaces"), v0 -> Json.list(v0, CivilSurfaceSummary::of));
        }

        /** {@link #getSurfaces()} を書く。null ならフィールドを除く */
        public CivilResult withSurfaces(List<CivilSurfaceSummary> value) {
            put("surfaces", value);
            return this;
        }

        /** doc の水平の座標系の EPSG のコード。分からなければ書かない。マイナーバージョン 47 から */
        public Long getCrs() {
            return Json.read(json.get("crs"), Json::integer);
        }

        /** {@link #getCrs()} を書く。null ならフィールドを除く */
        public CivilResult withCrs(Long value) {
            put("crs", value);
            return this;
        }
    }

    /** 土木モデルの保持値。スキーマ 1.87 から */
    public static final class CivilDetails extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilDetails(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilDetails of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilDetails(json);
        }

        /** 空のオブジェクトから作る */
        public CivilDetails() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 選んだ線形の値。線形がなければ書かない */
        public CivilAlignmentValues getAlignment() {
            return Json.read(json.get("alignment"), CivilAlignmentValues::of);
        }

        /** {@link #getAlignment()} を書く。null ならフィールドを除く */
        public CivilDetails withAlignment(CivilAlignmentValues value) {
            put("alignment", value);
            return this;
        }

        /** 文書の座標点セット */
        public List<CivilPointSet> getPointSets() {
            return Json.read(json.get("point_sets"), v0 -> Json.list(v0, CivilPointSet::of));
        }

        /** {@link #getPointSets()} を書く。null ならフィールドを除く */
        public CivilDetails withPointSets(List<CivilPointSet> value) {
            put("point_sets", value);
            return this;
        }

        /** 文書の高さの基準。値は自動で T.P. に直さない */
        public CivilHeightReference getHeightReference() {
            return Json.read(json.get("height_reference"), CivilHeightReference::of);
        }

        /** {@link #getHeightReference()} を書く。null ならフィールドを除く */
        public CivilDetails withHeightReference(CivilHeightReference value) {
            put("height_reference", value);
            return this;
        }

        /** 文書の道路構成情報（Roadways の Roadway）。なければ書かない。マイナーバージョン 118 から */
        public List<CivilRoadway> getRoadways() {
            return Json.read(json.get("roadways"), v0 -> Json.list(v0, CivilRoadway::of));
        }

        /** {@link #getRoadways()} を書く。null ならフィールドを除く */
        public CivilDetails withRoadways(List<CivilRoadway> value) {
            put("roadways", value);
            return this;
        }
    }

    /** 道路の構成情報。マイナーバージョン 118 から */
    public static final class CivilRoadway extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilRoadway(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilRoadway of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilRoadway(json);
        }

        /** 空のオブジェクトから作る */
        public CivilRoadway() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public CivilRoadway withName(String value) {
            put("name", value);
            return this;
        }

        /** 注記 */
        public String getDescription() {
            return Json.read(json.get("description"), Json::string);
        }

        /** {@link #getDescription()} を書く。null ならフィールドを除く */
        public CivilRoadway withDescription(String value) {
            put("description", value);
            return this;
        }

        /** 参照する線形の ID。元の順序を保つ */
        public List<String> getAlignmentRefs() {
            return Json.read(json.get("alignment_refs"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getAlignmentRefs()} を書く。null ならフィールドを除く */
        public CivilRoadway withAlignmentRefs(List<String> value) {
            put("alignment_refs", value);
            return this;
        }

        /** 開始測点（メートル、元の測点の値） */
        public Double getStartStation() {
            return Json.read(json.get("start_station"), Json::number);
        }

        /** {@link #getStartStation()} を書く。null ならフィールドを除く */
        public CivilRoadway withStartStation(Double value) {
            put("start_station", value);
            return this;
        }

        /** 終了測点（メートル、元の測点の値） */
        public Double getEndStation() {
            return Json.read(json.get("end_station"), Json::number);
        }

        /** {@link #getEndStation()} を書く。null ならフィールドを除く */
        public CivilRoadway withEndStation(Double value) {
            put("end_station", value);
            return this;
        }

        /** 設計速度の区間 */
        public List<CivilDesignSpeed> getDesignSpeeds() {
            return Json.read(json.get("design_speeds"), v0 -> Json.list(v0, CivilDesignSpeed::of));
        }

        /** {@link #getDesignSpeeds()} を書く。null ならフィールドを除く */
        public CivilRoadway withDesignSpeeds(List<CivilDesignSpeed> value) {
            put("design_speeds", value);
            return this;
        }

        /** 元の位置 */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public CivilRoadway withSource(Source value) {
            put("source", value);
            return this;
        }
    }

    /** 道路の設計速度区間。マイナーバージョン 118 から */
    public static final class CivilDesignSpeed extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilDesignSpeed(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilDesignSpeed of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilDesignSpeed(json);
        }

        /** 空のオブジェクトから作る */
        public CivilDesignSpeed() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 開始測点（メートル、元の測点の値） */
        public Double getStartStation() {
            return Json.read(json.get("start_station"), Json::number);
        }

        /** {@link #getStartStation()} を書く。null ならフィールドを除く */
        public CivilDesignSpeed withStartStation(Double value) {
            put("start_station", value);
            return this;
        }

        /** 終了測点（メートル、元の測点の値） */
        public Double getEndStation() {
            return Json.read(json.get("end_station"), Json::number);
        }

        /** {@link #getEndStation()} を書く。null ならフィールドを除く */
        public CivilDesignSpeed withEndStation(Double value) {
            put("end_station", value);
            return this;
        }

        /** 設計速度（km/h） */
        public Double getSpeed() {
            return Json.read(json.get("speed"), Json::number);
        }

        /** {@link #getSpeed()} を書く。null ならフィールドを除く */
        public CivilDesignSpeed withSpeed(Double value) {
            put("speed", value);
            return this;
        }

        /** 注記 */
        public String getDescription() {
            return Json.read(json.get("description"), Json::string);
        }

        /** {@link #getDescription()} を書く。null ならフィールドを除く */
        public CivilDesignSpeed withDescription(String value) {
            put("description", value);
            return this;
        }

        /** 元の位置 */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public CivilDesignSpeed withSource(Source value) {
            put("source", value);
            return this;
        }
    }

    /** 元の高さの基準 */
    public static final class CivilHeightReference extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilHeightReference(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilHeightReference of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilHeightReference(json);
        }

        /** 空のオブジェクトから作る */
        public CivilHeightReference() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の基準名 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public CivilHeightReference withName(String value) {
            put("name", value);
            return this;
        }

        /** 元の高さに足すと T.P. の高さになる差（メートル）。不明なら書かない */
        public Double getTokyoBayOffset() {
            return Json.read(json.get("tokyo_bay_offset"), Json::number);
        }

        /** {@link #getTokyoBayOffset()} を書く。null ならフィールドを除く */
        public CivilHeightReference withTokyoBayOffset(Double value) {
            put("tokyo_bay_offset", value);
            return this;
        }

        /** 元の位置 */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public CivilHeightReference withSource(Source value) {
            put("source", value);
            return this;
        }
    }

    /** 線形の付随する値。元の順序を保つ */
    public static final class CivilAlignmentValues extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilAlignmentValues(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilAlignmentValues of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilAlignmentValues(json);
        }

        /** 空のオブジェクトから作る */
        public CivilAlignmentValues() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 同じ名前の縦断が複数あり、名前で参照先を一意に定められない */
        public Boolean getVerticalNameAmbiguous() {
            return Json.read(json.get("vertical_name_ambiguous"), Json::bool);
        }

        /** {@link #getVerticalNameAmbiguous()} を書く。null ならフィールドを除く */
        public CivilAlignmentValues withVerticalNameAmbiguous(Boolean value) {
            put("vertical_name_ambiguous", value);
            return this;
        }

        /** 選んだ線形の ID */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public CivilAlignmentValues withId(String value) {
            put("id", value);
            return this;
        }

        /** 保持した縦断線形の元の名前 */
        public String getVerticalName() {
            return Json.read(json.get("vertical_name"), Json::string);
        }

        /** {@link #getVerticalName()} を書く。null ならフィールドを除く */
        public CivilAlignmentValues withVerticalName(String value) {
            put("vertical_name", value);
            return this;
        }

        /** IP の列。始点・終点を含む */
        public List<CivilSurveyPoint> getIntersectionPoints() {
            return Json.read(json.get("intersection_points"), v0 -> Json.list(v0, CivilSurveyPoint::of));
        }

        /** {@link #getIntersectionPoints()} を書く。null ならフィールドを除く */
        public CivilAlignmentValues withIntersectionPoints(List<CivilSurveyPoint> value) {
            put("intersection_points", value);
            return this;
        }

        /** 地盤の縦断の折れ線 */
        public List<CivilGroundProfile> getGroundProfiles() {
            return Json.read(json.get("ground_profiles"), v0 -> Json.list(v0, CivilGroundProfile::of));
        }

        /** {@link #getGroundProfiles()} を書く。null ならフィールドを除く */
        public CivilAlignmentValues withGroundProfiles(List<CivilGroundProfile> value) {
            put("ground_profiles", value);
            return this;
        }

        /** 片勾配とカントの区間 */
        public List<CivilCant> getCant() {
            return Json.read(json.get("cant"), v0 -> Json.list(v0, CivilCant::of));
        }

        /** {@link #getCant()} を書く。null ならフィールドを除く */
        public CivilAlignmentValues withCant(List<CivilCant> value) {
            put("cant", value);
            return this;
        }

        /** 横断の線と点 */
        public List<CivilCrossSection> getCrossSections() {
            return Json.read(json.get("cross_sections"), v0 -> Json.list(v0, CivilCrossSection::of));
        }

        /** {@link #getCrossSections()} を書く。null ならフィールドを除く */
        public CivilAlignmentValues withCrossSections(List<CivilCrossSection> value) {
            put("cross_sections", value);
            return this;
        }
    }

    /** IP・基準点などの座標点 */
    public static final class CivilSurveyPoint extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilSurveyPoint(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilSurveyPoint of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilSurveyPoint(json);
        }

        /** 空のオブジェクトから作る */
        public CivilSurveyPoint() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の名前。永続 ID と同一視しない */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public CivilSurveyPoint withName(String value) {
            put("name", value);
            return this;
        }

        /** 注記 */
        public String getDescription() {
            return Json.read(json.get("description"), Json::string);
        }

        /** {@link #getDescription()} を書く。null ならフィールドを除く */
        public CivilSurveyPoint withDescription(String value) {
            put("description", value);
            return this;
        }

        /** 北の座標（メートル） */
        public Double getNorthing() {
            return Json.read(json.get("northing"), Json::number);
        }

        /** {@link #getNorthing()} を書く。null ならフィールドを除く */
        public CivilSurveyPoint withNorthing(Double value) {
            put("northing", value);
            return this;
        }

        /** 東の座標（メートル） */
        public Double getEasting() {
            return Json.read(json.get("easting"), Json::number);
        }

        /** {@link #getEasting()} を書く。null ならフィールドを除く */
        public CivilSurveyPoint withEasting(Double value) {
            put("easting", value);
            return this;
        }

        /** 文書の基準での標高（メートル）。省略は 0 にしない */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public CivilSurveyPoint withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 基準点・水準点の種類 */
        public String getClassValue() {
            return Json.read(json.get("class"), Json::string);
        }

        /** {@link #getClassValue()} を書く。null ならフィールドを除く */
        public CivilSurveyPoint withClassValue(String value) {
            put("class", value);
            return this;
        }

        /** 元の位置 */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public CivilSurveyPoint withSource(Source value) {
            put("source", value);
            return this;
        }
    }

    /** 元の順序を持つ座標点セット */
    public static final class CivilPointSet extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilPointSet(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilPointSet of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilPointSet(json);
        }

        /** 空のオブジェクトから作る */
        public CivilPointSet() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public CivilPointSet withName(String value) {
            put("name", value);
            return this;
        }

        /** 注記 */
        public String getDescription() {
            return Json.read(json.get("description"), Json::string);
        }

        /** {@link #getDescription()} を書く。null ならフィールドを除く */
        public CivilPointSet withDescription(String value) {
            put("description", value);
            return this;
        }

        /** 点 */
        public List<CivilSurveyPoint> getPoints() {
            return Json.read(json.get("points"), v0 -> Json.list(v0, CivilSurveyPoint::of));
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public CivilPointSet withPoints(List<CivilSurveyPoint> value) {
            put("points", value);
            return this;
        }

        /** 元の位置 */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public CivilPointSet withSource(Source value) {
            put("source", value);
            return this;
        }
    }

    /** 地盤の縦断線 */
    public static final class CivilGroundProfile extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilGroundProfile(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilGroundProfile of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilGroundProfile(json);
        }

        /** 空のオブジェクトから作る */
        public CivilGroundProfile() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public CivilGroundProfile withName(String value) {
            put("name", value);
            return this;
        }

        /** 注記 */
        public String getDescription() {
            return Json.read(json.get("description"), Json::string);
        }

        /** {@link #getDescription()} を書く。null ならフィールドを除く */
        public CivilGroundProfile withDescription(String value) {
            put("description", value);
            return this;
        }

        /** 追加距離と高さ */
        public List<CivilProfilePoint> getPoints() {
            return Json.read(json.get("points"), v0 -> Json.list(v0, CivilProfilePoint::of));
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public CivilGroundProfile withPoints(List<CivilProfilePoint> value) {
            put("points", value);
            return this;
        }

        /** 元の位置 */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public CivilGroundProfile withSource(Source value) {
            put("source", value);
            return this;
        }
    }

    /** 地盤縦断の点 */
    public static final class CivilProfilePoint extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilProfilePoint(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilProfilePoint of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilProfilePoint(json);
        }

        /** 空のオブジェクトから作る */
        public CivilProfilePoint() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 線形の初めからの追加距離（メートル） */
        public Double getDistance() {
            return Json.read(json.get("distance"), Json::number);
        }

        /** {@link #getDistance()} を書く。null ならフィールドを除く */
        public CivilProfilePoint withDistance(Double value) {
            put("distance", value);
            return this;
        }

        /** 文書の基準での標高（メートル） */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public CivilProfilePoint withHeight(Double value) {
            put("height", value);
            return this;
        }
    }

    /** 片勾配またはカントの区間 */
    public static final class CivilCant extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilCant(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilCant of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilCant(json);
        }

        /** 空のオブジェクトから作る */
        public CivilCant() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 初めの追加距離（メートル） */
        public Double getStartDistance() {
            return Json.read(json.get("start_distance"), Json::number);
        }

        /** {@link #getStartDistance()} を書く。null ならフィールドを除く */
        public CivilCant withStartDistance(Double value) {
            put("start_distance", value);
            return this;
        }

        /** 区間の長さ（メートル） */
        public Double getLength() {
            return Json.read(json.get("length"), Json::number);
        }

        /** {@link #getLength()} を書く。null ならフィールドを除く */
        public CivilCant withLength(Double value) {
            put("length", value);
            return this;
        }

        /** superelevation は道路の左右の勾配（%）、rail は鉄道の左右の高さの差（mm） */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public CivilCant withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 初めの左と右 */
        public List<Double> getStart() {
            return Json.read(json.get("start"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public CivilCant withStart(List<Double> value) {
            put("start", value);
            return this;
        }

        /** 終わりの左と右 */
        public List<Double> getEnd() {
            return Json.read(json.get("end"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public CivilCant withEnd(List<Double> value) {
            put("end", value);
            return this;
        }

        /** 鉄道の軌間（mm）。不明なら書かない */
        public Double getGauge() {
            return Json.read(json.get("gauge"), Json::number);
        }

        /** {@link #getGauge()} を書く。null ならフィールドを除く */
        public CivilCant withGauge(Double value) {
            put("gauge", value);
            return this;
        }

        /** 変わり方。元の値 */
        public String getTransition() {
            return Json.read(json.get("transition"), Json::string);
        }

        /** {@link #getTransition()} を書く。null ならフィールドを除く */
        public CivilCant withTransition(String value) {
            put("transition", value);
            return this;
        }

        /** 元の位置 */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public CivilCant withSource(Source value) {
            put("source", value);
            return this;
        }
    }

    /** 横断 */
    public static final class CivilCrossSection extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilCrossSection(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilCrossSection of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilCrossSection(json);
        }

        /** 空のオブジェクトから作る */
        public CivilCrossSection() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 追加距離（メートル） */
        public Double getDistance() {
            return Json.read(json.get("distance"), Json::number);
        }

        /** {@link #getDistance()} を書く。null ならフィールドを除く */
        public CivilCrossSection withDistance(Double value) {
            put("distance", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public CivilCrossSection withName(String value) {
            put("name", value);
            return this;
        }

        /** 参照する縦断線形の元の名前 */
        public String getProfile() {
            return Json.read(json.get("profile"), Json::string);
        }

        /** {@link #getProfile()} を書く。null ならフィールドを除く */
        public CivilCrossSection withProfile(String value) {
            put("profile", value);
            return this;
        }

        /** 横断の線 */
        public List<CivilCrossSectionLine> getLines() {
            return Json.read(json.get("lines"), v0 -> Json.list(v0, CivilCrossSectionLine::of));
        }

        /** {@link #getLines()} を書く。null ならフィールドを除く */
        public CivilCrossSection withLines(List<CivilCrossSectionLine> value) {
            put("lines", value);
            return this;
        }

        /** 元の位置 */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public CivilCrossSection withSource(Source value) {
            put("source", value);
            return this;
        }
    }

    /** 横断の線。点の元の値を保つ */
    public static final class CivilCrossSectionLine extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilCrossSectionLine(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilCrossSectionLine of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilCrossSectionLine(json);
        }

        /** 空のオブジェクトから作る */
        public CivilCrossSectionLine() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public CivilCrossSectionLine withName(String value) {
            put("name", value);
            return this;
        }

        /** 注記 */
        public String getDescription() {
            return Json.read(json.get("description"), Json::string);
        }

        /** {@link #getDescription()} を書く。null ならフィールドを除く */
        public CivilCrossSectionLine withDescription(String value) {
            put("description", value);
            return this;
        }

        /** 幅員中心から見た側。元の値。離れの符号は変えない */
        public String getSide() {
            return Json.read(json.get("side"), Json::string);
        }

        /** {@link #getSide()} を書く。null ならフィールドを除く */
        public CivilCrossSectionLine withSide(String value) {
            put("side", value);
            return this;
        }

        /** existing、design または元の値 */
        public String getRole() {
            return Json.read(json.get("role"), Json::string);
        }

        /** {@link #getRole()} を書く。null ならフィールドを除く */
        public CivilCrossSectionLine withRole(String value) {
            put("role", value);
            return this;
        }

        /** elevation は文書の標高、formation_offset はその所の計画高からの差 */
        public String getHeightReference() {
            return Json.read(json.get("height_reference"), Json::string);
        }

        /** {@link #getHeightReference()} を書く。null ならフィールドを除く */
        public CivilCrossSectionLine withHeightReference(String value) {
            put("height_reference", value);
            return this;
        }

        /** 離れと元の高さ */
        public List<CivilCrossSectionPoint> getPoints() {
            return Json.read(json.get("points"), v0 -> Json.list(v0, CivilCrossSectionPoint::of));
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public CivilCrossSectionLine withPoints(List<CivilCrossSectionPoint> value) {
            put("points", value);
            return this;
        }

        /** 元の位置 */
        public Source getSource() {
            return Json.read(json.get("source"), Source::of);
        }

        /** {@link #getSource()} を書く。null ならフィールドを除く */
        public CivilCrossSectionLine withSource(Source value) {
            put("source", value);
            return this;
        }
    }

    /** 横断の点 */
    public static final class CivilCrossSectionPoint extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilCrossSectionPoint(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilCrossSectionPoint of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilCrossSectionPoint(json);
        }

        /** 空のオブジェクトから作る */
        public CivilCrossSectionPoint() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 中心線からの離れ（右を正、メートル） */
        public Double getOffset() {
            return Json.read(json.get("offset"), Json::number);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public CivilCrossSectionPoint withOffset(Double value) {
            put("offset", value);
            return this;
        }

        /** 線の height_reference に従う高さ（メートル） */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public CivilCrossSectionPoint withHeight(Double value) {
            put("height", value);
            return this;
        }
    }

    /** 線形の要約 */
    public static final class CivilAlignmentSummary extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilAlignmentSummary(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilAlignmentSummary of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilAlignmentSummary(json);
        }

        /** 空のオブジェクトから作る */
        public CivilAlignmentSummary() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 線形の ID */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public CivilAlignmentSummary withId(String value) {
            put("id", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public CivilAlignmentSummary withName(String value) {
            put("name", value);
            return this;
        }

        /** 平面線形の長さ（メートル） */
        public Double getLength() {
            return Json.read(json.get("length"), Json::number);
        }

        /** {@link #getLength()} を書く。null ならフィールドを除く */
        public CivilAlignmentSummary withLength(Double value) {
            put("length", value);
            return this;
        }

        /** 線形の初めの測点の値（メートル） */
        public Double getStartStation() {
            return Json.read(json.get("start_station"), Json::number);
        }

        /** {@link #getStartStation()} を書く。null ならフィールドを除く */
        public CivilAlignmentSummary withStartStation(Double value) {
            put("start_station", value);
            return this;
        }

        /** 平面線形の区間の数 */
        public Long getHorizontal() {
            return Json.read(json.get("horizontal"), Json::integer);
        }

        /** {@link #getHorizontal()} を書く。null ならフィールドを除く */
        public CivilAlignmentSummary withHorizontal(Long value) {
            put("horizontal", value);
            return this;
        }

        /** 縦断線形の区間の数 */
        public Long getVertical() {
            return Json.read(json.get("vertical"), Json::integer);
        }

        /** {@link #getVertical()} を書く。null ならフィールドを除く */
        public CivilAlignmentSummary withVertical(Long value) {
            put("vertical", value);
            return this;
        }

        /** 測点の不連続の数 */
        public Long getBreaks() {
            return Json.read(json.get("breaks"), Json::integer);
        }

        /** {@link #getBreaks()} を書く。null ならフィールドを除く */
        public CivilAlignmentSummary withBreaks(Long value) {
            put("breaks", value);
            return this;
        }

        /** 横断の数 */
        public Long getCrossSections() {
            return Json.read(json.get("cross_sections"), Json::integer);
        }

        /** {@link #getCrossSections()} を書く。null ならフィールドを除く */
        public CivilAlignmentSummary withCrossSections(Long value) {
            put("cross_sections", value);
            return this;
        }
    }

    /** 地表面（TIN）の要約 */
    public static final class CivilSurfaceSummary extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilSurfaceSummary(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilSurfaceSummary of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilSurfaceSummary(json);
        }

        /** 空のオブジェクトから作る */
        public CivilSurfaceSummary() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 地表面の ID */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public CivilSurfaceSummary withId(String value) {
            put("id", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public CivilSurfaceSummary withName(String value) {
            put("name", value);
            return this;
        }

        /** 役割。existing（現況）・design（計画）か、元の形式の値 */
        public String getRole() {
            return Json.read(json.get("role"), Json::string);
        }

        /** {@link #getRole()} を書く。null ならフィールドを除く */
        public CivilSurfaceSummary withRole(String value) {
            put("role", value);
            return this;
        }

        /** 点の数 */
        public Long getPoints() {
            return Json.read(json.get("points"), Json::integer);
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public CivilSurfaceSummary withPoints(Long value) {
            put("points", value);
            return this;
        }

        /** 三角形の数 */
        public Long getTriangles() {
            return Json.read(json.get("triangles"), Json::integer);
        }

        /** {@link #getTriangles()} を書く。null ならフィールドを除く */
        public CivilSurfaceSummary withTriangles(Long value) {
            put("triangles", value);
            return this;
        }
    }

    /** 線形の上の 1 つの所 */
    public static final class CivilPosition extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilPosition(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilPosition of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilPosition(json);
        }

        /** 空のオブジェクトから作る */
        public CivilPosition() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 追加距離（メートル） */
        public Double getDistance() {
            return Json.read(json.get("distance"), Json::number);
        }

        /** {@link #getDistance()} を書く。null ならフィールドを除く */
        public CivilPosition withDistance(Double value) {
            put("distance", value);
            return this;
        }

        /** 測点の値（メートル） */
        public Double getStation() {
            return Json.read(json.get("station"), Json::number);
        }

        /** {@link #getStation()} を書く。null ならフィールドを除く */
        public CivilPosition withStation(Double value) {
            put("station", value);
            return this;
        }

        /** 測点の表記。表記にできなければ書かない */
        public String getLabel() {
            return Json.read(json.get("label"), Json::string);
        }

        /** {@link #getLabel()} を書く。null ならフィールドを除く */
        public CivilPosition withLabel(String value) {
            put("label", value);
            return this;
        }

        /** 点の北（メートル） */
        public Double getNorthing() {
            return Json.read(json.get("northing"), Json::number);
        }

        /** {@link #getNorthing()} を書く。null ならフィールドを除く */
        public CivilPosition withNorthing(Double value) {
            put("northing", value);
            return this;
        }

        /** 点の東（メートル） */
        public Double getEasting() {
            return Json.read(json.get("easting"), Json::number);
        }

        /** {@link #getEasting()} を書く。null ならフィールドを除く */
        public CivilPosition withEasting(Double value) {
            put("easting", value);
            return this;
        }

        /** 接線の方向角（北から時計回りのラジアン） */
        public Double getDirection() {
            return Json.read(json.get("direction"), Json::number);
        }

        /** {@link #getDirection()} を書く。null ならフィールドを除く */
        public CivilPosition withDirection(Double value) {
            put("direction", value);
            return this;
        }

        /** 縦断線形の高さ（メートル）。求められなければ書かない */
        public Double getHeight() {
            return Json.read(json.get("height"), Json::number);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public CivilPosition withHeight(Double value) {
            put("height", value);
            return this;
        }

        /** 縦断線形の勾配。高さと同じく、求められなければ書かない */
        public Double getGradient() {
            return Json.read(json.get("gradient"), Json::number);
        }

        /** {@link #getGradient()} を書く。null ならフィールドを除く */
        public CivilPosition withGradient(Double value) {
            put("gradient", value);
            return this;
        }
    }

    /** open で開いた点群（LAS・LAZ・PLY・XYZ・E57・GeoTIFF の DEM）の要約と、条件に合う点を返す。点は八分木の浅い段のノードから順に選ぶ（決定 0232）。点群のモジュールに置く（決定 0253）。マイナーバージョン 48 から */
    public static final class PointcloudRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PointcloudRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PointcloudRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PointcloudRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public PointcloudRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "pointcloud");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public PointcloudRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public PointcloudRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public PointcloudRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public PointcloudRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public PointcloudRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public PointcloudRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** open で開いた点群の文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public PointcloudRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 点を選ぶ範囲。書かなければ全体 */
        public PointcloudBox getRegion() {
            return Json.read(json.get("region"), PointcloudBox::of);
        }

        /** {@link #getRegion()} を書く。null ならフィールドを除く */
        public PointcloudRequest withRegion(PointcloudBox value) {
            put("region", value);
            return this;
        }

        /** 許容差（点の間隔、メートル）。これより細かい段の点を選ばない。書かなければすべての段 */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public PointcloudRequest withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 返す点の数の上限。書かなければ点を返さず、要約だけを返す */
        public Long getLimit() {
            return Json.read(json.get("limit"), Json::integer);
        }

        /** {@link #getLimit()} を書く。null ならフィールドを除く */
        public PointcloudRequest withLimit(Long value) {
            put("limit", value);
            return this;
        }

        /** 選んだ点の返し方。省略または json は従来どおり selected の配列に返す。arrow または tsv を指定すると選んだ点の列は blobs に表の blob として登録し、blob に番号を返す（limit を書いたときの selected には空の positions と truncated・level を返す）。マイナーバージョン 118 から */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public PointcloudRequest withFormat(String value) {
            put("format", value);
            return this;
        }
    }

    /** 地図の空間の箱。北・東・標高（メートル）の最小と最大 */
    public static final class PointcloudBox extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PointcloudBox(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PointcloudBox of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PointcloudBox(json);
        }

        /** 空のオブジェクトから作る */
        public PointcloudBox() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 最小の北・東・標高 */
        public List<Double> getMin() {
            return Json.read(json.get("min"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getMin()} を書く。null ならフィールドを除く */
        public PointcloudBox withMin(List<Double> value) {
            put("min", value);
            return this;
        }

        /** 最大の北・東・標高 */
        public List<Double> getMax() {
            return Json.read(json.get("max"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getMax()} を書く。null ならフィールドを除く */
        public PointcloudBox withMax(List<Double> value) {
            put("max", value);
            return this;
        }
    }

    /** 点群の要約と、選んだ点 */
    public static final class PointcloudResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PointcloudResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PointcloudResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PointcloudResult(json);
        }

        /** 空のオブジェクトから作る */
        public PointcloudResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 点の数 */
        public Long getPoints() {
            return Json.read(json.get("points"), Json::integer);
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public PointcloudResult withPoints(Long value) {
            put("points", value);
            return this;
        }

        /** 点の範囲。点がなければ書かない */
        public PointcloudBox getBounds() {
            return Json.read(json.get("bounds"), PointcloudBox::of);
        }

        /** {@link #getBounds()} を書く。null ならフィールドを除く */
        public PointcloudResult withBounds(PointcloudBox value) {
            put("bounds", value);
            return this;
        }

        /** 水平の座標系の EPSG のコード。分からなければ書かない */
        public Long getCrs() {
            return Json.read(json.get("crs"), Json::integer);
        }

        /** {@link #getCrs()} を書く。null ならフィールドを除く */
        public PointcloudResult withCrs(Long value) {
            put("crs", value);
            return this;
        }

        /** 高さの座標系の EPSG のコード。分からなければ書かない */
        public Long getVertical() {
            return Json.read(json.get("vertical"), Json::integer);
        }

        /** {@link #getVertical()} を書く。null ならフィールドを除く */
        public PointcloudResult withVertical(Long value) {
            put("vertical", value);
            return this;
        }

        /** 点が持つ属性（position・intensity・classification・color・returns・time） */
        public List<String> getAttributes() {
            return Json.read(json.get("attributes"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getAttributes()} を書く。null ならフィールドを除く */
        public PointcloudResult withAttributes(List<String> value) {
            put("attributes", value);
            return this;
        }

        /** 八分木のいちばん深い段 */
        public Long getDepth() {
            return Json.read(json.get("depth"), Json::integer);
        }

        /** {@link #getDepth()} を書く。null ならフィールドを除く */
        public PointcloudResult withDepth(Long value) {
            put("depth", value);
            return this;
        }

        /** 八分木のノードの数 */
        public Long getNodes() {
            return Json.read(json.get("nodes"), Json::integer);
        }

        /** {@link #getNodes()} を書く。null ならフィールドを除く */
        public PointcloudResult withNodes(Long value) {
            put("nodes", value);
            return this;
        }

        /** 選んだ点。limit を書いたときに返す */
        public PointcloudPoints getSelected() {
            return Json.read(json.get("selected"), PointcloudPoints::of);
        }

        /** {@link #getSelected()} を書く。null ならフィールドを除く */
        public PointcloudResult withSelected(PointcloudPoints value) {
            put("selected", value);
            return this;
        }

        /** format に arrow または tsv を指定したときの表の blob 番号。json または省略時は持たない。マイナーバージョン 118 から */
        public Long getBlob() {
            return Json.read(json.get("blob"), Json::integer);
        }

        /** {@link #getBlob()} を書く。null ならフィールドを除く */
        public PointcloudResult withBlob(Long value) {
            put("blob", value);
            return this;
        }
    }

    /** 選んだ点。どの列も、選んだ点の順で同じ長さにする */
    public static final class PointcloudPoints extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PointcloudPoints(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PointcloudPoints of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PointcloudPoints(json);
        }

        /** 空のオブジェクトから作る */
        public PointcloudPoints() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 北・東・標高（メートル） */
        public List<List<Double>> getPositions() {
            return Json.read(json.get("positions"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::number)));
        }

        /** {@link #getPositions()} を書く。null ならフィールドを除く */
        public PointcloudPoints withPositions(List<List<Double>> value) {
            put("positions", value);
            return this;
        }

        /** 強度。点群が持つときに返す */
        public List<Long> getIntensity() {
            return Json.read(json.get("intensity"), v0 -> Json.list(v0, Json::integer));
        }

        /** {@link #getIntensity()} を書く。null ならフィールドを除く */
        public PointcloudPoints withIntensity(List<Long> value) {
            put("intensity", value);
            return this;
        }

        /** 分類。点群が持つときに返す */
        public List<Long> getClassification() {
            return Json.read(json.get("classification"), v0 -> Json.list(v0, Json::integer));
        }

        /** {@link #getClassification()} を書く。null ならフィールドを除く */
        public PointcloudPoints withClassification(List<Long> value) {
            put("classification", value);
            return this;
        }

        /** 色（赤・緑・青。16 ビット）。点群が持つときに返す */
        public List<List<Long>> getColor() {
            return Json.read(json.get("color"), v0 -> Json.list(v0, v1 -> Json.list(v1, Json::integer)));
        }

        /** {@link #getColor()} を書く。null ならフィールドを除く */
        public PointcloudPoints withColor(List<List<Long>> value) {
            put("color", value);
            return this;
        }

        /** limit のために選ばなかった点がある */
        public Boolean getTruncated() {
            return Json.read(json.get("truncated"), Json::bool);
        }

        /** {@link #getTruncated()} を書く。null ならフィールドを除く */
        public PointcloudPoints withTruncated(Boolean value) {
            put("truncated", value);
            return this;
        }

        /** 選んだいちばん深い段 */
        public Long getLevel() {
            return Json.read(json.get("level"), Json::integer);
        }

        /** {@link #getLevel()} を書く。null ならフィールドを除く */
        public PointcloudPoints withLevel(Long value) {
            put("level", value);
            return this;
        }
    }

    /** 管理 XML の項目を変更し、file blob を返す。入力は変更しない。すべての経路は元の文書で解き、失敗時は結果を返さない。図面のモジュールに置く。マイナーバージョン 84 から */
    public static final class DeliveryApplyRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeliveryApplyRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeliveryApplyRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeliveryApplyRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public DeliveryApplyRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "delivery_apply");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public DeliveryApplyRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public DeliveryApplyRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public DeliveryApplyRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public DeliveryApplyRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public DeliveryApplyRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public DeliveryApplyRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 管理 XML の入力の名前 */
        public String getInput() {
            return Json.read(json.get("input"), Json::string);
        }

        /** {@link #getInput()} を書く。null ならフィールドを除く */
        public DeliveryApplyRequest withInput(String value) {
            put("input", value);
            return this;
        }

        /** 元の XML の文書ハッシュ。違えば変更しない。省略すれば検査しない */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public DeliveryApplyRequest withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 指定する順の変更。同じ親への追加は順序を保つ */
        public List<DeliveryEdit> getEdits() {
            return Json.read(json.get("edits"), v0 -> Json.list(v0, DeliveryEdit::of));
        }

        /** {@link #getEdits()} を書く。null ならフィールドを除く */
        public DeliveryApplyRequest withEdits(List<DeliveryEdit> value) {
            put("edits", value);
            return this;
        }

        /** 版の照合に使うプロファイルと継承元の入力名 */
        public List<String> getProfiles() {
            return Json.read(json.get("profiles"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getProfiles()} を書く。null ならフィールドを除く */
        public DeliveryApplyRequest withProfiles(List<String> value) {
            put("profiles", value);
            return this;
        }

        /** 編集後に照らす基準の系統と版。省略すると編集だけを行う */
        public ProfileRef getProfile() {
            return Json.read(json.get("profile"), ProfileRef::of);
        }

        /** {@link #getProfile()} を書く。null ならフィールドを除く */
        public DeliveryApplyRequest withProfile(ProfileRef value) {
            put("profile", value);
            return this;
        }
    }

    /** 変更後の管理 XML の情報。file blob は 1 個。入力は変更しない */
    public static final class DeliveryApplyResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeliveryApplyResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeliveryApplyResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeliveryApplyResult(json);
        }

        /** 空のオブジェクトから作る */
        public DeliveryApplyResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 元の入力の名前 */
        public String getInput() {
            return Json.read(json.get("input"), Json::string);
        }

        /** {@link #getInput()} を書く。null ならフィールドを除く */
        public DeliveryApplyResult withInput(String value) {
            put("input", value);
            return this;
        }

        /** 変更後のバイト列の文書ハッシュ */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public DeliveryApplyResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 適用した変更の数 */
        public Long getApplied() {
            return Json.read(json.get("applied"), Json::integer);
        }

        /** {@link #getApplied()} を書く。null ならフィールドを除く */
        public DeliveryApplyResult withApplied(Long value) {
            put("applied", value);
            return this;
        }

        /** 版を指定したときの部分照合。違反があっても編集後のファイルを返す */
        public DeliveryEditValidation getValidation() {
            return Json.read(json.get("validation"), DeliveryEditValidation::of);
        }

        /** {@link #getValidation()} を書く。null ならフィールドを除く */
        public DeliveryApplyResult withValidation(DeliveryEditValidation value) {
            put("validation", value);
            return this;
        }
    }

    /** 指定版で編集した箇所を照らした結果。マイナーバージョン 115 から */
    public static final class DeliveryEditValidation extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeliveryEditValidation(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeliveryEditValidation of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeliveryEditValidation(json);
        }

        /** 空のオブジェクトから作る */
        public DeliveryEditValidation() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 解決したプロファイルを継承元から並べた列 */
        public List<ProfileIdentity> getChain() {
            return Json.read(json.get("chain"), v0 -> Json.list(v0, ProfileIdentity::of));
        }

        /** {@link #getChain()} を書く。null ならフィールドを除く */
        public DeliveryEditValidation withChain(List<ProfileIdentity> value) {
            put("chain", value);
            return this;
        }

        /** 変更と規則の順に並べた結果 */
        public List<DeliveryEditCheck> getChecks() {
            return Json.read(json.get("checks"), v0 -> Json.list(v0, DeliveryEditCheck::of));
        }

        /** {@link #getChecks()} を書く。null ならフィールドを除く */
        public DeliveryEditValidation withChecks(List<DeliveryEditCheck> value) {
            put("checks", value);
            return this;
        }

        /** 照合の対象外。子の順序と最小数、属性、追加した部分木の内容、変更していない項目 */
        public List<String> getUnchecked() {
            return Json.read(json.get("unchecked"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getUnchecked()} を書く。null ならフィールドを除く */
        public DeliveryEditValidation withUnchecked(List<String> value) {
            put("unchecked", value);
            return this;
        }
    }

    /** 変更に対する版ごとの規則と出力 XML のバイト範囲 */
    public static final class DeliveryEditCheck extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeliveryEditCheck(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeliveryEditCheck of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeliveryEditCheck(json);
        }

        /** 空のオブジェクトから作る */
        public DeliveryEditCheck() {
            super(new LinkedHashMap<String, Object>());
        }

        /** edits の位置。0 から数える */
        public Long getEdit() {
            return Json.read(json.get("edit"), Json::integer);
        }

        /** {@link #getEdit()} を書く。null ならフィールドを除く */
        public DeliveryEditCheck withEdit(Long value) {
            put("edit", value);
            return this;
        }

        /** matched・violated・unchecked のいずれか */
        public String getStatus() {
            return Json.read(json.get("status"), Json::string);
        }

        /** {@link #getStatus()} を書く。null ならフィールドを除く */
        public DeliveryEditCheck withStatus(String value) {
            put("status", value);
            return this;
        }

        /** 照らした text・child_count、または確認できない理由 */
        public String getReason() {
            return Json.read(json.get("reason"), Json::string);
        }

        /** {@link #getReason()} を書く。null ならフィールドを除く */
        public DeliveryEditCheck withReason(String value) {
            put("reason", value);
            return this;
        }

        /** 照らした規則の ID。該当する規則がなければ省略する */
        public String getRule() {
            return Json.read(json.get("rule"), Json::string);
        }

        /** {@link #getRule()} を書く。null ならフィールドを除く */
        public DeliveryEditCheck withRule(String value) {
            put("rule", value);
            return this;
        }

        /** 変更後の対象要素の最初のバイト */
        public Long getStart() {
            return Json.read(json.get("start"), Json::integer);
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public DeliveryEditCheck withStart(Long value) {
            put("start", value);
            return this;
        }

        /** 変更後の対象要素の末尾の次のバイト */
        public Long getEnd() {
            return Json.read(json.get("end"), Json::integer);
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public DeliveryEditCheck withEnd(Long value) {
            put("end", value);
            return this;
        }
    }

    /** 根からたどる子。接頭辞を含む名前で区別する */
    public static final class DeliveryPathStep extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeliveryPathStep(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeliveryPathStep of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeliveryPathStep(json);
        }

        /** 空のオブジェクトから作る */
        public DeliveryPathStep() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 接頭辞を含む元の要素名 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public DeliveryPathStep withName(String value) {
            put("name", value);
            return this;
        }

        /** 同名の兄弟の中の位置。0 から数え、省略すると 0 */
        public Long getIndex() {
            return Json.read(json.get("index"), Json::integer);
        }

        /** {@link #getIndex()} を書く。null ならフィールドを除く */
        public DeliveryPathStep withIndex(Long value) {
            put("index", value);
            return this;
        }
    }

    /** 親の名前空間を引き継ぐ追加要素。属性と名前空間宣言は追加しない */
    public static final class DeliveryNewElement extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeliveryNewElement(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeliveryNewElement of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeliveryNewElement(json);
        }

        /** 空のオブジェクトから作る */
        public DeliveryNewElement() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 接頭辞を含む要素名。接頭辞は親で宣言済みのものに限る */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public DeliveryNewElement withName(String value) {
            put("name", value);
            return this;
        }

        /** 子の前に書く文字。文字参照にする前の値 */
        public String getValue() {
            return Json.read(json.get("value"), Json::string);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public DeliveryNewElement withValue(String value) {
            put("value", value);
            return this;
        }

        /** 子の要素。書く順。省略すると空 */
        public List<DeliveryNewElement> getChildren() {
            return Json.read(json.get("children"), v0 -> Json.list(v0, DeliveryNewElement::of));
        }

        /** {@link #getChildren()} を書く。null ならフィールドを除く */
        public DeliveryNewElement withChildren(List<DeliveryNewElement> value) {
            put("children", value);
            return this;
        }
    }

    /** 元の文書の項目の更新か、子の記録の追加。空の path は根を指す。同じ項目の更新を重ねたり、更新と追加を混ぜたりしない */
    public static final class DeliveryEdit extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeliveryEdit(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeliveryEdit of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeliveryEdit(json);
        }

        /** kind が set_text の形なら、そのビュー。違えば null */
        public DeliverySetText asDeliverySetText() {
            return "set_text".equals(json.get("kind")) ? new DeliverySetText(json) : null;
        }

        /** kind が append の形なら、そのビュー。違えば null */
        public DeliveryAppend asDeliveryAppend() {
            return "append".equals(json.get("kind")) ? new DeliveryAppend(json) : null;
        }
    }

    /** 子の要素を持たない項目の文字を置き換える。注記と処理命令は保つ */
    public static final class DeliverySetText extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeliverySetText(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeliverySetText of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeliverySetText(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public DeliverySetText() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "set_text");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public DeliverySetText withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 根からの経路 */
        public List<DeliveryPathStep> getPath() {
            return Json.read(json.get("path"), v0 -> Json.list(v0, DeliveryPathStep::of));
        }

        /** {@link #getPath()} を書く。null ならフィールドを除く */
        public DeliverySetText withPath(List<DeliveryPathStep> value) {
            put("path", value);
            return this;
        }

        /** 文字参照にする前の値 */
        public String getValue() {
            return Json.read(json.get("value"), Json::string);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public DeliverySetText withValue(String value) {
            put("value", value);
            return this;
        }
    }

    /** 親の末尾に子の記録を足す。名前・文字コード・予算を検査する */
    public static final class DeliveryAppend extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeliveryAppend(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeliveryAppend of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeliveryAppend(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public DeliveryAppend() {
            super(new LinkedHashMap<String, Object>());
            json.put("kind", "append");
        }

        /** 変更の種類 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public DeliveryAppend withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 親の根からの経路 */
        public List<DeliveryPathStep> getPath() {
            return Json.read(json.get("path"), v0 -> Json.list(v0, DeliveryPathStep::of));
        }

        /** {@link #getPath()} を書く。null ならフィールドを除く */
        public DeliveryAppend withPath(List<DeliveryPathStep> value) {
            put("path", value);
            return this;
        }

        /** 追加する記録の木 */
        public DeliveryNewElement getChild() {
            return Json.read(json.get("child"), DeliveryNewElement::of);
        }

        /** {@link #getChild()} を書く。null ならフィールドを除く */
        public DeliveryAppend withChild(DeliveryNewElement value) {
            put("child", value);
            return this;
        }
    }

    /** 電子納品の成果品（決定 0241）を読み、管理ファイルの要約を返す。成果品は、zm_push で渡した入力のうち root の下にある名前の集まりか、ZIP の入力（archive）で渡す。profiles と profile を渡せば、プロファイルの delivery- で始まる照合の種類の規則と照らし、指摘を返す（#384）。ほかの種類の規則は飛ばす。図面のモジュールに置く。マイナーバージョン 53 から */
    public static final class DeliveryCheckRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeliveryCheckRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeliveryCheckRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeliveryCheckRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public DeliveryCheckRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "delivery_check");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public DeliveryCheckRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public DeliveryCheckRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public DeliveryCheckRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public DeliveryCheckRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public DeliveryCheckRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public DeliveryCheckRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** 成果品の起点。/ で終わる入力の名前の前の部分（納品/ など）。archive と一緒には書かない */
        public String getRoot() {
            return Json.read(json.get("root"), Json::string);
        }

        /** {@link #getRoot()} を書く。null ならフィールドを除く */
        public DeliveryCheckRequest withRoot(String value) {
            put("root", value);
            return this;
        }

        /** 成果品の ZIP の入力の名前。root と一緒には書かない */
        public String getArchive() {
            return Json.read(json.get("archive"), Json::string);
        }

        /** {@link #getArchive()} を書く。null ならフィールドを除く */
        public DeliveryCheckRequest withArchive(String value) {
            put("archive", value);
            return this;
        }

        /** プロファイルの入力の名前の列。extends で指す先も、すべて渡す */
        public List<String> getProfiles() {
            return Json.read(json.get("profiles"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getProfiles()} を書く。null ならフィールドを除く */
        public DeliveryCheckRequest withProfiles(List<String> value) {
            put("profiles", value);
            return this;
        }

        /** 照合に使うプロファイル。profiles の中から選ぶ */
        public ProfileRef getProfile() {
            return Json.read(json.get("profile"), ProfileRef::of);
        }

        /** {@link #getProfile()} を書く。null ならフィールドを除く */
        public DeliveryCheckRequest withProfile(ProfileRef value) {
            put("profile", value);
            return this;
        }

        /** 返す指摘の初めの位置 */
        public Long getOffset() {
            return Json.read(json.get("offset"), Json::integer);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public DeliveryCheckRequest withOffset(Long value) {
            put("offset", value);
            return this;
        }

        /** 返す指摘の数の上限。書かなければ 10000 */
        public Long getLimit() {
            return Json.read(json.get("limit"), Json::integer);
        }

        /** {@link #getLimit()} を書く。null ならフィールドを除く */
        public DeliveryCheckRequest withLimit(Long value) {
            put("limit", value);
            return this;
        }
    }

    /** 成果品の要約と、照合の結果。照合の結果は check と同じ形 */
    public static final class DeliveryCheckResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeliveryCheckResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeliveryCheckResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeliveryCheckResult(json);
        }

        /** 空のオブジェクトから作る */
        public DeliveryCheckResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 成果品のファイルの数 */
        public Long getFiles() {
            return Json.read(json.get("files"), Json::integer);
        }

        /** {@link #getFiles()} を書く。null ならフィールドを除く */
        public DeliveryCheckResult withFiles(Long value) {
            put("files", value);
            return this;
        }

        /** 管理ファイルの要約。名前の順 */
        public List<DeliveryManaged> getManaged() {
            return Json.read(json.get("managed"), v0 -> Json.list(v0, DeliveryManaged::of));
        }

        /** {@link #getManaged()} を書く。null ならフィールドを除く */
        public DeliveryCheckResult withManaged(List<DeliveryManaged> value) {
            put("managed", value);
            return this;
        }

        /** 照合に使ったプロファイルの鎖。基から順に。プロファイルを渡さなければ空 */
        public List<ProfileIdentity> getChain() {
            return Json.read(json.get("chain"), v0 -> Json.list(v0, ProfileIdentity::of));
        }

        /** {@link #getChain()} を書く。null ならフィールドを除く */
        public DeliveryCheckResult withChain(List<ProfileIdentity> value) {
            put("chain", value);
            return this;
        }

        /** 規則ごとの指摘の数 */
        public List<CheckRule> getRules() {
            return Json.read(json.get("rules"), v0 -> Json.list(v0, CheckRule::of));
        }

        /** {@link #getRules()} を書く。null ならフィールドを除く */
        public DeliveryCheckResult withRules(List<CheckRule> value) {
            put("rules", value);
            return this;
        }

        /** 指摘 */
        public List<CheckFinding> getFindings() {
            return Json.read(json.get("findings"), v0 -> Json.list(v0, CheckFinding::of));
        }

        /** {@link #getFindings()} を書く。null ならフィールドを除く */
        public DeliveryCheckResult withFindings(List<CheckFinding> value) {
            put("findings", value);
            return this;
        }

        /** 指摘の数の全体 */
        public Long getTotal() {
            return Json.read(json.get("total"), Json::integer);
        }

        /** {@link #getTotal()} を書く。null ならフィールドを除く */
        public DeliveryCheckResult withTotal(Long value) {
            put("total", value);
            return this;
        }

        /** 続きの指摘の位置。続きがなければ書かない */
        public Long getNextOffset() {
            return Json.read(json.get("next_offset"), Json::integer);
        }

        /** {@link #getNextOffset()} を書く。null ならフィールドを除く */
        public DeliveryCheckResult withNextOffset(Long value) {
            put("next_offset", value);
            return this;
        }
    }

    /** 工事写真（JPEG）の Exif と XMP を読み、画素数・向き・撮影の日時・位置などを返す（#387）。画像は復号しない。図面のモジュールに置く。マイナーバージョン 55 から */
    public static final class PhotoRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PhotoRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PhotoRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PhotoRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public PhotoRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "photo");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public PhotoRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public PhotoRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public PhotoRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public PhotoRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public PhotoRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public PhotoRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** JPEG の入力の名前 */
        public String getInput() {
            return Json.read(json.get("input"), Json::string);
        }

        /** {@link #getInput()} を書く。null ならフィールドを除く */
        public PhotoRequest withInput(String value) {
            put("input", value);
            return this;
        }
    }

    /** 写真の情報。ファイルが持たない値は書かない */
    public static final class PhotoResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PhotoResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PhotoResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PhotoResult(json);
        }

        /** 空のオブジェクトから作る */
        public PhotoResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 画素の幅（フレームのヘッダー） */
        public Long getWidth() {
            return Json.read(json.get("width"), Json::integer);
        }

        /** {@link #getWidth()} を書く。null ならフィールドを除く */
        public PhotoResult withWidth(Long value) {
            put("width", value);
            return this;
        }

        /** 画素の高さ（フレームのヘッダー） */
        public Long getHeight() {
            return Json.read(json.get("height"), Json::integer);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public PhotoResult withHeight(Long value) {
            put("height", value);
            return this;
        }

        /** 向き（Exif の Orientation、1〜8） */
        public Long getOrientation() {
            return Json.read(json.get("orientation"), Json::integer);
        }

        /** {@link #getOrientation()} を書く。null ならフィールドを除く */
        public PhotoResult withOrientation(Long value) {
            put("orientation", value);
            return this;
        }

        /** 撮影の日時（YYYY-MM-DDTHH:MM:SS、時差があれば +09:00 などを足す） */
        public String getTaken() {
            return Json.read(json.get("taken"), Json::string);
        }

        /** {@link #getTaken()} を書く。null ならフィールドを除く */
        public PhotoResult withTaken(String value) {
            put("taken", value);
            return this;
        }

        /** 機器の作り手 */
        public String getMake() {
            return Json.read(json.get("make"), Json::string);
        }

        /** {@link #getMake()} を書く。null ならフィールドを除く */
        public PhotoResult withMake(String value) {
            put("make", value);
            return this;
        }

        /** 機器の型 */
        public String getModel() {
            return Json.read(json.get("model"), Json::string);
        }

        /** {@link #getModel()} を書く。null ならフィールドを除く */
        public PhotoResult withModel(String value) {
            put("model", value);
            return this;
        }

        /** 撮った位置（GPS の緯度・経度、度）。測地系は換算しない */
        public PhotoPosition getPosition() {
            return Json.read(json.get("position"), PhotoPosition::of);
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public PhotoResult withPosition(PhotoPosition value) {
            put("position", value);
            return this;
        }

        /** 撮った向き（度） */
        public Double getDirection() {
            return Json.read(json.get("direction"), Json::number);
        }

        /** {@link #getDirection()} を書く。null ならフィールドを除く */
        public PhotoResult withDirection(Double value) {
            put("direction", value);
            return this;
        }

        /** 向きの基準（T は真北、M は磁北） */
        public String getDirectionReference() {
            return Json.read(json.get("direction_reference"), Json::string);
        }

        /** {@link #getDirectionReference()} を書く。null ならフィールドを除く */
        public PhotoResult withDirectionReference(String value) {
            put("direction_reference", value);
            return this;
        }

        /** GPS の測地系の名前（GPSMapDatum） */
        public String getDatum() {
            return Json.read(json.get("datum"), Json::string);
        }

        /** {@link #getDatum()} を書く。null ならフィールドを除く */
        public PhotoResult withDatum(String value) {
            put("datum", value);
            return this;
        }

        /** XMP の性質。文書の順 */
        public List<PhotoProperty> getXmp() {
            return Json.read(json.get("xmp"), v0 -> Json.list(v0, PhotoProperty::of));
        }

        /** {@link #getXmp()} を書く。null ならフィールドを除く */
        public PhotoResult withXmp(List<PhotoProperty> value) {
            put("xmp", value);
            return this;
        }
    }

    /** 撮った位置 */
    public static final class PhotoPosition extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PhotoPosition(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PhotoPosition of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PhotoPosition(json);
        }

        /** 空のオブジェクトから作る */
        public PhotoPosition() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 緯度（度、北が正） */
        public Double getLatitude() {
            return Json.read(json.get("latitude"), Json::number);
        }

        /** {@link #getLatitude()} を書く。null ならフィールドを除く */
        public PhotoPosition withLatitude(Double value) {
            put("latitude", value);
            return this;
        }

        /** 経度（度、東が正） */
        public Double getLongitude() {
            return Json.read(json.get("longitude"), Json::number);
        }

        /** {@link #getLongitude()} を書く。null ならフィールドを除く */
        public PhotoPosition withLongitude(Double value) {
            put("longitude", value);
            return this;
        }

        /** 高さ（m、海面より下は負） */
        public Double getAltitude() {
            return Json.read(json.get("altitude"), Json::number);
        }

        /** {@link #getAltitude()} を書く。null ならフィールドを除く */
        public PhotoPosition withAltitude(Double value) {
            put("altitude", value);
            return this;
        }
    }

    /** XMP の性質 */
    public static final class PhotoProperty extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public PhotoProperty(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static PhotoProperty of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new PhotoProperty(json);
        }

        /** 空のオブジェクトから作る */
        public PhotoProperty() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 名前空間の URI */
        public String getNamespace() {
            return Json.read(json.get("namespace"), Json::string);
        }

        /** {@link #getNamespace()} を書く。null ならフィールドを除く */
        public PhotoProperty withNamespace(String value) {
            put("namespace", value);
            return this;
        }

        /** 接頭辞を除いた名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public PhotoProperty withName(String value) {
            put("name", value);
            return this;
        }

        /** 値。配列は最初の項目の値 */
        public String getValue() {
            return Json.read(json.get("value"), Json::string);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public PhotoProperty withValue(String value) {
            put("value", value);
            return this;
        }
    }

    /** 地質・土質調査のボーリング交換用データ（BED0500.DTD の XML）を読み、ボーリングの位置・標高と、地層・色調・観察記事・標準貫入試験・孔内水位を返す（#390）。ほかの試験と判定表は読まない。図面のモジュールに置く。マイナーバージョン 57 から */
    public static final class BoringRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BoringRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BoringRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BoringRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public BoringRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "boring");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public BoringRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public BoringRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public BoringRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public BoringRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public BoringRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public BoringRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** ボーリング交換用データの入力の名前 */
        public String getInput() {
            return Json.read(json.get("input"), Json::string);
        }

        /** {@link #getInput()} を書く。null ならフィールドを除く */
        public BoringRequest withInput(String value) {
            put("input", value);
            return this;
        }
    }

    /** 読んだボーリング。深さは地表からの m（GL.-m） */
    public static final class BoringResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BoringResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BoringResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BoringResult(json);
        }

        /** 空のオブジェクトから作る */
        public BoringResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 適用規格。文書の順 */
        public List<String> getStandards() {
            return Json.read(json.get("standards"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getStandards()} を書く。null ならフィールドを除く */
        public BoringResult withStandards(List<String> value) {
            put("standards", value);
            return this;
        }

        /** 公開フラグのコード */
        public String getPublication() {
            return Json.read(json.get("publication"), Json::string);
        }

        /** {@link #getPublication()} を書く。null ならフィールドを除く */
        public BoringResult withPublication(String value) {
            put("publication", value);
            return this;
        }

        /** 事業工事名 */
        public String getProject() {
            return Json.read(json.get("project"), Json::string);
        }

        /** {@link #getProject()} を書く。null ならフィールドを除く */
        public BoringResult withProject(String value) {
            put("project", value);
            return this;
        }

        /** 調査名 */
        public String getSurvey() {
            return Json.read(json.get("survey"), Json::string);
        }

        /** {@link #getSurvey()} を書く。null ならフィールドを除く */
        public BoringResult withSurvey(String value) {
            put("survey", value);
            return this;
        }

        /** ボーリング名 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BoringResult withName(String value) {
            put("name", value);
            return this;
        }

        /** ボーリング総数 */
        public Long getCount() {
            return Json.read(json.get("count"), Json::integer);
        }

        /** {@link #getCount()} を書く。null ならフィールドを除く */
        public BoringResult withCount(Long value) {
            put("count", value);
            return this;
        }

        /** ボーリング連番 */
        public Long getSerial() {
            return Json.read(json.get("serial"), Json::integer);
        }

        /** {@link #getSerial()} を書く。null ならフィールドを除く */
        public BoringResult withSerial(Long value) {
            put("serial", value);
            return this;
        }

        /** 孔口の位置。測地系は換算しない */
        public BoringPosition getPosition() {
            return Json.read(json.get("position"), BoringPosition::of);
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public BoringResult withPosition(BoringPosition value) {
            put("position", value);
            return this;
        }

        /** 位置の測地系 */
        public String getDatum() {
            return Json.read(json.get("datum"), Json::string);
        }

        /** {@link #getDatum()} を書く。null ならフィールドを除く */
        public BoringResult withDatum(String value) {
            put("datum", value);
            return this;
        }

        /** 調査位置の住所 */
        public String getAddress() {
            return Json.read(json.get("address"), Json::string);
        }

        /** {@link #getAddress()} を書く。null ならフィールドを除く */
        public BoringResult withAddress(String value) {
            put("address", value);
            return this;
        }

        /** 調査期間の始まりの日（YYYY-MM-DD） */
        public String getStart() {
            return Json.read(json.get("start"), Json::string);
        }

        /** {@link #getStart()} を書く。null ならフィールドを除く */
        public BoringResult withStart(String value) {
            put("start", value);
            return this;
        }

        /** 調査期間の終わりの日（YYYY-MM-DD） */
        public String getEnd() {
            return Json.read(json.get("end"), Json::string);
        }

        /** {@link #getEnd()} を書く。null ならフィールドを除く */
        public BoringResult withEnd(String value) {
            put("end", value);
            return this;
        }

        /** 孔口標高 */
        public BoringHeight getElevation() {
            return Json.read(json.get("elevation"), BoringHeight::of);
        }

        /** {@link #getElevation()} を書く。null ならフィールドを除く */
        public BoringResult withElevation(BoringHeight value) {
            put("elevation", value);
            return this;
        }

        /** 総削孔長（m） */
        public Double getLength() {
            return Json.read(json.get("length"), Json::number);
        }

        /** {@link #getLength()} を書く。null ならフィールドを除く */
        public BoringResult withLength(Double value) {
            put("length", value);
            return this;
        }

        /** 削孔の角度（度） */
        public Double getAngle() {
            return Json.read(json.get("angle"), Json::number);
        }

        /** {@link #getAngle()} を書く。null ならフィールドを除く */
        public BoringResult withAngle(Double value) {
            put("angle", value);
            return this;
        }

        /** 削孔の方位（度） */
        public Double getDirection() {
            return Json.read(json.get("direction"), Json::number);
        }

        /** {@link #getDirection()} を書く。null ならフィールドを除く */
        public BoringResult withDirection(Double value) {
            put("direction", value);
            return this;
        }

        /** 工学的地質区分名・現場土質名。文書の順 */
        public List<BoringLayer> getLayers() {
            return Json.read(json.get("layers"), v0 -> Json.list(v0, BoringLayer::of));
        }

        /** {@link #getLayers()} を書く。null ならフィールドを除く */
        public BoringResult withLayers(List<BoringLayer> value) {
            put("layers", value);
            return this;
        }

        /** 色調。文書の順 */
        public List<BoringColor> getColors() {
            return Json.read(json.get("colors"), v0 -> Json.list(v0, BoringColor::of));
        }

        /** {@link #getColors()} を書く。null ならフィールドを除く */
        public BoringResult withColors(List<BoringColor> value) {
            put("colors", value);
            return this;
        }

        /** 観察記事。文書の順 */
        public List<BoringObservation> getObservations() {
            return Json.read(json.get("observations"), v0 -> Json.list(v0, BoringObservation::of));
        }

        /** {@link #getObservations()} を書く。null ならフィールドを除く */
        public BoringResult withObservations(List<BoringObservation> value) {
            put("observations", value);
            return this;
        }

        /** 標準貫入試験。文書の順 */
        public List<BoringPenetration> getPenetrations() {
            return Json.read(json.get("penetrations"), v0 -> Json.list(v0, BoringPenetration::of));
        }

        /** {@link #getPenetrations()} を書く。null ならフィールドを除く */
        public BoringResult withPenetrations(List<BoringPenetration> value) {
            put("penetrations", value);
            return this;
        }

        /** 孔内水位。文書の順 */
        public List<BoringWaterLevel> getWaterLevels() {
            return Json.read(json.get("water_levels"), v0 -> Json.list(v0, BoringWaterLevel::of));
        }

        /** {@link #getWaterLevels()} を書く。null ならフィールドを除く */
        public BoringResult withWaterLevels(List<BoringWaterLevel> value) {
            put("water_levels", value);
            return this;
        }
    }

    /** 経度・緯度（度）。度・分・秒から求める */
    public static final class BoringPosition extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BoringPosition(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BoringPosition of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BoringPosition(json);
        }

        /** 空のオブジェクトから作る */
        public BoringPosition() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 緯度（度、北が正） */
        public Double getLatitude() {
            return Json.read(json.get("latitude"), Json::number);
        }

        /** {@link #getLatitude()} を書く。null ならフィールドを除く */
        public BoringPosition withLatitude(Double value) {
            put("latitude", value);
            return this;
        }

        /** 経度（度、東が正） */
        public Double getLongitude() {
            return Json.read(json.get("longitude"), Json::number);
        }

        /** {@link #getLongitude()} を書く。null ならフィールドを除く */
        public BoringPosition withLongitude(Double value) {
            put("longitude", value);
            return this;
        }
    }

    /**
     * 測地系。tokyo は日本測地系（コード 00）、jgd2000・jgd2011・jgd2024 は世界測地系（コード 01〜03）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class BoringDatum {
        private BoringDatum() {}

        public static final String TOKYO = "tokyo";

        public static final String JGD2000 = "jgd2000";

        public static final String JGD2011 = "jgd2011";

        public static final String JGD2024 = "jgd2024";
    }

    /** 標高と、その基準と成果（決定 0019） */
    public static final class BoringHeight extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BoringHeight(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BoringHeight of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BoringHeight(json);
        }

        /** 空のオブジェクトから作る */
        public BoringHeight() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 標高（m） */
        public Double getValue() {
            return Json.read(json.get("value"), Json::number);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public BoringHeight withValue(Double value) {
            put("value", value);
            return this;
        }

        /** 高さの基準。孔口標高は tokyo_bay（東京湾平均海面）とする */
        public String getDatum() {
            return Json.read(json.get("datum"), Json::string);
        }

        /** {@link #getDatum()} を書く。null ならフィールドを除く */
        public BoringHeight withDatum(String value) {
            put("datum", value);
            return this;
        }

        /** 成果。測地系が jgd2024 なら survey_2024、そうでなければ調査の日から仮定する */
        public String getRealization() {
            return Json.read(json.get("realization"), Json::string);
        }

        /** {@link #getRealization()} を書く。null ならフィールドを除く */
        public BoringHeight withRealization(String value) {
            put("realization", value);
            return this;
        }
    }

    /**
     * 高さの基準（決定 0019）。tokyo_bay は東京湾平均海面（T.P.）、island は離島の独自の平均海面、ellipsoid は楕円体（GRS80）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class HeightDatum {
        private HeightDatum() {}

        public static final String TOKYO_BAY = "tokyo_bay";

        public static final String ISLAND = "island";

        public static final String ELLIPSOID = "ellipsoid";
    }

    /**
     * 標高の成果（決定 0019）。survey_2011 は測地成果2011（2025-03-31 まで）、survey_2024 は測地成果2024（2025-04-01 から）
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class HeightRealization {
        private HeightRealization() {}

        public static final String SURVEY_2011 = "survey_2011";

        public static final String SURVEY_2024 = "survey_2024";
    }

    /** 地層の区間。上端は 1 つ前の区間の下端（最初は 0） */
    public static final class BoringLayer extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BoringLayer(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BoringLayer of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BoringLayer(json);
        }

        /** 空のオブジェクトから作る */
        public BoringLayer() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 下端の深さ（m） */
        public Double getBottom() {
            return Json.read(json.get("bottom"), Json::number);
        }

        /** {@link #getBottom()} を書く。null ならフィールドを除く */
        public BoringLayer withBottom(Double value) {
            put("bottom", value);
            return this;
        }

        /** 工学的地質区分名・現場土質名 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BoringLayer withName(String value) {
            put("name", value);
            return this;
        }

        /** 記号 */
        public String getSymbol() {
            return Json.read(json.get("symbol"), Json::string);
        }

        /** {@link #getSymbol()} を書く。null ならフィールドを除く */
        public BoringLayer withSymbol(String value) {
            put("symbol", value);
            return this;
        }
    }

    /** 色調の区間 */
    public static final class BoringColor extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BoringColor(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BoringColor of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BoringColor(json);
        }

        /** 空のオブジェクトから作る */
        public BoringColor() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 下端の深さ（m） */
        public Double getBottom() {
            return Json.read(json.get("bottom"), Json::number);
        }

        /** {@link #getBottom()} を書く。null ならフィールドを除く */
        public BoringColor withBottom(Double value) {
            put("bottom", value);
            return this;
        }

        /** 色調の名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public BoringColor withName(String value) {
            put("name", value);
            return this;
        }
    }

    /** 観察記事 */
    public static final class BoringObservation extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BoringObservation(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BoringObservation of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BoringObservation(json);
        }

        /** 空のオブジェクトから作る */
        public BoringObservation() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 上端の深さ（m） */
        public Double getTop() {
            return Json.read(json.get("top"), Json::number);
        }

        /** {@link #getTop()} を書く。null ならフィールドを除く */
        public BoringObservation withTop(Double value) {
            put("top", value);
            return this;
        }

        /** 下端の深さ（m） */
        public Double getBottom() {
            return Json.read(json.get("bottom"), Json::number);
        }

        /** {@link #getBottom()} を書く。null ならフィールドを除く */
        public BoringObservation withBottom(Double value) {
            put("bottom", value);
            return this;
        }

        /** 記事 */
        public String getText() {
            return Json.read(json.get("text"), Json::string);
        }

        /** {@link #getText()} を書く。null ならフィールドを除く */
        public BoringObservation withText(String value) {
            put("text", value);
            return this;
        }
    }

    /** 標準貫入試験 */
    public static final class BoringPenetration extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BoringPenetration(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BoringPenetration of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BoringPenetration(json);
        }

        /** 空のオブジェクトから作る */
        public BoringPenetration() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 開始の深さ（m） */
        public Double getDepth() {
            return Json.read(json.get("depth"), Json::number);
        }

        /** {@link #getDepth()} を書く。null ならフィールドを除く */
        public BoringPenetration withDepth(Double value) {
            put("depth", value);
            return this;
        }

        /** 合計の打撃回数 */
        public Long getBlows() {
            return Json.read(json.get("blows"), Json::integer);
        }

        /** {@link #getBlows()} を書く。null ならフィールドを除く */
        public BoringPenetration withBlows(Long value) {
            put("blows", value);
            return this;
        }

        /** 合計の貫入量（mm） */
        public Double getPenetration() {
            return Json.read(json.get("penetration"), Json::number);
        }

        /** {@link #getPenetration()} を書く。null ならフィールドを除く */
        public BoringPenetration withPenetration(Double value) {
            put("penetration", value);
            return this;
        }
    }

    /** 孔内水位 */
    public static final class BoringWaterLevel extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public BoringWaterLevel(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static BoringWaterLevel of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new BoringWaterLevel(json);
        }

        /** 空のオブジェクトから作る */
        public BoringWaterLevel() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 測定の日（YYYY-MM-DD） */
        public String getDate() {
            return Json.read(json.get("date"), Json::string);
        }

        /** {@link #getDate()} を書く。null ならフィールドを除く */
        public BoringWaterLevel withDate(String value) {
            put("date", value);
            return this;
        }

        /** 削孔状況のコード */
        public String getState() {
            return Json.read(json.get("state"), Json::string);
        }

        /** {@link #getState()} を書く。null ならフィールドを除く */
        public BoringWaterLevel withState(String value) {
            put("state", value);
            return this;
        }

        /** 水位の深さ（m）。地表より高ければ負。水位がなければ書かない */
        public Double getDepth() {
            return Json.read(json.get("depth"), Json::number);
        }

        /** {@link #getDepth()} を書く。null ならフィールドを除く */
        public BoringWaterLevel withDepth(Double value) {
            put("depth", value);
            return this;
        }

        /** 水位種別・備考 */
        public String getNote() {
            return Json.read(json.get("note"), Json::string);
        }

        /** {@link #getNote()} を書く。null ならフィールドを除く */
        public BoringWaterLevel withNote(String value) {
            put("note", value);
            return this;
        }
    }

    /** 管理ファイルの要約 */
    public static final class DeliveryManaged extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeliveryManaged(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeliveryManaged of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeliveryManaged(json);
        }

        /** 空のオブジェクトから作る */
        public DeliveryManaged() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 成果品の中の名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public DeliveryManaged withName(String value) {
            put("name", value);
            return this;
        }

        /** 文書型宣言の DTD の名前 */
        public String getDoctype() {
            return Json.read(json.get("doctype"), Json::string);
        }

        /** {@link #getDoctype()} を書く。null ならフィールドを除く */
        public DeliveryManaged withDoctype(String value) {
            put("doctype", value);
            return this;
        }

        /** 根の要素の名前 */
        public String getRoot() {
            return Json.read(json.get("root"), Json::string);
        }

        /** {@link #getRoot()} を書く。null ならフィールドを除く */
        public DeliveryManaged withRoot(String value) {
            put("root", value);
            return this;
        }

        /** 要素の記録の数 */
        public Long getRecords() {
            return Json.read(json.get("records"), Json::integer);
        }

        /** {@link #getRecords()} を書く。null ならフィールドを除く */
        public DeliveryManaged withRecords(Long value) {
            put("records", value);
            return this;
        }

        /** ファイルの名前の形の値の数 */
        public Long getLinks() {
            return Json.read(json.get("links"), Json::integer);
        }

        /** {@link #getLinks()} を書く。null ならフィールドを除く */
        public DeliveryManaged withLinks(Long value) {
            put("links", value);
            return this;
        }

        /** 成果品の中に見つからないファイルの名前。書いた順 */
        public List<String> getMissing() {
            return Json.read(json.get("missing"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getMissing()} を書く。null ならフィールドを除く */
        public DeliveryManaged withMissing(List<String> value) {
            put("missing", value);
            return this;
        }
    }

    /** open で開いた CityGML・基盤地図情報（GML）・拡張 DM・GeoJSON・SIMA・GeoTIFF の文書（決定 0233）の地理の領域モデルの要約と、id で指した地物の中身を返す。土木・地理のモジュールに置く（決定 0253）。マイナーバージョン 52 から */
    public static final class GeoRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public GeoRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static GeoRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new GeoRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public GeoRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "geo");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public GeoRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public GeoRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public GeoRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public GeoRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public GeoRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public GeoRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** open で開いた CityGML・基盤地図情報（GML）・拡張 DM・GeoJSON・SIMA・GeoTIFF の文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public GeoRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 中身を返す地物の ID */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public GeoRequest withId(String value) {
            put("id", value);
            return this;
        }
    }

    /** 地理の領域モデルの要約 */
    public static final class GeoResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public GeoResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static GeoResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new GeoResult(json);
        }

        /** 空のオブジェクトから作る */
        public GeoResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 平面の座標系の EPSG のコード。分からなければ書かない */
        public Long getCrs() {
            return Json.read(json.get("crs"), Json::integer);
        }

        /** {@link #getCrs()} を書く。null ならフィールドを除く */
        public GeoResult withCrs(Long value) {
            put("crs", value);
            return this;
        }

        /** 高さの座標系の EPSG のコード。分からなければ書かない */
        public Long getHeight() {
            return Json.read(json.get("height"), Json::integer);
        }

        /** {@link #getHeight()} を書く。null ならフィールドを除く */
        public GeoResult withHeight(Long value) {
            put("height", value);
            return this;
        }

        /** 地物の数 */
        public Long getFeatures() {
            return Json.read(json.get("features"), Json::integer);
        }

        /** {@link #getFeatures()} を書く。null ならフィールドを除く */
        public GeoResult withFeatures(Long value) {
            put("features", value);
            return this;
        }

        /** 地物の型ごとの数。型の名前の順 */
        public List<GeoKind> getKinds() {
            return Json.read(json.get("kinds"), v0 -> Json.list(v0, GeoKind::of));
        }

        /** {@link #getKinds()} を書く。null ならフィールドを除く */
        public GeoResult withKinds(List<GeoKind> value) {
            put("kinds", value);
            return this;
        }

        /** id で指した地物の中身 */
        public GeoFeature getFeature() {
            return Json.read(json.get("feature"), GeoFeature::of);
        }

        /** {@link #getFeature()} を書く。null ならフィールドを除く */
        public GeoResult withFeature(GeoFeature value) {
            put("feature", value);
            return this;
        }
    }

    /** 地物の型と数 */
    public static final class GeoKind extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public GeoKind(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static GeoKind of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new GeoKind(json);
        }

        /** 空のオブジェクトから作る */
        public GeoKind() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 型。名前空間の接頭辞をつけた元の名前 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public GeoKind withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 地物の数 */
        public Long getCount() {
            return Json.read(json.get("count"), Json::integer);
        }

        /** {@link #getCount()} を書く。null ならフィールドを除く */
        public GeoKind withCount(Long value) {
            put("count", value);
            return this;
        }
    }

    /** 地物の中身 */
    public static final class GeoFeature extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public GeoFeature(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static GeoFeature of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new GeoFeature(json);
        }

        /** 空のオブジェクトから作る */
        public GeoFeature() {
            super(new LinkedHashMap<String, Object>());
        }

        /** ID */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public GeoFeature withId(String value) {
            put("id", value);
            return this;
        }

        /** 型 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public GeoFeature withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 分類コード。元の値の文字のまま */
        public String getCode() {
            return Json.read(json.get("code"), Json::string);
        }

        /** {@link #getCode()} を書く。null ならフィールドを除く */
        public GeoFeature withCode(String value) {
            put("code", value);
            return this;
        }

        /** 名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public GeoFeature withName(String value) {
            put("name", value);
            return this;
        }

        /** 親の地物の ID */
        public String getParent() {
            return Json.read(json.get("parent"), Json::string);
        }

        /** {@link #getParent()} を書く。null ならフィールドを除く */
        public GeoFeature withParent(String value) {
            put("parent", value);
            return this;
        }

        /** 子の地物の数 */
        public Long getChildren() {
            return Json.read(json.get("children"), Json::integer);
        }

        /** {@link #getChildren()} を書く。null ならフィールドを除く */
        public GeoFeature withChildren(Long value) {
            put("children", value);
            return this;
        }

        /** 属性。入力の順 */
        public List<GeoAttribute> getAttributes() {
            return Json.read(json.get("attributes"), v0 -> Json.list(v0, GeoAttribute::of));
        }

        /** {@link #getAttributes()} を書く。null ならフィールドを除く */
        public GeoFeature withAttributes(List<GeoAttribute> value) {
            put("attributes", value);
            return this;
        }

        /** 形。入力の順 */
        public List<GeoGeometry> getGeometries() {
            return Json.read(json.get("geometries"), v0 -> Json.list(v0, GeoGeometry::of));
        }

        /** {@link #getGeometries()} を書く。null ならフィールドを除く */
        public GeoFeature withGeometries(List<GeoGeometry> value) {
            put("geometries", value);
            return this;
        }
    }

    /** 属性 */
    public static final class GeoAttribute extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public GeoAttribute(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static GeoAttribute of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new GeoAttribute(json);
        }

        /** 空のオブジェクトから作る */
        public GeoAttribute() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 名前。接頭辞をつけた元の名前 */
        public String getName() {
            return Json.read(json.get("name"), Json::string);
        }

        /** {@link #getName()} を書く。null ならフィールドを除く */
        public GeoAttribute withName(String value) {
            put("name", value);
            return this;
        }

        /** 値の型 */
        public String getKind() {
            return Json.read(json.get("kind"), Json::string);
        }

        /** {@link #getKind()} を書く。null ならフィールドを除く */
        public GeoAttribute withKind(String value) {
            put("kind", value);
            return this;
        }

        /** 値の文字 */
        public String getValue() {
            return Json.read(json.get("value"), Json::string);
        }

        /** {@link #getValue()} を書く。null ならフィールドを除く */
        public GeoAttribute withValue(String value) {
            put("value", value);
            return this;
        }

        /** 単位つきの量の単位 */
        public String getUnit() {
            return Json.read(json.get("unit"), Json::string);
        }

        /** {@link #getUnit()} を書く。null ならフィールドを除く */
        public GeoAttribute withUnit(String value) {
            put("unit", value);
            return this;
        }

        /** コードの一覧（codeSpace） */
        public String getSpace() {
            return Json.read(json.get("space"), Json::string);
        }

        /** {@link #getSpace()} を書く。null ならフィールドを除く */
        public GeoAttribute withSpace(String value) {
            put("space", value);
            return this;
        }
    }

    /**
     * 属性の値の型
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class GeoValueKind {
        private GeoValueKind() {}

        public static final String TEXT = "text";

        public static final String INTEGER = "integer";

        public static final String REAL = "real";

        public static final String BOOL = "bool";

        public static final String DATE = "date";

        public static final String CODE = "code";

        public static final String MEASURE = "measure";
    }

    /**
     * 形の種類
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class GeoForm {
        private GeoForm() {}

        public static final String POINT = "point";

        public static final String LINE = "line";

        public static final String AREA = "area";

        public static final String SOLID = "solid";
    }

    /** 形の要約 */
    public static final class GeoGeometry extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public GeoGeometry(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static GeoGeometry of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new GeoGeometry(json);
        }

        /** 空のオブジェクトから作る */
        public GeoGeometry() {
            super(new LinkedHashMap<String, Object>());
        }

        /** LOD。2D の地物は書かない */
        public Long getLod() {
            return Json.read(json.get("lod"), Json::integer);
        }

        /** {@link #getLod()} を書く。null ならフィールドを除く */
        public GeoGeometry withLod(Long value) {
            put("lod", value);
            return this;
        }

        /** 形の種類 */
        public String getForm() {
            return Json.read(json.get("form"), Json::string);
        }

        /** {@link #getForm()} を書く。null ならフィールドを除く */
        public GeoGeometry withForm(String value) {
            put("form", value);
            return this;
        }

        /** 点の数。立体と面の集まりは、面の輪の点の数の和 */
        public Long getPoints() {
            return Json.read(json.get("points"), Json::integer);
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public GeoGeometry withPoints(Long value) {
            put("points", value);
            return this;
        }

        /** 立体と面の集まりの面の数 */
        public Long getFaces() {
            return Json.read(json.get("faces"), Json::integer);
        }

        /** {@link #getFaces()} を書く。null ならフィールドを除く */
        public GeoGeometry withFaces(Long value) {
            put("faces", value);
            return this;
        }
    }

    /** open で開いた J-LandXML・IFC4.3・SIMA の文書の線形から、平面図・縦断図・横断図の図面モデルを作り（決定 0231）、用紙を 1 枚選んで新しい DXF の文書として開く（決定 0239）。尺度・文字の高さ・測点の間隔は、プロファイルを渡せば語彙 civil-drawing と text-height から読み、渡さなければ作図の慣習の値にする。縦断図は用紙の要素に焼き込む（決定 0238）。書いたファイルは blobs で返す。作った文書は scene と check に渡せる。図面のモジュールに置く。マイナーバージョン 51 から */
    public static final class CivilDrawingRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilDrawingRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilDrawingRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilDrawingRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public CivilDrawingRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "civil_drawing");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public CivilDrawingRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public CivilDrawingRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public CivilDrawingRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public CivilDrawingRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public CivilDrawingRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public CivilDrawingRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** open で開いた J-LandXML・IFC4.3・SIMA の文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public CivilDrawingRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** doc の線形の ID。文書に線形が 1 つなら書かなくてよい */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public CivilDrawingRequest withId(String value) {
            put("id", value);
            return this;
        }

        /** 書く用紙の名前（結果の sheets の 1 つ）。書かなければ平面図 */
        public String getSheet() {
            return Json.read(json.get("sheet"), Json::string);
        }

        /** {@link #getSheet()} を書く。null ならフィールドを除く */
        public CivilDrawingRequest withSheet(String value) {
            put("sheet", value);
            return this;
        }

        /** 作る文書の名前 */
        public String getTo() {
            return Json.read(json.get("to"), Json::string);
        }

        /** {@link #getTo()} を書く。null ならフィールドを除く */
        public CivilDrawingRequest withTo(String value) {
            put("to", value);
            return this;
        }

        /** プロファイルの入力の名前の列（zm_push で渡した profile.json）。extends で指す先も、すべて渡す */
        public List<String> getProfiles() {
            return Json.read(json.get("profiles"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getProfiles()} を書く。null ならフィールドを除く */
        public CivilDrawingRequest withProfiles(List<String> value) {
            put("profiles", value);
            return this;
        }

        /** 作図の値に使うプロファイル。profiles の中から選ぶ。profiles と一緒に書く */
        public ProfileRef getProfile() {
            return Json.read(json.get("profile"), ProfileRef::of);
        }

        /** {@link #getProfile()} を書く。null ならフィールドを除く */
        public CivilDrawingRequest withProfile(ProfileRef value) {
            put("profile", value);
            return this;
        }
    }

    /** 作った文書。書いたファイルは blobs の file で返す */
    public static final class CivilDrawingResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilDrawingResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilDrawingResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilDrawingResult(json);
        }

        /** 空のオブジェクトから作る */
        public CivilDrawingResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 作った文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public CivilDrawingResult withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 書いた形式の名前。今は dxf */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public CivilDrawingResult withFormat(String value) {
            put("format", value);
            return this;
        }

        /** 書いたファイルのハッシュ。apply の前提条件に使う */
        public String getHash() {
            return Json.read(json.get("hash"), Json::string);
        }

        /** {@link #getHash()} を書く。null ならフィールドを除く */
        public CivilDrawingResult withHash(String value) {
            put("hash", value);
            return this;
        }

        /** 書いた要素の数 */
        public Long getElements() {
            return Json.read(json.get("elements"), Json::integer);
        }

        /** {@link #getElements()} を書く。null ならフィールドを除く */
        public CivilDrawingResult withElements(Long value) {
            put("elements", value);
            return this;
        }

        /** 図を作った線形の ID */
        public String getAlignment() {
            return Json.read(json.get("alignment"), Json::string);
        }

        /** {@link #getAlignment()} を書く。null ならフィールドを除く */
        public CivilDrawingResult withAlignment(String value) {
            put("alignment", value);
            return this;
        }

        /** 作った用紙の名前。図を描ける順（平面図・縦断図・横断図） */
        public List<String> getSheets() {
            return Json.read(json.get("sheets"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getSheets()} を書く。null ならフィールドを除く */
        public CivilDrawingResult withSheets(List<String> value) {
            put("sheets", value);
            return this;
        }

        /** 書いた用紙の名前 */
        public String getSheet() {
            return Json.read(json.get("sheet"), Json::string);
        }

        /** {@link #getSheet()} を書く。null ならフィールドを除く */
        public CivilDrawingResult withSheet(String value) {
            put("sheet", value);
            return this;
        }

        /** 使った作図の値 */
        public CivilDrawingOptions getOptions() {
            return Json.read(json.get("options"), CivilDrawingOptions::of);
        }

        /** {@link #getOptions()} を書く。null ならフィールドを除く */
        public CivilDrawingResult withOptions(CivilDrawingOptions value) {
            put("options", value);
            return this;
        }

        /** 作図の値を読んだプロファイルの、extends を解いた鎖。基から順。プロファイルを渡さなければ書かない */
        public List<ProfileIdentity> getProfile() {
            return Json.read(json.get("profile"), v0 -> Json.list(v0, ProfileIdentity::of));
        }

        /** {@link #getProfile()} を書く。null ならフィールドを除く */
        public CivilDrawingResult withProfile(List<ProfileIdentity> value) {
            put("profile", value);
            return this;
        }
    }

    /** 土木の図の作図の値 */
    public static final class CivilDrawingOptions extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public CivilDrawingOptions(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static CivilDrawingOptions of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new CivilDrawingOptions(json);
        }

        /** 空のオブジェクトから作る */
        public CivilDrawingOptions() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 平面図の尺度の分母 */
        public Double getPlan() {
            return Json.read(json.get("plan"), Json::number);
        }

        /** {@link #getPlan()} を書く。null ならフィールドを除く */
        public CivilDrawingOptions withPlan(Double value) {
            put("plan", value);
            return this;
        }

        /** 縦断図の横の尺度の分母 */
        public Double getHorizontal() {
            return Json.read(json.get("horizontal"), Json::number);
        }

        /** {@link #getHorizontal()} を書く。null ならフィールドを除く */
        public CivilDrawingOptions withHorizontal(Double value) {
            put("horizontal", value);
            return this;
        }

        /** 縦断図の縦の尺度の分母 */
        public Double getVertical() {
            return Json.read(json.get("vertical"), Json::number);
        }

        /** {@link #getVertical()} を書く。null ならフィールドを除く */
        public CivilDrawingOptions withVertical(Double value) {
            put("vertical", value);
            return this;
        }

        /** 横断図の尺度の分母 */
        public Double getCrossSection() {
            return Json.read(json.get("cross_section"), Json::number);
        }

        /** {@link #getCrossSection()} を書く。null ならフィールドを除く */
        public CivilDrawingOptions withCrossSection(Double value) {
            put("cross_section", value);
            return this;
        }

        /** 文字の高さ（mm） */
        public Double getTextHeight() {
            return Json.read(json.get("text_height"), Json::number);
        }

        /** {@link #getTextHeight()} を書く。null ならフィールドを除く */
        public CivilDrawingOptions withTextHeight(Double value) {
            put("text_height", value);
            return this;
        }

        /** 測点の間隔（メートル） */
        public Double getStationPitch() {
            return Json.read(json.get("station_pitch"), Json::number);
        }

        /** {@link #getStationPitch()} を書く。null ならフィールドを除く */
        public CivilDrawingOptions withStationPitch(Double value) {
            put("station_pitch", value);
            return this;
        }
    }

    /** 開いた点群と、土木の文書の TIN の標高の差を求め、プロファイルの surface-elevation の規則の区分ごとに集計して、規格値と比べる（決定 0234）。点群のモジュールに置く（決定 0253）。マイナーバージョン 50 から */
    public static final class DeviationRequest extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeviationRequest(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeviationRequest of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeviationRequest(json);
        }

        /** タグのフィールドだけを持つオブジェクトから作る */
        public DeviationRequest() {
            super(new LinkedHashMap<String, Object>());
            json.put("op", "deviation");
        }

        /** メッセージのスキーマのメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public DeviationRequest withV(Long value) {
            put("v", value);
            return this;
        }

        /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
        public Budget getBudget() {
            return Json.read(json.get("budget"), Budget::of);
        }

        /** {@link #getBudget()} を書く。null ならフィールドを除く */
        public DeviationRequest withBudget(Budget value) {
            put("budget", value);
            return this;
        }

        /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
        public Boolean getPartial() {
            return Json.read(json.get("partial"), Json::bool);
        }

        /** {@link #getPartial()} を書く。null ならフィールドを除く */
        public DeviationRequest withPartial(Boolean value) {
            put("partial", value);
            return this;
        }

        /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
        public Long getMaxPlaces() {
            return Json.read(json.get("max_places"), Json::integer);
        }

        /** {@link #getMaxPlaces()} を書く。null ならフィールドを除く */
        public DeviationRequest withMaxPlaces(Long value) {
            put("max_places", value);
            return this;
        }

        /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
        public Long getTimeLimitMs() {
            return Json.read(json.get("time_limit_ms"), Json::integer);
        }

        /** {@link #getTimeLimitMs()} を書く。null ならフィールドを除く */
        public DeviationRequest withTimeLimitMs(Long value) {
            put("time_limit_ms", value);
            return this;
        }

        /** op の名前 */
        public String getOp() {
            return Json.read(json.get("op"), Json::string);
        }

        /** {@link #getOp()} を書く。null ならフィールドを除く */
        public DeviationRequest withOp(String value) {
            put("op", value);
            return this;
        }

        /** open で開いた点群の文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public DeviationRequest withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** 設計面の TIN */
        public DeviationSurface getSurface() {
            return Json.read(json.get("surface"), DeviationSurface::of);
        }

        /** {@link #getSurface()} を書く。null ならフィールドを除く */
        public DeviationRequest withSurface(DeviationSurface value) {
            put("surface", value);
            return this;
        }

        /** プロファイルの入力の名前の列（zm_push で渡した profile.json）。extends で指す先も、すべて渡す */
        public List<String> getProfiles() {
            return Json.read(json.get("profiles"), v0 -> Json.list(v0, Json::string));
        }

        /** {@link #getProfiles()} を書く。null ならフィールドを除く */
        public DeviationRequest withProfiles(List<String> value) {
            put("profiles", value);
            return this;
        }

        /** 規格値に使うプロファイル。profiles の中から選ぶ */
        public ProfileRef getProfile() {
            return Json.read(json.get("profile"), ProfileRef::of);
        }

        /** {@link #getProfile()} を書く。null ならフィールドを除く */
        public DeviationRequest withProfile(ProfileRef value) {
            put("profile", value);
            return this;
        }

        /** 工種の名前。規則の work と比べ、同じものだけを使う */
        public String getWork() {
            return Json.read(json.get("work"), Json::string);
        }

        /** {@link #getWork()} を書く。null ならフィールドを除く */
        public DeviationRequest withWork(String value) {
            put("work", value);
            return this;
        }

        /** 返す最初の評価した点の位置。前の応答の next_offset を渡す。書かなければ 0 */
        public Long getOffset() {
            return Json.read(json.get("offset"), Json::integer);
        }

        /** {@link #getOffset()} を書く。null ならフィールドを除く */
        public DeviationRequest withOffset(Long value) {
            put("offset", value);
            return this;
        }

        /** 返す評価した点の数の上限。書かなければ点を返さない */
        public Long getLimit() {
            return Json.read(json.get("limit"), Json::integer);
        }

        /** {@link #getLimit()} を書く。null ならフィールドを除く */
        public DeviationRequest withLimit(Long value) {
            put("limit", value);
            return this;
        }

        /** 差の色の段で点を塗った 3D のシーンも返す。点の選び方は点群の scene3d と同じ。89 から */
        public DeviationScene3d getScene3d() {
            return Json.read(json.get("scene3d"), DeviationScene3d::of);
        }

        /** {@link #getScene3d()} を書く。null ならフィールドを除く */
        public DeviationRequest withScene3d(DeviationScene3d value) {
            put("scene3d", value);
            return this;
        }

        /** 評価した点の返し方。省略または json は従来どおり differences に返す。arrow または tsv を指定すると differences は空にし、blobs に評価した点の表の blob を登録して blob に番号を返す。マイナーバージョン 118 から */
        public String getFormat() {
            return Json.read(json.get("format"), Json::string);
        }

        /** {@link #getFormat()} を書く。null ならフィールドを除く */
        public DeviationRequest withFormat(String value) {
            put("format", value);
            return this;
        }
    }

    /** 設計面の TIN を持つ文書と、TIN の ID */
    public static final class DeviationSurface extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeviationSurface(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeviationSurface of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeviationSurface(json);
        }

        /** 空のオブジェクトから作る */
        public DeviationSurface() {
            super(new LinkedHashMap<String, Object>());
        }

        /** open で開いた土木の文書の名前 */
        public String getDoc() {
            return Json.read(json.get("doc"), Json::string);
        }

        /** {@link #getDoc()} を書く。null ならフィールドを除く */
        public DeviationSurface withDoc(String value) {
            put("doc", value);
            return this;
        }

        /** TIN の ID。civil の surfaces の id */
        public String getId() {
            return Json.read(json.get("id"), Json::string);
        }

        /** {@link #getId()} を書く。null ならフィールドを除く */
        public DeviationSurface withId(String value) {
            put("id", value);
            return this;
        }
    }

    /** 標高の差の、規則の区分ごとの集計と指摘。合格・適合とは言わない */
    public static final class DeviationResult extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeviationResult(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeviationResult of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeviationResult(json);
        }

        /** 空のオブジェクトから作る */
        public DeviationResult() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 使ったプロファイルの鎖。extends の基から順 */
        public List<ProfileIdentity> getChain() {
            return Json.read(json.get("chain"), v0 -> Json.list(v0, ProfileIdentity::of));
        }

        /** {@link #getChain()} を書く。null ならフィールドを除く */
        public DeviationResult withChain(List<ProfileIdentity> value) {
            put("chain", value);
            return this;
        }

        /** 点群の点の数 */
        public Long getPoints() {
            return Json.read(json.get("points"), Json::integer);
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public DeviationResult withPoints(Long value) {
            put("points", value);
            return this;
        }

        /** TIN の外なので評価しなかった点の数 */
        public Long getOutside() {
            return Json.read(json.get("outside"), Json::integer);
        }

        /** {@link #getOutside()} を書く。null ならフィールドを除く */
        public DeviationResult withOutside(Long value) {
            put("outside", value);
            return this;
        }

        /** どの規則の勾配にも入らない三角形の上なので評価しなかった点の数 */
        public Long getUnmatched() {
            return Json.read(json.get("unmatched"), Json::integer);
        }

        /** {@link #getUnmatched()} を書く。null ならフィールドを除く */
        public DeviationResult withUnmatched(Long value) {
            put("unmatched", value);
            return this;
        }

        /** 区分の境の近く（規則の exclude の内）なので除いた点の数 */
        public Long getExcluded() {
            return Json.read(json.get("excluded"), Json::integer);
        }

        /** {@link #getExcluded()} を書く。null ならフィールドを除く */
        public DeviationResult withExcluded(Long value) {
            put("excluded", value);
            return this;
        }

        /** 規則ごとの集計。プロファイルの順。使えない規則は持たず、profile.rule.unsupported の診断で返す */
        public List<DeviationRule> getRules() {
            return Json.read(json.get("rules"), v0 -> Json.list(v0, DeviationRule::of));
        }

        /** {@link #getRules()} を書く。null ならフィールドを除く */
        public DeviationResult withRules(List<DeviationRule> value) {
            put("rules", value);
            return this;
        }

        /** 指摘。規則の順。規格値を外れれば profile.surface-elevation.invalid、確認できなければ profile.surface-elevation.unsupported */
        public List<CheckFinding> getFindings() {
            return Json.read(json.get("findings"), v0 -> Json.list(v0, CheckFinding::of));
        }

        /** {@link #getFindings()} を書く。null ならフィールドを除く */
        public DeviationResult withFindings(List<CheckFinding> value) {
            put("findings", value);
            return this;
        }

        /** 評価した点の数 */
        public Long getEvaluated() {
            return Json.read(json.get("evaluated"), Json::integer);
        }

        /** {@link #getEvaluated()} を書く。null ならフィールドを除く */
        public DeviationResult withEvaluated(Long value) {
            put("evaluated", value);
            return this;
        }

        /** 評価した点。点群の順に、offset から limit 個まで */
        public List<DeviationPoint> getDifferences() {
            return Json.read(json.get("differences"), v0 -> Json.list(v0, DeviationPoint::of));
        }

        /** {@link #getDifferences()} を書く。null ならフィールドを除く */
        public DeviationResult withDifferences(List<DeviationPoint> value) {
            put("differences", value);
            return this;
        }

        /** 続きの最初の評価した点の位置。続きがなければ持たない */
        public Long getNextOffset() {
            return Json.read(json.get("next_offset"), Json::integer);
        }

        /** {@link #getNextOffset()} を書く。null ならフィールドを除く */
        public DeviationResult withNextOffset(Long value) {
            put("next_offset", value);
            return this;
        }

        /** 要求に scene3d を書いたときの 3D のシーン。点の色は bands の段の色で、元の色は持たない。強度と分類は元の値。89 から */
        public Scene3dResult getScene3d() {
            return Json.read(json.get("scene3d"), Scene3dResult::of);
        }

        /** {@link #getScene3d()} を書く。null ならフィールドを除く */
        public DeviationResult withScene3d(Scene3dResult value) {
            put("scene3d", value);
            return this;
        }

        /** 要求に scene3d を書いたときの色の段。規則の順に、その規則で起こりうる段を、差の小さい順に並べ、最後に評価しなかった点の段を置く。89 から */
        public List<DeviationBand> getBands() {
            return Json.read(json.get("bands"), v0 -> Json.list(v0, DeviationBand::of));
        }

        /** {@link #getBands()} を書く。null ならフィールドを除く */
        public DeviationResult withBands(List<DeviationBand> value) {
            put("bands", value);
            return this;
        }

        /** format に arrow または tsv を指定したときの評価した点の表の blob 番号。json または省略時は持たない。マイナーバージョン 118 から */
        public Long getBlob() {
            return Json.read(json.get("blob"), Json::integer);
        }

        /** {@link #getBlob()} を書く。null ならフィールドを除く */
        public DeviationResult withBlob(Long value) {
            put("blob", value);
            return this;
        }
    }

    /** 差の色分けの 3D のシーンの点の選び方。意味は点群の scene3d の box・tolerance・limit と同じ */
    public static final class DeviationScene3d extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeviationScene3d(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeviationScene3d of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeviationScene3d(json);
        }

        /** 空のオブジェクトから作る */
        public DeviationScene3d() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 点群の元の座標系の東・北・高さのメートルの箱 */
        public Scene3dBox getBox() {
            return Json.read(json.get("box"), Scene3dBox::of);
        }

        /** {@link #getBox()} を書く。null ならフィールドを除く */
        public DeviationScene3d withBox(Scene3dBox value) {
            put("box", value);
            return this;
        }

        /** 点の間隔（メートル）の正の有限値。これより細かい段の節を選ばない */
        public Double getTolerance() {
            return Json.read(json.get("tolerance"), Json::number);
        }

        /** {@link #getTolerance()} を書く。null ならフィールドを除く */
        public DeviationScene3d withTolerance(Double value) {
            put("tolerance", value);
            return this;
        }

        /** 返す点の数の上限。省略時は選んだすべての点 */
        public Long getLimit() {
            return Json.read(json.get("limit"), Json::integer);
        }

        /** {@link #getLimit()} を書く。null ならフィールドを除く */
        public DeviationScene3d withLimit(Long value) {
            put("limit", value);
            return this;
        }
    }

    /** 差の色の段。差は mm で、規則の each（個々の計測値の規格値）から決める。下限より小さい差は below、上限より大きい差は above で、規格値ちょうどは内側に入れる。内側は 0 から規格値の半分までと、半分から規格値までに分け、境の値は 0 に近い段に入れる。0 は high_inner。規格値のない側は inner の 1 段だけにする */
    public static final class DeviationBand extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeviationBand(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeviationBand of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeviationBand(json);
        }

        /** 空のオブジェクトから作る */
        public DeviationBand() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 規則の id。評価しなかった点の段は持たない */
        public String getRule() {
            return Json.read(json.get("rule"), Json::string);
        }

        /** {@link #getRule()} を書く。null ならフィールドを除く */
        public DeviationBand withRule(String value) {
            put("rule", value);
            return this;
        }

        /** 段の名前 */
        public String getBand() {
            return Json.read(json.get("band"), Json::string);
        }

        /** {@link #getBand()} を書く。null ならフィールドを除く */
        public DeviationBand withBand(String value) {
            put("band", value);
            return this;
        }

        /** 段の下の端の差（mm）。下に端がなければ持たない */
        public Double getLower() {
            return Json.read(json.get("lower"), Json::number);
        }

        /** {@link #getLower()} を書く。null ならフィールドを除く */
        public DeviationBand withLower(Double value) {
            put("lower", value);
            return this;
        }

        /** 段の上の端の差（mm）。上に端がなければ持たない */
        public Double getUpper() {
            return Json.read(json.get("upper"), Json::number);
        }

        /** {@link #getUpper()} を書く。null ならフィールドを除く */
        public DeviationBand withUpper(Double value) {
            put("upper", value);
            return this;
        }

        /** シーンの点の色。16 ビットの赤・緑・青・不透明度 */
        public List<Long> getColor() {
            return Json.read(json.get("color"), v0 -> Json.list(v0, Json::integer));
        }

        /** {@link #getColor()} を書く。null ならフィールドを除く */
        public DeviationBand withColor(List<Long> value) {
            put("color", value);
            return this;
        }
    }

    /**
     * 差の色の段。not_evaluated は TIN の外・どの規則の勾配にも入らない・区分の境の近くで除いた点
     *
     * 列挙の値。知らない値も受け取る
     */
    public static final class DeviationBandKind {
        private DeviationBandKind() {}

        public static final String BELOW = "below";

        public static final String LOW_OUTER = "low_outer";

        public static final String LOW_INNER = "low_inner";

        public static final String HIGH_INNER = "high_inner";

        public static final String HIGH_OUTER = "high_outer";

        public static final String ABOVE = "above";

        public static final String NOT_EVALUATED = "not_evaluated";
    }

    /** 規則の区分ごとの集計。差はメートル */
    public static final class DeviationRule extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeviationRule(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeviationRule of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeviationRule(json);
        }

        /** 空のオブジェクトから作る */
        public DeviationRule() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 規則の id */
        public String getRule() {
            return Json.read(json.get("rule"), Json::string);
        }

        /** {@link #getRule()} を書く。null ならフィールドを除く */
        public DeviationRule withRule(String value) {
            put("rule", value);
            return this;
        }

        /** 区分の名前 */
        public String getPart() {
            return Json.read(json.get("part"), Json::string);
        }

        /** {@link #getPart()} を書く。null ならフィールドを除く */
        public DeviationRule withPart(String value) {
            put("part", value);
            return this;
        }

        /** 評価した点の数 */
        public Long getPoints() {
            return Json.read(json.get("points"), Json::integer);
        }

        /** {@link #getPoints()} を書く。null ならフィールドを除く */
        public DeviationRule withPoints(Long value) {
            put("points", value);
            return this;
        }

        /** 区分の三角形の、平面に投影した面積（m²） */
        public Double getArea() {
            return Json.read(json.get("area"), Json::number);
        }

        /** {@link #getArea()} を書く。null ならフィールドを除く */
        public DeviationRule withArea(Double value) {
            put("area", value);
            return this;
        }

        /** 計測の密度（点／m²）。面積がなければ書かない */
        public Double getDensity() {
            return Json.read(json.get("density"), Json::number);
        }

        /** {@link #getDensity()} を書く。null ならフィールドを除く */
        public DeviationRule withDensity(Double value) {
            put("density", value);
            return this;
        }

        /** 差の平均。点がなければ書かない */
        public Double getMean() {
            return Json.read(json.get("mean"), Json::number);
        }

        /** {@link #getMean()} を書く。null ならフィールドを除く */
        public DeviationRule withMean(Double value) {
            put("mean", value);
            return this;
        }

        /** 差の最小。点がなければ書かない */
        public Double getMin() {
            return Json.read(json.get("min"), Json::number);
        }

        /** {@link #getMin()} を書く。null ならフィールドを除く */
        public DeviationRule withMin(Double value) {
            put("min", value);
            return this;
        }

        /** 差の最大。点がなければ書かない */
        public Double getMax() {
            return Json.read(json.get("max"), Json::number);
        }

        /** {@link #getMax()} を書く。null ならフィールドを除く */
        public DeviationRule withMax(Double value) {
            put("max", value);
            return this;
        }

        /** 指摘の数（確認できなかったものを除く） */
        public Long getFindings() {
            return Json.read(json.get("findings"), Json::integer);
        }

        /** {@link #getFindings()} を書く。null ならフィールドを除く */
        public DeviationRule withFindings(Long value) {
            put("findings", value);
            return this;
        }

        /** 確認できなかった数 */
        public Long getUnsupported() {
            return Json.read(json.get("unsupported"), Json::integer);
        }

        /** {@link #getUnsupported()} を書く。null ならフィールドを除く */
        public DeviationRule withUnsupported(Long value) {
            put("unsupported", value);
            return this;
        }
    }

    /** 評価した点 */
    public static final class DeviationPoint extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public DeviationPoint(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static DeviationPoint of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new DeviationPoint(json);
        }

        /** 空のオブジェクトから作る */
        public DeviationPoint() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 点群の中の番号 */
        public Long getIndex() {
            return Json.read(json.get("index"), Json::integer);
        }

        /** {@link #getIndex()} を書く。null ならフィールドを除く */
        public DeviationPoint withIndex(Long value) {
            put("index", value);
            return this;
        }

        /** 北・東・標高（メートル） */
        public List<Double> getPosition() {
            return Json.read(json.get("position"), v0 -> Json.list(v0, Json::number));
        }

        /** {@link #getPosition()} を書く。null ならフィールドを除く */
        public DeviationPoint withPosition(List<Double> value) {
            put("position", value);
            return this;
        }

        /** 点の標高から設計面の標高を引いた差（メートル） */
        public Double getDifference() {
            return Json.read(json.get("difference"), Json::number);
        }

        /** {@link #getDifference()} を書く。null ならフィールドを除く */
        public DeviationPoint withDifference(Double value) {
            put("difference", value);
            return this;
        }

        /** 評価した規則の id */
        public String getRule() {
            return Json.read(json.get("rule"), Json::string);
        }

        /** {@link #getRule()} を書く。null ならフィールドを除く */
        public DeviationPoint withRule(String value) {
            put("rule", value);
            return this;
        }
    }

    /** describe に使うカタログのファイル。catalog/&lt;言語&gt;.toml から生成し、zm_push で渡す（決定 0009） */
    public static final class Catalog extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public Catalog(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static Catalog of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new Catalog(json);
        }

        /** 空のオブジェクトから作る */
        public Catalog() {
            super(new LinkedHashMap<String, Object>());
        }

        /** カタログの形のメジャーバージョン。今は 1 */
        public Long getV() {
            return Json.read(json.get("v"), Json::integer);
        }

        /** {@link #getV()} を書く。null ならフィールドを除く */
        public Catalog withV(Long value) {
            put("v", value);
            return this;
        }

        /** 言語（ja・en） */
        public String getLang() {
            return Json.read(json.get("lang"), Json::string);
        }

        /** {@link #getLang()} を書く。null ならフィールドを除く */
        public Catalog withLang(String value) {
            put("lang", value);
            return this;
        }

        /** パッケージのバージョン。コアと同じバージョンで出す */
        public String getPackage() {
            return Json.read(json.get("package"), Json::string);
        }

        /** {@link #getPackage()} を書く。null ならフィールドを除く */
        public Catalog withPackage(String value) {
            put("package", value);
            return this;
        }

        /** 数の書き方 */
        public NumberFormat getNumber() {
            return Json.read(json.get("number"), NumberFormat::of);
        }

        /** {@link #getNumber()} を書く。null ならフィールドを除く */
        public Catalog withNumber(NumberFormat value) {
            put("number", value);
            return this;
        }

        /** code ごとの文のひな形。{名前} に値が、{count} にまとめた件数が入る */
        public Map<String, String> getCodes() {
            return Json.read(json.get("codes"), v0 -> Json.map(v0, Json::string));
        }

        /** {@link #getCodes()} を書く。null ならフィールドを除く */
        public Catalog withCodes(Map<String, String> value) {
            put("codes", value);
            return this;
        }
    }

    /** 文に差し込む数の書き方。OS のロケールは使わない（決定 0009） */
    public static final class NumberFormat extends Message {
        /** 読んだ JSON のオブジェクトを包む */
        public NumberFormat(Map<String, Object> json) {
            super(json);
        }

        /** JSON の値を包む。オブジェクトでなければ null */
        public static NumberFormat of(Object value) {
            Map<String, Object> json = Json.object(value);
            return json == null ? null : new NumberFormat(json);
        }

        /** 空のオブジェクトから作る */
        public NumberFormat() {
            super(new LinkedHashMap<String, Object>());
        }

        /** 整数部を 3 桁ごとに区切る文字。空なら区切らない */
        public String getGroupSeparator() {
            return Json.read(json.get("group_separator"), Json::string);
        }

        /** {@link #getGroupSeparator()} を書く。null ならフィールドを除く */
        public NumberFormat withGroupSeparator(String value) {
            put("group_separator", value);
            return this;
        }

        /** 小数点の文字 */
        public String getDecimalSeparator() {
            return Json.read(json.get("decimal_separator"), Json::string);
        }

        /** {@link #getDecimalSeparator()} を書く。null ならフィールドを除く */
        public NumberFormat withDecimalSeparator(String value) {
            put("decimal_separator", value);
            return this;
        }
    }

    /** op の名前。要求の型は {@code <Op>Request}、結果の型は {@code <Op>Result} */
    public static final class Operations {
        private Operations() {}

        public static final String CAPABILITIES = "capabilities";

        public static final String OPEN = "open";

        public static final String CLOSE = "close";

        public static final String DESCRIBE = "describe";

        public static final String DRAWING = "drawing";

        public static final String ENTITIES = "entities";

        public static final String CALIBRATIONS = "calibrations";

        public static final String MEASURE_DISTANCE = "measure_distance";

        public static final String MEASURE = "measure";

        public static final String INTERSECT = "intersect";

        public static final String REGIONS = "regions";

        public static final String CONSTRUCT = "construct";

        public static final String APPLY = "apply";

        public static final String CREATE = "create";

        public static final String CONVERT = "convert";

        public static final String CONVERT_ESTIMATE = "convert_estimate";

        public static final String TABLES = "tables";

        public static final String SCENE = "scene";

        public static final String SCENE3D = "scene3d";

        public static final String CHECK = "check";

        public static final String VALIDATE = "validate";

        public static final String REVIEW_CARRY = "review_carry";

        public static final String REVIEW_ADOPT = "review_adopt";

        public static final String REVIEW_SCENE = "review_scene";

        public static final String BUILDING = "building";

        public static final String BUILDING_ELEMENTS = "building_elements";

        public static final String BUILDING_DRAWING = "building_drawing";

        public static final String IDS_CHECK = "ids_check";

        public static final String REVIEW_ADOPT_IDS = "review_adopt_ids";

        public static final String BCF_READ = "bcf_read";

        public static final String BCF_WRITE = "bcf_write";

        public static final String CIVIL = "civil";

        public static final String POINTCLOUD = "pointcloud";

        public static final String DEVIATION = "deviation";

        public static final String CIVIL_DRAWING = "civil_drawing";

        public static final String GEO = "geo";

        public static final String DELIVERY_CHECK = "delivery_check";

        public static final String DELIVERY_APPLY = "delivery_apply";

        public static final String PHOTO = "photo";

        public static final String BORING = "boring";

        public static final String BUILDING_APPLY = "building_apply";

        public static final String LIFT = "lift";

        public static final String RENDER = "render";

        public static final String RASTER = "raster";

        public static final String GEOREFERENCE = "georeference";
    }
}
