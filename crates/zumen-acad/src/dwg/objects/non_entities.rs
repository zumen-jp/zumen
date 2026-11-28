//! 図形でないオブジェクト（MLINESTYLE・TABLESTYLE・DICTIONARY・XRECORD・GROUP・SCALE・IMAGEDEF・SPATIAL_FILTER・LAYOUT・
//! DIMASSOC・GEODATA）のフィールドの読み取り。

use super::*;

/// MLINESTYLE のフィールド（ODS 5.4.1 の 20.4.73、R2000）。名前（2）・フラグ（70）・説明（3）・塗りの色（62）・
/// 始めと終わりの角度（51・52、度に直す）・線の数（71）と、線ごとの位置（49）と色（62）を置く。フラグは、
/// DWG と DXF でビットの並びが違うので並べ直す。線種は番号で記録されているので、まだ置かない
/// R2004 までの TABLESTYLE（サンプルの DWG の値と DXF で確かめた）。名前（3）・向き（70）・フラグ（71）・余白（40・41）・
/// 表題と見出しを出さないフラグ（280・281）の後に、データ・表題・見出しの行ごとに、文字スタイル（7。ハンドルの
/// ストリームで埋める仮の値）・高さ（140）・位置合わせ（170）・文字の色（62）・背景の色（63）・背景を塗るフラグ（283）と、
/// 6 つの枠の線幅（274〜279）・表示（284〜289）・色（64〜69）を、DXF と同じ
/// 並びで置く。色は、ACAD_TABLE と同じく R2000 でも R2004 の形の CMC で持つ
pub(super) fn tablestyle(bits: &mut Bits) -> Option<Vec<Value>> {
    let mut values = vec![
        text_value(3, &bits.text()?),
        int(70, i64::from(bits.bs()?)),
        int(71, i64::from(bits.bs()?)),
        real(40, bits.bd()?),
        real(41, bits.bd()?),
        int(280, i64::from(bits.bit()?)),
        int(281, i64::from(bits.bit()?)),
    ];
    for _ in 0..3 {
        values.push(Value {
            code: 7,
            data: Data::Handle(SLOT),
        });
        values.push(real(140, bits.bd()?));
        values.push(int(170, i64::from(bits.bs()?)));
        values.push(int(62, i64::from(bits.cmc_r2004()?.index)));
        values.push(int(63, i64::from(bits.cmc_r2004()?.index)));
        values.push(int(283, i64::from(bits.bit()?)));
        let mut weights = Vec::new();
        let mut shown = Vec::new();
        let mut colors = Vec::new();
        for edge in 0..6 {
            weights.push(int(274 + edge, i64::from(bits.bs()?)));
            shown.push(int(284 + edge, i64::from(bits.bit()?)));
            colors.push(int(64 + edge, i64::from(bits.cmc_r2004()?.index)));
        }
        values.extend(weights);
        values.extend(shown);
        values.extend(colors);
    }
    Some(values)
}

