//! 評価前の通り芯の指定。GeometryGrid は曲線と出所も保持する。配置と軸の向きは未適用。
use crate::GridSet;

/// 通り芯の配置の種類の指定。軸がこの配置に適合するかは評価しない
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridLayout {
    /// RECTANGULAR
    Rectangular,
    /// RADIAL
    Radial,
    /// TRIANGULAR
    Triangular,
    /// IRREGULAR
    Irregular,
    /// USERDEFINED
    UserDefined,
    /// NOTDEFINED
    NotDefined,
}

/// 通り芯の軸の指定。曲線の定義と出所は別に持つ
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridAxisDefinition {
    /// U・V・W のどの列に属するか
    pub set: GridSet,
    /// 元の軸の名前。省略を空の文字列にしない
    pub tag: Option<String>,
    /// 基の曲線と同じ向きか。曲線の点や媒介変数は反転しない
    pub same_sense: bool,
}

impl crate::GeometryGridAxis {
    /// 直線または 2 点の折れ線の位置と向きを、曲線の単位・局所座標で返す。
    pub fn straight_line(&self) -> Result<[[f64; 3]; 2], zumen_geom3d::Failure> {
        use crate::{Coordinates, CurveKind};
        use zumen_geom3d::{Failure, add, normalize, scale};
        let graph = &self.curve;
        let item = graph
            .item(graph.root)
            .ok_or(Failure::Invalid("curve_reference"))?;
        let xyz = |value| match value {
            Coordinates::Two([x, y]) => [x, y, 0.0],
            Coordinates::Three(p) => p,
        };
        let pair = match &item.kind {
            CurveKind::Polyline(points) => {
                let [a, b] = points.as_slice() else {
                    return Err(Failure::Unsupported("grid_plane_curve"));
                };
                [xyz(*a), xyz(*b)]
            }
            CurveKind::Line {
                point,
                direction,
                magnitude,
            } => {
                if !magnitude.is_finite() || *magnitude <= 0.0 {
                    return Err(Failure::Invalid("grid_plane_curve"));
                }
                let direction =
                    normalize(xyz(*direction)).ok_or(Failure::Invalid("grid_plane_curve"))?;
                [xyz(*point), add(xyz(*point), scale(direction, *magnitude))]
            }
            _ => return Err(Failure::Unsupported("grid_plane_curve")),
        };
        Ok(pair)
    }
}
