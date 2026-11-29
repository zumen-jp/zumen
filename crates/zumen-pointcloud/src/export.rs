//! 点群を別の形式で表したときの座標と属性の変化。

use crate::Points;
use zumen_base::{Cx, Kind, Ref, Stop};

/// 入力から点群の領域モデルに移さなかった種類と件数。
#[derive(Clone, Debug, PartialEq)]
pub struct Omission {
    /// 省いた値の種類
    pub attribute: String,
    /// 値の件数
    pub values: u64,
    /// 元の入力での場所
    pub source: Ref,
}

impl Omission {
    /// 元のファイルに由来する名前は複製量を先に数える。
    pub fn record(
        out: &mut Vec<Self>,
        name: &str,
        values: u64,
        source: Ref,
        cx: &mut Cx<'_>,
    ) -> Result<(), Stop> {
        if values > 0 {
            let bytes = (name.len() as u64).saturating_add(128);
            cx.check(Kind::Work, bytes)?;
            cx.check(Kind::ModelBytes, bytes)?;
            out.push(Self {
                attribute: name.to_owned(),
                values,
                source,
            });
        }
        Ok(())
    }
}

/// 書いた点と、座標・属性に生じた変化。件数は元の点の並びで数える。
#[derive(Default)]
pub struct Changes {
    /// 座標のどれかを丸めた点数
    pub rounded: u64,
    /// すべての点と軸での座標変化の最大絶対値
    pub maximum: f64,
    /// 8 ビットに丸めた色の点数
    pub rounded_colors: u64,
    /// 省いた属性と値の個数（座標系は文書につき一つ）
    pub dropped: Vec<(&'static str, u64)>,
}

impl Changes {
    /// 1 点の量子化前後を比較する。
    pub fn position(&mut self, input: [f64; 3], output: [f64; 3]) {
        let change = input
            .into_iter()
            .zip(output)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        if change > 0.0 {
            self.rounded += 1;
            self.maximum = self.maximum.max(change);
        }
    }
}

/// 書き手が点と属性を同じ順で読む前に列長を照合する。
pub fn valid_columns(p: &Points) -> bool {
    let n = p.len();
    p.easting.len() == n
        && p.height.len() == n
        && [
            p.intensity.as_ref().map(Vec::len),
            p.color.as_ref().map(Vec::len),
            p.classification.as_ref().map(Vec::len),
            p.returns.as_ref().map(Vec::len),
            p.time.as_ref().map(Vec::len),
        ]
        .into_iter()
        .flatten()
        .all(|len| len == n)
}