/// R2010 からの TABLESTYLE（ODS 5.4.1 の 20.4.101）。バージョン（RC）・説明（3）・既定のハンドル・フラグ・
/// 次の ID と、表全体のセルのスタイル（4）と行ごとのセルのスタイル（表題 1・見出し 2・データ 3 など）を読む。
/// データ・表題・見出しのどれかに文字の高さか色があれば、DXF と同じくデータ・表題・見出しの順で文字スタイル（7）・
/// 高さ（140）・色（62）を置く。まだ移さないフィールド（位置合わせ・背景・枠・余白・回転・真の色・追加のセルのスタイルなど）が
/// あれば内部の印を置く。新しい表に継げる単線・共通余白・表題結合の組には、余白・罫線の線種の参照と各行の位置合わせを残す。
pub(super) fn tablestyle_r2010(bits: &mut Bits, handles: &mut Vec<i16>) -> Option<Vec<Value>> {
    bits.rc()?;
    let description = bits.text()?;
    handles.push(0);
    bits.bl()?;
    bits.bl()?;
    let read_style = |bits: &mut Bits, handles: &mut Vec<i16>| {
        let mut text_style_index = None;
        let style = cell_style_bits(bits, |is_text_style| {
            let index = handles.len();
            handles.push(0);
            if is_text_style {
                text_style_index = Some(index);
            }
            Data::Handle(SLOT + index as u64)
        })?;
        Some((style, text_style_index))
    };
    let (table_style, _) = read_style(bits, handles)?;
    let table_id = bits.bl()?;
    let table_class = bits.bl()?;
    bits.text()?;
    let mut unsupported = table_style.has_any_setting();
    let count = usize::try_from(bits.bl()?).ok()?;
    if count > bits.size() {
        return None;
    }
    let mut title = None;
    let mut header = None;
    let mut data = None;
    let mut known_classes = true;
    for _ in 0..count {
        bits.bl()?;
        let (style, text_style_index) = read_style(bits, handles)?;
        let id = bits.bl()?;
        known_classes &= matches!(bits.bl()?, 1 | 2);
        bits.text()?;
        match id {
            1 if title.is_none() => title = Some((style, text_style_index)),
            2 if header.is_none() => header = Some((style, text_style_index)),
            3 if data.is_none() => data = Some((style, text_style_index)),
            _ => unsupported |= style.has_any_setting(),
        }
    }
    let mut values = vec![text_value(3, &description)];
    match (data, title, header) {
        (Some(data), Some(title), Some(header)) => {
            let margin = table_style.standard_margin(4).filter(|&margin| {
                known_classes
                    && table_id == 4
                    && table_class == 2
                    && count == 3
                    && [(3, &data.0), (1, &title.0), (2, &header.0)]
                        .into_iter()
                        .all(|(id, row)| row.standard_margin(id) == Some(margin))
            });
            if let Some(margin) = margin {
                values.push(real(crate::db::DWG_STANDARD_TABLE_MARGIN, margin));
                for row in [&data.0, &title.0, &header.0] {
                    for handle in row.single_grid.as_deref()? {
                        let Data::Handle(slot) = handle else {
                            return None;
                        };
                        let index = usize::try_from(slot.checked_sub(SLOT)?).ok()?;
                        *handles.get_mut(index)? = crate::db::DWG_STANDARD_BORDER_LTYPE;
                        values.push(Value {
                            code: crate::db::DWG_STANDARD_BORDER_LTYPE,
                            data: handle.clone(),
                        });
                    }
                }
            }
            let rows = [data, title, header];
            let any_configured = rows.iter().any(|(style, _)| style.style_row(false).2);
            for (style, _) in &rows {
                unsupported |= style.style_row(any_configured).3;
            }
            if unsupported {
                values.push(Value {
                    code: crate::db::DWG_UNSUPPORTED_TABLE_FORMAT,
                    data: Data::Bool(true),
                });
            }
            if any_configured {
                for (style, text_style_index) in rows {
                    let (height, color, _, _) = style.style_row(true);
                    let slot = match text_style_index {
                        Some(index) => {
                            if let Some(entry) = handles.get_mut(index) {
                                *entry = 7;
                            }
                            Data::Handle(SLOT + index as u64)
                        }
                        None => Data::Handle(0),
                    };
                    values.push(Value {
                        code: 7,
                        data: slot,
                    });
                    if margin.is_some()
                        && let Some(content) = &style.content
                    {
                        values.push(int(170, i64::from(content.alignment)));
                    }
                    if let Some(height) = height {
                        values.push(real(140, height));
                    }
                    if let Some(color) = color {
                        values.push(int(62, i64::from(color)));
                    }
                }
            }
        }
        (data, title, header) => {
            for item in [data, title, header].into_iter().flatten() {
                unsupported |= item.0.has_any_setting();
            }
            if unsupported {
                values.push(Value {
                    code: crate::db::DWG_UNSUPPORTED_TABLE_FORMAT,
                    data: Data::Bool(true),
                });
            }
        }
    }
    Some(values)
}

pub(super) fn mlinestyle(bits: &mut Bits) -> Option<Vec<Value>> {
    let name = bits.text()?;
    let description = bits.text()?;
    let flags = bits.bs()?;
    // DWG のビットと、DXF のビット
    let moved = [
        (1, 2),
        (2, 1),
        (16, 16),
        (32, 64),
        (64, 32),
        (256, 256),
        (512, 1024),
        (1024, 512),
    ];
    let flags = moved
        .iter()
        .filter(|(dwg, _)| flags & dwg != 0)
        .fold(0, |sum, (_, dxf)| sum | dxf);
    let mut values = vec![
        Value {
            code: 2,
            data: Data::Text(name),
        },
        int(70, i64::from(flags)),
        text_value(3, &description),
        int(62, i64::from(bits.cmc()?.index)),
        real(51, bits.bd()?.to_degrees()),
        real(52, bits.bd()?.to_degrees()),
    ];
    let lines = bits.rc()?;
    values.push(int(71, i64::from(lines)));
    for _ in 0..lines {
        values.push(real(49, bits.bd()?));
        values.push(int(62, i64::from(bits.cmc()?.index)));
        // R2018 からは、線種を番号でなくハンドルで指す
        if bits.release() < Release::R2018 {
            bits.bs()?;
        }
    }
    Some(values)
}

