//! 決まった作業量で数える予算（決定 0010）。
//!
//! 数える所はコードの中で決めておく。時計は読まないので、どの環境でも同じ所で止まる。

use crate::code::Code;
use crate::codes;
use crate::diag::Diagnostic;

const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;

/// 作業量の単位
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// 受け取ったバイト数
    InputBytes,
    /// 展開・復号で作ったバイト数。入れ子の分も足す
    DecodedBytes,
    /// 図面モデル（L2）が保持する要素・表・拡張の論理バイト数
    ModelBytes,
    /// L0・L1 で読んだレコードの数
    Records,
    /// L2・L3 で作った要素の数
    Elements,
    /// 入れ子と再帰の深さ。足していくのではなく、今の深さを数える
    Depth,
    /// 幾何の分割で作った点・線・面の数
    Segments,
    /// ほかの単位に入らない繰り返しの回数
    Work,
}

impl Kind {
    /// すべての単位（内部用の固定長配列）
    pub(crate) const ALL_ARRAY: [Kind; 8] = [
        Kind::InputBytes,
        Kind::DecodedBytes,
        Kind::ModelBytes,
        Kind::Records,
        Kind::Elements,
        Kind::Depth,
        Kind::Segments,
        Kind::Work,
    ];

    /// すべての単位
    pub const ALL: &[Kind] = &Self::ALL_ARRAY;

    /// code に使う名前（`decoded-bytes` など）
    pub const fn name(self) -> &'static str {
        match self {
            Kind::InputBytes => "input-bytes",
            Kind::DecodedBytes => "decoded-bytes",
            Kind::ModelBytes => "model-bytes",
            Kind::Records => "records",
            Kind::Elements => "elements",
            Kind::Depth => "depth",
            Kind::Segments => "segments",
            Kind::Work => "work",
        }
    }

    /// 上限を超えたことを表す code
    pub const fn exceeded_code(self) -> Code {
        match self {
            Kind::InputBytes => codes::BUDGET_INPUT_BYTES_EXCEEDED,
            Kind::DecodedBytes => codes::BUDGET_DECODED_BYTES_EXCEEDED,
            Kind::ModelBytes => codes::BUDGET_MODEL_BYTES_EXCEEDED,
            Kind::Records => codes::BUDGET_RECORDS_EXCEEDED,
            Kind::Elements => codes::BUDGET_ELEMENTS_EXCEEDED,
            Kind::Depth => codes::BUDGET_DEPTH_EXCEEDED,
            Kind::Segments => codes::BUDGET_SEGMENTS_EXCEEDED,
            Kind::Work => codes::BUDGET_WORK_EXCEEDED,
        }
    }
}

/// 単位ごとの値
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct PerKind<T> {
    input_bytes: T,
    decoded_bytes: T,
    model_bytes: T,
    records: T,
    elements: T,
    depth: T,
    segments: T,
    work: T,
}

impl<T> PerKind<T> {
    fn get(&self, kind: Kind) -> &T {
        match kind {
            Kind::InputBytes => &self.input_bytes,
            Kind::DecodedBytes => &self.decoded_bytes,
            Kind::ModelBytes => &self.model_bytes,
            Kind::Records => &self.records,
            Kind::Elements => &self.elements,
            Kind::Depth => &self.depth,
            Kind::Segments => &self.segments,
            Kind::Work => &self.work,
        }
    }

    fn get_mut(&mut self, kind: Kind) -> &mut T {
        match kind {
            Kind::InputBytes => &mut self.input_bytes,
            Kind::DecodedBytes => &mut self.decoded_bytes,
            Kind::ModelBytes => &mut self.model_bytes,
            Kind::Records => &mut self.records,
            Kind::Elements => &mut self.elements,
            Kind::Depth => &mut self.depth,
            Kind::Segments => &mut self.segments,
            Kind::Work => &mut self.work,
        }
    }
}

/// 1 つの単位の上限
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    /// この量までは使える
    Finite(u64),
    /// 上限なし。明示的に指定したときだけ使う
    Unlimited,
}

/// 単位ごとの上限
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits(PerKind<Limit>);

