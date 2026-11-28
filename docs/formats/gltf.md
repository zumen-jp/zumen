# glTF 2.0（GLB）

[glTF 2.0 仕様](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html)に従い、`zumen-scene3d` が建物（IFC・ST-Bridge）・地物（CityGML など）・地形（J-LandXML の TIN・GeoTIFF の DEM）の評価済み 3D メッシュを、単一ファイルのバイナリ GLB（`.glb`）で書き出します。glTF の読み取りは持ちません。

## 符号化と座標系

- **コンテナー**: 12 バイトの GLB ヘッダー（`glTF`・バージョン 2・全体のバイト長）に続けて、4 バイト境界へ空白（`0x20`）で整列した JSON チャンクを置きます。三角形が 1 個以上あるときは、4 バイト境界へ `0x00` で整列した BIN チャンクを続けます。
- **座標系と単位**: すべての座標をメートルへ換算し、Z が上のプロジェクト座標から glTF の Y が上の右手系へ `(x, y, z) -> (x, z, -y)` で変換します。行列式が +1 の回転であるため、三角形の反時計回りの表向きを保ちます。インスタンス変換の行列式が負の鏡映を含む場合は、頂点順を入れ替えて外向きの法線を保ちます。
- **大きな座標の原点移動**: `origin_shift` が有効（既定）で、プロジェクト座標の最大絶対値が 1000 m を超えるときは、`f64` のまま bounding box の中心を差し引いてから `f32` に収めます。差し引いた原点（プロジェクト座標の Z が上・メートルと、glTF の Y が上・メートル）は `asset.extras.zumen` と API 応答の `origin` に記録します。
- **要素ノードと色・透明度**: 三角形を持つ要素ごとに 1 つの `node` を作り、公開 ID と要素種をノード名（`<id> (<class>)`、クラスが空なら `<id>`）および `node.extras.zumen` に保持します。解決済みの色と透明度は `pbrMetallicRoughness.baseColorFactor` に設定し、不透明度が 1 未満なら `alphaMode` を `"BLEND"` にします。未解決の色で不透明な場合は `material` を省き、glTF の既定マテリアルに委ねます。
- **法線とアクセサー**: 各三角形の面法線を `f64` で求め、`libm::sqrt` で正規化した単位ベクトルを `NORMAL` に書きます。`POSITION` アクセサーには、バイナリへ書いた `f32` と一致する `min`・`max` を付けます。索引は頂点数が 65535 以下なら `UNSIGNED_SHORT`（再起動索引 `65535` は使わない）、それを超えるなら `UNSIGNED_INT` を使います。時刻・ホスト情報・ファイルパスは書きません。

## 確かめた度合い

| 形式 | 向き | 段 |
| --- | --- | --- |
| `gltf` | 書き | `external` |

公開 IFC（`samples/ifc/text2bim/sample_model.ifc`・`samples/ifc/nakano/nakano_Outside.ifc`・`samples/ifc/bim-whale/TallBuilding.ifc`）・公開 ST-Bridge（`samples/stbridge/hoaryfox-sample-building.stb`）・合成 IFC・合成 CityGML・合成 J-LandXML TIN・合成 GeoTIFF DEM・空シーンの計 9 件から書き出した GLB を、Khronos 公式の `glTF-Validator` および `pygltflib`・`trimesh` で検証しました（詳細は [台帳](../../formats/ledger.toml)）。glTF の読み取り、テクスチャ・アニメーション・拡張の書き出し、実機 3D ビューアーでの表示確認は対象外または未確認です。