/// DICTIONARY のフィールド（ODS 5.4.1 の 20.4.44、R2000）。所有するフラグ（280）は 1 なら、複製の扱い（281）は
/// いつも置く。項目の名前は `entries` に集め、ハンドルの並びの項目と組にして後で置く
pub(super) fn dictionary(bits: &mut Bits, entries: &mut Vec<Vec<u8>>) -> Option<Vec<Value>> {
    let count = usize::try_from(bits.bl()?).unwrap_or(0);
    // 項目は、文字列のストリームがなく名前が空でも、1 バイト以上のハンドルを持つ（ODS 5.4.1 の 2.13）。
    // 名前を読むだけでは入力が進まないので、データにない項目の数を、確保する前に拒む（#582）
    if count > bits.size() {
        return None;
    }
    let cloning = bits.bs()?;
    let hard_owner = bits.rc()?;
    let mut values = Vec::new();
    if hard_owner != 0 {
        values.push(int(280, i64::from(hard_owner)));
    }
    values.push(int(281, i64::from(cloning)));
    for _ in 0..count {
        entries.push(bits.text()?);
    }
    Some(values)
}

/// XRECORD のフィールド（ODS 5.4.1 の 20.4.89、R2000。文字列は R2007 から UTF-16LE）。複製の扱い（280）を DXF と同じく先に置き、
/// 続けてデータの値を置く。データは、グループ・コード（RS）と、コードの型で決まる値の並びで、
/// 記録されたバイト数をちょうど読み切らなければ読めないとする
pub(super) fn xrecord(bits: &mut Bits) -> Option<Vec<Value>> {
    let len = usize::try_from(bits.bl()?).ok()?;
    let end = bits.pos().checked_add(len.checked_mul(8)?)?;
    let mut data = Vec::new();
    while bits.pos() < end {
        let code = bits.rs()?;
        match DataType::of(code) {
            // 点は、X のコードに 3RD で記録され、DXF では Y と Z が別のコードになる
            DataType::Real if matches!(code, 10..=19 | 1010..=1019) => {
                data.extend([
                    real(code, bits.rd()?),
                    real(code + 10, bits.rd()?),
                    real(code + 20, bits.rd()?),
                ]);
            }
            DataType::Real => data.push(real(code, bits.rd()?)),
            DataType::Int => {
                let value = match code {
                    280..=289 => i64::from(bits.rc()?),
                    90..=99 | 420..=429 | 440..=459 | 1071 => i64::from(bits.rl()?),
                    160..=169 => i64::from_le_bytes(raw_bytes(bits, 8)?.try_into().ok()?),
                    _ => i64::from(bits.rs()?),
                };
                data.push(int(code, value));
            }
            DataType::Bool => data.push(Value {
                code,
                data: Data::Bool(bits.rc()? != 0),
            }),
            DataType::Handle => data.push(Value {
                code,
                data: Data::Handle(u64::from_le_bytes(raw_bytes(bits, 8)?.try_into().ok()?)),
            }),
            DataType::Binary => {
                let len = usize::from(bits.rc()?);
                data.push(Value {
                    code,
                    data: Data::Binary(raw_bytes(bits, len)?),
                });
            }
            // R2007 からは、RS の文字の数と UTF-16LE。コード・ページを持たない
            DataType::Text if bits.release() >= Release::R2007 => {
                let len = usize::try_from(bits.rs()?).ok()?;
                let units: Vec<u16> = raw_bytes(bits, len.checked_mul(2)?)?
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|unit| u16::from_le_bytes(*unit))
                    .collect();
                data.push(text_value(
                    code,
                    String::from_utf16_lossy(&units).as_bytes(),
                ));
            }
            DataType::Text => {
                let len = usize::try_from(bits.rs()?).ok()?;
                // コード・ページ
                bits.rc()?;
                data.push(text_value(code, &raw_bytes(bits, len)?));
            }
        }
    }
    if bits.pos() != end {
        return None;
    }
    let mut values = vec![int(280, i64::from(bits.bs()?))];
    values.extend(data);
    Some(values)
}

