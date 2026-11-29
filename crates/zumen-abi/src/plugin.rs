//! 外部のプラグインの形式を、レジストリに登録する（決定 0017・0243・#946）。
//!
//! プラグインは、形式のコーデックと、図面モデルか建物モデル（L2）への lift を持つ。任意で、その場編集
//! （[`Apply`]）と L2 からの変換書き出し（[`Lower`]）も登録できる。登録は、プロセスで 1 度だけ
//! [`install`] で行い、その後に作るセッションが、コアの形式の後にプラグインの形式を試す。束ね方は 3 つある。
//!
//! - Rust: プラグインの crate を依存に足し、[`install`] してから [`crate::Session`] を作る。
//! - wasm: プラグインの crate を、コアと一緒に別のモジュールにする。モジュールは `zm_plugin_init` を出し、その
//!   中で [`install`] する。JavaScript のラッパーは、読み込んだときに `zm_plugin_init` を呼ぶ。
//! - ネイティブで呼ぶ言語: プラグインの crate が、[`install`] してから `zumen_cli::run` を呼ぶ CLI を作る。各言語
//!   からは、その CLI を `process` の形（決定 0013）で使う。
//!
//! 書き戻しのフックを登録しないプラグインは読むだけで、`apply`・`building_apply`・`convert`・`convert_estimate` の
//! 出力先には使えない（既存プラグインとの後方互換を保つ）。

use std::sync::OnceLock;

use zumen_base::Cx;
#[cfg(feature = "bim")]
use zumen_building::Building;
use zumen_drawing::Drawing2D;
use zumen_sdk::conversion::ConversionReport;
use zumen_sdk::{Apply, Codec, Error, Lift, Lower, Registration};

/// 形式のプラグイン
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Plugin {
    /// 形式の登録。キーは、コアの形式とぶつからない、プラグインの台帳のキー
    pub registration: Registration,
    /// 読んで、L2 のモデルにする
    pub read: Reader,
    /// その場編集（`apply`・`building_apply`）のフック。未登録なら読むだけ
    pub apply: Option<Applier>,
    /// L2 のモデルからの変換書き出し（`convert`・`convert_estimate`）のフック。未登録なら出力不可
    pub lower: Option<Lowerer>,
}

