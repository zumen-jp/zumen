// 生成したファイル。手で直さない。
// 元は schema/messages.json で、`cargo xtask codegen` で作り直す。
//
// API のメッセージの型（決定 0012・0194）。スキーマの定義ごとに 1 つの型がある。
// 列挙は、知らない値も受け取れるように、ほかの文字列も許す（決定 0015）。

/** 要求。op の値で形が決まる */
export type Request =
  | CapabilitiesRequest
  | OpenRequest
  | CloseRequest
  | DescribeRequest
  | DrawingRequest
  | EntitiesRequest
  | CalibrationsRequest
  | MeasureDistanceRequest
  | MeasureRequest
  | IntersectRequest
  | RegionsRequest
  | ConstructRequest
  | ApplyRequest
  | CreateRequest
  | ConvertRequest
  | ConvertEstimateRequest
  | TablesRequest
  | SceneRequest
  | Scene3dRequest
  | CheckRequest
  | ValidateRequest
  | ReviewCarryRequest
  | ReviewAdoptRequest
  | ReviewSceneRequest
  | BuildingRequest
  | BuildingElementsRequest
  | BuildingDrawingRequest
  | IdsCheckRequest
  | ReviewAdoptIdsRequest
  | BcfReadRequest
  | BcfWriteRequest
  | CivilRequest
  | PointcloudRequest
  | DeviationRequest
  | CivilApplyRequest
  | CivilDrawingRequest
  | GeoRequest
  | DeliveryCheckRequest
  | DeliveryApplyRequest
  | PhotoRequest
  | BoringRequest
  | BuildingApplyRequest
  | LiftRequest
  | RenderRequest
  | RasterRequest
  | GeoreferenceRequest
  | Scene3dExportRequest
  | DrawingDiffRequest
  | ExtractTablesRequest
  | Tiles3dExportRequest
  | L1RecordsRequest
  | L1RecordRequest
  | L1ApplyRequest
  | ApplyDeferredRequest
  | SaveDeferredRequest;

/** どの op の要求にも置けるフィールド */
export interface RequestCommon {
  /** メッセージのスキーマのメジャーバージョン。今は 1 */
  v: number;
  /** 予算の単位ごとの上限。書かない単位は既定値にする（決定 0010） */
  budget?: Budget;
  /** 予算で止まったとき、止まった所までの結果を求める。書かなければ false（決定 0010） */
  partial?: boolean;
  /** 診断ごとに返す場所の数。書かなければ 16（決定 0009） */
  max_places?: number;
  /** 時間の上限（ミリ秒）。ネイティブの API が時計を見て止める。止まる所は環境で変わる。wasm では受け付けない（決定 0010） */
  time_limit_ms?: number;
}

/** 予算の単位ごとの上限（決定 0010） */
export interface Budget {
  /** 受け取ったバイト数 */
  input_bytes?: Limit;
  /** 展開・復号で作ったバイト数。入れ子の分も足す */
  decoded_bytes?: Limit;
  /** 図面モデル（L2）が保持する要素・表・拡張の論理バイト数。マイナーバージョン 113 から */
  model_bytes?: Limit;
  /** L0・L1 で読んだレコードの数 */
  records?: Limit;
  /** L2・L3 で作った要素の数 */
  elements?: Limit;
  /** 入れ子と再帰の深さ */
  depth?: Limit;
  /** 幾何の分割で作った点・線・面の数 */
  segments?: Limit;
  /** ほかの単位に入らない繰り返しの回数 */
  work?: Limit;
}

/** 1 つの単位の上限。上限をなくすときは unlimited と書く */
export type Limit =
  /** この量までは使える */
  | number
  /** 上限なし */
  | "unlimited";

/** コアのバージョンと、使える op・形式を尋ねる */
export interface CapabilitiesRequest extends RequestCommon {
  /** op の名前 */
  op: "capabilities";
}

/** コアのバージョンと、使える op・形式（決定 0015） */
export interface CapabilitiesResult {
  /** パッケージのバージョン（semver） */
  package: string;
  /** ABI のメジャーバージョン。zm_abi_version と同じ */
  abi: number;
  /** メッセージのスキーマのバージョン */
  schema: SchemaVersion;
  /** このコア（wasm ではこのモジュール）で使える op の名前 */
  ops: string[];
  /** 読み書きできる形式 */
  formats: Format[];
}

/** メッセージのスキーマのバージョン。メジャーバージョンは要求と応答の v、マイナーバージョンは op・フィールド・列挙の値を足すたびに上げる */
export interface SchemaVersion {
  /** メジャーバージョン */
  major: number;
  /** マイナーバージョン */
  minor: number;
}

/** 読み書きできる形式 */
export interface Format {
  /** 形式の名前（dxf・sfc など） */
  id: string;
  /** 形式の系統（autocad・sxf など、決定 0008） */
  family: string;
  /** 読めるか */
  read: boolean;
  /** 書けるか */
  write: boolean;
  /** create で空の文書を作れるか。マイナーバージョン 83 から */
  create: boolean;
  /** この形式の ID の規則のバージョン（決定 0015） */
  id_rules: number;
}

/** 入力を読んで、文書を作る。形式は入力から判定する */
export interface OpenRequest extends RequestCommon {
  /** op の名前 */
  op: "open";
  /** 読む入力の名前。zm_push で渡したもの */
  input: string;
  /** 作る文書の名前。書かなければ入力の名前 */
  doc?: string;
  /** 入力の全体の大きさ（バイト）。渡した入力より大きければ、入力を全体の初めの部分とみなし、足りない範囲を needs で求める。範囲で読める形式（LAS・LAZ）だけが使う（決定 0232）。マイナーバージョン 48 から */
  size?: number;
  /** 見分けるマーカーのない形式（xyz・extdm・geojson）を名指して読む。書かなければ、入力から判定する（決定 0232）。マイナーバージョン 49 から。extdm はマイナーバージョン 62 から。geojson はマイナーバージョン 71 から */
  format?: string;
  /** TIFF の先頭ページの地理参照に使うワールドファイル。明示すると埋め込みの変換より優先する */
  world_file?: WorldFileInput;
  /** SXF の属性ファイル（SAF）を入れた入力の名前。zm_push で渡したもの。属性ファイル用の属性付加機構（$$ATRF$$）の要素に、属性を sxf.saf の拡張で結ぶ（決定 0249）。書かなければ、P2Z・SFZ の中の、図面と同じ名前の SAF を使う。SXF でない入力には使えない。マイナーバージョン 63 から */
  saf?: string;
  /** IFC-SPF・ifcZIP の 8 ビットのエスケープを読む文字コード。省略時は auto。文書の building_apply 後も指定を保つ。IFC 以外の入力には使えない。マイナーバージョン 76 から */
  ifc_text_encoding?: IfcTextEncoding;
  /** COPC を、この条件に掛かる八分木の節の範囲だけで読む。足りない範囲は needs で求める。作った文書は読んだ節の点だけを持ち、pointcloud・scene3d はその点を扱う。条件を変えるときは開き直す。書かなければ全体を読む。COPC でない入力には使えない（#899、決定 0232）。マイナーバージョン 104 から */
  pointcloud?: OpenPointcloud;
}

/** zm_push した TFW と任意の水平座標参照系 */
export interface WorldFileInput {
  /** 6 行のワールドファイルを渡した入力の名前 */
  input: string;
  /** 水平座標参照系の EPSG コード。省略時は元の GeoTIFF タグの値を保つ */
  crs?: number;
}

/** COPC の八分木の節を選ぶ条件。pointcloud の op の同じ名前のフィールドと同じ規則で節を選ぶ */
export interface OpenPointcloud {
  /** 節を選ぶ範囲。書かなければ全体 */
  region?: PointcloudBox;
  /** 許容差（点の間隔、メートル）。これより細かい段の節を読まない。書かなければすべての段 */
  tolerance?: number;
  /** 点の数の上限。節を浅い段から順に数え、範囲にすべて入る節の点の数の和が上限に届いたら、それより後の節を読まない。範囲に一部だけ掛かる節は数えない。書かなければ上限なし */
  limit?: number;
}

/** IFC の文字列の読み方。auto はファイル内に CP932 の手がかりがあれば読み替える。iso_8859_1 は従来の ISO 8859-1 と Unicode、shift_jis は手がかりなしでも CP932 として読める文字列を読み替える。どの指定も元のバイト列を保つ */
export type IfcTextEncoding =
  | "auto"
  | "iso_8859_1"
  | "shift_jis"
  | (string & {});

/** 作った文書 */
export interface OpenResult {
  /** 文書の名前 */
  doc: string;
  /** 判定した形式の名前 */
  format: string;
  /** 読むのに足りない範囲。あれば文書はまだ作らない。範囲をその名前で zm_push してから、同じ要求をもう一度呼ぶ（決定 0232）。マイナーバージョン 48 から */
  needs?: InputRange[];
  /** 読み終えたので、close の inputs で捨ててよい範囲の入力。マイナーバージョン 48 から */
  done?: InputRange[];
  /** SXF を ZIP に入れたアーカイブ（P2Z・SFZ）なら、SXF の項目のほかの項目（属性ファイル・画像など）のアーカイブの中の名前。アーカイブの順。apply は、SXF の項目だけを置き換え、ほかの項目を写したアーカイブを書く（#385）。マイナーバージョン 54 から */
  entries?: string[];
  /** open の pointcloud の上限のために、読まなかった節がある。COPC を条件で読んだときだけ書く（#899）。マイナーバージョン 104 から */
  truncated?: boolean;
}

/** 入力の範囲と、その範囲を渡す入力の名前 */
export interface InputRange {
  /** 範囲を渡す入力の名前。<入力の名前>#<start>-<end> */
  input: string;
  /** 範囲の初め（バイト） */
  start: number;
  /** 範囲の終わり（バイト、含まない） */
  end: number;
}

/** 文書と入力を捨てる。名指ししたものが 1 つでもなければ、何も捨てない */
export interface CloseRequest extends RequestCommon {
  /** op の名前 */
  op: "close";
  /** 捨てる文書の名前 */
  docs?: string[];
  /** 捨てる入力の名前 */
  inputs?: string[];
}

/** 捨てたこと。中身はない */
export interface CloseResult {
}

/** 診断の文を、カタログから組み立てる（決定 0009） */
export interface DescribeRequest extends RequestCommon {
  /** op の名前 */
  op: "describe";
  /** カタログの入力の名前。zm_push で渡したもの。書かなければ、code と値をそのまま文にする */
  catalog?: string;
  /** 文にする診断。応答で受け取ったもの */
  diagnostics: Diagnostic[];
}

/** 診断の文 */
export interface DescribeResult {
  /** 診断ごとの文。要求の diagnostics と同じ順。カタログにない code は、code と値をそのまま書く */
  texts: string[];
}

/** 開いた文書を図面モデル（L2、決定 0022）に変換し、その要約を返す。ネイティブと wasm の出力の一致を、適合テストで比べるためにも使う（決定 0007） */
export interface DrawingRequest extends RequestCommon {
  /** op の名前 */
  op: "drawing";
  /** 文書の名前。open で作ったもの */
  doc: string;
}

/** 図面モデルの要約。移さなかった図形と値は、診断で返す */
export interface DrawingResult {
  /** 文書のハッシュ。open に渡したバイト列から作る。変更の一覧の前提条件に使う（v2: と 32 桁の 16 進、決定 0156） */
  hash?: string;
  /** 実寸の空間。モデルの順 */
  spaces: SpaceSummary[];
  /** 用紙。モデルの順 */
  sheets: SheetSummary[];
  /** 文書の点の表し方（marker を持たない点の見え方、決定 0160）。point_style の変更で変える。文書が持たなければ（JWW・SXF）持たない。マイナーバージョン 39 から */
  point_style?: PointStyleSummary;
  /** 図面の実寸の空間から地図の座標系への相似の変換。DXF・DWG の GEODATA から読めたときだけ持つ。マイナーバージョン 112 から */
  georeference?: Georeference;
}

/** 図面の実寸から地図の東・北・高さ（m）への相似の変換。東は scale * (x_axis_abscissa * x - x_axis_ordinate * y) + eastings、北は scale * (x_axis_ordinate * x + x_axis_abscissa * y) + northings、高さは scale * z + orthogonal_height */
export interface MapConversion {
  /** 東への移動（m） */
  eastings: number;
  /** 北への移動（m） */
  northings: number;
  /** 高さへの移動（m） */
  orthogonal_height: number;
  /** 図面の X 軸の東方向の単位ベクトル成分 */
  x_axis_abscissa: number;
  /** 図面の X 軸の北方向の単位ベクトル成分 */
  x_axis_ordinate: number;
  /** 図面の 1 単位あたりの地図のメートル数 */
  scale: number;
}

/** 地図の座標系と、図面の実寸から地図への相似の変換 */
export interface Georeference {
  /** 地図の座標系の EPSG のコード */
  crs: number;
  /** 図面の実寸から地図への相似の変換 */
  conversion: MapConversion;
}

/** 地図の投影座標（m）。東（easting）と北（northing）を名前で分ける */
export interface MapPoint2 {
  /** 東方向の座標（m。平面直角座標系の Y） */
  easting: number;
  /** 北方向の座標（m。平面直角座標系の X） */
  northing: number;
}

/** 図面の実寸の点と、対応する地図の投影座標の組 */
export interface GeoreferenceControlPoint {
  /** 図面の実寸の点 */
  drawing: Point2;
  /** 対応する地図の投影座標（m） */
  map: MapPoint2;
}

/** 開いた図面の GEODATA、または対応点と地図の平面直角座標系から、図面の実寸から地図への相似の変換を求め、必要なら図面の点を地図の座標へ写す。マイナーバージョン 112 から */
export interface GeoreferenceRequest extends RequestCommon {
  /** op の名前 */
  op: "georeference";
  /** 開いた図面の文書の名前。GEODATA から変換を読むときに渡し、crs・control_points と一緒には渡せない */
  doc?: string;
  /** doc に期待する元の文書のハッシュ。doc と一緒にだけ渡せる */
  expected_hash?: string;
  /** 対応点の地図の平面直角座標系の EPSG のコード（6669〜6687・2443〜2461・30161〜30179）。control_points と一緒に渡す */
  crs?: number;
  /** 図面の実寸の点と地図の投影座標の組（2 組以上）。最小二乗で相似の変換を求める */
  control_points?: GeoreferenceControlPoint[];
  /** 求めた変換で地図へ写す図面の実寸の点 */
  points?: Point2[];
}

/** 図面の実寸から地図への相似の変換と、対応点の残差・写した地図の点 */
export interface GeoreferenceResult {
  /** doc を渡したときの元の文書のハッシュ */
  hash?: string;
  /** 地図の座標系と、図面の実寸から地図への相似の変換。doc の GEODATA から作れなかったときは持たない */
  georeference?: Georeference;
  /** control_points の組ごとの残差（渡した地図の点から、変換で写した図面の点を引いた投影座標。m）。渡した組の順 */
  residuals?: MapPoint2[];
  /** points を変換で地図へ写した投影座標（m）。変換が作れなかったときは持たない */
  mapped?: MapPoint2[];
}

/** 2 次元の座標 */
export interface Point2 {
  /** X 座標 */
  x: number;
  /** Y 座標 */
  y: number;
}

/** 原点と相対座標を分けた点。両成分の正確な和を位置とし、先に足して丸めない。座標の単位は使う所に従う（measure_distance では用紙の mm、measure では from の空間か用紙の単位） */
export interface SplitPoint2 {
  /** 用紙の原点 */
  origin: Point2;
  /** 原点からの相対座標 */
  offset: Point2;
}

/** 用紙の閉じた矩形で使う距離の校正。重なる領域は ID で明示的に選ぶ。マイナーバージョン 68 から */
export interface CalibrationItem {
  /** 文書内で重複しない校正の ID */
  id: string;
  /** 元の校正の名前。翻訳しない。なければ持たない */
  name?: string;
  /** 校正を使える公開用紙の ID。drawing が返すもの */
  from: string;
  /** 用紙の mm の閉じた矩形。[X の最小, Y の最小, X の最大, Y の最大] の 4 値で、幅と高さは正 */
  bounds: number[];
  /** 用紙の mm の変位から校正単位の変位へ写す行優先の 2×2 行列。[a, b, c, d] の 4 値で、[dx, dy] を [a*dx+b*dy, c*dx+d*dy] に写す */
  matrix: number[];
  /** 校正後の長さの単位。ラベルだけから推定しない */
  unit: Unit;
  /** 元の単位ラベル。未知の単位でも原文を保つ */
  unit_label: string;
  /** 元の形式のレコード */
  source?: Source;
}

/** 開いた文書を図面モデルに変換し、用紙の距離の校正をモデルの順に返す。マイナーバージョン 68 から */
export interface CalibrationsRequest extends RequestCommon {
  /** op の名前 */
  op: "calibrations";
  /** 文書の名前。open で作ったもの */
  doc: string;
  /** 公開用紙の ID。drawing が返すもの。書けばその用紙の校正だけを返し、書かなければすべての校正を返す */
  from?: string;
  /** 返す最初の校正の位置。from で絞った後の位置で、前の応答の next_offset を渡す。書かなければ 0 */
  offset?: number;
  /** 返す校正の数の上限。書かなければ 1000 */
  limit?: number;
  /** 期待する元の文書のハッシュ。open に渡したバイト列のハッシュと照合する。図面モデルへ変換した ZMDR 自身のハッシュではない */
  expected_hash?: string;
}

/** 距離の校正の一覧の一部 */
export interface CalibrationsResult {
  /** 元の文書のハッシュ。ZMDR から開いたときは、埋め込まれた元の文書のハッシュ（Source.hash） */
  hash: string;
  /** from で絞った一覧の offset から limit 個までの校正 */
  items: CalibrationItem[];
  /** from で絞った後の校正の総数 */
  total: number;
  /** 続きの最初の校正の位置。続きがなければ持たない */
  next_offset?: number;
}

/** 用紙と校正を明示的に選び、始点と終点の校正後の距離を求める。両点は校正の閉領域内にある必要がある。マイナーバージョン 68 から */
export interface MeasureDistanceRequest extends RequestCommon {
  /** op の名前 */
  op: "measure_distance";
  /** 文書の名前。open で作ったもの */
  doc: string;
  /** 公開用紙の ID。drawing が返すもので、選んだ校正と同じ用紙 */
  from: string;
  /** 使う校正の ID。calibrations が返すもの */
  calibration: string;
  /** 始点。原点と相対座標を分けた用紙の mm の点 */
  start: SplitPoint2;
  /** 終点。原点と相対座標を分けた用紙の mm の点 */
  end: SplitPoint2;
  /** 期待する元の文書のハッシュ。open に渡したバイト列のハッシュと照合する。図面モデルへ変換した ZMDR 自身のハッシュではない */
  expected_hash?: string;
}

/** 選んだ用紙と校正による距離 */
export interface MeasureDistanceResult {
  /** 元の文書のハッシュ。ZMDR から開いたときは、埋め込まれた元の文書のハッシュ（Source.hash） */
  hash: string;
  /** 計測した公開用紙の ID */
  from: string;
  /** 使った校正の ID */
  calibration: string;
  /** 校正後の距離。unit と unit_label が示す単位 */
  distance: number;
  /** 校正後の長さの単位 */
  unit: Unit;
  /** 元の単位ラベル。未知の単位でも原文を保つ */
  unit_label: string;
}

/** モデル空間の要素の長さ・周長・面積、2 要素または点の間の最短距離を測る。線幅と表示用の変換は含めない */
export interface MeasureRequest extends RequestCommon {
  /** op の名前 */
  op: "measure";
  /** 開いた文書の名前 */
  doc: string;
  /** 実寸の空間の公開 ID。記号定義の空間は対象外。マイナーバージョン 102 から、distance で両方の対象が点なら公開用紙の ID も使え、校正しない用紙の座標の距離を返す */
  from: string;
  /** 求める値 */
  quantity: MeasureQuantity;
  /** 計測する要素または点 */
  first: MeasureTarget;
  /** 最短距離のもう一方の要素または点。distance のときだけ必須 */
  second?: MeasureTarget;
  /** 近似する曲線の分割で目標にする弦の誤差。空間の長さの単位で正の値。既定は 0.001。計測した長さ・面積・距離の誤差上限ではない */
  tolerance?: number;
  /** 期待する元の文書のハッシュ。open の元のバイト列のハッシュと照合する */
  expected_hash?: string;
}

/** 長さ、閉じた経路の周長、向き付き線積分の絶対値の面積、境界間の最短距離。面積は自己交差を塗り規則で統合しない */
export type MeasureQuantity =
  | "length"
  | "perimeter"
  | "area"
  | "distance"
  | (string & {});

/** 同じモデル空間内の要素または座標 */
export type MeasureTarget =
  | MeasureElement
  | MeasurePoint
  | MeasureSplitPoint;

/** 計測する要素。元の公開 ID を使う */
export interface MeasureElement {
  /** 対象の種類 */
  kind: "element";
  /** 同じ空間の entities が返した要素の ID */
  id: string;
}

/** 距離の計測で使う空間の座標 */
export interface MeasurePoint {
  /** 対象の種類 */
  kind: "point";
  /** 空間の長さの単位の点 */
  position: Point2;
}

/** 距離の計測で使う、原点と相対座標を分けた座標。distance で、もう一方も点のときだけ使える。マイナーバージョン 102 から */
export interface MeasureSplitPoint {
  /** 対象の種類 */
  kind: "split_point";
  /** 原点と相対座標を分けた点。成分ごとの差を正確に求めてから一度だけ丸める */
  position: SplitPoint2;
}

/** 要素から求めた計測値。近似値かどうか、単位と出所の空間を明示する */
export interface MeasureResult {
  /** 元の文書のハッシュ */
  hash: string;
  /** 計測した実寸の空間の公開 ID */
  from: string;
  /** 求めた値の種類 */
  quantity: MeasureQuantity;
  /** 計測値。0 以上の有限値 */
  value: number;
  /** 空間の長さの単位。不明な単位を補わない。from が用紙なら用紙の mm */
  unit: Unit;
  /** from が用紙で、value が校正しない用紙の座標の距離なら true。実寸ではない。実寸の空間では返さない。マイナーバージョン 102 から */
  sheet?: boolean;
  /** 単位の次数。長さと距離は 1、面積は 2 */
  unit_power: number;
  /** 計測に曲線の折れ線近似を使った。浮動小数の丸めとは区別する */
  approximate: boolean;
  /** 指定した、または既定の分割の目標。近似しないときも返す */
  tolerance: number;
  /** 最短距離を作る最初の対象上の点。distance のときだけ返す。split_point なら原点と相対座標の和を丸めた点 */
  nearest_first?: Point2;
  /** 最短距離を作るもう一方の対象上の点。近似した対象では折れ線上の点 */
  nearest_second?: Point2;
}

/** 同じ実寸の空間の 2 要素の交点・接点・重なりを求める。文書を変更しない。マイナーバージョン 90 から */
export interface IntersectRequest extends RequestCommon {
  /** op の名前 */
  op: "intersect";
  /** 開いた文書の名前 */
  doc: string;
  /** 実寸の空間の公開 ID。用紙と記号定義の空間は対象外 */
  from: string;
  /** 交わりを求める要素 */
  first: MeasureElement;
  /** 交わりを求めるもう一方の要素。first と異なる ID */
  second: MeasureElement;
  /** 許容差。空間の長さの単位で正の値。既定は 0.001。整数格子の間隔はこの 1/4 で、近似する曲線の分割の目標にも使う */
  tolerance?: number;
  /** 期待する元の文書のハッシュ。open の元のバイト列のハッシュと照合する */
  expected_hash?: string;
}

/** 交点または接点。格子点の座標 */
export interface IntersectionPoint {
  /** 空間の長さの単位の点 */
  position: Point2;
  /** 接点。同じ格子点にまとめたすべての交わりが接するときだけ真 */
  tangent: boolean;
  /** 正確な交点が格子点でなく、近い格子点へ丸めた。まとめたすべての交わりが丸めたときだけ真 */
  rounded: boolean;
}

/** 重なりの形。segment は線分、arc は反時計回りの円弧、circle は円全体 */
export type IntersectionOverlapKind =
  | "segment"
  | "arc"
  | "circle"
  | (string & {});

/** 2 要素が長さを持って重なる区間。区間の組ごとに返し、つながる区間をつながない */
export interface IntersectionOverlap {
  /** 重なりの形 */
  kind: IntersectionOverlapKind;
  /** 始点。segment は X、Y の辞書順で小さい端、arc は反時計回りの始点。circle では持たない */
  start?: Point2;
  /** 終点。circle では持たない */
  end?: Point2;
  /** 円弧と円の中心。segment では持たない */
  center?: Point2;
  /** 円弧と円の格子上の半径。segment では持たない */
  radius?: number;
}

/** 2 要素の交わり。first と second を入れ替えても同じ結果を返す */
export interface IntersectResult {
  /** 元の文書のハッシュ */
  hash: string;
  /** 求めた実寸の空間の公開 ID */
  from: string;
  /** 空間の長さの単位。不明な単位を補わない */
  unit: Unit;
  /** 指定した、または既定の許容差 */
  tolerance: number;
  /** 曲線を折れ線に近似した要素がある */
  approximate: boolean;
  /** 交点と接点。格子点の X、Y の辞書順。重なりの端点と同じ点は含めない */
  points: IntersectionPoint[];
  /** 重なり。形・座標の順 */
  overlaps: IntersectionOverlap[];
}

/** 同じ実寸の空間の要素の線が囲む閉領域を検出する、または閉じた要素どうしの和・積・差・排他的論理和を求める。文書を変更しない。マイナーバージョン 91 から */
export interface RegionsRequest extends RequestCommon {
  /** op の名前 */
  op: "regions";
  /** 開いた文書の名前 */
  doc: string;
  /** 実寸の空間の公開 ID。用紙と記号定義の空間は対象外 */
  from: string;
  /** 求め方 */
  operation: RegionOperation;
  /** detect では線で面を囲む要素、ほかでは集合演算の左側の閉じた要素。1 つ以上で、同じ ID を繰り返さない */
  subject: MeasureElement[];
  /** 集合演算の右側の閉じた要素。書かなければ空。detect では書かない。同じ ID を繰り返さない */
  clip?: MeasureElement[];
  /** 閉じた要素の内部を決める規則。書かなければ even_odd。detect では書かない */
  fill?: RegionFill;
  /** 許容差。空間の長さの単位で正の値。既定は 0.001。整数格子の間隔はこの 1/4 で、円弧を弦に分ける目標にも使う */
  tolerance?: number;
  /** 期待する元の文書のハッシュ。open の元のバイト列のハッシュと照合する */
  expected_hash?: string;
}

/** 閉領域の求め方。detect は subject の線が囲むすべての有限の面、union・intersection・difference・xor は subject と clip の和・積・差（subject から clip を除く）・排他的論理和 */
export type RegionOperation =
  | "detect"
  | "union"
  | "intersection"
  | "difference"
  | "xor"
  | (string & {});

/** 閉じた要素の内部を決める規則。even_odd は境界を横切る回数が奇数の部分、non_zero は符号を付けた周回数が 0 でない部分 */
export type RegionFill =
  | "even_odd"
  | "non_zero"
  | (string & {});

/** 外周と穴で表した閉領域。最後の点から最初の点へ閉じる */
export interface ClosedRegion {
  /** 反時計回りの外周。格子点の座標で、辞書順で最小の点から始める */
  outer: Point2[];
  /** 時計回りの穴。輪郭の辞書順 */
  holes: Point2[][];
  /** 外周から穴を除いた面積。空間の長さの単位の 2 乗 */
  area: number;
}

/** 交点を格子点へ丸めて元の要素の線を曲げた点 */
export interface RegionRounding {
  /** 曲げた要素の公開 ID */
  id: string;
  /** 丸めた格子点 */
  position: Point2;
}

/** 閉領域を作らなかった入力の種類。degenerate は点や一直線に縮んだ要素か長さ 0 の線、open は閉領域の境界に使わなかった線の部分 */
export type RegionDiscardKind =
  | "degenerate"
  | "open"
  | (string & {});

/** 閉領域を作らなかった入力 */
export interface RegionDiscard {
  /** 元の要素の公開 ID */
  id: string;
  /** 種類 */
  kind: RegionDiscardKind;
  /** 使わなかった部分の始点。open だけが持つ */
  start?: Point2;
  /** 使わなかった部分の終点。open だけが持つ */
  end?: Point2;
}

/** 閉領域。要素の順序を入れ替えても同じ領域を返す */
export interface RegionsResult {
  /** 元の文書のハッシュ */
  hash: string;
  /** 求めた実寸の空間の公開 ID */
  from: string;
  /** 空間の長さの単位。不明な単位を補わない */
  unit: Unit;
  /** 指定した、または既定の許容差 */
  tolerance: number;
  /** 曲線を折れ線に近似した要素がある */
  approximate: boolean;
  /** 閉領域。外周、穴の順の辞書順 */
  regions: ClosedRegion[];
  /** 丸めた分割点。要素の指定順、格子点の辞書順 */
  rounded: RegionRounding[];
  /** 閉領域を作らなかった入力。degenerate、続いて open を元の入力順で返す */
  discarded: RegionDiscard[];
}

/** 指定した空間・用紙・範囲から、明示的な表（ACAD_TABLE）と罫線表、および明示的な表題欄属性（SXF・ATTRIB）と罫線・文字による表題欄を構造化して抽出する。文書を変更しない。マイナーバージョン 123 から */
export interface ExtractTablesRequest extends RequestCommon {
  /** op の名前 */
  op: "extract_tables";
  /** 開いた文書の名前 */
  doc: string;
  /** 抽出する実寸の空間または用紙の公開 ID（space/0・sheet/0 など） */
  from: string;
  /** 抽出する範囲 [min_x, min_y, max_x, max_y]。省略すると空間または用紙の全体 */
  region?: number[];
  /** 罫線の整列・接続・境界判定に使う許容差。空間または用紙の長さの単位で正の値。既定は 0.001。整数格子の間隔はこの 1/4 */
  tolerance?: number;
  /** 抽出する対象の種類（tables・title_blocks）。重複なし。省略すると両方を抽出する */
  include?: TableExtractTarget[];
  /** 期待する元の文書のハッシュ。open の元のバイト列のハッシュと照合する */
  expected_hash?: string;
  /** 結果の返し方。省略または json は応答の JSON の配列に返す。arrow または tsv を指定すると tables と title_blocks の配列は空にし、blobs に表一覧・セル一覧・表題欄項目一覧の 3 つの blob を登録して table_blobs に番号を返す */
  format?: TableFormat;
}

/** extract_tables で抽出する対象の種類。tables は表、title_blocks は表題欄 */
export type TableExtractTarget =
  | "tables"
  | "title_blocks"
  | (string & {});

/** 抽出した表の由来。explicit は ACAD_TABLE などの明示的な表要素、ruled は直交する線分・折れ線と文字から幾何抽出した罫線表 */
export type ExtractedTableKind =
  | "explicit"
  | "ruled"
  | (string & {});

/** 抽出した表題欄の由来。sxf_attribute は SXF の図面表題欄属性、symbol_attribute は記号配置の明示的な属性（ATTRIB）、ruled は用紙枠・外枠・罫線格子と文字から幾何抽出した表題欄 */
export type ExtractedTitleBlockKind =
  | "sxf_attribute"
  | "symbol_attribute"
  | "ruled"
  | (string & {});

/** 罫線表題欄が用紙枠または外枠のどの位置に接しているか */
export type TitleBlockAnchor =
  | "bottom_right"
  | "bottom_left"
  | "top_right"
  | "top_left"
  | "bottom"
  | "right"
  | "top"
  | "left"
  | "frame"
  | (string & {});

/** 抽出した表の 1 セル。結合セルは左上の起点セルだけを返す */
export interface ExtractedTableCell {
  /** 0 始まりの行番号（上から下） */
  row: number;
  /** 0 始まりの列番号（左から右） */
  column: number;
  /** 結合する行数 */
  row_span: number;
  /** 結合する列数 */
  col_span: number;
  /** セル内の文字。翻訳しない。空欄は空文字列 */
  text: string;
  /** 明示的な表のセルが記号定義を指すときの記号名 */
  symbol?: string;
  /** セルの範囲 */
  bbox: Extent;
  /** セル内の文字の元要素の公開 ID（読む順） */
  text_element_ids: string[];
  /** セルを囲む罫線または明示的な表の元要素の公開 ID（決定順） */
  border_element_ids: string[];
  /** このセルを構成する元要素の出所（重複なし・決定順） */
  sources: Source[];
}

/** 抽出した 1 つの表 */
export interface ExtractedTable {
  /** 表の由来（明示的か罫線抽出か） */
  kind: ExtractedTableKind;
  /** 明示的な表要素の公開 ID。罫線表は持たない */
  id?: string;
  /** 行数 */
  rows: number;
  /** 列数 */
  columns: number;
  /** 表の範囲 */
  bbox: Extent;
  /** セルの一覧（row、column の昇順） */
  cells: ExtractedTableCell[];
  /** この表を構成する全元要素の公開 ID（重複なし・決定順） */
  element_ids: string[];
  /** この表を構成する全元要素の出所（重複なし・決定順） */
  sources: Source[];
}

/** 抽出した表題欄の 1 項目 */
export interface ExtractedTitleBlockItem {
  /** 形式が明示する共通キー（SXF の表題欄属性のみ）。幾何抽出や ATTRIB から推測しない */
  key?: string;
  /** 元の項目名・属性タグ・見出しセルの文字。翻訳しない */
  label: string;
  /** 記号定義の属性定義が持つプロンプト（symbol_attribute で非空のときのみ） */
  prompt?: string;
  /** 値または幾何抽出の値候補。空欄は空文字列で推測しない */
  value: string;
  /** 非表示属性であるか（symbol_attribute で非表示のときのみ true） */
  hidden?: boolean;
  /** 項目の位置範囲。SXF の属性など座標を持たない場合は省く */
  bbox?: Extent;
  /** 項目名・タグの元要素の公開 ID */
  label_element_ids: string[];
  /** 値の元要素の公開 ID */
  value_element_ids: string[];
  /** この項目の元要素の出所（重複なし・決定順） */
  sources: Source[];
}

/** 抽出した 1 つの表題欄 */
export interface ExtractedTitleBlock {
  /** 表題欄の由来 */
  kind: ExtractedTitleBlockKind;
  /** 記号配置の公開 ID（symbol_attribute のみ） */
  id?: string;
  /** 記号定義の名前（symbol_attribute のみ） */
  symbol_name?: string;
  /** 罫線表題欄の元になった tables 内の 0 始まり位置 */
  table_index?: number;
  /** 用紙枠・外枠に対する表題欄の配置 */
  anchor?: TitleBlockAnchor;
  /** 表題欄の範囲。SXF 属性は持たない */
  bbox?: Extent;
  /** 項目の一覧 */
  items: ExtractedTitleBlockItem[];
  /** この表題欄を構成する全元要素の公開 ID（重複なし・決定順） */
  element_ids: string[];
  /** この表題欄を構成する全元要素の出所（重複なし・決定順） */
  sources: Source[];
}

/** extract_tables で format に arrow または tsv を指定したときの表ごとの blob 番号。tables・cells・title_block_items の順に登録する */
export interface ExtractedTableBlobs {
  /** 抽出した表一覧の blob 番号 */
  tables: number;
  /** 抽出した全セル一覧の blob 番号 */
  cells: number;
  /** 抽出した表題欄項目一覧の blob 番号 */
  title_block_items: number;
}

/** 抽出した表と表題欄の結果 */
export interface ExtractTablesResult {
  /** 元の文書のハッシュ */
  hash: string;
  /** 対象とした空間または用紙の公開 ID */
  from: string;
  /** 対象空間の長さの単位。用紙なら millimeter */
  unit: Unit;
  /** 使用した許容差 */
  tolerance: number;
  /** 整数格子の間隔（tolerance / 4） */
  grid_spacing: number;
  /** 用紙枠または検出した外枠の範囲 */
  outer_frame?: Extent;
  /** 抽出した表の総数 */
  table_count: number;
  /** 抽出した全セルの総数 */
  cell_count: number;
  /** 抽出した表題欄の総数 */
  title_block_count: number;
  /** 抽出した表題欄項目の総数 */
  title_block_item_count: number;
  /** 抽出した表の一覧。format に arrow または tsv を指定したときは空 */
  tables: ExtractedTable[];
  /** 抽出した表題欄の一覧。format に arrow または tsv を指定したときは空 */
  title_blocks: ExtractedTitleBlock[];
  /** format に arrow または tsv を指定したときの blob 番号。json または省略時は持たない */
  table_blobs?: ExtractedTableBlobs;
}

/** 同じ実寸の空間の要素のオフセット・トリム・延長・面取り・フィレットの結果の形を求める。文書を変更しない。結果は apply の remove・replace・add で当てる。形の種類が変わるときは replace でなく remove と add にする。マイナーバージョン 92 から */
export interface ConstructRequest extends RequestCommon {
  /** op の名前 */
  op: "construct";
  /** 開いた文書の名前 */
  doc: string;
  /** 実寸の空間の公開 ID。用紙と記号定義の空間は対象外 */
  from: string;
  /** 作図の種類 */
  operation: ConstructOperation;
  /** 作図する要素。線分・円・円弧。面取りとフィレットでは 1 本目の線分 */
  target: MeasureElement;
  /** 面取りとフィレットの 2 本目の線分。target と端点を共有し、target と異なる ID */
  second?: MeasureElement;
  /** トリムと延長の境界の要素。線分・円・円弧・折れ線と、近似する曲線。1 つ以上で、同じ ID と target を含めない */
  boundaries?: MeasureElement[];
  /** トリムで削る区間を選ぶ点。線分は元の直線へ垂直に投影し、円・円弧は中心からの向きで選ぶ */
  pick?: Point2;
  /** 延長する端点 */
  end?: ConstructEnd;
  /** オフセットの距離。線分は始点から終点へ向かって左、円・円弧は外側を正にする */
  distance?: number;
  /** 面取りで、共有する端点から target と second の上を進む正の距離 [target, second] */
  distances?: number[];
  /** フィレットの円弧の正の半径 */
  radius?: number;
  /** 許容差。空間の長さの単位で正の値。既定は 0.001。整数格子の間隔はこの 1/4 で、境界の曲線を近似する目標にも使う */
  tolerance?: number;
  /** 期待する元の文書のハッシュ。open の元のバイト列のハッシュと照合する */
  expected_hash?: string;
}

/** offset は distance だけ平行に移した新しい形、trim は pick を含む区間を最初に当たる境界の間で削った残り、extend は end の端点を最初に当たる境界まで延ばした形、chamfer は target と second の角を distances で切る線分、fillet は radius の接する円弧 */
export type ConstructOperation =
  | "offset"
  | "trim"
  | "extend"
  | "chamfer"
  | "fillet"
  | (string & {});

/** 延長する端点。start は始点を逆向きへ、end は終点を進む向きへ延ばす */
export type ConstructEnd =
  | "start"
  | "end"
  | (string & {});

/** 元の要素を置き換える形。空なら要素を消す。2 つなら 1 つ目で置き換えて 2 つ目を足す。円をトリムした円弧のように種類が変わる形は、元の要素を消して足す */
export interface ConstructReplacement {
  /** 置き換える要素の公開 ID */
  id: string;
  /** 置き換える形。元の向きの順 */
  geometries: Geometry[];
}

/** トリムと延長で採用した境界と切断点 */
export interface ConstructCut {
  /** 境界の要素の公開 ID */
  boundary: string;
  /** 元の交点を丸めた格子点 */
  position: Point2;
  /** 元の交点が格子点でなく、近い格子点へ丸めた */
  rounded: boolean;
  /** 丸めた点を元の線・円の上へ投影したため、正確な切断位置と異なる */
  adjusted: boolean;
}

/** 作図の結果の形。文書は変わらない */
export interface ConstructResult {
  /** 元の文書のハッシュ */
  hash: string;
  /** 求めた実寸の空間の公開 ID */
  from: string;
  /** 空間の長さの単位。不明な単位を補わない */
  unit: Unit;
  /** 指定した、または既定の許容差 */
  tolerance: number;
  /** 境界の曲線を折れ線に近似した */
  approximate: boolean;
  /** 置き換える要素。target、second の順 */
  replace: ConstructReplacement[];
  /** 足す形。オフセットの形、面取りの線分、フィレットの円弧 */
  add: Geometry[];
  /** トリムと延長で採用した切断点。元の向きの順 */
  cuts: ConstructCut[];
}

/** 文書の点の表し方。フィールドの意味は point_style_edit と同じ */
export interface PointStyleSummary {
  /** 基本の形 */
  mark: PointMark;
  /** 円で囲む */
  circle: boolean;
  /** 四角で囲む */
  square: boolean;
  /** 大きさ。意味は size_kind で決まる */
  size: number;
  /** 大きさの意味 */
  size_kind: PointSizeKind;
}

/** 実寸の空間の要約 */
export interface SpaceSummary {
  /** 空間の ID（space/0）。entities の要素の ID の始まりと同じ（決定 0156） */
  id?: string;
  /** 文書の単位 */
  unit: Unit;
  /** 要素の数 */
  elements: ElementCounts;
  /** 線分の端点と文字の基点を囲む範囲。文書の単位。要素がなければ持たない */
  extent?: Extent;
}

/** 用紙の要約 */
export interface SheetSummary {
  /** 用紙の ID。LAYOUT がハンドルを持てば sheet/h22、なければ読んだ順の番号（sheet/0）。entities の要素の ID の始まりと同じ（決定 0156） */
  id?: string;
  /** 元の形式の用紙の名前（DXF・DWG のレイアウトの名前）。翻訳しない。なければ持たない */
  name?: string;
  /** 用紙の幅と高さ（mm）。分からなければ持たない */
  size?: number[];
  /** 要素の数 */
  elements: ElementCounts;
  /** ビューの数 */
  views: number;
  /** ビューの詳細。元の順に返す。マイナーバージョン 81 から */
  view_details: ViewDetail[];
  /** 線分の端点と文字の基点を囲む範囲。用紙の mm。要素がなければ持たない */
  extent?: Extent;
}

/** 実寸の単位 */
export type Unit =
  | "millimeter"
  | "centimeter"
  | "meter"
  | "inch"
  | "foot"
  | "unknown"
  | (string & {});

/** 種類ごとの要素の数 */
export interface ElementCounts {
  /** 線分 */
  lines: number;
  /** 文字 */
  texts: number;
  /** 円。マイナーバージョン 81 から */
  circles: number;
  /** 円弧・楕円弧・スプラインなどの曲線。マイナーバージョン 81 から */
  curves: number;
  /** 折れ線。マイナーバージョン 81 から */
  polylines: number;
  /** 書式つきの文字。マイナーバージョン 81 から */
  formatted_texts: number;
  /** 寸法。マイナーバージョン 81 から */
  dimensions: number;
  /** 引出線。マイナーバージョン 81 から */
  leaders: number;
  /** 引出線つきの注記。マイナーバージョン 81 から */
  callouts: number;
  /** 表。マイナーバージョン 81 から */
  tables: number;
  /** アンダーレイ。マイナーバージョン 81 から */
  underlays: number;
  /** 記号の配置。中の要素を展開しない。マイナーバージョン 81 から */
  symbols: number;
  /** ハッチング。マイナーバージョン 81 から */
  hatches: number;
  /** 点。マイナーバージョン 81 から */
  points: number;
}

/** 2D のビュー。変換行列と切り抜きを保ち、尺度・向き・見えるモデル範囲を決定的に求める */
export interface ViewDetail {
  /** 対象の実寸の空間の公開 ID */
  space: string;
  /** モデル座標から用紙の mm への [a,b,c,d,e,f]。点を (ax+by+c,dx+ey+f) に写す */
  matrix: number[];
  /** モデルの X 軸・Y 軸の 1 単位に対応する用紙の長さ [SX,SY]（mm）。回転・せん断・反転でも各軸の正の長さを返す */
  scale: number[];
  /** モデル単位を mm に直した、各軸の縮尺の比 [SX,SY]。1:100 なら 0.01。単位不明なら持たない */
  ratio?: number[];
  /** 用紙の X 軸から見たモデルの X 軸の向き。度、反時計回り、-180〜180 */
  rotation: number;
  /** 変換が向きを反転する */
  mirrored: boolean;
  /** 用紙の mm での切り抜きの頂点。元の順を保ち、空なら切り抜かない */
  clip: Point2[];
  /** 同じ頂点を逆変換したモデル座標。元の順を保つ */
  model_clip: Point2[];
  /** model_clip を囲む範囲。切り抜きが空なら持たない。モデルの単位 */
  extent?: Extent;
  /** ビューの出所 */
  source: Source;
}

/** 点を囲む、軸に沿った長方形 */
export interface Extent {
  /** X の最小 */
  min_x: number;
  /** Y の最小 */
  min_y: number;
  /** X の最大 */
  max_x: number;
  /** Y の最大 */
  max_y: number;
}

/** 開いた文書を図面モデル（L2、決定 0022）に変換し、要素の一覧を返す。実寸の空間、用紙の順に、それぞれの要素を入力の順に並べる（決定 0117） */
export interface EntitiesRequest extends RequestCommon {
  /** op の名前 */
  op: "entities";
  /** 文書の名前。open で作ったもの */
  doc: string;
  /** すべての条件で絞った後の、返す最初の要素の位置。前の応答の next_offset を渡す。書かなければ 0 */
  offset?: number;
  /** 返す要素の数の上限。書かなければ 1000 */
  limit?: number;
  /** 返すフィールドの名前。1 つ以上で、重ねない。id は書かなくても返す。書かなければ id・kind・layer・source を返す（決定 0118） */
  fields?: EntityField[];
  /** [最小の X, 最小の Y, 最大の X, 最大の Y]。範囲がこの長方形と重なるか接する要素だけを返す。空間か用紙それぞれの座標で比べる（決定 0118） */
  region?: number[];
  /** 空間か用紙の ID（space/0・sheet/h22 など）。書けば、その空間か用紙の要素だけを返す。記号の定義の空間（space/h1F など。BLOCK のハンドルから作る、決定 0156）も指せ、書かなければ定義の中の要素は返さない。ない ID なら要素を返さない。view とは同時に指定できない。マイナーバージョン 31 から（決定 0177） */
  place?: string;
  /** 用紙上のビュー ID（sheet/0/view/0・sheet/h22/view/1 など。drawing の sheets[].id と /view/ と view_details の 0 始まりの添字で組む）。指定したビューが参照するモデル空間から、そのビューで見えるレイヤ（非表示・フリーズ・ビュー固有の非表示を除く）にあり、切り抜き範囲と重なるか接する要素だけを入力の順で返す。切り抜きが空なら可視レイヤの全要素を返す。place とは同時に指定できない。不正な ID や存在しないビューは call.value.invalid で失敗する。マイナーバージョン 125 から */
  view?: string;
  /** 要素の公開 ID の一覧。いずれかに一致する要素だけを返す。空なら要素を返さず、ない ID は無視する。重複しても要素を増やさない。ほかの条件とも合わせる。マイナーバージョン 80 から */
  ids?: string[];
  /** tables.layers の公開 ID の一覧。名前ではない。いずれかのレイヤの要素だけを返す。空なら要素を返さず、ない ID は無視する。ほかの条件とも合わせる。マイナーバージョン 80 から */
  layers?: string[];
  /** 要素の種類の一覧。いずれかの種類だけを返す。空なら要素を返さず、重複しても要素を増やさない。ほかの条件とも合わせる。マイナーバージョン 80 から */
  kinds?: EntityKind[];
  /** 出所の条件。指定したすべての項目を満たす要素だけを返す。ほかの条件とも合わせる。マイナーバージョン 80 から */
  source?: EntitySourceFilter;
  /** 結果の返し方。省略または json は従来どおり items に返す。arrow または tsv を指定すると items は空にし、blobs に表の blob を登録して blob に番号を返す。マイナーバージョン 118 から */
  format?: TableFormat;
}

/** 元の要素の出所による条件。空のオブジェクトなら制限しない。出所を持たない要素は指定した条件を満たさない */
export interface EntitySourceFilter {
  /** L1 のレコード番号と完全に一致する */
  record?: number;
  /** L1 のバイト範囲との重なり。start を含み end を含まない、空でない範囲。境界が接するだけなら一致しない */
  bytes?: ByteRange;
  /** AutoCAD のハンドル。接頭辞なし、1〜16 桁の 16 進の文字列。大文字と小文字を区別せず、数値で比べる。instance とは同時に指定できない */
  handle?: string;
  /** SXF のインスタンス番号。1〜20 桁の符号なし 64 bit 整数の 10 進文字列。数値で比べる。handle とは同時に指定できない */
  instance?: string;
}

/** 要素の一覧の一部。移さなかった図形と値は、診断で返す */
export interface EntitiesResult {
  /** offset から limit 個までの要素 */
  items: Entity[];
  /** 全体の要素の数 */
  total: number;
  /** 続きの最初の要素の位置。続きがなければ持たない */
  next_offset?: number;
  /** format に arrow または tsv を指定したときの表の blob 番号。json または省略時は持たない。マイナーバージョン 118 から */
  blob?: number;
}

/** 図面モデルの要素 */
export interface Entity {
  /** 空間か用紙と、出所で作る ID（space/0/h2F、space/0/r12、sheet/1/b4096 など）。出所の部分は、形式が持つキー（ハンドル）があればキーで作り、書き戻しても前の要素が増えても変わらない。同じバイト列には、どのバージョンでも同じ ID を返す（決定 0117・0156） */
  id: string;
  /** 形の種類 */
  kind?: EntityKind;
  /** レイヤの元の名前。翻訳しない。図面モデルにレイヤがなければ持たない */
  layer?: string;
  /** 元の形式のレコード */
  source?: Source;
  /** 形の定義から求めた範囲。文字の字形・線の太さ・記号の中身は含めない。囲む点がなければ持たない（決定 0118） */
  bbox?: Extent;
  /** 要素のレイヤ・スタイル・形のハッシュ。出所の位置は含めない。変更の前提条件に使う（v2: と 32 桁の 16 進、決定 0156） */
  hash?: string;
  /** 形の値。Drawing2D の全 14 種類の要素（線分・円・曲線（円弧・楕円・スプライン・クロソイド）・折れ線・文字・書式つきの文字・寸法・引出線・引出線つきの注記・表・アンダーレイ・記号・ハッチング・点）を返す。点と違う座標の系の長さを持つ形など、形の値で表せない壊れた値だけは省いて drawing.entity-geometry.unsupported を診断する。apply の replace・add で書ける範囲は各形の説明に従う（決定 0139）。マイナーバージョン 10 から、全種類への拡張はマイナーバージョン 125 から */
  geometry?: Geometry;
  /** 要素自身のスタイル。fields に style を指定したときだけ返す。マイナーバージョン 79 から */
  style?: EntityStyle;
  /** 要素に付く拡張の一覧。fields に extensions を指定したときだけ返し、拡張がなければ空の一覧。マイナーバージョン 79 から */
  extensions?: EntityExtension[];
}

/** entities で返す要素のフィールド（決定 0118） */
export type EntityField =
  | "id"
  | "kind"
  | "layer"
  | "source"
  | "bbox"
  | "hash"
  | "geometry"
  | "style"
  | "extensions"
  | (string & {});

/** 要素自身が持つスタイル。継承は解かず、色表の RGB も補わない。色・線種・線幅の形は restyle と同じ。透過性は読むだけで、restyle の指定には含めない */
export interface EntityStyle {
  /** 色の符号・図面内 RGB、または継承元 */
  color: ColorChange;
  /** 継承元か、tables が返す線種の公開 ID */
  line_type: LineTypeChange;
  /** 要素自身の線種の倍率。文書や配置の倍率を掛けない */
  line_type_scale: number;
  /** 線幅の指定。元の形式から読めていなければ持たない */
  line_weight?: LineWeightChange;
  /** 透過性の指定 */
  transparency: EntityTransparency;
}

/** 透過性。inherit または alpha の一方を返す */
export interface EntityTransparency {
  /** 継承元 */
  inherit?: Inherit;
  /** 不透明度。0 は透明、255 は不透明 */
  alpha?: number;
}

/** 要素に付く形式固有の情報。元の順序を保ち、失効した値も current を偽にして返す。書き戻す操作ではない */
export interface EntityExtension {
  /** 値の型を定める名前空間 */
  namespace: string;
  /** 元の名前。翻訳しない */
  name: string;
  /** 元の形式のバージョン。不明なら持たない */
  version?: string;
  /** 名前空間の値の型のバージョン */
  schema: number;
  /** 拡張が依存する元の要素のハッシュ。要素に依存するハッシュがなければ持たない */
  basis?: string;
  /** basis が現在の要素のハッシュと一致する */
  current: boolean;
  /** 元の順序と型を保つフィールド */
  fields: EntityExtensionField[];
  /** 拡張の出所 */
  source: Source;
}

/** 拡張のフィールド。同じキーの重複と並びを保つ */
export interface EntityExtensionField {
  /** 元のキー */
  key: string;
  /** 元の形式の値の番号。番号がなければ持たない */
  code?: number;
  /** 型付きの値 */
  value: EntityExtensionValue;
}

/** 拡張の値。整数・ハンドル・バイト列は文字列で正確に返し、実数と点は有限値だけを返す */
export type EntityExtensionValue =
  | EntityExtensionText
  | EntityExtensionInteger
  | EntityExtensionReal
  | EntityExtensionPoint
  | EntityExtensionHandle
  | EntityExtensionBytes;

/** 元の文字列 */
export interface EntityExtensionText {
  /** 値の型 */
  kind: "text";
  /** 文字列 */
  value: string;
}

/** 符号付き 64 bit 整数 */
export interface EntityExtensionInteger {
  /** 値の型 */
  kind: "integer";
  /** 10 進の文字列。負数以外には符号を付けず、先頭の 0 を付けない */
  value: string;
}

/** 有限の実数 */
export interface EntityExtensionReal {
  /** 値の型 */
  kind: "real";
  /** 実数 */
  value: number;
}

/** 3 次元の点やベクトル。単位と空間は名前空間が定める */
export interface EntityExtensionPoint {
  /** 値の型 */
  kind: "point";
  /** [X, Y, Z] の有限値 */
  value: number[];
}

/** 元の形式のオブジェクトを指す符号なし 64 bit の値 */
export interface EntityExtensionHandle {
  /** 値の型 */
  kind: "handle";
  /** 大文字の 16 進の文字列。接頭辞と先頭の 0 を付けない */
  value: string;
}

/** 元のバイト列 */
export interface EntityExtensionBytes {
  /** 値の型 */
  kind: "bytes";
  /** 1 バイトを小文字の 16 進 2 桁にした文字列。空も保つ */
  value: string;
}

/** 形の値。点は要素の空間か用紙の座標、長さは同じ単位（実寸の空間は文書の単位、用紙は mm）、角度は度で反時計回り。shape の値で形が決まる */
export type Geometry =
  | LineGeometry
  | CircleGeometry
  | ArcGeometry
  | EllipseGeometry
  | PolylineGeometry
  | TextGeometry
  | FormattedTextGeometry
  | SymbolGeometry
  | SplineGeometry
  | DimensionGeometry
  | LeaderGeometry
  | PointGeometry
  | CalloutGeometry
  | TableGeometry
  | HatchGeometry
  | ClothoidGeometry
  | UnderlayGeometry;

/** ハッチング（塗りつぶし・SOLID・TRACE・模様・グラデーション）。entities は連動・辺の並びの境界・グラデーション・用紙上の模様・境界の出所も含めて返す（マイナーバージョン 125 から）。apply（DXF と DWG への追加）は従来どおり非連動で、閉じた折れ線（膨らみ付き）と円の境界、単色か線の定義を明示した模様だけを受ける。用紙への模様の追加は原点が 0 で 1 単位が 1 mm のときに限る。マイナーバージョン 75 から */
export interface HatchGeometry {
  /** 形の種類 */
  shape: "hatch";
  /** 境界の輪。入力の順。apply では 1 つ以上 */
  loops: HatchLoop[];
  /** 輪の中の輪の埋め方 */
  islands: HatchIslands;
  /** 中を埋めるもの */
  fill: HatchFill;
  /** fill が pattern のときだけ持つ模様の定義 */
  pattern?: HatchPattern;
  /** fill が gradient のときだけ持つグラデーションの定義。entities の読み取り専用。マイナーバージョン 125 から */
  gradient?: HatchGradient;
  /** 用紙上のハッチングで、模様の長さが図面の単位のままであることを示す。真のときだけ返す。entities の読み取り専用。マイナーバージョン 125 から */
  pattern_in_drawing_units?: boolean;
  /** 境界を作った要素に合わせて境界を作り直すか。真のときだけ返す。entities の読み取り専用。マイナーバージョン 125 から */
  associative?: boolean;
  /** 境界を探した点 [[X, Y], ...]。書かなければ空 */
  seeds?: number[][];
}

/** ハッチングの境界の輪 */
export interface HatchLoop {
  /** 折れ線・円・辺の並び */
  boundary: HatchBoundary;
  /** 外側の輪 */
  external: boolean;
  /** いちばん外の輪 */
  outermost: boolean;
  /** 境界を探して作った輪か。真のときだけ返す。entities の読み取り専用。マイナーバージョン 125 から */
  derived?: boolean;
  /** 文字の枠か。真のときだけ返す。entities の読み取り専用。マイナーバージョン 125 から */
  text_box?: boolean;
  /** 輪を作った要素の出所。入力の順。空のときは省く。entities の読み取り専用。マイナーバージョン 125 から */
  sources?: Source[];
}

/** 輪の形。折れ線・円・辺の並び。apply では closed が真で頂点が 2 つ以上の折れ線と円だけを受ける */
export type HatchBoundary =
  | PolylineGeometry
  | CircleGeometry
  | HatchEdgesBoundary;

/** 辺の並びで表すハッチングの境界の輪。entities の読み取り専用。マイナーバージョン 125 から */
export interface HatchEdgesBoundary {
  /** 境界の種類 */
  shape: "edges";
  /** 輪をなす辺の並び。入力の順 */
  edges: HatchEdge[];
}

/** ハッチングの境界をなす 1 本の辺。shape の値で形が決まる */
export type HatchEdge =
  | LineGeometry
  | ArcGeometry
  | EllipseGeometry
  | SplineGeometry
  | ClothoidGeometry;

/** nested は外から奇数番目の内側、outer はいちばん外と次の輪の間、ignore は内側の輪を無視して埋める */
export type HatchIslands =
  | "nested"
  | "outer"
  | "ignore"
  | (string & {});

/** solid は要素の色で塗り、pattern は線の組で埋め、gradient はグラデーションで塗る（マイナーバージョン 125 から） */
export type HatchFill =
  | "solid"
  | "pattern"
  | "gradient"
  | (string & {});

/** ハッチングのグラデーションの定義。マイナーバージョン 125 から */
export interface HatchGradient {
  /** 元の名前。翻訳しない */
  name: string;
  /** 回転（度） */
  angle: number;
  /** 中心からのずれ。0 は中心 */
  shift: number;
  /** 色の RGB [[R, G, B], ...]。入力の順 */
  colors: number[][];
  /** 1 色で塗るときの色の濃さ。2 色なら省く */
  tint?: number;
}

/** 模様の名前と線の定義。外部の定義ファイルを読まず、lines の値を使う */
export interface HatchPattern {
  /** 元の名前。空と制御文字を含むものは受けない */
  name: string;
  /** 定義の出どころ */
  origin: HatchPatternOrigin;
  /** 定義に加えた回転（度） */
  angle: number;
  /** 定義に掛けた尺度か、利用者が決めた線の間隔。0 より大きい */
  scale: number;
  /** 線の組を 90 度回して重ねる */
  double: boolean;
  /** angle と scale を当てた後の線の組。1 つ以上 */
  lines: HatchPatternLine[];
}

/** user_defined は利用者が決めた平行線、predefined は形式が名前で決めた定義、custom は利用者の定義 */
export type HatchPatternOrigin =
  | "user_defined"
  | "predefined"
  | "custom"
  | (string & {});

/** 1 組の平行線。基点・ずれ・線の長さは要素の座標と単位に従う */
export interface HatchPatternLine {
  /** 線の向き（度） */
  angle: number;
  /** 1 本の線が通る点 [X, Y] */
  base: number[];
  /** 隣の線までのずれ [X, Y]。両方 0 にはしない */
  offset: number[];
  /** 正は線、負は間、0 は点。空なら実線 */
  dashes: number[];
}

/** 線分 */
export interface LineGeometry {
  /** 形の種類 */
  shape: "line";
  /** 始点 [X, Y] */
  start: number[];
  /** 終点 [X, Y] */
  end: number[];
}

/** 円 */
export interface CircleGeometry {
  /** 形の種類 */
  shape: "circle";
  /** 中心 [X, Y] */
  center: number[];
  /** 半径。0 より大きい */
  radius: number;
}

/** 円弧。始まりの角度から終わりの角度へ、反時計回りにたどる（ハッチングの境界の辺では counterclockwise が偽のとき時計回り） */
export interface ArcGeometry {
  /** 形の種類 */
  shape: "arc";
  /** 中心 [X, Y] */
  center: number[];
  /** 半径。0 より大きい */
  radius: number;
  /** 始まりの角度（度） */
  start_angle: number;
  /** 終わりの角度（度） */
  end_angle: number;
  /** 反時計回りにたどるか。省けば真。ハッチングの境界の辺が時計回りのときだけ偽を返す。apply では真または省略だけを受ける。マイナーバージョン 125 から */
  counterclockwise?: boolean;
}

/** 楕円か楕円の弧。始まりの角度から終わりの角度へ、反時計回りにたどる（ハッチングの境界の辺では counterclockwise が偽のとき時計回り）。閉じた楕円は 0 度から 360 度。マイナーバージョン 11 から */
export interface EllipseGeometry {
  /** 形の種類 */
  shape: "ellipse";
  /** 中心 [X, Y] */
  center: number[];
  /** 長軸の端の点 [X, Y]。中心と違う点 */
  major: number[];
  /** 短軸の長軸に対する比。0 より大きく 1 以下 */
  ratio: number;
  /** 始まりの角度（度）。楕円を円に引き延ばしたときの角度 */
  start_angle: number;
  /** 終わりの角度（度）。楕円を円に引き延ばしたときの角度 */
  end_angle: number;
  /** 反時計回りにたどるか。省けば真。ハッチングの境界の辺が時計回りのときだけ偽を返す。apply では真または省略だけを受ける。マイナーバージョン 125 から */
  counterclockwise?: boolean;
}

/** クロソイド（決定 0123）。原点（曲率が 0 の点）からの長さ s の点での接線の向きは、原点での向きから s²/2A² ラジアンだけ曲がる向きへ回る。entities の読み取り専用で、apply ではまだ書けない。マイナーバージョン 125 から */
export interface ClothoidGeometry {
  /** 形の種類 */
  shape: "clothoid";
  /** 原点 [X, Y] */
  origin: number[];
  /** パラメーター A。0 より大きい */
  parameter: number;
  /** 原点での接線の向き（度） */
  angle: number;
  /** 反時計回り（左）に曲がるか */
  counterclockwise: boolean;
  /** 原点からの始まりの長さ。原点より手前は負 */
  start: number;
  /** 原点からの終わりの長さ。原点より手前は負 */
  end: number;
}

/** ラスター画像や外部アンダーレイ（PDF・DWF・DGN、決定 0114）。資源は参照名で返し、コアは外部ファイルを開かない。entities の読み取り専用で、apply ではまだ書けない。マイナーバージョン 125 から */
export interface UnderlayGeometry {
  /** 形の種類 */
  shape: "underlay";
  /** 資源の種類 */
  kind: UnderlayKind;
  /** 元の参照名（ファイルのパスなど）。翻訳も正規化もしない */
  path: string;
  /** 資源の中のページなど。元の形式が持たなければ省く */
  page?: string;
  /** 置き方 */
  frame: UnderlayFrame;
  /** 切り抜き。頂点は元の形式のアンダーレイの座標。切り抜かなければ省く */
  clip?: GeometryClip;
  /** 表示するか */
  visible: boolean;
}

/** アンダーレイの資源の種類 */
export type UnderlayKind =
  | "image"
  | "pdf"
  | "dwf"
  | "dgn"
  | (string & {});

/** アンダーレイの置き方。kind の値で形が決まる */
export type UnderlayFrame =
  | UnderlayPixelsFrame
  | UnderlayCornersFrame
  | UnderlayScaledFrame;

/** 画素の格子。元の形式が持つ画素の数と、左下・右下・左上の角 */
export interface UnderlayPixelsFrame {
  /** 置き方の種類 */
  kind: "pixels";
  /** 画素の数 [横, 縦] */
  size: number[];
  /** 左下の角 [X, Y] */
  origin: number[];
  /** 右下の角 [X, Y] */
  right: number[];
  /** 左上の角 [X, Y] */
  top: number[];
}

/** 内容の全体を、左下・右下・左上の角の平行四辺形に収める置き方 */
export interface UnderlayCornersFrame {
  /** 置き方の種類 */
  kind: "corners";
  /** 左下の角 [X, Y] */
  origin: number[];
  /** 右下の角 [X, Y] */
  right: number[];
  /** 左上の角 [X, Y] */
  top: number[];
}

/** 資源の内容の座標を、尺度・回転・移動で写す置き方 */
export interface UnderlayScaledFrame {
  /** 置き方の種類 */
  kind: "scaled";
  /** 内容の原点を置く点 [X, Y] */
  origin: number[];
  /** 内容の 1 単位の X と Y の長さ [X, Y] */
  scale: number[];
  /** 回転（度、反時計回り） */
  rotation: number;
}

/** アンダーレイの切り抜き。vertices が 2 つなら向かい合う角の長方形 */
export interface GeometryClip {
  /** 境界の頂点 [[X, Y], ...] */
  vertices: number[][];
  /** 境界の内側を隠すか */
  inverted: boolean;
}

/** 頂点を結んだ折れ線。entities は一定の幅（width）と頂点ごとの幅（vertex_widths）も返す（マイナーバージョン 125 から）。apply の add は幅を持たない折れ線だけを受ける */
export interface PolylineGeometry {
  /** 形の種類 */
  shape: "polyline";
  /** 頂点の [X, Y] の並び。apply では 2 つ以上 */
  points: number[][];
  /** 頂点ごとの、次の頂点への弧の膨らみ（中心角の 4 分の 1 の正接。正は反時計回り）。points と同じ数。書かなければどれも 0 */
  bulges?: number[];
  /** 最後の頂点から最初の頂点へ結ぶ */
  closed: boolean;
  /** 一定の幅。幅を持たないときは省く。apply の add では書けず、replace では元と同じ値か省略だけを受ける。マイナーバージョン 125 から */
  width?: number;
  /** 頂点ごとの次の頂点までの始まりと終わりの幅 [[始端幅, 終端幅], ...]。幅を持たないときは省く。entities の読み取り専用。マイナーバージョン 125 から */
  vertex_widths?: number[][];
}

/** 1 点か 2 点の間に置く文字。置き換えるときは、位置合わせを元の値のままにし、書かない幅の倍率・斜体・反転も元の値を受け継ぐ。足すときは、2 点目がなければ書かない位置合わせを左の基準線にし、幅の倍率 1・斜体なし・反転なしにする */
export interface TextGeometry {
  /** 形の種類 */
  shape: "text";
  /** 内容。1 行 */
  content: string;
  /** 基点 [X, Y]。2 点の間に合わせる文字では 1 点目 */
  position: number[];
  /** 2 点の間に合わせる文字の 2 点目 [X, Y]。合わせ方（fit）と一緒に書く。置き換えでは、1 点に置く文字と 2 点の間に合わせる文字を入れ替えられない。マイナーバージョン 17 から */
  end?: number[];
  /** 2 点の間への合わせ方。2 点目（end）と一緒に書く。マイナーバージョン 17 から */
  fit?: TextFit;
  /** 1 点に置く文字の水平の位置合わせ。left のときは entities が省き、足すときも省けば left。2 点の間に合わせる文字には書けない。置き換えるときは元と同じ値だけを受ける。マイナーバージョン 69 から */
  horizontal?: TextHorizontal;
  /** 1 点に置く文字の垂直の位置合わせ。baseline のときは entities が省き、足すときも省けば baseline。2 点の間に合わせる文字には書けない。置き換えるときは元と同じ値だけを受ける。マイナーバージョン 69 から */
  vertical?: TextVertical;
  /** 高さ。0 より大きい */
  height: number;
  /** 高さ（height）を用紙の mm で表すか。実寸の空間の文字が用紙の長さで高さを持つとき（JWW）、entities は真を返す。足す・置き換えるときに真を書けば、高さを用紙の mm として渡す。偽のときは entities が省き、省けば高さを点と同じ単位とする。マイナーバージョン 93 から */
  height_on_paper?: boolean;
  /** 回転（度）。2 点の間に合わせる文字では、1 点目から 2 点目への向きと同じでなければならない */
  rotation: number;
  /** 幅の倍率。0 より大きい。1 のときは entities が省き、足すときも省けば 1、置き換えるときは省けば元の値を受け継ぐ。マイナーバージョン 69 から */
  width_factor?: number;
  /** 斜体の角度（度）。0 のときは entities が省き、足すときも省けば 0、置き換えるときは省けば元の値を受け継ぐ。マイナーバージョン 69 から */
  oblique?: number;
  /** 左右を裏返すか。偽のときは entities が省き、足すときも省けば偽、置き換えるときは省けば元の値を受け継ぐ。マイナーバージョン 69 から */
  backward?: boolean;
  /** 上下を反転するか。偽のときは entities が省き、足すときも省けば偽、置き換えるときは省けば元の値を受け継ぐ。マイナーバージョン 69 から */
  upside_down?: boolean;
  /** 文字スタイルの元の名前。entities は返し、足すときは図面にある名前を指す（省けば Standard）。DXF に文字スタイルの定義がないときは Standard だけを受ける。置き換えるときは、省けば元の名前を保ち、DXF・DWG は定義のある別の文字スタイルも受ける。style_id と一緒に書くなら、同じ文字スタイルを指す。マイナーバージョン 12 から */
  style?: string;
  /** 文字スタイルの ID。tables が返したもの。entities は、名前で引いた文字スタイルの ID を返す。足す・置き換えるときは、名前の代わりに書ける（名前より先に使う）。同じ名前（大文字と小文字を区別しない）の項目が複数あれば書き戻せない。マイナーバージョン 23 から */
  style_id?: string;
}

/** 1 点に置く文字の水平の位置合わせ。middle は水平と垂直の両方を外形の中央に合わせる（DXF の 72 = 4） */
export type TextHorizontal =
  | "left"
  | "center"
  | "right"
  | "middle"
  | (string & {});

/** 1 点に置く文字の垂直の位置合わせ */
export type TextVertical =
  | "baseline"
  | "bottom"
  | "middle"
  | "top"
  | (string & {});

/** 2 点の間への合わせ方。aligned は縦横の比を保って高さも変え、fit は高さを保って幅だけを変える */
export type TextFit =
  | "aligned"
  | "fit"
  | (string & {});

/** 書式つきの文字（DXF の MTEXT）。置き換えるときは、枠の高さ・書き進める向き・行送り・背景・高さの意味を元の値のままにする。足すときは、枠の高さなし・左から右・行送り 1 倍・背景なしにする。マイナーバージョン 13 から */
export interface FormattedTextGeometry {
  /** 形の種類 */
  shape: "formatted_text";
  /** 内容。書式の符号（\P の改行など）を含めた、元の形式の内容のまま */
  content: string;
  /** 基点 [X, Y] */
  position: number[];
  /** 高さ。0 より大きい */
  height: number;
  /** 回転（度） */
  rotation: number;
  /** 基点に合わせる枠の位置 */
  attachment?: Attachment;
  /** 折り返す枠の幅。0 より大きい。書かなければ折り返さない */
  width?: number;
  /** 文字スタイルの元の名前。entities は返し、足すときは図面にある名前を指す（省けば Standard）。置き換えるときは、省けば元の名前を保ち、DXF・DWG は定義のある別の文字スタイルも受ける。style_id と一緒に書くなら、同じ文字スタイルを指す */
  style?: string;
  /** 文字スタイルの ID。tables が返したもの。entities は、名前で引いた文字スタイルの ID を返す。足す・置き換えるときは、名前の代わりに書ける（名前より先に使う）。同じ名前（大文字と小文字を区別しない）の項目が複数あれば書き戻せない。マイナーバージョン 23 から */
  style_id?: string;
}

/** スプライン（NURBS）。制御点で決まるもの（マイナーバージョン 15 から）と、フィット点で決まるもの（マイナーバージョン 18 から）がある。entities は制御点とフィット点の両方を持つスプラインや接線付きのスプラインもそのまま返す（マイナーバージョン 125 から）。apply は従来どおり制御点だけかフィット点だけ（非ゼロの接線）のスプラインを受け、置き換えでは両者を入れ替えない */
export interface SplineGeometry {
  /** 形の種類 */
  shape: "spline";
  /** 次数。1 以上 */
  degree: number;
  /** ノットの並び。周期的でなければ、制御点の数と次数と 1 の和の数。フィット点だけで決まるものは空 */
  knots: number[];
  /** 制御点の [X, Y] の並び。次数より多い。フィット点だけで決まるものは空 */
  control: number[][];
  /** 制御点ごとの重み。0 より大きい。有理のスプラインだけが持ち、書かなければ有理でない */
  weights?: number[];
  /** フィット点の [X, Y] の並び。apply では 2 つ以上で、ノットと制御点は空・重みなし。マイナーバージョン 18 から */
  fit?: number[][];
  /** 始まりの接線の向き [X, Y]。apply ではフィット点で決まるスプラインの 0 でない向きだけを受ける。マイナーバージョン 18 から */
  start_tangent?: number[];
  /** 終わりの接線の向き [X, Y]。apply ではフィット点で決まるスプラインの 0 でない向きだけを受ける。マイナーバージョン 18 から */
  end_tangent?: number[];
  /** 閉じている */
  closed: boolean;
  /** 周期的 */
  periodic: boolean;
}

/** 寸法。種類（kind）ごとに、その種類の定義点のフィールドを持つ。測定値（measurement）は元の形式が保存した値で、定義点から測り直さない。寸法を描いた部品（ブロック）は形の値に含めない。置き換え（DXF と DWG の DIMENSION・対応する ARC_DIMENSION）では定義点と文字を書き直し、測定値を測り直して表示の部品を作り直す（マイナーバージョン 74 から。それまでは置き換えも change.edit.unsupported だった）。measurement は省くか元と同じ値を書く。通常寸法 7 種は対応する DXF・DWG に、弧長寸法は R2004 以降の対応形式に追加できる。DWG の弧長寸法には ARC_DIMENSION クラスが必要。マイナーバージョン 19 から */
export interface DimensionGeometry {
  /** 形の種類 */
  shape: "dimension";
  /** 寸法の種類 */
  kind: DimensionKind;
  /** 1 本目の補助線の点か、測る角度の 1 本目の線の点か、円弧の始めの点 [X, Y]。linear・aligned・angular・arc_length が持つ */
  first?: number[];
  /** 2 本目の補助線の点か、測る角度の 2 本目の線の点か、円弧の終わりの点 [X, Y]。linear・aligned・angular・arc_length が持つ */
  second?: number[];
  /** 寸法線が通る点 [X, Y]。linear・aligned が持つ */
  line?: number[];
  /** 測る向き（度）。linear が持つ */
  rotation?: number;
  /** 補助線の傾き（度）。傾けなければ 0。linear・aligned が持つ */
  oblique?: number;
  /** 角度の頂点 [X, Y]。angular が持つ */
  vertex?: number[];
  /** 1 本目の線の始点と終点 [[X, Y], [X, Y]]。angular_lines が持つ */
  first_line?: number[][];
  /** 2 本目の線の始点と終点 [[X, Y], [X, Y]]。angular_lines が持つ */
  second_line?: number[][];
  /** 寸法の弧が通る点 [X, Y]。angular・angular_lines・arc_length が持つ */
  arc?: number[];
  /** 中心 [X, Y]。arc_length・radius が持つ */
  center?: number[];
  /** 円の上の点 [X, Y]。radius・diameter が持つ */
  chord?: number[];
  /** chord と向かい合う円の上の点 [X, Y]。diameter が持つ */
  opposite?: number[];
  /** 引出線の長さ。radius・diameter が持つ */
  leader?: number;
  /** 原点 [X, Y]。ordinate が持つ */
  origin?: number[];
  /** 測る点 [X, Y]。ordinate が持つ */
  feature?: number[];
  /** 引出線の終点 [X, Y]。ordinate が持つ */
  leader_end?: number[];
  /** 測る座標の軸。ordinate が持つ */
  axis?: DimensionAxis;
  /** 寸法値の文字の書き方 */
  label: DimensionLabel;
  /** 利用者が書いた寸法値の文字の元の内容。label が override のときだけ持つ。測定値に置き換える符号（DXF の <>）と書式の符号もそのまま持つ */
  content?: string;
  /** 元の形式が保存した測定値。単位と倍率は measurement_key のフィールドに従う */
  measurement?: number;
  /** measurement の形式とフィールドを指すキー（DXF の DIMENSION の 42 なら dxf.DIMENSION.42）。measurement と一緒に持つ */
  measurement_key?: string;
  /** 寸法値の文字の中央の点 [X, Y]。元の形式が持たなければ書かない */
  text_position?: number[];
  /** 寸法値の文字の回転（度）。寸法線に沿わせるなら書かない */
  text_rotation?: number;
  /** 寸法スタイルの元の名前 */
  style: string;
  /** 寸法スタイルの ID。tables が返したもの。名前で引いた寸法スタイルがなければ書かない。置き換えるときは、名前と同じ寸法スタイルを指す ID だけを受ける。マイナーバージョン 23 から */
  style_id?: string;
}

/** 引出線（DXF・DWG の LEADER、決定 0177）。注記（MTEXT など）は別の要素で、annotation がその ID を指す。置き換えるときは寸法スタイルと注記を変えず、経路・曲線か・矢印を書き直す。足すときの注記は、同じ空間か用紙の MTEXT だけを指せる（マイナーバージョン 36 から。それまでは注記を持てなかった）。DWG は置き換えと追加を書き戻すが、矢印のフラグを必ず持つので、arrow を書かない引出線は書けない（マイナーバージョン 36 から。それまでは R2004 までの置き換えだけ）。マイナーバージョン 31 から */
export interface LeaderGeometry {
  /** 形の種類 */
  shape: "leader";
  /** 経路の頂点 [[X, Y], ...]。矢印の側から並べる。2 つ以上 */
  path: number[][];
  /** 頂点を通る曲線で結ぶか。偽なら折れ線 */
  spline: boolean;
  /** 始点に矢印を付けるか。書かなければ寸法スタイルに従う */
  arrow?: boolean;
  /** 注記の要素の ID。同じ空間か用紙の要素で、entities が返したもの。注記がなければ書かない。置き換えるときは元と同じ ID だけを受ける。足すときは、同じ空間か用紙の書式つきの文字（MTEXT）を指す */
  annotation?: string;
  /** 寸法スタイルの元の名前。足すときは図面にある寸法スタイルの名前を指す。置き換えるときは元と同じ名前だけを受ける */
  style: string;
  /** 寸法スタイルの ID。tables が返したもの。entities は、名前で引いた寸法スタイルの ID を返す。足す・置き換えるときは、名前と同じ寸法スタイルを指す ID だけを受ける */
  style_id?: string;
}

/** 引出線つきの注記（DXF・DWG の MULTILEADER、決定 0185）。注記は形の中にあり、content と text・symbol で種類と中身を示す。置き換えるときは枝の線の頂点・集まる点・折れ曲がりだけを変えられ、ほかのフィールドは元の値のままにする。DXF だけが置き換えを書き戻し、枝と線の数と、集まる点と折れ曲がりの有無は元と同じでなければならない。足すことと DWG の書き戻しは、まだしない。マイナーバージョン 36 から */
export interface CalloutGeometry {
  /** 形の種類 */
  shape: "callout";
  /** 枝。入力の順 */
  branches: CalloutBranch[];
  /** 線の引き方 */
  path: CalloutPath;
  /** 線を注記に、水平の線（ランディング）でつなぐか */
  landing: boolean;
  /** 端部記号の大きさ */
  arrow_size: number;
  /** 大きさに掛ける倍率 */
  scale: number;
  /** 注記の種類 */
  content: CalloutContent;
  /** 注記の書式つきの文字の元の内容。content が text のときだけ持つ */
  text?: string;
  /** 注記の記号のブロックの名前。content が symbol のときだけ持つ */
  symbol?: string;
}

/** 引出線つきの注記の枝。何本かの線が 1 点に集まり、折れ曲がりで注記につながる */
export interface CalloutBranch {
  /** 線ごとの頂点 [[[X, Y], ...], ...]。矢印の側から並べ、集まる点は含めない。線ごとに 1 つ以上 */
  lines: number[][][];
  /** 線が集まる点 [X, Y]。元の形式が持たなければ書かない */
  end?: number[];
  /** 集まる点から注記への折れ曲がり。なければ書かない */
  dogleg?: CalloutDogleg;
}

/** 枝の折れ曲がり */
export interface CalloutDogleg {
  /** 向き [X, Y]。長さは意味を持たない */
  direction: number[];
  /** 長さ */
  length: number;
}

/** 引出線つきの注記の線の引き方。straight は折れ線、spline は頂点を通る曲線、hidden は線を描かない */
export type CalloutPath =
  | "straight"
  | "spline"
  | "hidden"
  | (string & {});

/** 引出線つきの注記の中身の種類。none は注記を持たず、text は書式つきの文字、symbol は記号（バルーンなどの囲み） */
export type CalloutContent =
  | "none"
  | "text"
  | "symbol"
  | (string & {});

/** 表（DXF・DWG の ACAD_TABLE、決定 0113）。挿入点・行の向き・行の高さ・列の幅と、行ごとのセルの並びを持つ。表のスタイル・セルの書式・型のある値・表示の部品（ブロック）は形の値に含めない。置き換え（DXF の ACAD_TABLE）では、行と列の数・セルの結合・文字でないセル（記号）を変えず、挿入点・行の向き・行の高さ・列の幅・文字と空のセルの内容と回転を書き直し、表示の部品を作り直す。R2004 以降の DXF で Standard スタイルを使って追加できる。R2004 DWG では ACAD_TABLE クラスと読み取れる Standard 表スタイルのある図面に、未結合・無回転の文字と空のセルの表を追加できる。既存の対応する DWG 表ではセル文字・行高さ・列幅・向きの変更と平行移動も扱う。マイナーバージョン 74 から */
export interface TableGeometry {
  /** 形の種類 */
  shape: "table";
  /** 挿入点 [X, Y] */
  position: number[];
  /** 行の向き [X, Y]。0 でない */
  direction: number[];
  /** 上の行からの行の高さ。どれも 0 より大きい。1 つ以上 */
  row_heights: number[];
  /** 左の列からの列の幅。どれも 0 より大きい。1 つ以上 */
  column_widths: number[];
  /** 上の行から、行ごとに左の列から並べたセル。数は行の数と列の数の積 */
  cells: TableCell[];
}

/** 表の 1 つのセル */
export interface TableCell {
  /** 中身の種類 */
  content: TableCellContent;
  /** 書式の符号を含む元の文字列。空でない。content が text のときだけ持つ */
  text?: string;
  /** 記号のブロックの名前。content が symbol のときだけ持つ */
  symbol?: string;
  /** 記号の定義の名前空間。dxf.block 以外の名前空間のときだけ返す。entities の読み取り専用。マイナーバージョン 125 から */
  symbol_namespace?: string;
  /** 結合して広げる列と行の数 [列, 行]。結合しなければ [1, 1]（省けば [1, 1]） */
  span?: number[];
  /** ほかのセルに結合されて覆われるか。偽のときは省ける */
  covered?: boolean;
  /** 文字か記号の回転。0 のときは省ける */
  rotation?: number;
}

/** 表のセルの中身の種類。empty は空、text は書式つきの文字、symbol は記号（ブロック） */
export type TableCellContent =
  | "empty"
  | "text"
  | "symbol"
  | (string & {});

/** 点（決定 0160・0183）。marker がなければ文書の点の表し方（DXF・DWG の $PDMODE・$PDSIZE）に従う点で、DXF・DWG の POINT と JWW の記号でない点が当たる。marker があれば既定義のマーカーの点で、SFC の点マーカーと JWW の記号の点が当たる。置き換えるときは、描き方（marker があるか）を元のまま保つ。DXF・DWG は marker と construction を持つ点を書かず、JWW の記号でない点は角度 0 だけを、SXF は SFC の点マーカーだけを書く。マイナーバージョン 35 から */
export interface PointGeometry {
  /** 形の種類 */
  shape: "point";
  /** 位置 [X, Y] */
  position: number[];
  /** 回転（度） */
  rotation: number;
  /** 既定義のマーカー。書かなければ文書の点の表し方に従う */
  marker?: PointMarker;
  /** 作図の補助の点（JWW の仮点）か。書かなければ偽 */
  construction?: boolean;
}

/** 既定義のマーカーの表のキーと尺度。マーカーの形は、表示する側がキーから引く */
export interface PointMarker {
  /** マーカーの表の名前空間。sxf.marker（SFC の点マーカー）か jww.point（JWW の記号の点） */
  namespace: string;
  /** 名前空間の中の元のコード */
  code: string;
  /** 尺度 */
  scale: number;
}

/** 寸法の種類。linear は 2 点を測る向きに、aligned は 2 点を結ぶ向きに測った長さ。angular は頂点から 2 点へ向かう線の、angular_lines は 2 本の線のなす角度。arc_length は円弧の長さ。radius は半径、diameter は直径。ordinate は原点からの X か Y の座標 */
export type DimensionKind =
  | "linear"
  | "aligned"
  | "angular"
  | "angular_lines"
  | "arc_length"
  | "radius"
  | "diameter"
  | "ordinate"
  | (string & {});

/** 座標の軸 */
export type DimensionAxis =
  | "x"
  | "y"
  | (string & {});

/** 寸法値の文字の書き方。measurement は測定値を書き、override は利用者が書いた文字（content）を書き、hidden は書かない */
export type DimensionLabel =
  | "measurement"
  | "override"
  | "hidden"
  | (string & {});

/** 記号（DXF・DWG のブロックの INSERT、JWW のブロック、SXF の作図部品など）。定義の点を、尺度・回転・移動の順に写す。切り抜きは形の値に含めない。entities は任意の定義の名前空間も返す（マイナーバージョン 125 から）。置き換えるときは切り抜きを元のままにし、属性は値だけを変えられる。属性を持つ記号の置く点・尺度・回転は変えない（属性ごと動かすなら transform を使う）。足すときは切り抜きを持たない。マイナーバージョン 14 から */
export interface SymbolGeometry {
  /** 形の種類 */
  shape: "symbol";
  /** 記号の定義（ブロック）の元の名前。足すときは図面にある定義の名前を指す */
  name: string;
  /** 記号の定義の名前空間。dxf.block・jww.block・sxf.sfig 以外の名前空間のときだけ返す。entities の読み取り専用。マイナーバージョン 125 から */
  namespace?: string;
  /** 定義の基点を置く点 [X, Y] */
  position: number[];
  /** X と Y の尺度 [X, Y]。0 でない。負なら反転する */
  scale: number[];
  /** 回転（度） */
  rotation: number;
  /** 格子に並べて置く列と行。書かなければ 1 つだけ置く */
  grid?: SymbolGrid;
  /** 属性のタグと値。entities は記号の属性を入力の順に返す。足すときは、定義の属性の定義（値が決まったものを除く）から属性を作り、ここに書いたタグの値で既定の値を替える。タグは大文字と小文字を区別せず、重複を受けない。必要な属性を作れなければ失敗する。置き換えるときは、元と同じ数・順・タグを受け、値を変えた属性の ATTRIB の値を書き直す（表題欄の項目の書き換えなど）。書式つきの値（複数行の属性）を持つ属性の値は変えられない。マイナーバージョン 16 から。置き換えで値を変えるのはマイナーバージョン 21 から */
  attributes?: SymbolAttribute[];
}

/** 記号の属性のタグと値 */
export interface SymbolAttribute {
  /** 元のタグ */
  tag: string;
  /** 値。1 行 */
  value: string;
}

/** 記号を格子に並べる列と行。間隔は、記号を回転する前の向きに測る。置き換えるときは、列と行の数を変えない */
export interface SymbolGrid {
  /** 列の数。1 以上 */
  columns: number;
  /** 行の数。1 以上。列と行がどちらも 1 の格子は持たない */
  rows: number;
  /** 列の間隔 */
  column_spacing: number;
  /** 行の間隔 */
  row_spacing: number;
}

/** 基点に合わせる枠の位置。entities は返し、足すときに書かなければ左上、置き換えるときに書かなければ元のまま */
export type Attachment =
  | "top_left"
  | "top_center"
  | "top_right"
  | "middle_left"
  | "middle_center"
  | "middle_right"
  | "bottom_left"
  | "bottom_center"
  | "bottom_right"
  | (string & {});

/** 要素の形の種類（決定 0022）。point（点、決定 0160）はマイナーバージョン 32 から。それまで点は symbol だった */
export type EntityKind =
  | "line"
  | "circle"
  | "curve"
  | "polyline"
  | "text"
  | "formatted_text"
  | "dimension"
  | "leader"
  | "callout"
  | "table"
  | "underlay"
  | "symbol"
  | "hatch"
  | "point"
  | (string & {});

/** 開いた文書に、変更の一覧を当てて書き戻す（決定 0139・0156）。要素は、entities が返す ID とハッシュで指す。どれか 1 つでも当てられなければ、何も変えない。当てたら、文書を書き戻したものに替え、書き戻したファイルを blobs で返す。マイナーバージョン 7 から */
export interface ApplyRequest extends RequestCommon {
  /** op の名前 */
  op: "apply";
  /** 文書の名前。open で作ったもの */
  doc: string;
  /** 読んだときの文書のハッシュ（drawing の hash）。書けば、今の文書と同じときだけ当てる */
  hash?: string;
  /** 変更。並べた順に当てる */
  edits: Edit[];
  /** 書き戻すときの保存の仕方。省略時は full。マイナーバージョン 127 から */
  save?: ApplySave;
}

/** 図面の文書エンジンに編集を確定し、ファイルと文書ハッシュの生成を遅らせる。対象は DXF・DWG・JWW・SXF の文書エンジンが直接扱える編集。save_deferred でファイルを受け取れる。 */
export interface ApplyDeferredRequest extends RequestCommon {
  /** op の名前 */
  op: "apply_deferred";
  /** 文書の名前。open で作ったもの */
  doc: string;
  /** 読んだときの文書のハッシュ（drawing の hash）。書けば、今の文書と同じときだけ当てる */
  hash?: string;
  /** 変更。並べた順に当てる */
  edits: Edit[];
}

/** 確定した編集の結果。文書ハッシュとファイルは保存を求めたときに返す。 */
export interface ApplyDeferredResult {
  /** 変更ごとの結果。要求の edits と同じ順 */
  applied: Applied[];
  /** true ならレコード位置から作る ID がずれる可能性があり、次に使う前に entities で確認する */
  check_ids: boolean;
}

/** 遅延を指定して編集した文書を、全体を保存する方式で書き出す。 */
export interface SaveDeferredRequest extends RequestCommon {
  /** op の名前 */
  op: "save_deferred";
  /** 文書の名前。open で作ったもの */
  doc: string;
}

/** 保存した現在の文書。 */
export interface SaveDeferredResult {
  /** 書き戻した文書のハッシュ。次の apply の前提条件に使う */
  hash: string;
  /** 保存したファイルの blob 番号 */
  blob: number;
}

/** apply の書き戻しの保存の仕方。full は全体を書く保存で、今までと同じバイト列を返す。compact は、DWG（R2007 を除く）を文書エンジンで当てるときだけ、後ろに足す保存で書く。変更・追加したオブジェクトを後ろに足し、変えないページは圧縮し直さないので、大きな図面で短い。blob と文書のハッシュは full と違うことがあり、読み直した図面モデル・ID・要素のハッシュ・診断は、出所と診断の場所のバイト範囲を除いて full と同じ。そのバイト範囲は、続く読み取りも含めて、返した blob のもの。ほかの形式と、文書エンジンで当てない DWG は full と同じ */
export type ApplySave =
  | "full"
  | "compact"
  | (string & {});

/** 当てた変更の結果。書き戻したファイルは blobs の file で返す */
export interface ApplyResult {
  /** 変更ごとの結果。要求の edits と同じ順 */
  applied: Applied[];
  /** 書き戻した文書のハッシュ。次の apply の前提条件に使う */
  hash: string;
  /** true なら、変えていない要素の ID がずれた。キーを持たない形式（JWW）か、ハンドルを持たない DXF（R12 など）で、前の図形か表のレコードを除くか足したとき。ID を使う前に entities で読み直す。ずれないときは持たない。マイナーバージョン 30 から */
  ids_shifted?: boolean;
}

/** 入力なしで空の文書を作り、開く。dxf は R2004 の DXF で、既定のレイヤとスタイル、空のモデル空間と Layout1 を持つ。ifc は IFC のひな形で、プロジェクト・長さとラジアンの単位・3 次元の Model の文脈と Body の下位の文脈を持つ（#395）。書いたファイルは blobs で返す。マイナーバージョン 83 から。ifc はマイナーバージョン 109 から */
export interface CreateRequest extends RequestCommon {
  /** op の名前 */
  op: "create";
  /** 作る形式の名前。dxf か ifc */
  format: string;
  /** 作る文書の名前。既存の文書と重ねない */
  to: string;
  /** 実寸の空間の長さの単位。省略すると millimeter。unknown は単位なしで、ifc では書けない */
  unit?: Unit;
  /** IFC を書く設定。format が ifc のときに必須で、ほかの形式では書けない。マイナーバージョン 109 から */
  ifc?: IfcOutput;
}

/** 作った空の文書。書いたファイルは blobs の file で返す */
export interface CreateResult {
  /** 作った文書の名前 */
  doc: string;
  /** 書いた形式の名前 */
  format: string;
  /** 書いたファイルのハッシュ。apply の前提条件に使う */
  hash: string;
  /** 書いた要素の数。空なので 0 */
  elements: number;
}

/** 開いた文書から別の形式のファイルを作り、新しい文書として開く。図面からは DXF（対応する R2004 DWG の弧長寸法は共有オブジェクト表から、それ以外は図面モデルから。決定 0139・0206・0281）・SXF（P21）・JWW または SIMA（.sim）、土木モデル（J-LandXML・IFC4.3・SIMA）からは SIMA（.sim）、地理の領域モデルの文書（CityGML・基盤地図情報・拡張 DM・GeoJSON・SIMA・GeoTIFF）からは GeoJSON または SIMA（.sim）を書く。建物モデルの文書（IFC・ST-Bridge）からは、ifc で指定したバージョンの新しい IFC を書く（#395）。書き出しフック（with_lower・with_building_lower）を登録した形式プラグインも指定できる（#946）。書けないデータは種類ごとの件数を診断で返す。書いたファイルは blobs で返す。マイナーバージョン 41 から。geojson はマイナーバージョン 71 から。sima はマイナーバージョン 72 から。sxf・jww はマイナーバージョン 85 から。ifc はマイナーバージョン 109 から */
export interface ConvertRequest extends RequestCommon {
  /** op の名前 */
  op: "convert";
  /** 書く元の文書の名前。open で作ったもの */
  doc: string;
  /** 書く形式の名前（capabilities の formats の id）。landxml（1.8）・xyz・las・dxf・sxf（P21）・jww・geojson・sima・ifc・stbridge（2.0.2）、または書き出しフックを登録したプラグインの形式。sxf・jww はマイナーバージョン 85 から */
  format: string;
  /** 作る文書の名前 */
  to: string;
  /** J-LandXML Ver.1.8 を新しく作るときの必須情報。1.131 から */
  landxml?: LandxmlOutput;
  /** 点群を XYZ に書く設定。format が xyz のときに使う。1.128 から */
  xyz?: XyzOutput;
  /** 点群を非圧縮の LAS 1.4 に書く設定。format が las のときに使う。1.128 から */
  las?: LasOutput;
  /** IFC を書く設定。format が ifc のときに必須で、ほかの形式では書けない。マイナーバージョン 109 から */
  ifc?: IfcOutput;
}

/** 書いた文書。書いたファイルは blobs の file で返す */
export interface ConvertResult {
  /** 作った文書の名前 */
  doc: string;
  /** 書いた形式の名前 */
  format: string;
  /** 書いたファイルのハッシュ。apply の前提条件に使う */
  hash: string;
  /** 書いた要素の数。記号から離した属性の文字を含む */
  elements: number;
}

/** 開いた文書を変換したときの忠実度と欠落を、convert と同じ書き手で見積もる。文書もファイルの blob も登録しない。図面から DXF・SXF（P21）・JWW、建物モデルの文書から IFC、および書き出しフック（with_lower・with_building_lower）を登録したプラグイン形式への変換に対応する。マイナーバージョン 66 から（SXF・JWW は 85 から、IFC は 109 から） */
export interface ConvertEstimateRequest extends RequestCommon {
  /** op の名前 */
  op: "convert_estimate";
  /** 書く元の文書の名前 */
  doc: string;
  /** 書く形式の名前（capabilities の formats の id）。landxml（1.8）・xyz・las・dxf・sxf（P21）・jww・ifc・stbridge（2.0.2）、または書き出しフックを登録したプラグインの形式 */
  format: string;
  /** 予定する文書の名前。convert と同じ条件で検査するが、名前を確保しない */
  to: string;
  /** J-LandXML Ver.1.8 を新しく作るときの必須情報。1.131 から */
  landxml?: LandxmlOutput;
  /** 点群を XYZ に書く設定。format が xyz のときに使う。1.128 から */
  xyz?: XyzOutput;
  /** 点群を非圧縮の LAS 1.4 に書く設定。format が las のときに使う。1.128 から */
  las?: LasOutput;
  /** IFC を書く設定。format が ifc のときに必須で、ほかの形式では書けない。マイナーバージョン 109 から */
  ifc?: IfcOutput;
  /** 書き手と読み取り段階のそれぞれで返す明細の最大件数。省略時は 100。総数と全件集計はこの上限によらない */
  limit?: number;
}

/** プロジェクト名、事業段階、ファイルを作成する日と時刻。時計や入力ファイルの情報から補わない */
export interface LandxmlOutput {
  /** プロジェクト名 */
  project: string;
  /** 事業段階（詳細設計など） */
  project_phase: string;
  /** 作成日（YYYY-MM-DD） */
  date: string;
  /** 作成時刻（HH:MM:SS または HH:MM:SSZ） */
  time: string;
}

/** XYZ の書式。座標の並びは東・北・高さ */
export interface XyzOutput {
  /** 区切り文字。既定は comma */
  delimiter?: XyzDelimiter;
  /** 省略時は強度と色を両方持てば xyzirgb、ほかは xyz。指定した列が入力になければ失敗 */
  columns?: XyzColumns;
  /** 座標の小数点以下の桁数。省略時は元の値に戻る桁数 */
  precision?: number;
  /** 列名の行を先頭に書く。既定は false */
  header?: boolean;
}

/** 座標・強度・色の列の並び */
export type XyzColumns =
  | "xyz"
  | "xyzi"
  | "xyzrgb"
  | "xyzirgb"
  | (string & {});

/** XYZ の区切り文字 */
export type XyzDelimiter =
  | "comma"
  | "space"
  | "tab"
  | "semicolon"
  | (string & {});

/** LAS 1.4 の座標は (整数 × scale) + offset とする */
export interface LasOutput {
  /** 東・北・高さの正の倍率。既定は各 0.001 */
  scale?: number[];
  /** 東・北・高さの原点。省略時は最初の点 */
  offset?: number[];
}

/** 新しい IFC を書く設定（#395）。コアは時計を読まないので、時刻は呼び出し元が渡す */
export interface IfcOutput {
  /** 書くバージョン */
  version: IfcVersion;
  /** ヘッダー（FILE_DESCRIPTION と FILE_NAME）の値。書かなければ空の値で書く */
  header?: IfcHeader;
  /** 所有履歴（IfcOwnerHistory）の値。ifc2x3 では必須。ifc4 からは書いたときだけ書く */
  owner?: IfcOwner;
  /** GlobalId を導く名前空間。書かなければ、convert は元の IfcProject の GlobalId（なければ元の文書のハッシュ）、create は作る文書の名前を使う。元の文書のハッシュでない名前空間なら、元を一部直して書き直しても、直していない要素の GlobalId は変わらない */
  namespace?: string;
}

/** IFC のバージョン。ifc2x3 は IFC2X3 TC1、ifc4 は IFC4 ADD2 TC1、ifc4x3 は IFC4X3 ADD2 */
export type IfcVersion =
  | "ifc2x3"
  | "ifc4"
  | "ifc4x3"
  | (string & {});

/** IFC のヘッダーの値。書かない値は空で書く */
export interface IfcHeader {
  /** FILE_DESCRIPTION に ViewDefinition [<値>] として書く MVD の名前。書かなければ書かない */
  view_definition?: string;
  /** FILE_NAME の name */
  name?: string;
  /** FILE_NAME の time_stamp。呼び出し元が書いた時刻 */
  time_stamp?: string;
  /** FILE_NAME の author */
  author?: string[];
  /** FILE_NAME の organization */
  organization?: string[];
  /** FILE_NAME の preprocessor_version */
  preprocessor_version?: string;
  /** FILE_NAME の originating_system */
  originating_system?: string;
  /** FILE_NAME の authorization */
  authorization?: string;
}

/** 所有履歴の値 */
export interface IfcOwner {
  /** 所有する人の IfcPerson の FamilyName */
  person: string;
  /** 所有する組織の IfcOrganization の Name */
  organization: string;
  /** 作ったソフトの開発元の IfcOrganization の Name */
  developer: string;
  /** 作ったソフトの名前（IfcApplication の ApplicationFullName） */
  application: string;
  /** 作ったソフトのバージョン（IfcApplication の Version） */
  version: string;
  /** 作ったソフトの識別子（IfcApplication の ApplicationIdentifier） */
  identifier: string;
  /** 作った日時。1970-01-01T00:00:00Z からの秒（IfcTimeStamp） */
  created: number;
}

/** 予定する変換の結果。元の文書・ID を保ち、ファイルの blob を返さない */
export interface ConvertEstimateResult {
  /** 予定する出力と忠実度の全件集計・上限付き明細 */
  estimate: ConversionEstimate;
}

/** 実変換と同じ処理で準備した出力。doc と hash は未登録の予定値。元の入力・設定・予算が同じなら convert の値と一致する */
export interface ConversionEstimate {
  /** 予定する文書の名前 */
  doc: string;
  /** 予定する形式の名前 */
  format: string;
  /** 予定する出力バイト列のハッシュ。未登録なので apply の前提条件には使えない */
  hash: string;
  /** 予定する出力の要素数。記号から離す属性の文字を含む */
  elements: number;
  /** 処理対象の出現数。同じ出所を持つ別の入力は別々に数え、診断の数では増やさない */
  total: number;
  /** 種類と忠実度ごとの全件集計 */
  counts: ConversionCount[];
  /** 処理順の明細。limit 件まで返す */
  details: ConversionDetail[];
  /** 明細の上限で返さなかった対象がある */
  truncated: boolean;
  /** 入力の表の読み取りと lift 中の、集約前の診断発生記録。書き手の項目の集計には含めない。マイナーバージョン 67 から */
  input_diagnostics?: ConversionInputDiagnostics;
}

/** 読み取り段階の診断発生数。失った要素数ではなく、同じ要素の複数の診断もそれぞれ数える。忠実度を持たない診断も含む。open 時や書き手の診断は含まない */
export interface ConversionInputDiagnostics {
  /** 診断の発生件数の合計。max_places と limit によらない */
  total: number;
  /** 診断の code とカタログの group_by の値による全件集計。場所は持たず、値は最も早い入力位置の報告から取る */
  counts: Diagnostic[];
  /** 集約前の報告を入力位置順に limit 件まで返す。同じ位置は報告順。診断の場所は max_places で制限しない */
  details: ConversionInputDiagnostic[];
  /** 明細の上限で返さなかった報告がある */
  truncated: boolean;
}

/** 集約前の診断と、その場所と同じ順序の出所。種類や失った値は診断の code と params からたどる */
export interface ConversionInputDiagnostic {
  /** 集約前の診断。元の値と場所を保つ */
  diagnostic: Diagnostic;
  /** diagnostic.at と同じ順序のレコード・バイト範囲・ハンドル・インスタンス番号。ID は diagnostic.at にある */
  sources: Source[];
}

/** 処理対象の種類と忠実度ごとの集計 */
export interface ConversionCount {
  /** 処理対象の種類のキー */
  kind: string;
  /** その対象を移した結果の忠実度 */
  fidelity: ConversionFidelity;
  /** 入力の出現数。1 つの入力が複数の出力になっても 1 件 */
  count: number;
  /** この対象から書いた図形の数。表や参照だけを移した場合は 0 */
  output_elements: number;
}

/** 処理対象の出現 1 つ。複数の欠落の診断が出ても 1 件として数える */
export interface ConversionDetail {
  /** 処理対象の種類のキー */
  kind: string;
  /** その対象を移した結果の忠実度 */
  fidelity: ConversionFidelity;
  /** 値や参照を変えた理由のキー。text_height_meaning は文字高の意味、relocated_shape は形の値、style_default はスタイルの既定値、detached_attribute は属性の文字への分離、baked_view はビューの焼き込み、reference_dropped は参照の欠落 */
  reasons: string[];
  /** 元の要素の ID。持つ対象だけで返す */
  id?: string;
  /** 元の対象のレコード・バイト範囲・キー */
  source: Source;
  /** この対象から書いた図形の数。表や参照だけを移した場合は 0 */
  output_elements: number;
}

/** 忠実度。`native` は元の値・参照を保持、`equivalent` は別の表現で同じ意味、`approximated` は近似、`drawn` は見た目だけ、`dropped` は欠落 */
export type ConversionFidelity =
  | "native"
  | "equivalent"
  | "approximated"
  | "drawn"
  | "dropped"
  | (string & {});

/** 当てた変更 1 つの結果 */
export interface Applied {
  /** 変えた要素（レイヤの変更では、そのレイヤ）の、書き戻した後の ID。除いたときと、ID を決められないときは持たない */
  id?: string;
  /** 変えた要素（レイヤ）の、書き戻した後のハッシュ。id があるときに持つ */
  hash?: string;
}

/** 要素 1 つへの変更。kind の値で形が決まる */
export type Edit =
  | RestyleEdit
  | TransformEdit
  | CopyEdit
  | RemoveEdit
  | ReplaceEdit
  | AddEdit
  | LayerEdit
  | AddLayerEdit
  | AddSymbolEdit
  | RemoveLayerEdit
  | TextStyleEdit
  | AddTextStyleEdit
  | RemoveTextStyleEdit
  | LineTypeEdit
  | AddLineTypeEdit
  | RemoveLineTypeEdit
  | DimensionStyleEdit
  | AddDimensionStyleEdit
  | RemoveDimensionStyleEdit
  | PointStyleEdit;

/** 要素のレイヤ・色・線種・線種の倍率・線幅のうち、書いたものだけを変える。形は変えない。RGB の色は、DXF と DWG の R2004 から、線幅は R2000 から書ける（DWG の今ある図形のレイヤ・線種・線幅・RGB の色は、決定 0293 から変えられる） */
export interface RestyleEdit {
  /** 変更の種類 */
  kind: "restyle";
  /** 変える要素の ID。entities が返したもの */
  id: string;
  /** 読んだときの要素のハッシュ。entities が返したもの */
  hash: string;
  /** レイヤの元の名前。図面にあるレイヤで、名前が 1 つに決まるもの。layer_id と一緒には書かない */
  layer?: string;
  /** レイヤの ID。tables が返したもの。同じ名前の項目が複数あるときは書き戻せない。マイナーバージョン 8 から */
  layer_id?: string;
  /** 色 */
  color?: ColorChange;
  /** 線種 */
  line_type?: LineTypeChange;
  /** 要素の線種の倍率 */
  line_type_scale?: number;
  /** 線幅 */
  line_weight?: LineWeightChange;
}

/** 要素を、アフィン変換で動かす。AutoCAD の系統では、図形とともに動く XDATA と記号の属性も同じ変換で直す。変換した形を元の種類で表せなければ当てない */
export interface TransformEdit {
  /** 変更の種類 */
  kind: "transform";
  /** 動かす要素の ID。entities が返したもの */
  id: string;
  /** 読んだときの要素のハッシュ。entities が返したもの */
  hash: string;
  /** [a, b, c, d, e, f]。要素の空間か用紙の点 (x, y) を (a x + b y + c, d x + e y + f) に写す */
  matrix: number[];
}

/** 要素を複写し、写しをアフィン変換で動かす。元の要素は変えない。写しは、元のレイヤ・色・線種・線種の倍率・線幅・透過性と形式固有の値（AutoCAD の系統の XDATA、JWW のフラグ・文字種・字間、SXF の文字幅・字間など）を保ち、図形とともに動く XDATA と記号の属性も同じ変換で直す。DXF の寸法・表は新しい匿名ブロックを作る。place で配置先の空間・用紙を、from_doc で複写元の文書を指定でき（マイナーバージョン 110 から）、単位・画層・線種・文字スタイル・寸法スタイル・記号定義・APPID の対応と名前の衝突を確かめる。保てない値・参照・対応を持つ要素は change.copy.unsupported で全体を拒む。applied は写しの ID とハッシュを返す。マイナーバージョン 100 から */
export interface CopyEdit {
  /** 変更の種類 */
  kind: "copy";
  /** 複写する要素の ID。entities が返したもの */
  id: string;
  /** 読んだときの要素のハッシュ。entities が返したもの */
  hash: string;
  /** [a, b, c, d, e, f]。写しの点 (x, y) を (a x + b y + c, d x + e y + f) に写す。元の位置に写すなら [1, 0, 0, 0, 1, 0] */
  matrix: number[];
  /** 配置先の空間か用紙の ID。省けば元の要素と同じ場所 ID。マイナーバージョン 110 から */
  place?: string;
  /** 複写元の文書の名前。open で作ったもの。省けば doc と同じ文書。マイナーバージョン 110 から */
  from_doc?: string;
}

/** 要素を除く */
export interface RemoveEdit {
  /** 変更の種類 */
  kind: "remove";
  /** 除く要素の ID。entities が返したもの */
  id: string;
  /** 読んだときの要素のハッシュ。entities が返したもの */
  hash: string;
}

/** 要素の形を、渡す値で置き換える。形の種類は変えない。レイヤと線のスタイルは変えない。DXF・DWG の文字と書式つきの文字は、定義のある文字スタイルへ指し替えられる。マイナーバージョン 10 から */
export interface ReplaceEdit {
  /** 変更の種類 */
  kind: "replace";
  /** 置き換える要素の ID。entities が返したもの */
  id: string;
  /** 読んだときの要素のハッシュ。entities が返したもの */
  hash: string;
  /** 新しい形。entities の geometry と同じ種類 */
  geometry: Geometry;
}

/** 空間か用紙に要素を足す。書かない色・線種・線幅はレイヤに従う。JWW と SXF の図形は色・線種・線幅を自分で持ち、レイヤかブロックに従う値を持たないので、JWW は色と線種を書き（点は色だけ）、SXF は色・線種・線幅を書く（点マーカーは色だけ）。書かないか、レイヤかブロックに従う値なら change.style.unsupported で断る。JWW の書かないかレイヤに従う線幅は、ペンの印刷の線幅に従う。足せる形は、形の値のどの種類も。マイナーバージョン 10 から */
export interface AddEdit {
  /** 変更の種類 */
  kind: "add";
  /** 足す先の空間か用紙の ID（space/0・sheet/h22 など）。entities の ID の先頭の部分。マイナーバージョン 31 から、記号の定義の空間（space/h1F など）も指せる（決定 0177） */
  place: string;
  /** レイヤの元の名前。図面にあるレイヤで、名前が 1 つに決まるもの。layer_id と一緒には書かない。どちらも書かなければレイヤ 0 */
  layer?: string;
  /** レイヤの ID。tables が返したもの */
  layer_id?: string;
  /** 色。SXF と JWW はレイヤに従う色を書けないので、書く。SXF は、sxf の番号か、利用者定義色と同じ RGB を受ける。JWW は、jww の番号（0〜9 と、バージョン 420 からの拡張色 100〜356）か、ペン 1〜9 と、バージョン 420 からの 100〜356 のどれかと同じ RGB を受ける。書かないか、受けられない色なら断る。マイナーバージョン 29 から */
  color?: ColorChange;
  /** 線種。マイナーバージョン 29 から */
  line_type?: LineTypeChange;
  /** 線幅。マイナーバージョン 29 から */
  line_weight?: LineWeightChange;
  /** 足す形 */
  geometry: Geometry;
}

/** レイヤの名前・状態・色・線種・線幅のうち、書いたものだけを変える（決定 0162）。DXF は、名前を変えると、図形と今のレイヤ（$CLAYER）も新しい名前で指す。DWG の真の色は R2004 から書ける（今あるレイヤの線種と真の色は、決定 0293 から変えられる）。マイナーバージョン 22 から */
export interface LayerEdit {
  /** 変更の種類 */
  kind: "layer";
  /** 変えるレイヤの ID。tables が返したもの */
  id: string;
  /** 読んだときのレイヤのハッシュ。tables が返したもの */
  hash: string;
  /** 新しい名前。ほかのレイヤと重ならず（大文字と小文字を区別しない）、< > / \ " : ; ? * | = ` を含まないもの。0 と Defpoints の名前は変えられない */
  name?: string;
  /** 表示する。凍結するなら偽 */
  visible?: boolean;
  /** 印刷する */
  printable?: boolean;
  /** 編集できる（ロックしない） */
  editable?: boolean;
  /** 凍結する */
  frozen?: boolean;
  /** 色。aci が要る。inherit は書けない */
  color?: ColorChange;
  /** 線種。name か id で指す。inherit は書けない */
  line_type?: LineTypeChange;
  /** 線幅。mm か default。inherit は書けない */
  line_weight?: LineWeightChange;
}

/** レイヤを除く（決定 0162）。要素・ほかのオブジェクト・今のレイヤ（$CLAYER）が指すレイヤと、0・Defpoints・外部参照に依るレイヤは除けない。同じ apply の要素の変更が指すレイヤも除けない。後ろにハンドルのないレイヤがあれば、その ID が変わるので除けない。除いたレイヤより後ろのレイヤと、その上の要素のハッシュは変わるので、読み直す。マイナーバージョン 24 から */
export interface RemoveLayerEdit {
  /** 変更の種類 */
  kind: "remove_layer";
  /** 除くレイヤの ID。tables が返したもの */
  id: string;
  /** 読んだときのレイヤのハッシュ。tables が返したもの */
  hash: string;
}

/** 文字スタイルの名前・フォント・高さ・幅の倍率・傾き・裏返し・上下反転・縦書きのうち、書いたものだけを変える（決定 0163）。DXF は、名前を変えると、文字と今の文字スタイル（$TEXTSTYLE）も新しい名前で指す。表の書式などの図形でないオブジェクトが名前で指す文字スタイルの名前は変えられない。マイナーバージョン 25 から */
export interface TextStyleEdit {
  /** 変更の種類 */
  kind: "text_style";
  /** 変える文字スタイルの ID。tables が返したもの */
  id: string;
  /** 読んだときの文字スタイルのハッシュ。tables が返したもの */
  hash: string;
  /** 新しい名前。ほかの文字スタイルと重ならず（大文字と小文字を区別しない）、< > / \ " : ; ? * | = ` を含まないもの。Standard の名前は変えられない */
  name?: string;
  /** 主のフォント。形のファイル（shape）か、太字・斜体・文字集合・ピッチを持たない TrueType のファイル（named で、名前が .ttf・.ttc・.otf で終わるもの）。名前を空にすると除く。XDATA の書体の名前で指すフォントは変えられない */
  font?: Font;
  /** 大きいフォント。形のファイル（shape）だけ。名前を空にすると除く */
  big_font?: Font;
  /** 決まった高さ。文書の単位。0 なら決めない。負の数は書けない */
  height?: number;
  /** 幅の倍率。正の数 */
  width?: number;
  /** 傾き（度）。-85 から 85 まで */
  oblique?: number;
  /** 左右を裏返す */
  backward?: boolean;
  /** 上下を反転する */
  upside_down?: boolean;
  /** 縦書き */
  vertical?: boolean;
}

/** 文字スタイルを足す（決定 0163）。書かないフィールドは Standard と同じ。同じ apply の後ろの文字の追加・置き換えから、足した文字スタイルを名前で指せる。マイナーバージョン 25 から */
export interface AddTextStyleEdit {
  /** 変更の種類 */
  kind: "add_text_style";
  /** 名前。text_style の name と同じ決まり */
  name: string;
  /** 主のフォント。形のファイル（shape）か、太字・斜体・文字集合・ピッチを持たない TrueType のファイル（named で、名前が .ttf・.ttc・.otf で終わるもの）。名前を空にすると除く。XDATA の書体の名前で指すフォントは変えられない */
  font?: Font;
  /** 大きいフォント。形のファイル（shape）だけ。名前を空にすると除く */
  big_font?: Font;
  /** 決まった高さ。文書の単位。0 なら決めない。負の数は書けない */
  height?: number;
  /** 幅の倍率。正の数 */
  width?: number;
  /** 傾き（度）。-85 から 85 まで */
  oblique?: number;
  /** 左右を裏返す */
  backward?: boolean;
  /** 上下を反転する */
  upside_down?: boolean;
  /** 縦書き */
  vertical?: boolean;
}

/** 文字スタイルを除く（決定 0163）。要素・表の書式や寸法スタイルなどのほかのオブジェクト・今の文字スタイル（$TEXTSTYLE）が指すものと、Standard・外部参照に依るものは除けない。同じ apply で足す要素が指すものも除けない。後ろにハンドルのない文字スタイルがあれば、その ID が変わるので除けない。マイナーバージョン 25 から */
export interface RemoveTextStyleEdit {
  /** 変更の種類 */
  kind: "remove_text_style";
  /** 除く文字スタイルの ID。tables が返したもの */
  id: string;
  /** 読んだときの文字スタイルのハッシュ。tables が返したもの */
  hash: string;
}

/** 線種の名前・説明・線と間の長さの列のうち、書いたものだけを変える（決定 0164）。DXF は、名前を変えると、要素・レイヤと今の線種（$CELTYPE）も新しい名前で指す。マルチラインスタイルなどの図形でないオブジェクトが名前で指す線種の名前は変えられない。形か文字を添える線種と DWG の線種は、列の要素の数を変えられない。マイナーバージョン 26 から */
export interface LineTypeEdit {
  /** 変更の種類 */
  kind: "line_type";
  /** 変える線種の ID。tables が返したもの */
  id: string;
  /** 読んだときの線種のハッシュ。tables が返したもの */
  hash: string;
  /** 新しい名前。ほかの線種と重ならず（大文字と小文字を区別しない）、< > / \ " : ; ? * | = ` を含まないもの。ByLayer・ByBlock・Continuous と外部参照に依る線種の名前は変えられない */
  name?: string;
  /** 説明 */
  description?: string;
  /** 線と間の長さの列。文書の単位。正は線、負は間、0 は点 */
  pattern?: number[];
}

/** 線種を足す（決定 0164）。書かないフィールドは Continuous と同じ。同じ apply の後ろの要素とレイヤの変更から、足した線種を名前で指せる。マイナーバージョン 26 から */
export interface AddLineTypeEdit {
  /** 変更の種類 */
  kind: "add_line_type";
  /** 名前。line_type の name と同じ決まり */
  name: string;
  /** 説明 */
  description?: string;
  /** 線と間の長さの列。文書の単位。正は線、負は間、0 は点 */
  pattern?: number[];
}

/** 線種を除く（決定 0164）。要素・レイヤ・マルチラインスタイルなどのほかのオブジェクト・今の線種（$CELTYPE）が指すものと、ByLayer・ByBlock・Continuous・外部参照に依るものは除けない。同じ apply で足す・変える要素とレイヤが指すものも除けない。後ろにハンドルのない線種があれば、その ID が変わるので除けない。マイナーバージョン 26 から */
export interface RemoveLineTypeEdit {
  /** 変更の種類 */
  kind: "remove_line_type";
  /** 除く線種の ID。tables が返したもの */
  id: string;
  /** 読んだときの線種のハッシュ。tables が返したもの */
  hash: string;
}

/** 寸法スタイルの名前・端部記号・その大きさ・斜線・倍率のうち、書いたものだけを変える（決定 0165）。DXF は、名前を変えると、寸法・引出線・公差と今の寸法スタイル（$DIMSTYLE）も新しい名前で指す。図形でないオブジェクトが名前で指す寸法スタイルの名前は変えられない。マイナーバージョン 27 から */
export interface DimensionStyleEdit {
  /** 変更の種類 */
  kind: "dimension_style";
  /** 変える寸法スタイルの ID。tables が返したもの */
  id: string;
  /** 読んだときの寸法スタイルのハッシュ。tables が返したもの */
  hash: string;
  /** 新しい名前。ほかの寸法スタイルと重ならず（大文字と小文字を区別しない）、$ と < > / \ " : ; ? * | = ` を含まないもの。Standard・子の寸法スタイル（名前に $ を持つもの）・子を持つ寸法スタイル・外部参照に依る寸法スタイルの名前は変えられない */
  name?: string;
  /** 寸法線の 1 本目と 2 本目の補助線の側の端部記号。2 つのブロックの名前で、空の名前は既定の矢印（塗りつぶした閉じた矢印）。DXF は R2000 から変えられる。DWG の端部記号は変えられない */
  ends?: string[];
  /** 引出線の端部記号。ブロックの名前で、空の名前は既定の矢印。ends と同じ決まり */
  leader?: string;
  /** 端部記号の大きさ（DIMASZ）。文書の単位で、scale を掛ける前の値。負の数は書けない */
  size?: number;
  /** 端部記号の代わりに描く斜線の大きさ（DIMTSZ）。0 なら斜線を描かない。負の数は書けない */
  tick?: number;
  /** 大きさに掛ける倍率（DIMSCALE）。0 はビューの縮尺から決める。負の数は書けない */
  scale?: number;
}

/** 寸法スタイルを足す（決定 0165）。書かないフィールドは Standard と同じ。同じ apply の後ろの要素の追加から、足した寸法スタイルを名前で指せる。マイナーバージョン 27 から */
export interface AddDimensionStyleEdit {
  /** 変更の種類 */
  kind: "add_dimension_style";
  /** 名前。dimension_style の name と同じ決まり */
  name: string;
  /** 寸法線の 1 本目と 2 本目の補助線の側の端部記号。2 つのブロックの名前で、空の名前は既定の矢印（塗りつぶした閉じた矢印）。DXF は R2000 から変えられる。DWG の端部記号は変えられない */
  ends?: string[];
  /** 引出線の端部記号。ブロックの名前で、空の名前は既定の矢印。ends と同じ決まり */
  leader?: string;
  /** 端部記号の大きさ（DIMASZ）。文書の単位で、scale を掛ける前の値。負の数は書けない */
  size?: number;
  /** 端部記号の代わりに描く斜線の大きさ（DIMTSZ）。0 なら斜線を描かない。負の数は書けない */
  tick?: number;
  /** 大きさに掛ける倍率（DIMSCALE）。0 はビューの縮尺から決める。負の数は書けない */
  scale?: number;
}

/** 寸法スタイルを除く（決定 0165）。寸法・引出線・公差などのほかのオブジェクト・今の寸法スタイル（$DIMSTYLE）が指すものと、Standard・子の寸法スタイル・子を持つ寸法スタイル・外部参照に依るものは除けない。後ろにハンドルのない寸法スタイルがあれば、その ID が変わるので除けない。マイナーバージョン 27 から */
export interface RemoveDimensionStyleEdit {
  /** 変更の種類 */
  kind: "remove_dimension_style";
  /** 除く寸法スタイルの ID。tables が返したもの */
  id: string;
  /** 読んだときの寸法スタイルのハッシュ。tables が返したもの */
  hash: string;
}

/** 文書の点の表し方（marker を持たない点の見え方）を変える（決定 0190）。文書全体の設定なので要素を指さない。読んだときの文書は、apply の hash で確かめる。DXF・DWG はヘッダーの $PDMODE・$PDSIZE に書く。DWG は、変数を書く幅が変わる値（$PDMODE の 0 とほかの値の間の変更、$PDSIZE の 0・1 とほかの値の間の変更）を、マイナーバージョン 39 から書ける（決定 0193）。JWW・SXF は文書の点の表し方を持たないので断る。applied は id と hash を持たない。マイナーバージョン 38 から */
export interface PointStyleEdit {
  /** 変更の種類 */
  kind: "point_style";
  /** 基本の形 */
  mark: PointMark;
  /** 円で囲む。書かなければ偽 */
  circle?: boolean;
  /** 四角で囲む。書かなければ偽 */
  square?: boolean;
  /** 大きさ。0 より大きい有限の数。意味は size_kind で決まる */
  size: number;
  /** 大きさの意味 */
  size_kind: PointSizeKind;
}

/** 文書の点の基本の形。dot は小さな点、none はなし、plus は十字、cross はバツ、tick は上向きの短い線 */
export type PointMark =
  | "dot"
  | "none"
  | "plus"
  | "cross"
  | "tick"
  | (string & {});

/** 文書の点の大きさの意味。length は点のある空間の長さ、screen は画面の高さに対する百分率 */
export type PointSizeKind =
  | "length"
  | "screen"
  | (string & {});

/** レイヤを足す（決定 0162）。書かないフィールドは、状態なら表示・印刷・編集でき凍結せず、色・線種・線幅ならレイヤ 0 と同じ。同じ apply の後ろの要素の変更から、足したレイヤを名前で指せる。マイナーバージョン 22 から */
export interface AddLayerEdit {
  /** 変更の種類 */
  kind: "add_layer";
  /** 名前。layer の name と同じ決まり */
  name: string;
  /** 表示する。凍結するなら偽 */
  visible?: boolean;
  /** 印刷する */
  printable?: boolean;
  /** 編集できる（ロックしない） */
  editable?: boolean;
  /** 凍結する */
  frozen?: boolean;
  /** 色。aci が要る。inherit は書けない */
  color?: ColorChange;
  /** 線種。name か id で指す。inherit は書けない */
  line_type?: LineTypeChange;
  /** 線幅。mm か default。inherit は書けない */
  line_weight?: LineWeightChange;
}

/** 記号の定義（DXF・DWG のブロック）を足す（#684）。中の要素は、定義の空間に足す。足した定義は、同じ apply の後ろの add の記号から名前で指せる。属性の定義・名前のない定義・外部参照は足せない。結果は id と hash を持たない。足した定義は tables の symbols から名前で引く。マイナーバージョン 99 から */
export interface AddSymbolEdit {
  /** 変更の種類 */
  kind: "add_symbol";
  /** 定義の名前。図面にない名前で、layer の name と同じ決まり（DXF・DWG のブロックの名前で書けない文字を含まない）。大文字と小文字は区別しない */
  name: string;
  /** 定義の基点 [X, Y]。記号を置く点に重ねる。書かなければ [0, 0] */
  base?: number[];
  /** 中の要素。点は定義の空間の座標で書く。並べた順に足す */
  elements: SymbolElement[];
}

/** 足す記号の定義の中の要素。フィールドは add と同じ意味で、place と kind を持たない。引出線の注記は指せない。マイナーバージョン 99 から */
export interface SymbolElement {
  /** レイヤの元の名前。layer_id と一緒には書かない。どちらも書かなければレイヤ 0 */
  layer?: string;
  /** レイヤの ID。tables が返したもの */
  layer_id?: string;
  /** 色 */
  color?: ColorChange;
  /** 線種 */
  line_type?: LineTypeChange;
  /** 線幅 */
  line_weight?: LineWeightChange;
  /** 足す形 */
  geometry: Geometry;
}

/** 値を継承する先。layer はレイヤから、block は要素を置いた記号の配置から */
export type Inherit =
  | "layer"
  | "block"
  | (string & {});

/** 新しい色。inherit か、aci・sxf・jww・rgb の少なくとも 1 つのどちらかを書く。aci・sxf・jww は 1 つだけ書く */
export interface ColorChange {
  /** 継承する先 */
  inherit?: Inherit;
  /** AutoCAD の色の番号（1〜255） */
  aci?: number;
  /** SXF の色のコード。1〜16 は既定義色、17 からは利用者定義色を定義の順に数えたもの。マイナーバージョン 29 から */
  sxf?: number;
  /** Jw_cad のペンの番号。0〜9 と、バージョン 420 からの SXF の拡張色 100〜356。マイナーバージョン 30 から */
  jww?: number;
  /** [赤, 緑, 青]。それぞれ 0〜255 */
  rgb?: number[];
}

/** 新しい線種。inherit・name・id のどれか 1 つを書く */
export interface LineTypeChange {
  /** 継承する先 */
  inherit?: Inherit;
  /** 線種の元の名前。図面にある線種で、名前が 1 つに決まるもの */
  name?: string;
  /** 線種の ID。tables が返したもの。同じ名前の項目が複数あるときは書き戻せない。マイナーバージョン 8 から */
  id?: string;
}

/** 新しい線幅。inherit・mm・default のどれか 1 つを書く */
export interface LineWeightChange {
  /** 継承する先 */
  inherit?: Inherit;
  /** 用紙の上の幅（mm）。0 以上 */
  mm?: number;
  /** true なら、文書の既定の線幅 */
  default?: boolean;
}

/** 開いた文書を図面モデル（L2）に変換し、レイヤと線種の表の項目を返す（決定 0156）。マイナーバージョン 8 から */
export interface TablesRequest extends RequestCommon {
  /** op の名前 */
  op: "tables";
  /** 文書の名前。open で作ったもの */
  doc: string;
  /** 結果の返し方。省略または json は従来どおり各表の配列に返す。arrow または tsv を指定すると各配列は空にし、blobs に 5 つの表の blob を登録して table_blobs に番号を返す。マイナーバージョン 118 から */
  format?: TableFormat;
}

/** 表の項目。図面モデルの順 */
export interface TablesResult {
  /** レイヤ */
  layers: LayerItem[];
  /** 線種。マイナーバージョン 26 から、定義を持つ */
  line_types: LineTypeItem[];
  /** 寸法スタイル。マイナーバージョン 27 から、端部記号と大きさを持つ */
  dimension_styles: DimensionStyleItem[];
  /** 文字スタイル（決定 0158）。要素が名前で指すだけで、ファイルに定義がないものは、定義のフィールドを持たない項目として後ろに並ぶ。マイナーバージョン 20 から */
  text_styles: TextStyleItem[];
  /** 記号の定義。配置されていないものも含む。マイナーバージョン 81 から */
  symbols: SymbolDefinitionItem[];
  /** format に arrow または tsv を指定したときの表ごとの blob 番号。json または省略時は持たない。マイナーバージョン 118 から */
  table_blobs?: TableBlobs;
}

/** 記号の定義。要素と属性の配置や書式は元の定義に保ち、名前と属性の既定値を一覧にする */
export interface SymbolDefinitionItem {
  /** 定義の空間の公開 ID。entities.place と同じ */
  id: string;
  /** 定義を識別する名前空間 */
  namespace: string;
  /** 元の名前。add の記号の name に使う */
  name: string;
  /** 定義の基点。定義の空間の座標と単位。不明なら持たない */
  base?: Point2;
  /** 属性のタグ・既定値・入力の指定。元の順を保つ */
  attributes: SymbolAttributeDefinition[];
  /** 寸法などが作った無名の定義である */
  anonymous: boolean;
  /** 外部参照の元のパス。参照先を開かない。外部参照でなければ持たない */
  external?: string;
  /** 定義の出所 */
  source: Source;
}

/** 記号の属性の定義。タグと値は翻訳しない。配置・書式・スタイルは一覧には含めない */
export interface SymbolAttributeDefinition {
  /** 元のタグ */
  tag: string;
  /** 既定の 1 行の値 */
  value: string;
  /** 複数行の値があるとき、その元の書式つきの文字列。読むための値 */
  formatted_value?: string;
  /** 値を尋ねる文 */
  prompt: string;
  /** 値が決まっていて、配置ごとに変えない */
  constant: boolean;
  /** 入力した値を確かめる指定 */
  verify: boolean;
  /** 尋ねずに既定の値を使う指定 */
  preset: boolean;
  /** 属性を表示しない */
  hidden: boolean;
  /** 属性の出所 */
  source: Source;
}

/** 開いた文書を図面モデル（L2）に変換し、起点から配置をたどって、2D のシーンを blob で返す（決定 0172）。シーンの配置は schema/scene.toml にある。マイナーバージョン 33 から */
export interface SceneRequest extends RequestCommon {
  /** op の名前 */
  op: "scene";
  /** 文書の名前。open で作ったもの */
  doc: string;
  /** 起点。実寸の空間・記号の定義の空間・用紙の ID（drawing と entities が返すもの） */
  from: string;
  /** 起点の用紙のビューの番号。用紙のビューの並びの順で、0 から数える。書けば、そのビューを通した空間の要素だけを描く。from が用紙のときだけ書ける */
  view?: number;
  /** [x の最小, y の最小, x の最大, y の最大]。起点の座標の長方形。範囲の重なる塊だけを返す */
  region?: number[];
  /** 弦の誤差（起点の長さ）。0 より大きい。書かなければ、用紙からは 0.02 mm、空間からは要素の範囲の対角線の 1/50000 */
  tolerance?: number;
  /** true なら印刷する要素を、書かないか false なら表示する要素を描く */
  print?: boolean;
  /** 色の表の入力の名前（zm_push で渡したもの）、または組み込みの表 builtin:cad-v1。プロファイルの色の語彙と同じ形の JSON で、values に rgb（#rrggbb）と aci・sxf・jww の符号を並べる（決定 0138・0178）。書かなければ、ファイルが RGB を持たない色は未解決のフラグを立てる */
  palette?: string;
  /** 文字を置くフォント（決定 0188）。書けば、文字を字形で置き、シーンの字形のセクションに形と変換を返す。文字スタイルと書式の区間のフォントの名前（シーンの font_names）で引き、同じ名前、なければ ASCII の大文字と小文字を区別しない名前で合わせる。合うものがなければ名前のないフォントで置く。マイナーバージョン 37 から */
  fonts?: SceneFont[];
  /** 形式の宣言値の高さ（キーは dxf.TEXT.40・dxf.MTEXT.40・jww.moji.size_y など）が、フォントのどの寸法に当たるか（決定 0176・0188）。書かないキーは、表示と比べて決めた意味（dxf.TEXT.40 は capital_a。マイナーバージョン 59 から）にし、それもなければ大文字の高さとみなす。fonts を書いたときだけ使う。マイナーバージョン 37 から */
  heights?: Record<string, HeightReference>;
}

/** 建物モデルを開口付きの 3D シーンにし、ZMS3 の blob で返す。86 から地物の面と高さのある線・面も扱う。階・クラス・ID の各条件の中は和、条件どうしは積。箱は要素の重なりで選び、メッシュを切らない。88 から点群を元の八分木の節ごとの点の区画（ZMS3 1.1）で返す。点群の点は pointcloud と同じ節の順で選び、座標系と高さの基準を変換しない。94 から平面直角座標系の GeoTIFF の DEM も、外枠の地物でなく標高格子を点群と同じ点の区画で返す。105 から surface で、DEM を地形の面（セル代表点を頂点にした三角形のメッシュ）で返す。マイナーバージョン 82 から */
export interface Scene3dRequest extends RequestCommon {
  /** op の名前 */
  op: "scene3d";
  /** open で作った建物・地物・点群の文書名。点群は 88 から */
  doc: string;
  /** 所属する階の要素の ID。省略は全階、空の配列は何も選ばない。地物と点群には指定できない */
  storeys?: string[];
  /** 建物のクラス名か地物の型。大文字・小文字を区別する。省略は全種類、空の配列は何も選ばない。点群には指定できない */
  classes?: string[];
  /** 建物の要素か元の地物の ID。省略は全要素、空の配列は何も選ばない。建物では参照する階の行も返す。点群には指定できない */
  ids?: string[];
  /** 地物だけに指定する投影先の平面直角座標系の系（1〜19）。省略時は元の系、経緯度では範囲の中心から計算用の系を仮定して診断する。86 から */
  zone?: number;
  /** 地物だけに指定する LOD（0〜4）。省略時は選択した地物にある最大の LOD を 1 段選ぶ。LOD のない形は含める。86 から */
  lod?: number;
  /** プロジェクト空間の文書単位の箱。重なる要素を選び、形のない要素も残す。切り抜きは読み手が行う */
  box?: Scene3dBox;
  /** 点群だけに指定する返す点の数の上限。省略時は選んだすべての点。88 から。DEM を surface で返すときは、頂点にする格子点の数の上限。超えれば間引く間隔を 2 倍ずつ広げ、それでも超えれば何も返さない */
  limit?: number;
  /** 平面直角座標系の GeoTIFF の DEM だけに指定する。真なら標高格子を点でなく地形の面で返す。セル代表点を頂点にし、隣り合う 4 つの格子点が点にできれば 2 個、3 つなら 1 個の三角形を作る。nodata などのセルは面に含めない。面は 128 間隔四方の区画ごとの要素（ID は区画の初めの行と列の r<行>c<列>、クラスは dem）に分け、隣の区画と縁の頂点を共有する。座標系と高さの基準は変換しない。偽か省略なら点で返す。105 から */
  surface?: boolean;
  /** 文書単位の正の有限値。点群では点の間隔（メートル）で、これより細かい段の節を選ばない。DEM の面では頂点の間隔（メートル）で、セル代表点の間隔の整数倍のうち、これ以上でもっとも細かい間隔に間引く。建物では曲線を分ける弦の誤差。地物では f32 の座標の丸めをこの値の 1/4 までに制限し、投影した辺全体の誤差は含めない。省略時は対象範囲の対角線の 1/50000、空か点だけなら 1 mm 相当。建物の範囲は 1 mm の予備評価で求める */
  tolerance?: number;
}

/** 建物ではプロジェクト空間の文書単位、地物では投影先の、点群では元の座標系の東・北・高さのメートルの箱。Z が上 */
export interface Scene3dBox {
  /** 最小の X・Y・Z の 3 値 */
  min: number[];
  /** 最大の X・Y・Z の 3 値 */
  max: number[];
}

/** 建物では文書が持つ地図への変換の元値で、シーンの座標へ適用していない。地物では投影先の EPSG 名と恒等変換を返し、シーンの X・Y は既に東・北のメートル */
export interface Scene3dMap {
  /** 地図の座標系の名前。未指定なら持たない */
  crs_name?: string;
  /** 東への移動 */
  eastings: number;
  /** 北への移動 */
  northings: number;
  /** 高さの移動 */
  height: number;
  /** 地図の X 軸の横の成分の元値 */
  x_axis_abscissa?: number;
  /** 地図の X 軸の縦の成分の元値 */
  x_axis_ordinate?: number;
  /** 地図への尺度の元値 */
  scale?: number;
}

/** 返した 3D シーンの列の行数。共有するメッシュの点と面は 1 回だけ数える */
export interface Scene3dCounts {
  /** 塊 */
  chunks: number;
  /** 共有するメッシュ */
  meshes: number;
  /** メッシュの配置 */
  instances: number;
  /** 要素と参照先の階。形のない行も含む */
  elements: number;
  /** 色 */
  colors: number;
  /** 局所の頂点 */
  vertices: number;
  /** 三角形 */
  triangles: number;
  /** 形の稜線 */
  edges: number;
  /** 点群の点。点群のシーンだけが持つ。88 から */
  points?: number;
}

/** 3D シーンの座標・許容差・行数と blob の番号 */
export interface Scene3dResult {
  /** 元の建物か地物の文書名 */
  doc: string;
  /** シーンの座標と許容差の長さの単位 */
  unit: BuildingUnit;
  /** 文書の地図への変換。なければ持たない */
  map?: Scene3dMap;
  /** 地物の高さの基準と成果を表す EPSG。元が不明なら持たない。86 から */
  height_crs?: number;
  /** 地物で選択した LOD。LOD のない形だけなら持たない。86 から */
  lod?: number;
  /** 使った文書単位の許容差。建物では曲線の弦の誤差、地物では f32 の丸めの上限の 4 倍。点群では要求の点の間隔、省略時は返したもっとも深い段の点の間隔。DEM の面では使った頂点の間隔。丸めのずれは別の診断で返す */
  tolerance: number;
  /** 点群で上限のために返さなかった点がある。DEM の面では、上限のために面を返さなかった。点群と DEM のシーンだけが持つ。88 から */
  truncated?: boolean;
  /** 要求の断面の箱。なければ持たない */
  box?: Scene3dBox;
  /** 返した塊の文書単位の範囲。形がなければ持たない */
  extent?: Scene3dBox;
  /** シーンの行数 */
  counts: Scene3dCounts;
  /** 種類が scene3d の blob の番号。zm_take で取り出す */
  blob: number;
}

/** 3D メッシュの書き出し形式。glb は glTF 2.0 バイナリ（Y が上・メートル）、obj は Wavefront OBJ（Z が上・メートル）、stl はバイナリ STL（Z が上・メートル）。マイナーバージョン 120 から */
export type Scene3dExportFormat =
  | "glb"
  | "obj"
  | "stl"
  | (string & {});

/** 書き出した 3D メッシュの座標軸の向き。y_up は glTF の右手系（+Y が上、(x, y, z) -> (x, z, -y)）、z_up はプロジェクト座標の右手系（+Z が上）。マイナーバージョン 120 から */
export type Scene3dExportCoordinateSystem =
  | "y_up"
  | "z_up"
  | (string & {});

/** 開いた建物（IFC・ST-Bridge）・地物（CityGML など）・地形（J-LandXML の TIN・GeoTIFF の DEM）の 3D メッシュを、glTF 2.0 バイナリ（GLB）・Wavefront OBJ・バイナリ STL で書き出し、file の blob で返す（#940）。座標はメートルへ換算し、大きな座標では原点移動して origin に記録する。OBJ・STL で表せない色・透明度・要素 ID・メタデータは診断で明示する。予算停止・中断・失敗では blob を残さない。マイナーバージョン 120 から */
export interface Scene3dExportRequest extends RequestCommon {
  /** op の名前 */
  op: "scene3d_export";
  /** open で作った建物・地物・土木（TIN）・GeoTIFF（DEM）の文書名 */
  doc: string;
  /** 出力形式 */
  format: Scene3dExportFormat;
  /** 建物だけに指定する所属階の要素 ID。省略は全階、空の配列は何も選ばない */
  storeys?: string[];
  /** 建物のクラス名・地物の型・TIN の役割（existing・design など）。大文字・小文字を区別する。省略は全種類、空の配列は何も選ばない */
  classes?: string[];
  /** 建物の要素・地物・TIN の公開 ID。省略は全要素、空の配列は何も選ばない */
  ids?: string[];
  /** 地物だけに指定する投影先の平面直角座標系の系（1〜19） */
  zone?: number;
  /** 地物だけに指定する LOD（0〜4） */
  lod?: number;
  /** 対象を選ぶ箱（scene3d と同じ座標単位）。重なる要素を選び、メッシュを切らない */
  box?: Scene3dBox;
  /** GeoTIFF の DEM だけに指定する格子点数の上限。scene3d の surface と同じ意味 */
  limit?: number;
  /** scene3d と同じ正の有限値。建物では文書単位の弦の誤差、地物では丸めの上限の 4 倍、DEM では頂点の間隔（メートル） */
  tolerance?: number;
  /** 大きな座標（最大絶対値が 1000 m を超える場合）を原点移動して f32 の精度を保つか。省略時は true */
  origin_shift?: boolean;
}

/** 書き出した 3D メッシュの件数 */
export interface Scene3dExportCounts {
  /** 三角形を書き出した要素（GLB のノード・OBJ のオブジェクト）の数 */
  elements: number;
  /** 書き出したメッシュの数 */
  meshes: number;
  /** 書き出したマテリアルの数（OBJ・STL は 0） */
  materials: number;
  /** ファイルに書いた頂点の数 */
  vertices: number;
  /** ファイルに書いた三角形の数 */
  triangles: number;
}

/** 書き出した 3D メッシュの形式・座標系・原点移動・範囲・件数と blob の番号 */
export interface Scene3dExportResult {
  /** 元の文書名 */
  doc: string;
  /** 出力形式 */
  format: Scene3dExportFormat;
  /** 書き出したファイルの座標軸の向き */
  coordinate_system: Scene3dExportCoordinateSystem;
  /** 元の文書の長さの単位 */
  source_unit: BuildingUnit;
  /** 書き出したファイルの長さの単位（常に meter） */
  unit: Unit;
  /** 元の文書の地図への変換。なければ持たない */
  map?: Scene3dMap;
  /** 元の高さの基準と成果を表す EPSG。不明なら持たない */
  height_crs?: number;
  /** 地物で選択した LOD。なければ持たない */
  lod?: number;
  /** 使った許容差（scene3d と同じ単位）。TIN では持たない */
  tolerance?: number;
  /** DEM で limit のために面を返さなかったか。DEM だけが持つ */
  truncated?: boolean;
  /** 大きな座標のため原点移動を行ったか */
  origin_shifted: boolean;
  /** 各頂点から差し引いたプロジェクト座標（Z が上・メートル）の原点 [x, y, z]。移動しないときは [0, 0, 0] */
  origin: number[];
  /** 書き出した三角形のプロジェクト座標（Z が上・メートル）の範囲。三角形がなければ持たない */
  extent?: Scene3dBox;
  /** ファイルに書いた頂点座標（メートル・原点移動後・GLB は Y が上）の範囲。三角形がなければ持たない */
  exported_extent?: Scene3dBox;
  /** 書き出した件数 */
  counts: Scene3dExportCounts;
  /** 種類が file の blob の番号。zm_take で取り出す */
  blob: number;
}

/** 3D Tiles 1.1 の出力座標空間。ecef は既知の座標参照系から WGS 84 地心直交座標（ECEF）へ変換し、local は座標参照系を変換せず局所 Z 上座標（単位行列）で書き出す。マイナーバージョン 124 から */
export type Tiles3dCoordinateMode =
  | "ecef"
  | "local"
  | (string & {});

/** 入力に高さ基準がないときに明示指定する高さの扱い。ellipsoidal は楕円体高、orthometric は標高（ジオイド高を足して楕円体高へ換算する対象）。マイナーバージョン 124 から */
export type Tiles3dHeightReference =
  | "ellipsoidal"
  | "orthometric"
  | (string & {});

/** 3D Tiles 1.1 の空間分割方式。quadtree は水平 4 分割（メッシュの既定）、octree は 3 次元 8 分割（点群の既定）。マイナーバージョン 124 から */
export type Tiles3dPartition =
  | "quadtree"
  | "octree"
  | (string & {});

/** 3D Tiles 1.1 のタイル境界体積の種類。box は有向境界箱（既定）、region は WGS 84 経緯度（ラジアン）と楕円体高（メートル）の領域（ecef のみ）。マイナーバージョン 124 から */
export type Tiles3dBoundingVolume =
  | "box"
  | "region"
  | (string & {});

/** 3D Tiles 1.1 のタイル内容の種類。mesh は三角形メッシュ、points は glTF POINTS プリミティブ点群。マイナーバージョン 124 から */
export type Tiles3dContentKind =
  | "mesh"
  | "points"
  | (string & {});

/** 開いた建物（地図変換付き IFC）・地物（CityGML など）・点群（LAS・LAZ 等）・地形（J-LandXML の TIN・GeoTIFF の DEM）から OGC 3D Tiles 1.1 のタイルセット（tileset.json と GLB タイル群）を決定的に書き出し、file の blob 群で返す（#941）。座標参照系や高さ基準が不明な入力は推測せず診断で拒むか、coordinate_mode に local を明示したときだけ局所座標で出力する。予算停止・中断・失敗では blob を残さない。マイナーバージョン 124 から */
export interface Tiles3dExportRequest extends RequestCommon {
  /** op の名前 */
  op: "tiles3d_export";
  /** open で作った建物・地物・点群・土木（TIN）・GeoTIFF（DEM）の文書名 */
  doc: string;
  /** 出力座標空間。省略時は ecef */
  coordinate_mode?: Tiles3dCoordinateMode;
  /** 入力に高さ基準がないときの明示指定。省略時は推測せず拒む */
  height_reference?: Tiles3dHeightReference;
  /** 標高（T.P.）を楕円体高へ換算する ISG 2.0 ジオイド格子の入力名（zm_push で登録したもの） */
  geoid?: string;
  /** 標高へ一様に加えるジオイド高（メートル）。geoid と同時には指定できない */
  geoid_offset?: number;
  /** 空間分割方式。省略時はメッシュが quadtree、点群が octree */
  partition?: Tiles3dPartition;
  /** 境界体積の種類。省略時は box */
  bounding_volume?: Tiles3dBoundingVolume;
  /** 空間分割の最大深さ（0〜16。省略時は 8） */
  max_depth?: number;
  /** 生成するコンテンツタイル数の上限（1〜4096。省略時は 256） */
  max_tiles?: number;
  /** メッシュ 1 タイルあたりの目標最大三角形数（省略時は 10000） */
  max_triangles_per_tile?: number;
  /** 点群 1 タイルあたりの目標最大点数（省略時は 50000） */
  max_points_per_tile?: number;
  /** GLB タイルへ EXT_mesh_features と EXT_structural_metadata を埋め込むか。省略時は true */
  include_metadata?: boolean;
  /** 建物だけに指定する所属階の要素 ID。省略は全階、空の配列は何も選ばない */
  storeys?: string[];
  /** 建物のクラス名・地物の型・TIN の役割（existing・design など）。大文字・小文字を区別する。省略は全種類、空の配列は何も選ばない */
  classes?: string[];
  /** 建物の要素・地物・TIN の公開 ID。省略は全要素、空の配列は何も選ばない */
  ids?: string[];
  /** 地物で平面直角座標系へ投影するときの系（1〜19） */
  zone?: number;
  /** 地物だけに指定する LOD（0〜4） */
  lod?: number;
  /** 対象を選ぶ箱（scene3d と同じ座標単位）。重なる要素・点を選ぶ */
  box?: Scene3dBox;
  /** 点群・GeoTIFF の DEM に指定する点数・格子点数の上限 */
  limit?: number;
  /** scene3d と同じ正の有限値。建物では文書単位の弦の誤差、地物では丸めの上限の 4 倍、点群・DEM では間隔（メートル） */
  tolerance?: number;
}

/** 書き出した 3D Tiles 1.1 の 1 つのコンテンツタイル（.glb）と対応する blob 番号 */
export interface Tiles3dTileEntry {
  /** tileset.json 内の content.uri と同じ相対 URI */
  uri: string;
  /** 種類が file の blob の番号。zm_take で取り出す */
  blob: number;
  /** タイル木における深さ（根は 0） */
  depth: number;
  /** GLB に書いたメッシュ頂点数（点群では 0） */
  vertices: number;
  /** GLB に書いた三角形数（点群では 0） */
  triangles: number;
  /** GLB に書いた点数（メッシュでは 0） */
  points: number;
  /** GLB バイト列の長さ */
  bytes: number;
}

/** 書き出した 3D Tiles 1.1 タイルセット全体の件数 */
export interface Tiles3dCounts {
  /** コンテンツタイル（.glb）の数 */
  tiles: number;
  /** 生成されたタイル木の最大深さ */
  max_depth: number;
  /** 三角形を書き出した要素の総数（点群では 0） */
  elements: number;
  /** タイル全体で生成したマテリアル数 */
  materials: number;
  /** タイル全体のメッシュ頂点数（点群では 0） */
  vertices: number;
  /** タイル全体の三角形数（点群では 0） */
  triangles: number;
  /** タイル全体の点数（メッシュでは 0） */
  points: number;
}

/** 書き出した 3D Tiles 1.1 タイルセットの座標系・根変換・範囲・件数と blob 番号の一覧 */
export interface Tiles3dExportResult {
  /** 元の文書名 */
  doc: string;
  /** タイル内容の種類 */
  content_kind: Tiles3dContentKind;
  /** 出力座標空間 */
  coordinate_mode: Tiles3dCoordinateMode;
  /** 使用した空間分割方式 */
  partition: Tiles3dPartition;
  /** 使用した境界体積の種類 */
  bounding_volume: Tiles3dBoundingVolume;
  /** 入力の水平座標参照系（EPSG:6677 など）。不明なら持たない */
  source_crs?: string;
  /** 元の高さの基準と成果を表す EPSG。不明なら持たない */
  height_crs?: number;
  /** 元の文書の長さの単位 */
  source_unit: BuildingUnit;
  /** 書き出した座標の長さの単位（常に meter） */
  unit: Unit;
  /** 根タイルの 4×4 列優先変換行列（16 要素）。ecef では局所 ENU から WGS 84 ECEF への変換、local では単位行列または平行移動 */
  root_transform: number[];
  /** 根タイル局所座標（Z が上・メートル）の範囲。空なら持たない */
  extent?: Scene3dBox;
  /** WGS 84 領域 [west, south, east, north, min_height, max_height]（ラジアンと楕円体高メートル）。ecef で非空のときだけ持つ */
  region?: number[];
  /** 地物で選択した LOD。なければ持たない */
  lod?: number;
  /** 使った許容差（scene3d と同じ単位）。TIN では持たない */
  tolerance?: number;
  /** 点群・DEM で limit のために一部を省いたか。点群・DEM だけが持つ */
  truncated?: boolean;
  /** 書き出した件数 */
  counts: Tiles3dCounts;
  /** tileset.json（種類が file の blob）の番号。zm_take で取り出す */
  tileset_blob: number;
  /** コンテンツタイル（.glb）と blob 番号の一覧（決定的な URI 順） */
  tiles: Tiles3dTileEntry[];
}

/** 開いた文書を scene と同じ起点・配置・フォントで 2D のシーンにし、画像を blob で返す（決定 0272・0275・0277）。字形の輪郭だけを描き、字形のない空でない文字・外部画像・名前付きの点記号は元の ID と unit を診断して描かない。シーン生成と描画で同じ予算と中断の合図を使い、失敗では画像を返さない。PNG は最大 16777216 画素で、変換後の座標は絶対値 2^31 ピクセル以内。SVG はマイナーバージョン 64、PNG は 65 から */
export interface RenderRequest extends RequestCommon {
  /** op の名前 */
  op: "render";
  /** 文書の名前。open で作ったもの */
  doc: string;
  /** scene と同じ起点。実寸の空間・記号の定義の空間・用紙の ID */
  from: string;
  /** 起点の用紙のビューの番号。0 から数える。from が用紙のときだけ書ける。scene と同じ意味 */
  view?: number;
  /** 画像の出力形式 */
  format: RenderFormat;
  /** 出力の幅（ピクセル） */
  width: number;
  /** 出力の高さ（ピクセル） */
  height: number;
  /** [x の最小, y の最小, x の最大, y の最大]。起点の座標で、幅と高さが正の有限値になる範囲を明示する。scene の範囲の絞り込みにも使い、縦横同率で中央に収めて範囲外を切る。縦横比の違いによる余白は背景色にする */
  region: number[];
  /** 用紙 mm の線幅をピクセルへ直す DPI。正の有限値。座標の単位を mm と推測しない。線幅 0 は 1 ピクセル */
  dpi: number;
  /** 背景の sRGB と alpha。[r, g, b, a] の 4 値を 0〜255 で明示する */
  background: number[];
  /** ACI 7 と未解決の色に使う sRGB と alpha。[r, g, b, a] の 4 値を 0〜255 で明示する。未解決の色は診断する */
  foreground: number[];
  /** scene と同じ弦の誤差（起点の長さ）。0 より大きい。書かなければ用紙は 0.02 mm、空間は要素の範囲の対角線の 1/50000 */
  tolerance?: number;
  /** scene と同じ指定。true は印刷する要素、書かないか false は表示する要素を描く */
  print?: boolean;
  /** 隠すレイヤの公開 ID の一覧。scene の layer_ids と同じ値で描画単位を除く。未知の ID は失敗、省略または空なら従来どおり描く */
  hidden_layers?: string[];
  /** scene と同じ色の表の入力の名前、または組み込みの表 builtin:cad-v1。zm_push で渡した JSON の values に rgb と aci・sxf・jww の符号を並べる */
  palette?: string;
  /** scene と同じフォントの指定。名前を合わせ、なければ名前のないフォントを使う。字形の輪郭を作るため、zm_push でフォントのバイト列を渡す。OS のフォントは探索しない */
  fonts?: SceneFont[];
  /** scene と同じ宣言値の高さの意味。fonts を書いたときだけ使う。書かないキーは既定の意味に従う（決定 0176・0188） */
  heights?: Record<string, HeightReference>;
}

/** 画像の出力形式。svg は SVG 1.1（image/svg+xml）、png は RGBA8・非インターレースの PNG（image/png、マイナーバージョン 65 から） */
export type RenderFormat =
  | "svg"
  | "png"
  | (string & {});

/** 画像の形式・サイズと、シーンの起点・単位・許容差、画像の blob の番号 */
export interface RenderResult {
  /** 画像の出力形式 */
  format: RenderFormat;
  /** 出力の幅（ピクセル） */
  width: number;
  /** 出力の高さ（ピクセル） */
  height: number;
  /** シーンの起点の ID */
  from: string;
  /** 起点のビューの番号。ビューでなければ持たない */
  view?: number;
  /** 起点の座標の単位。用紙とビューからは millimeter */
  unit: Unit;
  /** シーンで使った弦の誤差（起点の長さ） */
  tolerance: number;
  /** 画像の blob の番号（種類は image）。zm_take で取り出す */
  blob: number;
}

/** 開いた TIFF・GeoTIFF の指定ページを書き出す。既定は RGBA8・非インターレースの PNG（#877）。複数ページの TIFF は page で 1 から数えるページ番号を選ぶ（書かなければ 1）。max_side を指定すると、長辺が max_side 以下になるよう縦横比を保って縮小して返す（最大 16777216 画素）。マイナーバージョン 73 から */
export interface RasterRequest extends RequestCommon {
  /** op の名前 */
  op: "raster";
  /** 文書の名前。open で作ったもの */
  doc: string;
  /** ページ番号（IFD の 1 から始まる番号）。書かなければ 1 */
  page?: number;
  /** 出力形式。既定は png。tiff は無圧縮画像と TFW、geotiff は Float32 の標高格子 */
  format?: RasterFormat;
  /** TIFF・GeoTIFF に書くピクセル範囲。省略時はページ全体 */
  window?: RasterWindow;
  /** 出力の長辺の最大ピクセル数。PNG で元の長辺がこれを超えるときだけ縦横比を保って縮小する */
  max_side?: number;
}

/** ラスターの出力形式 */
export type RasterFormat =
  | "png"
  | "tiff"
  | "geotiff"
  | (string & {});

/** 表示向きを反映したページの左上から数えるピクセル窓 */
export interface RasterWindow {
  /** 左端の列（0 始まり） */
  column: number;
  /** 上端の行（0 始まり） */
  row: number;
  /** 出力の列数 */
  width: number;
  /** 出力の行数 */
  height: number;
}

/** 書き出したラスターのサイズ・元のページサイズ・総ページ数と、画像の blob の番号 */
export interface RasterResult {
  /** 出力したラスターの幅（ピクセル） */
  width: number;
  /** 出力したラスターの高さ（ピクセル） */
  height: number;
  /** 元のページの幅（ピクセル） */
  source_width: number;
  /** 元のページの高さ（ピクセル） */
  source_height: number;
  /** 復号したページ番号（1 から） */
  page: number;
  /** 文書に含まれる総ページ（IFD）数 */
  pages: number;
  /** tiff のときの TFW の blob 番号（種類は file） */
  world_file_blob?: number;
  /** ラスターの blob の番号（種類は image）。zm_take で取り出す */
  blob: number;
}

/** シーンの文字を置くフォント（決定 0188） */
export interface SceneFont {
  /** 文字が指すフォントの名前（ファイルに書かれた元の名前）。書かなければ、名前の合わない文字に使う既定のフォント。同じ名前と、名前のないものは 1 つまで */
  name?: string;
  /** TrueType・OpenType（CFF・CFF2 を含む）のファイルの入力の名前（zm_push で渡したもの） */
  input: string;
  /** フォントのコレクション（TTC）の中の番号。書かなければ 0 */
  index?: number;
}

/** 宣言された高さが当たるフォントの寸法。cap_height は大文字の高さ、em は em、frame はアセンダーとディセンダーを合わせた高さ、capital_a は A の字形の外形の上（A がなければ大文字の高さ。マイナーバージョン 59 から） */
export type HeightReference =
  | "cap_height"
  | "em"
  | "frame"
  | "capital_a"
  | (string & {});

/** シーンの要約と、シーンの blob の番号 */
export interface SceneResult {
  /** 起点の ID */
  from: string;
  /** 起点のビューの番号。ビューでなければ持たない */
  view?: number;
  /** 起点の座標の単位。用紙とビューからは millimeter */
  unit: Unit;
  /** 使った弦の誤差（起点の長さ） */
  tolerance: number;
  /** 返した描くものの数 */
  counts: SceneCounts;
  /** 返した塊の範囲。起点の座標。塊がなければ持たない */
  extent?: Extent;
  /** シーンの blob の番号（種類は scene）。zm_take で取り出す */
  blob: number;
}

/** シーンの描くものの種類ごとの数 */
export interface SceneCounts {
  /** 塊 */
  chunks: number;
  /** 線（折れ線） */
  lines: number;
  /** 線と面の頂点 */
  vertices: number;
  /** 面 */
  faces: number;
  /** 文字 */
  texts: number;
  /** 点 */
  points: number;
  /** 画像 */
  images: number;
  /** 置いた字形。fonts を書かなければ 0。マイナーバージョン 37 から */
  glyphs: number;
}

/** 開いた文書を図面モデル（L2）に変換し、起点から配置をたどって、プロファイルの規則と語彙で照合する（決定 0138・0173・0179）。マイナーバージョン 34 から */
export interface CheckRequest extends RequestCommon {
  /** op の名前 */
  op: "check";
  /** 文書の名前。open で作ったもの */
  doc: string;
  /** プロファイルの入力の名前の列（zm_push で渡した profile.json）。extends で指す先も、すべて渡す */
  profiles: string[];
  /** 照合に使うプロファイル。profiles の中から選ぶ */
  profile: ProfileRef;
  /** たどる起点。実寸の空間・記号の定義の空間・用紙の ID。書かなければ、すべての用紙から、用紙がなければ実寸の空間からたどる */
  from?: string;
  /** 起点の用紙のビューの番号。用紙のビューの並びの順で、0 から数える。書けば、そのビューを通した要素と、そのビューの縮尺だけを照合する。from が用紙のときだけ書ける */
  view?: number;
  /** 照合するファイルの名前（拡張子を含み、フォルダーを含まない）。file-name の規則で比べる。書かなければ、file-name の規則は照合できない（決定 0204）。マイナーバージョン 40 から */
  file_name?: string;
  /** 返す最初の指摘の位置。前の応答の next_offset を渡す。書かなければ 0 */
  offset?: number;
  /** 返す指摘の数の上限。書かなければ 1000 */
  limit?: number;
  /** 色の表の入力の名前（zm_push で渡したもの）、または組み込みの表 builtin:cad-v1。scene の palette と同じ形。ファイルが RGB を持たない色の RGB を引く */
  palette?: string;
}

/** プロファイルの識別（決定 0138） */
export interface ProfileRef {
  /** 基準の系統（mlit-cad など） */
  id: string;
  /** 基準の版（2025-12 など） */
  edition: string;
}

/** 照合の結果。指摘は offset から limit 個まで */
export interface CheckResult {
  /** 照合に使ったプロファイルの鎖。extends の基から順 */
  chain: ProfileIdentity[];
  /** 照合した規則ごとの数。プロファイルの順。使えない規則は持たず、profile.rule.unsupported の診断で返す */
  rules: CheckRule[];
  /** 指摘。規則の順に、規則ごとにたどった順 */
  findings: CheckFinding[];
  /** 全体の指摘の数 */
  total: number;
  /** 続きの最初の指摘の位置。続きがなければ持たない */
  next_offset?: number;
}

/** 照合に使ったプロファイルの識別と、データの直し */
export interface ProfileIdentity {
  /** 基準の系統 */
  id: string;
  /** 基準の版 */
  edition: string;
  /** このデータの直し。1 から */
  revision: number;
}

/** 規則ごとの数 */
export interface CheckRule {
  /** 規則の id */
  id: string;
  /** 照合の種類（layer-name など） */
  check: string;
  /** 指摘の数。照合できなかったものを除く */
  findings: number;
  /** 照合できなかった数 */
  unsupported: number;
}

/** 指摘。diagnostic は診断と同じ形で、describe で文にできる。severity は規則の level で、照合できない値（profile.<種類>.unsupported）は info。count は 1 */
export interface CheckFinding {
  /** 規則の id */
  rule: string;
  /** code・重要度・場所（要素・実効のレイヤ・用紙の ID）・見つけた値 */
  diagnostic: Diagnostic;
}

/** zm_push で渡した IFC（IFC-SPF か ifcZIP）を、zm_push で渡した EXPRESS のスキーマに照らしてチェックする（決定 0207・0216）。インスタンスの実体の名前・抽象・属性の数・値の型・省略を見る。WHERE・UNIQUE・RULE の規則は評価せず、数を返す。zumen は EXPRESS を同梱しない。マイナーバージョン 42 から */
export interface ValidateRequest extends RequestCommon {
  /** op の名前 */
  op: "validate";
  /** IFC の入力の名前（zm_push で渡した .ifc か .ifczip） */
  input: string;
  /** EXPRESS の入力の名前（zm_push で渡した .exp） */
  express: string;
  /** 返す最初の指摘の位置。前の応答の next_offset を渡す。書かなければ 0 */
  offset?: number;
  /** 返す指摘の数の上限。書かなければ 1000 */
  limit?: number;
}

/** スキーマに照らしたチェックの結果。指摘は offset から limit 個まで。スキーマの名前の違いと評価しない規則は、診断で返す */
export interface ValidateResult {
  /** EXPRESS のスキーマの名前（大文字） */
  schema: string;
  /** IFC の FILE_SCHEMA の名前 */
  file_schema: string;
  /** EXPRESS のバイト列のハッシュ（v2: と 32 桁の 16 進）。どの EXPRESS でチェックしたかを残す */
  express_hash: string;
  /** 評価しなかった規則（WHERE・UNIQUE・RULE）の数。確認できなかった項目 */
  rules_not_evaluated: number;
  /** 指摘。インスタンスの番号の順に、属性の順。診断と同じ形で、describe で文にできる。count は 1 */
  findings: Diagnostic[];
  /** 全体の指摘の数 */
  total: number;
  /** 続きの最初の指摘の位置。続きがなければ持たない */
  next_offset?: number;
}

/** レビューの文書（決定 0214・0218）の 1 つの対象を、開いた図面の文書のバージョンへ移す。要素の参照を図面の要素の ID で引き、参照ごとに unchanged・changed・removed を返す。場所と図形に元のバージョンのハッシュと状態を書き、対象のハッシュを文書のハッシュにする。2D の点は動かさない。移した文書は blobs の file で返す。マイナーバージョン 43 から */
export interface ReviewCarryRequest extends RequestCommon {
  /** op の名前 */
  op: "review_carry";
  /** 新しいバージョンの文書の名前。open で作ったもの。マイナーバージョン 44 から、IFC の建物モデルの文書も渡せ、要素の参照を建物モデルの要素の ID とハッシュで引く */
  doc: string;
  /** レビューの文書の入力の名前（zm_push で渡した JSON） */
  review: string;
  /** 移す対象の ID。レビューの文書の targets の id */
  target: string;
  /** 返す最初の参照の位置。前の応答の next_offset を渡す。書かなければ 0 */
  offset?: number;
  /** 返す参照の数の上限。書かなければ 1000 */
  limit?: number;
}

/** 移した結果。参照は offset から limit 個まで。移した文書は blobs の file で返す */
export interface ReviewCarryResult {
  /** 移す前の対象のハッシュ */
  from: string;
  /** 移した後の対象のハッシュ。文書のハッシュ */
  hash: string;
  /** 要素の参照ごとの状態。指摘の順に、場所の順、参照の順 */
  references: CarriedReference[];
  /** 全体の参照の数 */
  total: number;
  /** 続きの最初の参照の位置。続きがなければ持たない */
  next_offset?: number;
}

/** 移した要素の参照 */
export interface CarriedReference {
  /** 指摘の ID */
  topic: string;
  /** 場所の ID */
  location: string;
  /** 要素の ID */
  element: string;
  /** 状態 */
  state: CarriedState;
}

/** 移したときの状態（決定 0214）。unchanged は要素のハッシュが同じ、changed は違うか元のハッシュがない、removed は新しいバージョンに要素がない */
export type CarriedState =
  | "unchanged"
  | "changed"
  | "removed"
  | (string & {});

/** 開いた文書を check と同じに照合し、選んだ指摘だけを開いた指摘としてレビューの文書（決定 0214・0218）に足す。指摘の ID は対象のハッシュ・規則・診断から決め、取り込み済みの指摘は足さない。足した文書は blobs の file で返す。マイナーバージョン 43 から */
export interface ReviewAdoptRequest extends RequestCommon {
  /** op の名前 */
  op: "review_adopt";
  /** 照合する文書の名前。open で作ったもの */
  doc: string;
  /** プロファイルの入力の名前の列（zm_push で渡した profile.json）。extends で指す先も、すべて渡す */
  profiles: string[];
  /** 照合に使うプロファイル。profiles の中から選ぶ */
  profile: ProfileRef;
  /** たどる起点。実寸の空間・記号の定義の空間・用紙の ID。書かなければ、すべての用紙から、用紙がなければ実寸の空間からたどる */
  from?: string;
  /** 起点の用紙のビューの番号。用紙のビューの並びの順で、0 から数える。書けば、そのビューを通した要素と、そのビューの縮尺だけを照合する。from が用紙のときだけ書ける */
  view?: number;
  /** 照合するファイルの名前（拡張子を含み、フォルダーを含まない）。file-name の規則で比べる。書かなければ、file-name の規則は照合できない（決定 0204）。マイナーバージョン 40 から */
  file_name?: string;
  /** 色の表の入力の名前（zm_push で渡したもの）、または組み込みの表 builtin:cad-v1。scene の palette と同じ形。ファイルが RGB を持たない色の RGB を引く */
  palette?: string;
  /** 足す先のレビューの文書の入力の名前（zm_push で渡した JSON）。書かなければ空の文書に足す */
  review?: string;
  /** 指摘が指す対象の ID。文書になければ、文書の形式とハッシュで足す */
  target: string;
  /** 取り込む指摘の番号の列。check の指摘の並びの順で、0 から数える */
  findings: number[];
}

/** 取り込んだ結果。足した文書は blobs の file で返す */
export interface ReviewAdoptResult {
  /** 足した指摘の ID。取り込み済みで足さなかった指摘は持たない */
  added: string[];
  /** 足した後の文書の指摘の数 */
  topics: number;
}

/** レビューの文書（決定 0214・0295）の 1 つの対象の図形と指摘の場所を、開いた図面の起点で、図面とは別の 2D のシーンにして blob で返す。対象の形式とハッシュは開いた文書から作り、文書の対象と合わなければ描かない。シーンの配置は scene と同じ schema/scene.toml。色・線幅・寸法は style で明示し、文書の値から推測しない。レビューの文書と図面は変えない。マイナーバージョン 95 から */
export interface ReviewSceneRequest extends RequestCommon {
  /** op の名前 */
  op: "review_scene";
  /** 対象の図面の文書の名前。open で作ったもの */
  doc: string;
  /** レビューの文書の入力の名前（zm_push で渡した JSON） */
  review: string;
  /** 描く対象の ID。レビューの文書の targets の id */
  target: string;
  /** 起点。実寸の空間・記号の定義の空間・用紙の ID（scene と同じ）。文書の図形・場所の view がこの起点を指すものだけを描く */
  from: string;
  /** 起点の用紙のビューの番号。0 から数える。from が用紙のときだけ書ける。書けば、文書の view が用紙の ID に /view/<番号> を足した値の項目だけを描く */
  view?: number;
  /** [x の最小, y の最小, x の最大, y の最大]。起点の座標の長方形。範囲の重なる塊だけを返す */
  region?: number[];
  /** 弦の誤差（起点の長さ）。0 より大きい有限値。既定値を補わない */
  tolerance: number;
  /** 文字を置くフォント（scene と同じ）。style の font の名前で引く。書かなければ字形を置かず、注記の枠を文字高と字数から概算して診断する */
  fonts?: SceneFont[];
  /** 選んだ項目に共通で当てる色と寸法 */
  style: ReviewSceneStyle;
}

/** レビューの図形の色と寸法。幾何の寸法は起点の単位、線幅だけは用紙の mm。文書には保存しない */
export interface ReviewSceneStyle {
  /** 線・面・文字の色。#rrggbb */
  color: string;
  /** 用紙の mm の線幅。0 以上の有限値。0 はもっとも細い線 */
  line_weight: number;
  /** 起点の単位での文字の高さ。正の有限値 */
  text_height: number;
  /** 起点の単位での注記の枠の余白。0 以上の有限値 */
  text_padding: number;
  /** 起点の単位での矢じりの長さ。正の有限値 */
  arrow_length: number;
  /** 赤線の矢じりを置く端 */
  arrows: ReviewArrows;
  /** 雲の円弧の弦の長さの上限。起点の単位の正の有限値 */
  cloud_pitch: number;
  /** 写真と指摘の位置の記号の直径。起点の単位の正の有限値 */
  marker_size: number;
  /** fonts から引くフォントの名前。書かなければ名前のないフォント */
  font?: string;
}

/** 赤線の矢じりを置く端。none は置かない、start は最初の端点、end は最後の端点、both は両端 */
export type ReviewArrows =
  | "none"
  | "start"
  | "end"
  | "both"
  | (string & {});

/** レビューのシーンの要約と、シーンの blob の番号、シーンの ID から元の図形・場所への対応 */
export interface ReviewSceneResult {
  /** 起点の ID */
  from: string;
  /** 起点のビューの番号。ビューでなければ持たない */
  view?: number;
  /** 起点の座標の単位。用紙とビューからは millimeter。単位の不明な空間は unknown のまま */
  unit: Unit;
  /** 使った弦の誤差（起点の長さ） */
  tolerance: number;
  /** 返した描くものの数 */
  counts: SceneCounts;
  /** 返した塊の範囲。起点の座標。塊がなければ持たない */
  extent?: Extent;
  /** 描いた図形・場所ごとの対応。描く順（文書の markups の順、続いて topics と各指摘の locations の順） */
  sources: ReviewSceneSource[];
  /** シーンの blob の番号（種類は scene）。zm_take で取り出す */
  blob: number;
}

/** シーンの ID（シーンの entity_ids）から、元のレビューの文書の図形か指摘の場所へ戻す対応 */
export interface ReviewSceneSource {
  /** シーンの ID。review/markup/<hex> か review/location/<hex>/<hex> */
  id: string;
  /** 元の項目の種類 */
  kind: ReviewSceneSourceKind;
  /** 元の図形の ID。kind が markup のときだけ持つ */
  markup?: string;
  /** 元の指摘の ID。kind が location のときだけ持つ */
  topic?: string;
  /** 元の場所の ID。kind が location のときだけ持つ */
  location?: string;
}

/** シーンの ID の元の項目の種類。markup はレビューの文書の図形、location は指摘の中の場所 */
export type ReviewSceneSourceKind =
  | "markup"
  | "location"
  | (string & {});

/** 開いた IFC から階の平面図、または指定した鉛直面の断面図・立面図を作る。平面は storey と height、鉛直面は vertical を指定する */
export interface BuildingDrawingRequest extends RequestCommon {
  /** op の名前 */
  op: "building_drawing";
  /** 開いた IFC の文書名 */
  doc: string;
  /** 作る図面の文書名 */
  to: string;
  /** プロジェクト座標系の鉛直面。マイナーバージョン 117 から */
  vertical?: BuildingVerticalView;
  /** 切る高さの基準となる階の要素 ID */
  storey?: string;
  /** 切る高さ・見る深さ・許容差・弦の誤差の長さの単位。unknown は使えない */
  unit: Unit;
  /** 階から切る面までの高さ */
  height?: number;
  /** 切る面から向こうに見る深さ。正の値 */
  depth: number;
  /** 用紙の縮尺の分母。正の値 */
  scale: number;
  /** 同じ点とみなす格子の幅。正の値 */
  tolerance: number;
  /** 曲線の近似に使う弦の誤差。正の値 */
  chord: number;
}

/** プロジェクト座標系の 2 点を結ぶ鉛直面。図面の縦は上向き、原点は始点。長さは要求の unit */
export interface BuildingVerticalView {
  /** 図面の原点 [x,y,z] */
  start: number[];
  /** 横軸の方向を決める終点 [x,y,z]。始点と同じ z で、xy は異なる */
  end: number[];
  /** 始点から終点へ向かって見る側 */
  side: BuildingViewSide;
  /** 断面図か立面図 */
  kind: BuildingVerticalKind;
}

/** 始点から終点に向かって左側・右側のどちらから見るか */
export type BuildingViewSide =
  | "left"
  | "right"
  | (string & {});

/** section は切断線と見え掛かり、elevation は見え掛かりを出す */
export type BuildingVerticalKind =
  | "section"
  | "elevation"
  | (string & {});

/** 実寸の線と用紙のビューを持つ図面。線の拡張 zumen.building.drawing に派生 ID・役割・元の要素と形の出所を持つ */
export interface BuildingDrawingResult {
  /** 作った図面の文書名 */
  doc: string;
  /** 図面モデルのバイナリの blob 番号。種類は drawing */
  blob: number;
  /** 図面に書いた線の数 */
  lines: number;
  /** 切り出しで形状の欠落がなかったか */
  complete: boolean;
  /** 形状の評価が完全でなかった要素の数 */
  evaluation_failures: number;
  /** 投影や切り口の計算に失敗した部品の数 */
  projection_failures: number;
  /** 格子で点などへ縮んだ辺や輪郭の数 */
  collapsed: number;
}

/** 開いた IFC の建物モデル（決定 0207・0219）の要約を返す。マイナーバージョン 44 から */
export interface BuildingRequest extends RequestCommon {
  /** op の名前 */
  op: "building";
  /** 文書の名前。open で IFC を開いたもの */
  doc: string;
}

/** 建物モデルの要約 */
export interface BuildingResult {
  /** IFC のスキーマの名前（FILE_SCHEMA の最初） */
  schema: string;
  /** 入力のバイト列のハッシュ。review_carry の対象のバージョンに使う */
  hash: string;
  /** プロジェクトの要素の ID。なければ持たない */
  project?: string;
  /** プロジェクトの名前。なければ持たない */
  project_name?: string;
  /** プロジェクトの単位 */
  units: BuildingUnit[];
  /** 要素の数 */
  elements: number;
  /** クラスごとの要素の数。クラスの名前の順 */
  classes: ClassCount[];
}

/** 単位 */
export interface BuildingUnit {
  /** 単位の種類（LENGTHUNIT・AREAUNIT など） */
  kind: string;
  /** SI の接頭辞（MILLI など） */
  prefix?: string;
  /** 単位の名前（METRE、換算する単位なら inch など） */
  name: string;
  /** 換算する単位の、SI の単位での大きさ。SI の単位は持たない */
  scale?: number;
}

/** クラスの要素の数 */
export interface ClassCount {
  /** IFC のクラスの名前（IfcWall など） */
  name: string;
  /** 要素の数 */
  count: number;
}

/** 開いた IFC の建物モデルの要素を、書いた順に返す。コンポーネントは components で選ぶ（決定 0207・0219）。マイナーバージョン 44 から */
export interface BuildingElementsRequest extends RequestCommon {
  /** op の名前 */
  op: "building_elements";
  /** 文書の名前。open で IFC を開いたもの */
  doc: string;
  /** 返す要素の ID。書けば、その要素だけを、書いた順に返す。ない ID は返さない */
  ids?: string[];
  /** IFC のクラスの名前。書けば、そのクラスの要素だけを返す。大文字と小文字を区別しない */
  class?: string;
  /** 返すコンポーネントの名前。1 つ以上で、重ねない。書かなければ class と identity を返す */
  components?: BuildingComponent[];
  /** 返す最初の位置。前の応答の next_offset を渡す。書かなければ 0 */
  offset?: number;
  /** 返す数の上限。書かなければ 1000 */
  limit?: number;
  /** 結果の返し方。省略または json は従来どおり elements に返す。arrow または tsv を指定すると elements は空にし、blobs に表の blob を登録して blob に番号を返す。マイナーバージョン 118 から */
  format?: TableFormat;
}

/** building_elements で返すコンポーネント（決定 0207）。relations は索引から求める子・参照・型の実例・開口・埋める要素・構成員 */
export type BuildingComponent =
  | "identity"
  | "class"
  | "classification"
  | "spatial"
  | "parent"
  | "placement"
  | "type_of"
  | "properties"
  | "quantities"
  | "material"
  | "opening"
  | "joinery"
  | "group"
  | "connection"
  | "level"
  | "zone"
  | "style"
  | "relations"
  | (string & {});

/** 要素の一覧。offset から limit 個まで */
export interface BuildingElementsResult {
  /** 要素 */
  elements: BuildingElement[];
  /** 選んだ要素の数 */
  total: number;
  /** 続きの最初の位置。続きがなければ持たない */
  next_offset?: number;
  /** format に arrow または tsv を指定したときの表の blob 番号。json または省略時は持たない。マイナーバージョン 118 から */
  blob?: number;
}

/** 建物モデルの要素。コンポーネントは、選んだもののうち要素が持つものだけを持つ */
export interface BuildingElement {
  /** 要素の ID（GlobalId か、i と番号） */
  id: string;
  /** 要素のコンポーネントのハッシュ（v1: と 32 桁の 16 進、決定 0207） */
  hash: string;
  /** 名前・説明・タグ・長い名前 */
  identity?: IdentityComponent;
  /** クラス */
  class?: ClassComponent;
  /** 分類の参照 */
  classification?: ClassificationReference[];
  /** 空間の要素の種類と高さ */
  spatial?: SpatialComponent;
  /** 親と、参照される空間 */
  parent?: ParentComponent;
  /** 配置 */
  placement?: PlacementComponent;
  /** 型の要素の ID */
  type_of?: string;
  /** プロパティのセット */
  properties?: PropertySet[];
  /** 数量のセット */
  quantities?: QuantitySet[];
  /** 材料 */
  material?: MaterialComponent;
  /** 建具の元の全幅と全高。開口や数量からの推定は含まない */
  joinery?: JoineryComponent;
  /** 開口と、埋める要素 */
  opening?: OpeningComponent;
  /** 属するグループの要素の ID */
  group?: string[];
  /** 接続 */
  connection?: ConnectionLink[];
  /** レベル */
  level?: LevelComponent;
  /** 区画 */
  zone?: ZoneComponent;
  /** 表示のスタイル */
  style?: StyleComponent;
  /** 索引から求める関係 */
  relations?: RelationsComponent;
}

/** 名前・説明・タグ・長い名前 */
export interface IdentityComponent {
  /** 名前 */
  name?: string;
  /** 説明 */
  description?: string;
  /** タグ */
  tag?: string;
  /** 長い名前 */
  long_name?: string;
}

/** クラス */
export interface ClassComponent {
  /** IFC4 のクラスの名前。IFC2X3 の StandardCase などは、元の名前を original に残して直す */
  name: string;
  /** PredefinedType */
  predefined?: string;
  /** ObjectType など、USERDEFINED のときの名前 */
  user_defined?: string;
  /** ファイルに書いた実体の名前 */
  original: string;
}

/** 分類の参照 */
export interface ClassificationReference {
  /** 分類の体系の名前 */
  system?: string;
  /** 体系のバージョン */
  edition?: string;
  /** 分類の記号 */
  code?: string;
  /** 分類の名前 */
  name?: string;
}

/** 単位とともに持つ値 */
export interface Measured {
  /** 値 */
  value: number;
  /** 単位。解けなければ持たない */
  unit?: BuildingUnit;
}

/** 空間の要素 */
export interface SpatialComponent {
  /** site・building・storey・space・spatial_zone か、元の実体の名前 */
  kind: string;
  /** 高さ */
  elevation?: Measured;
  /** 基準の高さ */
  ref_elevation?: Measured;
}

/** 親 */
export interface ParentComponent {
  /** 親の要素 */
  of?: Membership;
  /** 参照される空間の要素の ID */
  referenced_in: string[];
}

/** 親との関係 */
export interface Membership {
  /** 親の要素の ID */
  target: string;
  /** 関係の種類 */
  kind: ParentKind;
  /** 入れ子の順。0 から */
  order?: number;
}

/** 配置 */
export interface PlacementComponent {
  /** 配置の親の要素の ID */
  relative_to?: string;
  /** 親をたどった世界の変換。3 行 4 列（回転と移動）。解けなければ持たない */
  world?: number[][];
  /** 解けなかった配置の実体の名前 */
  unsupported?: string;
}

/** 値 */
export interface BuildingValue {
  /** 値の型の名前（IfcLengthMeasure・IfcLabel など） */
  type_name?: string;
  /** 値の種類 */
  kind: BuildingValueKind;
  /** real と、2^53 − 1 までの integer の値 */
  number?: number;
  /** text と enumeration の値と、2^53 − 1 を超える integer の値 */
  text?: string;
  /** boolean と logical の値。logical の不明は持たない */
  boolean?: boolean;
  /** element の要素の ID */
  element?: string;
  /** list の値 */
  items?: BuildingValue[];
}

/** プロパティのセット */
export interface PropertySet {
  /** 名前 */
  name: string;
  /** プロパティ */
  properties: Property[];
}

/** プロパティ */
export interface Property {
  /** 名前 */
  name: string;
  /** 値。値がなければ持たない */
  value?: BuildingValue;
  /** 単位 */
  unit?: BuildingUnit;
}

/** 数量のセット */
export interface QuantitySet {
  /** 名前 */
  name: string;
  /** 計測の方法 */
  method?: string;
  /** 数量 */
  quantities: Quantity[];
}

/** 数量 */
export interface Quantity {
  /** 名前 */
  name: string;
  /** 種類 */
  kind: QuantityKind;
  /** 値 */
  value: Measured;
  /** 式 */
  formula?: string;
}

/** 材料 */
export interface MaterialComponent {
  /** 材料の組み方 */
  kind: MaterialKind;
  /** 部分 */
  parts: MaterialPart[];
  /** 層の向き */
  direction?: string;
  /** 層の基準からのずれ */
  offset?: Measured;
}

/** 材料の部分 */
export interface MaterialPart {
  /** 材料の要素の ID */
  material?: string;
  /** 名前 */
  name?: string;
  /** 厚さ */
  thickness?: Measured;
}

/** 建具の実例に直接記録された寸法。値を持たない属性は省く */
export interface JoineryComponent {
  /** 建具自体の全幅。IFC の OverallWidth */
  overall_width?: Measured;
  /** 建具自体の全高。IFC の OverallHeight */
  overall_height?: Measured;
}

/** 開口 */
export interface OpeningComponent {
  /** この開口が穴を開ける要素の ID */
  voids?: string;
  /** この要素が埋める開口の要素の ID */
  fills?: string;
}

/** 接続 */
export interface ConnectionLink {
  /** 関係の実体の名前 */
  kind: string;
  /** 接続する要素の ID */
  target: string;
}

/** レベル */
export interface LevelComponent {
  /** 名前 */
  name?: string;
  /** 種類 */
  kind?: string;
  /** 高さ */
  height: Measured;
  /** 基準 */
  datum?: string;
}

/** 区画 */
export interface ZoneComponent {
  /** 区画の種類 */
  kind?: string;
  /** 構成する要素の ID */
  members: string[];
}

/** 表示のスタイル */
export interface StyleComponent {
  /** 面の色の RGB（0 から 1） */
  surface_color?: number[];
  /** 透明度（0 から 1） */
  transparency?: number;
  /** 線の色の RGB（0 から 1） */
  curve_color?: number[];
  /** 提示のレイヤの名前 */
  layers: string[];
}

/** 索引から求める関係。要素の ID の列 */
export interface RelationsComponent {
  /** 子（集約・入れ子・包含） */
  children: string[];
  /** 参照する要素 */
  referenced: string[];
  /** 型の実例 */
  instances: string[];
  /** 開口 */
  openings: string[];
  /** 開口を埋める要素 */
  fillings: string[];
  /** グループ・システム・区画の構成員 */
  members: string[];
}

/** 親との関係の種類。集約・入れ子・包含 */
export type ParentKind =
  | "aggregates"
  | "nests"
  | "contained"
  | (string & {});

/** 値の種類 */
export type BuildingValueKind =
  | "real"
  | "integer"
  | "text"
  | "boolean"
  | "logical"
  | "enumeration"
  | "element"
  | "list"
  | (string & {});

/** 数量の種類 */
export type QuantityKind =
  | "length"
  | "area"
  | "volume"
  | "count"
  | "weight"
  | "time"
  | (string & {});

/** 材料の組み方。単一・層・断面・構成・一覧 */
export type MaterialKind =
  | "single"
  | "layers"
  | "profiles"
  | "constituents"
  | "list"
  | (string & {});

/** 仕様の結果。unknown は確かめられない facet があった */
export type IdsStatus =
  | "passed"
  | "failed"
  | "unknown"
  | (string & {});

/** 開いた IFC に、変更の一覧を当てて書き戻す（決定 0207・0244）。要素は、building_elements が返す ID とハッシュで指す。どれか 1 つでも当てられなければ、何も変えない。当てたら、文書を書き戻したものに替え、書き戻したファイル（ifcZIP で開いたものは ifcZIP）を blobs の file で返す。名前を挙げないインスタンスは、元のバイト列のまま書く。マイナーバージョン 58 から */
export interface BuildingApplyRequest extends RequestCommon {
  /** op の名前 */
  op: "building_apply";
  /** 文書の名前。open で IFC を開いたもの */
  doc: string;
  /** 読んだときの文書のハッシュ（building の hash）。書けば、今の文書と同じときだけ当てる */
  hash?: string;
  /** 変更。並べた順に当てる */
  edits: BuildingEdit[];
}

/** 建物の要素 1 つへの変更。kind の値で形が決まる。add_space・add_element・remove・place・contain・type・void・fill はマイナーバージョン 96 から、add_wall はマイナーバージョン 97 から、add_slab・add_column・add_beam・add_opening・add_door・add_window はマイナーバージョン 98 から */
export type BuildingEdit =
  | BuildingPropertyEdit
  | BuildingAttributeEdit
  | BuildingAddSpaceEdit
  | BuildingAddElementEdit
  | BuildingRemoveEdit
  | BuildingPlaceEdit
  | BuildingContainEdit
  | BuildingTypeEdit
  | BuildingVoidEdit
  | BuildingFillEdit
  | BuildingAddWallEdit
  | BuildingAddSlabEdit
  | BuildingAddColumnEdit
  | BuildingAddBeamEdit
  | BuildingAddOpeningEdit
  | BuildingAddDoorEdit
  | BuildingAddWindowEdit
  | BuildingAddGridEdit
  | BuildingElevationEdit
  | BuildingWallShapeEdit
  | BuildingOpeningShapeEdit
  | BuildingAddTypeEdit
  | BuildingQuantityEdit
  | BuildingAddUnitEdit
  | BuildingMaterialEdit
  | BuildingShapeEdit;

/** 要素のプロパティのセットの、プロパティ（IfcPropertySingleValue）の値を変える。セットかプロパティがなければ足す。ほかの要素と共有するセットは、写しを作って、この要素だけに付け替える。型の要素では、型のセット（HasPropertySets）を変える */
export interface BuildingPropertyEdit {
  /** 変更の種類 */
  kind: "property";
  /** 変える要素の ID。building_elements が返したもの */
  id: string;
  /** 読んだときの要素のハッシュ。building_elements が返したもの */
  hash: string;
  /** プロパティのセットの名前（Pset_WallCommon など） */
  set: string;
  /** プロパティの名前 */
  name: string;
  /** 値。type_name は要る。kind は real・integer・text・boolean・logical のどれか */
  value: BuildingValue;
}

/** 要素（IfcRoot）の名前か説明を変える */
export interface BuildingAttributeEdit {
  /** 変更の種類 */
  kind: "attribute";
  /** 変える要素の ID。building_elements が返したもの */
  id: string;
  /** 読んだときの要素のハッシュ。building_elements が返したもの */
  hash: string;
  /** 変える属性 */
  attribute: BuildingAttribute;
  /** 値。書かなければ、値をなくす */
  value?: string;
}

/** 変えられる IfcRoot の属性。name は Name、description は Description */
export type BuildingAttribute =
  | "name"
  | "description"
  | (string & {});

/** 変更が指す要素。id と hash を書くか、added だけを書く */
export interface BuildingRef {
  /** 要素の ID。building_elements が返したもの */
  id?: string;
  /** 読んだときの要素のハッシュ。building_elements が返したもの */
  hash?: string;
  /** 同じ要求の edits の、前にある要素を足す変更（add_ で始まる種類）の位置（0 から）。その変更で足した要素を指す */
  added?: number;
}

/** 要素の配置（IfcLocalPlacement）。relative_to の要素の配置からの相対で、書かなければプロジェクトの空間に置く */
export interface BuildingPlacementChange {
  /** 配置の親の要素 */
  relative_to?: BuildingRef;
  /** 局所の変換。3 行 4 列（回転と移動。building_elements の placement の world と同じ形）。回転は正規直交で行列式が 1、移動は文書の長さの単位 */
  matrix: number[][];
}

/** 足す空間の種類。site は IfcSite、building は IfcBuilding、storey は IfcBuildingStorey */
export type BuildingSpaceKind =
  | "site"
  | "building"
  | "storey"
  | (string & {});

/** 敷地・建物・階を足し、IfcRelAggregates で親に結ぶ。結果の id は足した空間の ID。マイナーバージョン 96 から */
export interface BuildingAddSpaceEdit {
  /** 変更の種類 */
  kind: "add_space";
  /** 空間の種類 */
  space: BuildingSpaceKind;
  /** 親。敷地はプロジェクトか敷地、建物はプロジェクト・敷地・建物、階は建物か階。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  parent: BuildingRef;
  /** 名前 */
  name?: string;
  /** 配置。書かなければ、親の配置に重ねる */
  placement?: BuildingPlacementChange;
  /** 高さ。敷地は RefElevation、建物は ElevationOfRefHeight、階は Elevation に書く。文書の長さの単位 */
  elevation?: number;
  /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
  global_id?: string;
}

/** 要素を足し、container があれば IfcRelContainedInSpatialStructure で空間に結ぶ。足せるのは、壁・床・柱・梁・部材・板・被覆・手すり・屋根・階段・斜路・基礎・杭・扉・窓・開口・代理要素（IfcBuildingElementProxy）。結果の id は足した要素の ID。マイナーバージョン 96 から */
export interface BuildingAddElementEdit {
  /** 変更の種類 */
  kind: "add_element";
  /** IFC の実体の名前（IfcWall など）。文書のバージョンにあるもの */
  class: string;
  /** PredefinedType の列挙の値（SOLIDWALL など）。バージョンが持たない実体では書けない */
  predefined?: string;
  /** 名前 */
  name?: string;
  /** 包含する空間（敷地・建物・階・室）。開口には書けない。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  container?: BuildingRef;
  /** 配置。書かなければ、空間の配置に重ねる（空間もなければ原点） */
  placement?: BuildingPlacementChange;
  /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
  global_id?: string;
}

/** 要素を除く。関係からも外し、空になった関係を除く。壁の開口は一緒に除く。子のある空間と、関係のほかから指される要素は除けない。結果は id を持たない。マイナーバージョン 96 から */
export interface BuildingRemoveEdit {
  /** 変更の種類 */
  kind: "remove";
  /** 除く要素の ID。building_elements が返したもの */
  id: string;
  /** 読んだときの要素のハッシュ。building_elements が返したもの */
  hash: string;
}

/** 要素の配置を置き直す。ほかの要素と共有しない配置はその場で書き換え、共有する配置は新しく作る。配置の親をたどって輪になる配置は断る。マイナーバージョン 96 から */
export interface BuildingPlaceEdit {
  /** 変更の種類 */
  kind: "place";
  /** 置き直す要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  element: BuildingRef;
  /** 新しい配置 */
  placement: BuildingPlacementChange;
}

/** 要素を空間に移す。空間は IfcRelAggregates、要素は IfcRelContainedInSpatialStructure で結び、前の関係から外す。マイナーバージョン 96 から */
export interface BuildingContainEdit {
  /** 変更の種類 */
  kind: "contain";
  /** 移す要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  element: BuildingRef;
  /** 移す先の空間。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  space: BuildingRef;
}

/** 要素の型を IfcRelDefinesByType で付け替える。element_type を書かなければ、型を外す。マイナーバージョン 96 から */
export interface BuildingTypeEdit {
  /** 変更の種類 */
  kind: "type";
  /** 型を変える要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  element: BuildingRef;
  /** 型の要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  element_type?: BuildingRef;
}

/** 開口（IfcOpeningElement）を要素に IfcRelVoidsElement で結ぶ。1 つの開口は 1 つの要素だけに結ぶ。マイナーバージョン 96 から */
export interface BuildingVoidEdit {
  /** 変更の種類 */
  kind: "void";
  /** 開口を持つ要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  host: BuildingRef;
  /** 開口。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  opening: BuildingRef;
}

/** 材料の層 */
export interface BuildingWallLayer {
  /** 材料の名前（IfcMaterial の Name）。同じ要素の中で同じ名前の層は、同じ材料を指す */
  material: string;
  /** 層の厚さ。文書の長さの単位で、正の値 */
  thickness: number;
}

/** 芯の 2 点・高さ・材料の層か型で壁を足し、空間に IfcRelContainedInSpatialStructure で結ぶ。配置（芯の始点を原点、芯の向きを x 軸）・Axis と Body の表現・IfcMaterialLayerSetUsage はコアが書く。layers を省けば element_type の IfcMaterialLayerSet を使う。IFC2X3 は IfcWallStandardCase、IFC4 と IFC4X3 は IfcWall。結果の id は足した壁の ID。マイナーバージョン 97 から（element_type は 110 から） */
export interface BuildingAddWallEdit {
  /** 変更の種類 */
  kind: "add_wall";
  /** 所属する空間（階など）。壁はこの空間の配置からの相対に置く。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  storey: BuildingRef;
  /** 芯の始点。空間の配置の [x, y] で、文書の長さの単位 */
  start: number[];
  /** 芯の終点。始点と違う [x, y] */
  end: number[];
  /** 高さ。文書の長さの単位で、正の値 */
  height: number;
  /** 材料の層。始点から終点を見て、芯の右から左へ並べる。省くか空なら element_type の材料の層を使う */
  layers?: BuildingWallLayer[];
  /** 芯から最初の層の面までのずれ（OffsetFromReferenceLine、左が正）。書かなければ厚さの合計の半分を負にして、芯を厚さの中央にする */
  offset?: number;
  /** 結ぶ壁の型（IfcWallType）。マイナーバージョン 110 から */
  element_type?: BuildingRef;
  /** 名前 */
  name?: string;
  /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
  global_id?: string;
}

/** 矩形の断面 */
export interface BuildingSection {
  /** 幅。文書の長さの単位で、正の値 */
  width: number;
  /** せい。文書の長さの単位で、正の値 */
  depth: number;
}

/** 外形・材料の層か型で床を足し、空間に包含で結ぶ。上の面を配置の原点にし、層の厚さの合計だけ下へ押し出す Body と、IfcSlab（型が PredefinedType を持たなければ FLOOR）、IfcMaterialLayerSetUsage（AXIS3・NEGATIVE）をコアが書く。layers を省けば element_type の IfcMaterialLayerSet を使う。結果の id は足した床の ID。マイナーバージョン 98 から（element_type は 110 から） */
export interface BuildingAddSlabEdit {
  /** 変更の種類 */
  kind: "add_slab";
  /** 所属する空間（階など）。床はこの空間の配置からの相対に置く。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  storey: BuildingRef;
  /** 外形の頂点。空間の配置の [x, y] の並びで、3 つ以上。最後の点が最初の点と同じなら、その点は除く */
  outline: number[][];
  /** 材料の層。上から下へ並べる。省くか空なら element_type の材料の層を使う */
  layers?: BuildingWallLayer[];
  /** 上の面の高さ（空間の配置の z）。書かなければ 0 */
  elevation?: number;
  /** 結ぶ床の型（IfcSlabType）。マイナーバージョン 110 から */
  element_type?: BuildingRef;
  /** 名前 */
  name?: string;
  /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
  global_id?: string;
}

/** 位置・高さ・矩形の断面で柱を足し、空間に包含で結ぶ。断面の中心を配置の原点にして上へ押し出す Body と IfcColumn をコアが書く。結果の id は足した柱の ID。マイナーバージョン 98 から（element_type は 110 から） */
export interface BuildingAddColumnEdit {
  /** 変更の種類 */
  kind: "add_column";
  /** 所属する空間（階など）。柱はこの空間の配置からの相対に置く。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  storey: BuildingRef;
  /** 断面の中心。空間の配置の [x, y] */
  position: number[];
  /** 柱の脚の高さ（空間の配置の z）。書かなければ 0 */
  base?: number;
  /** 高さ。文書の長さの単位で、正の値 */
  height: number;
  /** 断面。幅は柱の x 軸、せいは y 軸の向き */
  section: BuildingSection;
  /** 柱の x 軸の向き。空間の配置の [x, y]。書かなければ空間の x 軸 */
  direction?: number[];
  /** 材料の名前（IfcMaterial の Name）。書けば IfcRelAssociatesMaterial で結ぶ */
  material?: string;
  /** 結ぶ柱の型（IfcColumnType）。マイナーバージョン 110 から */
  element_type?: BuildingRef;
  /** 名前 */
  name?: string;
  /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
  global_id?: string;
}

/** 天端の芯の 2 点・矩形の断面で梁を足し、空間に包含で結ぶ。始点を配置の原点、芯の向きを x 軸、水平で芯の左を y 軸にし、断面を芯に沿って押し出す Body と IfcBeam をコアが書く。鉛直の芯は断る。結果の id は足した梁の ID。マイナーバージョン 98 から（element_type は 110 から） */
export interface BuildingAddBeamEdit {
  /** 変更の種類 */
  kind: "add_beam";
  /** 所属する空間（階など）。梁はこの空間の配置からの相対に置く。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  storey: BuildingRef;
  /** 天端の芯の始点。空間の配置の [x, y, z] */
  start: number[];
  /** 天端の芯の終点。始点と x か y が違う [x, y, z] */
  end: number[];
  /** 断面。幅は芯の左右、せいは天端から下へ */
  section: BuildingSection;
  /** 材料の名前（IfcMaterial の Name）。書けば IfcRelAssociatesMaterial で結ぶ */
  material?: string;
  /** 結ぶ梁の型（IfcBeamType）。マイナーバージョン 110 から */
  element_type?: BuildingRef;
  /** 名前 */
  name?: string;
  /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
  global_id?: string;
}

/** 壁の芯に沿う位置・下端・矩形の大きさで開口を足し、IfcRelVoidsElement で壁に穴をあける。開口は壁の配置からの相対に置き、壁の材料の層の使い方（AXIS2）の厚さだけ押し出す Body と IfcOpeningElement をコアが書く。空間には所属させない。層の使い方を持たない要素は断る。結果の id は足した開口の ID。マイナーバージョン 98 から */
export interface BuildingAddOpeningEdit {
  /** 変更の種類 */
  kind: "add_opening";
  /** 穴をあける壁。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  host: BuildingRef;
  /** 壁の配置の x 軸に沿う、壁の原点から開口の端までの距離 */
  distance: number;
  /** 壁の下端から開口の下端までの高さ */
  sill: number;
  /** 幅。文書の長さの単位で、正の値 */
  width: number;
  /** 高さ。文書の長さの単位で、正の値 */
  height: number;
  /** 名前 */
  name?: string;
  /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
  global_id?: string;
}

/** 開口を扉で埋める。扉は開口の配置に置き、壁の層の中央に厚さの 4 分の 1 の板を押し出す Body と、IfcDoor（IFC4 と IFC4X3 で型が PredefinedType を持たなければ DOOR）を IfcRelFillsElement で開口に、包含で壁と同じ空間に結ぶ。もう埋まった開口は断る。結果の id は足した扉の ID。マイナーバージョン 98 から（Body と element_type は 110 から） */
export interface BuildingAddDoorEdit {
  /** 変更の種類 */
  kind: "add_door";
  /** 埋める開口（IfcOpeningElement）。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  opening: BuildingRef;
  /** 全体の幅（OverallWidth）。文書の長さの単位で、正の値。書かなければ Body は開口の幅を使う */
  width?: number;
  /** 全体の高さ（OverallHeight）。文書の長さの単位で、正の値。書かなければ Body は開口の高さを使う */
  height?: number;
  /** 結ぶ扉の型（IFC4 からの IfcDoorType、IFC2X3 の IfcDoorStyle）。マイナーバージョン 110 から */
  element_type?: BuildingRef;
  /** 名前 */
  name?: string;
  /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
  global_id?: string;
}

/** 開口を窓で埋める。窓は開口の配置に置き、壁の層の中央に厚さの 4 分の 1 の板を押し出す Body と、IfcWindow（IFC4 と IFC4X3 で型が PredefinedType を持たなければ WINDOW）を IfcRelFillsElement で開口に、包含で壁と同じ空間に結ぶ。もう埋まった開口は断る。結果の id は足した窓の ID。マイナーバージョン 98 から（Body と element_type は 110 から） */
export interface BuildingAddWindowEdit {
  /** 変更の種類 */
  kind: "add_window";
  /** 埋める開口（IfcOpeningElement）。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  opening: BuildingRef;
  /** 全体の幅（OverallWidth）。文書の長さの単位で、正の値。書かなければ Body は開口の幅を使う */
  width?: number;
  /** 全体の高さ（OverallHeight）。文書の長さの単位で、正の値。書かなければ Body は開口の高さを使う */
  height?: number;
  /** 結ぶ窓の型（IFC4 からの IfcWindowType、IFC2X3 の IfcWindowStyle）。マイナーバージョン 110 から */
  element_type?: BuildingRef;
  /** 名前 */
  name?: string;
  /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
  global_id?: string;
}

/** 通り芯の軸。2 点の折れ線の IfcGridAxis に書く。マイナーバージョン 101 から */
export interface BuildingGridAxis {
  /** 軸の名前（AxisTag）。同じ通り芯の中で重ならない */
  tag: string;
  /** 始点。通り芯の配置の [x, y] */
  start: number[];
  /** 終点。始点と違う [x, y] */
  end: number[];
}

/** U と V の軸で通り芯（IfcGrid）を足し、空間に包含で結ぶ。通り芯は空間の配置からの相対に置く。U か V が空・同じ名前の軸・始点と終点が同じ軸は断る。結果の id は足した通り芯の ID。マイナーバージョン 101 から */
export interface BuildingAddGridEdit {
  /** 変更の種類 */
  kind: "add_grid";
  /** 所属する空間（階など）。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  storey: BuildingRef;
  /** U の軸。1 つ以上 */
  u: BuildingGridAxis[];
  /** V の軸。1 つ以上 */
  v: BuildingGridAxis[];
  /** 高さ（空間の配置の z）。書かなければ 0 */
  elevation?: number;
  /** 名前 */
  name?: string;
  /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
  global_id?: string;
}

/** 階の高さ（IfcBuildingStorey の Elevation）を直し、階の配置の z を高さの差だけ動かす。今の高さがなければ、配置の z を今の高さとみなす。階に属する要素は配置の相対で付いてくる。結果の id は直した階の ID。マイナーバージョン 103 から */
export interface BuildingElevationEdit {
  /** 変更の種類 */
  kind: "elevation";
  /** 直す階。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  storey: BuildingRef;
  /** 新しい高さ。文書の長さの単位 */
  elevation: number;
}

/** 壁の芯・高さ・材料の層か型を、add_wall と同じ値で直す。配置・表現・材料の層の使い方を書き直し、同じ名前の層は元の IfcMaterial を使う。開口と建具は壁の配置からの相対のまま付いてきて、開口と建具の Body の押し出しを新しい層の範囲に合わせる。合わせられない開口があれば断る。結果の id は直した壁の ID。マイナーバージョン 103 から（element_type は 110 から） */
export interface BuildingWallShapeEdit {
  /** 変更の種類 */
  kind: "wall_shape";
  /** 直す壁（IfcWall か IfcWallStandardCase）。材料の層の使い方（AXIS2）を持つもの。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  wall: BuildingRef;
  /** 芯の始点。壁の配置の親の配置の [x, y] */
  start: number[];
  /** 芯の終点。始点と違う [x, y] */
  end: number[];
  /** 高さ。文書の長さの単位で、正の値 */
  height: number;
  /** 材料の層。始点から終点を見て、芯の右から左へ並べる。省くか空なら element_type（なければ今の壁の型）の材料の層を使う */
  layers?: BuildingWallLayer[];
  /** 芯から最初の層の面までのずれ（左が正）。書かなければ厚さの合計の半分を負にして、芯を壁の厚さの中央にする */
  offset?: number;
  /** 付け替える壁の型（IfcWallType）。マイナーバージョン 110 から */
  element_type?: BuildingRef;
}

/** 開口の位置と大きさを、add_opening と同じ値で直す。配置と Body を書き直し、埋める扉と窓の Body と全体の高さ・幅（OverallHeight・OverallWidth）を合わせる。結果の id は直した開口の ID。マイナーバージョン 103 から */
export interface BuildingOpeningShapeEdit {
  /** 変更の種類 */
  kind: "opening_shape";
  /** 直す開口（IfcOpeningElement）。材料の層の使い方を持つ要素に穴をあけるもの。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  opening: BuildingRef;
  /** 穴をあけた要素の配置の x 軸に沿う、要素の原点から開口の端までの距離 */
  distance: number;
  /** 要素の下端から開口の下端までの高さ */
  sill: number;
  /** 幅。文書の長さの単位で、正の値 */
  width: number;
  /** 高さ。文書の長さの単位で、正の値 */
  height: number;
}

/** 型を足す。配置と表現は持たず、要素とは type で結ぶ。足せるのは、壁・床・柱・梁・部材・板・被覆・手すり・代理要素の型と、IFC4 からの屋根・階段・斜路・基礎・杭・扉・窓の型。PredefinedType を書かなければ NOTDEFINED を書き、扉と窓の型の OperationType・PartitioningType も NOTDEFINED にする。結果の id は足した型の ID。マイナーバージョン 106 から */
export interface BuildingAddTypeEdit {
  /** 変更の種類 */
  kind: "add_type";
  /** IFC の型の実体の名前（IfcWallType など）。文書のバージョンにあるもの */
  class: string;
  /** PredefinedType の列挙の値（SOLIDWALL など） */
  predefined?: string;
  /** 利用者が決めた種類（ElementType） */
  element_type?: string;
  /** 名前 */
  name?: string;
  /** GlobalId（22 文字）。書かなければ、文書のハッシュと変更の位置から決める */
  global_id?: string;
}

/** 要素の数量のセット（IfcElementQuantity）の数量の値を変える。セットか数量がなければ足す。ほかの要素と共有するセットは、写しを作って、この要素だけに付け替える。型の要素では、型のセット（HasPropertySets）を変える。単位は書かず、文書の単位の割り当てに従う。結果の id は要素の ID。マイナーバージョン 106 から */
export interface BuildingQuantityEdit {
  /** 変更の種類 */
  kind: "quantity";
  /** 変える要素の ID。building_elements が返したもの */
  id: string;
  /** 読んだときの要素のハッシュ。building_elements が返したもの */
  hash: string;
  /** 数量のセットの名前（Qto_WallBaseQuantities など） */
  set: string;
  /** セットを足すときの測り方（MethodOfMeasurement） */
  method?: string;
  /** 数量の名前（Length など） */
  name: string;
  /** 数量の種類。IfcQuantityLength・IfcQuantityArea・IfcQuantityVolume・IfcQuantityCount・IfcQuantityWeight・IfcQuantityTime のどれを書くか */
  quantity: QuantityKind;
  /** 値。文書の単位で、有限の負でない値。IFC4X3 の個数は整数 */
  value: number;
  /** 式（Formula）。IFC2X3 は持たないので、書けば断る */
  formula?: string;
}

/** プロジェクトの単位の割り当て（IfcUnitAssignment）に SI の単位（IfcSIUnit）を足す。長さと平面角の単位は受けず、同じ種類の単位があれば断る。結果は id を持たない。マイナーバージョン 106 から */
export interface BuildingAddUnitEdit {
  /** 変更の種類 */
  kind: "add_unit";
  /** 単位の種類（IfcUnitEnum の AREAUNIT など） */
  unit: string;
  /** SI の接頭辞（IfcSIPrefix の MILLI など） */
  prefix?: string;
  /** SI の単位の名前（IfcSIUnitName の SQUARE_METRE など）。単位の種類に合うもの */
  name: string;
}

/** 要素か型に材料の構成を IfcRelAssociatesMaterial で結ぶ。結んであった材料は外す。同じ名前の材料（IfcMaterial）は文書のものを使う。結果の id は要素の ID。マイナーバージョン 106 から */
export interface BuildingMaterialEdit {
  /** 変更の種類 */
  kind: "material";
  /** 材料を結ぶ要素か型。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  element: BuildingRef;
  /** 材料の構成 */
  material: BuildingMaterialChange;
}

/** 結ぶ材料の構成。kind に合うフィールドだけを書く。single は name、list は names、layers は layers と usage、constituents は constituents */
export interface BuildingMaterialChange {
  /** 構成の種類 */
  kind: BuildingMaterialChangeKind;
  /** 単一の材料の名前 */
  name?: string;
  /** 材料の並びの名前。1 つ以上 */
  names?: string[];
  /** 材料の層。1 つ以上 */
  layers?: BuildingMaterialLayer[];
  /** 層の使い方（IfcMaterialLayerSetUsage）。書かなければ、層の組（IfcMaterialLayerSet）をそのまま結ぶ */
  usage?: BuildingLayerUsage;
  /** 構成要素。1 つ以上 */
  constituents?: BuildingMaterialConstituent[];
}

/** 結ぶ材料の構成の種類。single は IfcMaterial、list は IfcMaterialList（IFC2X3 だけ。IFC4 からは非推奨なので断る）、layers は IfcMaterialLayerSet、constituents は IfcMaterialConstituentSet（IFC4 から） */
export type BuildingMaterialChangeKind =
  | "single"
  | "list"
  | "layers"
  | "constituents"
  | (string & {});

/** 材料の層 */
export interface BuildingMaterialLayer {
  /** 材料の名前。書かなければ、材料のない層（空気層など） */
  material?: string;
  /** 層の厚さ。文書の長さの単位で、IFC2X3 は正、IFC4 からは負でない値 */
  thickness: number;
  /** 層の名前。IFC2X3 は持たないので、書けば断る */
  name?: string;
}

/** 材料の層の使い方 */
export interface BuildingLayerUsage {
  /** 層を重ねる向き */
  direction: BuildingLayerDirection;
  /** true なら負の向きに重ねる（NEGATIVE）。書かなければ正の向き */
  negative?: boolean;
  /** 基準線からのずれ。文書の長さの単位 */
  offset: number;
}

/** 層を重ねる向き（IfcLayerSetDirectionEnum）。axis1 は AXIS1、axis2 は AXIS2、axis3 は AXIS3 */
export type BuildingLayerDirection =
  | "axis1"
  | "axis2"
  | "axis3"
  | (string & {});

/** 材料の構成要素 */
export interface BuildingMaterialConstituent {
  /** 材料の名前 */
  material: string;
  /** 構成要素の名前 */
  name?: string;
}

/** 要素の形（Axis と Body の表現）を置き換える。項目は items に並べ、Body に置く項目を body の位置で挙げる。集合演算と写像は、items の前にある項目を位置で指し、同じ項目を何度指してもよい（それぞれに写して書く）。表現の種類（SweptSolid・AdvancedSweptSolid・Brep・SolidModel・Tessellation・Clipping・CSG・MappedRepresentation）はコアが決め、決まらない組み合わせ・表現に直接置く半空間・16 段を超える入れ子・写して 10,000 項目を超える Body は断る。使われなくなった元の表現は除く。要素は配置を持つこと。結果の id は要素の ID。マイナーバージョン 107 から */
export interface BuildingShapeEdit {
  /** 変更の種類 */
  kind: "shape";
  /** 形を置き換える要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  element: BuildingRef;
  /** 芯の線（Axis の IfcPolyline）。要素の配置の [x, y] を 2 点以上。書かなければ Axis を書かない */
  axis?: number[][];
  /** 形の項目の表 */
  items: BuildingShapeItem[];
  /** Body の表現に置く項目の、items の位置（0 から）。空なら Body を書かない */
  body: number[];
}

/** 形の項目。kind に合うフィールドだけを書く。extrusion は profile・position・direction・depth、revolution は profile・position・axis・angle、swept_disk は directrix・radius・inner_radius・start・end、faces は points・faces・closed、boolean は operation・first・second、half_space は plane・agreement・box か polygon、mapped は origin・target・members。長さは文書の長さの単位 */
export interface BuildingShapeItem {
  /** 項目の種類 */
  kind: BuildingShapeItemKind;
  /** 押し出す・回す断面 */
  profile?: BuildingShapeProfile;
  /** 押し出し・回転の局所の配置。書かなければ要素の配置のまま */
  position?: BuildingAxis3;
  /** 局所の押し出す向き [x, y, z]。z は 0 にできない。書かなければ [0, 0, 1] */
  direction?: number[];
  /** 押し出す深さ。正の値 */
  depth?: number;
  /** 断面を回す軸。断面の平面（局所の XY 平面）にある。マイナーバージョン 108 から */
  axis?: BuildingShapeRevolutionAxis;
  /** 回す角度（ラジアン）。0 より大きく 2π 以下。文書の平面角の単位に直して書くので、文書は平面角の単位を持つこと。マイナーバージョン 108 から */
  angle?: number;
  /** 円盤を沿わせる折れ線の [x, y, z] を 2 点以上。続く点は重ならない。マイナーバージョン 108 から */
  directrix?: number[][];
  /** 円盤の半径。正の値。マイナーバージョン 108 から */
  radius?: number;
  /** 管の内側の半径。正で radius より小さい。書かなければ中実。マイナーバージョン 108 から */
  inner_radius?: number;
  /** 掃引を始める折れ線のパラメーター（1 区間で 1 進む）。書かなければ始点。IFC2X3 では書かなければ 0 を書く。マイナーバージョン 108 から */
  start?: number;
  /** 掃引を終える折れ線のパラメーター。start より大きく区間の数以下。書かなければ終点。IFC2X3 では書かなければ区間の数を書く。マイナーバージョン 108 から */
  end?: number;
  /** 面集合の点 [x, y, z] */
  points?: number[][];
  /** 面集合の面 */
  faces?: BuildingShapeFace[];
  /** true なら閉殻（立体。IfcFacetedBrep）。false か書かなければ開殻の面（IFC2X3 は IfcShellBasedSurfaceModel、IFC4 からは IfcPolygonalFaceSet） */
  closed?: boolean;
  /** 集合演算 */
  operation?: BuildingBooleanOperation;
  /** 集合演算の第 1 の対象。items の前にある項目の位置 */
  first?: number;
  /** 集合演算の第 2 の対象。差では第 1 から取り除く。items の前にある項目の位置 */
  second?: number;
  /** 半空間の基準面の配置。局所の z 軸が面の法線 */
  plane?: BuildingAxis3;
  /** true なら法線と逆の側、false か書かなければ法線の向く側を内部とする */
  agreement?: boolean;
  /** 半空間の計算用の囲みの箱（IfcBoxedHalfSpace）。座標系は IFC2X3 では基準面、IFC4 からは要素 */
  box?: BuildingShapeBox;
  /** 半空間を制限する多角形（IfcPolygonalBoundedHalfSpace） */
  polygon?: BuildingShapePolygon;
  /** 写像元の基準位置。書かなければ原点 */
  origin?: BuildingAxis3;
  /** 写像先の変換 */
  target?: BuildingShapeMapping;
  /** 写像元の表現の項目。items の前にある項目の位置で、1 つ以上 */
  members?: number[];
}

/** 形の項目の種類。extrusion は断面の押し出し（IfcExtrudedAreaSolid）、faces は面集合、boolean は集合演算（IfcBooleanResult。差で第 2 が半空間なら IfcBooleanClippingResult）、half_space は平面の半空間（集合演算の対象にだけ置く）、mapped は写像（IfcMappedItem）。revolution は断面の回転（IfcRevolvedAreaSolid）、swept_disk は円盤の掃引（IfcSweptDiskSolid）で、マイナーバージョン 108 から */
export type BuildingShapeItemKind =
  | "extrusion"
  | "faces"
  | "boolean"
  | "half_space"
  | "mapped"
  | "revolution"
  | "swept_disk"
  | (string & {});

/** 断面を回す軸（IfcAxis1Placement）。断面の平面にある */
export interface BuildingShapeRevolutionAxis {
  /** 軸の通る点 [x, y] */
  location: number[];
  /** 軸の向き [x, y]。0 にできない */
  direction: number[];
}

/** 集合演算。union は和、intersection は積、difference は差 */
export type BuildingBooleanOperation =
  | "union"
  | "intersection"
  | "difference"
  | (string & {});

/** 3 次元の局所の配置 */
export interface BuildingAxis3 {
  /** 原点 [x, y, z] */
  location: number[];
  /** 局所の z 軸 [x, y, z] */
  axis?: number[];
  /** 局所の x 軸の参照方向 [x, y, z] */
  reference?: number[];
}

/** 押し出す断面。rectangle は x と y、circle は radius、polygon は outer と holes を書く */
export interface BuildingShapeProfile {
  /** 断面の種類 */
  kind: BuildingShapeProfileKind;
  /** 断面の名前 */
  name?: string;
  /** 矩形の局所の x の全幅。正の値 */
  x?: number;
  /** 矩形の局所の y の全高。正の値 */
  y?: number;
  /** 円の半径。正の値 */
  radius?: number;
  /** 矩形と円の中心 [x, y]。書かなければ原点 */
  location?: number[];
  /** 矩形と円の局所の x 軸の参照方向 [x, y]。location と一緒に書く */
  reference?: number[];
  /** 多角形の外輪の [x, y] を 3 点以上。始点に戻る点は書かない */
  outer?: number[][];
  /** 多角形の内輪 */
  holes?: number[][][];
}

/** 断面の種類。rectangle は IfcRectangleProfileDef、circle は IfcCircleProfileDef、polygon は IfcArbitraryClosedProfileDef（内輪があれば IfcArbitraryProfileDefWithVoids） */
export type BuildingShapeProfileKind =
  | "rectangle"
  | "circle"
  | "polygon"
  | (string & {});

/** 面集合の面。points の位置（0 から）で外輪と内輪を書く */
export interface BuildingShapeFace {
  /** 外輪の点の位置。3 つ以上 */
  boundary: number[];
  /** 内輪ごとの点の位置 */
  holes?: number[][];
}

/** 囲みの箱 */
export interface BuildingShapeBox {
  /** 箱の隅 [x, y, z] */
  corner: number[];
  /** 各軸の長さ [x, y, z]。正の値 */
  dimensions: number[];
}

/** 半空間を制限する多角形 */
export interface BuildingShapePolygon {
  /** 境界の配置 */
  position: BuildingAxis3;
  /** 境界の局所の XY 平面の [x, y] を 3 点以上。始点に戻る点は書かない */
  boundary: number[][];
}

/** 写像先の変換（IfcCartesianTransformationOperator3D）。scales を書けば軸ごとの尺度（NonUniform） */
export interface BuildingShapeMapping {
  /** 写像先の原点 [x, y, z]。要素の座標系 */
  origin: number[];
  /** x 軸を導く方向 [x, y, z] */
  axis1?: number[];
  /** y 軸を導く方向 [x, y, z] */
  axis2?: number[];
  /** z 軸を定める方向 [x, y, z] */
  axis3?: number[];
  /** 一様な尺度。正の値で、書かなければ 1 */
  scale?: number;
  /** 軸ごとの尺度 [x, y, z]。正の値。scale とは一緒に書けない */
  scales?: number[];
}

/** 扉や窓を開口（IfcOpeningElement）に IfcRelFillsElement で結ぶ。1 つの開口は 1 つの要素だけで埋める。マイナーバージョン 96 から */
export interface BuildingFillEdit {
  /** 変更の種類 */
  kind: "fill";
  /** 開口。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  opening: BuildingRef;
  /** 埋める要素。building_elements が返した ID とハッシュか、同じ要求の前の、要素を足す変更（add_ で始まる種類）の位置で指す */
  filler: BuildingRef;
}

/** 当てた変更の結果。書き戻したファイルは blobs の file で返す */
export interface BuildingApplyResult {
  /** 変更ごとの結果。要求の edits と同じ順 */
  applied: Applied[];
  /** 書き戻した文書のハッシュ。次の building_apply の前提条件に使う */
  hash: string;
}

/** 開いた図面の文書を図面モデル（L2）に変換し、図面モデルのバイナリ（決定 0247）を blob で返す。配置は schema/drawing.toml にあり、元の文書の形式・系統・ハッシュも持つ。プラグインのモジュールが読んだ図面は、これを図面のモジュールの open に渡すと、元の形式とハッシュの読むだけの文書になる。マイナーバージョン 60 から */
export interface LiftRequest extends RequestCommon {
  /** op の名前 */
  op: "lift";
  /** 文書の名前。open で図面を開いたもの */
  doc: string;
}

/** 図面モデルのバイナリの blob の番号 */
export interface LiftResult {
  /** 図面モデルのバイナリの blob の番号（種類は drawing）。zm_take で取り出す */
  blob: number;
}

/** 開いた IFC の建物モデルを、zm_push で渡した IDS で照合する（決定 0217・0219）。確かめられない facet は、指摘と分けて info の指摘で返す。マイナーバージョン 44 から */
export interface IdsCheckRequest extends RequestCommon {
  /** op の名前 */
  op: "ids_check";
  /** 文書の名前。open で IFC を開いたもの */
  doc: string;
  /** IDS の入力の名前（zm_push で渡した .ids） */
  ids: string;
  /** EXPRESS の入力の名前（zm_push で渡した .exp）。渡せば、IFC の属性の全体を EXPRESS の名前で照らす。渡さなければ、建物モデルのコンポーネントにある属性だけを照らす */
  express?: string;
  /** 返す最初の位置。前の応答の next_offset を渡す。書かなければ 0 */
  offset?: number;
  /** 返す数の上限。書かなければ 1000 */
  limit?: number;
}

/** 照合の結果。指摘は offset から limit 個まで */
export interface IdsCheckResult {
  /** IDS の題 */
  title?: string;
  /** 仕様ごとの結果。IDS の順 */
  specifications: IdsSpecification[];
  /** 指摘。仕様の順 */
  findings: IdsFinding[];
  /** 全体の指摘の数 */
  total: number;
  /** 続きの最初の位置。続きがなければ持たない */
  next_offset?: number;
}

/** 仕様の結果 */
export interface IdsSpecification {
  /** 名前 */
  name: string;
  /** 識別子 */
  identifier?: string;
  /** 結果 */
  status: IdsStatus;
  /** 適用の条件に合う要素の数 */
  applicable: number;
  /** 要件を満たさない要素の数 */
  failed: number;
  /** 確かめられなかった要素の数 */
  unsupported: number;
}

/** 指摘。diagnostic は診断と同じ形で、describe で文にできる */
export interface IdsFinding {
  /** 仕様の名前 */
  specification: string;
  /** code・重要度・場所（要素の ID）・値 */
  diagnostic: Diagnostic;
}

/** 開いた IFC を ids_check と同じに照合し、選んだ指摘だけを開いた指摘としてレビューの文書（決定 0218・0219）に足す。足した文書は blobs の file で返す。マイナーバージョン 44 から */
export interface ReviewAdoptIdsRequest extends RequestCommon {
  /** op の名前 */
  op: "review_adopt_ids";
  /** 文書の名前。open で IFC を開いたもの */
  doc: string;
  /** IDS の入力の名前（zm_push で渡した .ids） */
  ids: string;
  /** EXPRESS の入力の名前（zm_push で渡した .exp）。渡せば、IFC の属性の全体を EXPRESS の名前で照らす。渡さなければ、建物モデルのコンポーネントにある属性だけを照らす */
  express?: string;
  /** 足す先のレビューの文書の入力の名前（zm_push で渡した JSON）。書かなければ空の文書に足す */
  review?: string;
  /** 指摘が指す対象の ID。文書になければ、文書の形式とハッシュで足す */
  target: string;
  /** 取り込む指摘の番号の列。ids_check の指摘の並びの順で、0 から数える */
  findings: number[];
}

/** IDS 照合の指摘を取り込んだ結果。足した文書は blobs の file で返す */
export interface ReviewAdoptIdsResult {
  /** 足した指摘の ID。取り込み済みで足さなかった指摘は持たない */
  added: string[];
  /** 足した後の文書の指摘の数 */
  topics: number;
}

/** zm_push で渡した BCF 2.1 か 3.0 の bcfzip を読み、開いた IFC を対象にしたレビューの文書（決定 0214・0220）にする。topic は指摘に、comment はコメントに、viewpoint は 3D の場所に写し、要素の参照のハッシュは建物モデルの要素のハッシュで埋める。文書は blobs の file で返す。マイナーバージョン 45 から */
export interface BcfReadRequest extends RequestCommon {
  /** op の名前 */
  op: "bcf_read";
  /** BCF が指す建物モデルの文書の名前。open で IFC を開いたもの */
  doc: string;
  /** bcfzip の入力の名前（zm_push で渡した .bcf） */
  input: string;
  /** レビューの文書の対象の ID */
  target: string;
  /** 指摘の状態と BCF の TopicStatus の文字列の対応の表。書かなければ Open・Resolved・Closed。読むとき、表にない文字列は open にし、元の文字列を status_label に残す */
  statuses?: BcfStatus[];
  /** 出力するレビュー文書の 3D の場所（カメラの位置・幅と切断面の点）の長さの単位。省略時はメートル（従来互換、カメラの unit は省く）。millimeter・centimeter・meter・inch・foot を指定すると BCF のメートルから換算し、カメラの unit に記録する。unknown は推測せず bcf.unit.unsupported で失敗する。マイナーバージョン 122 から */
  unit?: Unit;
}

/** 状態の対応 */
export interface BcfStatus {
  /** BCF の TopicStatus の文字列 */
  text: string;
  /** 指摘の状態 */
  status: ReviewStatus;
}

/** 指摘の状態（決定 0214） */
export type ReviewStatus =
  | "open"
  | "resolved"
  | "closed"
  | (string & {});

/** 読んだ bcfzip */
export interface BcfReadResult {
  /** BCF のバージョン */
  version: string;
  /** 指摘の数 */
  topics: number;
}

/** zm_push で渡したレビューの文書を、BCF の bcfzip に書く（決定 0214・0220）。バージョンは version で選ぶ（マイナーバージョン 61 から。それまでは 3.0 だけ）。target を対象にした 3D の場所を viewpoint にし、2D の場所と図形は書かずに診断する。original を渡せば、変えていない topic を元のバイト列のまま書き、変えた topic でも写さない要素と知らない要素を保つ。bcfzip は blobs の file で返す。マイナーバージョン 45 から */
export interface BcfWriteRequest extends RequestCommon {
  /** op の名前 */
  op: "bcf_write";
  /** レビューの文書の入力の名前（zm_push で渡した JSON） */
  review: string;
  /** viewpoint にする 3D の場所の対象の ID */
  target: string;
  /** 元の bcfzip の入力の名前（zm_push で渡した .bcf）。書かなければ新しく書く */
  original?: string;
  /** 指摘の状態と BCF の TopicStatus の文字列の対応の表。書かなければ Open・Resolved・Closed。読むとき、表にない文字列は open にし、元の文字列を status_label に残す */
  statuses?: BcfStatus[];
  /** 種類のない指摘に書く TopicType */
  kind?: string;
  /** 作者のない指摘とコメントに書く作者 */
  author?: string;
  /** 日時のない指摘とコメントに書く日時（RFC 3339） */
  date?: string;
  /** 書く BCF のバージョン。2.1 か 3.0。書かなければ、original のバージョンか 3.0。original と違うバージョンでは書かず、bcf.conversion.unsupported で失敗する。ほかの値は call.value.invalid。マイナーバージョン 61 から */
  version?: string;
  /** レビュー文書の 3D の場所（カメラの位置・幅と切断面の点）の長さの単位。省略時はカメラの unit を使い、それもなければメートル（従来互換）。millimeter・centimeter・meter・inch・foot を BCF のメートルへ換算して書く。unknown またはカメラの unit との食い違いは推測せず bcf.unit.unsupported で失敗する。マイナーバージョン 122 から */
  unit?: Unit;
}

/** 書いた bcfzip */
export interface BcfWriteResult {
  /** 書いた指摘の数 */
  topics: number;
}

/** 表の項目（後方互換のために残す未使用の定義。現在は layer_item・line_type_item・dimension_style_item・text_style_item・symbol_definition_item を使う） */
export interface TableItem {
  /** ID。表のレコードがハンドルを持てば layer/h10・line-type/h14、なければ読んだ順の番号（layer/2）。寸法スタイルは dimension-style/h1A か、寸法スタイルの並びの中の順（dimension-style/0）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156） */
  id: string;
  /** 元の名前。翻訳しない */
  name: string;
  /** 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156） */
  hash: string;
}

/** レイヤの表の項目（決定 0162）。マイナーバージョン 22 から、状態とスタイルを持つ */
export interface LayerItem {
  /** ID。表のレコードがハンドルを持てば layer/h10、なければ読んだ順の番号（layer/2）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156） */
  id: string;
  /** 元の名前。翻訳しない */
  name: string;
  /** 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156） */
  hash: string;
  /** ファイルに定義がある。偽なら、要素が名前で指すだけのレイヤで、ほかのフィールドを持たない。マイナーバージョン 22 から */
  defined: boolean;
  /** 表示する。マイナーバージョン 22 から */
  visible?: boolean;
  /** 印刷する。マイナーバージョン 22 から */
  printable?: boolean;
  /** 編集できる。マイナーバージョン 22 から */
  editable?: boolean;
  /** 凍結する。マイナーバージョン 22 から */
  frozen?: boolean;
  /** 色。inherit を持たない。定義が色を持たなければ書かない。マイナーバージョン 22 から */
  color?: ColorChange;
  /** 線種の ID。定義が線種を持たなければ書かない。マイナーバージョン 22 から */
  line_type_id?: string;
  /** 線幅。inherit を持たない。定義が線幅を持たなければ書かない。マイナーバージョン 22 から */
  line_weight?: LineWeightChange;
}

/** 線種の表の項目（決定 0164）。マイナーバージョン 26 から、定義を持つ */
export interface LineTypeItem {
  /** ID。表のレコードがハンドルを持てば line-type/h14、なければ読んだ順の番号（line-type/2）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156） */
  id: string;
  /** 元の名前。翻訳しない */
  name: string;
  /** 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156） */
  hash: string;
  /** ファイルに定義がある。偽なら、要素が名前で指すだけの線種で、ほかのフィールドを持たない。マイナーバージョン 26 から */
  defined: boolean;
  /** 元の説明。マイナーバージョン 26 から */
  description?: string;
  /** 線と間の長さの列。正は線、負は間、0 は点。空なら実線。長さの単位は paper が決める。マイナーバージョン 26 から */
  pattern?: number[];
  /** 列の長さが用紙の mm なら真、文書の単位なら偽。用紙の mm の列は line_type で変えられない。マイナーバージョン 26 から */
  paper?: boolean;
  /** 列の要素に形か文字を添える。添えれば、line_type で列の要素の数を変えられない。マイナーバージョン 26 から */
  marked?: boolean;
  /** 列の要素に添える形と文字（決定 0150・0166）。添えなければ空。マイナーバージョン 28 から */
  marks?: LineTypeMark[];
}

/** 寸法スタイルの表の項目（決定 0165）。マイナーバージョン 27 から、端部記号と大きさを持つ */
export interface DimensionStyleItem {
  /** ID。寸法スタイルのレコードがハンドルを持てば dimension-style/h1A、なければ寸法スタイルの並びの中の順（dimension-style/0）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156） */
  id: string;
  /** 元の名前。翻訳しない */
  name: string;
  /** 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156） */
  hash: string;
  /** 寸法線の 1 本目と 2 本目の補助線の側の端部記号の、ブロックの名前。空の名前は既定の矢印。マイナーバージョン 27 から */
  ends?: string[];
  /** 引出線の端部記号の、ブロックの名前。空の名前は既定の矢印。マイナーバージョン 27 から */
  leader?: string;
  /** 端部記号の大きさ。文書の単位で、scale を掛ける前の値。マイナーバージョン 27 から */
  size?: number;
  /** 端部記号の代わりに描く斜線の大きさ。0 なら斜線を描かない。マイナーバージョン 27 から */
  tick?: number;
  /** 大きさに掛ける倍率。0 はビューの縮尺から決める。マイナーバージョン 27 から */
  scale?: number;
}

/** 線種の列の要素に添える形か文字（決定 0150・0166）。要素の始まりに、線の向きとずれで置く。マイナーバージョン 28 から */
export interface LineTypeMark {
  /** 添える列の要素の番号（pattern の添字） */
  index: number;
  /** 形（shape）か文字（text） */
  kind: LineTypeMarkKind;
  /** 形の形のファイル。元の形式が指す文字スタイルがなければ書かない */
  font?: Font;
  /** 形の番号 */
  number?: number;
  /** 文字の文字列 */
  text?: string;
  /** 文字の文字スタイルの元の名前。元の形式が指す文字スタイルがなければ書かない */
  style?: string;
  /** 文字の文字スタイルの ID。tables の text_styles の ID で、名前で引いたもの（大文字と小文字を区別せず、同じ名前があれば先の項目） */
  style_id?: string;
  /** 文字の高さ。文字スタイルが決まった高さを持てば、それに scale を掛けたもの。持たなければ scale。単位は pattern と同じ */
  height?: number;
  /** 倍率。文字なら、文字スタイルの高さへの倍率 */
  scale: number;
  /** 回転（度、反時計回り） */
  rotation: number;
  /** 回転の基準 */
  rotation_basis: MarkRotation;
  /** 置く位置のずれ（x・y）。線の向きを x とする。単位は pattern と同じ */
  offset: number[];
}

/** 線種に添えるものの種類。shape は形のファイルの形、text は文字 */
export type LineTypeMarkKind =
  | "shape"
  | "text"
  | (string & {});

/** 回転の基準。relative は線の向きから、absolute は文書の x 軸から測る。upright は線の向きから測り、文字が逆さに見えるなら半回転する */
export type MarkRotation =
  | "relative"
  | "absolute"
  | "upright"
  | (string & {});

/** 文字スタイルの表の項目（決定 0158）。フォントと縦書きは、この文字スタイルを指す文字に効く。高さ・幅の倍率・傾き・裏返し・上下反転は、新しく作る文字の既定の値で、今の文字はそれぞれの値を持つ。マイナーバージョン 20 から */
export interface TextStyleItem {
  /** ID。表のレコードがハンドルを持てば text-style/h11、なければ文字スタイルの並びの中の順（text-style/0）。ID が重なれば、2 つ目から /1・/2 を足す。書き戻しても変わらない（決定 0156） */
  id: string;
  /** 元の名前。翻訳しない */
  name: string;
  /** 項目のハッシュ（v2: と 32 桁の 16 進、決定 0156） */
  hash: string;
  /** ファイルに定義がある。偽なら、ほかのフィールドを持たない */
  defined: boolean;
  /** 主のフォント。ファイルが決めていなければ書かない */
  font?: Font;
  /** 大きいフォント（漢字などの形のファイル）。なければ書かない */
  big_font?: Font;
  /** 決まった高さ。文書の単位。決めなければ書かない */
  height?: number;
  /** 幅の倍率 */
  width?: number;
  /** 傾き（度） */
  oblique?: number;
  /** 左右を裏返す */
  backward?: boolean;
  /** 上下を反転する */
  upside_down?: boolean;
  /** 縦書き */
  vertical?: boolean;
}

/** フォントの指定。取得と字形の評価は使い手が行う */
export interface Font {
  /** 元の名前。形のファイルならファイルの名前、名前で指すフォントなら書体の名前。翻訳しない */
  name: string;
  /** 種類 */
  kind: FontKind;
  /** 太字。名前で指すフォントだけ */
  bold?: boolean;
  /** 斜体。名前で指すフォントだけ */
  italic?: boolean;
  /** 文字集合の番号（128 は Shift_JIS）。名前で指すフォントで、元の形式が決めていれば */
  charset?: number;
  /** ピッチと系統の番号。名前で指すフォントで、元の形式が決めていれば */
  pitch?: number;
}

/** フォントの種類。shape は形のファイル（SHX など）、named は名前で指すフォント（TrueType など） */
export type FontKind =
  | "shape"
  | "named"
  | (string & {});

/** 要素の出所。L1 のレコードの番号かバイト範囲（決定 0008）と、形式が持つキー（決定 0156）。ファイルから読んでいない要素は、レコードの番号もバイト範囲も持たない */
export interface Source {
  /** L1 のレコードの番号 */
  record?: number;
  /** L1 のバイト範囲 */
  bytes?: ByteRange;
  /** AutoCAD の系統のハンドル。大文字の 16 進。書き戻しても変わらない */
  handle?: string;
  /** SXF のインスタンスの番号（#n の n）。10 進の文字列。マイナーバージョン 6 から */
  instance?: string;
}

/** 応答。失敗したときも同じ形で、result を持たない */
export interface Response<R = unknown> {
  /** メッセージのスキーマのメジャーバージョン */
  v: number;
  /** op ごとの結果（<op>_result の形）。失敗したときは持たない */
  result?: R;
  /** 診断。入力の順 */
  diagnostics: Diagnostic[];
  /** バイナリの結果。take で取り出す。次の call で捨てる */
  blobs: Blob[];
}

/** 診断。人向けの文は持たず、文は describe で組み立てる（決定 0009） */
export interface Diagnostic {
  /** 変わらない名前（budget.records.exceeded など）。catalog/codes.toml にある */
  code: string;
  /** 重さ。code ごとに決まる */
  severity: Severity;
  /** 変換の結果の段。code ごとに決まる。変換の結果を表さない code では持たない */
  fidelity?: Fidelity;
  /** まとめた件数 */
  count: number;
  /** 場所。入力の順に先頭の数件 */
  at: Place[];
  /** 仕様の節 */
  cite?: Cite;
  /** 文に差し込む値。名前と型は code ごとに台帳が決める。2^53 − 1 を超える整数は文字列にする */
  params: Record<string, ParamValue>;
}

/** 診断の重さ（決定 0009）。info は何も失っていない、warning は結果を使える、error は失敗した */
export type Severity =
  | "info"
  | "warning"
  | "error"
  | (string & {});

/** 変換の結果の段のうち、`native` 以外のもの（決定 0009） */
export type Fidelity =
  | "equivalent"
  | "approximated"
  | "drawn"
  | "dropped"
  | (string & {});

/** 診断の場所。ID と、L1 のレコード・バイト範囲（決定 0008 の出所） */
export interface Place {
  /** ID */
  id?: string;
  /** L1 のレコードの番号 */
  record?: number;
  /** L1 のバイト範囲 */
  bytes?: ByteRange;
}

/** バイト範囲（start から end の手前まで） */
export interface ByteRange {
  /** 先頭の位置 */
  start: number;
  /** 終わりの位置（含まない） */
  end: number;
}

/** 仕様の節。仕様の本文は写さない */
export interface Cite {
  /** 仕様の一覧での名前 */
  spec: string;
  /** 節 */
  section: string;
}

/** 診断の値。数か文字列 */
export type ParamValue =
  /** 数 */
  | number
  /** 文字列。図面に記録された名前、列挙の値のキー、2^53 − 1 を超える整数 */
  | string;

/** バイナリの結果 */
export interface Blob {
  /** 番号。zm_take に渡す */
  id: number;
  /** 種類 */
  kind: BlobKind;
  /** バイト数 */
  size: number;
}

/** バイナリの結果の種類。file は書き出したファイル、image は描いた画像、scene は 2D のシーン（schema/scene.toml の配置、決定 0137・0172）、scene3d は 3D のシーン（schema/scene3d.toml の配置）、arrow は表（Arrow の IPC ストリーム。ネイティブでは zm_take_arrow でも取り出せる）、drawing は図面モデルのバイナリ（schema/drawing.toml の配置、決定 0247。マイナーバージョン 60 から）、tsv は表（UTF-8 の TSV。1 行目が列のキーで、タブ・改行・バックスラッシュをエスケープする。マイナーバージョン 118 から） */
export type BlobKind =
  | "file"
  | "image"
  | "scene"
  | "arrow"
  | "drawing"
  | "scene3d"
  | "tsv"
  | (string & {});

/** 表形式の結果の返し方。省略または json は応答の JSON に配列で返す。arrow は blobs に kind が arrow の blob（Arrow IPC ストリーム。ネイティブでは zm_take_arrow で C Stream Interface としても取り出せる）を返し、tsv は kind が tsv の UTF-8 の TSV を返す。マイナーバージョン 118 から */
export type TableFormat =
  | "json"
  | "arrow"
  | "tsv"
  | (string & {});

/** tables で format に arrow または tsv を指定したときの、表ごとの blob 番号。layers・line_types・dimension_styles・text_styles・symbols の順に登録する。マイナーバージョン 118 から */
export interface TableBlobs {
  /** レイヤの表の blob 番号 */
  layers: number;
  /** 線種の表の blob 番号 */
  line_types: number;
  /** 寸法スタイルの表の blob 番号 */
  dimension_styles: number;
  /** 文字スタイルの表の blob 番号 */
  text_styles: number;
  /** 記号の定義の表の blob 番号 */
  symbols: number;
}

/** zm_session_new に渡す設定。渡さなければ既定の設定 */
export interface SessionOptions {
  /** メッセージのスキーマのメジャーバージョン。今は 1 */
  v: number;
  /** 実行の形態。書かなければ、ネイティブのライブラリでは `native`、wasm のモジュールでは `wasm`（決定 0013） */
  engine?: Engine;
  /** engine が `process` のときの、子プロセスにする CLI（zumen）の実行ファイルのパス。書かなければ、ライブラリと同じフォルダーの zumen を使う（決定 0013・0200） */
  process_path?: string;
  /** DXF・DWG・JWW の文書エンジンを作るときと変更を当てるときに使うスレッドの数の上限。省略時は 1。結果はスレッドの数に依らず同じ。スレッドを作れない環境（共有メモリのない wasm など）では 1 スレッドで動く。engine が `process` のときは子プロセスに渡さない（子は 1 スレッド）。マイナーバージョン 133 から（docs/live.md） */
  threads?: number;
}

/** 実行の形態（決定 0013）。`native` はプロセスの中でコアを動かす、`process` は子プロセスの CLI に送る、`wasm` は wasm のモジュールで動かす */
export type Engine =
  | "native"
  | "process"
  | "wasm"
  | (string & {});

/** 線形（決定 0230）の上の所を、追加距離か測点の表記から求め、点・方向角・高さ・勾配を返す。線形は、要求に書く（alignment）か、open で開いた J-LandXML・IFC4.3・SIMA の文書（doc）の線形を id で指す。distances・stations・interval の所を、この順に並べて返す。求められない所は、理由を診断して除く。doc を渡せば、文書の線形と地表面の要約も返す。図面・BIM・土木地理・点群のモジュールに置く（決定 0253）。マイナーバージョン 46 から（doc と id はマイナーバージョン 47 から） */
export interface CivilRequest extends RequestCommon {
  /** doc の座標点・高さ基準と、選んだ線形の IP・地盤縦断・片勾配・横断の値を返す。複数の線形があれば id が必要。省略は false。マイナーバージョン 87 から */
  details?: boolean;
  /** op の名前 */
  op: "civil";
  /** 線形。doc と一緒には書かない */
  alignment?: CivilAlignment;
  /** open で開いた J-LandXML・IFC4.3・SIMA の文書の名前。マイナーバージョン 47 から */
  doc?: string;
  /** doc の線形の ID。文書に線形が 1 つなら書かなくてよい。マイナーバージョン 47 から */
  id?: string;
  /** 追加距離（メートル）の列 */
  distances?: number[];
  /** 測点の表記（No.12+5.000・No.12+5・No.12）の列。測点の不連続のために同じ値が何か所にもあれば、最初の所にして診断する */
  stations?: string[];
  /** 線形の初めから終わりまで、この間隔（メートル）ごとの所を足す。終わりの所も足す */
  interval?: number;
  /** 測点の間隔（メートル）。書かなければ 20 */
  pitch?: number;
  /** 測点の表記の端数の小数の桁数。書かなければ 3 */
  digits?: number;
}

/** 線形。点は地図の空間（北と東、メートル）に置き、方向角は北から時計回りのラジアンにする。半径は、右へ曲がるものを正にする（決定 0230） */
export interface CivilAlignment {
  /** 平面線形の区間。線形の初めから順に並べる */
  horizontal: CivilHorizontal[];
  /** 縦断線形の区間。書かなければ高さを返さない */
  vertical?: CivilVertical[];
  /** 線形の初めの測点の値（メートル）。書かなければ 0 */
  start_station?: number;
  /** 測点の不連続。追加距離の順に並べる */
  breaks?: CivilStationBreak[];
}

/** 平面線形の区間 */
export interface CivilHorizontal {
  /** 区間の種類 */
  kind: CivilHorizontalKind;
  /** 初めの点の北（メートル） */
  northing: number;
  /** 初めの点の東（メートル） */
  easting: number;
  /** 初めの方向角（北から時計回りのラジアン） */
  direction: number;
  /** 長さ（メートル） */
  length: number;
  /** 円弧の半径（メートル）。arc に書く */
  radius?: number;
  /** 緩和曲線の初めの半径（メートル）。直線の側は書かない */
  start_radius?: number;
  /** 緩和曲線の終わりの半径（メートル）。直線の側は書かない */
  end_radius?: number;
  /** 緩和曲線の種類。transition に書き、書かなければ clothoid */
  curve?: CivilTransitionCurve;
}

/** 縦断線形の区間 */
export interface CivilVertical {
  /** 区間の種類 */
  kind: CivilVerticalKind;
  /** 初めの追加距離（メートル） */
  start_distance: number;
  /** 初めの高さ（メートル） */
  start_height: number;
  /** 初めの勾配（高さ ÷ 平面の距離） */
  start_gradient: number;
  /** 平面の距離での長さ（メートル） */
  length: number;
  /** 放物線の終わりの勾配。parabola に書く */
  end_gradient?: number;
  /** 円弧の半径（メートル）。上に凸のものを正にする。circular_arc に書く */
  radius?: number;
}

/** 平面線形の区間の種類。直線・円弧・緩和曲線 */
export type CivilHorizontalKind =
  | "line"
  | "arc"
  | "transition"
  | (string & {});

/** 緩和曲線の種類。クロソイド・3 次放物線・サイン半波長逓減曲線・コサイン曲線・ブロス曲線・ヘルマート曲線・ウィーン曲線 */
export type CivilTransitionCurve =
  | "clothoid"
  | "cubic_parabola"
  | "sine_half_wave"
  | "cosine"
  | "bloss"
  | "helmert"
  | "viennese"
  | (string & {});

/** 縦断線形の区間の種類。一定の勾配・2 次放物線・円弧 */
export type CivilVerticalKind =
  | "constant_gradient"
  | "parabola"
  | "circular_arc"
  | (string & {});

/** 測点の不連続 */
export interface CivilStationBreak {
  /** 追加距離（メートル） */
  distance: number;
  /** 戻りの測点の値（不連続の手前から数えた値） */
  back: number;
  /** 進みの測点の値（不連続の先で数え直す値） */
  ahead: number;
}

/** 線形の上の所 */
export interface CivilResult {
  /** details を求めた場合の保持値。マイナーバージョン 87 から */
  details?: CivilDetails;
  /** 平面線形の長さ（メートル） */
  length: number;
  /** 求めた所 */
  positions: CivilPosition[];
  /** 所を求めた doc の線形の ID。マイナーバージョン 47 から */
  alignment?: string;
  /** doc の線形の要約。doc を渡したときに返す。マイナーバージョン 47 から */
  alignments?: CivilAlignmentSummary[];
  /** doc の地表面（TIN）の要約。doc を渡したときに返す。マイナーバージョン 47 から */
  surfaces?: CivilSurfaceSummary[];
  /** doc の水平の座標系の EPSG のコード。分からなければ書かない。マイナーバージョン 47 から */
  crs?: number;
}

/** 土木モデルの保持値。スキーマ 1.87 から */
export interface CivilDetails {
  /** 選んだ線形の値。線形がなければ書かない */
  alignment?: CivilAlignmentValues;
  /** 文書の座標点セット */
  point_sets: CivilPointSet[];
  /** 文書の高さの基準。値は自動で T.P. に直さない */
  height_reference?: CivilHeightReference;
  /** 文書の道路構成情報（Roadways の Roadway）。なければ書かない。マイナーバージョン 118 から */
  roadways?: CivilRoadway[];
}

/** 道路の構成情報。マイナーバージョン 118 から */
export interface CivilRoadway {
  /** 元の名前 */
  name?: string;
  /** 注記 */
  description?: string;
  /** 参照する線形の ID。元の順序を保つ */
  alignment_refs: string[];
  /** 開始測点（メートル、元の測点の値） */
  start_station?: number;
  /** 終了測点（メートル、元の測点の値） */
  end_station?: number;
  /** 設計速度の区間 */
  design_speeds: CivilDesignSpeed[];
  /** 元の位置 */
  source: Source;
}

/** 道路の設計速度区間。マイナーバージョン 118 から */
export interface CivilDesignSpeed {
  /** 開始測点（メートル、元の測点の値） */
  start_station?: number;
  /** 終了測点（メートル、元の測点の値） */
  end_station?: number;
  /** 設計速度（km/h） */
  speed: number;
  /** 注記 */
  description?: string;
  /** 元の位置 */
  source: Source;
}

/** 元の高さの基準 */
export interface CivilHeightReference {
  /** 元の基準名 */
  name?: string;
  /** 元の高さに足すと T.P. の高さになる差（メートル）。不明なら書かない */
  tokyo_bay_offset?: number;
  /** 元の位置 */
  source: Source;
}

/** 線形の付随する値。元の順序を保つ */
export interface CivilAlignmentValues {
  /** 同じ名前の縦断が複数あり、名前で参照先を一意に定められない */
  vertical_name_ambiguous: boolean;
  /** 選んだ線形の ID */
  id: string;
  /** 保持した縦断線形の元の名前 */
  vertical_name?: string;
  /** IP の列。始点・終点を含む */
  intersection_points: CivilSurveyPoint[];
  /** 地盤の縦断の折れ線 */
  ground_profiles: CivilGroundProfile[];
  /** 片勾配とカントの区間 */
  cant: CivilCant[];
  /** 横断の線と点 */
  cross_sections: CivilCrossSection[];
}

/** IP・基準点などの座標点 */
export interface CivilSurveyPoint {
  /** 元の名前。永続 ID と同一視しない */
  name?: string;
  /** 注記 */
  description?: string;
  /** 北の座標（メートル） */
  northing: number;
  /** 東の座標（メートル） */
  easting: number;
  /** 文書の基準での標高（メートル）。省略は 0 にしない */
  height?: number;
  /** 基準点・水準点の種類 */
  class?: string;
  /** 元の位置 */
  source: Source;
}

/** 元の順序を持つ座標点セット */
export interface CivilPointSet {
  /** 元の名前 */
  name?: string;
  /** 注記 */
  description?: string;
  /** 点 */
  points: CivilSurveyPoint[];
  /** 元の位置 */
  source: Source;
}

/** 地盤の縦断線 */
export interface CivilGroundProfile {
  /** 元の名前 */
  name?: string;
  /** 注記 */
  description?: string;
  /** 追加距離と高さ */
  points: CivilProfilePoint[];
  /** 元の位置 */
  source: Source;
}

/** 地盤縦断の点 */
export interface CivilProfilePoint {
  /** 線形の初めからの追加距離（メートル） */
  distance: number;
  /** 文書の基準での標高（メートル） */
  height: number;
}

/** 片勾配またはカントの区間 */
export interface CivilCant {
  /** 初めの追加距離（メートル） */
  start_distance: number;
  /** 区間の長さ（メートル） */
  length: number;
  /** superelevation は道路の左右の勾配（%）、rail は鉄道の左右の高さの差（mm） */
  kind: string;
  /** 初めの左と右 */
  start: number[];
  /** 終わりの左と右 */
  end: number[];
  /** 鉄道の軌間（mm）。不明なら書かない */
  gauge?: number;
  /** 変わり方。元の値 */
  transition?: string;
  /** 元の位置 */
  source: Source;
}

/** 横断 */
export interface CivilCrossSection {
  /** 追加距離（メートル） */
  distance: number;
  /** 名前 */
  name?: string;
  /** 参照する縦断線形の元の名前 */
  profile?: string;
  /** 横断の線 */
  lines: CivilCrossSectionLine[];
  /** 元の位置 */
  source: Source;
}

/** 横断の線。点の元の値を保つ */
export interface CivilCrossSectionLine {
  /** 名前 */
  name?: string;
  /** 注記 */
  description?: string;
  /** 幅員中心から見た側。元の値。離れの符号は変えない */
  side?: string;
  /** existing、design または元の値 */
  role: string;
  /** elevation は文書の標高、formation_offset はその所の計画高からの差 */
  height_reference: string;
  /** 離れと元の高さ */
  points: CivilCrossSectionPoint[];
  /** 元の位置 */
  source: Source;
}

/** 横断の点 */
export interface CivilCrossSectionPoint {
  /** 中心線からの離れ（右を正、メートル） */
  offset: number;
  /** 線の height_reference に従う高さ（メートル） */
  height: number;
}

/** 線形の要約 */
export interface CivilAlignmentSummary {
  /** 線形の ID */
  id: string;
  /** 名前 */
  name?: string;
  /** 平面線形の長さ（メートル） */
  length: number;
  /** 線形の初めの測点の値（メートル） */
  start_station: number;
  /** 平面線形の区間の数 */
  horizontal: number;
  /** 縦断線形の区間の数 */
  vertical: number;
  /** 測点の不連続の数 */
  breaks: number;
  /** 横断の数 */
  cross_sections: number;
}

/** 地表面（TIN）の要約 */
export interface CivilSurfaceSummary {
  /** 地表面の ID */
  id: string;
  /** 名前 */
  name?: string;
  /** 役割。existing（現況）・design（計画）か、元の形式の値 */
  role: string;
  /** 点の数 */
  points: number;
  /** 三角形の数 */
  triangles: number;
}

/** 線形の上の 1 つの所 */
export interface CivilPosition {
  /** 追加距離（メートル） */
  distance: number;
  /** 測点の値（メートル） */
  station: number;
  /** 測点の表記。表記にできなければ書かない */
  label?: string;
  /** 点の北（メートル） */
  northing: number;
  /** 点の東（メートル） */
  easting: number;
  /** 接線の方向角（北から時計回りのラジアン） */
  direction: number;
  /** 縦断線形の高さ（メートル）。求められなければ書かない */
  height?: number;
  /** 縦断線形の勾配。高さと同じく、求められなければ書かない */
  gradient?: number;
}

/** open で開いた点群（LAS・LAZ・PLY・XYZ・E57・GeoTIFF の DEM）の要約と、条件に合う点を返す。点は八分木の浅い段のノードから順に選ぶ（決定 0232）。点群のモジュールに置く（決定 0253）。マイナーバージョン 48 から */
export interface PointcloudRequest extends RequestCommon {
  /** op の名前 */
  op: "pointcloud";
  /** open で開いた点群の文書の名前 */
  doc: string;
  /** 点を選ぶ範囲。書かなければ全体 */
  region?: PointcloudBox;
  /** 許容差（点の間隔、メートル）。これより細かい段の点を選ばない。書かなければすべての段 */
  tolerance?: number;
  /** 返す点の数の上限。書かなければ点を返さず、要約だけを返す */
  limit?: number;
  /** 選んだ点の返し方。省略または json は従来どおり selected の配列に返す。arrow または tsv を指定すると選んだ点の列は blobs に表の blob として登録し、blob に番号を返す（limit を書いたときの selected には空の positions と truncated・level を返す）。マイナーバージョン 118 から */
  format?: TableFormat;
}

/** 地図の空間の箱。北・東・標高（メートル）の最小と最大 */
export interface PointcloudBox {
  /** 最小の北・東・標高 */
  min: number[];
  /** 最大の北・東・標高 */
  max: number[];
}

/** 点群の要約と、選んだ点 */
export interface PointcloudResult {
  /** 点の数 */
  points: number;
  /** 点の範囲。点がなければ書かない */
  bounds?: PointcloudBox;
  /** 水平の座標系の EPSG のコード。分からなければ書かない */
  crs?: number;
  /** 高さの座標系の EPSG のコード。分からなければ書かない */
  vertical?: number;
  /** 点が持つ属性（position・intensity・classification・color・returns・time） */
  attributes: string[];
  /** 八分木のいちばん深い段 */
  depth: number;
  /** 八分木のノードの数 */
  nodes: number;
  /** 選んだ点。limit を書いたときに返す */
  selected?: PointcloudPoints;
  /** format に arrow または tsv を指定したときの表の blob 番号。json または省略時は持たない。マイナーバージョン 118 から */
  blob?: number;
}

/** 選んだ点。どの列も、選んだ点の順で同じ長さにする */
export interface PointcloudPoints {
  /** 北・東・標高（メートル） */
  positions: number[][];
  /** 強度。点群が持つときに返す */
  intensity?: number[];
  /** 分類。点群が持つときに返す */
  classification?: number[];
  /** 色（赤・緑・青。16 ビット）。点群が持つときに返す */
  color?: number[][];
  /** limit のために選ばなかった点がある */
  truncated: boolean;
  /** 選んだいちばん深い段 */
  level: number;
}

/** 管理 XML の項目を変更し、file blob を返す。入力は変更しない。すべての経路は元の文書で解き、失敗時は結果を返さない。図面のモジュールに置く。マイナーバージョン 84 から */
export interface DeliveryApplyRequest extends RequestCommon {
  /** op の名前 */
  op: "delivery_apply";
  /** 管理 XML の入力の名前 */
  input: string;
  /** 元の XML の文書ハッシュ。違えば変更しない。省略すれば検査しない */
  hash?: string;
  /** 指定する順の変更。同じ親への追加は順序を保つ */
  edits: DeliveryEdit[];
  /** 版の照合に使うプロファイルと継承元の入力名 */
  profiles?: string[];
  /** 編集後に照らす基準の系統と版。省略すると編集だけを行う */
  profile?: ProfileRef;
}

/** 変更後の管理 XML の情報。file blob は 1 個。入力は変更しない */
export interface DeliveryApplyResult {
  /** 元の入力の名前 */
  input: string;
  /** 変更後のバイト列の文書ハッシュ */
  hash: string;
  /** 適用した変更の数 */
  applied: number;
  /** 版を指定したときの部分照合。違反があっても編集後のファイルを返す */
  validation?: DeliveryEditValidation;
}

/** 指定版で編集した箇所を照らした結果。マイナーバージョン 115 から */
export interface DeliveryEditValidation {
  /** 解決したプロファイルを継承元から並べた列 */
  chain: ProfileIdentity[];
  /** 変更と規則の順に並べた結果 */
  checks: DeliveryEditCheck[];
  /** 照合の対象外。子の順序と最小数、属性、追加した部分木の内容、変更していない項目 */
  unchecked: string[];
}

/** 変更に対する版ごとの規則と出力 XML のバイト範囲 */
export interface DeliveryEditCheck {
  /** edits の位置。0 から数える */
  edit: number;
  /** matched・violated・unchecked のいずれか */
  status: string;
  /** 照らした text・child_count、または確認できない理由 */
  reason: string;
  /** 照らした規則の ID。該当する規則がなければ省略する */
  rule?: string;
  /** 変更後の対象要素の最初のバイト */
  start: number;
  /** 変更後の対象要素の末尾の次のバイト */
  end: number;
}

/** 根からたどる子。接頭辞を含む名前で区別する */
export interface DeliveryPathStep {
  /** 接頭辞を含む元の要素名 */
  name: string;
  /** 同名の兄弟の中の位置。0 から数え、省略すると 0 */
  index?: number;
}

/** 親の名前空間を引き継ぐ追加要素。属性と名前空間宣言は追加しない */
export interface DeliveryNewElement {
  /** 接頭辞を含む要素名。接頭辞は親で宣言済みのものに限る */
  name: string;
  /** 子の前に書く文字。文字参照にする前の値 */
  value?: string;
  /** 子の要素。書く順。省略すると空 */
  children?: DeliveryNewElement[];
}

/** 元の文書の項目の更新か、子の記録の追加。空の path は根を指す。同じ項目の更新を重ねたり、更新と追加を混ぜたりしない */
export type DeliveryEdit =
  | DeliverySetText
  | DeliveryAppend;

/** 子の要素を持たない項目の文字を置き換える。注記と処理命令は保つ */
export interface DeliverySetText {
  /** 変更の種類 */
  kind: "set_text";
  /** 根からの経路 */
  path: DeliveryPathStep[];
  /** 文字参照にする前の値 */
  value: string;
}

/** 親の末尾に子の記録を足す。名前・文字コード・予算を検査する */
export interface DeliveryAppend {
  /** 変更の種類 */
  kind: "append";
  /** 親の根からの経路 */
  path: DeliveryPathStep[];
  /** 追加する記録の木 */
  child: DeliveryNewElement;
}

/** 電子納品の成果品（決定 0241）を読み、管理ファイルの要約を返す。成果品は、zm_push で渡した入力のうち root の下にある名前の集まりか、ZIP の入力（archive）で渡す。profiles と profile を渡せば、プロファイルの delivery- で始まる照合の種類の規則と照らし、指摘を返す（#384）。ほかの種類の規則は飛ばす。図面のモジュールに置く。マイナーバージョン 53 から */
export interface DeliveryCheckRequest extends RequestCommon {
  /** op の名前 */
  op: "delivery_check";
  /** 成果品の起点。/ で終わる入力の名前の前の部分（納品/ など）。archive と一緒には書かない */
  root?: string;
  /** 成果品の ZIP の入力の名前。root と一緒には書かない */
  archive?: string;
  /** プロファイルの入力の名前の列。extends で指す先も、すべて渡す */
  profiles?: string[];
  /** 照合に使うプロファイル。profiles の中から選ぶ */
  profile?: ProfileRef;
  /** 返す指摘の初めの位置 */
  offset?: number;
  /** 返す指摘の数の上限。書かなければ 10000 */
  limit?: number;
}

/** 成果品の要約と、照合の結果。照合の結果は check と同じ形 */
export interface DeliveryCheckResult {
  /** 成果品のファイルの数 */
  files: number;
  /** 管理ファイルの要約。名前の順 */
  managed: DeliveryManaged[];
  /** 照合に使ったプロファイルの鎖。基から順に。プロファイルを渡さなければ空 */
  chain: ProfileIdentity[];
  /** 規則ごとの指摘の数 */
  rules: CheckRule[];
  /** 指摘 */
  findings: CheckFinding[];
  /** 指摘の数の全体 */
  total: number;
  /** 続きの指摘の位置。続きがなければ書かない */
  next_offset?: number;
}

/** 工事写真（JPEG）の Exif と XMP を読み、画素数・向き・撮影の日時・位置などを返す（#387）。画像は復号しない。図面のモジュールに置く。マイナーバージョン 55 から */
export interface PhotoRequest extends RequestCommon {
  /** op の名前 */
  op: "photo";
  /** JPEG の入力の名前 */
  input: string;
}

/** 写真の情報。ファイルが持たない値は書かない */
export interface PhotoResult {
  /** 画素の幅（フレームのヘッダー） */
  width?: number;
  /** 画素の高さ（フレームのヘッダー） */
  height?: number;
  /** 向き（Exif の Orientation、1〜8） */
  orientation?: number;
  /** 撮影の日時（YYYY-MM-DDTHH:MM:SS、時差があれば +09:00 などを足す） */
  taken?: string;
  /** 機器の作り手 */
  make?: string;
  /** 機器の型 */
  model?: string;
  /** 撮った位置（GPS の緯度・経度、度）。測地系は換算しない */
  position?: PhotoPosition;
  /** 撮った向き（度） */
  direction?: number;
  /** 向きの基準（T は真北、M は磁北） */
  direction_reference?: string;
  /** GPS の測地系の名前（GPSMapDatum） */
  datum?: string;
  /** XMP の性質。文書の順 */
  xmp: PhotoProperty[];
}

/** 撮った位置 */
export interface PhotoPosition {
  /** 緯度（度、北が正） */
  latitude: number;
  /** 経度（度、東が正） */
  longitude: number;
  /** 高さ（m、海面より下は負） */
  altitude?: number;
}

/** XMP の性質 */
export interface PhotoProperty {
  /** 名前空間の URI */
  namespace: string;
  /** 接頭辞を除いた名前 */
  name: string;
  /** 値。配列は最初の項目の値 */
  value: string;
}

/** 地質・土質調査のボーリング交換用データ（BED0500.DTD の XML）を読み、ボーリングの位置・標高と、地層・色調・観察記事・標準貫入試験・孔内水位を返す（#390）。ほかの試験と判定表は読まない。図面のモジュールに置く。マイナーバージョン 57 から */
export interface BoringRequest extends RequestCommon {
  /** op の名前 */
  op: "boring";
  /** ボーリング交換用データの入力の名前 */
  input: string;
}

/** 読んだボーリング。深さは地表からの m（GL.-m） */
export interface BoringResult {
  /** 適用規格。文書の順 */
  standards: string[];
  /** 公開フラグのコード */
  publication?: string;
  /** 事業工事名 */
  project?: string;
  /** 調査名 */
  survey?: string;
  /** ボーリング名 */
  name?: string;
  /** ボーリング総数 */
  count?: number;
  /** ボーリング連番 */
  serial?: number;
  /** 孔口の位置。測地系は換算しない */
  position?: BoringPosition;
  /** 位置の測地系 */
  datum?: BoringDatum;
  /** 調査位置の住所 */
  address?: string;
  /** 調査期間の始まりの日（YYYY-MM-DD） */
  start?: string;
  /** 調査期間の終わりの日（YYYY-MM-DD） */
  end?: string;
  /** 孔口標高 */
  elevation?: BoringHeight;
  /** 総削孔長（m） */
  length?: number;
  /** 削孔の角度（度） */
  angle?: number;
  /** 削孔の方位（度） */
  direction?: number;
  /** 工学的地質区分名・現場土質名。文書の順 */
  layers: BoringLayer[];
  /** 色調。文書の順 */
  colors: BoringColor[];
  /** 観察記事。文書の順 */
  observations: BoringObservation[];
  /** 標準貫入試験。文書の順 */
  penetrations: BoringPenetration[];
  /** 孔内水位。文書の順 */
  water_levels: BoringWaterLevel[];
}

/** 経度・緯度（度）。度・分・秒から求める */
export interface BoringPosition {
  /** 緯度（度、北が正） */
  latitude: number;
  /** 経度（度、東が正） */
  longitude: number;
}

/** 測地系。tokyo は日本測地系（コード 00）、jgd2000・jgd2011・jgd2024 は世界測地系（コード 01〜03） */
export type BoringDatum =
  | "tokyo"
  | "jgd2000"
  | "jgd2011"
  | "jgd2024"
  | (string & {});

/** 標高と、その基準と成果（決定 0019） */
export interface BoringHeight {
  /** 標高（m） */
  value: number;
  /** 高さの基準。孔口標高は tokyo_bay（東京湾平均海面）とする */
  datum: HeightDatum;
  /** 成果。測地系が jgd2024 なら survey_2024、そうでなければ調査の日から仮定する */
  realization: HeightRealization;
}

/** 高さの基準（決定 0019）。tokyo_bay は東京湾平均海面（T.P.）、island は離島の独自の平均海面、ellipsoid は楕円体（GRS80） */
export type HeightDatum =
  | "tokyo_bay"
  | "island"
  | "ellipsoid"
  | (string & {});

/** 標高の成果（決定 0019）。survey_2011 は測地成果2011（2025-03-31 まで）、survey_2024 は測地成果2024（2025-04-01 から） */
export type HeightRealization =
  | "survey_2011"
  | "survey_2024"
  | (string & {});

/** 地層の区間。上端は 1 つ前の区間の下端（最初は 0） */
export interface BoringLayer {
  /** 下端の深さ（m） */
  bottom: number;
  /** 工学的地質区分名・現場土質名 */
  name: string;
  /** 記号 */
  symbol?: string;
}

/** 色調の区間 */
export interface BoringColor {
  /** 下端の深さ（m） */
  bottom: number;
  /** 色調の名前 */
  name?: string;
}

/** 観察記事 */
export interface BoringObservation {
  /** 上端の深さ（m） */
  top: number;
  /** 下端の深さ（m） */
  bottom: number;
  /** 記事 */
  text?: string;
}

/** 標準貫入試験 */
export interface BoringPenetration {
  /** 開始の深さ（m） */
  depth: number;
  /** 合計の打撃回数 */
  blows: number;
  /** 合計の貫入量（mm） */
  penetration: number;
}

/** 孔内水位 */
export interface BoringWaterLevel {
  /** 測定の日（YYYY-MM-DD） */
  date?: string;
  /** 削孔状況のコード */
  state?: string;
  /** 水位の深さ（m）。地表より高ければ負。水位がなければ書かない */
  depth?: number;
  /** 水位種別・備考 */
  note?: string;
}

/** 管理ファイルの要約 */
export interface DeliveryManaged {
  /** 成果品の中の名前 */
  name: string;
  /** 文書型宣言の DTD の名前 */
  doctype?: string;
  /** 根の要素の名前 */
  root: string;
  /** 要素の記録の数 */
  records: number;
  /** ファイルの名前の形の値の数 */
  links: number;
  /** 成果品の中に見つからないファイルの名前。書いた順 */
  missing: string[];
}

/** open で開いた CityGML・基盤地図情報（GML）・拡張 DM・GeoJSON・SIMA・GeoTIFF の文書（決定 0233）の地理の領域モデルの要約と、id で指した地物の中身を返す。土木・地理のモジュールに置く（決定 0253）。マイナーバージョン 52 から */
export interface GeoRequest extends RequestCommon {
  /** op の名前 */
  op: "geo";
  /** open で開いた CityGML・基盤地図情報（GML）・拡張 DM・GeoJSON・SIMA・GeoTIFF の文書の名前 */
  doc: string;
  /** 中身を返す地物の ID */
  id?: string;
}

/** 地理の領域モデルの要約 */
export interface GeoResult {
  /** 平面の座標系の EPSG のコード。分からなければ書かない */
  crs?: number;
  /** 高さの座標系の EPSG のコード。分からなければ書かない */
  height?: number;
  /** 地物の数 */
  features: number;
  /** 地物の型ごとの数。型の名前の順 */
  kinds: GeoKind[];
  /** id で指した地物の中身 */
  feature?: GeoFeature;
}

/** 地物の型と数 */
export interface GeoKind {
  /** 型。名前空間の接頭辞をつけた元の名前 */
  kind: string;
  /** 地物の数 */
  count: number;
}

/** 地物の中身 */
export interface GeoFeature {
  /** ID */
  id: string;
  /** 型 */
  kind: string;
  /** 分類コード。元の値の文字のまま */
  code?: string;
  /** 名前 */
  name?: string;
  /** 親の地物の ID */
  parent?: string;
  /** 子の地物の数 */
  children: number;
  /** 属性。入力の順 */
  attributes: GeoAttribute[];
  /** 形。入力の順 */
  geometries: GeoGeometry[];
}

/** 属性 */
export interface GeoAttribute {
  /** 名前。接頭辞をつけた元の名前 */
  name: string;
  /** 値の型 */
  kind: GeoValueKind;
  /** 値の文字 */
  value: string;
  /** 単位つきの量の単位 */
  unit?: string;
  /** コードの一覧（codeSpace） */
  space?: string;
}

/** 属性の値の型 */
export type GeoValueKind =
  | "text"
  | "integer"
  | "real"
  | "bool"
  | "date"
  | "code"
  | "measure"
  | (string & {});

/** 形の種類 */
export type GeoForm =
  | "point"
  | "line"
  | "area"
  | "solid"
  | (string & {});

/** 形の要約 */
export interface GeoGeometry {
  /** LOD。2D の地物は書かない */
  lod?: number;
  /** 形の種類 */
  form: GeoForm;
  /** 点の数。立体と面の集まりは、面の輪の点の数の和 */
  points: number;
  /** 立体と面の集まりの面の数 */
  faces?: number;
}

/** 原本の指定した土木座標だけを変更し file blob を返す。J-LandXML 1.8 の TIN・PVI・横断の点に対応する */
export interface CivilApplyRequest extends RequestCommon {
  /** op の名前 */
  op: "civil_apply";
  /** 元の入力の名前 */
  input: string;
  /** 指定したときに照らす原本の文書ハッシュ */
  hash?: string;
  /** 原本上の点の変更 */
  edits: CivilCoordinateEdit[];
}

/** 開始タグの位置で点を指定する。種別ごとの座標の順・桁数に従う */
export interface CivilCoordinateEdit {
  /** 開始タグの原本での開始バイト位置 */
  start: number;
  /** TIN は北・東・標高、PVI は累加距離・標高、横断は離れ・高さ */
  coordinates: number[];
}

/** 座標を変更したファイルの情報。入力は元のまま残す */
export interface CivilApplyResult {
  /** 元の入力名 */
  input: string;
  /** 変更後のバイト列の文書ハッシュ */
  hash: string;
  /** 適用した変更の数 */
  applied: number;
}

/** open で開いた J-LandXML・IFC4.3・SIMA の文書の線形から、平面図・縦断図・横断図の図面モデルを作り（決定 0231）、用紙を 1 枚選んで新しい DXF の文書として開く（決定 0239）。尺度・文字の高さ・測点の間隔は、プロファイルを渡せば語彙 civil-drawing と text-height から読み、渡さなければ作図の慣習の値にする。縦断図は用紙の要素に焼き込む（決定 0238）。書いたファイルは blobs で返す。作った文書は scene と check に渡せる。図面のモジュールに置く。マイナーバージョン 51 から */
export interface CivilDrawingRequest extends RequestCommon {
  /** op の名前 */
  op: "civil_drawing";
  /** open で開いた J-LandXML・IFC4.3・SIMA の文書の名前 */
  doc: string;
  /** doc の線形の ID。文書に線形が 1 つなら書かなくてよい */
  id?: string;
  /** 書く用紙の名前（結果の sheets の 1 つ）。書かなければ平面図 */
  sheet?: string;
  /** 作る文書の名前 */
  to: string;
  /** プロファイルの入力の名前の列（zm_push で渡した profile.json）。extends で指す先も、すべて渡す */
  profiles?: string[];
  /** 作図の値に使うプロファイル。profiles の中から選ぶ。profiles と一緒に書く */
  profile?: ProfileRef;
}

/** 作った文書。書いたファイルは blobs の file で返す */
export interface CivilDrawingResult {
  /** 作った文書の名前 */
  doc: string;
  /** 書いた形式の名前。今は dxf */
  format: string;
  /** 書いたファイルのハッシュ。apply の前提条件に使う */
  hash: string;
  /** 書いた要素の数 */
  elements: number;
  /** 図を作った線形の ID */
  alignment: string;
  /** 作った用紙の名前。図を描ける順（平面図・縦断図・横断図） */
  sheets: string[];
  /** 書いた用紙の名前 */
  sheet: string;
  /** 使った作図の値 */
  options: CivilDrawingOptions;
  /** 作図の値を読んだプロファイルの、extends を解いた鎖。基から順。プロファイルを渡さなければ書かない */
  profile?: ProfileIdentity[];
}

/** 土木の図の作図の値 */
export interface CivilDrawingOptions {
  /** 平面図の尺度の分母 */
  plan: number;
  /** 縦断図の横の尺度の分母 */
  horizontal: number;
  /** 縦断図の縦の尺度の分母 */
  vertical: number;
  /** 横断図の尺度の分母 */
  cross_section: number;
  /** 文字の高さ（mm） */
  text_height: number;
  /** 測点の間隔（メートル） */
  station_pitch: number;
}

/** 開いた点群と、土木の文書の TIN の標高の差を求め、プロファイルの surface-elevation の規則の区分ごとに集計して、規格値と比べる（決定 0234）。点群のモジュールに置く（決定 0253）。マイナーバージョン 50 から */
export interface DeviationRequest extends RequestCommon {
  /** op の名前 */
  op: "deviation";
  /** open で開いた点群の文書の名前 */
  doc: string;
  /** 設計面の TIN */
  surface: DeviationSurface;
  /** プロファイルの入力の名前の列（zm_push で渡した profile.json）。extends で指す先も、すべて渡す */
  profiles: string[];
  /** 規格値に使うプロファイル。profiles の中から選ぶ */
  profile: ProfileRef;
  /** 工種の名前。規則の work と比べ、同じものだけを使う */
  work: string;
  /** 返す最初の評価した点の位置。前の応答の next_offset を渡す。書かなければ 0 */
  offset?: number;
  /** 返す評価した点の数の上限。書かなければ点を返さない */
  limit?: number;
  /** 差の色の段で点を塗った 3D のシーンも返す。点の選び方は点群の scene3d と同じ。89 から */
  scene3d?: DeviationScene3d;
  /** 評価した点の返し方。省略または json は従来どおり differences に返す。arrow または tsv を指定すると differences は空にし、blobs に評価した点の表の blob を登録して blob に番号を返す。マイナーバージョン 118 から */
  format?: TableFormat;
}

/** 設計面の TIN を持つ文書と、TIN の ID */
export interface DeviationSurface {
  /** open で開いた土木の文書の名前 */
  doc: string;
  /** TIN の ID。civil の surfaces の id */
  id: string;
}

/** 標高の差の、規則の区分ごとの集計と指摘。合格・適合とは言わない */
export interface DeviationResult {
  /** 使ったプロファイルの鎖。extends の基から順 */
  chain: ProfileIdentity[];
  /** 点群の点の数 */
  points: number;
  /** TIN の外なので評価しなかった点の数 */
  outside: number;
  /** どの規則の勾配にも入らない三角形の上なので評価しなかった点の数 */
  unmatched: number;
  /** 区分の境の近く（規則の exclude の内）なので除いた点の数 */
  excluded: number;
  /** 規則ごとの集計。プロファイルの順。使えない規則は持たず、profile.rule.unsupported の診断で返す */
  rules: DeviationRule[];
  /** 指摘。規則の順。規格値を外れれば profile.surface-elevation.invalid、確認できなければ profile.surface-elevation.unsupported */
  findings: CheckFinding[];
  /** 評価した点の数 */
  evaluated: number;
  /** 評価した点。点群の順に、offset から limit 個まで */
  differences: DeviationPoint[];
  /** 続きの最初の評価した点の位置。続きがなければ持たない */
  next_offset?: number;
  /** 要求に scene3d を書いたときの 3D のシーン。点の色は bands の段の色で、元の色は持たない。強度と分類は元の値。89 から */
  scene3d?: Scene3dResult;
  /** 要求に scene3d を書いたときの色の段。規則の順に、その規則で起こりうる段を、差の小さい順に並べ、最後に評価しなかった点の段を置く。89 から */
  bands?: DeviationBand[];
  /** format に arrow または tsv を指定したときの評価した点の表の blob 番号。json または省略時は持たない。マイナーバージョン 118 から */
  blob?: number;
}

/** 差の色分けの 3D のシーンの点の選び方。意味は点群の scene3d の box・tolerance・limit と同じ */
export interface DeviationScene3d {
  /** 点群の元の座標系の東・北・高さのメートルの箱 */
  box?: Scene3dBox;
  /** 点の間隔（メートル）の正の有限値。これより細かい段の節を選ばない */
  tolerance?: number;
  /** 返す点の数の上限。省略時は選んだすべての点 */
  limit?: number;
}

/** 差の色の段。差は mm で、規則の each（個々の計測値の規格値）から決める。下限より小さい差は below、上限より大きい差は above で、規格値ちょうどは内側に入れる。内側は 0 から規格値の半分までと、半分から規格値までに分け、境の値は 0 に近い段に入れる。0 は high_inner。規格値のない側は inner の 1 段だけにする */
export interface DeviationBand {
  /** 規則の id。評価しなかった点の段は持たない */
  rule?: string;
  /** 段の名前 */
  band: DeviationBandKind;
  /** 段の下の端の差（mm）。下に端がなければ持たない */
  lower?: number;
  /** 段の上の端の差（mm）。上に端がなければ持たない */
  upper?: number;
  /** シーンの点の色。16 ビットの赤・緑・青・不透明度 */
  color: number[];
}

/** 差の色の段。not_evaluated は TIN の外・どの規則の勾配にも入らない・区分の境の近くで除いた点 */
export type DeviationBandKind =
  | "below"
  | "low_outer"
  | "low_inner"
  | "high_inner"
  | "high_outer"
  | "above"
  | "not_evaluated"
  | (string & {});

/** 規則の区分ごとの集計。差はメートル */
export interface DeviationRule {
  /** 規則の id */
  rule: string;
  /** 区分の名前 */
  part: string;
  /** 評価した点の数 */
  points: number;
  /** 区分の三角形の、平面に投影した面積（m²） */
  area: number;
  /** 計測の密度（点／m²）。面積がなければ書かない */
  density?: number;
  /** 差の平均。点がなければ書かない */
  mean?: number;
  /** 差の最小。点がなければ書かない */
  min?: number;
  /** 差の最大。点がなければ書かない */
  max?: number;
  /** 指摘の数（確認できなかったものを除く） */
  findings: number;
  /** 確認できなかった数 */
  unsupported: number;
}

/** 評価した点 */
export interface DeviationPoint {
  /** 点群の中の番号 */
  index: number;
  /** 北・東・標高（メートル） */
  position: number[];
  /** 点の標高から設計面の標高を引いた差（メートル） */
  difference: number;
  /** 評価した規則の id */
  rule: string;
}

/** 同一セッションで開いた 2 つの図面（before・after）を L2 図面モデルで比較し、要素の追加・削除・幾何変更・文字変更・スタイル変更・無変更を決定順に返す。安定キーによる一致（id）と許容差付きの推測照合（inferred）を明示して区別し、比較不能な単位違い・軸違い・未対応要素・曖昧な候補・許容差超過は診断で報告する。マイナーバージョン 120 から */
export interface DrawingDiffRequest extends RequestCommon {
  /** op の名前 */
  op: "drawing_diff";
  /** 比較元の開いた図面の文書名。open で作ったもの */
  before: string;
  /** 比較先の開いた図面の文書名。open で作ったもの */
  after: string;
  /** 比較元の文書に期待する元のバイト列のハッシュ。異なれば失敗する */
  before_hash?: string;
  /** 比較先の文書に期待する元のバイト列のハッシュ。異なれば失敗する */
  after_hash?: string;
  /** 比較元で比較する空間・用紙・記号定義の公開 ID。after_place とともに省略すると、すべての実寸の空間と用紙を同じ公開 ID ごとに比較する（記号定義は含めない） */
  before_place?: string;
  /** 比較先で比較する空間・用紙・記号定義の公開 ID。before_place と異なる ID（例: DXF の space/0 と SXF の sheet/0）を対比できる */
  after_place?: string;
  /** 要素の対応付けの方針。省略時は auto（安定キー一致の後に未対応要素を許容差付き幾何照合で対応付ける） */
  matching?: DiffMatching;
  /** 座標・長さ・半径・高さなどの一致判定に使う許容差（0 以上の有限値。空間の単位、用紙は mm）。この値を超える差があると geometry_changed とする。既定は 0.001 */
  geometry_tolerance?: number;
  /** 回転角・円弧角・斜体角などの角度の一致判定に使う許容差（0 以上の有限値、度）。既定は 0.001 */
  angle_tolerance?: number;
  /** キーのない要素や異形式間で移動・変更された要素を幾何照合で対応付ける最大の距離（geometry_tolerance 以上の有限値。空間の単位、用紙は mm）。既定は geometry_tolerance と同じ値 */
  match_tolerance?: number;
  /** 返す変更種別の一覧。指定した種別のいずれかを含む項目だけを返す。重複は許さず、空なら項目を返さない。省略時は unchanged 以外の変更がある項目をすべて返す */
  changes?: DiffChange[];
  /** changes を省略したときに無変更（unchanged）の項目も返すか。既定は false。changes と同時には指定できない */
  include_unchanged?: boolean;
  /** 続きの位置を示すカーソル。前の応答の next_cursor を渡す。省略時は先頭から返す */
  cursor?: string;
  /** 返す差分項目の数の上限。省略時は 1000 */
  limit?: number;
}

/** 図面の 2 版の要素の対応付けの方針。auto は安定キーによる一致を優先し残りを幾何照合で対応付ける。id_only は安定キーによる一致だけを行い、geometric_only はキーを使わず幾何照合だけで対応付ける */
export type DiffMatching =
  | "auto"
  | "id_only"
  | "geometric_only"
  | (string & {});

/** 図面差分の変更種別。style_changed はレイヤ・色・線種・線幅・透過性・文字スタイル・ハッチングの塗りなどの変更を含む */
export type DiffChange =
  | "added"
  | "removed"
  | "geometry_changed"
  | "text_changed"
  | "style_changed"
  | "unchanged"
  | (string & {});

/** 図面差分項目の区分 */
export type DiffStatus =
  | "added"
  | "removed"
  | "modified"
  | "unchanged"
  | (string & {});

/** 2 要素の対応付けの根拠。id はハンドルや SXF インスタンス番号などの一意な安定キーによる確定一致、inferred は許容差付きの幾何・文字・レイヤ照合による推測一致を表す */
export type DiffMatchKind =
  | "id"
  | "inferred"
  | (string & {});

/** 比較した空間または用紙の組 */
export interface DiffPlace {
  /** 比較元の空間・用紙・記号定義の公開 ID。比較先だけに存在する場合は持たない */
  before_place?: string;
  /** 比較先の空間・用紙・記号定義の公開 ID。比較元だけに存在する場合は持たない */
  after_place?: string;
  /** 比較に用いた長さの単位。用紙は millimeter、単位不明は unknown を保つ */
  unit: Unit;
}

/** 図面差分全体の集計。changes の絞り込みやページ送りによらず全件の件数を返す */
export interface DiffSummary {
  /** 比較元の対象要素の総数 */
  before_elements: number;
  /** 比較先の対象要素の総数 */
  after_elements: number;
  /** 追加された要素の数 */
  added: number;
  /** 削除された要素の数 */
  removed: number;
  /** 変更された対応組の数 */
  modified: number;
  /** 無変更の対応組の数 */
  unchanged: number;
  /** 幾何変更を含む対応組の数 */
  geometry_changed: number;
  /** 文字変更を含む対応組の数 */
  text_changed: number;
  /** スタイルまたはレイヤ変更を含む対応組の数 */
  style_changed: number;
  /** 安定キーで確定一致した対応組の数 */
  matched_by_id: number;
  /** 幾何・文字・レイヤ照合で推測対応付けた組の数 */
  matched_inferred: number;
}

/** 図面差分の片側の要素の識別・ハッシュ・出所・範囲 */
export interface DiffElement {
  /** 要素の公開 ID（entities と同じ規則） */
  id: string;
  /** 要素が属する空間・用紙・記号定義の公開 ID */
  place: string;
  /** 形の種類 */
  kind: EntityKind;
  /** レイヤの元の名前。翻訳しない。図面モデルにレイヤがなければ持たない */
  layer?: string;
  /** 要素のレイヤ・スタイル・形のハッシュ（v2: と 32 桁の 16 進） */
  hash: string;
  /** 元の形式のレコード・バイト範囲・キー */
  source: Source;
  /** 形の定義から求めた範囲。囲む点がなければ持たない */
  bbox?: Extent;
}

/** 図面差分の 1 項目。追加は after だけ、削除は before だけ、変更・無変更は before・after・match_kind の両方を持つ */
export interface DiffItem {
  /** 差分の区分 */
  status: DiffStatus;
  /** この項目に該当する変更種別の一覧。複合変更では geometry_changed・text_changed・style_changed の順で複数入る */
  changes: DiffChange[];
  /** 対応付けの根拠。対応付いた項目（modified・unchanged）だけが持ち、added・removed は持たない */
  match_kind?: DiffMatchKind;
  /** 比較元の要素。added では持たない */
  before?: DiffElement;
  /** 比較先の要素。removed では持たない */
  after?: DiffElement;
  /** 対応付いた 2 要素の幾何のずれの大きさ（空間の単位、用紙は mm）。対応付いた要素で計算できるときに返す */
  displacement?: number;
}

/** 図面の 2 版の要素差分の結果 */
export interface DrawingDiffResult {
  /** 比較元の文書のハッシュ */
  before_hash: string;
  /** 比較先の文書のハッシュ */
  after_hash: string;
  /** 適用した対応付けの方針 */
  matching: DiffMatching;
  /** 適用した幾何の一致許容差 */
  geometry_tolerance: number;
  /** 適用した角度の一致許容差（度） */
  angle_tolerance: number;
  /** 適用した幾何照合の最大距離 */
  match_tolerance: number;
  /** 比較した空間または用紙の組。比較した順 */
  places: DiffPlace[];
  /** 全体の集計 */
  summary: DiffSummary;
  /** cursor から limit 個までの差分項目。空間・用紙の順、各空間内では比較元の入力順に続き追加要素の入力順 */
  items: DiffItem[];
  /** 絞り込み後の差分項目の総数 */
  total: number;
  /** 続きのページを取得するカーソル。続きがなければ持たない */
  next_cursor?: string;
}

/** describe に使うカタログのファイル。catalog/<言語>.toml から生成し、zm_push で渡す（決定 0009） */
export interface Catalog {
  /** カタログの形のメジャーバージョン。今は 1 */
  v: number;
  /** 言語（ja・en） */
  lang: string;
  /** パッケージのバージョン。コアと同じバージョンで出す */
  package: string;
  /** 数の書き方 */
  number: NumberFormat;
  /** code ごとの文のひな形。{名前} に値が、{count} にまとめた件数が入る */
  codes: Record<string, string>;
}

/** 文に差し込む数の書き方。OS のロケールは使わない（決定 0009） */
export interface NumberFormat {
  /** 整数部を 3 桁ごとに区切る文字。空なら区切らない */
  group_separator: string;
  /** 小数点の文字 */
  decimal_separator: string;
}

/** 開いた DXF・DWG・JWW・SXF・IFC の L1 ファイルモデルのレコード一覧をページで返す（決定 0008・0012）。未知レコードも含めて元の順で返し、出所のセクション・種類・キーで絞り込める。マイナーバージョン 126 から */
export interface L1RecordsRequest extends RequestCommon {
  /** op の名前 */
  op: "l1_records";
  /** 文書の名前。open または create で開いた DXF・DWG・JWW・SXF・IFC の文書 */
  doc: string;
  /** 絞り込んだ後の、返す最初の位置。前の応答の next_offset を渡す。書かなければ 0 */
  offset?: number;
  /** 返すレコードの数の上限。書かなければ 1000 */
  limit?: number;
  /** 絞り込むセクション・コンテナーの名前（DXF の ENTITIES・OBJECTS、DWG の ENTITIES・TABLES、JWW の header・entities・block/N、SXF・IFC の HEADER・DATA など）。ASCII の大文字と小文字を区別しない */
  section?: string;
  /** 絞り込むレコードの種類の名前（LINE・XRECORD・CDataSen・line_feature・IFCWALL など）。一覧内は OR、ASCII の大文字と小文字を区別しない。空の一覧なら結果は空 */
  kinds?: string[];
  /** 絞り込む AutoCAD のハンドル。接頭辞なし、1〜16 桁の 16 進の文字列。大文字と小文字を区別せず数値で比べる。instance とは同時に指定できない */
  handle?: string;
  /** 絞り込む STEP・SXF・IFC のインスタンスの番号（#n の n）。1〜20 桁の符号なし 64 bit 整数の 10 進文字列。handle とは同時に指定できない */
  instance?: string;
}

/** L1 ファイルモデルのレコード一覧。offset から limit 個まで */
export interface L1RecordsResult {
  /** 文書の名前 */
  doc: string;
  /** 形式の名前（dxf・dwg・jww・sxf・ifc） */
  format: string;
  /** 現在の文書のハッシュ。l1_apply の前提条件に使う */
  hash: string;
  /** レコードの要約。文書の元の順 */
  items: L1RecordSummary[];
  /** 絞り込んだ後のレコードの総数 */
  total: number;
  /** 続きの最初の位置。続きがなければ持たない */
  next_offset?: number;
}

/** L1 ファイルモデルの 1 つのレコードの要約 */
export interface L1RecordSummary {
  /** L1 のレコード番号（0 から数える） */
  record: number;
  /** 形式が決めるレコードの種類（LINE・XRECORD・CDataSen・line_feature・IFCWALL など） */
  kind: string;
  /** 属するセクションまたはコンテナー。なければ持たない */
  section?: string;
  /** 形式固有の識別キー（ハンドル・インスタンス番号・名前・親ブロック・型番号など）。なければ持たない */
  key?: L1RecordKey;
  /** 元のバイト範囲（start から end の手前まで）。R2004 以降の DWG は展開した AcDb:AcDbObjects セクション内の位置 */
  bytes?: ByteRange;
  /** レコードの原本バイト長（バイト） */
  size: number;
  /** レコードの原本バイト列のハッシュ（l1: と 32 桁の 16 進）。l1_apply の前提条件に使う */
  hash: string;
}

/** L1 レコードの形式固有キー */
export interface L1RecordKey {
  /** AutoCAD のハンドル。接頭辞なしの大文字の 16 進 */
  handle?: string;
  /** STEP・SXF・IFC のインスタンス番号（#n の n）。10 進文字列 */
  instance?: string;
  /** セクション・表・ブロック・画像などの名前 */
  name?: string;
  /** JWW でブロック定義の中に属するときの親ブロック定義のレコード番号 */
  block?: number;
  /** DWG のオブジェクト型番号（BS） */
  type_code?: number;
}

/** 開いた DXF・DWG・JWW・SXF・IFC の指定した L1 レコードの生フィールド一覧と原本バイト列（文字コード変換なし）を返す（決定 0008・0012）。マイナーバージョン 126 から */
export interface L1RecordRequest extends RequestCommon {
  /** op の名前 */
  op: "l1_record";
  /** 文書の名前。open または create で開いた DXF・DWG・JWW・SXF・IFC の文書 */
  doc: string;
  /** L1 のレコード番号（0 から数える） */
  record: number;
}

/** L1 レコードの生フィールドと原本バイト列 */
export interface L1RecordResult {
  /** 文書の名前 */
  doc: string;
  /** 形式の名前（dxf・dwg・jww・sxf・ifc） */
  format: string;
  /** 現在の文書のハッシュ */
  hash: string;
  /** レコードの要約（番号・種類・キー・範囲・サイズ・レコードハッシュ） */
  summary: L1RecordSummary;
  /** 文字コード変換を行わない原本バイト列。1 バイトを小文字の 16 進 2 桁にした文字列 */
  raw_bytes: string;
  /** 形式固有の生フィールド一覧 */
  data: L1RecordData;
}

/** 形式ごとの L1 レコードの生フィールド表現 */
export type L1RecordData =
  | L1DxfRecord
  | L1DwgRecord
  | L1JwwRecord
  | L1StepRecord;

/** DXF レコードのグループコードと生値の一覧 */
export interface L1DxfRecord {
  /** データ表現の種類 */
  kind: "dxf";
  /** バイナリ DXF か */
  binary: boolean;
  /** レコード内のタグ。元の順 */
  tags: L1DxfTag[];
}

/** DXF・DWG のグループコードと生の値 */
export interface L1DxfTag {
  /** グループコード */
  code: number;
  /** 値の生バイト列（改行を含まない）。1 バイトを小文字の 16 進 2 桁にした文字列 */
  value_hex: string;
  /** 値の生バイト列が妥当な UTF-8 のときだけ添える文字列。UTF-8 でないバイト列では持たない */
  value_text?: string;
  /** ASCII DXF における元のバイト範囲（グループコードの行頭から値の改行末尾まで）。バイナリ DXF と DWG では持たない */
  bytes?: ByteRange;
}

/** DWG オブジェクトレコードの生データと復号フィールド */
export interface L1DwgRecord {
  /** データ表現の種類 */
  kind: "dwg";
  /** DWG のバージョン文字列（AC1015・AC1018・AC1021・AC1024・AC1027・AC1032 など） */
  version: string;
  /** ヘッダーの $DWGCODEPAGE の数値 */
  code_page: number;
  /** オブジェクトのハンドル（大文字の 16 進） */
  handle: string;
  /** オブジェクトの型番号（BS） */
  type_code: number;
  /** R2010 以降のハンドルストリーム開始ビット位置。R2007 以前では持たない */
  handles_bit_offset?: number;
  /** 大きさ（MS）の後から CRC の前までのオブジェクトデータ。1 バイトを小文字の 16 進 2 桁にした文字列。l1_apply の body_hex に渡せる */
  object_data_hex: string;
  /** 共有オブジェクト表へ復号できたグループコードと生値の一覧。未対応・破損オブジェクトでは空または最小限 */
  tags?: L1DxfTag[];
}

/** JWW レコードの構造化フィールドと本体バイト列 */
export interface L1JwwRecord {
  /** データ表現の種類 */
  kind: "jww";
  /** JWW のバージョン番号 */
  version: number;
  /** JWW レコードの分類 */
  record_kind: L1JwwRecordKind;
  /** MFC CArchive のクラス名（図形・ブロック定義のみ） */
  class_name?: string;
  /** MFC CArchive のスキーマ番号（図形・ブロック定義のみ） */
  class_schema?: number;
  /** MFC CArchive のタグ形式（図形・ブロック定義のみ） */
  tag_kind?: L1JwwTagKind;
  /** ブロック定義内の図形のときの親ブロック定義のレコード番号 */
  block_record?: number;
  /** 本体部分の元のバイト範囲（図形・ブロック定義はタグの後ろ） */
  body_bytes: ByteRange;
  /** 本体部分の生バイト列（小文字 16 進）。図形の本体の置き換えでは l1_apply の body_hex に渡せる */
  body_hex: string;
  /** レコード先頭から読めた生フィールドの一覧 */
  fields?: L1NamedField[];
}

/** JWW レコードの種類 */
export type L1JwwRecordKind =
  | "header"
  | "entity"
  | "block"
  | "null"
  | "image_count"
  | "image"
  | "trailer"
  | (string & {});

/** JWW の MFC CArchive オブジェクトタグの形式 */
export type L1JwwTagKind =
  | "new"
  | "known"
  | "big"
  | (string & {});

/** 名前つきの生フィールド */
export interface L1NamedField {
  /** フィールドの名前 */
  name: string;
  /** フィールドの生値 */
  value: L1FieldValue;
}

/** 構造化生フィールドの値 */
export type L1FieldValue =
  | L1FieldInt
  | L1FieldFloat
  | L1FieldText
  | L1FieldBytes;

/** 整数フィールド */
export interface L1FieldInt {
  /** 値の型 */
  kind: "int";
  /** 整数の値 */
  value: number;
}

/** 実数フィールド */
export interface L1FieldFloat {
  /** 値の型 */
  kind: "float";
  /** 有限の実数の値 */
  value: number;
}

/** UTF-8 文字列フィールド */
export interface L1FieldText {
  /** 値の型 */
  kind: "text";
  /** 文字列の値 */
  value: string;
}

/** 生バイト列フィールド */
export interface L1FieldBytes {
  /** 値の型 */
  kind: "bytes";
  /** 1 バイトを小文字の 16 進 2 桁にした文字列 */
  hex: string;
}

/** ISO 10303-21（SXF の SFC・P21 および IFC）のレコードの生構造とパラメーター一覧 */
export interface L1StepRecord {
  /** データ表現の種類 */
  kind: "step";
  /** STEP の方言 */
  mode: L1StepMode;
  /** レコードの形 */
  form: L1StepForm;
  /** インスタンス番号（#n の n）。ヘッダー文と語では持たない */
  instance?: string;
  /** SFC のフィーチャコメントの開始マーカー（/*SXF・/*SXF3・/*SXF3.1）。通常の文では持たない */
  sfc_marker?: string;
  /** レコードを構成する部分（名前と引数）。語と通常実体は 1 件、複合インスタンスは書いた順 */
  parts: L1StepPart[];
}

/** ISO 10303-21 ベース形式の区分 */
export type L1StepMode =
  | "ifc"
  | "sxf_p21"
  | "sxf_sfc"
  | (string & {});

/** STEP レコードの形 */
export type L1StepForm =
  | "keyword"
  | "entity"
  | "complex"
  | (string & {});

/** STEP・SFC 文字列の囲み方 */
export type L1StepQuote =
  | "plain"
  | "backslash"
  | (string & {});

/** STEP レコードの 1 つの部分（実体名・語名と引数の一覧） */
export interface L1StepPart {
  /** 実体名・フィーチャ名・語名 */
  name: string;
  /** パラメーターの一覧。元の順 */
  args: L1StepValue[];
}

/** STEP・SFC の生のパラメーター値（文字コード変換・エスケープ展開を行わない） */
export type L1StepValue =
  | L1StepNull
  | L1StepDerived
  | L1StepRef
  | L1StepEnum
  | L1StepText
  | L1StepNumber
  | L1StepBinary
  | L1StepTyped
  | L1StepList
  | L1StepToken;

/** 省略値（$） */
export interface L1StepNull {
  /** 値の型 */
  kind: "null";
}

/** 導出値（*） */
export interface L1StepDerived {
  /** 値の型 */
  kind: "derived";
}

/** インスタンス参照（#n） */
export interface L1StepRef {
  /** 値の型 */
  kind: "ref";
  /** 参照先のインスタンス番号（10 進文字列） */
  instance: string;
}

/** 列挙値（.E.） */
export interface L1StepEnum {
  /** 値の型 */
  kind: "enum";
  /** ドットの内側の名前 */
  value: string;
}

/** 文字列リテラル。出力では raw_hex と quote を必ず返し、妥当な UTF-8 なら raw_text も添える。入力では raw_hex か raw_text のどちらか一方を指定する */
export interface L1StepText {
  /** 値の型 */
  kind: "text";
  /** 囲みの内側の生バイト列（小文字 16 進、エスケープ展開なし） */
  raw_hex?: string;
  /** 囲みの内側の UTF-8 文字列（エスケープ展開なし） */
  raw_text?: string;
  /** 囲み方。省略時は plain */
  quote?: L1StepQuote;
}

/** 数値トークン（元の表記のまま） */
export interface L1StepNumber {
  /** 値の型 */
  kind: "number";
  /** 数値の元の表記 */
  raw: string;
}

/** バイナリリテラル（"..." の内側） */
export interface L1StepBinary {
  /** 値の型 */
  kind: "binary";
  /** 引用符の内側の 16 進表記 */
  raw: string;
}

/** 型つきパラメーター（TYPE_NAME(...)） */
export interface L1StepTyped {
  /** 値の型 */
  kind: "typed";
  /** 型の名前 */
  name: string;
  /** 内側の引数一覧 */
  args: L1StepValue[];
}

/** リストパラメーター（(...)） */
export interface L1StepList {
  /** 値の型 */
  kind: "list";
  /** 要素の一覧 */
  items: L1StepValue[];
}

/** SFC フィーチャコメント内の囲まない値。出力では raw_hex を必ず返し、妥当な UTF-8 なら raw_text も添える。入力では raw_hex か raw_text のどちらか一方を指定する */
export interface L1StepToken {
  /** 値の型 */
  kind: "token";
  /** 生バイト列（小文字 16 進） */
  raw_hex?: string;
  /** UTF-8 文字列 */
  raw_text?: string;
}

/** 開いた DXF・DWG・JWW・SXF・IFC の L1 ファイルモデルに、文書ハッシュとレコードハッシュを前提条件とした低水準変更をトランザクションで原子的に適用する（決定 0008・0012）。未変更レコードは元のバイト列を保ち、失敗・予算超過・中断では文書を一切変えない。成功後は L2 キャッシュと常駐文書エンジンを安全に破棄・再同期し、書き戻したファイルを blobs の file で返す。マイナーバージョン 126 から */
export interface L1ApplyRequest extends RequestCommon {
  /** op の名前 */
  op: "l1_apply";
  /** 文書の名前。open または create で開いた DXF・DWG・JWW・SXF・IFC の文書 */
  doc: string;
  /** 変更前の文書ハッシュ。現在の文書ハッシュと一致しないときは何も変えずに失敗する */
  hash: string;
  /** 1 つのトランザクションで原子的に適用する L1 変更の一覧。レコード番号はすべて変更前の文書の位置で指す */
  edits: L1Edit[];
}

/** L1 トランザクションの 1 件の変更（置換・削除・挿入） */
export type L1Edit =
  | L1ReplaceEdit
  | L1RemoveEdit
  | L1InsertEdit;

/** 既存の L1 レコードを置換する。元のレコード番号とレコードハッシュが一致しないときは失敗する。raw_bytes_hex・body_hex・dxf_tags・step のうち形式に対応する 1 つだけを指定する */
export interface L1ReplaceEdit {
  /** 変更の種類 */
  kind: "replace";
  /** 置換する元の L1 レコード番号（0 から数える） */
  record: number;
  /** 置換するレコードの期待するレコードハッシュ（l1:...） */
  hash: string;
  /** レコード全体の新しい原本バイト列（小文字・大文字 16 進）。DXF・SXF・IFC・JWW（ヘッダー・画像・末尾）に使う */
  raw_bytes_hex?: string;
  /** 枠やタグを除いた本体バイト列（16 進）。DWG のオブジェクトデータ（MS の後から CRC の前まで）と、JWW の図形・ブロック定義の本体に使う */
  body_hex?: string;
  /** DXF（ASCII・バイナリ）または対応する DWG レコードの新しいタグ一覧。先頭タグ（コード 0）の種類は元のレコードと一致させる */
  dxf_tags?: L1DxfTagInput[];
  /** SXF・IFC レコードの新しい STEP 構造とパラメーター */
  step?: L1StepEdit;
}

/** 既存の L1 レコードを削除する。構造を区切るレコードは削除できない */
export interface L1RemoveEdit {
  /** 変更の種類 */
  kind: "remove";
  /** 削除する元の L1 レコード番号（0 から数える） */
  record: number;
  /** 削除するレコードの期待するレコードハッシュ（l1:...） */
  hash: string;
}

/** 新しい L1 レコードを挿入する。raw_bytes_hex・body_hex・dxf_tags・step のうち形式に対応する 1 つだけを指定する */
export interface L1InsertEdit {
  /** 変更の種類 */
  kind: "insert";
  /** 挿入位置（この元のレコード番号の手前に挿入する）。DXF では必須、DWG・JWW・SXF・IFC では省略すると末尾（DATA の ENDSEC の手前など）に足す */
  before?: number;
  /** 挿入するレコード全体の生バイト列（16 進）。DXF・SXF・IFC に使う */
  raw_bytes_hex?: string;
  /** 挿入する本体バイト列（16 進）。DWG のオブジェクトデータと JWW の図形本体に使う */
  body_hex?: string;
  /** DXF に挿入するレコードのタグ一覧。最初のタグはグループコード 0、ほかは 0 以外にする */
  dxf_tags?: L1DxfTagInput[];
  /** SXF・IFC に挿入する STEP レコードの構造とパラメーター */
  step?: L1StepEdit;
  /** DWG に挿入するオブジェクトの新しいハンドル（接頭辞なしの 16 進）。既存のハンドルと重複させない */
  handle?: string;
  /** JWW に挿入する図形の MFC CArchive クラス名（CDataSen など） */
  class_name?: string;
  /** JWW に挿入する図形の MFC CArchive スキーマ番号。省略時は既存のクラス定義から引く */
  class_schema?: number;
  /** JWW でブロック定義の中に挿入するときの親ブロック定義のレコード番号 */
  block_record?: number;
}

/** DXF・DWG のタグの入力。value_hex か value_text のどちらか一方を指定する */
export interface L1DxfTagInput {
  /** グループコード */
  code: number;
  /** 値の生バイト列（16 進、改行不可） */
  value_hex?: string;
  /** 値の UTF-8 文字列（改行不可） */
  value_text?: string;
}

/** SXF・IFC の STEP レコードの構造化入力 */
export interface L1StepEdit {
  /** インスタンス番号（#n の n、10 進文字列）。DATA 内の実体や SFC フィーチャでは指定し、HEADER 文では省略する */
  instance?: string;
  /** SFC のフィーチャコメントの開始マーカー（/*SXF・/*SXF3・/*SXF3.1）。通常の STEP 文では省略する */
  sfc_marker?: string;
  /** レコードの形。省略時は parts が 1 件なら entity、2 件以上なら complex */
  form?: L1StepForm;
  /** 部分（名前と引数）の一覧。1 件以上 */
  parts: L1StepPart[];
}

/** L1 トランザクション編集の結果。書き戻したファイルは blobs の file で返す */
export interface L1ApplyResult {
  /** 文書の名前 */
  doc: string;
  /** 形式の名前（dxf・dwg・jww・sxf・ifc） */
  format: string;
  /** 書き戻した後の新しい文書ハッシュ */
  hash: string;
  /** 適用した変更の件数 */
  applied: number;
  /** 書き戻した後の L1 レコード総数 */
  record_count: number;
  /** 挿入または削除により元のレコード番号がずれたか */
  records_shifted: boolean;
}

/** op ごとの要求と結果の型 */
export interface Operations {
  capabilities: { request: CapabilitiesRequest; result: CapabilitiesResult };
  open: { request: OpenRequest; result: OpenResult };
  close: { request: CloseRequest; result: CloseResult };
  describe: { request: DescribeRequest; result: DescribeResult };
  drawing: { request: DrawingRequest; result: DrawingResult };
  entities: { request: EntitiesRequest; result: EntitiesResult };
  calibrations: { request: CalibrationsRequest; result: CalibrationsResult };
  measure_distance: { request: MeasureDistanceRequest; result: MeasureDistanceResult };
  measure: { request: MeasureRequest; result: MeasureResult };
  intersect: { request: IntersectRequest; result: IntersectResult };
  regions: { request: RegionsRequest; result: RegionsResult };
  construct: { request: ConstructRequest; result: ConstructResult };
  apply: { request: ApplyRequest; result: ApplyResult };
  create: { request: CreateRequest; result: CreateResult };
  convert: { request: ConvertRequest; result: ConvertResult };
  convert_estimate: { request: ConvertEstimateRequest; result: ConvertEstimateResult };
  tables: { request: TablesRequest; result: TablesResult };
  scene: { request: SceneRequest; result: SceneResult };
  scene3d: { request: Scene3dRequest; result: Scene3dResult };
  check: { request: CheckRequest; result: CheckResult };
  validate: { request: ValidateRequest; result: ValidateResult };
  review_carry: { request: ReviewCarryRequest; result: ReviewCarryResult };
  review_adopt: { request: ReviewAdoptRequest; result: ReviewAdoptResult };
  review_scene: { request: ReviewSceneRequest; result: ReviewSceneResult };
  building: { request: BuildingRequest; result: BuildingResult };
  building_elements: { request: BuildingElementsRequest; result: BuildingElementsResult };
  building_drawing: { request: BuildingDrawingRequest; result: BuildingDrawingResult };
  ids_check: { request: IdsCheckRequest; result: IdsCheckResult };
  review_adopt_ids: { request: ReviewAdoptIdsRequest; result: ReviewAdoptIdsResult };
  bcf_read: { request: BcfReadRequest; result: BcfReadResult };
  bcf_write: { request: BcfWriteRequest; result: BcfWriteResult };
  civil: { request: CivilRequest; result: CivilResult };
  pointcloud: { request: PointcloudRequest; result: PointcloudResult };
  deviation: { request: DeviationRequest; result: DeviationResult };
  civil_apply: { request: CivilApplyRequest; result: CivilApplyResult };
  civil_drawing: { request: CivilDrawingRequest; result: CivilDrawingResult };
  geo: { request: GeoRequest; result: GeoResult };
  delivery_check: { request: DeliveryCheckRequest; result: DeliveryCheckResult };
  delivery_apply: { request: DeliveryApplyRequest; result: DeliveryApplyResult };
  photo: { request: PhotoRequest; result: PhotoResult };
  boring: { request: BoringRequest; result: BoringResult };
  building_apply: { request: BuildingApplyRequest; result: BuildingApplyResult };
  lift: { request: LiftRequest; result: LiftResult };
  render: { request: RenderRequest; result: RenderResult };
  raster: { request: RasterRequest; result: RasterResult };
  georeference: { request: GeoreferenceRequest; result: GeoreferenceResult };
  scene3d_export: { request: Scene3dExportRequest; result: Scene3dExportResult };
  drawing_diff: { request: DrawingDiffRequest; result: DrawingDiffResult };
  extract_tables: { request: ExtractTablesRequest; result: ExtractTablesResult };
  tiles3d_export: { request: Tiles3dExportRequest; result: Tiles3dExportResult };
  l1_records: { request: L1RecordsRequest; result: L1RecordsResult };
  l1_record: { request: L1RecordRequest; result: L1RecordResult };
  l1_apply: { request: L1ApplyRequest; result: L1ApplyResult };
  apply_deferred: { request: ApplyDeferredRequest; result: ApplyDeferredResult };
  save_deferred: { request: SaveDeferredRequest; result: SaveDeferredResult };
}