/// GROUP のフィールド（ODS 5.4.1 の GROUP の節、R2000）。説明（300）・名前のないフラグ（70）・選べるフラグ（71）を置く。
/// 図形の数だけ、ハンドルの並びの図形（340）を後で置く
pub(super) fn group(bits: &mut Bits, handles: &mut Vec<i16>) -> Option<Vec<Value>> {
    let values = vec![
        text_value(300, &bits.text()?),
        int(70, i64::from(bits.bs()?)),
        int(71, i64::from(bits.bs()?)),
    ];
    placeholders(bits, handles, 340)?;
    Some(values)
}

/// BL の数を読み、ハンドルの並びの終わりに、その数だけ `code` を積む。参照のハンドルは 1 つで 1 バイト以上
/// （ODS 5.4.1 の 2.13）なので、データのバイト数を超える数は壊れているとして読まない（#501。数だけ積むと、
/// 数 GB を取った）。負の数は 0 個とする
pub(super) fn placeholders(bits: &mut Bits, handles: &mut Vec<i16>, code: i16) -> Option<()> {
    let count = usize::try_from(bits.bl()?).unwrap_or(0);
    if count > bits.size() {
        return None;
    }
    handles.extend(std::iter::repeat_n(code, count));
    Some(())
}

/// DIMASSOC のフィールド（クラスで決まる型）。ODS 5.4.1 は DIMASSOC の節を持たないので、並びは公開サンプルの DWG と
/// 対の DXF で確かめた推定（`docs/formats/dwg.md` の「推定した扱い」）。DXF の順に、寸法（330。ハンドルのストリームで
/// 埋める仮の値）・関連づけのフラグ（90）・変換の空間のフラグ（70）・回転寸法の種類（71）を置き、フラグの下位 4 ビットの
/// 立つ点ごとに、クラスの名前（1）・オブジェクト・スナップの種類（72）・測る相手（331。仮の値）・部分の種類（73）・
/// GS マーカー（91）・近い点の媒介変数（40）・スナップの点（10）・前の点の参照を持つか（75）を置く。データのストリームでは、
/// 種類の後に測る相手の数（BS）、GS マーカーの後に交わる相手の数（BL）があり、ハンドルのストリームでは、寸法の後に、点ごとに
/// 測る相手が並ぶ。交わる相手か前の点の参照を持つ点と、上位のフラグは、サンプルにないので読まない（`None`）
pub(super) fn dimassoc(bits: &mut Bits, handles: &mut Vec<i16>) -> Option<Vec<Value>> {
    let flags = bits.bl()?;
    if !(0..16).contains(&flags) {
        return None;
    }
    let mut values = vec![
        Value {
            code: 330,
            data: Data::Handle(SLOT),
        },
        int(90, i64::from(flags)),
        int(70, i64::from(bits.bit()?)),
        int(71, i64::from(bits.rc()?)),
    ];
    let mut found = vec![330];
    for _ in 0..flags.count_ones() {
        values.push(text_value(1, &bits.text()?));
        values.push(int(72, i64::from(bits.rc()?)));
        let mains = usize::try_from(bits.bs()?).ok()?;
        if mains > bits.size() {
            return None;
        }
        for _ in 0..mains {
            values.push(Value {
                code: 331,
                data: Data::Handle(SLOT),
            });
            found.push(331);
        }
        values.push(int(73, i64::from(bits.bs()?)));
        values.push(int(91, i64::from(bits.bl()?)));
        if bits.bl()? != 0 {
            return None;
        }
        values.push(real(40, bits.bd()?));
        values.extend(point3(bits, 10)?);
        if bits.bit()? {
            return None;
        }
        values.push(int(75, 0));
    }
    handles.extend(found);
    Some(values)
}