/// 読んで作る L2 のモデル
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub enum Reader {
    /// 図面の形式。図面モデルにする
    Drawing(fn(&[u8], &mut Cx<'_>) -> Result<Drawing2D, Error>),
    /// 建物の形式。建物モデルにする。`bim` のモジュールで開く
    #[cfg(feature = "bim")]
    Building(fn(&[u8], &mut Cx<'_>) -> Result<Building, Error>),
}

/// 図面のその場編集（`apply`）が返した書き戻し結果
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingApplied {
    /// 書き戻したファイルのバイト列
    pub bytes: Vec<u8>,
    /// 変更ごとの新しい ID とハッシュ
    pub applied: Vec<zumen_drawing::Applied>,
    /// ほかの要素の ID がずれたか。`None` ならレコード番号 ID の比較から自動判定する
    pub ids_shifted: Option<bool>,
}

mod sealed {
    pub trait Sealed {}

    impl Sealed for Vec<zumen_drawing::Applied> {}
    impl Sealed for (Vec<zumen_drawing::Applied>, bool) {}
}

/// 図面のその場編集（[`Apply<zumen_drawing::Changes>`]）の戻り値を共通の形にする
pub trait DrawingApplyOutput: sealed::Sealed {
    /// 変更ごとの結果と、明示された `ids_shifted`（なければ `None`）を返す
    fn into_drawing_applied(self) -> (Vec<zumen_drawing::Applied>, Option<bool>);
}

impl DrawingApplyOutput for Vec<zumen_drawing::Applied> {
    fn into_drawing_applied(self) -> (Vec<zumen_drawing::Applied>, Option<bool>) {
        (self, None)
    }
}

impl DrawingApplyOutput for (Vec<zumen_drawing::Applied>, bool) {
    fn into_drawing_applied(self) -> (Vec<zumen_drawing::Applied>, Option<bool>) {
        (self.0, Some(self.1))
    }
}

/// 図面モデル（L2）から変換書き出しした結果
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawingLowered {
    /// 書いたファイルのバイト列
    pub bytes: Vec<u8>,
    /// 書いた要素の数
    pub elements: u64,
    /// 忠実度の集計と上限までの明細
    pub report: ConversionReport,
}

/// 建物の形式プラグインのその場編集（`building_apply`）に渡す変更の一覧
#[cfg(feature = "bim")]
#[derive(Clone, Debug, PartialEq)]
pub struct BuildingChanges {
    /// 変更の一覧。要求の `edits` と同じ順
    pub edits: Vec<crate::messages::BuildingEdit>,
    /// 読んだときの文書のハッシュ。あれば、今の文書と同じときだけ当てる
    pub document: Option<zumen_building::Hash>,
}

/// 建物のその場編集（`building_apply`）が返した書き戻し結果
#[cfg(feature = "bim")]
#[derive(Clone, Debug, PartialEq)]
pub struct BuildingApplied {
    /// 書き戻したファイルのバイト列
    pub bytes: Vec<u8>,
    /// 変更ごとの新しい ID とハッシュ
    pub applied: Vec<crate::messages::Applied>,
}

/// 建物モデル（L2）から変換書き出しした結果
#[cfg(feature = "bim")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildingLowered {
    /// 書いたファイルのバイト列
    pub bytes: Vec<u8>,
    /// 書いた要素の数
    pub elements: u64,
    /// 忠実度の集計と上限までの明細
    pub report: ConversionReport,
}

/// その場編集のフック
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub enum Applier {
    /// 図面のその場編集（`apply`）
    Drawing(fn(&[u8], &zumen_drawing::Changes, &mut Cx<'_>) -> Result<DrawingApplied, Error>),
    /// 建物のその場編集（`building_apply`）。`bim` のモジュールで使う
    #[cfg(feature = "bim")]
    Building(fn(&[u8], &BuildingChanges, &mut Cx<'_>) -> Result<BuildingApplied, Error>),
}

/// L2 モデルからの変換書き出しのフック
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub enum Lowerer {
    /// 図面モデルからの変換書き出し（`convert`・`convert_estimate`）
    Drawing(fn(&Drawing2D, u64, &mut Cx<'_>) -> Result<DrawingLowered, Error>),
    /// 建物モデルからの変換書き出し（`convert`・`convert_estimate`）。`bim` のモジュールで使う
    #[cfg(feature = "bim")]
    Building(fn(&Building, u64, &mut Cx<'_>) -> Result<BuildingLowered, Error>),
}

impl Plugin {
    /// 図面の形式のコーデック `C` のプラグイン。読むときは、読んでから図面モデルに lift する
    pub const fn of<C>(registration: Registration) -> Self
    where
        C: Codec,
        C::File: Lift<Drawing2D>,
    {
        Plugin {
            registration,
            read: Reader::Drawing(read::<C, Drawing2D>),
            apply: None,
            lower: None,
        }
    }

    /// 図面のその場編集（`apply`）をプラグインに登録する。`registration.write` も真にする
    pub const fn with_apply<C>(mut self) -> Self
    where
        C: Codec,
        C::File: Lift<Drawing2D> + Apply<zumen_drawing::Changes>,
        <C::File as Apply<zumen_drawing::Changes>>::Output: DrawingApplyOutput,
    {
        self.registration = self.registration.with_write(true);
        self.apply = Some(Applier::Drawing(apply_drawing::<C>));
        self
    }

    /// 図面モデル（L2）からの変換書き出し（`convert`・`convert_estimate`）をプラグインに登録する。
    /// `registration.write` も真にする
    pub const fn with_lower<C>(mut self) -> Self
    where
        C: Lower<Drawing2D>,
        C::File: Lift<Drawing2D>,
    {
        self.registration = self.registration.with_write(true);
        self.lower = Some(Lowerer::Drawing(lower_drawing::<C>));
        self
    }

    /// 建物の形式のコーデック `C` のプラグイン。読むときは、読んでから建物モデルに lift する
    #[cfg(feature = "bim")]
    pub const fn building<C>(registration: Registration) -> Self
    where
        C: Codec,
        C::File: Lift<Building>,
    {
        Plugin {
            registration,
            read: Reader::Building(read::<C, Building>),
            apply: None,
            lower: None,
        }
    }

    /// 建物のその場編集（`building_apply`）をプラグインに登録する。`registration.write` も真にする
    #[cfg(feature = "bim")]
    pub const fn with_building_apply<C>(mut self) -> Self
    where
        C: Codec,
        C::File: Lift<Building> + Apply<BuildingChanges, Output = Vec<crate::messages::Applied>>,
    {
        self.registration = self.registration.with_write(true);
        self.apply = Some(Applier::Building(apply_building::<C>));
        self
    }

    /// 建物モデル（L2）からの変換書き出し（`convert`・`convert_estimate`）をプラグインに登録する。
    /// `registration.write` も真にする
    #[cfg(feature = "bim")]
    pub const fn with_building_lower<C>(mut self) -> Self
    where
        C: Lower<Building>,
        C::File: Lift<Building>,
    {
        self.registration = self.registration.with_write(true);
        self.lower = Some(Lowerer::Building(lower_building::<C>));
        self
    }
}

fn read<C, M>(bytes: &[u8], cx: &mut Cx<'_>) -> Result<M, Error>
where
    C: Codec,
    C::File: Lift<M>,
{
    C::read(bytes, cx)?.lift(cx)
}

fn apply_drawing<C>(
    src: &[u8],
    changes: &zumen_drawing::Changes,
    cx: &mut Cx<'_>,
) -> Result<DrawingApplied, Error>
where
    C: Codec,
    C::File: Lift<Drawing2D> + Apply<zumen_drawing::Changes>,
    <C::File as Apply<zumen_drawing::Changes>>::Output: DrawingApplyOutput,
{
    let mut file = zumen_sdk::quietly(cx, |cx| C::read(src, cx))?;
    let (applied, ids_shifted) = file.apply(changes, cx)?.into_drawing_applied();
    let mut bytes = Vec::new();
    C::write(&file, &mut bytes, cx)?;
    Ok(DrawingApplied {
        bytes,
        applied,
        ids_shifted,
    })
}

fn lower_drawing<C>(
    drawing: &Drawing2D,
    detail_limit: u64,
    cx: &mut Cx<'_>,
) -> Result<DrawingLowered, Error>
where
    C: Lower<Drawing2D>,
    C::File: Lift<Drawing2D>,
{
    let lowered = C::lower(drawing, detail_limit, cx)?;
    Ok(DrawingLowered {
        bytes: lowered.bytes,
        elements: lowered.elements,
        report: lowered.report,
    })
}

#[cfg(feature = "bim")]
fn apply_building<C>(
    src: &[u8],
    changes: &BuildingChanges,
    cx: &mut Cx<'_>,
) -> Result<BuildingApplied, Error>
where
    C: Codec,
    C::File: Lift<Building> + Apply<BuildingChanges, Output = Vec<crate::messages::Applied>>,
{
    let mut file = zumen_sdk::quietly(cx, |cx| C::read(src, cx))?;
    let applied = file.apply(changes, cx)?;
    let mut bytes = Vec::new();
    C::write(&file, &mut bytes, cx)?;
    Ok(BuildingApplied { bytes, applied })
}

#[cfg(feature = "bim")]
pub(crate) fn lower_building<C>(
    building: &Building,
    detail_limit: u64,
    cx: &mut Cx<'_>,
) -> Result<BuildingLowered, Error>
where
    C: Lower<Building>,
    C::File: Lift<Building>,
{
    let lowered = C::lower(building, detail_limit, cx)?;
    Ok(BuildingLowered {
        bytes: lowered.bytes,
        elements: lowered.elements,
        report: lowered.report,
    })
}

static INSTALLED: OnceLock<&'static [Plugin]> = OnceLock::new();

/// プラグインを登録する。プロセスで 1 度だけ登録でき、2 度目からは何もせずに `false` を返す。
///
/// 登録より前に開いた文書は、プラグインの形式として読み直さない
pub fn install(plugins: &'static [Plugin]) -> bool {
    INSTALLED.set(plugins).is_ok()
}

/// 登録したプラグイン
pub(crate) fn installed() -> &'static [Plugin] {
    INSTALLED.get().copied().unwrap_or(&[])
}

/// `plugin` モジュールで、登録したプラグインの書き戻しフックが追加で有効にする op か
pub(crate) fn has_op(op: &str) -> bool {
    if !cfg!(feature = "plugin") {
        return false;
    }
    match op {
        "apply" => installed()
            .iter()
            .any(|plugin| matches!(plugin.apply, Some(Applier::Drawing(_)))),
        "convert" | "convert_estimate" => installed()
            .iter()
            .any(|plugin| matches!(plugin.lower, Some(Lowerer::Drawing(_)))),
        _ => false,
    }
}

/// 図面の変換書き出しを持つプラグインが登録されているか
#[cfg(all(feature = "plugin", not(feature = "drawing")))]
pub(crate) fn has_drawing_lower() -> bool {
    installed()
        .iter()
        .any(|plugin| matches!(plugin.lower, Some(Lowerer::Drawing(_))))
}

/// 図面の読み取り関数
pub(crate) type DrawingReaderFn = fn(&[u8], &mut Cx<'_>) -> Result<Drawing2D, Error>;

/// 図面の変換書き出し関数
#[cfg(any(feature = "drawing", feature = "plugin"))]
pub(crate) type DrawingLowerFn = fn(&Drawing2D, u64, &mut Cx<'_>) -> Result<DrawingLowered, Error>;

/// 建物の変換書き出し関数
#[cfg(feature = "bim")]
pub(crate) type BuildingLowerFn = fn(&Building, u64, &mut Cx<'_>) -> Result<BuildingLowered, Error>;

impl Plugin {
    /// 図面モデルを返す読み取りフックがあれば返す
    #[cfg(any(feature = "drawing", feature = "plugin"))]
    pub(crate) fn drawing_reader(self) -> Option<DrawingReaderFn> {
        match self.read {
            Reader::Drawing(read) => Some(read),
            #[allow(unreachable_patterns)]
            _ => None,
        }
    }
}

/// 形式名に一致する、図面の変換書き出しフックを持つプラグインを引く
#[cfg(any(feature = "drawing", feature = "plugin"))]
pub(crate) fn find_drawing_lower(format: &str) -> Option<(Plugin, DrawingLowerFn)> {
    installed().iter().find_map(|plugin| match plugin.lower {
        Some(Lowerer::Drawing(lower)) if plugin.registration.format == format => {
            Some((*plugin, lower))
        }
        #[allow(unreachable_patterns)]
        _ => None,
    })
}

/// 形式名に一致する、建物の変換書き出しフックを持つプラグインを引く
#[cfg(feature = "bim")]
pub(crate) fn find_building_lower(format: &str) -> Option<(Plugin, BuildingLowerFn)> {
    installed().iter().find_map(|plugin| match plugin.lower {
        Some(Lowerer::Building(lower)) if plugin.registration.format == format => {
            Some((*plugin, lower))
        }
        _ => None,
    })
}