impl Limits {
    /// 既定の上限。図面モデルの保持量は都市計画基本図 24 図郭の実測（約 10〜25 MB）から 512 MiB とする（#559）
    const DEFAULT: PerKind<Limit> = PerKind {
        input_bytes: Limit::Finite(2 * GIB),
        decoded_bytes: Limit::Finite(2 * GIB),
        model_bytes: Limit::Finite(512 * MIB),
        records: Limit::Finite(100_000_000),
        elements: Limit::Finite(100_000_000),
        depth: Limit::Finite(256),
        segments: Limit::Finite(100_000_000),
        work: Limit::Finite(10_000_000_000),
    };

    /// 単位の上限
    pub fn get(&self, kind: Kind) -> Limit {
        *self.0.get(kind)
    }

    /// 単位の上限を決める
    pub fn set(&mut self, kind: Kind, limit: Limit) {
        *self.0.get_mut(kind) = limit;
    }

    /// 単位の上限を決めたものを返す
    pub fn with(mut self, kind: Kind, limit: Limit) -> Self {
        self.set(kind, limit);
        self
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self(Self::DEFAULT)
    }
}

/// 上限を超えたこと
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exceeded {
    /// 単位
    pub kind: Kind,
    /// 上限
    pub limit: u64,
    /// 使おうとした量。`depth` では、入ろうとした深さ
    pub requested: u64,
}

impl Exceeded {
    /// 上限を超えた情報を作る
    pub const fn new(kind: Kind, limit: u64, requested: u64) -> Self {
        Self {
            kind,
            limit,
            requested,
        }
    }

    /// 単位
    pub const fn kind(&self) -> Kind {
        self.kind
    }

    /// 上限
    pub const fn limit(&self) -> u64 {
        self.limit
    }

    /// 使おうとした量。`depth` では、入ろうとした深さ
    pub const fn requested(&self) -> u64 {
        self.requested
    }

    /// この出来事を表す診断。場所は呼び出し側が足す
    pub fn to_diagnostic(&self) -> Diagnostic {
        Diagnostic::new(self.kind.exceeded_code())
            .with("limit", self.limit)
            .with("requested", self.requested)
    }
}

/// 呼び出しごとに 1 つ持つ予算。入れ子の読み取りも同じ予算から使う。
///
/// 一度上限を超えると、そのあとはどの単位も使えない。どのループも同じ所で止まる。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Budget {
    limits: Limits,
    used: PerKind<u64>,
    exceeded: Option<Exceeded>,
}

impl Budget {
    /// 上限を決めて作る
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            used: PerKind::default(),
            exceeded: None,
        }
    }

    /// 上限
    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    /// 使った量。`depth` では、今の深さ
    pub fn used(&self, kind: Kind) -> u64 {
        *self.used.get(kind)
    }

    /// 超えた上限。まだ超えていなければ `None`
    pub fn exceeded(&self) -> Option<Exceeded> {
        self.exceeded
    }

    /// 予算を使う。`depth` では、`amount` だけ深く入る
    pub fn spend(&mut self, kind: Kind, amount: u64) -> Result<(), Exceeded> {
        if let Some(exceeded) = self.exceeded {
            return Err(exceeded);
        }
        let used = self.used.get_mut(kind);
        let requested = used.saturating_add(amount);
        if let Limit::Finite(limit) = self.limits.get(kind)
            && requested > limit
        {
            let exceeded = Exceeded {
                kind,
                limit,
                requested,
            };
            self.exceeded = Some(exceeded);
            return Err(exceeded);
        }
        *used = requested;
        Ok(())
    }

    /// 入れ子を `levels` だけ出る
    pub fn leave(&mut self, levels: u64) {
        let depth = self.used.get_mut(Kind::Depth);
        *depth = depth.saturating_sub(levels);
    }
}