/// SCALE のフィールド（クラスで決まる型）。名前（300）・紙の単位（140）・図面の単位（141）・単位の尺度のフラグ（290）
pub(super) fn scale(bits: &mut Bits) -> Option<Vec<Value>> {
    Some(vec![
        int(70, i64::from(bits.bs()?)),
        text_value(300, &bits.text()?),
        real(140, bits.bd()?),
        real(141, bits.bd()?),
        Value {
            code: 290,
            data: Data::Bool(bits.bit()?),
        },
    ])
}

/// IMAGEDEF のフィールド（ODS 5.4.1 の 20.4.81。クラスで決まる型）。DXF の順に、バージョン（90）・ファイルの場所（1）・
/// 画素の数（10）・1 画素の大きさ（11）・読み込んだフラグ（280）・解像度の単位（281）を置く
pub(super) fn imagedef(bits: &mut Bits) -> Option<Vec<Value>> {
    let version = int(90, i64::from(bits.bl()?));
    let size = point2(bits, 10)?;
    let path = text_value(1, &bits.text()?);
    let loaded = int(280, i64::from(bits.bit()?));
    let units = int(281, i64::from(bits.rc()?));
    let pixel = point2(bits, 11)?;
    let mut values = vec![version, path];
    values.extend(size);
    values.extend(pixel);
    values.extend([loaded, units]);
    Some(values)
}

/// SPATIAL_FILTER のフィールド（ODS 5.4.1 の SPATIAL_FILTER の節、決定 0149）。DXF と同じく、境界の点の数（70）・点（10・20）・
/// 押し出しの向き（210〜230）・境界の原点（11〜31）・境界を表示するか（71）・前と後ろで切るか（72・73）と、
/// 切るならその距離（40・41）、挿入の逆の変換と境界の変換の 12 ずつの値（40）の順に置く
pub(super) fn spatial_filter(bits: &mut Bits) -> Option<Vec<Value>> {
    let count = bits.bs()?;
    let mut values = vec![int(70, i64::from(count))];
    for _ in 0..count {
        values.extend(point2(bits, 10)?);
    }
    values.extend(point3(bits, 210)?);
    values.extend(point3(bits, 11)?);
    values.push(int(71, i64::from(bits.bs()?)));
    for (flag, distance) in [(72, 40), (73, 41)] {
        let on = bits.bs()?;
        values.push(int(flag, i64::from(on)));
        if on != 0 {
            values.push(real(distance, bits.bd()?));
        }
    }
    for _ in 0..24 {
        values.push(real(40, bits.bd()?));
    }
    Some(values)
}

/// LAYOUT のフィールド（ODS 5.4.1 の LAYOUT の節）。印刷の設定のフィールドに続けて、レイアウトのフィールドを置く。R2004 からは、
/// 印刷の設定に陰影の印刷のフィールド（76〜78）が加わり、レイアウトのフィールドの後にビューポートの数が続く（決定 0082）
pub(super) fn layout(
    bits: &mut Bits,
    release: Release,
    handles: &mut Vec<i16>,
) -> Option<Vec<Value>> {
    let r2004 = release >= Release::R2004;
    // R2004 からは、印刷するビューの名前（6）の代わりに、そのハンドルを持つ。値には置かない
    if r2004 {
        handles.push(0);
    }
    // R2007 からは、表示スタイルのハンドルも持つ
    if release >= Release::R2007 {
        handles.push(0);
    }
    // 紙空間のブロックのレコード・最後に使ったビューポート・名前の UCS・基準の UCS（AutoCAD 2027 の R2000〜R2018 で確かめた）
    handles.extend([330, 331, 345, 346]);
    let mut values = vec![
        text_value(1, &bits.text()?),
        text_value(2, &bits.text()?),
        int(70, i64::from(bits.bs()?)),
    ];
    // 余白（左・下・右・上）と紙の幅・高さ
    for code in 40..=45 {
        values.push(real(code, bits.bd()?));
    }
    values.push(text_value(4, &bits.text()?));
    values.extend([real(46, bits.bd()?), real(47, bits.bd()?)]);
    for code in [72, 73, 74] {
        values.push(int(code, i64::from(bits.bs()?)));
    }
    // 印刷する窓の隅
    values.extend([real(48, bits.bd()?), real(49, bits.bd()?)]);
    values.extend([real(140, bits.bd()?), real(141, bits.bd()?)]);
    if !r2004 {
        values.push(text_value(6, &bits.text()?));
    }
    values.extend([real(142, bits.bd()?), real(143, bits.bd()?)]);
    values.push(text_value(7, &bits.text()?));
    values.push(int(75, i64::from(bits.bs()?)));
    values.push(real(147, bits.bd()?));
    values.extend([real(148, bits.bd()?), real(149, bits.bd()?)]);
    // 陰影の印刷の方法・解像度・DPI
    if r2004 {
        for code in [76, 77, 78] {
            values.push(int(code, i64::from(bits.bs()?)));
        }
    }
    // レイアウトのフィールド
    values.push(text_value(1, &bits.text()?));
    values.push(int(71, i64::from(bits.bs()?)));
    values.push(int(70, i64::from(bits.bs()?)));
    // ODS 5.4.1 は UCS origin（13）と Insertion base point（12）が入れ替わっている。
    // AutoCAD 2027 の R2000〜R2018 で、範囲の前が挿入基点（12）、UCS 軸の前が UCS 原点（13）と確かめた
    values.extend(point3(bits, 12)?);
    values.extend(point2(bits, 10)?);
    values.extend(point2(bits, 11)?);
    values.extend(point3(bits, 13)?);
    values.extend(point3(bits, 16)?);
    values.extend(point3(bits, 17)?);
    values.push(real(146, bits.bd()?));
    values.push(int(76, i64::from(bits.bs()?)));
    values.extend(point3(bits, 14)?);
    values.extend(point3(bits, 15)?);
    if r2004 {
        // ビューポートの数。ODS は RL とするが、サンプルの図面では BL だった。ビューポートのハンドルは置かない
        placeholders(bits, handles, 0)?;
    }
    Some(values)
}

