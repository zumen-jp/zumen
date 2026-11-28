// View3D をブラウザーの WebGPU で検査する。画素は表示の確認で、ID・位置・当たりは独立した期待値と照らす。
import { load, readScene3D } from "@zumen-jp/zumen";
import { View3D, View3DError } from "../src/index.js";
import { document, encode, ORIGIN, result, synthetic, topView } from "./fixture.mjs";
import { testExtras } from "./extras.mjs";
import { testGround2D } from "./ground2d.mjs";
import { testPointCloud } from "./pointcloud.mjs";

// 半透明（alpha 0.5）は線形色空間で混色後に sRGB へ変換するため 0.5 → 188 になる。
const RED = [255, 0, 0], SELECTED = [255, 136, 0], GREEN = [0, 255, 0], WHITE = [255, 255, 255], HALF = [188, 188, 255], BLUE = [0, 0, 255];

export async function testView3D(wasmPath, ifc, layers) {
  let assertions = 0;
  const assert = (ok, message) => { assertions++; if (!ok) throw new Error(message); };
  const near = (a, b, message, tolerance = 1e-9) => assert(Math.abs(a - b) <= tolerance, `${message}: ${a} / ${b}`);
  const rejects = (fn, reason, message) => {
    let caught = null;
    try { fn(); } catch (error) { caught = error; }
    assert(caught instanceof View3DError && caught.reason === reason, `${message}: ${caught?.reason ?? caught}`);
  };
  const rejectsAsync = async (fn, reason, message) => {
    let caught = null;
    try { await fn(); } catch (error) { caught = error; }
    assert(caught instanceof View3DError && caught.reason === reason, `${message}: ${caught?.reason ?? caught}`);
  };
  const canvas = Object.assign(globalThis.document.createElement("canvas"), { width: 200, height: 200 });
  canvas.style.cssText = "width:200px;height:200px";
  globalThis.document.body.append(canvas);
  rejects(() => new View3D(canvas), "invalid-input", "直接のコンストラクター呼び出しは拒む");
  {
    const originalGpu = Object.getOwnPropertyDescriptor(Navigator.prototype, "gpu") ?? Object.getOwnPropertyDescriptor(navigator, "gpu");
    try {
      for (const [label, fakeGpu] of [
        ["navigator.gpu なし", undefined],
        ["アダプターなし", { requestAdapter: async () => null }],
        ["デバイス取得失敗", { requestAdapter: async () => ({ requestDevice: async () => { throw new Error("denied"); } }) }],
      ]) {
        Object.defineProperty(navigator, "gpu", { value: fakeGpu, configurable: true });
        await rejectsAsync(() => View3D.create(globalThis.document.createElement("canvas"), { width: 50, height: 50 }), "webgpu-unavailable", `${label}で webgpu-unavailable を返す`);
      }
    } finally {
      if (originalGpu) Object.defineProperty(Navigator.prototype, "gpu", originalGpu);
      delete navigator.gpu;
    }
  }
  const viewer = await View3D.create(canvas, { width: 200, height: 200, shading: "unlit", unresolvedColor: "#00ff00", edgeColor: "#000000", views: [topView()] });
  const shots = new Map();
  const render = () => { shots.clear(); return viewer.render(); };
  const read = async (x, y) => {
    const view = viewer.getState().views.find((v) => x >= v.rect.x && x < v.rect.x + v.rect.width && y >= v.rect.y && y < v.rect.y + v.rect.height);
    if (!view) throw new Error(`ビューの外の画素: ${x},${y}`);
    let shot = shots.get(view.id);
    if (!shot) { shot = await viewer.snapshot(view.id); shots.set(view.id, shot); }
    const lx = Math.floor((x - view.rect.x) * shot.pixelRatio), ly = Math.floor((y - view.rect.y) * shot.pixelRatio);
    const at = (ly * shot.width + lx) * 4;
    return [shot.pixels[at], shot.pixels[at + 1], shot.pixels[at + 2]];
  };
  const pixel = async (x, y, expected, message) => {
    const value = await read(x, y);
    assert(value.every((v, i) => Math.abs(v - expected[i]) <= 3), `${message}: ${value} / ${expected}`);
  };
  render();
  const emptyGeometries = viewer.getStats().geometries;
  const { columns } = synthetic();
  const blob = encode(columns).bytes;
  const input = { blob, result: result(columns), document };
  const timings = {};
  let start = performance.now();
  const report = viewer.setScene(input);
  timings.setSceneMs = performance.now() - start;
  assert(report.drawn.instances === 6 && report.skipped.transparent === 1, `描く配置と透明度 0: ${JSON.stringify(report)}`);
  assert(report.drawn.individual === 2, "反転と非一様な尺度は個別の Mesh");
  assert(report.drawn.batches === 4, `相似の配置をまとめる: ${report.drawn.batches}`);
  assert(report.issues.length === 1 && report.issues[0].reason === "color-unresolved" && report.issues[0].element === "unresolved", "未解決の色を要素つきで返す");
  const state = viewer.getState();
  assert(state === viewer.getState() && Object.isFrozen(state), "変わるまで同じ snapshot");
  assert(state.document === input.document || (state.document.hash === document.hash && state.document.doc === document.doc), "文書の識別");
  assert(state.scene.counts.elements === 7 && state.scene.counts.instances === 7, "形のない要素も数える");

  start = performance.now();
  render();
  timings.renderMs = performance.now() - start;
  start = performance.now();
  await pixel(30, 70, RED, "大きな原点の近くの小さな形");
  timings.gpuFinishMs = performance.now() - start;
  await pixel(30, 130, RED, "同じ要素の 2 つめの配置");
  await pixel(150, 70, RED, "反転した配置");
  await pixel(133, 135, RED, "非一様な尺度の左端");
  await pixel(157, 135, RED, "非一様な尺度の右端");
  await pixel(100, 100, HALF, "半透明");
  await pixel(100, 40, WHITE, "透明度 0 は描かない");
  await pixel(100, 170, GREEN, "未解決の色は代替色");
  await pixel(180, 20, WHITE, "背景");
  await pixel(110, 150, WHITE, "反転した配置は外へはみ出さない");

  // 当たり判定。光線の原点はカメラの f64 の位置、相対位置と距離は独立に求めた値
  const expectHit = (x, y, id, offset) => {
    const { hits } = viewer.hitTest("top", { x, y });
    assert(hits.length >= 1 && hits[0].id === id, `(${x}, ${y}) の当たり: ${hits.map((h) => h.id)}`);
    const hit = hits[0];
    assert(hit.kind === "element" && hit.document.hash === document.hash, "当たりの種類と文書");
    assert(hit.position.origin[0] === ORIGIN[0] && hit.position.origin[1] === ORIGIN[1] && hit.position.origin[2] === 10, "f64 の原点");
    near(hit.distance, 10, "距離");
    offset.forEach((v, k) => near(hit.position.offset[k], v, `相対位置 ${k}`));
    return hit;
  };
  const first = expectHit(30, 70, "red", [-7, 3, -10]);
  const second = expectHit(30, 130, "red", [-7, -3, -10]);
  assert(first.instance === 0 && second.instance === 1, "配置は元のシーンの行");
  expectHit(150, 70, "mirror", [5, 3, -10]);
  expectHit(145, 135, "stretch", [4.5, -3.5, -10]);
  expectHit(100, 100, "half", [0, 0, -10]);
  expectHit(100, 170, "unresolved", [0, -7, -10]);
  assert(viewer.hitTest("top", { x: 100, y: 40 }).hits.length === 0, "透明度 0 は選ばない");
  assert(viewer.hitTest("top", { x: 180, y: 20 }).hits.length === 0, "何もない所");
  rejects(() => viewer.hitTest("top", { x: 201, y: 10 }), "outside-view", "枠の外の点");
  rejects(() => viewer.hitTest("none", { x: 1, y: 1 }), "unknown-view", "未知のビュー");
  rejects(() => viewer.hitTest("top", { x: NaN, y: 1 }), "invalid-input", "有限でない点");

  // 選択と非表示。別文書や未知の ID は読み替えず、状態を変えない
  let notified = 0;
  const off = viewer.subscribe(() => { notified++; });
  viewer.select(document, ["red"]);
  assert(viewer.getState().views[0].selected.length === 1 && viewer.getState().views[0].selected[0] === "red" && notified === 1, "選択の状態と通知");
  render();
  await pixel(30, 70, SELECTED, "選択の色");
  await pixel(30, 130, SELECTED, "同じ要素のすべての配置");
  await pixel(150, 70, RED, "選んでいない要素");
  const before = viewer.getState();
  rejects(() => viewer.select(document, ["missing"]), "unknown-element", "未知の ID");
  rejects(() => viewer.select({ ...document, hash: "1".repeat(64) }, ["red"]), "other-document", "別の版の文書");
  rejects(() => viewer.select({ ...document, doc: "other.ifc" }, ["red"]), "other-document", "別の文書");
  assert(viewer.getState() === before, "断った操作は状態を変えない");
  viewer.select(document, ["mirror", "stretch"]);
  render();
  await pixel(30, 70, RED, "選択を外した色");
  await pixel(150, 70, SELECTED, "個別の Mesh の選択");
  viewer.setHidden(document, ["stretch", "red"]);
  render();
  await pixel(145, 135, WHITE, "個別の Mesh を隠す");
  await pixel(30, 70, WHITE, "まとめ描きの配置を隠す");
  assert(viewer.hitTest("top", { x: 145, y: 135 }).hits.length === 0 && viewer.hitTest("top", { x: 30, y: 70 }).hits.length === 0, "隠した要素は選ばない");
  viewer.setHidden(document, []);
  viewer.select(document, []);
  render();
  await pixel(145, 135, RED, "隠すのをやめる");
  off();

  // 透視投影の光線
  viewer.setViews([{ id: "eye", rect: { x: 0, y: 0, width: 200, height: 200 }, camera: { projection: "perspective", position: [ORIGIN[0], ORIGIN[1], 10], direction: [0, 0, -1], up: [0, 1, 0], fov: 90 } }]);
  const ray = viewer.getRay("eye", { x: 100, y: 100 });
  assert(ray.direction[2] === -1 && ray.offset.every((v) => v === 0), "中心の光線");
  const corner = viewer.getRay("eye", { x: 200, y: 0 });
  near(corner.direction[0], 1 / Math.sqrt(3), "角の光線の x"); near(corner.direction[1], 1 / Math.sqrt(3), "角の光線の y");
  const perspectiveHit = viewer.hitTest("eye", { x: 100, y: 100 }).hits[0];
  assert(perspectiveHit.id === "half", "透視投影の当たり");
  render();
  await pixel(100, 100, HALF, "透視投影の描画");
  // 複数の枠。重なりは断り、前のビューを保つ
  viewer.setViews([topView("left", { x: 0, y: 0, width: 100, height: 200 }), topView("right", { x: 100, y: 0, width: 100, height: 200 })]);
  render();
  await pixel(50, 100, HALF, "左の枠");
  await pixel(150, 100, HALF, "右の枠");
  const views = viewer.getState().views;
  rejects(() => viewer.setViews([topView("a"), topView("b", { x: 50, y: 50, width: 100, height: 100 })]), "invalid-input", "重なる枠");
  rejects(() => viewer.setViews([{ ...topView("a"), camera: { ...topView().camera, up: [0, 0, 2] } }]), "invalid-input", "平行な上方向");
  rejects(() => viewer.setViews([{ ...topView("a"), camera: { ...topView().camera, width: 0 } }]), "invalid-input", "幅 0 の平行投影");
  assert(viewer.getState().views === views, "断ったビューは置き換えない");
  viewer.setViews([topView()]);
  viewer.fit("top");
  const fitted = viewer.getState().views[0].camera;
  assert(fitted.position[2] > 0 && fitted.width > 15, "範囲に合わせる");
  viewer.setViews([topView()]);

  // ビューごとの選択・非表示・色。左右とも red の中心を見る
  const onRed = (id, x) => ({ id, rect: { x, y: 0, width: 100, height: 200 },
    camera: { projection: "orthographic", position: [ORIGIN[0] - 7, ORIGIN[1] + 3, 10], direction: [0, 0, -1], up: [0, 1, 0], width: 10 } });
  viewer.setViews([onRed("left", 0), onRed("right", 100)]);
  viewer.select(document, ["red"], { view: "left" });
  render();
  await pixel(50, 100, SELECTED, "左だけ選ぶ");
  await pixel(150, 100, RED, "右は選ばない");
  viewer.setHidden(document, ["red"], { view: "right" });
  render();
  await pixel(50, 100, SELECTED, "左は隠さない");
  await pixel(150, 100, WHITE, "右だけ隠す");
  assert(viewer.hitTest("left", { x: 50, y: 100 }).hits[0]?.id === "red" && viewer.hitTest("right", { x: 150, y: 100 }).hits.length === 0, "当たりもビューごと");
  rejects(() => viewer.hitTest("left", { x: 150, y: 100 }), "outside-view", "別の枠の点は受けない");
  viewer.setHidden(document, [], { view: "right" });
  viewer.setColors(document, [{ color: "#0000ff", ids: ["red"] }], { view: "right" });
  render();
  await pixel(150, 100, BLUE, "右だけ色を変える");
  await pixel(50, 100, SELECTED, "選択の色が優先する");
  const perView = viewer.getState().views;
  assert(perView[0].selected[0] === "red" && perView[1].selected.length === 0 && perView[1].colored[0].color === "#0000FF" && perView[1].colored[0].ids[0] === "red", "ビューごとの状態");
  rejects(() => viewer.setColors(document, [{ color: "blue", ids: ["red"] }]), "invalid-input", "色の書式");
  rejects(() => viewer.setColors(document, [{ color: "#000000", ids: ["red"] }, { color: "#ffffff", ids: ["red"] }]), "invalid-input", "同じ要素に 2 つの色");
  rejects(() => viewer.select(document, ["red"], { view: "none" }), "unknown-view", "未知のビュー");
  assert(viewer.getState().views === perView, "断った操作はビューを変えない");
  // pixel ratio 2 の画素は snapshot で読み、CSS px の位置と照らす
  viewer.setSize(200, 200, 2);
  const shot = await viewer.snapshot("right");
  assert(shot.width === 200 && shot.height === 400 && shot.pixelRatio === 2, `snapshot の寸法: ${shot.width}x${shot.height}`);
  const at = (x, y) => [...shot.pixels.subarray((y * shot.width + x) * 4, (y * shot.width + x) * 4 + 3)];
  assert(at(100, 200).every((v, i) => Math.abs(v - BLUE[i]) <= 3), `pixel ratio 2 の右の枠: ${at(100, 200)}`);
  assert(at(5, 5).every((v) => v >= 252), "pixel ratio 2 の背景");
  assert(viewer.hitTest("right", { x: 150, y: 100 }).hits[0]?.id === "red", "pixel ratio を変えても CSS px で当てる");
  viewer.setSize(200, 200, 1);

  // 切断面。法線の向きを除き、描画と当たり判定で同じ条件
  viewer.setViews([{ ...topView(), clips: [{ point: [ORIGIN[0] - 7, ORIGIN[1], 0], normal: [1, 0, 0] }] }]);
  render();
  await pixel(25, 70, RED, "切断面の残す側");
  await pixel(35, 70, WHITE, "切断面の除く側");
  await pixel(150, 70, WHITE, "除く側の別の要素");
  assert(viewer.hitTest("top", { x: 25, y: 70 }).hits[0]?.id === "red", "残す側の当たり");
  assert(viewer.hitTest("top", { x: 35, y: 70 }).hits.length === 0 && viewer.hitTest("top", { x: 150, y: 70 }).hits.length === 0, "除く側は当たらない");
  assert(viewer.hitTest("top", { x: 30, y: 70 }).hits[0]?.id === "red", "面の上は残す");
  viewer.setViews([{ ...topView(), box: { min: [ORIGIN[0] - 0.5, ORIGIN[1] - 5, -1], max: [ORIGIN[0] + 5, ORIGIN[1] + 5, 1] } }]);
  render();
  await pixel(100, 100, HALF, "箱の中");
  await pixel(92, 100, WHITE, "箱の外");
  await pixel(30, 70, WHITE, "箱の外の要素");
  assert(viewer.hitTest("top", { x: 100, y: 100 }).hits[0]?.id === "half" && viewer.hitTest("top", { x: 92, y: 100 }).hits.length === 0, "箱の当たり");
  rejects(() => viewer.setViews([{ ...topView(), clips: [{ point: [0, 0, 0], normal: [0, 0, 0] }] }]), "invalid-input", "0 の法線");
  rejects(() => viewer.setViews([{ ...topView(), box: { min: [1, 0, 0], max: [0, 1, 1] } }]), "invalid-input", "逆の箱");
  rejects(() => viewer.setViews([{ ...topView(), clips: Array.from({ length: 11 }, () => ({ point: [0, 0, 0], normal: [0, 0, 1] })), box: { min: [0, 0, 0], max: [1, 1, 1] } }]), "limit", "切断面の数");

  // レビュー文書の 3D の場所との往復。換算可能な単位・任意縦横比は厳密、1:1 互換変換は frame: "contain" で明示
  const reviewed = { ...topView(), camera: { projection: "perspective", position: [ORIGIN[0], ORIGIN[1], 30], direction: [0, 0.1, -1], up: [0, 1, 0], fov: 50 },
    clips: [{ point: [ORIGIN[0] - 7, ORIGIN[1], 0], normal: [1, 0, 0] }], box: { min: [ORIGIN[0] - 9, ORIGIN[1] - 9, -1], max: [ORIGIN[0] + 9, ORIGIN[1] + 9, 1] },
    selected: ["mirror"], visible: true, exceptions: ["stretch"], colored: [{ color: "#80FF0000", ids: ["half"] }] };
  viewer.setViews([reviewed]);
  const exported = viewer.toReviewPlace("top");
  assert(exported.strict && exported.adjustments.length === 0 && exported.issues.length === 0, "m・1:1 は厳密");
  assert(exported.place.camera.field_of_view === 50 && exported.place.camera.aspect_ratio === 1 && exported.place.camera.unit === "meter" && exported.place.clips.length === 7 && exported.place.colored[0].color === "#80FF0000", "カメラ・縦横比・単位・切断面・色");
  const json = JSON.parse(JSON.stringify(exported.place));
  viewer.setViews([topView()]);
  const applied = viewer.applyReviewPlace("top", document, json);
  assert(applied.strict && applied.frame.width === 200, `当てた結果: ${JSON.stringify(applied)}`);
  assert(JSON.stringify(viewer.toReviewPlace("top").place) === JSON.stringify(exported.place), "レビューの場所を往復する");
  viewer.setViews([{ ...topView(), selected: ["mirror"] }]);
  render();
  await pixel(150, 70, SELECTED, "要素の状態を持つビュー");
  const missing = viewer.applyReviewPlace("top", document, { kind: "3d", selected: [{ id: "red" }, { id: "nope" }], colored: [{ color: "#00FF00", elements: [{ id: "red" }] }, { color: "#0000FF", elements: [{ id: "red" }] }] });
  const reasons = missing.issues.map((i) => i.reason).join(",");
  assert(!missing.strict && reasons === "element-missing,color-overridden" && missing.issues[0].elements[0] === "nope", `見つからない要素と重なる色: ${reasons}`);
  assert(viewer.getState().views[0].selected.join() === "red" && viewer.getState().views[0].colored[0].color === "#0000FF", "見つかった要素だけ採る");
  const hashed = viewer.applyReviewPlace("top", document, { kind: "3d", selected: [{ id: "red", hash: "a" }, { id: "mirror", hash: "b" }] }, { hashes: new Map([["red", "a"], ["mirror", "c"]]) });
  assert(hashed.issues[0].reason === "element-changed" && viewer.getState().views[0].selected.join() === "red", "ハッシュの違う要素は採らない");
  rejects(() => viewer.applyReviewPlace("top", { ...document, doc: "other.ifc" }, json), "other-document", "別文書の場所");
  rejects(() => viewer.applyReviewPlace("top", document, { ...json, camera: { ...json.camera, up: [0, 0.1, -1] } }), "invalid-input", "平行な方向");
  rejects(() => viewer.applyReviewPlace("top", document, { ...json, camera: { ...json.camera, projection: "fisheye" } }), "invalid-input", "未知の投影");
  rejects(() => viewer.applyReviewPlace("top", document, { ...json, camera: { ...json.camera, aspect_ratio: 0 } }), "invalid-input", "非正の縦横比");
  rejects(() => viewer.applyReviewPlace("top", document, { ...json, camera: { ...json.camera, aspect_ratio: -1.5 } }), "invalid-input", "負の縦横比");
  rejects(() => viewer.applyReviewPlace("top", document, { ...json, camera: { ...json.camera, unit: "yard" } }), "invalid-input", "未知の単位名");
  rejects(() => viewer.applyReviewPlace("top", document, { ...json, camera: { ...json.camera, unit: "unknown" } }), "unit-unknown", "単位不明のカメラは推測せず拒む");
  rejects(() => viewer.applyReviewPlace("top", document, { kind: "2d" }), "invalid-input", "2D の場所");
  viewer.setViews([{ ...topView("wide", { x: 0, y: 50, width: 200, height: 100 }), camera: { ...reviewed.camera } }]);
  const wideExact = viewer.toReviewPlace("wide");
  assert(wideExact.strict && wideExact.adjustments.length === 0 && wideExact.issues.length === 0, "任意縦横比の exact 書き出しは厳密");
  assert(wideExact.place.camera.aspect_ratio === 2 && wideExact.place.camera.field_of_view === 50 && wideExact.place.camera.unit === "meter", "任意縦横比をそのまま保持");
  const wideApplied = viewer.applyReviewPlace("wide", document, JSON.parse(JSON.stringify(wideExact.place)));
  assert(wideApplied.strict && wideApplied.adjustments.length === 0 && wideApplied.frame.width === 200 && wideApplied.frame.height === 100, "同じ縦横比へそのまま戻す");
  // 異なる縦横比のビューへ当てるときは aspect-ratio 調整で元の視野を収める
  viewer.setViews([{ ...topView("narrow", { x: 0, y: 0, width: 100, height: 100 }), camera: { ...reviewed.camera } }]);
  const fittedAspect = viewer.applyReviewPlace("narrow", document, wideExact.place);
  const expectedNarrowFov = (2 * Math.atan(Math.tan((50 * Math.PI) / 360) * 2) * 180) / Math.PI;
  assert(!fittedAspect.strict && fittedAspect.adjustments[0].reason === "aspect-ratio" && fittedAspect.frame.width === 100 && fittedAspect.frame.height === 50, "異なる縦横比は contain で収める");
  near(fittedAspect.adjustments[0].to, expectedNarrowFov, "異なる縦横比の視野角", 1e-9);
  viewer.setViews([{ ...topView("wide", { x: 0, y: 50, width: 200, height: 100 }), camera: { ...reviewed.camera } }]);
  const contained = viewer.toReviewPlace("wide", { frame: "contain" });
  const widened = (2 * Math.atan(Math.tan((50 * Math.PI) / 360) * 2) * 180) / Math.PI;
  near(contained.place.camera.field_of_view, widened, "枠を含む正方形の視野角", 1e-9);
  assert(!contained.strict && contained.adjustments[0].reason === "square-frame" && contained.place.camera.aspect_ratio === undefined, "contain は 1:1 互換調整を返す");
  const tall = viewer.applyReviewPlace("wide", document, { kind: "3d", camera: { projection: "orthographic", width: 4, position: [0, 0, 1], direction: [0, 0, -1], up: [0, 1, 0] } });
  assert(tall.adjustments[0].field === "camera.width" && tall.adjustments[0].to === 8 && tall.frame.width === 100 && tall.frame.x === 50 && tall.issues.some((i) => i.reason === "aspect-ratio-missing"), "正方形を枠に収め縦横比欠落を報告");
  // 単位が未対応・不明なシーンは推測せず unit-unknown を報告・拒否する
  viewer.setScene({ ...input, result: { ...input.result, unit: { kind: "LENGTHUNIT", name: "CUSTOM" } } });
  const unknownExport = viewer.toReviewPlace("wide");
  assert(!unknownExport.strict && unknownExport.place.camera.unit === "unknown" && unknownExport.issues[0]?.reason === "unit-unknown", "単位不明のシーンは unit-unknown を報告");
  rejects(() => viewer.applyReviewPlace("wide", document, wideExact.place), "unit-unknown", "単位不明のシーンへは換算せず拒む");
  viewer.setScene(input);
  viewer.setViews([topView()]);

  // 不正な列・参照・非有限値・応答の食い違いは、前のシーンを保つ
  render();
  await pixel(30, 70, RED, "差し替え前");
  const nan = encode(columns); nan.view.setFloat32(nan.starts.vertex_xyz, NaN, true);
  const badReference = encode(columns); badReference.view.setUint32(badReference.starts.instance_meshes, 9, true);
  const kept = viewer.getState();
  rejects(() => viewer.setScene({ ...input, blob: nan.bytes }), "invalid-scene", "有限でない値");
  rejects(() => viewer.setScene({ ...input, blob: badReference.bytes }), "invalid-scene", "範囲外の参照");
  rejects(() => viewer.setScene({ ...input, blob: blob.subarray(0, 100) }), "invalid-scene", "途中で切れた blob");
  rejects(() => viewer.setScene({ ...input, result: { ...input.result, counts: { ...input.result.counts, instances: 8 } } }), "invalid-input", "応答の数の食い違い");
  rejects(() => viewer.setScene({ ...input, result: { ...input.result, doc: "other.ifc" } }), "invalid-input", "応答と文書の食い違い");
  rejects(() => viewer.setScene({ ...input, extra: 1 }), "invalid-input", "未知の項目");
  rejects(() => viewer.setScene({ ...input, document: { ...document, hash: "" } }), "invalid-input", "空のハッシュ");
  assert(viewer.getState() === kept, "失敗した差し替えは状態を変えない");
  render();
  await pixel(30, 70, RED, "失敗後も前のシーンを描く");

  // 資源の上限。別の Canvas の表示部品で確かめる
  for (const [limits, message] of [[{ instances: 6 }, "インスタンス"], [{ gpuBytes: 200 }, "GPU のバイト数"], [{ work: 5 }, "作業量"], [{ readWork: 10 }, "読み手の作業量"], [{ readBytes: 100 }, "読み手のバイト数"]]) {
    const spare = Object.assign(globalThis.document.createElement("canvas"), { width: 50, height: 50 });
    const limited = await View3D.create(spare, { width: 50, height: 50, limits });
    try { rejects(() => limited.setScene(input), "limit", message); } finally { limited.destroy(); }
  }
  const spare = Object.assign(globalThis.document.createElement("canvas"), { width: 50, height: 50 });
  await rejectsAsync(() => View3D.create(spare, { width: 5000, height: 5000 }), "limit", "Canvas の画素数");
  await rejectsAsync(() => View3D.create(spare, { width: 50, height: 50, limits: { nope: 1 } }), "invalid-input", "未知の上限");
  await rejectsAsync(() => View3D.create(spare, { width: 50, height: 50, background: "red" }), "invalid-input", "色の書式");
  const twoDimensional = globalThis.document.createElement("canvas"); twoDimensional.getContext("2d");
  await rejectsAsync(() => View3D.create(twoDimensional, { width: 50, height: 50 }), "webgpu-unavailable", "WebGPU を使えない Canvas");

  // 差し替えを繰り返しても資源が増え続けない
  const settled = viewer.getStats().geometries;
  for (let i = 0; i < 10; i++) { viewer.setScene(input); render(); }
  assert(viewer.getStats().geometries === settled, `差し替えで資源が増えない: ${viewer.getStats().geometries} / ${settled}`);
  viewer.setScene(null);
  render();
  assert(viewer.getStats().geometries === emptyGeometries && emptyGeometries < settled, `シーンを外せば資源を解放する: ${viewer.getStats().geometries} / ${emptyGeometries}`);
  await pixel(30, 70, WHITE, "シーンなし");
  viewer.setScene(input);

  // デバイス喪失の通知と保護（独立した GPUDevice で確かめる）
  let contextLoss = "unavailable";
  const lossAdapter = (await globalThis.navigator.gpu?.requestAdapter())
    ?? (await globalThis.navigator.gpu?.requestAdapter({ fallbackAdapter: true }));
  if (lossAdapter) {
    const lossDevice = await lossAdapter.requestDevice();
    const lossCanvas = Object.assign(globalThis.document.createElement("canvas"), { width: 50, height: 50 });
    const lossViewer = await View3D.create(lossCanvas, {
      width: 50, height: 50, device: lossDevice,
      views: [topView("loss", { x: 0, y: 0, width: 50, height: 50 })],
    });
    try {
      const lost = new Promise((resolve) => lossViewer.on("contextlost", resolve));
      lossDevice.destroy();
      await lost;
      assert(lossViewer.getState().contextLost && lossViewer.render() === false, "失ったデバイスでは描かない");
      await rejectsAsync(() => lossViewer.snapshot("loss"), "context-lost", "失ったデバイスでは snapshot を拒む");
      contextLoss = "checked";
    } finally {
      lossViewer.destroy();
    }
  }

  // 破棄。予約・購読・通知を外し、二度目は何もしない
  let finalState = null;
  viewer.subscribe((value) => { finalState = value; });
  viewer.on("render", () => {});
  viewer.invalidate();
  assert(viewer.getStats().frame && viewer.getStats().subscribers === 1, "予約と購読");
  viewer.destroy();
  viewer.destroy();
  assert(finalState?.destroyed === true && viewer.getState().destroyed, "破棄を通知する");
  rejects(() => viewer.render(), "destroyed", "破棄後は描かない");
  rejects(() => viewer.setScene(input), "destroyed", "破棄後は差し替えない");

  // コアが作った ZMS3（建物の写像・大きな座標・形のない要素）と列を照らす
  const zumen = await load(fetch(wasmPath));
  const session = zumen.open();
  let core;
  try {
    session.push(ifc.name, ifc.text);
    session.call({ v: 1, op: "open", input: ifc.name });
    const hash = session.call({ v: 1, op: "building", doc: ifc.name }).result.hash;
    const response = session.call({ v: 1, op: "scene3d", doc: ifc.name, tolerance: 1 }).result;
    const bytes = session.take(response.blob);
    const scene = readScene3D(bytes);
    const coreCanvas = Object.assign(globalThis.document.createElement("canvas"), { width: 200, height: 200 });
    globalThis.document.body.append(coreCanvas);
    const coreViewer = await View3D.create(coreCanvas, { width: 200, height: 200, views: [{ id: "iso", rect: { x: 0, y: 0, width: 200, height: 200 }, camera: { projection: "perspective", position: [0, 0, 0], direction: [1, 1, -1], up: [0, 0, 1], fov: 45 } }] });
    try {
      const coreDocument = { doc: ifc.name, format: "ifc", hash };
      start = performance.now();
      const coreReport = coreViewer.setScene({ blob: bytes, result: response, document: coreDocument });
      const setSceneMs = performance.now() - start;
      assert(coreReport.drawn.instances + coreReport.skipped.transparent === scene.rows("instance_meshes"), "コアの配置をすべて扱う");
      const counts = coreViewer.getState().scene.counts;
      for (const key of Object.keys(response.counts)) assert(counts[key] === response.counts[key], `コアの列の数 ${key}`);
      const ids = Array.from({ length: scene.rows("element_ids") }, (_, row) => scene.element(row).id);
      coreViewer.select(coreDocument, ids);
      assert(coreViewer.getState().views[0].selected.length === ids.length, "コアの要素 ID をすべて選べる");
      const isoExport = coreViewer.toReviewPlace("iso");
      assert(isoExport.strict && isoExport.place.camera.unit === "millimeter" && isoExport.place.camera.aspect_ratio === 1 && isoExport.issues.length === 0, "mm の文書も厳密な往復の対象");
      coreViewer.select(coreDocument, []);
      coreViewer.fit("iso");
      start = performance.now();
      coreViewer.render();
      const renderMs = performance.now() - start;
      const isoShot = await coreViewer.snapshot("iso");
      const readIso = (x, y) => {
        const at = (y * isoShot.width + x) * 4;
        return [isoShot.pixels[at], isoShot.pixels[at + 1], isoShot.pixels[at + 2]];
      };
      // 格子の点で、描いた画素と当たりの有無を比べる。当たりはコアの要素 ID に限る
      let drawn = 0, hit = 0, agree = 0;
      const found = new Set();
      for (let y = 5; y < 200; y += 10) {
        for (let x = 5; x < 200; x += 10) {
          const painted = !readIso(x, y).every((v) => v === 255);
          const { hits } = coreViewer.hitTest("iso", { x: x + 0.5, y: y + 0.5 });
          for (const h of hits) { assert(ids.includes(h.id), "当たりはコアの要素 ID"); found.add(h.id); }
          drawn += painted; hit += hits.length > 0; agree += painted === (hits.length > 0);
        }
      }
      assert(drawn > 0 && hit > 0 && agree >= 380, `描画と当たりの一致: ${drawn} ${hit} ${agree}`);
      core = { elements: ids.length, instances: scene.rows("instance_meshes"), meshes: scene.rows("mesh_vertices"), bytes: bytes.length,
        gpuBytes: coreReport.gpuBytes, setSceneMs, renderMs, grid: { drawn, hit, agree, elements: found.size } };
    } finally { coreViewer.destroy(); coreCanvas.remove(); }

    // m・プロジェクト空間・1:1 の枠で、コアの bcf_write と bcf_read を通して BCF 2.1・3.0 を往復する
    const metre = ifc.text.replace("IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.)", "IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)");
    assert(metre !== ifc.text, "m の IFC を作る");
    session.push("m.ifc", metre);
    session.call({ v: 1, op: "open", input: "m.ifc" });
    const metreHash = session.call({ v: 1, op: "building", doc: "m.ifc" }).result.hash;
    const metreScene = session.call({ v: 1, op: "scene3d", doc: "m.ifc", tolerance: 0.001 }).result;
    const metreDocument = { doc: "m.ifc", format: "ifc", hash: metreHash };
    const bcfCanvas = Object.assign(globalThis.document.createElement("canvas"), { width: 200, height: 200 });
    globalThis.document.body.append(bcfCanvas);
    const bcfViewer = await View3D.create(bcfCanvas, { width: 200, height: 200, views: [{ id: "bcf", rect: { x: 0, y: 0, width: 200, height: 200 }, camera: { projection: "perspective", position: [0, 0, 0], direction: [1, 1, -1], up: [0, 0, 1], fov: 45 } }] });
    const bcf = {};
    try {
      bcfViewer.setScene({ blob: session.take(metreScene.blob), result: metreScene, document: metreDocument });
      bcfViewer.fit("bcf");
      const [wallA, wallB, column] = ["0000000000000000000050", "0000000000000000000060", "0000000000000000000070"];
      const fittedView = bcfViewer.getState().views[0];
      bcfViewer.setViews([{ ...fittedView, clips: [{ point: [1e9, 3, 0.5], normal: [0, 0, 1] }],
        selected: [wallA], visible: true, exceptions: [column], colored: [{ color: "#FF00FF", ids: [wallB] }] }]);
      const before = bcfViewer.toReviewPlace("bcf");
      assert(before.strict, `m・1:1 の場所は厳密: ${JSON.stringify(before.issues)}`);
      // push は同じ名前に足していくので、入力ごとに名前を変える
      const review = (place) => JSON.stringify({ format: "zumen-review", version: 1, targets: [{ id: "model", format: "ifc", hash: metreHash, name: "m.ifc" }],
        topics: [{ id: "t-1", title: "3D", status: "open", locations: [{ id: "t-1/l1", target: "model", ...place }] }] });
      for (const projection of ["perspective", "orthographic"]) {
        if (projection === "orthographic") {
          const v = bcfViewer.getState().views[0];
          bcfViewer.setViews([{ ...v, camera: { projection: "orthographic", position: v.camera.position, direction: v.camera.direction, up: v.camera.up, width: 12.5 } }]);
        }
        const expected = bcfViewer.toReviewPlace("bcf").place;
        session.push(`review-${projection}.json`, review(expected));
        for (const version of ["2.1", "3.0"]) {
          const name = `view-${version}-${projection}.bcf`;
          const written = session.call({ v: 1, op: "bcf_write", review: `review-${projection}.json`, target: "model", kind: "Issue", author: "a", date: "2026-11-17T00:00:00Z", version });
          session.push(name, session.take(written.blobs.find((b) => b.kind === "file").id));
          const read = session.call({ v: 1, op: "bcf_read", doc: "m.ifc", input: name, target: "model" });
          const text = new TextDecoder().decode(session.take(read.blobs.find((b) => b.kind === "file").id));
          const location = JSON.parse(text).topics[0].locations[0];
          const other = bcfViewer.getState().views[0];
          bcfViewer.setViews([{ ...other, camera: { projection: "perspective", position: [0, 0, 0], direction: [0, 1, 0], up: [0, 0, 1], fov: 30 }, clips: [], selected: [], exceptions: [], colored: [] }]);
          const applied = bcfViewer.applyReviewPlace("bcf", metreDocument, location);
          assert(applied.adjustments.length === 0 && applied.issues.every((i) => i.reason === "hash-unchecked"), `BCF ${version} を当てた報告: ${JSON.stringify(applied.issues)}`);
          const after = bcfViewer.toReviewPlace("bcf").place;
          const plain = (place) => JSON.stringify({ ...place, selected: place.selected.map((r) => r.id), exceptions: place.exceptions.map((r) => r.id),
            colored: place.colored.map((c) => ({ color: c.color, ids: c.elements.map((r) => r.id) })) });
          assert(plain(after) === plain(expected), `BCF ${version}・${projection} の往復: ${plain(after)} / ${plain(expected)}`);
          bcf[`${version}/${projection}`] = applied.issues.find((i) => i.reason === "hash-unchecked")?.count ?? 0;
        }
      }
      bcfViewer.render();
    } finally { bcfViewer.destroy(); bcfCanvas.remove(); }

    // mm 単位・任意縦横比（16:9・4:3・9:16）の複数ビューで BCF 2.1・3.0 の透視・平行投影・切断面を往復する
    const multiCanvas = Object.assign(globalThis.document.createElement("canvas"), { width: 320, height: 180 });
    globalThis.document.body.append(multiCanvas);
    const mmDocument = { doc: ifc.name, format: "ifc", hash };
    const multiViews = [
      { id: "wide16x9", rect: { x: 0, y: 0, width: 160, height: 90 },
        camera: { projection: "perspective", position: [-5000, 2500, 1500], direction: [1, 0, 0], up: [0, 0, 1], fov: 55 },
        clips: [{ point: [0, 0, 1200], normal: [0, 0, 1] }, { point: [2500, -1000, 500], normal: [-1, 0, 0] }],
        selected: ["0000000000000000000050"], visible: true, exceptions: ["0000000000000000000070"],
        colored: [{ color: "#FF00FF", ids: ["0000000000000000000060"] }] },
      { id: "std4x3", rect: { x: 160, y: 0, width: 120, height: 90 },
        camera: { projection: "orthographic", position: [0, 0, 10000], direction: [0, 0, -1], up: [0, 1, 0], width: 12000 },
        clips: [{ point: [500, 3000, 0], normal: [0, -1, 0] }],
        selected: ["0000000000000000000060"], visible: false, exceptions: ["0000000000000000000050", "0000000000000000000060"],
        colored: [{ color: "#8040E0D0", ids: ["0000000000000000000050"] }] },
      { id: "tall9x16", rect: { x: 0, y: 90, width: 45, height: 80 },
        camera: { projection: "orthographic", position: [-8000, 1000, 4000], direction: [1, 0, 0], up: [0, 0, 1], width: 9000 },
        clips: [{ point: [1500, 0, 2000], normal: [0, 0, 1] }],
        selected: ["0000000000000000000070"], visible: true, exceptions: [], colored: [] },
    ];
    const multiViewer = await View3D.create(multiCanvas, { width: 320, height: 180 });
    try {
      const mmSceneResp = session.call({ v: 1, op: "scene3d", doc: ifc.name, tolerance: 1 }).result;
      multiViewer.setScene({ blob: session.take(mmSceneResp.blob), result: mmSceneResp, document: mmDocument });
      multiViewer.setViews(multiViews);
      let multiSerial = 0;
      const assertPlaceClose = (actual, expected, message, tol = 1e-6) => {
        assert(actual.camera.projection === expected.camera.projection, `${message}: projection`);
        for (let k = 0; k < 3; k++) {
          near(actual.camera.position[k], expected.camera.position[k], `${message}: pos[${k}]`, tol);
          near(actual.camera.direction[k], expected.camera.direction[k], `${message}: dir[${k}]`, tol);
          near(actual.camera.up[k], expected.camera.up[k], `${message}: up[${k}]`, tol);
        }
        if (expected.camera.projection === "perspective") near(actual.camera.field_of_view, expected.camera.field_of_view, `${message}: fov`, tol);
        else near(actual.camera.width, expected.camera.width, `${message}: width`, tol);
        assert(actual.clips.length === expected.clips.length, `${message}: clips.length`);
        for (let i = 0; i < expected.clips.length; i++) {
          for (let k = 0; k < 3; k++) {
            near(actual.clips[i].point[k], expected.clips[i].point[k], `${message}: clip[${i}].point[${k}]`, tol);
            near(actual.clips[i].normal[k], expected.clips[i].normal[k], `${message}: clip[${i}].normal[${k}]`, tol);
          }
        }
        assert(actual.visible === expected.visible, `${message}: visible`);
        assert(actual.selected.map((r) => r.id).join() === expected.selected.map((r) => r.id).join(), `${message}: selected`);
        assert(actual.exceptions.map((r) => r.id).join() === expected.exceptions.map((r) => r.id).join(), `${message}: exceptions`);
        assert(JSON.stringify(actual.colored.map((c) => ({ color: c.color, ids: c.elements.map((r) => r.id) })))
          === JSON.stringify(expected.colored.map((c) => ({ color: c.color, ids: c.elements.map((r) => r.id) }))), `${message}: colored`);
      };
      for (const viewDef of multiViews) {
        const exportedMm = multiViewer.toReviewPlace(viewDef.id);
        assert(exportedMm.strict && exportedMm.place.camera.unit === "millimeter", `mm・${viewDef.id} は厳密`);
        near(exportedMm.place.camera.aspect_ratio, viewDef.rect.width / viewDef.rect.height, `${viewDef.id} 縦横比`, 1e-12);
        const revName = `mm-review-${++multiSerial}.json`;
        session.push(revName, JSON.stringify({
          format: "zumen-review", version: 1,
          targets: [{ id: "model", format: "ifc", hash, name: ifc.name }],
          topics: [{ id: `t-mm-${multiSerial}`, title: `mm ${viewDef.id}`, status: "open",
            locations: [{ id: `t-mm-${multiSerial}/l1`, target: "model", ...exportedMm.place }] }],
        }));
        // BCF 3.0: 単位指定あり（millimeter）と単位省略（m -> View3D が mm へ換算）の両方で完全往復する
        const bcf30Name = `mm-30-${multiSerial}.bcf`;
        const w30 = session.call({ v: 1, op: "bcf_write", review: revName, target: "model", kind: "Issue", author: "a", date: "2026-11-28T00:00:00Z", version: "3.0" });
        assert(w30.diagnostics.every((d) => d.code === "bcf.value.assumed"), `BCF 3.0 書き出し診断: ${JSON.stringify(w30.diagnostics)}`);
        session.push(bcf30Name, session.take(w30.blobs.find((b) => b.kind === "file").id));
        for (const readUnit of ["millimeter", undefined]) {
          const req = { v: 1, op: "bcf_read", doc: ifc.name, input: bcf30Name, target: "model", ...(readUnit ? { unit: readUnit } : {}) };
          const r30 = session.call(req);
          assert(r30.diagnostics.length === 0, `BCF 3.0 読み込み診断: ${JSON.stringify(r30.diagnostics)}`);
          const loc = JSON.parse(new TextDecoder().decode(session.take(r30.blobs.find((b) => b.kind === "file").id))).topics[0].locations[0];
          assert(loc.camera.unit === readUnit, `readUnit=${readUnit}: ${loc.camera.unit}`);
          near(loc.camera.aspect_ratio, viewDef.rect.width / viewDef.rect.height, "BCF 3.0 縦横比", 1e-12);
          // ビューを一旦別カメラに壊してから復元する
          multiViewer.setViews(multiViewer.getState().views.map((v) => (v.id === viewDef.id
            ? { ...v, camera: { projection: "perspective", position: [0, 0, 0], direction: [0, 1, 0], up: [0, 0, 1], fov: 30 }, clips: [], selected: [], exceptions: [], colored: [] }
            : v)));
          const applied30 = multiViewer.applyReviewPlace(viewDef.id, mmDocument, loc);
          assert(applied30.adjustments.length === 0 && applied30.issues.every((i) => i.reason === "hash-unchecked"), `BCF 3.0 適用報告 (${viewDef.id}): ${JSON.stringify(applied30)}`);
          assert(applied30.frame.width === viewDef.rect.width && applied30.frame.height === viewDef.rect.height, `${viewDef.id} 枠一致`);
          assertPlaceClose(multiViewer.toReviewPlace(viewDef.id).place, exportedMm.place, `mm BCF 3.0 ${viewDef.id} (${readUnit ?? "m"})`);
        }
        // BCF 2.1: 縦横比欠落を bcf.aspect-ratio.dropped で報告。横長ビュー（16:9・4:3）はカメラと切断面が一致復元する
        const bcf21Name = `mm-21-${multiSerial}.bcf`;
        const w21 = session.call({ v: 1, op: "bcf_write", review: revName, target: "model", kind: "Issue", author: "a", date: "2026-11-28T00:00:00Z", version: "2.1" });
        assert(w21.diagnostics.some((d) => d.code === "bcf.aspect-ratio.dropped" && d.params?.reason === "bcf-2.1"), `BCF 2.1 縦横比欠落診断: ${JSON.stringify(w21.diagnostics)}`);
        session.push(bcf21Name, session.take(w21.blobs.find((b) => b.kind === "file").id));
        const r21 = session.call({ v: 1, op: "bcf_read", doc: ifc.name, input: bcf21Name, target: "model", unit: "millimeter" });
        assert(r21.diagnostics.length === 0, `BCF 2.1 読み込み診断: ${JSON.stringify(r21.diagnostics)}`);
        const loc21 = JSON.parse(new TextDecoder().decode(session.take(r21.blobs.find((b) => b.kind === "file").id))).topics[0].locations[0];
        assert(loc21.camera.aspect_ratio === undefined && loc21.camera.unit === "millimeter", "BCF 2.1 は aspect_ratio なし・mm");
        multiViewer.setViews(multiViewer.getState().views.map((v) => (v.id === viewDef.id
          ? { ...v, camera: { projection: "perspective", position: [0, 0, 0], direction: [0, 1, 0], up: [0, 0, 1], fov: 30 }, clips: [], selected: [], exceptions: [], colored: [] }
          : v)));
        const applied21 = multiViewer.applyReviewPlace(viewDef.id, mmDocument, loc21);
        assert(applied21.issues.some((i) => i.reason === "aspect-ratio-missing"), `BCF 2.1 は縦横比欠落を報告 (${viewDef.id})`);
        if (viewDef.rect.width >= viewDef.rect.height) {
          assertPlaceClose(multiViewer.toReviewPlace(viewDef.id).place, exportedMm.place, `mm BCF 2.1 ${viewDef.id}`);
        }
      }
      multiViewer.render();
      bcf["mm/multi"] = multiViews.length;
    } finally { multiViewer.destroy(); multiCanvas.remove(); }

    // cm・inch・foot の各文書単位でも toReviewPlace -> bcf_write -> bcf_read -> applyReviewPlace が往復一致する
    for (const [label, unitSpec, expectedUnit] of [
      ["cm", "IFCSIUNIT(*,.LENGTHUNIT.,.CENTI.,.METRE.)", "centimeter"],
      ["inch", "IFCDIMENSIONALEXPONENTS(1,0,0,0,0,0,0);\n#13=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);\n#14=IFCMEASUREWITHUNIT(IFCLENGTHMEASURE(0.0254),#13);\n#15=IFCCONVERSIONBASEDUNIT(#12,.LENGTHUNIT.,'INCH',#14)", "inch"],
      ["foot", "IFCDIMENSIONALEXPONENTS(1,0,0,0,0,0,0);\n#13=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);\n#14=IFCMEASUREWITHUNIT(IFCLENGTHMEASURE(0.3048),#13);\n#15=IFCCONVERSIONBASEDUNIT(#12,.LENGTHUNIT.,'FOOT',#14)", "foot"],
    ]) {
      const unitIfc = label === "cm"
        ? ifc.text.replace("IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.)", unitSpec)
        : ifc.text
            .replace("#11=IFCUNITASSIGNMENT((#12));", "#11=IFCUNITASSIGNMENT((#15));")
            .replace("#12=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);", `#12=${unitSpec};`);
      assert(unitIfc !== ifc.text, `${label} の IFC を作る`);
      const docName = `${label}.ifc`;
      session.push(docName, unitIfc);
      session.call({ v: 1, op: "open", input: docName });
      const uHash = session.call({ v: 1, op: "building", doc: docName }).result.hash;
      const uScene = session.call({ v: 1, op: "scene3d", doc: docName, tolerance: 0.01 }).result;
      const uDoc = { doc: docName, format: "ifc", hash: uHash };
      const uCanvas = Object.assign(globalThis.document.createElement("canvas"), { width: 160, height: 90 });
      globalThis.document.body.append(uCanvas);
      const uViewer = await View3D.create(uCanvas, {
        width: 160, height: 90,
        views: [{ id: "u", rect: { x: 0, y: 0, width: 160, height: 90 },
          camera: { projection: "orthographic", position: [120, -80, 60], direction: [0, 1, 0], up: [0, 0, 1], width: 160 },
          clips: [{ point: [10, 20, 30], normal: [0, 0, 1] }] }],
      });
      try {
        uViewer.setScene({ blob: session.take(uScene.blob), result: uScene, document: uDoc });
        const exp = uViewer.toReviewPlace("u");
        assert(exp.strict && exp.place.camera.unit === expectedUnit, `${label} 単位認識: ${JSON.stringify(exp)}`);
        const rName = `rev-${label}.json`;
        session.push(rName, JSON.stringify({
          format: "zumen-review", version: 1,
          targets: [{ id: "model", format: "ifc", hash: uHash, name: docName }],
          topics: [{ id: `t-${label}`, title: label, status: "open", locations: [{ id: `t-${label}/l1`, target: "model", ...exp.place }] }],
        }));
        const w = session.call({ v: 1, op: "bcf_write", review: rName, target: "model", kind: "Issue", author: "a", date: "2026-11-28T00:00:00Z", version: "3.0" });
        const bName = `u-${label}.bcf`;
        session.push(bName, session.take(w.blobs.find((b) => b.kind === "file").id));
        const r = session.call({ v: 1, op: "bcf_read", doc: docName, input: bName, target: "model", unit: expectedUnit });
        const loc = JSON.parse(new TextDecoder().decode(session.take(r.blobs.find((b) => b.kind === "file").id))).topics[0].locations[0];
        uViewer.setViews([{ id: "u", rect: { x: 0, y: 0, width: 160, height: 90 }, camera: { projection: "perspective", position: [0, 0, 0], direction: [1, 0, 0], up: [0, 0, 1], fov: 40 }, clips: [] }]);
        const app = uViewer.applyReviewPlace("u", uDoc, loc);
        assert(app.strict, `${label} 往復 strict: ${JSON.stringify(app)}`);
        const back = uViewer.toReviewPlace("u").place;
        for (let k = 0; k < 3; k++) {
          near(back.camera.position[k], exp.place.camera.position[k], `${label} pos[${k}]`, 1e-9);
          near(back.clips[0].point[k], exp.place.clips[0].point[k], `${label} clip[${k}]`, 1e-9);
        }
        near(back.camera.width, exp.place.camera.width, `${label} width`, 1e-9);
        bcf[label] = expectedUnit;
      } finally { uViewer.destroy(); uCanvas.remove(); }
    }
    core.bcf = bcf;
  } finally { session.close(); }

  canvas.remove();
  const added = await testExtras();
  assertions += added.assertions;
  const ground = await testGround2D();
  assertions += ground.assertions;
  const cloud = await testPointCloud(wasmPath, layers);
  assertions += cloud.assertions;
  const memory = globalThis.performance?.memory?.usedJSHeapSize ?? null;
  return { assertions, contextLoss, timings, bytes: { blob: blob.length, gpu: report.gpuBytes }, memory, core, extras: added.extras, pointcloud: cloud.timings };
}