impl Default for Budget {
    fn default() -> Self {
        Self::new(Limits::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_at_the_limit_and_stays_stopped() {
        let mut budget = Budget::new(Limits::default().with(Kind::Records, Limit::Finite(3)));
        assert_eq!(budget.spend(Kind::Records, 2), Ok(()));
        assert_eq!(budget.spend(Kind::Records, 1), Ok(()));
        let exceeded = Exceeded {
            kind: Kind::Records,
            limit: 3,
            requested: 4,
        };
        assert_eq!(budget.spend(Kind::Records, 1), Err(exceeded));
        assert_eq!(budget.used(Kind::Records), 3);
        assert_eq!(budget.spend(Kind::Work, 1), Err(exceeded));
        assert_eq!(budget.exceeded(), Some(exceeded));
    }

    #[test]
    fn unlimited_never_stops() {
        let mut budget = Budget::new(Limits::default().with(Kind::Work, Limit::Unlimited));
        assert_eq!(budget.spend(Kind::Work, u64::MAX), Ok(()));
        assert_eq!(budget.spend(Kind::Work, 1), Ok(()));
        assert_eq!(budget.used(Kind::Work), u64::MAX);
    }

    #[test]
    fn depth_counts_the_current_nesting() {
        let mut budget = Budget::new(Limits::default().with(Kind::Depth, Limit::Finite(2)));
        assert_eq!(budget.spend(Kind::Depth, 1), Ok(()));
        assert_eq!(budget.spend(Kind::Depth, 1), Ok(()));
        budget.leave(1);
        assert_eq!(budget.used(Kind::Depth), 1);
        assert_eq!(budget.spend(Kind::Depth, 1), Ok(()));
        assert!(budget.spend(Kind::Depth, 1).is_err());
    }

    #[test]
    fn every_default_is_finite() {
        let limits = Limits::default();
        for &kind in Kind::ALL {
            assert!(matches!(limits.get(kind), Limit::Finite(_)), "{kind:?}");
        }
    }

    #[test]
    fn each_kind_has_its_exceeded_code() {
        for &kind in Kind::ALL {
            let code = kind.exceeded_code();
            assert_eq!(code.name(), format!("budget.{}.exceeded", kind.name()));
            assert!(codes::ALL.contains(&code));
        }
    }

    #[test]
    fn exceeded_becomes_a_diagnostic_with_its_values() {
        let exceeded = Exceeded {
            kind: Kind::DecodedBytes,
            limit: 10,
            requested: 12,
        };
        let diagnostic = exceeded.to_diagnostic();
        assert_eq!(diagnostic.code(), codes::BUDGET_DECODED_BYTES_EXCEEDED);
        assert_eq!(diagnostic.param("limit"), Some(&10_u64.into()));
        assert_eq!(diagnostic.param("requested"), Some(&12_u64.into()));
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    fn any_kind() -> Kind {
        Kind::ALL[(kani::any::<usize>()) % Kind::ALL.len()]
    }

    fn any_limit() -> Limit {
        if kani::any() {
            Limit::Unlimited
        } else {
            Limit::Finite(kani::any())
        }
    }

    #[kani::proof]
    fn verify_budget_spend_is_sticky_and_monotonic() {
        let k1 = any_kind();
        let k2 = any_kind();
        let lim1 = any_limit();
        let lim2 = any_limit();
        let a1: u64 = kani::any();
        let a2: u64 = kani::any();

        let limits = Limits::default().with(k1, lim1).with(k2, lim2);
        let mut budget = Budget::new(limits);

        let r1 = budget.spend(k1, a1);
        match r1 {
            Ok(()) => {
                assert_eq!(budget.exceeded(), None);
                assert_eq!(budget.used(k1), a1);
                if let Limit::Finite(l) = budget.limits().get(k1) {
                    assert!(a1 <= l);
                }
            }
            Err(ex) => {
                assert_eq!(budget.exceeded(), Some(ex));
                assert_eq!(ex.kind, k1);
                assert_eq!(budget.used(k1), 0);
                // 一度止まったらほかの単位や 0 でも同じ Exceeded を返し状態を変えない
                assert_eq!(budget.spend(k2, a2), Err(ex));
                assert_eq!(budget.used(k2), 0);
                assert_eq!(budget.exceeded(), Some(ex));
            }
        }
    }

    #[kani::proof]
    fn verify_budget_unlimited_never_fails_and_depth_leave_saturates() {
        let mut budget = Budget::new(
            Limits::default()
                .with(Kind::Work, Limit::Unlimited)
                .with(Kind::Depth, Limit::Finite(16)),
        );
        let x: u64 = kani::any();
        let y: u64 = kani::any();
        assert_eq!(budget.spend(Kind::Work, x), Ok(()));
        assert_eq!(budget.spend(Kind::Work, y), Ok(()));
        assert_eq!(budget.used(Kind::Work), x.saturating_add(y));

        let enter: u64 = kani::any();
        let leave: u64 = kani::any();
        kani::assume(enter <= 16);
        assert_eq!(budget.spend(Kind::Depth, enter), Ok(()));
        budget.leave(leave);
        assert_eq!(budget.used(Kind::Depth), enter.saturating_sub(leave));
    }
}