/// GEODATA のフィールド（ODS 5.4.1 の 20.4.102。クラスで決まる型）。DXF と同じく `AcDbGeoData`（100）を先頭に置き、
/// 版（90）・対象ブロックのレコード（330。ハンドルのストリームで埋める仮の値）・座標の種類（70）と、版ごとの位置・単位・向き・
/// 座標系の定義（301）・メッシュの点と面を読む（#685）
pub(super) fn geodata(bits: &mut Bits, handles: &mut Vec<i16>) -> Option<Vec<Value>> {
    let version = bits.bl()?;
    if version < 1 {
        return None;
    }
    handles.push(330);
    let coordinate_type = bits.bs()?;
    let mut values = vec![
        text_value(100, b"AcDbGeoData"),
        int(90, i64::from(version)),
        Value {
            code: 330,
            data: Data::Handle(SLOT),
        },
        int(70, i64::from(coordinate_type)),
    ];
    let (source_code, dest_code) = if version == 1 {
        let reference = point3(bits, 11)?;
        let units = i64::from(bits.bl()?);
        let design = point3(bits, 10)?;
        let _obs = point3(bits, 0)?;
        let up = point3(bits, 210)?;
        let _north_angle = bits.bd()?;
        let _scale = point3(bits, 0)?;
        let definition = text_value(301, &bits.text()?);
        let rss = text_value(302, &bits.text()?);
        let unit_scale = bits.bd()?;
        let _datum = bits.text()?;
        let _wkt = bits.text()?;
        values.extend(design);
        values.extend(reference);
        values.extend([
            real(40, unit_scale),
            int(91, units),
            real(41, unit_scale),
            int(92, units),
        ]);
        values.extend(up);
        values.extend([definition, rss]);
        (12, 13)
    } else {
        values.extend(point3(bits, 10)?);
        values.extend(point3(bits, 11)?);
        values.push(real(40, bits.bd()?));
        values.push(int(91, i64::from(bits.bl()?)));
        values.push(real(41, bits.bd()?));
        values.push(int(92, i64::from(bits.bl()?)));
        values.extend(point3(bits, 210)?);
        values.extend(point2(bits, 12)?);
        values.push(int(95, i64::from(bits.bl()?)));
        values.push(real(141, bits.bd()?));
        values.push(Value {
            code: 294,
            data: Data::Bool(bits.bit()?),
        });
        values.push(real(142, bits.bd()?));
        values.push(real(143, bits.bd()?));
        for code in [301, 302, 305, 306, 307] {
            values.push(text_value(code, &bits.text()?));
        }
        (13, 14)
    };
    let mesh_points = usize::try_from(bits.bl()?).ok()?;
    // 1 組の対応点は 2RD が 2 つで 32 バイト要る。データの長さを超える数は壊れているとして読まない
    if mesh_points.checked_mul(32)? > bits.size() {
        return None;
    }
    values.push(int(93, mesh_points as i64));
    for _ in 0..mesh_points {
        values.extend(point2(bits, source_code)?);
        values.extend(point2(bits, dest_code)?);
    }
    let mesh_faces = usize::try_from(bits.bl()?).ok()?;
    // 1 つの面は BL が 3 つで少なくとも 6 ビット要る
    if mesh_faces.checked_mul(6)? > bits.size().checked_mul(8)? {
        return None;
    }
    values.push(int(96, mesh_faces as i64));
    for _ in 0..mesh_faces {
        values.push(int(97, i64::from(bits.bl()?)));
        values.push(int(98, i64::from(bits.bl()?)));
        values.push(int(99, i64::from(bits.bl()?)));
    }
    Some(values)
}

/// RC を `n` 個読む
pub(super) fn raw_bytes(bits: &mut Bits, n: usize) -> Option<Vec<u8>> {
    (0..n).map(|_| bits.rc()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dwg::bits::BitWriter;

    /// R2004 の LAYOUT のフィールド。文字は空、数は 0 にし、終わりにビューポートの数を置く。並びは [`layout`] の読む順
    fn layout_fields(viewports: i32) -> Vec<u8> {
        let mut w = BitWriter::default();
        // 印刷の設定: 名前（1）・プリンター（2）・フラグ（70）・余白と紙（40〜45）・紙の名前（4）・原点（46・47）・
        // 72〜74・窓（48・49・140・141）・尺度（142・143）・スタイルの表（7）・75・147〜149・陰影（76〜78）
        w.text(b"").unwrap();
        w.text(b"").unwrap();
        w.bs(0);
        (0..6).for_each(|_| w.bd(0.0));
        w.text(b"").unwrap();
        (0..2).for_each(|_| w.bd(0.0));
        (0..3).for_each(|_| w.bs(0));
        (0..6).for_each(|_| w.bd(0.0));
        w.text(b"").unwrap();
        w.bs(0);
        (0..3).for_each(|_| w.bd(0.0));
        (0..3).for_each(|_| w.bs(0));
        // レイアウト: 名前（1）・タブ（71）・フラグ（70）・13・10・11・12・16・17・146・76・14・15
        w.text(b"").unwrap();
        w.bs(0);
        w.bs(0);
        (0..3).for_each(|_| w.bd(0.0));
        (0..4).for_each(|_| w.rd(0.0));
        (0..10).for_each(|_| w.bd(0.0));
        w.bs(0);
        (0..6).for_each(|_| w.bd(0.0));
        w.bl(viewports);
        w.into_bytes()
    }

    fn read_layout(src: &[u8]) -> (Option<Vec<Value>>, Vec<i16>) {
        let mut handles = Vec::new();
        let values = layout(
            &mut Bits::with_release(src, Release::R2004),
            Release::R2004,
            &mut handles,
        );
        (values, handles)
    }

    /// R2000 の GROUP のフィールド。説明は空、フラグは 0 にし、終わりに図形の数を置く。並びは [`group`] の読む順
    fn group_fields(entities: i32) -> Vec<u8> {
        let mut w = BitWriter::default();
        w.text(b"").unwrap();
        w.bs(0);
        w.bs(0);
        w.bl(entities);
        w.into_bytes()
    }

    fn read_group(src: &[u8]) -> (Option<Vec<Value>>, Vec<i16>) {
        let mut handles = Vec::new();
        let values = group(&mut Bits::with_release(src, Release::R2000), &mut handles);
        (values, handles)
    }

    /// DICTIONARY の項目の数・複製の扱い・所有するフラグ。文字列のストリームはない（#582）
    fn dictionary_fields(entries: i32) -> Vec<u8> {
        let mut w = BitWriter::default();
        w.bl(entries);
        w.bs(0);
        w.rc(0);
        w.into_bytes()
    }

    /// 文字列のストリームがないと、項目の名前は入力を進めず空になる。項目のハンドルが入らない数を、
    /// 名前を積む前に拒む。境界と負の数は、既存の GROUP・LAYOUT と同じ扱いにする
    #[test]
    fn dictionary_entries_without_strings_are_bounded_by_the_data() {
        let (size, count) = at_the_limit(dictionary_fields);
        for release in [Release::R2010, Release::R2013, Release::R2018] {
            for (count, expected) in [
                (count + 1, None),
                (count, Some(size)),
                (0, Some(0)),
                (-1, Some(0)),
            ] {
                let data = dictionary_fields(count);
                let mut entries = Vec::new();
                let values = dictionary(&mut Bits::with_release(&data, release), &mut entries);
                assert_eq!(values.is_some(), expected.is_some(), "{release:?}: {count}");
                assert_eq!(entries.len(), expected.unwrap_or(0));
                assert!(entries.iter().all(Vec::is_empty));
            }
        }
    }

    /// 数がデータのバイト数と同じフィールド。BL は 1〜255 なら同じ長さなので、1 で作ったフィールドのバイト数を数にする
    fn at_the_limit(fields: impl Fn(i32) -> Vec<u8>) -> (usize, i32) {
        let size = fields(1).len();
        let count = i32::try_from(size).unwrap();
        assert!(count < 255);
        assert_eq!(fields(count).len(), size);
        (size, count)
    }

    /// fuzz で見つけた形（#501）。データにないビューポートの数だけ仮の値を積むと、数 GB を取った。上限は、
    /// データのバイト数。超えれば読まず、収まる数ならその数の仮の値を置き、負の数はビューポートがないとする
    #[test]
    fn layout_viewports_beyond_the_data_are_invalid() {
        let (size, count) = at_the_limit(layout_fields);
        let (values, handles) = read_layout(&layout_fields(count + 1));
        assert_eq!(values, None);
        assert_eq!(handles, [0, 330, 331, 345, 346]);
        let (values, handles) = read_layout(&layout_fields(count));
        assert!(values.is_some());
        assert_eq!(handles.len(), 5 + size);
        assert!(handles[5..].iter().all(|code| *code == 0));
        let (values, handles) = read_layout(&layout_fields(-1));
        assert!(values.is_some());
        assert_eq!(handles, [0, 330, 331, 345, 346]);
    }

    /// GROUP の図形の数も、LAYOUT と同じくデータのバイト数で抑える（#501）
    #[test]
    fn group_entities_beyond_the_data_are_invalid() {
        let (size, count) = at_the_limit(group_fields);
        let (values, handles) = read_group(&group_fields(count + 1));
        assert_eq!(values, None);
        assert_eq!(handles, []);
        let (values, handles) = read_group(&group_fields(count));
        assert!(values.is_some());
        assert_eq!(handles, vec![340; size]);
        let (values, handles) = read_group(&group_fields(-1));
        assert!(values.is_some());
        assert_eq!(handles, []);
    }

    fn geodata_fields(mesh_points: i32, mesh_faces: i32) -> Vec<u8> {
        let mut w = BitWriter::default();
        w.bl(2);
        w.bs(1);
        (0..3).for_each(|_| w.bd(0.0));
        (0..3).for_each(|_| w.bd(0.0));
        w.bd(0.001);
        w.bl(4);
        w.bd(0.001);
        w.bl(4);
        w.bd(0.0);
        w.bd(0.0);
        w.bd(1.0);
        w.rd(0.0);
        w.rd(1.0);
        w.bl(1);
        w.bd(1.0);
        w.bit(false);
        w.bd(0.0);
        w.bd(0.0);
        (0..5).for_each(|_| w.text(b"").unwrap());
        w.bl(mesh_points);
        w.bl(mesh_faces);
        w.into_bytes()
    }

    #[test]
    fn geodata_mesh_counts_beyond_the_data_are_invalid() {
        let data = geodata_fields(0, 0);
        let mut handles = Vec::new();
        assert!(geodata(&mut Bits::with_release(&data, Release::R2004), &mut handles).is_some());
        assert_eq!(handles, [330]);

        let too_many_pts = geodata_fields(100, 0);
        let mut handles = Vec::new();
        assert_eq!(
            geodata(
                &mut Bits::with_release(&too_many_pts, Release::R2004),
                &mut handles
            ),
            None
        );

        let too_many_faces = geodata_fields(0, 1000);
        let mut handles = Vec::new();
        assert_eq!(
            geodata(
                &mut Bits::with_release(&too_many_faces, Release::R2004),
                &mut handles
            ),
            None
        );
    }
}
