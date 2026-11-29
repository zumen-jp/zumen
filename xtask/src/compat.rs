//! 前のリリースとのスキーマ・ABI・バイナリ配置・診断 code・WIT・表示ワイヤ形式の後方互換を検査する（決定 0015・#961）。
//!
//! 基準タグ（直前の公開リリース `v*` または `--base <参照>`）と現在の作業ツリーで、次の契約ファイルを比較し、
//! 「足すだけ」の規則に反する破壊的変更やマイナーバージョンの引き上げ漏れがあれば失敗する。
//!
//! - `schema/boundary.toml`: ABI バージョン・状態コード・関数・引数・モジュール・形式判定の個別規則と優先順・`schema-minor` の引き上げ
//! - `schema/messages.json`: op・定義・`response` 本体・フィールド（削除・必須化・型変更）・`blob` などの応答専用分類・列挙値・共用体・スカラー共用体
//! - `schema/scene.toml`・`schema/scene3d.toml`: バージョン（追加時の `minor` 引き上げを含む）・セクション番号/型/幅・値の組
//! - `schema/drawing.toml`: バージョン・型・フィールドと列挙の並び/型/`since`
//! - `catalog/codes.toml`: 出来事の語・診断 code の削除・`retired` の再利用・属性や値の変更
//! - `wit/zumen.wit`: パッケージ・interface・world の export/import・関数シグネチャ・enum/record/variant/flags/type/resource
//! - `crates/zumen-live/src/display_wire.rs`: `ZLDP`・`ZLGS` のマジックとバージョン・ヘッダー定数・`Column` の並びと幅
//! - `bindings/conformance/cases/capabilities.json`: 既存の形式ごとの ID 規則の版
//!
//! パッケージのバージョンが 0.x の期間に意図的に後方互換を壊す場合だけ、明示的な例外ファイル
//! （既定 `schema/compat-allow.toml` または `--allowlist <ファイル>`）で基準タグ・違反キー・理由・移行手順を宣言できる。
//! 0.x のパッチバージョン（例: `0.4.0` → `0.4.1`）と、1.0.0 以降は例外を認めない。

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;
use zumen_json::{Object, Value, Writer};

use crate::boundary::{self, Boundary, RuleKind};
use crate::catalog::{self, Registry};
use crate::drawing;
use crate::scene::{self, Scene};
use crate::schema::{self, Def, Field, Member, Schema, Shape, Ty};

/// 既定の例外ファイル（リポジトリの根からの相対パス）
pub const DEFAULT_ALLOWLIST: &str = "schema/compat-allow.toml";

const BOUNDARY_PATH: &str = "schema/boundary.toml";
const MESSAGES_PATH: &str = "schema/messages.json";
const SCENE_PATH: &str = "schema/scene.toml";
const SCENE3D_PATH: &str = "schema/scene3d.toml";
const DRAWING_PATH: &str = "schema/drawing.toml";
const CODES_PATH: &str = "catalog/codes.toml";
const WIT_PATH: &str = "wit/zumen.wit";
const DISPLAY_WIRE_PATH: &str = "crates/zumen-live/src/display_wire.rs";
const CAPABILITIES_PATH: &str = "bindings/conformance/cases/capabilities.json";

/// 後方互換に反する変更 1 件
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    /// 例外ファイルで名指しするための一意なキー
    pub key: String,
    /// 人向けの説明
    pub message: String,
}

impl Violation {
    fn new(key: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            message: message.into(),
        }
    }
}

/// 0.x の意図的な破壊的変更の例外（`schema/compat-allow.toml`）
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Allowlist {
    #[serde(default)]
    pub allow: Vec<AllowEntry>,
}

/// 例外 1 件
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllowEntry {
    /// 比較の基準（例: `v0.4.0`）
    pub base: String,
    /// 違反キー（例: `messages:op.removed:sheet`）
    pub key: String,
    /// 破壊的変更を行う理由
    pub reason: String,
    /// 移行手順またはリリースノートへの参照（例: `docs/releases/0.5.0.md`）
    pub migration: String,
}

/// セマンティックバージョン（`major.minor.patch` と任意のプレリリース）
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<String>,
}

impl SemVer {
    /// `0.4.0` や `1.0.0-rc.1` を読む
    pub fn parse(text: &str) -> Result<Self, String> {
        let trimmed = text.trim();
        let (core, pre) = match trimmed.split_once('-') {
            Some((core, pre)) if !pre.is_empty() => (core, Some(pre.to_string())),
            Some(_) => return Err(format!("バージョン `{text}` のプレリリースが空")),
            None => (trimmed, None),
        };
        let mut parts = core.split('.');
        let major = parse_part(parts.next(), text)?;
        let minor = parse_part(parts.next(), text)?;
        let patch = parse_part(parts.next(), text)?;
        if parts.next().is_some() {
            return Err(format!(
                "バージョン `{text}` は major.minor.patch の形にする"
            ));
        }
        Ok(Self {
            major,
            minor,
            patch,
            pre,
        })
    }

    /// `v0.4.0` のようなタグからバージョンを読む
    pub fn parse_tag(tag: &str) -> Option<Self> {
        tag.strip_prefix('v')
            .and_then(|rest| Self::parse(rest).ok())
    }

    /// 数値部分の比較キー
    fn tuple(&self) -> (u64, u64, u64) {
        (self.major, self.minor, self.patch)
    }

    /// 0.x のパッチバージョンの引き上げか（例: `0.4.0` → `0.4.1`）
    fn is_zero_x_patch_from(&self, base: &Self) -> bool {
        self.major == 0 && base.major == 0 && self.minor == base.minor && self.patch > base.patch
    }
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.pre {
            write!(f, "-{pre}")?;
        }
        Ok(())
    }
}

fn parse_part(part: Option<&str>, full: &str) -> Result<u64, String> {
    let Some(part) = part else {
        return Err(format!(
            "バージョン `{full}` は major.minor.patch の形にする"
        ));
    };
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("バージョン `{full}` の数値が読めない"));
    }
    part.parse::<u64>()
        .map_err(|_| format!("バージョン `{full}` の数値が大きすぎる"))
}

/// 比較する契約ファイルのスナップショット
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub boundary: Option<String>,
    pub messages: Option<String>,
    pub scene: Option<String>,
    pub scene3d: Option<String>,
    pub drawing: Option<String>,
    pub codes: Option<String>,
    pub wit: Option<String>,
    pub display_wire: Option<String>,
    pub capabilities: Option<String>,
}

#[derive(Deserialize)]
struct RootManifest {
    workspace: WorkspaceSection,
}

#[derive(Deserialize)]
struct WorkspaceSection {
    package: WorkspacePackage,
}

#[derive(Deserialize)]
struct WorkspacePackage {
    version: String,
}

/// CLI の入口。`cargo xtask compat-check [--base <参照>] [--allowlist <ファイル>]` を実行する。
pub fn run(root: &Path, base: Option<&str>, allowlist: Option<&Path>) -> Result<(), String> {
    let base_ref = match base {
        Some(reference) => {
            verify_git_ref(root, reference)?;
            reference.to_string()
        }
        None => resolve_latest_release_tag(root)?,
    };
    let current_version = read_workspace_version(root)?;
    let base_version = SemVer::parse_tag(&base_ref);
    let old_snapshot = load_git_snapshot(root, &base_ref)?;
    let new_snapshot = load_fs_snapshot(root)?;
    let allowlist = load_allowlist(root, allowlist)?;

    let errors = check_snapshots(
        &base_ref,
        base_version.as_ref(),
        &current_version,
        &old_snapshot,
        &new_snapshot,
        &allowlist,
    )?;
    if errors.is_empty() {
        Ok(())
    } else {
        let mut out = format!(
            "基準 `{base_ref}` との後方互換に反する変更が見つかった（パッケージ {current_version}、決定 0015）:"
        );
        for error in &errors {
            out.push_str("\n- ");
            out.push_str(error);
        }
        if current_version.major == 0 {
            out.push_str(&format!(
                "\n\n0.x のマイナーバージョンで意図的に壊す場合だけ、{DEFAULT_ALLOWLIST} に base・key・reason・migration を明記できる。1.0.0 以降は原則禁止。"
            ));
        } else {
            out.push_str(
                "\n\n1.0.0 以降は「API は足すだけ」を厳守し、互換検査の例外ファイルは使えない（決定 0015）。",
            );
        }
        Err(out)
    }
}

/// `Cargo.toml` の `[workspace.package].version` を読む
fn read_workspace_version(root: &Path) -> Result<SemVer, String> {
    let path = root.join("Cargo.toml");
    let text = fs::read_to_string(&path).map_err(|e| format!("Cargo.toml を読めない: {e}"))?;
    let manifest: RootManifest =
        toml::from_str(&text).map_err(|e| format!("Cargo.toml の version を読めない: {e}"))?;
    SemVer::parse(&manifest.workspace.package.version)
}

/// 例外ファイルを読み込む。明示指定なら必須、省略時は既定のファイルがあれば読む
fn load_allowlist(root: &Path, explicit: Option<&Path>) -> Result<Allowlist, String> {
    let (path, required) = match explicit {
        Some(path) if path.is_absolute() => (path.to_path_buf(), true),
        Some(path) => (root.join(path), true),
        None => (root.join(DEFAULT_ALLOWLIST), false),
    };
    if !path.exists() {
        if required {
            return Err(format!("例外ファイル `{}` が見つからない", path.display()));
        }
        return Ok(Allowlist::default());
    }
    let text = fs::read_to_string(&path)
        .map_err(|e| format!("例外ファイル `{}` を読めない: {e}", path.display()))?;
    toml::from_str(&text)
        .map_err(|e| format!("例外ファイル `{}` の形式が不正: {e}", path.display()))
}

/// 指定した git の参照が有効なツリーを指すことを確かめる
fn verify_git_ref(root: &Path, reference: &str) -> Result<(), String> {
    let spec = format!("{reference}^{{tree}}");
    let output = Command::new("git")
        .args(["rev-parse", "--verify", "--quiet", &spec])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git を起動できない: {e}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "基準 `{reference}` が見つからない。タグを取得しているか確認するか、`--base <参照>` で指定する"
        ))
    }
}

/// 安定版の公開リリースタグ（`v<major>.<minor>.<patch>`）のうち最新のものを選ぶ
fn resolve_latest_release_tag(root: &Path) -> Result<String, String> {
    let output = Command::new("git")
        .args(["tag", "--list", "v*"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git tag を実行できない: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "git tag が失敗した: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("git tag の出力が UTF-8 でない: {e}"))?;
    pick_latest_release_tag(stdout.lines()).ok_or_else(|| {
        "比較の基準にする公開リリースタグ（v*）が見つからない。`git fetch --tags` を実行するか、`--base <参照>` を指定する"
            .to_string()
    })
}

/// タグ名の一覧から、もっとも新しい安定版タグ（`vX.Y.Z`）を選ぶ
pub fn pick_latest_release_tag<'a>(tags: impl IntoIterator<Item = &'a str>) -> Option<String> {
    tags.into_iter()
        .filter_map(|line| {
            let tag = line.trim();
            let ver = SemVer::parse_tag(tag)?;
            ver.pre.is_none().then_some((ver.tuple(), tag.to_string()))
        })
        .max_by(|(a, _), (b, _)| a.cmp(b))
        .map(|(_, tag)| tag)
}

fn load_git_file(root: &Path, reference: &str, path: &str) -> Result<Option<String>, String> {
    let spec = format!("{reference}:{path}");
    let exists = Command::new("git")
        .args(["cat-file", "-e", &spec])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git cat-file を起動できない: {e}"))?;
    if !exists.status.success() {
        return Ok(None);
    }
    let output = Command::new("git")
        .args(["show", &spec])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git show を起動できない: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "`{spec}` を読めない: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let text =
        String::from_utf8(output.stdout).map_err(|e| format!("`{spec}` が UTF-8 でない: {e}"))?;
    Ok(Some(text))
}

fn load_git_snapshot(root: &Path, reference: &str) -> Result<Snapshot, String> {
    Ok(Snapshot {
        boundary: load_git_file(root, reference, BOUNDARY_PATH)?,
        messages: load_git_file(root, reference, MESSAGES_PATH)?,
        scene: load_git_file(root, reference, SCENE_PATH)?,
        scene3d: load_git_file(root, reference, SCENE3D_PATH)?,
        drawing: load_git_file(root, reference, DRAWING_PATH)?,
        codes: load_git_file(root, reference, CODES_PATH)?,
        wit: load_git_file(root, reference, WIT_PATH)?,
        display_wire: load_git_file(root, reference, DISPLAY_WIRE_PATH)?,
        capabilities: load_git_file(root, reference, CAPABILITIES_PATH)?,
    })
}

fn load_fs_file(root: &Path, path: &str) -> Result<Option<String>, String> {
    let full: PathBuf = root.join(path);
    match fs::read_to_string(&full) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{path} を読めない: {e}")),
    }
}

fn load_fs_snapshot(root: &Path) -> Result<Snapshot, String> {
    Ok(Snapshot {
        boundary: load_fs_file(root, BOUNDARY_PATH)?,
        messages: load_fs_file(root, MESSAGES_PATH)?,
        scene: load_fs_file(root, SCENE_PATH)?,
        scene3d: load_fs_file(root, SCENE3D_PATH)?,
        drawing: load_fs_file(root, DRAWING_PATH)?,
        codes: load_fs_file(root, CODES_PATH)?,
        wit: load_fs_file(root, WIT_PATH)?,
        display_wire: load_fs_file(root, DISPLAY_WIRE_PATH)?,
        capabilities: load_fs_file(root, CAPABILITIES_PATH)?,
    })
}

/// 2 つのスナップショットを比較し、例外とバージョン方針を適用した最終的なエラー一覧を返す。
pub fn check_snapshots(
    base_ref: &str,
    base_version: Option<&SemVer>,
    current_version: &SemVer,
    old: &Snapshot,
    new: &Snapshot,
    allowlist: &Allowlist,
) -> Result<Vec<String>, String> {
    let violations = collect_violations(old, new)?;
    Ok(apply_policy(
        base_ref,
        base_version,
        current_version,
        &violations,
        allowlist,
    ))
}

/// 例外を適用する前の生（raw）の破壊的変更の一覧をすべて集める
pub fn collect_violations(old: &Snapshot, new: &Snapshot) -> Result<Vec<Violation>, String> {
    let mut violations = Vec::new();
    let mut boundary_pair: Option<(Boundary, Boundary)> = None;
    let mut messages_additions: Vec<String> = Vec::new();

    compare_file(
        "boundary",
        BOUNDARY_PATH,
        old.boundary.as_deref(),
        new.boundary.as_deref(),
        &mut violations,
        |o, n, out| {
            let old_b: Boundary =
                toml::from_str(o).map_err(|e| format!("基準の {BOUNDARY_PATH} を読めない: {e}"))?;
            let new_b: Boundary =
                toml::from_str(n).map_err(|e| format!("現在の {BOUNDARY_PATH} を読めない: {e}"))?;
            check_boundary(&old_b, &new_b, out);
            boundary_pair = Some((old_b, new_b));
            Ok(())
        },
        |n| {
            let new_b: Boundary =
                toml::from_str(n).map_err(|e| format!("現在の {BOUNDARY_PATH} を読めない: {e}"))?;
            let errs = boundary::check(&new_b);
            if errs.is_empty() {
                Ok(())
            } else {
                Err(format!(
                    "{BOUNDARY_PATH} に問題がある: {}",
                    errs.join(" / ")
                ))
            }
        },
    )?;

    compare_file(
        "messages",
        MESSAGES_PATH,
        old.messages.as_deref(),
        new.messages.as_deref(),
        &mut violations,
        |o, n, out| {
            let old_s = schema::parse(o.as_bytes()).map_err(|errs| {
                format!("基準の {MESSAGES_PATH} を読めない: {}", errs.join(" / "))
            })?;
            let new_s = schema::parse(n.as_bytes()).map_err(|errs| {
                format!("現在の {MESSAGES_PATH} を読めない: {}", errs.join(" / "))
            })?;
            let old_resp = parse_response_shape(o)
                .map_err(|e| format!("基準の {MESSAGES_PATH} の response を読めない: {e}"))?;
            let new_resp = parse_response_shape(n)
                .map_err(|e| format!("現在の {MESSAGES_PATH} の response を読めない: {e}"))?;
            check_messages_with_response(&old_s, &new_s, Some(&old_resp), Some(&new_resp), out);
            messages_additions =
                collect_messages_additions(&old_s, &new_s, Some(&old_resp), Some(&new_resp));
            Ok(())
        },
        |n| {
            schema::parse(n.as_bytes()).map_err(|errs| {
                format!("現在の {MESSAGES_PATH} を読めない: {}", errs.join(" / "))
            })?;
            parse_response_shape(n)
                .map_err(|e| format!("現在の {MESSAGES_PATH} の response を読めない: {e}"))?;
            Ok(())
        },
    )?;

    if let Some((old_b, new_b)) = &boundary_pair
        && !messages_additions.is_empty()
        && old_b.versions.schema_major == new_b.versions.schema_major
        && new_b.versions.schema_minor == old_b.versions.schema_minor
    {
        violations.push(Violation::new(
            "boundary:version.schema_minor_not_bumped",
            format!(
                "{BOUNDARY_PATH}: {MESSAGES_PATH} に新しい項目（{}）を追加したが、versions.schema-minor が {} のまま上がっていない",
                format_examples(&messages_additions),
                new_b.versions.schema_minor
            ),
        ));
    }

    compare_file(
        "scene",
        SCENE_PATH,
        old.scene.as_deref(),
        new.scene.as_deref(),
        &mut violations,
        |o, n, out| {
            let old_sc: Scene =
                toml::from_str(o).map_err(|e| format!("基準の {SCENE_PATH} を読めない: {e}"))?;
            let new_sc: Scene =
                toml::from_str(n).map_err(|e| format!("現在の {SCENE_PATH} を読めない: {e}"))?;
            check_scene("scene", SCENE_PATH, &old_sc, &new_sc, out);
            Ok(())
        },
        |n| {
            let new_sc: Scene =
                toml::from_str(n).map_err(|e| format!("現在の {SCENE_PATH} を読めない: {e}"))?;
            let errs = scene::check(&new_sc);
            if errs.is_empty() {
                Ok(())
            } else {
                Err(format!("{SCENE_PATH} に問題がある: {}", errs.join(" / ")))
            }
        },
    )?;

    compare_file(
        "scene3d",
        SCENE3D_PATH,
        old.scene3d.as_deref(),
        new.scene3d.as_deref(),
        &mut violations,
        |o, n, out| {
            let old_sc: Scene =
                toml::from_str(o).map_err(|e| format!("基準の {SCENE3D_PATH} を読めない: {e}"))?;
            let new_sc: Scene =
                toml::from_str(n).map_err(|e| format!("現在の {SCENE3D_PATH} を読めない: {e}"))?;
            check_scene("scene3d", SCENE3D_PATH, &old_sc, &new_sc, out);
            Ok(())
        },
        |n| {
            let new_sc: Scene =
                toml::from_str(n).map_err(|e| format!("現在の {SCENE3D_PATH} を読めない: {e}"))?;
            let errs = scene::check_with_width(&new_sc, 12);
            if errs.is_empty() {
                Ok(())
            } else {
                Err(format!("{SCENE3D_PATH} に問題がある: {}", errs.join(" / ")))
            }
        },
    )?;

    compare_file(
        "drawing",
        DRAWING_PATH,
        old.drawing.as_deref(),
        new.drawing.as_deref(),
        &mut violations,
        |o, n, out| {
            let old_d: drawing::Contract =
                toml::from_str(o).map_err(|e| format!("基準の {DRAWING_PATH} を読めない: {e}"))?;
            let new_d: drawing::Contract =
                toml::from_str(n).map_err(|e| format!("現在の {DRAWING_PATH} を読めない: {e}"))?;
            check_drawing(&old_d, &new_d, out)?;
            Ok(())
        },
        |n| {
            let _new_d: drawing::Contract =
                toml::from_str(n).map_err(|e| format!("現在の {DRAWING_PATH} を読めない: {e}"))?;
            Ok(())
        },
    )?;

    compare_file(
        "catalog",
        CODES_PATH,
        old.codes.as_deref(),
        new.codes.as_deref(),
        &mut violations,
        |o, n, out| {
            let old_r: Registry =
                toml::from_str(o).map_err(|e| format!("基準の {CODES_PATH} を読めない: {e}"))?;
            let new_r: Registry =
                toml::from_str(n).map_err(|e| format!("現在の {CODES_PATH} を読めない: {e}"))?;
            check_catalog(&old_r, &new_r, out);
            Ok(())
        },
        |n| {
            let new_r: Registry =
                toml::from_str(n).map_err(|e| format!("現在の {CODES_PATH} を読めない: {e}"))?;
            let errs = catalog::check(&new_r, &[]);
            if errs.is_empty() {
                Ok(())
            } else {
                Err(format!("{CODES_PATH} に問題がある: {}", errs.join(" / ")))
            }
        },
    )?;

    compare_file(
        "wit",
        WIT_PATH,
        old.wit.as_deref(),
        new.wit.as_deref(),
        &mut violations,
        |o, n, out| {
            let old_w = parse_wit(o).map_err(|e| format!("基準の {WIT_PATH} を読めない: {e}"))?;
            let new_w = parse_wit(n).map_err(|e| format!("現在の {WIT_PATH} を読めない: {e}"))?;
            check_wit(&old_w, &new_w, out);
            Ok(())
        },
        |n| {
            parse_wit(n).map_err(|e| format!("現在の {WIT_PATH} を読めない: {e}"))?;
            Ok(())
        },
    )?;

    compare_file(
        "live_wire",
        DISPLAY_WIRE_PATH,
        old.display_wire.as_deref(),
        new.display_wire.as_deref(),
        &mut violations,
        |o, n, out| {
            let old_dw = parse_display_wire(o)
                .map_err(|e| format!("基準の {DISPLAY_WIRE_PATH} を読めない: {e}"))?;
            let new_dw = parse_display_wire(n)
                .map_err(|e| format!("現在の {DISPLAY_WIRE_PATH} を読めない: {e}"))?;
            check_display_wire(&old_dw, &new_dw, out);
            Ok(())
        },
        |n| {
            parse_display_wire(n)
                .map_err(|e| format!("現在の {DISPLAY_WIRE_PATH} を読めない: {e}"))?;
            Ok(())
        },
    )?;

    compare_file(
        "capabilities",
        CAPABILITIES_PATH,
        old.capabilities.as_deref(),
        new.capabilities.as_deref(),
        &mut violations,
        |o, n, out| {
            let old_rules = format_id_rules(o)?;
            let new_rules = format_id_rules(n)?;
            for (id, old_version) in old_rules {
                match new_rules.get(&id) {
                    None => out.push(Violation::new(
                        format!("capabilities:format.removed:{id}"),
                        format!("{CAPABILITIES_PATH}: 形式 `{id}` が削除された"),
                    )),
                    Some(version) if *version != old_version => out.push(Violation::new(
                        format!("capabilities:id_rules.changed:{id}"),
                        format!("{CAPABILITIES_PATH}: 形式 `{id}` の id_rules が {old_version} から {version} に変わった"),
                    )),
                    _ => {}
                }
            }
            Ok(())
        },
        |n| format_id_rules(n).map(|_| ()),
    )?;
    Ok(violations)
}

/// 全モジュールの適合テストで実際の応答と照合する形式一覧を読む。
fn format_id_rules(source: &str) -> Result<BTreeMap<String, u64>, String> {
    let case = zumen_json::parse(source.as_bytes()).map_err(|e| {
        format!(
            "{CAPABILITIES_PATH}: JSON を読めない（{} バイト目）",
            e.offset
        )
    })?;
    let Some(Value::Array(steps)) = case.pointer("/steps") else {
        return Err(format!("{CAPABILITIES_PATH}: steps が配列でない"));
    };
    let formats = steps.iter().filter(|step| matches!(step.pointer("/call/op"), Some(Value::String(op)) if op == "capabilities"))
        .find_map(|step| step.pointer("/expect/~1result~1formats"));
    let Some(Value::Array(formats)) = formats else {
        return Err(format!(
            "{CAPABILITIES_PATH}: capabilities の形式一覧がない"
        ));
    };
    let mut rules = BTreeMap::new();
    for format in formats {
        let Some(Value::String(id)) = format.pointer("/id") else {
            return Err(format!("{CAPABILITIES_PATH}: 形式の id がない"));
        };
        let Some(Value::Number(version)) = format.pointer("/id_rules") else {
            return Err(format!(
                "{CAPABILITIES_PATH}: 形式 `{id}` の id_rules がない"
            ));
        };
        let version = version
            .as_str()
            .parse::<u64>()
            .map_err(|_| format!("{CAPABILITIES_PATH}: 形式 `{id}` の id_rules が整数でない"))?;
        if rules.insert(id.clone(), version).is_some() {
            return Err(format!("{CAPABILITIES_PATH}: 形式 `{id}` が重複している"));
        }
    }
    Ok(rules)
}

fn compare_file<F, V>(
    prefix: &str,
    path: &str,
    old: Option<&str>,
    new: Option<&str>,
    out: &mut Vec<Violation>,
    compare: F,
    validate_new: V,
) -> Result<(), String>
where
    F: FnOnce(&str, &str, &mut Vec<Violation>) -> Result<(), String>,
    V: FnOnce(&str) -> Result<(), String>,
{
    match (old, new) {
        (Some(o), Some(n)) => compare(o, n, out),
        (Some(_), None) => {
            out.push(Violation::new(
                format!("{prefix}:file.removed"),
                format!("{path} が削除された"),
            ));
            Ok(())
        }
        (None, Some(n)) => validate_new(n),
        (None, None) => Ok(()),
    }
}

/// バージョン方針（0.x と 1.0+）と例外ファイルを評価する
fn apply_policy(
    base_ref: &str,
    base_version: Option<&SemVer>,
    current_version: &SemVer,
    violations: &[Violation],
    allowlist: &Allowlist,
) -> Vec<String> {
    let mut errors = Vec::new();

    if !allowlist.allow.is_empty() {
        if current_version.major >= 1 {
            errors.push(format!(
                "パッケージのバージョン（{current_version}）が 1.0.0 以降のため、互換検査の例外（{DEFAULT_ALLOWLIST}）は使えない（決定 0015）"
            ));
            for v in violations {
                errors.push(format!("[{}] {}", v.key, v.message));
            }
            return errors;
        }
        if let Some(base_ver) = base_version
            && current_version.is_zero_x_patch_from(base_ver)
        {
            errors.push(format!(
                "0.x のパッチバージョン（{base_ver} → {current_version}）では破壊的変更の例外を置けない。マイナーバージョンを上げる（決定 0015）"
            ));
            for v in violations {
                errors.push(format!("[{}] {}", v.key, v.message));
            }
            return errors;
        }
    }

    let mut allowed_keys = BTreeSet::new();
    for (index, entry) in allowlist.allow.iter().enumerate() {
        let label = format!("例外 #{}", index + 1);
        if entry.base.trim().is_empty() {
            errors.push(format!("{label}: base が空"));
            continue;
        }
        if entry.key.trim().is_empty() {
            errors.push(format!("{label}: key が空"));
            continue;
        }
        if entry.reason.trim().is_empty() {
            errors.push(format!("{label}（`{}`）: reason が空", entry.key));
            continue;
        }
        if entry.migration.trim().is_empty() {
            errors.push(format!(
                "{label}（`{}`）: migration（移行手順・リリースノート参照）が空",
                entry.key
            ));
            continue;
        }
        if entry.base != base_ref {
            errors.push(format!(
                "{label}（`{}`）: base `{}` が比較対象 `{base_ref}` と合わない。不要になった例外を消す",
                entry.key, entry.base
            ));
            continue;
        }
        if !allowed_keys.insert(entry.key.as_str()) {
            errors.push(format!(
                "{label}（`{}`）: 同じ key が重なっている",
                entry.key
            ));
        }
    }

    let mut matched = BTreeSet::new();
    for v in violations {
        if allowed_keys.contains(v.key.as_str()) {
            matched.insert(v.key.as_str());
        } else {
            errors.push(format!("[{}] {}", v.key, v.message));
        }
    }

    for key in &allowed_keys {
        if !matched.contains(key) {
            errors.push(format!(
                "例外 `{key}` に当たる破壊的変更がない。不要になった例外を消す"
            ));
        }
    }

    errors
}

/// `schema/boundary.toml` の後方互換を検査する
pub fn check_boundary(old: &Boundary, new: &Boundary, out: &mut Vec<Violation>) {
    if new.versions.abi < old.versions.abi {
        out.push(Violation::new(
            "boundary:version.abi_regressed",
            format!(
                "{BOUNDARY_PATH}: versions.abi が {} から {} に下がった",
                old.versions.abi, new.versions.abi
            ),
        ));
    } else if new.versions.abi > old.versions.abi {
        out.push(Violation::new(
            "boundary:version.abi_major_changed",
            format!(
                "{BOUNDARY_PATH}: versions.abi が {} から {} に上がった（ABI の破壊的変更）",
                old.versions.abi, new.versions.abi
            ),
        ));
    }

    if new.versions.schema_major < old.versions.schema_major {
        out.push(Violation::new(
            "boundary:version.schema_major_regressed",
            format!(
                "{BOUNDARY_PATH}: versions.schema-major が {} から {} に下がった",
                old.versions.schema_major, new.versions.schema_major
            ),
        ));
    } else if new.versions.schema_major > old.versions.schema_major {
        out.push(Violation::new(
            "boundary:version.schema_major_changed",
            format!(
                "{BOUNDARY_PATH}: versions.schema-major が {} から {} に上がった（スキーマのメジャーバージョン変更）",
                old.versions.schema_major, new.versions.schema_major
            ),
        ));
    } else if new.versions.schema_minor < old.versions.schema_minor {
        out.push(Violation::new(
            "boundary:version.schema_minor_regressed",
            format!(
                "{BOUNDARY_PATH}: versions.schema-minor が {} から {} に下がった",
                old.versions.schema_minor, new.versions.schema_minor
            ),
        ));
    }

    let new_statuses: BTreeMap<&str, i32> = new
        .status
        .iter()
        .map(|s| (s.name.as_str(), s.value))
        .collect();
    let old_status_values: BTreeMap<i32, &str> = old
        .status
        .iter()
        .map(|s| (s.value, s.name.as_str()))
        .collect();
    for s in &old.status {
        match new_statuses.get(s.name.as_str()) {
            None => out.push(Violation::new(
                format!("boundary:status.removed:{}", s.name),
                format!(
                    "{BOUNDARY_PATH}: 状態コード `{}`（値 {}）が削除された",
                    s.name, s.value
                ),
            )),
            Some(&new_val) if new_val != s.value => out.push(Violation::new(
                format!("boundary:status.value_changed:{}", s.name),
                format!(
                    "{BOUNDARY_PATH}: 状態コード `{}` の値が {} から {new_val} に変わった",
                    s.name, s.value
                ),
            )),
            Some(_) => {}
        }
    }
    for s in &new.status {
        if let Some(&old_name) = old_status_values.get(&s.value)
            && old_name != s.name
        {
            out.push(Violation::new(
                format!("boundary:status.value_reused:{}", s.value),
                format!(
                    "{BOUNDARY_PATH}: 状態コードの値 {} が `{old_name}` から `{}` に再利用された",
                    s.value, s.name
                ),
            ));
        }
    }

    let new_functions: BTreeMap<&str, &boundary::Function> =
        new.functions.iter().map(|f| (f.name.as_str(), f)).collect();
    for old_fn in &old.functions {
        let Some(new_fn) = new_functions.get(old_fn.name.as_str()) else {
            out.push(Violation::new(
                format!("boundary:function.removed:{}", old_fn.name),
                format!("{BOUNDARY_PATH}: 関数 `{}` が削除された", old_fn.name),
            ));
            continue;
        };
        if new_fn.returns != old_fn.returns {
            out.push(Violation::new(
                format!("boundary:function.return_changed:{}", old_fn.name),
                format!(
                    "{BOUNDARY_PATH}: 関数 `{}` の戻り値の型が `{}` から `{}` に変わった",
                    old_fn.name, old_fn.returns, new_fn.returns
                ),
            ));
        }
        for target in &old_fn.targets {
            if !new_fn.targets.iter().any(|t| t == target) {
                out.push(Violation::new(
                    format!("boundary:function.target_removed:{}.{target}", old_fn.name),
                    format!(
                        "{BOUNDARY_PATH}: 関数 `{}` から対象 `{target}` が削除された",
                        old_fn.name
                    ),
                ));
            }
        }
        if new_fn.params.len() != old_fn.params.len() {
            out.push(Violation::new(
                format!("boundary:function.params_changed:{}", old_fn.name),
                format!(
                    "{BOUNDARY_PATH}: 関数 `{}` の引数の数が {} から {} に変わった",
                    old_fn.name,
                    old_fn.params.len(),
                    new_fn.params.len()
                ),
            ));
        } else {
            for (old_p, new_p) in old_fn.params.iter().zip(&new_fn.params) {
                if new_p.ty != old_p.ty {
                    out.push(Violation::new(
                        format!(
                            "boundary:function.param_type_changed:{}.{}",
                            old_fn.name, old_p.name
                        ),
                        format!(
                            "{BOUNDARY_PATH}: 関数 `{}` の引数 `{}` の型が `{}` から `{}` に変わった",
                            old_fn.name, old_p.name, old_p.ty, new_p.ty
                        ),
                    ));
                }
                if new_p.name != old_p.name {
                    out.push(Violation::new(
                        format!(
                            "boundary:function.param_name_changed:{}.{}",
                            old_fn.name, old_p.name
                        ),
                        format!(
                            "{BOUNDARY_PATH}: 関数 `{}` の引数の名前が `{}` から `{}` に変わった",
                            old_fn.name, old_p.name, new_p.name
                        ),
                    ));
                }
            }
        }
    }

    let new_modules: BTreeMap<&str, &boundary::Module> =
        new.modules.iter().map(|m| (m.name.as_str(), m)).collect();
    for old_mod in &old.modules {
        let Some(new_mod) = new_modules.get(old_mod.name.as_str()) else {
            out.push(Violation::new(
                format!("boundary:module.removed:{}", old_mod.name),
                format!(
                    "{BOUNDARY_PATH}: モジュール `{}` が削除された",
                    old_mod.name
                ),
            ));
            continue;
        };
        for fmt in &old_mod.formats {
            if !new_mod.formats.iter().any(|f| f == fmt) {
                out.push(Violation::new(
                    format!("boundary:module.format_removed:{}.{fmt}", old_mod.name),
                    format!(
                        "{BOUNDARY_PATH}: モジュール `{}` から形式 `{fmt}` が削除された",
                        old_mod.name
                    ),
                ));
            }
        }
        for op in &old_mod.ops {
            if !new_mod.ops.iter().any(|o| o == op) {
                out.push(Violation::new(
                    format!("boundary:module.op_removed:{}.{op}", old_mod.name),
                    format!(
                        "{BOUNDARY_PATH}: モジュール `{}` から op `{op}` が削除された",
                        old_mod.name
                    ),
                ));
            }
        }
    }

    let new_detections: BTreeSet<(&str, &str)> = new
        .detection
        .iter()
        .map(|d| (d.format.as_str(), d.module.as_str()))
        .collect();
    let mut removed_pairs = BTreeSet::new();
    let mut checked_detections = BTreeSet::new();
    for old_det in &old.detection {
        let pair = (old_det.format.as_str(), old_det.module.as_str());
        if checked_detections.insert(pair) && !new_detections.contains(&pair) {
            removed_pairs.insert(pair);
            out.push(Violation::new(
                format!("boundary:detection.removed:{}.{}", pair.0, pair.1),
                format!(
                    "{BOUNDARY_PATH}: 形式 `{}`（モジュール `{}`）の判定規則が削除された",
                    pair.0, pair.1
                ),
            ));
        }
    }

    // 個別の判定規則（bytes・lines・step-schema・xml-root・zip-entry・zip-prefix）の削除と
    // エントリ間の優先順変更を検出する。
    let mut new_rule_positions: BTreeMap<(&str, &str, DetectionRule), usize> = BTreeMap::new();
    for (entry_index, det) in new.detection.iter().enumerate() {
        for raw_rule in &det.rules {
            for rule in expand_detection_rules(raw_rule) {
                new_rule_positions
                    .entry((det.format.as_str(), det.module.as_str(), rule))
                    .or_insert(entry_index);
            }
        }
    }

    let mut max_prev_entry: Option<(usize, String)> = None;
    let mut reported_removed_rules = BTreeSet::new();
    let mut reported_reordered_rules = BTreeSet::new();
    for old_det in &old.detection {
        let pair = (old_det.format.as_str(), old_det.module.as_str());
        if removed_pairs.contains(&pair) {
            continue;
        }
        let mut entry_max_pos: Option<usize> = None;
        for raw_rule in &old_det.rules {
            for rule in expand_detection_rules(raw_rule) {
                let rule_label = rule.key_label();
                let key_id = format!("{}.{}:{rule_label}", pair.0, pair.1);
                match new_rule_positions.get(&(pair.0, pair.1, rule)) {
                    None => {
                        if reported_removed_rules.insert(key_id.clone()) {
                            out.push(Violation::new(
                                format!("boundary:detection.rule_removed:{key_id}"),
                                format!(
                                    "{BOUNDARY_PATH}: 形式 `{}`（モジュール `{}`）の判定規則 `{rule_label}` が削除または変更された",
                                    pair.0, pair.1
                                ),
                            ));
                        }
                    }
                    Some(&new_pos) => {
                        if let Some((prev_pos, prev_label)) = &max_prev_entry
                            && new_pos < *prev_pos
                            && reported_reordered_rules.insert(key_id.clone())
                        {
                            out.push(Violation::new(
                                format!("boundary:detection.reordered:{key_id}"),
                                format!(
                                    "{BOUNDARY_PATH}: 形式 `{}`（モジュール `{}`）の判定規則 `{rule_label}` の優先順が `{prev_label}` より前へ移動した（判定結果が変わる）",
                                    pair.0, pair.1
                                ),
                            ));
                        }
                        entry_max_pos = Some(entry_max_pos.map_or(new_pos, |m| m.max(new_pos)));
                    }
                }
            }
        }
        if let Some(pos) = entry_max_pos
            && max_prev_entry.as_ref().is_none_or(|(prev, _)| pos > *prev)
        {
            max_prev_entry = Some((pos, format!("{}.{}", pair.0, pair.1)));
        }
    }
}

/// 判定規則の正規化表現（`zip-entry`・`zip-prefix` は個別の組み合わせへ展開して追加と削除を判別する）
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum DetectionRule {
    Bytes {
        offset: usize,
        bytes: Vec<u8>,
    },
    Lines(Vec<String>),
    StepSchema(String),
    XmlRoot {
        name: String,
        namespace: Option<String>,
    },
    ZipEntry(String),
    ZipName {
        prefix: String,
        suffix: String,
    },
}

impl DetectionRule {
    fn key_label(&self) -> String {
        match self {
            Self::Bytes { offset, bytes } => {
                let mut hex = String::with_capacity(bytes.len() * 2);
                for b in bytes {
                    let _ = write!(hex, "{b:02x}");
                }
                format!("bytes@{offset}:{hex}")
            }
            Self::Lines(lines) => format!("lines:{}", lines.join("|")),
            Self::StepSchema(prefix) => format!("step-schema:{prefix}"),
            Self::XmlRoot {
                name,
                namespace: Some(ns),
            } => format!("xml-root:{name}@{ns}"),
            Self::XmlRoot {
                name,
                namespace: None,
            } => format!("xml-root:{name}"),
            Self::ZipEntry(suffix) => format!("zip-entry:{suffix}"),
            Self::ZipName { prefix, suffix } => format!("zip-name:{prefix}*{suffix}"),
        }
    }
}

fn expand_detection_rules(rule: &boundary::Rule) -> Vec<DetectionRule> {
    match rule.kind() {
        Some(RuleKind::Bytes { offset, bytes }) => vec![DetectionRule::Bytes {
            offset,
            bytes: bytes.to_vec(),
        }],
        Some(RuleKind::Lines(lines)) => vec![DetectionRule::Lines(lines.to_vec())],
        Some(RuleKind::StepSchema(prefix)) => {
            vec![DetectionRule::StepSchema(prefix.to_string())]
        }
        Some(RuleKind::XmlRoot { name, namespace }) => vec![DetectionRule::XmlRoot {
            name: name.to_string(),
            namespace: namespace.map(str::to_string),
        }],
        Some(RuleKind::ZipEntry(suffixes)) => suffixes
            .iter()
            .map(|suffix| DetectionRule::ZipEntry(suffix.clone()))
            .collect(),
        Some(RuleKind::ZipName { prefixes, suffixes }) => {
            let mut expanded = Vec::with_capacity(prefixes.len() * suffixes.len());
            for prefix in prefixes {
                for suffix in suffixes {
                    expanded.push(DetectionRule::ZipName {
                        prefix: prefix.clone(),
                        suffix: suffix.clone(),
                    });
                }
            }
            expanded
        }
        None => Vec::new(),
    }
}

fn format_examples(items: &[String]) -> String {
    const MAX_SHOWN: usize = 5;
    if items.len() <= MAX_SHOWN {
        items.join("・")
    } else {
        format!(
            "{} ほか {} 件",
            items[..MAX_SHOWN].join("・"),
            items.len() - MAX_SHOWN
        )
    }
}

/// メッセージの定義が要求（入力）側・応答（出力）側のどちらから参照されるか
#[derive(Clone, Copy, Debug, Default)]
struct Role {
    input: bool,
    output: bool,
}

impl Role {
    /// 応答専用（要求からは到達せず、応答からのみ到達する）
    fn is_output_only(self) -> bool {
        self.output && !self.input
    }

    /// 要求専用（応答からは到達せず、要求からのみ到達する）
    fn is_input_only(self) -> bool {
        self.input && !self.output
    }
}

fn collect_refs_in_ty<'a>(ty: &'a Ty, out: &mut Vec<&'a str>) {
    match ty {
        Ty::Ref(name) => out.push(name.as_str()),
        Ty::Array(inner) | Ty::Map(inner) => collect_refs_in_ty(inner, out),
        _ => {}
    }
}

fn reachable_defs<'a>(schema: &'a Schema, roots: &[&'a str]) -> BTreeSet<&'a str> {
    let mut visited = BTreeSet::new();
    let mut stack: Vec<&'a str> = roots.to_vec();
    while let Some(name) = stack.pop() {
        let Some(def) = schema.def(name) else {
            continue;
        };
        if !visited.insert(def.name.as_str()) {
            continue;
        }
        match &def.shape {
            Shape::Object {
                fields, compose, ..
            } => {
                for target in compose {
                    stack.push(target.as_str());
                }
                for field in fields {
                    collect_refs_in_ty(&field.ty, &mut stack);
                }
            }
            Shape::Union { variants } => {
                for variant in variants {
                    stack.push(variant.as_str());
                }
            }
            Shape::Enum { .. } | Shape::Scalars { .. } | Shape::Handwritten => {}
        }
    }
    visited
}

/// `response` 本体のフィールド型（`result` のように op ごとに形が変わる任意の型も含める）
#[derive(Clone, Debug, PartialEq)]
enum ResponseFieldTy {
    Any,
    Known(Ty),
    Raw(String),
}

/// `response` 本体の 1 フィールド
#[derive(Clone, Debug, PartialEq)]
struct ResponseField {
    name: String,
    ty: ResponseFieldTy,
    required: bool,
}

/// `schema/messages.json` の `$defs/response` から抽出した形
#[derive(Clone, Debug, Default, PartialEq)]
struct ResponseShape {
    present: bool,
    closed: bool,
    fields: Vec<ResponseField>,
    refs: Vec<String>,
}

fn collect_json_refs(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Object(obj) => {
            if let Some(Value::String(reference)) = obj.get("$ref")
                && let Some(target) = reference.strip_prefix("#/$defs/")
            {
                out.push(target.to_string());
            }
            for (_, v) in obj.iter() {
                collect_json_refs(v, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_json_refs(item, out);
            }
        }
        _ => {}
    }
}

fn compact_json(value: &Value) -> String {
    let mut writer = Writer::new();
    writer.value(value);
    String::from_utf8(writer.into_bytes()).unwrap_or_default()
}

fn parse_schema_ty_value(object: &Object) -> Option<Ty> {
    if let Some(Value::String(reference)) = object.get("$ref") {
        return reference
            .strip_prefix("#/$defs/")
            .map(|s| Ty::Ref(s.to_string()));
    }
    if let Some(Value::String(constant)) = object.get("const") {
        return Some(Ty::Const(constant.clone()));
    }
    let Some(Value::String(ty)) = object.get("type") else {
        return None;
    };
    match ty.as_str() {
        "string" => Some(Ty::String),
        "boolean" => Some(Ty::Bool),
        "number" => Some(Ty::Float),
        "integer" => {
            let max_safe = zumen_json::MAX_SAFE_INTEGER;
            let min = match object.get("minimum") {
                Some(Value::Number(n)) => n.to_safe_integer()?,
                None => -max_safe,
                _ => return None,
            };
            let max = match object.get("maximum") {
                Some(Value::Number(n)) => n.to_safe_integer()?,
                None => max_safe,
                _ => return None,
            };
            if min >= 0 {
                Some(Ty::UInt {
                    min: u64::try_from(min).ok()?,
                    max: u64::try_from(max).ok()?,
                })
            } else {
                Some(Ty::Int { min, max })
            }
        }
        "array" => {
            let Value::Object(items) = object.get("items")? else {
                return None;
            };
            Some(Ty::Array(Box::new(parse_schema_ty_value(items)?)))
        }
        "object" => {
            let Value::Object(additional) = object.get("additionalProperties")? else {
                return None;
            };
            Some(Ty::Map(Box::new(parse_schema_ty_value(additional)?)))
        }
        _ => None,
    }
}

fn parse_response_shape(source: &str) -> Result<ResponseShape, String> {
    let root = zumen_json::parse(source.as_bytes())
        .map_err(|e| format!("JSON を読めない（{} バイト目）", e.offset))?;
    let Some(Value::Object(resp_obj)) = root.pointer("/$defs/response") else {
        return Ok(ResponseShape::default());
    };
    let has_props = resp_obj.get("properties").is_some();
    let is_object = resp_obj.get("type") == Some(&Value::String("object".to_string()));
    if !has_props && !is_object {
        return Ok(ResponseShape::default());
    }
    let closed = resp_obj.get("additionalProperties") == Some(&Value::Bool(false));
    let required: BTreeSet<&str> = match resp_obj.get("required") {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|v| match v {
                Value::String(s) => Some(s.as_str()),
                _ => None,
            })
            .collect(),
        _ => BTreeSet::new(),
    };
    let mut fields = Vec::new();
    let mut refs = Vec::new();
    if let Some(Value::Object(props)) = resp_obj.get("properties") {
        for (name, field_val) in props.iter() {
            collect_json_refs(field_val, &mut refs);
            let ty = match field_val {
                Value::Object(obj) => {
                    let untyped = obj.get("type").is_none()
                        && obj.get("$ref").is_none()
                        && obj.get("const").is_none()
                        && obj.get("oneOf").is_none()
                        && obj.get("anyOf").is_none()
                        && obj.get("allOf").is_none();
                    if untyped {
                        ResponseFieldTy::Any
                    } else if let Some(known) = parse_schema_ty_value(obj) {
                        ResponseFieldTy::Known(known)
                    } else {
                        ResponseFieldTy::Raw(compact_json(field_val))
                    }
                }
                _ => ResponseFieldTy::Raw(compact_json(field_val)),
            };
            fields.push(ResponseField {
                name: name.to_string(),
                ty,
                required: required.contains(name),
            });
        }
    }
    Ok(ResponseShape {
        present: true,
        closed,
        fields,
        refs,
    })
}

fn response_field_ty_compatible(old: &ResponseFieldTy, new: &ResponseFieldTy) -> bool {
    let output_role = Role {
        input: false,
        output: true,
    };
    match (old, new) {
        (ResponseFieldTy::Any, ResponseFieldTy::Any) => true,
        (ResponseFieldTy::Known(o), ResponseFieldTy::Known(n)) => ty_compatible(o, n, output_role),
        (ResponseFieldTy::Raw(a), ResponseFieldTy::Raw(b)) => a == b,
        _ => false,
    }
}

fn describe_response_field_ty(ty: &ResponseFieldTy) -> String {
    match ty {
        ResponseFieldTy::Any => "any".to_string(),
        ResponseFieldTy::Known(inner) => describe_ty(inner),
        ResponseFieldTy::Raw(raw) => raw.clone(),
    }
}

fn check_response_shape(old: &ResponseShape, new: &ResponseShape, out: &mut Vec<Violation>) {
    if !old.present {
        return;
    }
    if !new.present {
        out.push(Violation::new(
            "messages:def.shape_changed:response",
            format!(
                "{MESSAGES_PATH}: 定義 `response` のオブジェクト定義（properties）が削除された"
            ),
        ));
        return;
    }
    if old.closed != new.closed {
        out.push(Violation::new(
            "messages:object.closed_changed:response",
            format!(
                "{MESSAGES_PATH}: `response` のオブジェクトの閉じ方（additionalProperties）が変わった"
            ),
        ));
    }
    let new_map: BTreeMap<&str, &ResponseField> =
        new.fields.iter().map(|f| (f.name.as_str(), f)).collect();
    for old_field in &old.fields {
        let Some(new_field) = new_map.get(old_field.name.as_str()) else {
            out.push(Violation::new(
                format!("messages:field.removed:response.{}", old_field.name),
                format!(
                    "{MESSAGES_PATH}: `response` からフィールド `{}` が削除された",
                    old_field.name
                ),
            ));
            continue;
        };
        if !response_field_ty_compatible(&old_field.ty, &new_field.ty) {
            out.push(Violation::new(
                format!("messages:field.type_changed:response.{}", old_field.name),
                format!(
                    "{MESSAGES_PATH}: `response.{}` の型または範囲が変わった（{} → {}）",
                    old_field.name,
                    describe_response_field_ty(&old_field.ty),
                    describe_response_field_ty(&new_field.ty),
                ),
            ));
        }
        if !old_field.required && new_field.required {
            out.push(Violation::new(
                format!("messages:field.made_required:response.{}", old_field.name),
                format!(
                    "{MESSAGES_PATH}: `response.{}` が任意から必須（required）に変わった",
                    old_field.name
                ),
            ));
        } else if old_field.required && !new_field.required {
            out.push(Violation::new(
                format!("messages:field.made_optional:response.{}", old_field.name),
                format!(
                    "{MESSAGES_PATH}: `response.{}` が必須（required）から任意に変わった",
                    old_field.name
                ),
            ));
        }
    }
}

fn classify_roles<'a>(
    old: &'a Schema,
    new: &'a Schema,
    old_resp: Option<&'a ResponseShape>,
    new_resp: Option<&'a ResponseShape>,
) -> BTreeMap<&'a str, Role> {
    let input_roots = ["request", "session_options", "catalog"];
    let mut old_output_roots: Vec<&str> = old
        .defs
        .iter()
        .map(|d| d.name.as_str())
        .filter(|name| *name == "response" || name.ends_with("_result"))
        .collect();
    if let Some(resp) = old_resp {
        for r in &resp.refs {
            old_output_roots.push(r.as_str());
        }
    }
    let mut new_output_roots: Vec<&str> = new
        .defs
        .iter()
        .map(|d| d.name.as_str())
        .filter(|name| *name == "response" || name.ends_with("_result"))
        .collect();
    if let Some(resp) = new_resp {
        for r in &resp.refs {
            new_output_roots.push(r.as_str());
        }
    }

    let old_in = reachable_defs(old, &input_roots);
    let new_in = reachable_defs(new, &input_roots);
    let old_out = reachable_defs(old, &old_output_roots);
    let new_out = reachable_defs(new, &new_output_roots);

    let mut roles = BTreeMap::new();
    for def in &old.defs {
        let name = def.name.as_str();
        roles.insert(
            name,
            Role {
                input: old_in.contains(name) || new_in.contains(name),
                output: old_out.contains(name) || new_out.contains(name),
            },
        );
    }
    roles
}

/// `schema/messages.json` の後方互換を検査する
#[cfg(test)]
pub fn check_messages(old: &Schema, new: &Schema, out: &mut Vec<Violation>) {
    check_messages_with_response(old, new, None, None, out);
}

/// `schema/messages.json` の生 JSON を読み込み、`response` 本体と `blob` などの到達範囲も含めて後方互換を検査する
#[cfg(test)]
pub fn check_messages_json(
    old_json: &str,
    new_json: &str,
    out: &mut Vec<Violation>,
) -> Result<(), String> {
    let old_s = schema::parse(old_json.as_bytes())
        .map_err(|errs| format!("基準の {MESSAGES_PATH} を読めない: {}", errs.join(" / ")))?;
    let new_s = schema::parse(new_json.as_bytes())
        .map_err(|errs| format!("現在の {MESSAGES_PATH} を読めない: {}", errs.join(" / ")))?;
    let old_resp = parse_response_shape(old_json)?;
    let new_resp = parse_response_shape(new_json)?;
    check_messages_with_response(&old_s, &new_s, Some(&old_resp), Some(&new_resp), out);
    Ok(())
}

fn check_messages_with_response(
    old: &Schema,
    new: &Schema,
    old_resp: Option<&ResponseShape>,
    new_resp: Option<&ResponseShape>,
    out: &mut Vec<Violation>,
) {
    let roles = classify_roles(old, new, old_resp, new_resp);
    for old_def in &old.defs {
        let Some(new_def) = new.def(&old_def.name) else {
            out.push(Violation::new(
                format!("messages:def.removed:{}", old_def.name),
                format!("{MESSAGES_PATH}: 定義 `{}` が削除された", old_def.name),
            ));
            continue;
        };
        let role = roles
            .get(old_def.name.as_str())
            .copied()
            .unwrap_or_default();
        check_def(old, new, old_def, new_def, role, out);
    }
    if let (Some(o), Some(n)) = (old_resp, new_resp) {
        check_response_shape(o, n, out);
    }
}

/// `schema/messages.json` に追加された op・定義・フィールド・列挙値・共用体・スカラー項目を列挙する
fn collect_messages_additions(
    old: &Schema,
    new: &Schema,
    old_resp: Option<&ResponseShape>,
    new_resp: Option<&ResponseShape>,
) -> Vec<String> {
    let mut additions = Vec::new();
    let old_ops: BTreeSet<&str> = old.request_tags().into_iter().collect();
    let mut added_op_defs = BTreeSet::new();
    if let Some(Def {
        shape: Shape::Union { variants },
        ..
    }) = new.def("request")
    {
        for variant in variants {
            if let Some((_, tag)) = new.tag_of(variant)
                && !old_ops.contains(tag)
            {
                additions.push(format!("op:{tag}"));
                added_op_defs.insert(variant.as_str());
            }
        }
    }

    let old_def_names: BTreeSet<&str> = old.defs.iter().map(|d| d.name.as_str()).collect();
    for new_def in &new.defs {
        if !old_def_names.contains(new_def.name.as_str())
            && !added_op_defs.contains(new_def.name.as_str())
        {
            additions.push(format!("def:{}", new_def.name));
        }
    }

    for old_def in &old.defs {
        let Some(new_def) = new.def(&old_def.name) else {
            continue;
        };
        let name = &old_def.name;
        match (&old_def.shape, &new_def.shape) {
            (
                Shape::Object {
                    fields: old_fields,
                    compose: old_compose,
                    ..
                },
                Shape::Object {
                    fields: new_fields,
                    compose: new_compose,
                    ..
                },
            ) => {
                for target in new_compose {
                    if !old_compose.iter().any(|c| c == target) {
                        additions.push(format!("compose:{name}.{target}"));
                    }
                }
                let old_names: BTreeSet<&str> =
                    old_fields.iter().map(|f| f.name.as_str()).collect();
                for field in new_fields {
                    if !old_names.contains(field.name.as_str()) {
                        additions.push(format!("field:{name}.{}", field.name));
                    }
                }
            }
            (Shape::Enum { values: old_values }, Shape::Enum { values: new_values }) => {
                let old_set: BTreeSet<&str> = old_values.iter().map(String::as_str).collect();
                for value in new_values {
                    if !old_set.contains(value.as_str()) {
                        additions.push(format!("enum:{name}.{value}"));
                    }
                }
            }
            (
                Shape::Union {
                    variants: old_variants,
                },
                Shape::Union {
                    variants: new_variants,
                },
            ) if name != "request" => {
                let old_tags: BTreeSet<&str> = old_variants
                    .iter()
                    .filter_map(|v| old.tag_of(v).map(|(_, tag)| tag))
                    .collect();
                let old_set: BTreeSet<&str> = old_variants.iter().map(String::as_str).collect();
                for variant in new_variants {
                    match new.tag_of(variant) {
                        Some((_, tag)) => {
                            if !old_tags.contains(tag) {
                                additions.push(format!("union:{name}.{tag}"));
                            }
                        }
                        None => {
                            if !old_set.contains(variant.as_str()) {
                                additions.push(format!("union:{name}.{variant}"));
                            }
                        }
                    }
                }
            }
            (
                Shape::Scalars {
                    members: old_members,
                },
                Shape::Scalars {
                    members: new_members,
                },
            ) => {
                for member in new_members {
                    let exists = match member {
                        Member::Const { value, .. } => old_members
                            .iter()
                            .any(|m| matches!(m, Member::Const { value: v, .. } if v == value)),
                        Member::String { .. } => old_members
                            .iter()
                            .any(|m| matches!(m, Member::String { .. })),
                        Member::Number { .. } => old_members
                            .iter()
                            .any(|m| matches!(m, Member::Number { .. })),
                        Member::Integer { .. } => old_members
                            .iter()
                            .any(|m| matches!(m, Member::Integer { .. })),
                    };
                    if !exists {
                        let label = match member {
                            Member::Const { value, .. } => value.as_str(),
                            Member::String { .. } => "string",
                            Member::Number { .. } => "number",
                            Member::Integer { .. } => "integer",
                        };
                        additions.push(format!("scalars:{name}.{label}"));
                    }
                }
            }
            _ => {}
        }
    }

    if let (Some(o), Some(n)) = (old_resp, new_resp) {
        if !o.present && n.present {
            additions.push("def:response".to_string());
        } else if o.present && n.present {
            let old_names: BTreeSet<&str> = o.fields.iter().map(|f| f.name.as_str()).collect();
            for field in &n.fields {
                if !old_names.contains(field.name.as_str()) {
                    additions.push(format!("field:response.{}", field.name));
                }
            }
        }
    }

    additions
}

fn check_def(
    old_schema: &Schema,
    new_schema: &Schema,
    old_def: &Def,
    new_def: &Def,
    role: Role,
    out: &mut Vec<Violation>,
) {
    let name = &old_def.name;
    match (&old_def.shape, &new_def.shape) {
        (
            Shape::Object {
                fields: old_fields,
                compose: old_compose,
                closed: old_closed,
            },
            Shape::Object {
                fields: new_fields,
                compose: new_compose,
                closed: new_closed,
            },
        ) => {
            if old_closed != new_closed {
                out.push(Violation::new(
                    format!("messages:object.closed_changed:{name}"),
                    format!(
                        "{MESSAGES_PATH}: `{name}` のオブジェクトの閉じ方（additionalProperties / allOf）が変わった"
                    ),
                ));
            }
            for target in old_compose {
                if !new_compose.iter().any(|c| c == target) {
                    out.push(Violation::new(
                        format!("messages:object.compose_removed:{name}.{target}"),
                        format!("{MESSAGES_PATH}: `{name}` の allOf から `{target}` が削除された"),
                    ));
                }
            }
            for target in new_compose {
                if !old_compose.iter().any(|c| c == target)
                    && !role.is_output_only()
                    && let Some(Def {
                        shape: Shape::Object { fields, .. },
                        ..
                    }) = new_schema.def(target)
                    && fields.iter().any(|f| f.required)
                {
                    out.push(Violation::new(
                        format!("messages:object.compose_required_added:{name}.{target}"),
                        format!(
                            "{MESSAGES_PATH}: `{name}` の allOf に必須フィールドを持つ `{target}` が追加された"
                        ),
                    ));
                }
            }
            check_object_fields(name, old_fields, new_fields, role, out);
        }
        (Shape::Enum { values: old_values }, Shape::Enum { values: new_values }) => {
            for value in old_values {
                if !new_values.iter().any(|v| v == value) {
                    out.push(Violation::new(
                        format!("messages:enum.value_removed:{name}.{value}"),
                        format!("{MESSAGES_PATH}: 列挙 `{name}` から値 `{value}` が削除された"),
                    ));
                }
            }
        }
        (
            Shape::Union {
                variants: old_variants,
            },
            Shape::Union {
                variants: new_variants,
            },
        ) => {
            check_union(
                old_schema,
                new_schema,
                name,
                old_variants,
                new_variants,
                out,
            );
        }
        (
            Shape::Scalars {
                members: old_members,
            },
            Shape::Scalars {
                members: new_members,
            },
        ) => {
            check_scalars(name, old_members, new_members, role, out);
        }
        (Shape::Handwritten, Shape::Handwritten) => {}
        _ => out.push(Violation::new(
            format!("messages:def.shape_changed:{name}"),
            format!("{MESSAGES_PATH}: 定義 `{name}` の形（object / enum / oneOf）が変わった"),
        )),
    }
}

fn check_object_fields(
    owner: &str,
    old_fields: &[Field],
    new_fields: &[Field],
    role: Role,
    out: &mut Vec<Violation>,
) {
    let new_map: BTreeMap<&str, &Field> = new_fields.iter().map(|f| (f.name.as_str(), f)).collect();
    let old_names: BTreeSet<&str> = old_fields.iter().map(|f| f.name.as_str()).collect();

    for old_field in old_fields {
        let Some(new_field) = new_map.get(old_field.name.as_str()) else {
            out.push(Violation::new(
                format!("messages:field.removed:{owner}.{}", old_field.name),
                format!(
                    "{MESSAGES_PATH}: `{owner}` からフィールド `{}` が削除された",
                    old_field.name
                ),
            ));
            continue;
        };
        if !ty_compatible(&old_field.ty, &new_field.ty, role) {
            out.push(Violation::new(
                format!("messages:field.type_changed:{owner}.{}", old_field.name),
                format!(
                    "{MESSAGES_PATH}: `{owner}.{}` の型または範囲が変わった（{} → {}）",
                    old_field.name,
                    describe_ty(&old_field.ty),
                    describe_ty(&new_field.ty),
                ),
            ));
        }
        if !old_field.required && new_field.required {
            out.push(Violation::new(
                format!("messages:field.made_required:{owner}.{}", old_field.name),
                format!(
                    "{MESSAGES_PATH}: `{owner}.{}` が任意から必須（required）に変わった",
                    old_field.name
                ),
            ));
        } else if old_field.required && !new_field.required {
            out.push(Violation::new(
                format!("messages:field.made_optional:{owner}.{}", old_field.name),
                format!(
                    "{MESSAGES_PATH}: `{owner}.{}` が必須（required）から任意に変わった",
                    old_field.name
                ),
            ));
        }
    }

    for new_field in new_fields {
        if !old_names.contains(new_field.name.as_str())
            && new_field.required
            && !role.is_output_only()
        {
            out.push(Violation::new(
                format!("messages:field.required_added:{owner}.{}", new_field.name),
                format!(
                    "{MESSAGES_PATH}: `{owner}` に新しい必須フィールド `{}` が追加された（要求・共有オブジェクトに足すフィールドは任意にする）",
                    new_field.name
                ),
            ));
        }
    }
}

fn check_union(
    old_schema: &Schema,
    new_schema: &Schema,
    name: &str,
    old_variants: &[String],
    new_variants: &[String],
    out: &mut Vec<Violation>,
) {
    let old_tag_field = old_variants
        .first()
        .and_then(|v| old_schema.tag_of(v))
        .map(|(field, _)| field);
    let new_tag_field = new_variants
        .first()
        .and_then(|v| new_schema.tag_of(v))
        .map(|(field, _)| field);
    if old_tag_field.is_some() && new_tag_field.is_some() && old_tag_field != new_tag_field {
        out.push(Violation::new(
            format!("messages:union.tag_changed:{name}"),
            format!(
                "{MESSAGES_PATH}: 共用体 `{name}` のタグのフィールドが `{}` から `{}` に変わった",
                old_tag_field.unwrap_or(""),
                new_tag_field.unwrap_or(""),
            ),
        ));
    }

    let new_by_tag: BTreeMap<&str, &str> = new_variants
        .iter()
        .filter_map(|v| {
            new_schema
                .tag_of(v)
                .map(|(_, tag_val)| (tag_val, v.as_str()))
        })
        .collect();

    for old_variant in old_variants {
        let Some((_, tag_value)) = old_schema.tag_of(old_variant) else {
            if !new_variants.iter().any(|v| v == old_variant) {
                out.push(Violation::new(
                    format!("messages:union.variant_removed:{name}.{old_variant}"),
                    format!("{MESSAGES_PATH}: 共用体 `{name}` から `{old_variant}` が削除された"),
                ));
            }
            continue;
        };
        match new_by_tag.get(tag_value) {
            None => {
                if name == "request" {
                    out.push(Violation::new(
                        format!("messages:op.removed:{tag_value}"),
                        format!("{MESSAGES_PATH}: op `{tag_value}` が削除された"),
                    ));
                } else {
                    out.push(Violation::new(
                        format!("messages:union.variant_removed:{name}.{tag_value}"),
                        format!(
                            "{MESSAGES_PATH}: 共用体 `{name}` からタグ値 `{tag_value}`（`{old_variant}`）が削除された"
                        ),
                    ));
                }
            }
            Some(&new_variant) if new_variant != old_variant => {
                out.push(Violation::new(
                    format!("messages:union.variant_renamed:{name}.{tag_value}"),
                    format!(
                        "{MESSAGES_PATH}: 共用体 `{name}` のタグ値 `{tag_value}` の定義が `{old_variant}` から `{new_variant}` に変わった"
                    ),
                ));
            }
            Some(_) => {}
        }
    }
}

fn check_scalars(
    owner: &str,
    old_members: &[Member],
    new_members: &[Member],
    role: Role,
    out: &mut Vec<Violation>,
) {
    for member in old_members {
        match member {
            Member::Const { value, .. } => {
                let found = new_members
                    .iter()
                    .any(|m| matches!(m, Member::Const { value: v, .. } if v == value));
                if !found {
                    out.push(Violation::new(
                        format!("messages:scalars.const_removed:{owner}.{value}"),
                        format!("{MESSAGES_PATH}: `{owner}` から定数 `{value}` が削除された"),
                    ));
                }
            }
            Member::String { .. } => {
                let found = new_members
                    .iter()
                    .any(|m| matches!(m, Member::String { .. }));
                if !found {
                    out.push(Violation::new(
                        format!("messages:scalars.member_removed:{owner}.string"),
                        format!("{MESSAGES_PATH}: `{owner}` から文字列の形が削除された"),
                    ));
                }
            }
            Member::Number { .. } => {
                let found = new_members
                    .iter()
                    .any(|m| matches!(m, Member::Number { .. }));
                if !found {
                    out.push(Violation::new(
                        format!("messages:scalars.member_removed:{owner}.number"),
                        format!("{MESSAGES_PATH}: `{owner}` から実数の形が削除された"),
                    ));
                }
            }
            Member::Integer { min, max, .. } => {
                let matched = new_members.iter().find_map(|m| match m {
                    Member::Integer {
                        min: n_min,
                        max: n_max,
                        ..
                    } => Some((*n_min, *n_max)),
                    _ => None,
                });
                match matched {
                    None => out.push(Violation::new(
                        format!("messages:scalars.member_removed:{owner}.integer"),
                        format!("{MESSAGES_PATH}: `{owner}` から整数の形が削除された"),
                    )),
                    Some((n_min, n_max))
                        if !int_range_compatible(*min, *max, n_min, n_max, role) =>
                    {
                        out.push(Violation::new(
                            format!("messages:scalars.integer_range_changed:{owner}"),
                            format!(
                                "{MESSAGES_PATH}: `{owner}` の整数の範囲が {min}〜{max} から {n_min}〜{n_max} に変わった"
                            ),
                        ));
                    }
                    Some(_) => {}
                }
            }
        }
    }
}

fn int_range_compatible(
    old_min: i64,
    old_max: i64,
    new_min: i64,
    new_max: i64,
    role: Role,
) -> bool {
    if role.is_input_only() {
        new_min <= old_min && new_max >= old_max
    } else if role.is_output_only() {
        new_min >= old_min && new_max <= old_max
    } else {
        new_min == old_min && new_max == old_max
    }
}

fn uint_range_compatible(
    old_min: u64,
    old_max: u64,
    new_min: u64,
    new_max: u64,
    role: Role,
) -> bool {
    if role.is_input_only() {
        new_min <= old_min && new_max >= old_max
    } else if role.is_output_only() {
        new_min >= old_min && new_max <= old_max
    } else {
        new_min == old_min && new_max == old_max
    }
}

fn ty_compatible(old: &Ty, new: &Ty, role: Role) -> bool {
    match (old, new) {
        (Ty::String, Ty::String) | (Ty::Bool, Ty::Bool) | (Ty::Float, Ty::Float) => true,
        (
            Ty::UInt {
                min: o_min,
                max: o_max,
            },
            Ty::UInt {
                min: n_min,
                max: n_max,
            },
        ) => uint_range_compatible(*o_min, *o_max, *n_min, *n_max, role),
        (
            Ty::Int {
                min: o_min,
                max: o_max,
            },
            Ty::Int {
                min: n_min,
                max: n_max,
            },
        ) => int_range_compatible(*o_min, *o_max, *n_min, *n_max, role),
        (Ty::Ref(a), Ty::Ref(b)) | (Ty::Const(a), Ty::Const(b)) => a == b,
        (Ty::Array(a), Ty::Array(b)) | (Ty::Map(a), Ty::Map(b)) => ty_compatible(a, b, role),
        _ => false,
    }
}

fn describe_ty(ty: &Ty) -> String {
    match ty {
        Ty::String => "string".to_string(),
        Ty::Bool => "boolean".to_string(),
        Ty::UInt { min, max } => format!("uint({min}..={max})"),
        Ty::Int { min, max } => format!("int({min}..={max})"),
        Ty::Float => "number".to_string(),
        Ty::Ref(name) => format!("$ref({name})"),
        Ty::Array(inner) => format!("array<{}>", describe_ty(inner)),
        Ty::Map(inner) => format!("map<{}>", describe_ty(inner)),
        Ty::Const(value) => format!("const({value})"),
    }
}

/// `schema/scene.toml`・`schema/scene3d.toml` の後方互換を検査する
pub fn check_scene(prefix: &str, path: &str, old: &Scene, new: &Scene, out: &mut Vec<Violation>) {
    if new.versions.major < old.versions.major {
        out.push(Violation::new(
            format!("{prefix}:version.major_regressed"),
            format!(
                "{path}: versions.major が {} から {} に下がった",
                old.versions.major, new.versions.major
            ),
        ));
    } else if new.versions.major > old.versions.major {
        out.push(Violation::new(
            format!("{prefix}:version.major_changed"),
            format!(
                "{path}: versions.major が {} から {} に上がった（バイナリ配置のメジャーバージョン変更）",
                old.versions.major, new.versions.major
            ),
        ));
    } else if new.versions.minor < old.versions.minor {
        out.push(Violation::new(
            format!("{prefix}:version.minor_regressed"),
            format!(
                "{path}: versions.minor が {} から {} に下がった",
                old.versions.minor, new.versions.minor
            ),
        ));
    }

    let new_positions: BTreeMap<&str, usize> = new
        .sections
        .iter()
        .enumerate()
        .map(|(i, s)| (s.name.as_str(), i))
        .collect();

    for (index, old_sec) in old.sections.iter().enumerate() {
        match new.sections.get(index) {
            None => out.push(Violation::new(
                format!("{prefix}:section.removed:{}", old_sec.name),
                format!(
                    "{path}: セクション `{}`（番号 {index}）が削除された",
                    old_sec.name
                ),
            )),
            Some(new_sec) if new_sec.name != old_sec.name => {
                if let Some(&new_index) = new_positions.get(old_sec.name.as_str()) {
                    out.push(Violation::new(
                        format!("{prefix}:section.reordered:{}", old_sec.name),
                        format!(
                            "{path}: セクション `{}` の番号が {index} から {new_index} に変わった（新しいセクションは末尾にのみ足す）",
                            old_sec.name
                        ),
                    ));
                } else {
                    out.push(Violation::new(
                        format!("{prefix}:section.removed:{}", old_sec.name),
                        format!(
                            "{path}: セクション `{}`（番号 {index}）が削除または `{}` に置き換えられた",
                            old_sec.name, new_sec.name
                        ),
                    ));
                }
            }
            Some(new_sec) => {
                if new_sec.ty != old_sec.ty {
                    out.push(Violation::new(
                        format!("{prefix}:section.type_changed:{}", old_sec.name),
                        format!(
                            "{path}: セクション `{}`（番号 {index}）の型が `{}` から `{}` に変わった",
                            old_sec.name, old_sec.ty, new_sec.ty
                        ),
                    ));
                }
                if new_sec.width != old_sec.width {
                    out.push(Violation::new(
                        format!("{prefix}:section.width_changed:{}", old_sec.name),
                        format!(
                            "{path}: セクション `{}`（番号 {index}）の width が {} から {} に変わった",
                            old_sec.name, old_sec.width, new_sec.width
                        ),
                    ));
                }
            }
        }
    }

    let new_values: BTreeMap<&str, &scene::Values> =
        new.values.iter().map(|v| (v.name.as_str(), v)).collect();
    for old_group in &old.values {
        let Some(new_group) = new_values.get(old_group.name.as_str()) else {
            out.push(Violation::new(
                format!("{prefix}:values.removed:{}", old_group.name),
                format!("{path}: 値の組 `{}` が削除された", old_group.name),
            ));
            continue;
        };
        if new_group.ty != old_group.ty {
            out.push(Violation::new(
                format!("{prefix}:values.type_changed:{}", old_group.name),
                format!(
                    "{path}: 値の組 `{}` の型が `{}` から `{}` に変わった",
                    old_group.name, old_group.ty, new_group.ty
                ),
            ));
        }
        let new_items: BTreeMap<&str, u32> = new_group
            .items
            .iter()
            .map(|item| (item.name.as_str(), item.value))
            .collect();
        let old_by_value: BTreeMap<u32, &str> = old_group
            .items
            .iter()
            .map(|item| (item.value, item.name.as_str()))
            .collect();
        for old_item in &old_group.items {
            match new_items.get(old_item.name.as_str()) {
                None => out.push(Violation::new(
                    format!(
                        "{prefix}:values.item_removed:{}.{}",
                        old_group.name, old_item.name
                    ),
                    format!(
                        "{path}: 値の組 `{}` から値 `{}`（{}）が削除された",
                        old_group.name, old_item.name, old_item.value
                    ),
                )),
                Some(&new_val) if new_val != old_item.value => out.push(Violation::new(
                    format!(
                        "{prefix}:values.item_value_changed:{}.{}",
                        old_group.name, old_item.name
                    ),
                    format!(
                        "{path}: 値の組 `{}` の値 `{}` が {} から {new_val} に変わった",
                        old_group.name, old_item.name, old_item.value
                    ),
                )),
                Some(_) => {}
            }
        }
        for new_item in &new_group.items {
            if let Some(&old_name) = old_by_value.get(&new_item.value)
                && old_name != new_item.name
            {
                out.push(Violation::new(
                    format!(
                        "{prefix}:values.value_reused:{}.{}",
                        old_group.name, new_item.value
                    ),
                    format!(
                        "{path}: 値の組 `{}` の値 {} が `{old_name}` から `{}` に再利用された",
                        old_group.name, new_item.value, new_item.name
                    ),
                ));
            }
        }
    }

    // セクションまたは値の組・項目の追加があれば、minor バージョンの引き上げを求める
    if old.versions.major == new.versions.major && new.versions.minor == old.versions.minor {
        let mut additions = Vec::new();
        let old_section_names: BTreeSet<&str> =
            old.sections.iter().map(|s| s.name.as_str()).collect();
        for new_sec in &new.sections {
            if !old_section_names.contains(new_sec.name.as_str()) {
                additions.push(format!("section:{}", new_sec.name));
            }
        }
        let old_value_groups: BTreeMap<&str, BTreeSet<&str>> = old
            .values
            .iter()
            .map(|g| {
                (
                    g.name.as_str(),
                    g.items.iter().map(|item| item.name.as_str()).collect(),
                )
            })
            .collect();
        for new_group in &new.values {
            match old_value_groups.get(new_group.name.as_str()) {
                None => additions.push(format!("values:{}", new_group.name)),
                Some(old_items) => {
                    for item in &new_group.items {
                        if !old_items.contains(item.name.as_str()) {
                            additions.push(format!("values:{}.{}", new_group.name, item.name));
                        }
                    }
                }
            }
        }
        if !additions.is_empty() {
            out.push(Violation::new(
                format!("{prefix}:version.minor_not_bumped"),
                format!(
                    "{path}: 新しいセクションまたは値（{}）を追加したが、versions.minor が {} のまま上がっていない",
                    format_examples(&additions),
                    new.versions.minor
                ),
            ));
        }
    }
}

/// `schema/drawing.toml` の後方互換を検査する
pub(crate) fn check_drawing(
    old: &drawing::Contract,
    new: &drawing::Contract,
    out: &mut Vec<Violation>,
) -> Result<(), String> {
    let same_major = old.versions.major == new.versions.major;
    if new.versions.major < old.versions.major {
        out.push(Violation::new(
            "drawing:version.major_regressed",
            format!(
                "{DRAWING_PATH}: versions.major が {} から {} に下がった",
                old.versions.major, new.versions.major
            ),
        ));
    } else if new.versions.major > old.versions.major {
        out.push(Violation::new(
            "drawing:version.major_changed",
            format!(
                "{DRAWING_PATH}: versions.major が {} から {} に上がった（図面モデルのバイナリのメジャーバージョン変更）",
                old.versions.major, new.versions.major
            ),
        ));
    } else if new.versions.minor < old.versions.minor {
        out.push(Violation::new(
            "drawing:version.minor_regressed",
            format!(
                "{DRAWING_PATH}: versions.minor が {} から {} に下がった",
                old.versions.minor, new.versions.minor
            ),
        ));
    }

    let new_types: BTreeMap<&str, &drawing::Entry> =
        new.types.iter().map(|t| (t.name.as_str(), t)).collect();
    let old_names: BTreeSet<&str> = old.types.iter().map(|t| t.name.as_str()).collect();

    for old_t in &old.types {
        let Some(new_t) = new_types.get(old_t.name.as_str()) else {
            out.push(Violation::new(
                format!("drawing:type.removed:{}", old_t.name),
                format!("{DRAWING_PATH}: 型 `{}` が削除された", old_t.name),
            ));
            continue;
        };
        if new_t.params != old_t.params {
            out.push(Violation::new(
                format!("drawing:type.params_changed:{}", old_t.name),
                format!(
                    "{DRAWING_PATH}: 型 `{}` の型引数が `{:?}` から `{:?}` に変わった",
                    old_t.name, old_t.params, new_t.params
                ),
            ));
        }
        if new_t.since != old_t.since {
            out.push(Violation::new(
                format!("drawing:type.since_changed:{}", old_t.name),
                format!(
                    "{DRAWING_PATH}: 型 `{}` の since が {} から {} に変わった",
                    old_t.name, old_t.since, new_t.since
                ),
            ));
        }
        match (
            &old_t.fields,
            &old_t.tuple,
            &old_t.variants,
            &new_t.fields,
            &new_t.tuple,
            &new_t.variants,
        ) {
            (Some(old_f), None, None, Some(new_f), None, None) => {
                check_drawing_fields(
                    &old_t.name,
                    old_f,
                    new_f,
                    old.versions.minor,
                    new.versions.minor,
                    same_major,
                    out,
                )?;
            }
            (None, Some(old_tup), None, None, Some(new_tup), None) => {
                if old_tup != new_tup {
                    out.push(Violation::new(
                        format!("drawing:tuple.changed:{}", old_t.name),
                        format!(
                            "{DRAWING_PATH}: 型 `{}` のタプル要素が ({}) から ({}) に変わった",
                            old_t.name,
                            old_tup.join(", "),
                            new_tup.join(", ")
                        ),
                    ));
                }
            }
            (None, None, Some(old_v), None, None, Some(new_v)) => {
                check_drawing_variants(
                    &old_t.name,
                    old_v,
                    new_v,
                    old.versions.minor,
                    new.versions.minor,
                    same_major,
                    out,
                )?;
            }
            _ => out.push(Violation::new(
                format!("drawing:type.kind_changed:{}", old_t.name),
                format!(
                    "{DRAWING_PATH}: 型 `{}` の形（fields / tuple / variants）が変わった",
                    old_t.name
                ),
            )),
        }
    }

    if same_major {
        for new_t in &new.types {
            if !old_names.contains(new_t.name.as_str())
                && (new_t.since <= old.versions.minor || new_t.since > new.versions.minor)
            {
                out.push(Violation::new(
                    format!("drawing:type.since_invalid:{}", new_t.name),
                    format!(
                        "{DRAWING_PATH}: 追加した型 `{}` の since（{}）が、基準の minor（{}）より大きく現在の minor（{}）以下の範囲にない",
                        new_t.name, new_t.since, old.versions.minor, new.versions.minor
                    ),
                ));
            }
        }
    }

    Ok(())
}

fn check_drawing_fields(
    owner: &str,
    old_fields: &[String],
    new_fields: &[String],
    old_minor: u16,
    new_minor: u16,
    same_major: bool,
    out: &mut Vec<Violation>,
) -> Result<(), String> {
    let mut parsed_old = Vec::with_capacity(old_fields.len());
    for line in old_fields {
        parsed_old.push(
            drawing::parse_field(line)
                .map_err(|e| format!("基準の {DRAWING_PATH} `{owner}`: {e}"))?,
        );
    }
    let mut parsed_new = Vec::with_capacity(new_fields.len());
    for line in new_fields {
        parsed_new.push(
            drawing::parse_field(line)
                .map_err(|e| format!("現在の {DRAWING_PATH} `{owner}`: {e}"))?,
        );
    }

    let new_positions: BTreeMap<&str, usize> = parsed_new
        .iter()
        .enumerate()
        .map(|(i, (name, _, _))| (*name, i))
        .collect();

    for (index, &(old_name, old_ty, old_since)) in parsed_old.iter().enumerate() {
        match parsed_new.get(index) {
            None => out.push(Violation::new(
                format!("drawing:field.removed:{owner}.{old_name}"),
                format!(
                    "{DRAWING_PATH}: `{owner}` のフィールド `{old_name}`（位置 {index}）が削除された"
                ),
            )),
            Some(&(new_name, _, _)) if new_name != old_name => {
                if let Some(&new_index) = new_positions.get(old_name) {
                    out.push(Violation::new(
                        format!("drawing:field.reordered:{owner}.{old_name}"),
                        format!(
                            "{DRAWING_PATH}: `{owner}` のフィールド `{old_name}` の並びが {index} から {new_index} に変わった（追加は末尾に限る）"
                        ),
                    ));
                } else {
                    out.push(Violation::new(
                        format!("drawing:field.removed:{owner}.{old_name}"),
                        format!(
                            "{DRAWING_PATH}: `{owner}` のフィールド `{old_name}`（位置 {index}）が削除または `{new_name}` に置き換えられた"
                        ),
                    ));
                }
            }
            Some(&(_, new_ty, new_since)) => {
                if new_ty != old_ty {
                    out.push(Violation::new(
                        format!("drawing:field.type_changed:{owner}.{old_name}"),
                        format!(
                            "{DRAWING_PATH}: `{owner}.{old_name}` の型が `{old_ty}` から `{new_ty}` に変わった"
                        ),
                    ));
                }
                if new_since != old_since {
                    out.push(Violation::new(
                        format!("drawing:field.since_changed:{owner}.{old_name}"),
                        format!(
                            "{DRAWING_PATH}: `{owner}.{old_name}` のマイナーバージョンが {old_since} から {new_since} に変わった"
                        ),
                    ));
                }
            }
        }
    }

    if same_major {
        for &(new_name, _, new_since) in parsed_new.iter().skip(parsed_old.len()) {
            if new_since <= old_minor || new_since > new_minor {
                out.push(Violation::new(
                    format!("drawing:field.since_invalid:{owner}.{new_name}"),
                    format!(
                        "{DRAWING_PATH}: `{owner}` に追加したフィールド `{new_name}` の @{new_since} が、基準の minor（{old_minor}）より大きく現在の minor（{new_minor}）以下の範囲にない"
                    ),
                ));
            }
        }
    }

    Ok(())
}

fn check_drawing_variants(
    owner: &str,
    old_variants: &[drawing::VariantEntry],
    new_variants: &[drawing::VariantEntry],
    old_minor: u16,
    new_minor: u16,
    same_major: bool,
    out: &mut Vec<Violation>,
) -> Result<(), String> {
    let new_positions: BTreeMap<&str, usize> = new_variants
        .iter()
        .enumerate()
        .map(|(i, v)| (v.name.as_str(), i))
        .collect();

    for (index, old_v) in old_variants.iter().enumerate() {
        let label = format!("{owner}::{}", old_v.name);
        match new_variants.get(index) {
            None => out.push(Violation::new(
                format!("drawing:variant.removed:{label}"),
                format!("{DRAWING_PATH}: 列挙 `{label}`（番号 {index}）が削除された"),
            )),
            Some(new_v) if new_v.name != old_v.name => {
                if let Some(&new_index) = new_positions.get(old_v.name.as_str()) {
                    out.push(Violation::new(
                        format!("drawing:variant.reordered:{label}"),
                        format!(
                            "{DRAWING_PATH}: 列挙 `{label}` の番号が {index} から {new_index} に変わった（追加は末尾に限る）"
                        ),
                    ));
                } else {
                    out.push(Violation::new(
                        format!("drawing:variant.removed:{label}"),
                        format!(
                            "{DRAWING_PATH}: 列挙 `{label}`（番号 {index}）が削除または `{}` に置き換えられた",
                            new_v.name
                        ),
                    ));
                }
            }
            Some(new_v) => {
                if new_v.since != old_v.since {
                    out.push(Violation::new(
                        format!("drawing:variant.since_changed:{label}"),
                        format!(
                            "{DRAWING_PATH}: 列挙 `{label}` の since が {} から {} に変わった",
                            old_v.since, new_v.since
                        ),
                    ));
                }
                match (&old_v.fields, &old_v.tuple, &new_v.fields, &new_v.tuple) {
                    (None, None, None, None) => {}
                    (None, Some(old_tup), None, Some(new_tup)) => {
                        if old_tup != new_tup {
                            out.push(Violation::new(
                                format!("drawing:tuple.changed:{label}"),
                                format!(
                                    "{DRAWING_PATH}: 列挙 `{label}` のタプル要素が ({}) から ({}) に変わった",
                                    old_tup.join(", "),
                                    new_tup.join(", ")
                                ),
                            ));
                        }
                    }
                    (Some(old_f), None, Some(new_f), None) => {
                        check_drawing_fields(
                            &label, old_f, new_f, old_minor, new_minor, same_major, out,
                        )?;
                    }
                    _ => out.push(Violation::new(
                        format!("drawing:variant.kind_changed:{label}"),
                        format!(
                            "{DRAWING_PATH}: 列挙 `{label}` の形（unit / tuple / fields）が変わった"
                        ),
                    )),
                }
            }
        }
    }

    if same_major {
        for new_v in new_variants.iter().skip(old_variants.len()) {
            let label = format!("{owner}::{}", new_v.name);
            if new_v.since <= old_minor || new_v.since > new_minor {
                out.push(Violation::new(
                    format!("drawing:variant.since_invalid:{label}"),
                    format!(
                        "{DRAWING_PATH}: 追加した列挙 `{label}` の since（{}）が、基準の minor（{old_minor}）より大きく現在の minor（{new_minor}）以下の範囲にない",
                        new_v.since
                    ),
                ));
            }
        }
    }

    Ok(())
}

/// `catalog/codes.toml` の後方互換を検査する
pub fn check_catalog(old: &Registry, new: &Registry, out: &mut Vec<Violation>) {
    for event in old.events.keys() {
        if !new.events.contains_key(event) {
            out.push(Violation::new(
                format!("catalog:event.removed:{event}"),
                format!("{CODES_PATH}: 出来事の語 `{event}` が削除された"),
            ));
        }
    }

    for (code, old_entry) in &old.codes {
        let Some(new_entry) = new.codes.get(code) else {
            out.push(Violation::new(
                format!("catalog:code.removed:{code}"),
                format!(
                    "{CODES_PATH}: 診断 code `{code}` が削除された（使わなくなった code は status = \"retired\" にして残す）"
                ),
            ));
            continue;
        };
        if old_entry.status == "retired" && new_entry.status != "retired" {
            out.push(Violation::new(
                format!("catalog:code.reused:{code}"),
                format!(
                    "{CODES_PATH}: 廃止（retired）した診断 code `{code}` の status が `{}` に変わった（code の再利用はできない）",
                    new_entry.status
                ),
            ));
        }
        if old_entry.severity != new_entry.severity {
            out.push(Violation::new(
                format!("catalog:code.severity_changed:{code}"),
                format!(
                    "{CODES_PATH}: 診断 code `{code}` の severity が `{}` から `{}` に変わった",
                    old_entry.severity, new_entry.severity
                ),
            ));
        }
        if old_entry.fidelity != new_entry.fidelity {
            out.push(Violation::new(
                format!("catalog:code.fidelity_changed:{code}"),
                format!(
                    "{CODES_PATH}: 診断 code `{code}` の fidelity が `{:?}` から `{:?}` に変わった",
                    old_entry.fidelity, new_entry.fidelity
                ),
            ));
        }
        if old_entry.since != new_entry.since {
            out.push(Violation::new(
                format!("catalog:code.since_changed:{code}"),
                format!(
                    "{CODES_PATH}: 診断 code `{code}` の since が `{}` から `{}` に変わった",
                    old_entry.since, new_entry.since
                ),
            ));
        }
        for (param, old_ty) in &old_entry.params {
            match new_entry.params.get(param) {
                None => out.push(Violation::new(
                    format!("catalog:code.param_removed:{code}.{param}"),
                    format!(
                        "{CODES_PATH}: 診断 code `{code}` から値 `{param}`（型 `{old_ty}`）が削除された"
                    ),
                )),
                Some(new_ty) if new_ty != old_ty => out.push(Violation::new(
                    format!("catalog:code.param_type_changed:{code}.{param}"),
                    format!(
                        "{CODES_PATH}: 診断 code `{code}` の値 `{param}` の型が `{old_ty}` から `{new_ty}` に変わった"
                    ),
                )),
                Some(_) => {}
            }
        }
        for key in &old_entry.group_by {
            if !new_entry.group_by.iter().any(|k| k == key) {
                out.push(Violation::new(
                    format!("catalog:code.group_by_removed:{code}.{key}"),
                    format!(
                        "{CODES_PATH}: 診断 code `{code}` の group-by から `{key}` が削除された"
                    ),
                ));
            }
        }
        if old_entry.status == "retired"
            && (old_entry.params != new_entry.params || old_entry.group_by != new_entry.group_by)
        {
            out.push(Violation::new(
                format!("catalog:code.retired_modified:{code}"),
                format!(
                    "{CODES_PATH}: 廃止（retired）した診断 code `{code}` の params または group-by が変更された"
                ),
            ));
        }
    }
}

// ── WIT（wit/zumen.wit）の構文解析と後方互換検査 ──

#[derive(Clone, Debug, PartialEq, Eq)]
enum WitToken {
    Ident(String),
    Version(String),
    Colon,
    Semicolon,
    Comma,
    At,
    Arrow,
    Equals,
    Slash,
    Underscore,
    LBrace,
    RBrace,
    LParen,
    RParen,
    LAngle,
    RAngle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WitFuncKind {
    Interface,
    Constructor,
    Static,
    Method,
}

impl WitFuncKind {
    fn label(self) -> &'static str {
        match self {
            Self::Interface => "func",
            Self::Constructor => "constructor",
            Self::Static => "static func",
            Self::Method => "method func",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct WitFunc {
    name: String,
    kind: WitFuncKind,
    params: Vec<(String, String)>,
    returns: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct WitResource {
    name: String,
    funcs: Vec<WitFunc>,
}

type WitVariantCase = (String, Option<String>);
type WitVariant = (String, Vec<WitVariantCase>);

#[derive(Clone, Debug, PartialEq, Eq)]
struct WitInterface {
    name: String,
    enums: Vec<(String, Vec<String>)>,
    flags: Vec<(String, Vec<String>)>,
    records: Vec<(String, Vec<(String, String)>)>,
    variants: Vec<WitVariant>,
    types: Vec<(String, String)>,
    funcs: Vec<WitFunc>,
    resources: Vec<WitResource>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct WitWorld {
    name: String,
    imports: Vec<String>,
    exports: Vec<String>,
}

/// 比較のために構文解析した WIT 文書
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WitDoc {
    package_namespace: String,
    package_name: String,
    package_version: Option<SemVer>,
    interfaces: Vec<WitInterface>,
    worlds: Vec<WitWorld>,
}

fn tokenize_wit(source: &str) -> Result<Vec<WitToken>, String> {
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            i += 2;
            let mut depth = 1usize;
            while i < bytes.len() && depth > 0 {
                if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
                    depth += 1;
                    i += 2;
                } else if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            if depth > 0 {
                return Err("WIT のブロックコメントが閉じていない".to_string());
            }
            continue;
        }
        match b {
            b':' => {
                tokens.push(WitToken::Colon);
                i += 1;
            }
            b';' => {
                tokens.push(WitToken::Semicolon);
                i += 1;
            }
            b',' => {
                tokens.push(WitToken::Comma);
                i += 1;
            }
            b'=' => {
                tokens.push(WitToken::Equals);
                i += 1;
            }
            b'/' => {
                tokens.push(WitToken::Slash);
                i += 1;
            }
            b'_' => {
                tokens.push(WitToken::Underscore);
                i += 1;
            }
            b'@' => {
                tokens.push(WitToken::At);
                i += 1;
                let start = i;
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric()
                        || bytes[i] == b'.'
                        || bytes[i] == b'-'
                        || bytes[i] == b'+')
                {
                    i += 1;
                }
                if i == start {
                    return Err("WIT の @ の後ろにバージョンがない".to_string());
                }
                let version = source
                    .get(start..i)
                    .ok_or("WIT のバージョンの位置が UTF-8 境界でない")?;
                tokens.push(WitToken::Version(version.to_string()));
            }
            b'-' if bytes.get(i + 1) == Some(&b'>') => {
                tokens.push(WitToken::Arrow);
                i += 2;
            }
            b'{' => {
                tokens.push(WitToken::LBrace);
                i += 1;
            }
            b'}' => {
                tokens.push(WitToken::RBrace);
                i += 1;
            }
            b'(' => {
                tokens.push(WitToken::LParen);
                i += 1;
            }
            b')' => {
                tokens.push(WitToken::RParen);
                i += 1;
            }
            b'<' => {
                tokens.push(WitToken::LAngle);
                i += 1;
            }
            b'>' => {
                tokens.push(WitToken::RAngle);
                i += 1;
            }
            b'%' | b'a'..=b'z' => {
                let start = i;
                if b == b'%' {
                    i += 1;
                    if !bytes.get(i).is_some_and(u8::is_ascii_lowercase) {
                        return Err("WIT の % エスケープの後ろに識別子がない".to_string());
                    }
                }
                while i < bytes.len()
                    && (bytes[i].is_ascii_lowercase()
                        || bytes[i].is_ascii_digit()
                        || bytes[i] == b'-')
                {
                    i += 1;
                }
                let ident = source
                    .get(start..i)
                    .ok_or("WIT の識別子の位置が UTF-8 境界でない")?;
                if ident.ends_with('-') || ident.contains("--") {
                    return Err(format!("WIT の識別子 `{ident}` のハイフン配置が不正"));
                }
                tokens.push(WitToken::Ident(ident.to_string()));
            }
            _ => {
                return Err(format!(
                    "WIT の字句解析: 位置 {i} に予期しないバイト 0x{b:02x}"
                ));
            }
        }
    }
    Ok(tokens)
}

struct WitParser {
    tokens: Vec<WitToken>,
    pos: usize,
}

impl WitParser {
    fn peek(&self) -> Option<&WitToken> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Result<WitToken, String> {
        let token = self
            .tokens
            .get(self.pos)
            .cloned()
            .ok_or_else(|| "WIT が途中で終わった".to_string())?;
        self.pos += 1;
        Ok(token)
    }

    fn expect(&mut self, expected: &WitToken) -> Result<(), String> {
        let actual = self.next()?;
        if &actual == expected {
            Ok(())
        } else {
            Err(format!(
                "WIT の構文: {expected:?} を期待したが {actual:?} だった"
            ))
        }
    }

    fn expect_keyword(&mut self, keyword: &str) -> Result<(), String> {
        match self.next()? {
            WitToken::Ident(ident) if ident == keyword => Ok(()),
            other => Err(format!(
                "WIT の構文: `{keyword}` を期待したが {other:?} だった"
            )),
        }
    }

    fn expect_ident(&mut self) -> Result<String, String> {
        match self.next()? {
            WitToken::Ident(ident) => Ok(ident),
            other => Err(format!("WIT の構文: 識別子を期待したが {other:?} だった")),
        }
    }

    fn parse_document(&mut self) -> Result<WitDoc, String> {
        self.expect_keyword("package")?;
        let package_namespace = self.expect_ident()?;
        self.expect(&WitToken::Colon)?;
        let package_name = self.expect_ident()?;
        let package_version = if self.peek() == Some(&WitToken::At) {
            self.next()?;
            match self.next()? {
                WitToken::Version(v) => Some(SemVer::parse(&v)?),
                other => {
                    return Err(format!(
                        "WIT の構文: パッケージのバージョンを期待したが {other:?} だった"
                    ));
                }
            }
        } else {
            None
        };
        self.expect(&WitToken::Semicolon)?;

        let mut interfaces = Vec::new();
        let mut worlds = Vec::new();
        while let Some(token) = self.peek() {
            match token {
                WitToken::Ident(kw) if kw == "interface" => {
                    interfaces.push(self.parse_interface()?);
                }
                WitToken::Ident(kw) if kw == "world" => {
                    worlds.push(self.parse_world()?);
                }
                other => {
                    return Err(format!(
                        "WIT の構文: interface か world を期待したが {other:?} だった"
                    ));
                }
            }
        }
        Ok(WitDoc {
            package_namespace,
            package_name,
            package_version,
            interfaces,
            worlds,
        })
    }

    fn parse_interface(&mut self) -> Result<WitInterface, String> {
        self.expect_keyword("interface")?;
        let name = self.expect_ident()?;
        self.expect(&WitToken::LBrace)?;
        let mut enums = Vec::new();
        let mut flags = Vec::new();
        let mut records = Vec::new();
        let mut variants = Vec::new();
        let mut types = Vec::new();
        let mut funcs = Vec::new();
        let mut resources = Vec::new();

        while self.peek() != Some(&WitToken::RBrace) {
            match self.peek() {
                Some(WitToken::Ident(kw)) if kw == "enum" => {
                    enums.push(self.parse_ident_list("enum")?);
                }
                Some(WitToken::Ident(kw)) if kw == "flags" => {
                    flags.push(self.parse_ident_list("flags")?);
                }
                Some(WitToken::Ident(kw)) if kw == "record" => {
                    records.push(self.parse_record()?);
                }
                Some(WitToken::Ident(kw)) if kw == "variant" => {
                    variants.push(self.parse_variant()?);
                }
                Some(WitToken::Ident(kw)) if kw == "type" => {
                    self.next()?;
                    let alias = self.expect_ident()?;
                    self.expect(&WitToken::Equals)?;
                    let ty = self.parse_type()?;
                    self.expect(&WitToken::Semicolon)?;
                    types.push((alias, ty));
                }
                Some(WitToken::Ident(kw)) if kw == "resource" => {
                    resources.push(self.parse_resource()?);
                }
                Some(WitToken::Ident(kw)) if kw == "use" => {
                    self.skip_until_semicolon()?;
                }
                Some(WitToken::Ident(_)) => {
                    funcs.push(self.parse_func(false)?);
                }
                other => {
                    return Err(format!(
                        "WIT の interface `{name}` に予期しないトークン {other:?}"
                    ));
                }
            }
        }
        self.expect(&WitToken::RBrace)?;
        Ok(WitInterface {
            name,
            enums,
            flags,
            records,
            variants,
            types,
            funcs,
            resources,
        })
    }

    fn parse_ident_list(&mut self, kw: &str) -> Result<(String, Vec<String>), String> {
        self.expect_keyword(kw)?;
        let name = self.expect_ident()?;
        self.expect(&WitToken::LBrace)?;
        let mut items = Vec::new();
        while self.peek() != Some(&WitToken::RBrace) {
            items.push(self.expect_ident()?);
            if self.peek() == Some(&WitToken::Comma) {
                self.next()?;
            } else {
                break;
            }
        }
        self.expect(&WitToken::RBrace)?;
        if items.is_empty() {
            return Err(format!("WIT の {kw} `{name}` に項目がない"));
        }
        Ok((name, items))
    }

    fn parse_record(&mut self) -> Result<(String, Vec<(String, String)>), String> {
        self.expect_keyword("record")?;
        let name = self.expect_ident()?;
        self.expect(&WitToken::LBrace)?;
        let mut fields = Vec::new();
        while self.peek() != Some(&WitToken::RBrace) {
            let field = self.expect_ident()?;
            self.expect(&WitToken::Colon)?;
            let ty = self.parse_type()?;
            fields.push((field, ty));
            if self.peek() == Some(&WitToken::Comma) {
                self.next()?;
            } else {
                break;
            }
        }
        self.expect(&WitToken::RBrace)?;
        if fields.is_empty() {
            return Err(format!("WIT の record `{name}` にフィールドがない"));
        }
        Ok((name, fields))
    }

    fn parse_variant(&mut self) -> Result<WitVariant, String> {
        self.expect_keyword("variant")?;
        let name = self.expect_ident()?;
        self.expect(&WitToken::LBrace)?;
        let mut cases = Vec::new();
        while self.peek() != Some(&WitToken::RBrace) {
            let case_name = self.expect_ident()?;
            let payload = if self.peek() == Some(&WitToken::LParen) {
                self.next()?;
                let ty = self.parse_type()?;
                self.expect(&WitToken::RParen)?;
                Some(ty)
            } else {
                None
            };
            cases.push((case_name, payload));
            if self.peek() == Some(&WitToken::Comma) {
                self.next()?;
            } else {
                break;
            }
        }
        self.expect(&WitToken::RBrace)?;
        if cases.is_empty() {
            return Err(format!("WIT の variant `{name}` に項目がない"));
        }
        Ok((name, cases))
    }

    fn parse_resource(&mut self) -> Result<WitResource, String> {
        self.expect_keyword("resource")?;
        let name = self.expect_ident()?;
        if self.peek() == Some(&WitToken::Semicolon) {
            self.next()?;
            return Ok(WitResource {
                name,
                funcs: Vec::new(),
            });
        }
        self.expect(&WitToken::LBrace)?;
        let mut funcs = Vec::new();
        while self.peek() != Some(&WitToken::RBrace) {
            funcs.push(self.parse_func(true)?);
        }
        self.expect(&WitToken::RBrace)?;
        Ok(WitResource { name, funcs })
    }

    fn parse_func(&mut self, in_resource: bool) -> Result<WitFunc, String> {
        let name = self.expect_ident()?;
        if in_resource && name == "constructor" && self.peek() == Some(&WitToken::LParen) {
            let params = self.parse_param_list()?;
            self.expect(&WitToken::Semicolon)?;
            return Ok(WitFunc {
                name,
                kind: WitFuncKind::Constructor,
                params,
                returns: None,
            });
        }
        self.expect(&WitToken::Colon)?;
        let kind = match self.peek() {
            Some(WitToken::Ident(kw)) if kw == "static" => {
                if !in_resource {
                    return Err(format!(
                        "WIT の関数 `{name}`: resource の外で static は使えない"
                    ));
                }
                self.next()?;
                WitFuncKind::Static
            }
            _ if in_resource => WitFuncKind::Method,
            _ => WitFuncKind::Interface,
        };
        self.expect_keyword("func")?;
        let params = self.parse_param_list()?;
        let returns = if self.peek() == Some(&WitToken::Arrow) {
            self.next()?;
            Some(self.parse_type()?)
        } else {
            None
        };
        self.expect(&WitToken::Semicolon)?;
        Ok(WitFunc {
            name,
            kind,
            params,
            returns,
        })
    }

    fn parse_param_list(&mut self) -> Result<Vec<(String, String)>, String> {
        self.expect(&WitToken::LParen)?;
        let mut params = Vec::new();
        while self.peek() != Some(&WitToken::RParen) {
            let param_name = self.expect_ident()?;
            self.expect(&WitToken::Colon)?;
            let param_ty = self.parse_type()?;
            params.push((param_name, param_ty));
            if self.peek() == Some(&WitToken::Comma) {
                self.next()?;
            } else {
                break;
            }
        }
        self.expect(&WitToken::RParen)?;
        Ok(params)
    }

    fn parse_type(&mut self) -> Result<String, String> {
        let head = self.expect_ident()?;
        match head.as_str() {
            "list" | "option" | "own" | "borrow" => {
                self.expect(&WitToken::LAngle)?;
                let inner = self.parse_type()?;
                self.expect(&WitToken::RAngle)?;
                Ok(format!("{head}<{inner}>"))
            }
            "future" | "stream" => {
                if self.peek() == Some(&WitToken::LAngle) {
                    self.next()?;
                    let inner = self.parse_type()?;
                    self.expect(&WitToken::RAngle)?;
                    Ok(format!("{head}<{inner}>"))
                } else {
                    Ok(head)
                }
            }
            "result" => {
                if self.peek() == Some(&WitToken::LAngle) {
                    self.next()?;
                    let ok = if self.peek() == Some(&WitToken::Underscore) {
                        self.next()?;
                        "_".to_string()
                    } else {
                        self.parse_type()?
                    };
                    let ty = if self.peek() == Some(&WitToken::Comma) {
                        self.next()?;
                        let err = self.parse_type()?;
                        format!("result<{ok}, {err}>")
                    } else {
                        format!("result<{ok}>")
                    };
                    self.expect(&WitToken::RAngle)?;
                    Ok(ty)
                } else {
                    Ok("result".to_string())
                }
            }
            "tuple" => {
                self.expect(&WitToken::LAngle)?;
                let mut items = Vec::new();
                while self.peek() != Some(&WitToken::RAngle) {
                    items.push(self.parse_type()?);
                    if self.peek() == Some(&WitToken::Comma) {
                        self.next()?;
                    } else {
                        break;
                    }
                }
                self.expect(&WitToken::RAngle)?;
                Ok(format!("tuple<{}>", items.join(", ")))
            }
            _ => Ok(head),
        }
    }

    fn parse_world_item_path(&mut self) -> Result<String, String> {
        let mut out = self.expect_ident()?;
        if self.peek() == Some(&WitToken::Colon) {
            self.next()?;
            let pkg = self.expect_ident()?;
            self.expect(&WitToken::Slash)?;
            let iface = self.expect_ident()?;
            out.push(':');
            out.push_str(&pkg);
            out.push('/');
            out.push_str(&iface);
            if self.peek() == Some(&WitToken::At) {
                self.next()?;
                match self.next()? {
                    WitToken::Version(v) => {
                        out.push('@');
                        out.push_str(&v);
                    }
                    other => {
                        return Err(format!(
                            "WIT の構文: バージョンを期待したが {other:?} だった"
                        ));
                    }
                }
            }
        }
        self.expect(&WitToken::Semicolon)?;
        Ok(out)
    }

    fn skip_until_semicolon(&mut self) -> Result<(), String> {
        while self.peek() != Some(&WitToken::Semicolon) {
            self.next()?;
        }
        self.expect(&WitToken::Semicolon)
    }

    fn parse_world(&mut self) -> Result<WitWorld, String> {
        self.expect_keyword("world")?;
        let name = self.expect_ident()?;
        self.expect(&WitToken::LBrace)?;
        let mut imports = Vec::new();
        let mut exports = Vec::new();
        while self.peek() != Some(&WitToken::RBrace) {
            match self.next()? {
                WitToken::Ident(kw) if kw == "import" => {
                    imports.push(self.parse_world_item_path()?);
                }
                WitToken::Ident(kw) if kw == "export" => {
                    exports.push(self.parse_world_item_path()?);
                }
                WitToken::Ident(kw) if kw == "include" || kw == "use" => {
                    self.skip_until_semicolon()?;
                }
                other => {
                    return Err(format!(
                        "WIT の world `{name}` に予期しないトークン {other:?}"
                    ));
                }
            }
        }
        self.expect(&WitToken::RBrace)?;
        Ok(WitWorld {
            name,
            imports,
            exports,
        })
    }
}

/// WIT ソースを構文解析する
pub fn parse_wit(source: &str) -> Result<WitDoc, String> {
    let tokens = tokenize_wit(source)?;
    let mut parser = WitParser { tokens, pos: 0 };
    parser.parse_document()
}

/// `wit/zumen.wit` の後方互換を検査する
pub fn check_wit(old: &WitDoc, new: &WitDoc, out: &mut Vec<Violation>) {
    if old.package_namespace != new.package_namespace || old.package_name != new.package_name {
        out.push(Violation::new(
            "wit:package.changed",
            format!(
                "{WIT_PATH}: パッケージ名が `{}:{}` から `{}:{}` に変わった",
                old.package_namespace, old.package_name, new.package_namespace, new.package_name
            ),
        ));
    }

    if let (Some(old_ver), Some(new_ver)) = (&old.package_version, &new.package_version) {
        if new_ver.major < old_ver.major {
            out.push(Violation::new(
                "wit:version.major_regressed",
                format!(
                    "{WIT_PATH}: パッケージのメジャーバージョンが {old_ver} から {new_ver} に下がった"
                ),
            ));
        } else if new_ver.major > old_ver.major {
            out.push(Violation::new(
                "wit:version.major_changed",
                format!(
                    "{WIT_PATH}: パッケージのメジャーバージョンが {old_ver} から {new_ver} に上がった（WIT の破壊的変更）"
                ),
            ));
        } else if new_ver.minor < old_ver.minor {
            out.push(Violation::new(
                "wit:version.minor_regressed",
                format!(
                    "{WIT_PATH}: パッケージのマイナーバージョンが {old_ver} から {new_ver} に下がった"
                ),
            ));
        }
    } else if old.package_version.is_some() && new.package_version.is_none() {
        out.push(Violation::new(
            "wit:version.removed",
            format!("{WIT_PATH}: パッケージのバージョン宣言が削除された"),
        ));
    }

    let new_interfaces: BTreeMap<&str, &WitInterface> = new
        .interfaces
        .iter()
        .map(|iface| (iface.name.as_str(), iface))
        .collect();
    for old_iface in &old.interfaces {
        let Some(new_iface) = new_interfaces.get(old_iface.name.as_str()) else {
            out.push(Violation::new(
                format!("wit:interface.removed:{}", old_iface.name),
                format!("{WIT_PATH}: interface `{}` が削除された", old_iface.name),
            ));
            continue;
        };
        check_wit_interface(old_iface, new_iface, out);
    }

    let new_worlds: BTreeMap<&str, &WitWorld> = new
        .worlds
        .iter()
        .map(|world| (world.name.as_str(), world))
        .collect();
    for old_world in &old.worlds {
        let Some(new_world) = new_worlds.get(old_world.name.as_str()) else {
            out.push(Violation::new(
                format!("wit:world.removed:{}", old_world.name),
                format!("{WIT_PATH}: world `{}` が削除された", old_world.name),
            ));
            continue;
        };
        for item in &old_world.exports {
            if !new_world.exports.iter().any(|e| e == item) {
                out.push(Violation::new(
                    format!("wit:world.export_removed:{}.{item}", old_world.name),
                    format!(
                        "{WIT_PATH}: world `{}` から export `{item}` が削除された",
                        old_world.name
                    ),
                ));
            }
        }
        for item in &old_world.imports {
            if !new_world.imports.iter().any(|i| i == item) {
                out.push(Violation::new(
                    format!("wit:world.import_removed:{}.{item}", old_world.name),
                    format!(
                        "{WIT_PATH}: world `{}` から import `{item}` が削除された",
                        old_world.name
                    ),
                ));
            }
        }
        for item in &new_world.imports {
            if !old_world.imports.iter().any(|i| i == item) {
                out.push(Violation::new(
                    format!("wit:world.import_added:{}.{item}", old_world.name),
                    format!(
                        "{WIT_PATH}: world `{}` に新しい import `{item}` が追加された（既存ホストで動かない）",
                        old_world.name
                    ),
                ));
            }
        }
    }
}

fn check_wit_interface(old: &WitInterface, new: &WitInterface, out: &mut Vec<Violation>) {
    let iface = &old.name;

    // enum: Canonical ABI で識別値が位置決まりのため、削除と並び替えを禁止する
    let new_enums: BTreeMap<&str, &[String]> = new
        .enums
        .iter()
        .map(|(n, cases)| (n.as_str(), cases.as_slice()))
        .collect();
    for (name, old_cases) in &old.enums {
        let Some(&new_cases) = new_enums.get(name.as_str()) else {
            out.push(Violation::new(
                format!("wit:enum.removed:{iface}.{name}"),
                format!("{WIT_PATH}: interface `{iface}` から enum `{name}` が削除された"),
            ));
            continue;
        };
        check_wit_ordered_names("enum", "case", iface, name, old_cases, new_cases, out);
    }

    // flags: ビット位置が並び順で決まるため、削除と並び替えを禁止する
    let new_flags: BTreeMap<&str, &[String]> = new
        .flags
        .iter()
        .map(|(n, items)| (n.as_str(), items.as_slice()))
        .collect();
    for (name, old_items) in &old.flags {
        let Some(&new_items) = new_flags.get(name.as_str()) else {
            out.push(Violation::new(
                format!("wit:flags.removed:{iface}.{name}"),
                format!("{WIT_PATH}: interface `{iface}` から flags `{name}` が削除された"),
            ));
            continue;
        };
        check_wit_ordered_names("flags", "flag", iface, name, old_items, new_items, out);
    }

    // record: Canonical ABI で固定レイアウトのため、フィールドの追加・削除・並び替え・型変更を禁止する
    let new_records: BTreeMap<&str, &[(String, String)]> = new
        .records
        .iter()
        .map(|(n, fields)| (n.as_str(), fields.as_slice()))
        .collect();
    for (name, old_fields) in &old.records {
        let Some(&new_fields) = new_records.get(name.as_str()) else {
            out.push(Violation::new(
                format!("wit:record.removed:{iface}.{name}"),
                format!("{WIT_PATH}: interface `{iface}` から record `{name}` が削除された"),
            ));
            continue;
        };
        let new_positions: BTreeMap<&str, usize> = new_fields
            .iter()
            .enumerate()
            .map(|(i, (f, _))| (f.as_str(), i))
            .collect();
        let old_names: BTreeSet<&str> = old_fields.iter().map(|(f, _)| f.as_str()).collect();
        for (idx, (old_field, old_ty)) in old_fields.iter().enumerate() {
            match new_fields.get(idx) {
                None => out.push(Violation::new(
                    format!("wit:record.field_removed:{iface}.{name}.{old_field}"),
                    format!(
                        "{WIT_PATH}: record `{iface}.{name}` からフィールド `{old_field}` が削除された"
                    ),
                )),
                Some((new_field, _)) if new_field != old_field => {
                    if let Some(&new_idx) = new_positions.get(old_field.as_str()) {
                        out.push(Violation::new(
                            format!("wit:record.field_reordered:{iface}.{name}.{old_field}"),
                            format!(
                                "{WIT_PATH}: record `{iface}.{name}` のフィールド `{old_field}` の位置が {idx} から {new_idx} に変わった"
                            ),
                        ));
                    } else {
                        out.push(Violation::new(
                            format!("wit:record.field_removed:{iface}.{name}.{old_field}"),
                            format!(
                                "{WIT_PATH}: record `{iface}.{name}` のフィールド `{old_field}` が削除または `{new_field}` に置き換えられた"
                            ),
                        ));
                    }
                }
                Some((_, new_ty)) if new_ty != old_ty => out.push(Violation::new(
                    format!("wit:record.field_type_changed:{iface}.{name}.{old_field}"),
                    format!(
                        "{WIT_PATH}: record `{iface}.{name}.{old_field}` の型が `{old_ty}` から `{new_ty}` に変わった"
                    ),
                )),
                Some(_) => {}
            }
        }
        for (new_field, _) in new_fields {
            if !old_names.contains(new_field.as_str()) {
                out.push(Violation::new(
                    format!("wit:record.field_added:{iface}.{name}.{new_field}"),
                    format!(
                        "{WIT_PATH}: 既存の record `{iface}.{name}` にフィールド `{new_field}` が追加された（Canonical ABI のレイアウトが変わる）"
                    ),
                ));
            }
        }
    }

    // variant: 識別値が位置決まりのため、削除・並び替え・ペイロード型変更を禁止する
    let new_variants: BTreeMap<&str, &[(String, Option<String>)]> = new
        .variants
        .iter()
        .map(|(n, cases)| (n.as_str(), cases.as_slice()))
        .collect();
    for (name, old_cases) in &old.variants {
        let Some(&new_cases) = new_variants.get(name.as_str()) else {
            out.push(Violation::new(
                format!("wit:variant.removed:{iface}.{name}"),
                format!("{WIT_PATH}: interface `{iface}` から variant `{name}` が削除された"),
            ));
            continue;
        };
        let new_positions: BTreeMap<&str, usize> = new_cases
            .iter()
            .enumerate()
            .map(|(i, (c, _))| (c.as_str(), i))
            .collect();
        for (idx, (old_case, old_payload)) in old_cases.iter().enumerate() {
            match new_cases.get(idx) {
                None => out.push(Violation::new(
                    format!("wit:variant.case_removed:{iface}.{name}.{old_case}"),
                    format!(
                        "{WIT_PATH}: variant `{iface}.{name}` から項目 `{old_case}` が削除された"
                    ),
                )),
                Some((new_case, _)) if new_case != old_case => {
                    if let Some(&new_idx) = new_positions.get(old_case.as_str()) {
                        out.push(Violation::new(
                            format!("wit:variant.case_reordered:{iface}.{name}.{old_case}"),
                            format!(
                                "{WIT_PATH}: variant `{iface}.{name}` の項目 `{old_case}` の位置が {idx} から {new_idx} に変わった"
                            ),
                        ));
                    } else {
                        out.push(Violation::new(
                            format!("wit:variant.case_removed:{iface}.{name}.{old_case}"),
                            format!(
                                "{WIT_PATH}: variant `{iface}.{name}` の項目 `{old_case}` が削除または `{new_case}` に置き換えられた"
                            ),
                        ));
                    }
                }
                Some((_, new_payload)) if new_payload != old_payload => out.push(Violation::new(
                    format!("wit:variant.case_type_changed:{iface}.{name}.{old_case}"),
                    format!(
                        "{WIT_PATH}: variant `{iface}.{name}.{old_case}` の型が `{old_payload:?}` から `{new_payload:?}` に変わった"
                    ),
                )),
                Some(_) => {}
            }
        }
    }

    // type alias
    let new_types: BTreeMap<&str, &str> = new
        .types
        .iter()
        .map(|(n, ty)| (n.as_str(), ty.as_str()))
        .collect();
    for (name, old_ty) in &old.types {
        match new_types.get(name.as_str()) {
            None => out.push(Violation::new(
                format!("wit:type.removed:{iface}.{name}"),
                format!("{WIT_PATH}: interface `{iface}` から type `{name}` が削除された"),
            )),
            Some(&new_ty) if new_ty != old_ty => out.push(Violation::new(
                format!("wit:type.changed:{iface}.{name}"),
                format!(
                    "{WIT_PATH}: type `{iface}.{name}` の定義が `{old_ty}` から `{new_ty}` に変わった"
                ),
            )),
            Some(_) => {}
        }
    }

    check_wit_funcs(iface, &old.funcs, &new.funcs, out);

    let new_resources: BTreeMap<&str, &WitResource> =
        new.resources.iter().map(|r| (r.name.as_str(), r)).collect();
    for old_res in &old.resources {
        let Some(new_res) = new_resources.get(old_res.name.as_str()) else {
            out.push(Violation::new(
                format!("wit:resource.removed:{iface}.{}", old_res.name),
                format!(
                    "{WIT_PATH}: interface `{iface}` から resource `{}` が削除された",
                    old_res.name
                ),
            ));
            continue;
        };
        let scope = format!("{iface}.{}", old_res.name);
        check_wit_funcs(&scope, &old_res.funcs, &new_res.funcs, out);
    }
}

fn check_wit_ordered_names(
    kind: &str,
    item_kind: &str,
    iface: &str,
    name: &str,
    old_items: &[String],
    new_items: &[String],
    out: &mut Vec<Violation>,
) {
    let new_positions: BTreeMap<&str, usize> = new_items
        .iter()
        .enumerate()
        .map(|(i, item)| (item.as_str(), i))
        .collect();
    for (idx, old_item) in old_items.iter().enumerate() {
        match new_items.get(idx) {
            None => out.push(Violation::new(
                format!("wit:{kind}.{item_kind}_removed:{iface}.{name}.{old_item}"),
                format!("{WIT_PATH}: {kind} `{iface}.{name}` から `{old_item}` が削除された"),
            )),
            Some(new_item) if new_item != old_item => {
                if let Some(&new_idx) = new_positions.get(old_item.as_str()) {
                    out.push(Violation::new(
                        format!("wit:{kind}.{item_kind}_reordered:{iface}.{name}.{old_item}"),
                        format!(
                            "{WIT_PATH}: {kind} `{iface}.{name}` の `{old_item}` の並びが {idx} から {new_idx} に変わった（追加は末尾に限る）"
                        ),
                    ));
                } else {
                    out.push(Violation::new(
                        format!("wit:{kind}.{item_kind}_removed:{iface}.{name}.{old_item}"),
                        format!(
                            "{WIT_PATH}: {kind} `{iface}.{name}` の `{old_item}` が削除または `{new_item}` に置き換えられた"
                        ),
                    ));
                }
            }
            Some(_) => {}
        }
    }
}

fn check_wit_funcs(
    scope: &str,
    old_funcs: &[WitFunc],
    new_funcs: &[WitFunc],
    out: &mut Vec<Violation>,
) {
    let new_map: BTreeMap<&str, &WitFunc> =
        new_funcs.iter().map(|f| (f.name.as_str(), f)).collect();
    for old_fn in old_funcs {
        let Some(new_fn) = new_map.get(old_fn.name.as_str()) else {
            out.push(Violation::new(
                format!("wit:func.removed:{scope}.{}", old_fn.name),
                format!(
                    "{WIT_PATH}: `{scope}` から関数 `{}` が削除された",
                    old_fn.name
                ),
            ));
            continue;
        };
        if new_fn.kind != old_fn.kind {
            out.push(Violation::new(
                format!("wit:func.kind_changed:{scope}.{}", old_fn.name),
                format!(
                    "{WIT_PATH}: 関数 `{scope}.{}` の種別が `{}` から `{}` に変わった",
                    old_fn.name,
                    old_fn.kind.label(),
                    new_fn.kind.label()
                ),
            ));
        }
        if new_fn.returns != old_fn.returns {
            out.push(Violation::new(
                format!("wit:func.return_changed:{scope}.{}", old_fn.name),
                format!(
                    "{WIT_PATH}: 関数 `{scope}.{}` の戻り値が `{}` から `{}` に変わった",
                    old_fn.name,
                    old_fn.returns.as_deref().unwrap_or("void"),
                    new_fn.returns.as_deref().unwrap_or("void")
                ),
            ));
        }
        if new_fn.params.len() != old_fn.params.len() {
            out.push(Violation::new(
                format!("wit:func.params_changed:{scope}.{}", old_fn.name),
                format!(
                    "{WIT_PATH}: 関数 `{scope}.{}` の引数の数が {} から {} に変わった",
                    old_fn.name,
                    old_fn.params.len(),
                    new_fn.params.len()
                ),
            ));
        } else {
            for ((old_name, old_ty), (new_name, new_ty)) in old_fn.params.iter().zip(&new_fn.params)
            {
                if new_ty != old_ty {
                    out.push(Violation::new(
                        format!(
                            "wit:func.param_type_changed:{scope}.{}.{old_name}",
                            old_fn.name
                        ),
                        format!(
                            "{WIT_PATH}: 関数 `{scope}.{}` の引数 `{old_name}` の型が `{old_ty}` から `{new_ty}` に変わった",
                            old_fn.name
                        ),
                    ));
                }
                if new_name != old_name {
                    out.push(Violation::new(
                        format!(
                            "wit:func.param_name_changed:{scope}.{}.{old_name}",
                            old_fn.name
                        ),
                        format!(
                            "{WIT_PATH}: 関数 `{scope}.{}` の引数の名前が `{old_name}` から `{new_name}` に変わった",
                            old_fn.name
                        ),
                    ));
                }
            }
        }
    }
}

// ── zumen-live 表示ワイヤ形式（crates/zumen-live/src/display_wire.rs）の抽出と後方互換検査 ──

/// `display_wire.rs` から抽出した列の定義
#[derive(Clone, Debug, PartialEq, Eq)]
struct DisplayWireColumn {
    name: String,
    id: u32,
    width: u32,
}

/// `crates/zumen-live/src/display_wire.rs` のワイヤ形式契約
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DisplayWireContract {
    has_zldp: bool,
    has_zlgs: bool,
    repr_u32: bool,
    header_consts: BTreeMap<String, u64>,
    max_packet_bytes: Option<u64>,
    version_col_consts: BTreeMap<String, u64>,
    zldp_versions: BTreeMap<u16, u64>,
    zlgs_versions: BTreeSet<u16>,
    columns: Vec<DisplayWireColumn>,
}

fn is_test_or_kani_cfg(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        if !attr.path().is_ident("cfg") {
            return false;
        }
        let syn::Meta::List(list) = &attr.meta else {
            return false;
        };
        list.tokens
            .to_string()
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .any(|word| word == "test" || word == "kani")
    })
}

fn has_repr_u32(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        if !attr.path().is_ident("repr") {
            return false;
        }
        let syn::Meta::List(list) = &attr.meta else {
            return false;
        };
        list.tokens
            .to_string()
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .any(|word| word == "u32")
    })
}

fn eval_const_u64(expr: &syn::Expr, consts: &BTreeMap<String, u64>) -> Option<u64> {
    match expr {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Int(lit),
            ..
        }) => lit.base10_parse::<u64>().ok(),
        syn::Expr::Path(path) if path.qself.is_none() && path.path.segments.len() == 1 => {
            let ident = path.path.segments.first()?.ident.to_string();
            consts.get(&ident).copied()
        }
        syn::Expr::Paren(inner) => eval_const_u64(&inner.expr, consts),
        syn::Expr::Group(inner) => eval_const_u64(&inner.expr, consts),
        syn::Expr::Cast(cast) => eval_const_u64(&cast.expr, consts),
        syn::Expr::Binary(bin) => {
            let left = eval_const_u64(&bin.left, consts)?;
            let right = eval_const_u64(&bin.right, consts)?;
            match bin.op {
                syn::BinOp::Shl(_) => left.checked_shl(u32::try_from(right).ok()?),
                syn::BinOp::Add(_) => left.checked_add(right),
                syn::BinOp::Sub(_) => left.checked_sub(right),
                syn::BinOp::Mul(_) => left.checked_mul(right),
                _ => None,
            }
        }
        _ => None,
    }
}

fn eval_u32_array(expr: &syn::Expr, consts: &BTreeMap<String, u64>) -> Option<Vec<u32>> {
    let syn::Expr::Array(array) = expr else {
        return None;
    };
    let mut out = Vec::with_capacity(array.elems.len());
    for elem in &array.elems {
        let value = eval_const_u64(elem, consts)?;
        out.push(u32::try_from(value).ok()?);
    }
    Some(out)
}

fn eval_pat_u64(pat: &syn::Pat, consts: &BTreeMap<String, u64>) -> Option<u64> {
    match pat {
        syn::Pat::Lit(lit) => match &lit.lit {
            syn::Lit::Int(int) => int.base10_parse::<u64>().ok(),
            _ => None,
        },
        syn::Pat::Path(path) if path.qself.is_none() && path.path.segments.len() == 1 => {
            let ident = path.path.segments.first()?.ident.to_string();
            consts.get(&ident).copied()
        }
        syn::Pat::Ident(ident) if ident.subpat.is_none() => {
            consts.get(&ident.ident.to_string()).copied()
        }
        syn::Pat::Paren(inner) => eval_pat_u64(&inner.pat, consts),
        _ => None,
    }
}

fn collect_tuple_pairs_from_pat(
    pat: &syn::Pat,
    consts: &BTreeMap<String, u64>,
    out: &mut Vec<(u16, u64)>,
) {
    match pat {
        syn::Pat::Or(or_pat) => {
            for case in &or_pat.cases {
                collect_tuple_pairs_from_pat(case, consts, out);
            }
        }
        syn::Pat::Tuple(tuple) if tuple.elems.len() == 2 => {
            if let Some(ver) =
                eval_pat_u64(&tuple.elems[0], consts).and_then(|v| u16::try_from(v).ok())
                && let Some(cols) = eval_pat_u64(&tuple.elems[1], consts)
            {
                out.push((ver, cols));
            }
        }
        syn::Pat::Paren(inner) => collect_tuple_pairs_from_pat(&inner.pat, consts, out),
        _ => {}
    }
}

fn collect_scalars_from_pat(pat: &syn::Pat, consts: &BTreeMap<String, u64>, out: &mut Vec<u16>) {
    match pat {
        syn::Pat::Or(or_pat) => {
            for case in &or_pat.cases {
                collect_scalars_from_pat(case, consts, out);
            }
        }
        syn::Pat::Paren(inner) => collect_scalars_from_pat(&inner.pat, consts, out),
        other => {
            if let Some(ver) = eval_pat_u64(other, consts).and_then(|v| u16::try_from(v).ok()) {
                out.push(ver);
            }
        }
    }
}

struct WireFnScan {
    byte_lits: Vec<Vec<u8>>,
    tuple_matches: Vec<(u16, u64)>,
    version_matches: Vec<u16>,
}

fn expr_mentions_ident(expr: &syn::Expr, target: &str) -> bool {
    match expr {
        syn::Expr::Path(path) => path.path.segments.last().is_some_and(|s| s.ident == target),
        syn::Expr::Cast(cast) => expr_mentions_ident(&cast.expr, target),
        syn::Expr::Paren(inner) => expr_mentions_ident(&inner.expr, target),
        syn::Expr::Group(inner) => expr_mentions_ident(&inner.expr, target),
        syn::Expr::Reference(r) => expr_mentions_ident(&r.expr, target),
        _ => false,
    }
}

fn scan_block(block: &syn::Block, consts: &BTreeMap<String, u64>, out: &mut WireFnScan) {
    for stmt in &block.stmts {
        match stmt {
            syn::Stmt::Local(local) => {
                if let Some(init) = &local.init {
                    scan_expr(&init.expr, consts, out);
                    if let Some((_, diverge)) = &init.diverge {
                        scan_expr(diverge, consts, out);
                    }
                }
            }
            syn::Stmt::Expr(expr, _) => scan_expr(expr, consts, out),
            syn::Stmt::Item(_) | syn::Stmt::Macro(_) => {}
        }
    }
}

fn scan_expr(expr: &syn::Expr, consts: &BTreeMap<String, u64>, out: &mut WireFnScan) {
    match expr {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::ByteStr(bs),
            ..
        }) => {
            out.byte_lits.push(bs.value());
        }
        syn::Expr::Match(m) => {
            scan_expr(&m.expr, consts, out);
            match m.expr.as_ref() {
                syn::Expr::Tuple(t)
                    if t.elems.len() == 2 && expr_mentions_ident(&t.elems[0], "version") =>
                {
                    for arm in &m.arms {
                        collect_tuple_pairs_from_pat(&arm.pat, consts, &mut out.tuple_matches);
                    }
                }
                other if expr_mentions_ident(other, "version") => {
                    for arm in &m.arms {
                        collect_scalars_from_pat(&arm.pat, consts, &mut out.version_matches);
                    }
                }
                _ => {}
            }
            for arm in &m.arms {
                scan_expr(&arm.body, consts, out);
            }
        }
        syn::Expr::Block(b) => scan_block(&b.block, consts, out),
        syn::Expr::If(i) => {
            scan_expr(&i.cond, consts, out);
            scan_block(&i.then_branch, consts, out);
            if let Some((_, else_branch)) = &i.else_branch {
                scan_expr(else_branch, consts, out);
            }
        }
        syn::Expr::ForLoop(f) => {
            scan_expr(&f.expr, consts, out);
            scan_block(&f.body, consts, out);
        }
        syn::Expr::While(w) => {
            scan_expr(&w.cond, consts, out);
            scan_block(&w.body, consts, out);
        }
        syn::Expr::Loop(l) => scan_block(&l.body, consts, out),
        syn::Expr::Binary(b) => {
            scan_expr(&b.left, consts, out);
            scan_expr(&b.right, consts, out);
        }
        syn::Expr::Unary(u) => scan_expr(&u.expr, consts, out),
        syn::Expr::Call(c) => {
            scan_expr(&c.func, consts, out);
            for arg in &c.args {
                scan_expr(arg, consts, out);
            }
        }
        syn::Expr::MethodCall(mc) => {
            scan_expr(&mc.receiver, consts, out);
            for arg in &mc.args {
                scan_expr(arg, consts, out);
            }
        }
        syn::Expr::Try(t) => scan_expr(&t.expr, consts, out),
        syn::Expr::Paren(p) => scan_expr(&p.expr, consts, out),
        syn::Expr::Group(g) => scan_expr(&g.expr, consts, out),
        syn::Expr::Cast(c) => scan_expr(&c.expr, consts, out),
        syn::Expr::Reference(r) => scan_expr(&r.expr, consts, out),
        syn::Expr::Return(r) => {
            if let Some(expr) = &r.expr {
                scan_expr(expr, consts, out);
            }
        }
        syn::Expr::Let(l) => scan_expr(&l.expr, consts, out),
        syn::Expr::Tuple(t) => {
            for elem in &t.elems {
                scan_expr(elem, consts, out);
            }
        }
        syn::Expr::Array(a) => {
            for elem in &a.elems {
                scan_expr(elem, consts, out);
            }
        }
        syn::Expr::Assign(a) => {
            scan_expr(&a.left, consts, out);
            scan_expr(&a.right, consts, out);
        }
        syn::Expr::Closure(c) => scan_expr(&c.body, consts, out),
        _ => {}
    }
}

/// `crates/zumen-live/src/display_wire.rs` のソースからワイヤ形式の契約を抽出する
pub fn parse_display_wire(source: &str) -> Result<DisplayWireContract, String> {
    let file = syn::parse_file(source).map_err(|e| format!("Rust 構文解析に失敗: {e}"))?;

    let mut raw_consts: Vec<(String, &syn::Expr)> = Vec::new();
    let mut column_enum: Option<&syn::ItemEnum> = None;
    let mut fn_blocks: Vec<&syn::Block> = Vec::new();

    for item in &file.items {
        match item {
            syn::Item::Const(c) if !is_test_or_kani_cfg(&c.attrs) => {
                raw_consts.push((c.ident.to_string(), &c.expr));
            }
            syn::Item::Enum(e) if !is_test_or_kani_cfg(&e.attrs) && e.ident == "Column" => {
                column_enum = Some(e);
            }
            syn::Item::Fn(f) if !is_test_or_kani_cfg(&f.attrs) => {
                fn_blocks.push(&f.block);
            }
            syn::Item::Impl(imp) if !is_test_or_kani_cfg(&imp.attrs) => {
                for sub in &imp.items {
                    if let syn::ImplItem::Fn(m) = sub
                        && !is_test_or_kani_cfg(&m.attrs)
                    {
                        fn_blocks.push(&m.block);
                    }
                }
            }
            _ => {}
        }
    }

    // 整数定数を依存順に解決する
    let mut consts: BTreeMap<String, u64> = BTreeMap::new();
    for _ in 0..8 {
        let mut progressed = false;
        for (name, expr) in &raw_consts {
            if !consts.contains_key(name)
                && let Some(val) = eval_const_u64(expr, &consts)
            {
                consts.insert(name.clone(), val);
                progressed = true;
            }
        }
        if !progressed {
            break;
        }
    }

    let mut contract = DisplayWireContract::default();
    for header_name in [
        "HEADER",
        "COLUMN_HEADER",
        "BLOCK_HEADER",
        "GLYPH_SHAPES_HEADER",
    ] {
        if let Some(&val) = consts.get(header_name) {
            contract.header_consts.insert(header_name.to_string(), val);
        }
    }
    contract.max_packet_bytes = consts.get("MAX_PACKET_BYTES").copied();
    for (name, &val) in &consts {
        if let Some(rest) = name.strip_prefix("COLUMNS_V")
            && !rest.is_empty()
            && rest.bytes().all(|b| b.is_ascii_digit())
        {
            contract.version_col_consts.insert(name.clone(), val);
        }
    }

    // 列幅配列を抽出する
    let mut base_widths: Vec<u32> = Vec::new();
    let mut ext_widths: Vec<u32> = Vec::new();
    let mut version_widths: BTreeMap<u16, Vec<u32>> = BTreeMap::new();
    for (name, expr) in &raw_consts {
        if name == "WIDTHS" {
            if let Some(w) = eval_u32_array(expr, &consts) {
                base_widths = w;
            }
        } else if name == "WIDTHS_EXT" {
            if let Some(w) = eval_u32_array(expr, &consts) {
                ext_widths = w;
            }
        } else if let Some(rest) = name.strip_prefix("WIDTHS_V")
            && let Ok(ver) = rest.parse::<u16>()
            && let Some(w) = eval_u32_array(expr, &consts)
        {
            version_widths.insert(ver, w);
        }
    }

    let full_widths: Vec<u32> = if let Some((_, widest)) = version_widths
        .iter()
        .max_by_key(|(ver, w)| (w.len(), **ver))
    {
        widest.clone()
    } else if !base_widths.is_empty() && !ext_widths.is_empty() {
        let mut combined = base_widths.clone();
        combined.extend_from_slice(&ext_widths);
        combined
    } else {
        base_widths.clone()
    };

    if !base_widths.is_empty()
        && full_widths.len() >= base_widths.len()
        && full_widths[..base_widths.len()] != base_widths[..]
    {
        return Err("WIDTHS と拡張後の WIDTHS_V* の先頭列幅が一致しない".to_string());
    }

    let col_enum = column_enum.ok_or("`enum Column` が見つからない")?;
    contract.repr_u32 = has_repr_u32(&col_enum.attrs);
    let mut next_id: u32 = 0;
    for (idx, variant) in col_enum.variants.iter().enumerate() {
        let id = match &variant.discriminant {
            Some((_, expr)) => {
                let raw = eval_const_u64(expr, &consts)
                    .ok_or_else(|| format!("Column::{} の識別値を評価できない", variant.ident))?;
                u32::try_from(raw)
                    .map_err(|_| format!("Column::{} の識別値が u32 の範囲外", variant.ident))?
            }
            None => next_id,
        };
        let width = *full_widths.get(idx).ok_or_else(|| {
            format!(
                "Column::{}（位置 {idx}）に対応する列幅が WIDTHS にない",
                variant.ident
            )
        })?;
        contract.columns.push(DisplayWireColumn {
            name: variant.ident.to_string(),
            id,
            width,
        });
        next_id = id
            .checked_add(1)
            .ok_or("Column の識別値が u32 の上限を超えた")?;
    }

    // ZLDP / ZLGS マジックと受理バージョンを関数本体から抽出する
    for block in fn_blocks {
        let mut scan = WireFnScan {
            byte_lits: Vec::new(),
            tuple_matches: Vec::new(),
            version_matches: Vec::new(),
        };
        scan_block(block, &consts, &mut scan);
        let fn_has_zldp = scan.byte_lits.iter().any(|b| b.starts_with(b"ZLDP"));
        let fn_has_zlgs = scan.byte_lits.iter().any(|b| b.starts_with(b"ZLGS"));
        if fn_has_zldp {
            contract.has_zldp = true;
            for lit in &scan.byte_lits {
                if lit.starts_with(b"ZLDP") && lit.len() >= 6 {
                    let ver = u16::from_le_bytes([lit[4], lit[5]]);
                    let cols = consts
                        .get(&format!("COLUMNS_V{ver}"))
                        .copied()
                        .unwrap_or(base_widths.len() as u64);
                    contract.zldp_versions.insert(ver, cols);
                }
            }
            for &(ver, cols) in &scan.tuple_matches {
                contract.zldp_versions.insert(ver, cols);
            }
        }
        if fn_has_zlgs {
            contract.has_zlgs = true;
            for lit in &scan.byte_lits {
                if lit.starts_with(b"ZLGS") && lit.len() >= 6 {
                    let ver = u16::from_le_bytes([lit[4], lit[5]]);
                    contract.zlgs_versions.insert(ver);
                }
            }
            for &ver in &scan.version_matches {
                contract.zlgs_versions.insert(ver);
            }
        }
    }

    if !contract.has_zldp || contract.columns.is_empty() || contract.zldp_versions.is_empty() {
        return Err("ZLDP のマジック・Column 定義・受理バージョンの抽出に失敗した".to_string());
    }

    Ok(contract)
}

/// `crates/zumen-live/src/display_wire.rs` の後方互換を検査する
pub fn check_display_wire(
    old: &DisplayWireContract,
    new: &DisplayWireContract,
    out: &mut Vec<Violation>,
) {
    if old.has_zldp && !new.has_zldp {
        out.push(Violation::new(
            "live_wire:magic.removed:ZLDP",
            format!("{DISPLAY_WIRE_PATH}: マジック `ZLDP` の処理が削除された"),
        ));
    }
    if old.has_zlgs && !new.has_zlgs {
        out.push(Violation::new(
            "live_wire:magic.removed:ZLGS",
            format!("{DISPLAY_WIRE_PATH}: マジック `ZLGS` の処理が削除された"),
        ));
    }
    if old.repr_u32 && !new.repr_u32 {
        out.push(Violation::new(
            "live_wire:column.repr_changed",
            format!("{DISPLAY_WIRE_PATH}: `Column` の `#[repr(u32)]` が外された"),
        ));
    }

    for (name, &old_val) in &old.header_consts {
        match new.header_consts.get(name) {
            None => out.push(Violation::new(
                format!("live_wire:const.removed:{name}"),
                format!("{DISPLAY_WIRE_PATH}: ヘッダー定数 `{name}`（{old_val}）が削除された"),
            )),
            Some(&new_val) if new_val != old_val => out.push(Violation::new(
                format!("live_wire:const.changed:{name}"),
                format!(
                    "{DISPLAY_WIRE_PATH}: ヘッダー定数 `{name}` が {old_val} から {new_val} に変わった"
                ),
            )),
            Some(_) => {}
        }
    }

    if let Some(old_max) = old.max_packet_bytes {
        match new.max_packet_bytes {
            None => out.push(Violation::new(
                "live_wire:const.removed:MAX_PACKET_BYTES",
                format!(
                    "{DISPLAY_WIRE_PATH}: パケット上限 `MAX_PACKET_BYTES`（{old_max}）が削除された"
                ),
            )),
            Some(new_max) if new_max < old_max => out.push(Violation::new(
                "live_wire:const.shrunk:MAX_PACKET_BYTES",
                format!(
                    "{DISPLAY_WIRE_PATH}: `MAX_PACKET_BYTES` が {old_max} から {new_max} に縮小された"
                ),
            )),
            Some(_) => {}
        }
    }

    for (name, &old_val) in &old.version_col_consts {
        match new.version_col_consts.get(name) {
            None => out.push(Violation::new(
                format!("live_wire:const.removed:{name}"),
                format!("{DISPLAY_WIRE_PATH}: 列数定数 `{name}`（{old_val}）が削除された"),
            )),
            Some(&new_val) if new_val != old_val => out.push(Violation::new(
                format!("live_wire:const.changed:{name}"),
                format!(
                    "{DISPLAY_WIRE_PATH}: 列数定数 `{name}` が {old_val} から {new_val} に変わった"
                ),
            )),
            Some(_) => {}
        }
    }

    for (&ver, &old_cols) in &old.zldp_versions {
        match new.zldp_versions.get(&ver) {
            None => out.push(Violation::new(
                format!("live_wire:zldp.version_removed:v{ver}"),
                format!(
                    "{DISPLAY_WIRE_PATH}: `ZLDP` バージョン {ver}（{old_cols} 列）の受理が削除された"
                ),
            )),
            Some(&new_cols) if new_cols != old_cols => out.push(Violation::new(
                format!("live_wire:zldp.columns_changed:v{ver}"),
                format!(
                    "{DISPLAY_WIRE_PATH}: `ZLDP` バージョン {ver} の列数が {old_cols} から {new_cols} に変わった"
                ),
            )),
            Some(_) => {}
        }
    }

    for &ver in &old.zlgs_versions {
        if !new.zlgs_versions.contains(&ver) {
            out.push(Violation::new(
                format!("live_wire:zlgs.version_removed:v{ver}"),
                format!("{DISPLAY_WIRE_PATH}: `ZLGS` バージョン {ver} の受理が削除された"),
            ));
        }
    }

    let new_positions: BTreeMap<&str, usize> = new
        .columns
        .iter()
        .enumerate()
        .map(|(i, c)| (c.name.as_str(), i))
        .collect();
    for (idx, old_col) in old.columns.iter().enumerate() {
        match new.columns.get(idx) {
            None => {
                if let Some(&new_idx) = new_positions.get(old_col.name.as_str()) {
                    out.push(Violation::new(
                        format!("live_wire:column.reordered:{}", old_col.name),
                        format!(
                            "{DISPLAY_WIRE_PATH}: 列 `Column::{}` の並びが {idx} から {new_idx} に変わった（追加は末尾に限る）",
                            old_col.name
                        ),
                    ));
                } else {
                    out.push(Violation::new(
                        format!("live_wire:column.removed:{}", old_col.name),
                        format!(
                            "{DISPLAY_WIRE_PATH}: 列 `Column::{}`（番号 {}・幅 {}）が削除された",
                            old_col.name, old_col.id, old_col.width
                        ),
                    ));
                }
            }
            Some(new_col) if new_col.name != old_col.name => {
                if let Some(&new_idx) = new_positions.get(old_col.name.as_str()) {
                    out.push(Violation::new(
                        format!("live_wire:column.reordered:{}", old_col.name),
                        format!(
                            "{DISPLAY_WIRE_PATH}: 列 `Column::{}` の並びが {idx} から {new_idx} に変わった（追加は末尾に限る）",
                            old_col.name
                        ),
                    ));
                } else {
                    out.push(Violation::new(
                        format!("live_wire:column.removed:{}", old_col.name),
                        format!(
                            "{DISPLAY_WIRE_PATH}: 列 `Column::{}`（位置 {idx}）が削除または `{}` に置き換えられた",
                            old_col.name, new_col.name
                        ),
                    ));
                }
            }
            Some(new_col) => {
                if new_col.id != old_col.id {
                    out.push(Violation::new(
                        format!("live_wire:column.id_changed:{}", old_col.name),
                        format!(
                            "{DISPLAY_WIRE_PATH}: 列 `Column::{}` の識別値が {} から {} に変わった",
                            old_col.name, old_col.id, new_col.id
                        ),
                    ));
                }
                if new_col.width != old_col.width {
                    out.push(Violation::new(
                        format!("live_wire:column.width_changed:{}", old_col.name),
                        format!(
                            "{DISPLAY_WIRE_PATH}: 列 `Column::{}` の幅が {} から {} に変わった",
                            old_col.name, old_col.width, new_col.width
                        ),
                    ));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE_BOUNDARY: &str = r#"
[versions]
abi = 1
schema-major = 1
schema-minor = 10

[[status]]
name = "ok"
value = 0
description = "成功した"

[[status]]
name = "failed"
value = 1
description = "失敗した"

[[functions]]
name = "zm_call"
returns = "status"
description = "要求を渡す"
params = [
    { name = "session", type = "session", description = "セッション" },
    { name = "request", type = "bytes", description = "要求" },
]

[[modules]]
name = "drawing"
description = "図面"
formats = ["dxf"]
ops = ["open", "drawing"]

[[detection]]
format = "dxf"
module = "drawing"
rules = [{ lines = ["0", "SECTION"] }]
"#;

    const BASE_MESSAGES: &str = r##"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$defs": {
    "request": {
      "description": "要求",
      "oneOf": [
        { "$ref": "#/$defs/open_request" },
        { "$ref": "#/$defs/drawing_request" }
      ]
    },
    "request_common": {
      "description": "共通の要求フィールド",
      "type": "object",
      "properties": {
        "v": { "description": "メジャーバージョン", "type": "integer", "minimum": 1 }
      },
      "required": ["v"]
    },
    "open_request": {
      "description": "開く",
      "type": "object",
      "allOf": [{ "$ref": "#/$defs/request_common" }],
      "properties": {
        "op": { "description": "op 名", "const": "open" },
        "doc": { "description": "文書名", "type": "string" },
        "mode": { "description": "読み込みモード", "$ref": "#/$defs/open_mode" },
        "limit": { "description": "上限", "$ref": "#/$defs/limit" },
        "retries": { "description": "再試行回数", "type": "integer", "minimum": 0, "maximum": 10 }
      },
      "required": ["op", "doc"],
      "unevaluatedProperties": false
    },
    "drawing_request": {
      "description": "図面の要約",
      "type": "object",
      "allOf": [{ "$ref": "#/$defs/request_common" }],
      "properties": {
        "op": { "description": "op 名", "const": "drawing" },
        "doc": { "description": "文書名", "type": "string" },
        "target": { "description": "対象", "$ref": "#/$defs/target" }
      },
      "required": ["op", "doc"],
      "unevaluatedProperties": false
    },
    "open_result": {
      "description": "開いた結果",
      "type": "object",
      "properties": {
        "doc": { "description": "文書名", "type": "string" },
        "count": { "description": "要素数", "type": "integer", "minimum": 0, "maximum": 100 }
      },
      "required": ["doc"],
      "additionalProperties": false
    },
    "open_mode": {
      "description": "読み込みモード",
      "type": "string",
      "enum": ["fast", "strict"]
    },
    "limit": {
      "description": "上限",
      "oneOf": [
        { "description": "数値", "type": "integer", "minimum": 0, "maximum": 1000 },
        { "description": "上限なし", "const": "unlimited" }
      ]
    },
    "target": {
      "description": "対象",
      "oneOf": [
        { "$ref": "#/$defs/target_element" }
      ]
    },
    "target_element": {
      "description": "要素",
      "type": "object",
      "properties": {
        "kind": { "description": "種別", "const": "element" },
        "id": { "description": "ID", "type": "string" }
      },
      "required": ["kind", "id"],
      "additionalProperties": false
    },
    "response": {
      "description": "応答"
    }
  }
}"##;

    const BASE_SCENE: &str = r#"
[versions]
major = 1
minor = 0

[[sections]]
name = "chunk_origins"
type = "f64"
width = 2
description = "原点"

[[sections]]
name = "line_xy"
type = "f32"
width = 2
description = "頂点"

[[values]]
name = "entity_kind"
type = "u8"
description = "種類"
items = [
  { name = "line", value = 0, description = "線分" },
  { name = "circle", value = 1, description = "円" },
]
"#;

    const BASE_DRAWING: &str = r#"
[versions]
major = 1
minor = 0

[[types]]
name = "Drawing2D"
fields = [
  "name: String",
  "count: u32",
]

[[types]]
name = "Kind"
variants = [
  { name = "Line" },
  { name = "Arc", tuple = ["f64", "f64"] },
  { name = "Text", fields = ["value: String"] },
]

[[types]]
name = "Zone"
tuple = ["u8"]
"#;

    const BASE_CODES: &str = r#"
[events]
invalid = "壊れていて読めない"
dropped = "落とした"

[codes."dxf.file.invalid"]
description = "DXF として読めない"
severity = "error"
params = { line = "uint" }
group-by = ["line"]
since = "0.2.0"
status = "active"

[codes."legacy.item.dropped"]
description = "古い項目を落とした"
severity = "warning"
fidelity = "dropped"
params = { kind = "text" }
group-by = ["kind"]
since = "0.1.0"
status = "retired"
"#;

    const BASE_WIT: &str = r#"
package zumen:core@0.1.0;

interface core {
    enum status {
        ok,
        failed,
    }

    flags caps {
        read,
        write,
    }

    record meta {
        id: u32,
        name: string,
    }

    variant event {
        empty,
        text(string),
    }

    type raw-bytes = list<u8>;

    abi-version: func() -> u32;

    resource session {
        constructor();
        push: func(name: string, data: raw-bytes) -> result<_, status>;
        call: func(request: raw-bytes) -> result<raw-bytes, status>;
    }
}

world zumen-core {
    export core;
}
"#;

    const BASE_DISPLAY_WIRE: &str = r#"
pub const MAX_PACKET_BYTES: usize = 1 << 30;
const HEADER: usize = 16;
const COLUMN_HEADER: usize = 16;
const BLOCK_HEADER: usize = 8;
const WIDTHS: [u32; 3] = [8, 1, 2];

#[repr(u32)]
pub enum Column {
    Segments,
    SegmentOwner,
    SegmentStyle,
}

pub struct Packet;
impl Packet {
    pub fn parse(bytes: &[u8]) -> Result<(), ()> {
        if &bytes[..6] != b"ZLDP\x01\0" {
            return Err(());
        }
        Ok(())
    }
}
"#;

    fn base_snapshot() -> Snapshot {
        Snapshot {
            boundary: Some(BASE_BOUNDARY.to_string()),
            messages: Some(BASE_MESSAGES.to_string()),
            scene: Some(BASE_SCENE.to_string()),
            scene3d: None,
            drawing: Some(BASE_DRAWING.to_string()),
            codes: Some(BASE_CODES.to_string()),
            wit: Some(BASE_WIT.to_string()),
            display_wire: Some(BASE_DISPLAY_WIRE.to_string()),
            capabilities: None,
        }
    }

    fn keys(violations: &[Violation]) -> Vec<&str> {
        violations.iter().map(|v| v.key.as_str()).collect()
    }

    #[test]
    fn picks_latest_stable_release_tag() {
        let tags = [
            "v0.2.0",
            "v0.10.0",
            "v0.4.0",
            "v1.0.0-rc.1",
            "v0.9.1",
            "notes",
        ];
        assert_eq!(pick_latest_release_tag(tags), Some("v0.10.0".to_string()));
        assert_eq!(pick_latest_release_tag(["v1.0.0-rc.1", "foo"]), None);
    }

    #[test]
    fn compares_format_id_rules_by_format() {
        let snapshot = |formats: &str| Snapshot {
            capabilities: Some(format!(
                r#"{{"steps":[{{"call":{{"op":"capabilities"}},"expect":{{"/result/formats":[{formats}]}}}}]}}"#
            )),
            ..Snapshot::default()
        };
        let old = snapshot(r#"{"id":"dxf","id_rules":2},{"id":"ifc","id_rules":1}"#);
        let added = snapshot(
            r#"{"id":"sxf","id_rules":2},{"id":"ifc","id_rules":1},{"id":"dxf","id_rules":2}"#,
        );
        assert!(collect_violations(&old, &added).unwrap().is_empty());
        let changed = snapshot(r#"{"id":"dxf","id_rules":3}"#);
        assert_eq!(
            keys(&collect_violations(&old, &changed).unwrap()),
            [
                "capabilities:id_rules.changed:dxf",
                "capabilities:format.removed:ifc"
            ]
        );
        for invalid in [
            r#"{"id":"dxf"}"#,
            r#"{"id":"dxf","id_rules":1},{"id":"dxf","id_rules":2}"#,
        ] {
            assert!(collect_violations(&old, &snapshot(invalid)).is_err());
        }
    }

    #[test]
    fn accepts_purely_additive_changes_across_all_contracts() {
        let old = base_snapshot();
        let new = Snapshot {
            boundary: Some(
                r#"
[versions]
abi = 1
schema-major = 1
schema-minor = 11

[[status]]
name = "ok"
value = 0
description = "成功した"

[[status]]
name = "failed"
value = 1
description = "失敗した"

[[status]]
name = "busy"
value = 2
description = "使用中"

[[functions]]
name = "zm_call"
returns = "status"
description = "要求を渡す"
params = [
    { name = "session", type = "session", description = "セッション" },
    { name = "request", type = "bytes", description = "要求" },
]

[[functions]]
name = "zm_cancel"
returns = "void"
description = "中断する"
params = [{ name = "session", type = "session", description = "セッション" }]

[[modules]]
name = "drawing"
description = "図面"
formats = ["dxf", "dwg"]
ops = ["open", "drawing", "close"]

[[modules]]
name = "bim"
description = "建物"
formats = ["ifc"]
ops = ["open"]

[[detection]]
format = "dxf"
module = "drawing"
rules = [{ lines = ["0", "SECTION"] }]

[[detection]]
format = "dwg"
module = "drawing"
rules = [{ offset = 0, bytes = "AC1032" }]
"#
                .to_string(),
            ),
            messages: Some(
                r##"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$defs": {
    "request": {
      "description": "要求",
      "oneOf": [
        { "$ref": "#/$defs/open_request" },
        { "$ref": "#/$defs/drawing_request" },
        { "$ref": "#/$defs/close_request" }
      ]
    },
    "request_common": {
      "description": "共通の要求フィールド",
      "type": "object",
      "properties": {
        "v": { "description": "メジャーバージョン", "type": "integer", "minimum": 1 },
        "partial": { "description": "部分結果", "type": "boolean" }
      },
      "required": ["v"]
    },
    "open_request": {
      "description": "開く",
      "type": "object",
      "allOf": [{ "$ref": "#/$defs/request_common" }],
      "properties": {
        "op": { "description": "op 名", "const": "open" },
        "doc": { "description": "文書名", "type": "string" },
        "mode": { "description": "読み込みモード", "$ref": "#/$defs/open_mode" },
        "limit": { "description": "上限", "$ref": "#/$defs/limit" },
        "retries": { "description": "再試行回数", "type": "integer", "minimum": 0, "maximum": 20 },
        "encoding": { "description": "文字コード", "type": "string" }
      },
      "required": ["op", "doc"],
      "unevaluatedProperties": false
    },
    "drawing_request": {
      "description": "図面の要約",
      "type": "object",
      "allOf": [{ "$ref": "#/$defs/request_common" }],
      "properties": {
        "op": { "description": "op 名", "const": "drawing" },
        "doc": { "description": "文書名", "type": "string" },
        "target": { "description": "対象", "$ref": "#/$defs/target" }
      },
      "required": ["op", "doc"],
      "unevaluatedProperties": false
    },
    "close_request": {
      "description": "閉じる",
      "type": "object",
      "allOf": [{ "$ref": "#/$defs/request_common" }],
      "properties": {
        "op": { "description": "op 名", "const": "close" },
        "doc": { "description": "文書名", "type": "string" }
      },
      "required": ["op", "doc"],
      "unevaluatedProperties": false
    },
    "open_result": {
      "description": "開いた結果",
      "type": "object",
      "properties": {
        "doc": { "description": "文書名", "type": "string" },
        "count": { "description": "要素数", "type": "integer", "minimum": 0, "maximum": 50 },
        "hash": { "description": "ハッシュ（応答専用オブジェクトに必須で追加）", "type": "string" },
        "note": { "description": "補足", "type": "string" }
      },
      "required": ["doc", "hash"],
      "additionalProperties": false
    },
    "open_mode": {
      "description": "読み込みモード",
      "type": "string",
      "enum": ["fast", "lenient", "strict"]
    },
    "limit": {
      "description": "上限",
      "oneOf": [
        { "description": "数値", "type": "integer", "minimum": 0, "maximum": 2000 },
        { "description": "上限なし", "const": "unlimited" },
        { "description": "自動", "const": "auto" }
      ]
    },
    "target": {
      "description": "対象",
      "oneOf": [
        { "$ref": "#/$defs/target_element" },
        { "$ref": "#/$defs/target_point" }
      ]
    },
    "target_element": {
      "description": "要素",
      "type": "object",
      "properties": {
        "kind": { "description": "種別", "const": "element" },
        "id": { "description": "ID", "type": "string" }
      },
      "required": ["kind", "id"],
      "additionalProperties": false
    },
    "target_point": {
      "description": "点",
      "type": "object",
      "properties": {
        "kind": { "description": "種別", "const": "point" },
        "x": { "description": "X", "type": "number" }
      },
      "required": ["kind", "x"],
      "additionalProperties": false
    },
    "response": {
      "description": "応答"
    }
  }
}"##
                .to_string(),
            ),
            scene: Some(
                r#"
[versions]
major = 1
minor = 1

[[sections]]
name = "chunk_origins"
type = "f64"
width = 2
description = "原点"

[[sections]]
name = "line_xy"
type = "f32"
width = 2
description = "頂点"

[[sections]]
name = "point_xy"
type = "f32"
width = 2
description = "点"

[[values]]
name = "entity_kind"
type = "u8"
description = "種類"
items = [
  { name = "line", value = 0, description = "線分" },
  { name = "circle", value = 1, description = "円" },
  { name = "point", value = 2, description = "点" },
]
"#
                .to_string(),
            ),
            // 新しい契約ファイルの追加も許容される（v0.2.0 → v0.3.0 の scene3d.toml に相当）
            scene3d: Some(
                r#"
[versions]
major = 1
minor = 0

[[sections]]
name = "chunk_origins"
type = "f64"
width = 3
description = "原点"
"#
                .to_string(),
            ),
            drawing: Some(
                r#"
[versions]
major = 1
minor = 1

[[types]]
name = "Drawing2D"
fields = [
  "name: String",
  "count: u32",
  "extra: Option<String> @1",
]

[[types]]
name = "Kind"
variants = [
  { name = "Line" },
  { name = "Arc", tuple = ["f64", "f64"] },
  { name = "Text", fields = ["value: String", "angle: f64 @1"] },
  { name = "Point", since = 1 },
]

[[types]]
name = "Meta"
since = 1
fields = ["tag: String"]

[[types]]
name = "Zone"
tuple = ["u8"]
"#
                .to_string(),
            ),
            codes: Some(
                r#"
[events]
invalid = "壊れていて読めない"
dropped = "落とした"
unsupported = "未対応"

[codes."dxf.file.invalid"]
description = "DXF として読めない"
severity = "error"
params = { line = "uint", detail = "text" }
group-by = ["line", "detail"]
since = "0.2.0"
status = "retired"

[codes."legacy.item.dropped"]
description = "古い項目を落とした"
severity = "warning"
fidelity = "dropped"
params = { kind = "text" }
group-by = ["kind"]
since = "0.1.0"
status = "retired"

[codes."dwg.version.unsupported"]
description = "未対応のバージョン"
severity = "error"
since = "0.5.0"
status = "active"
"#
                .to_string(),
            ),
            wit: Some(
                r#"
package zumen:core@0.2.0;

interface core {
    enum status {
        ok,
        failed,
        busy,
    }

    flags caps {
        read,
        write,
        create,
    }

    record meta {
        id: u32,
        name: string,
    }

    variant event {
        empty,
        text(string),
        count(u64),
    }

    type raw-bytes = list<u8>;

    abi-version: func() -> u32;
    schema-version: func() -> u32;

    resource session {
        constructor();
        push: func(name: string, data: raw-bytes) -> result<_, status>;
        call: func(request: raw-bytes) -> result<raw-bytes, status>;
        cancel: func();
    }
}

interface extra {
    ping: func() -> bool;
}

world zumen-core {
    export core;
    export extra;
}
"#
                .to_string(),
            ),
            capabilities: None,
            display_wire: Some(
                r#"
pub const MAX_PACKET_BYTES: usize = 1 << 30;
pub const COLUMNS_V1: usize = 3;
pub const COLUMNS_V2: usize = 5;
const HEADER: usize = 16;
const COLUMN_HEADER: usize = 16;
const BLOCK_HEADER: usize = 8;
const GLYPH_SHAPES_HEADER: usize = 16;
const WIDTHS: [u32; COLUMNS_V1] = [8, 1, 2];
const WIDTHS_EXT: [u32; COLUMNS_V2 - COLUMNS_V1] = [12, 1];
const WIDTHS_V2: [u32; COLUMNS_V2] = [8, 1, 2, 12, 1];

#[repr(u32)]
pub enum Column {
    Segments,
    SegmentOwner,
    SegmentStyle,
    Triangles,
    TriangleOwner,
}

pub fn parse_glyph_shapes(bytes: &[u8]) -> Result<(), ()> {
    if &bytes[..8] != b"ZLGS\x01\0\0\0" {
        return Err(());
    }
    Ok(())
}

pub struct Packet;
impl Packet {
    pub fn parse(bytes: &[u8]) -> Result<(), ()> {
        if &bytes[..4] != b"ZLDP" {
            return Err(());
        }
        let version: u16 = 2;
        let column_count: u32 = 5;
        match (version, column_count as usize) {
            (1, COLUMNS_V1) | (2, COLUMNS_V2) => {}
            _ => return Err(()),
        }
        Ok(())
    }
}
"#
                .to_string(),
            ),
        };

        let violations = collect_violations(&old, &new).unwrap();
        assert!(violations.is_empty(), "{violations:?}");
    }

    #[test]
    fn detects_boundary_breaking_changes() {
        let old: Boundary = toml::from_str(BASE_BOUNDARY).unwrap();
        let new: Boundary = toml::from_str(
            r#"
[versions]
abi = 2
schema-major = 1
schema-minor = 9

[[status]]
name = "ok"
value = 0
description = "成功した"

[[status]]
name = "err"
value = 1
description = "名前を変えた"

[[functions]]
name = "zm_call"
returns = "void"
targets = ["native"]
description = "要求を渡す"
params = [
    { name = "session", type = "session", description = "セッション" },
    { name = "payload", type = "bytes_mut", description = "型と名前を変えた" },
]

[[modules]]
name = "drawing"
description = "図面"
formats = []
ops = ["open"]
"#,
        )
        .unwrap();
        let mut violations = Vec::new();
        check_boundary(&old, &new, &mut violations);
        let found = keys(&violations);
        for expected in [
            "boundary:version.abi_major_changed",
            "boundary:version.schema_minor_regressed",
            "boundary:status.removed:failed",
            "boundary:status.value_reused:1",
            "boundary:function.return_changed:zm_call",
            "boundary:function.target_removed:zm_call.wasm",
            "boundary:function.param_type_changed:zm_call.request",
            "boundary:function.param_name_changed:zm_call.request",
            "boundary:module.format_removed:drawing.dxf",
            "boundary:module.op_removed:drawing.drawing",
            "boundary:detection.removed:dxf.drawing",
        ] {
            assert!(
                found.contains(&expected),
                "missing `{expected}` in {found:?}"
            );
        }
    }

    #[test]
    fn detects_messages_breaking_changes() {
        let old = schema::parse(BASE_MESSAGES.as_bytes()).unwrap();
        let new = schema::parse(
            r##"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$defs": {
    "request": {
      "description": "要求",
      "oneOf": [
        { "$ref": "#/$defs/open_request" }
      ]
    },
    "request_common": {
      "description": "共通の要求フィールド",
      "type": "object",
      "properties": {
        "v": { "description": "メジャーバージョン", "type": "integer", "minimum": 1 }
      },
      "required": ["v"]
    },
    "open_request": {
      "description": "開く",
      "type": "object",
      "allOf": [{ "$ref": "#/$defs/request_common" }],
      "properties": {
        "op": { "description": "op 名", "const": "open" },
        "doc": { "description": "文書名", "type": "integer", "minimum": 0 },
        "mode": { "description": "読み込みモード", "$ref": "#/$defs/open_mode" },
        "limit": { "description": "上限", "$ref": "#/$defs/limit" },
        "retries": { "description": "再試行回数", "type": "integer", "minimum": 1, "maximum": 10 },
        "must_have": { "description": "新しい必須フィールド", "type": "string" }
      },
      "required": ["op", "doc", "mode", "must_have"],
      "unevaluatedProperties": false
    },
    "open_result": {
      "description": "開いた結果",
      "type": "object",
      "properties": {
        "doc": { "description": "文書名", "type": "string" }
      },
      "additionalProperties": false
    },
    "open_mode": {
      "description": "読み込みモード",
      "type": "string",
      "enum": ["fast"]
    },
    "limit": {
      "description": "上限",
      "oneOf": [
        { "description": "数値", "type": "integer", "minimum": 0, "maximum": 500 },
        { "description": "文字列", "type": "string" }
      ]
    },
    "target": {
      "description": "対象",
      "oneOf": [
        { "$ref": "#/$defs/target_other" }
      ]
    },
    "target_element": {
      "description": "要素",
      "type": "object",
      "properties": {
        "id": { "description": "ID", "type": "string" }
      },
      "required": ["id"],
      "additionalProperties": false
    },
    "target_other": {
      "description": "別対象",
      "type": "object",
      "properties": {
        "kind": { "description": "種別", "const": "other" }
      },
      "required": ["kind"],
      "additionalProperties": false
    },
    "response": {
      "description": "応答"
    }
  }
}"##
            .as_bytes(),
        )
        .unwrap();
        let mut violations = Vec::new();
        check_messages(&old, &new, &mut violations);
        let found = keys(&violations);
        for expected in [
            "messages:op.removed:drawing",
            "messages:def.removed:drawing_request",
            "messages:field.type_changed:open_request.doc",
            "messages:field.made_required:open_request.mode",
            "messages:field.type_changed:open_request.retries",
            "messages:field.required_added:open_request.must_have",
            "messages:field.made_optional:open_result.doc",
            "messages:field.removed:open_result.count",
            "messages:enum.value_removed:open_mode.strict",
            "messages:scalars.const_removed:limit.unlimited",
            "messages:scalars.integer_range_changed:limit",
            "messages:union.variant_removed:target.element",
        ] {
            assert!(
                found.contains(&expected),
                "missing `{expected}` in {found:?}"
            );
        }
    }

    #[test]
    fn detects_scene_section_reordering_type_and_value_changes() {
        let old: Scene = toml::from_str(BASE_SCENE).unwrap();
        let new: Scene = toml::from_str(
            r#"
[versions]
major = 1
minor = 0

[[sections]]
name = "line_xy"
type = "f64"
width = 3
description = "順番と型と幅を変えた"

[[sections]]
name = "chunk_origins"
type = "f64"
width = 2
description = "原点"

[[values]]
name = "entity_kind"
type = "u32"
description = "種類"
items = [
  { name = "line", value = 9, description = "値を変えた" },
]
"#,
        )
        .unwrap();
        let mut violations = Vec::new();
        check_scene("scene", SCENE_PATH, &old, &new, &mut violations);
        let found = keys(&violations);
        for expected in [
            "scene:section.reordered:chunk_origins",
            "scene:section.reordered:line_xy",
            "scene:values.type_changed:entity_kind",
            "scene:values.item_value_changed:entity_kind.line",
            "scene:values.item_removed:entity_kind.circle",
        ] {
            assert!(
                found.contains(&expected),
                "missing `{expected}` in {found:?}"
            );
        }

        // 同じ位置で型と幅を変えたケースも確実に拾う
        let mutated: Scene = toml::from_str(
            r#"
[versions]
major = 1
minor = 0

[[sections]]
name = "chunk_origins"
type = "f32"
width = 3
description = "原点"

[[sections]]
name = "line_xy"
type = "f32"
width = 2
description = "頂点"

[[values]]
name = "entity_kind"
type = "u8"
description = "種類"
items = [
  { name = "line", value = 0, description = "線分" },
  { name = "circle", value = 1, description = "円" },
]
"#,
        )
        .unwrap();
        let mut violations = Vec::new();
        check_scene("scene", SCENE_PATH, &old, &mutated, &mut violations);
        let found = keys(&violations);
        assert!(found.contains(&"scene:section.type_changed:chunk_origins"));
        assert!(found.contains(&"scene:section.width_changed:chunk_origins"));
    }

    #[test]
    fn detects_drawing_layout_breaking_changes() {
        let old: drawing::Contract = toml::from_str(BASE_DRAWING).unwrap();
        let new: drawing::Contract = toml::from_str(
            r#"
[versions]
major = 1
minor = 0

[[types]]
name = "Drawing2D"
fields = [
  "count: u32",
  "name: String",
  "bad_since: bool",
]

[[types]]
name = "Kind"
variants = [
  { name = "Arc", tuple = ["f32", "f64"] },
  { name = "Text", fields = ["value: u32"] },
]

[[types]]
name = "Zone"
tuple = ["u16"]
"#,
        )
        .unwrap();
        let mut violations = Vec::new();
        check_drawing(&old, &new, &mut violations).unwrap();
        let found = keys(&violations);
        for expected in [
            "drawing:field.reordered:Drawing2D.name",
            "drawing:field.reordered:Drawing2D.count",
            "drawing:field.since_invalid:Drawing2D.bad_since",
            "drawing:variant.removed:Kind::Line",
            "drawing:variant.reordered:Kind::Arc",
            "drawing:variant.removed:Kind::Text",
            "drawing:tuple.changed:Zone",
        ] {
            assert!(
                found.contains(&expected),
                "missing `{expected}` in {found:?}"
            );
        }
    }

    #[test]
    fn detects_catalog_breaking_changes() {
        let old: Registry = toml::from_str(BASE_CODES).unwrap();
        let new: Registry = toml::from_str(
            r#"
[events]
dropped = "落とした"

[codes."legacy.item.dropped"]
description = "廃止した code を再利用し型も変えた"
severity = "error"
fidelity = "approximated"
params = { kind = "uint" }
group-by = []
since = "0.5.0"
status = "active"
"#,
        )
        .unwrap();
        let mut violations = Vec::new();
        check_catalog(&old, &new, &mut violations);
        let found = keys(&violations);
        for expected in [
            "catalog:event.removed:invalid",
            "catalog:code.removed:dxf.file.invalid",
            "catalog:code.reused:legacy.item.dropped",
            "catalog:code.severity_changed:legacy.item.dropped",
            "catalog:code.fidelity_changed:legacy.item.dropped",
            "catalog:code.since_changed:legacy.item.dropped",
            "catalog:code.param_type_changed:legacy.item.dropped.kind",
            "catalog:code.group_by_removed:legacy.item.dropped.kind",
            "catalog:code.retired_modified:legacy.item.dropped",
        ] {
            assert!(
                found.contains(&expected),
                "missing `{expected}` in {found:?}"
            );
        }
    }

    #[test]
    fn allowlist_works_in_zero_x_minor_but_rejected_in_patch_and_one_zero() {
        let violations = vec![Violation::new(
            "catalog:code.removed:dxf.file.invalid",
            "削除された",
        )];
        let allowlist = Allowlist {
            allow: vec![AllowEntry {
                base: "v0.4.0".to_string(),
                key: "catalog:code.removed:dxf.file.invalid".to_string(),
                reason: "0.5.0 で対象外にするため".to_string(),
                migration: "docs/releases/0.5.0.md".to_string(),
            }],
        };
        let base_ver = SemVer::parse("0.4.0").unwrap();

        // 0.x の開発中（0.4.0）またはマイナー引き上げ（0.5.0）では明示的な例外が通る
        assert!(
            apply_policy(
                "v0.4.0",
                Some(&base_ver),
                &SemVer::parse("0.4.0").unwrap(),
                &violations,
                &allowlist,
            )
            .is_empty()
        );
        assert!(
            apply_policy(
                "v0.4.0",
                Some(&base_ver),
                &SemVer::parse("0.5.0").unwrap(),
                &violations,
                &allowlist,
            )
            .is_empty()
        );

        // 0.x のパッチリリース（0.4.1）では例外を拒否する
        let patch_errors = apply_policy(
            "v0.4.0",
            Some(&base_ver),
            &SemVer::parse("0.4.1").unwrap(),
            &violations,
            &allowlist,
        );
        assert!(!patch_errors.is_empty(), "0.4.1 では失敗すべき");
        assert!(patch_errors[0].contains("パッチバージョン"));

        // 1.0.0 以降は例外を原則禁止として必ず拒否する
        let one_zero_errors = apply_policy(
            "v0.4.0",
            Some(&base_ver),
            &SemVer::parse("1.0.0").unwrap(),
            &violations,
            &allowlist,
        );
        assert!(!one_zero_errors.is_empty(), "1.0.0 では失敗すべき");
        assert!(one_zero_errors[0].contains("1.0.0 以降"));

        // 不要になった例外（該当する違反がない）も失敗にする
        let stale_errors = apply_policy(
            "v0.4.0",
            Some(&base_ver),
            &SemVer::parse("0.5.0").unwrap(),
            &[],
            &allowlist,
        );
        assert_eq!(stale_errors.len(), 1);
        assert!(stale_errors[0].contains("不要になった例外"));

        // 基準タグの食い違いも失敗にする
        let wrong_base = apply_policy(
            "v0.5.0",
            Some(&SemVer::parse("0.5.0").unwrap()),
            &SemVer::parse("0.6.0").unwrap(),
            &violations,
            &allowlist,
        );
        assert!(wrong_base.iter().any(|e| e.contains("合わない")));
    }

    #[test]
    fn detects_removed_contract_file() {
        let old = base_snapshot();
        let mut new = base_snapshot();
        new.scene = None;
        let violations = collect_violations(&old, &new).unwrap();
        assert_eq!(keys(&violations), ["scene:file.removed"]);
    }

    #[test]
    fn detects_boundary_function_and_module_removals_and_param_count_changes() {
        let old: Boundary = toml::from_str(BASE_BOUNDARY).unwrap();
        let new: Boundary = toml::from_str(
            r#"
[versions]
abi = 0
schema-major = 2
schema-minor = 0

[[status]]
name = "ok"
value = 0
description = "成功した"

[[status]]
name = "failed"
value = 9
description = "値を変えた"

[[functions]]
name = "zm_other"
returns = "void"
description = "別関数"
"#,
        )
        .unwrap();
        let mut violations = Vec::new();
        check_boundary(&old, &new, &mut violations);
        let found = keys(&violations);
        for expected in [
            "boundary:version.abi_regressed",
            "boundary:version.schema_major_changed",
            "boundary:status.value_changed:failed",
            "boundary:function.removed:zm_call",
            "boundary:module.removed:drawing",
        ] {
            assert!(
                found.contains(&expected),
                "missing `{expected}` in {found:?}"
            );
        }

        let extra_param: Boundary = toml::from_str(
            r#"
[versions]
abi = 1
schema-major = 1
schema-minor = 10

[[status]]
name = "ok"
value = 0
description = "成功した"

[[status]]
name = "failed"
value = 1
description = "失敗した"

[[functions]]
name = "zm_call"
returns = "status"
description = "引数を増やした"
params = [
    { name = "session", type = "session", description = "セッション" },
    { name = "request", type = "bytes", description = "要求" },
    { name = "flags", type = "u32", description = "追加引数" },
]

[[modules]]
name = "drawing"
description = "図面"
formats = ["dxf"]
ops = ["open", "drawing"]

[[detection]]
format = "dxf"
module = "drawing"
rules = [{ lines = ["0", "SECTION"] }]
"#,
        )
        .unwrap();
        let mut violations = Vec::new();
        check_boundary(&old, &extra_param, &mut violations);
        assert_eq!(
            keys(&violations),
            ["boundary:function.params_changed:zm_call"]
        );
    }

    #[test]
    fn detects_drawing_type_and_field_type_changes() {
        let old: drawing::Contract = toml::from_str(BASE_DRAWING).unwrap();
        let new: drawing::Contract = toml::from_str(
            r#"
[versions]
major = 2
minor = 0

[[types]]
name = "Drawing2D"
params = ["P"]
since = 1
fields = [
  "name: Vec<u8>",
]

[[types]]
name = "Kind"
fields = ["x: f64"]
"#,
        )
        .unwrap();
        let mut violations = Vec::new();
        check_drawing(&old, &new, &mut violations).unwrap();
        let found = keys(&violations);
        for expected in [
            "drawing:version.major_changed",
            "drawing:type.params_changed:Drawing2D",
            "drawing:type.since_changed:Drawing2D",
            "drawing:field.type_changed:Drawing2D.name",
            "drawing:field.removed:Drawing2D.count",
            "drawing:type.kind_changed:Kind",
            "drawing:type.removed:Zone",
        ] {
            assert!(
                found.contains(&expected),
                "missing `{expected}` in {found:?}"
            );
        }
    }

    #[test]
    fn runs_end_to_end_against_git_tag_and_shallow_clone() {
        let origin = crate::formats::tests::TempDir::new();
        let git = |dir: &Path, args: &[&str]| {
            let output = Command::new("git")
                .args([
                    "-c",
                    "user.name=zumen-test",
                    "-c",
                    "user.email=test@example.com",
                    "-c",
                    "commit.gpgsign=false",
                    "-c",
                    "tag.gpgsign=false",
                ])
                .args(args)
                .current_dir(dir)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&output.stderr)
            );
        };

        let write = |dir: &Path, rel: &str, content: &str| {
            let path = dir.join(rel);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(path, content).unwrap();
        };

        git(&origin.0, &["init"]);
        write(
            &origin.0,
            "Cargo.toml",
            "[workspace]\n[workspace.package]\nversion = \"0.4.0\"\n",
        );
        write(&origin.0, BOUNDARY_PATH, BASE_BOUNDARY);
        write(&origin.0, MESSAGES_PATH, BASE_MESSAGES);
        write(&origin.0, SCENE_PATH, BASE_SCENE);
        write(&origin.0, DRAWING_PATH, BASE_DRAWING);
        write(&origin.0, CODES_PATH, BASE_CODES);
        git(&origin.0, &["add", "."]);
        git(&origin.0, &["commit", "-m", "chore: base v0.4.0"]);
        git(&origin.0, &["tag", "-a", "v0.4.0", "-m", "v0.4.0"]);

        // 別のコミットを 1 つ進めて、浅いクローンでもタグ取得で照合できることを確かめる
        write(
            &origin.0,
            "Cargo.toml",
            "[workspace]\n[workspace.package]\nversion = \"0.5.0\"\n",
        );
        git(&origin.0, &["add", "Cargo.toml"]);
        git(&origin.0, &["commit", "-m", "chore: bump to 0.5.0"]);

        // CI と同じく浅いクローンから v* タグだけを取得する
        let clone_parent = crate::formats::tests::TempDir::new();
        let clone_dir = clone_parent.0.join("repo");
        let origin_url = format!("file:///{}", origin.0.to_string_lossy().replace('\\', "/"));
        git(
            &clone_parent.0,
            &["clone", "--depth=1", "--no-tags", &origin_url, "repo"],
        );
        // タグ未取得では失敗する
        assert!(run(&clone_dir, None, None).is_err());

        git(
            &clone_dir,
            &[
                "fetch",
                "--no-recurse-submodules",
                "--depth=1",
                "--force",
                "origin",
                "refs/tags/v*:refs/tags/v*",
            ],
        );
        // 変更なしなら自動解決した v0.4.0 との比較に通る
        run(&clone_dir, None, None).unwrap();

        // 破壊的変更（診断 code 削除）を入れると失敗する
        write(
            &clone_dir,
            CODES_PATH,
            r#"
[events]
invalid = "壊れていて読めない"
dropped = "落とした"

[codes."legacy.item.dropped"]
description = "古い項目を落とした"
severity = "warning"
fidelity = "dropped"
params = { kind = "text" }
group-by = ["kind"]
since = "0.1.0"
status = "retired"
"#,
        );
        let err = run(&clone_dir, None, None).unwrap_err();
        assert!(
            err.contains("catalog:code.removed:dxf.file.invalid"),
            "{err}"
        );

        // 0.5.0 で schema/compat-allow.toml に明記すると通過する
        write(
            &clone_dir,
            DEFAULT_ALLOWLIST,
            r#"
[[allow]]
base = "v0.4.0"
key = "catalog:code.removed:dxf.file.invalid"
reason = "0.5.0 の整理のため"
migration = "docs/releases/0.5.0.md"
"#,
        );
        run(&clone_dir, None, None).unwrap();

        // 1.0.0 に上げると同じ例外ファイルは拒否される
        write(
            &clone_dir,
            "Cargo.toml",
            "[workspace]\n[workspace.package]\nversion = \"1.0.0\"\n",
        );
        let err = run(&clone_dir, None, None).unwrap_err();
        assert!(err.contains("1.0.0 以降"), "{err}");
    }

    #[test]
    fn checks_response_fields_and_output_only_blob_role() {
        let base_json = r##"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$defs": {
    "request": {
      "description": "要求",
      "oneOf": [
        { "$ref": "#/$defs/describe_request" }
      ]
    },
    "request_common": {
      "description": "共通の要求フィールド",
      "type": "object",
      "properties": {
        "v": { "description": "メジャーバージョン", "type": "integer", "minimum": 1 }
      },
      "required": ["v"]
    },
    "describe_request": {
      "description": "診断を文にする",
      "type": "object",
      "allOf": [{ "$ref": "#/$defs/request_common" }],
      "properties": {
        "op": { "description": "op 名", "const": "describe" },
        "diagnostics": {
          "description": "診断の一覧",
          "type": "array",
          "items": { "$ref": "#/$defs/diagnostic" }
        }
      },
      "required": ["op", "diagnostics"],
      "unevaluatedProperties": false
    },
    "response": {
      "description": "応答",
      "type": "object",
      "properties": {
        "v": { "description": "メジャーバージョン", "type": "integer", "minimum": 1 },
        "result": { "description": "op ごとの結果" },
        "diagnostics": {
          "description": "診断",
          "type": "array",
          "items": { "$ref": "#/$defs/diagnostic" }
        },
        "blobs": {
          "description": "バイナリの結果",
          "type": "array",
          "items": { "$ref": "#/$defs/blob" }
        }
      },
      "required": ["v", "diagnostics", "blobs"],
      "additionalProperties": false
    },
    "diagnostic": {
      "description": "診断",
      "type": "object",
      "properties": {
        "code": { "description": "コード", "type": "string" }
      },
      "required": ["code"],
      "additionalProperties": false
    },
    "blob": {
      "description": "バイナリの結果",
      "type": "object",
      "properties": {
        "id": { "description": "番号", "type": "integer", "minimum": 0, "maximum": 4294967295 },
        "kind": { "description": "種類", "$ref": "#/$defs/blob_kind" },
        "size": { "description": "バイト数", "type": "integer", "minimum": 0 }
      },
      "required": ["id", "kind", "size"],
      "additionalProperties": false
    },
    "blob_kind": {
      "description": "バイナリの結果の種類",
      "type": "string",
      "enum": ["file", "image"]
    }
  }
}"##;

        // 応答専用の blob への必須フィールド追加・範囲縮小と response へのフィールド追加は許容される
        let additive_json = r##"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$defs": {
    "request": {
      "description": "要求",
      "oneOf": [
        { "$ref": "#/$defs/describe_request" }
      ]
    },
    "request_common": {
      "description": "共通の要求フィールド",
      "type": "object",
      "properties": {
        "v": { "description": "メジャーバージョン", "type": "integer", "minimum": 1 }
      },
      "required": ["v"]
    },
    "describe_request": {
      "description": "診断を文にする",
      "type": "object",
      "allOf": [{ "$ref": "#/$defs/request_common" }],
      "properties": {
        "op": { "description": "op 名", "const": "describe" },
        "diagnostics": {
          "description": "診断の一覧",
          "type": "array",
          "items": { "$ref": "#/$defs/diagnostic" }
        }
      },
      "required": ["op", "diagnostics"],
      "unevaluatedProperties": false
    },
    "response": {
      "description": "応答",
      "type": "object",
      "properties": {
        "v": { "description": "メジャーバージョン", "type": "integer", "minimum": 1 },
        "result": { "description": "op ごとの結果" },
        "diagnostics": {
          "description": "診断",
          "type": "array",
          "items": { "$ref": "#/$defs/diagnostic" }
        },
        "blobs": {
          "description": "バイナリの結果",
          "type": "array",
          "items": { "$ref": "#/$defs/blob" }
        },
        "trace_id": { "description": "追跡 ID", "type": "string" }
      },
      "required": ["v", "diagnostics", "blobs"],
      "additionalProperties": false
    },
    "diagnostic": {
      "description": "診断",
      "type": "object",
      "properties": {
        "code": { "description": "コード", "type": "string" },
        "note": { "description": "補足（共有オブジェクトなので任意）", "type": "string" }
      },
      "required": ["code"],
      "additionalProperties": false
    },
    "blob": {
      "description": "バイナリの結果",
      "type": "object",
      "properties": {
        "id": { "description": "番号", "type": "integer", "minimum": 0, "maximum": 1000 },
        "kind": { "description": "種類", "$ref": "#/$defs/blob_kind" },
        "size": { "description": "バイト数", "type": "integer", "minimum": 0 },
        "mime": { "description": "MIME 種別（応答専用なので必須追加可）", "type": "string" }
      },
      "required": ["id", "kind", "size", "mime"],
      "additionalProperties": false
    },
    "blob_kind": {
      "description": "バイナリの結果の種類",
      "type": "string",
      "enum": ["file", "image", "tsv"]
    }
  }
}"##;
        let mut violations = Vec::new();
        check_messages_json(base_json, additive_json, &mut violations).unwrap();
        assert!(violations.is_empty(), "{violations:?}");

        // response の破壊的変更と共有型 diagnostic への必須フィールド追加を検出する
        let breaking_json = r##"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$defs": {
    "request": {
      "description": "要求",
      "oneOf": [
        { "$ref": "#/$defs/describe_request" }
      ]
    },
    "request_common": {
      "description": "共通の要求フィールド",
      "type": "object",
      "properties": {
        "v": { "description": "メジャーバージョン", "type": "integer", "minimum": 1 }
      },
      "required": ["v"]
    },
    "describe_request": {
      "description": "診断を文にする",
      "type": "object",
      "allOf": [{ "$ref": "#/$defs/request_common" }],
      "properties": {
        "op": { "description": "op 名", "const": "describe" },
        "diagnostics": {
          "description": "診断の一覧",
          "type": "array",
          "items": { "$ref": "#/$defs/diagnostic" }
        }
      },
      "required": ["op", "diagnostics"],
      "unevaluatedProperties": false
    },
    "response": {
      "description": "応答",
      "type": "object",
      "properties": {
        "v": { "description": "メジャーバージョン", "type": "string" },
        "result": { "description": "op ごとの結果", "type": "string" },
        "diagnostics": {
          "description": "診断",
          "type": "array",
          "items": { "$ref": "#/$defs/diagnostic" }
        }
      },
      "required": ["v", "result"]
    },
    "diagnostic": {
      "description": "診断",
      "type": "object",
      "properties": {
        "code": { "description": "コード", "type": "string" },
        "must_pass": { "description": "共有型への必須追加は不可", "type": "string" }
      },
      "required": ["code", "must_pass"],
      "additionalProperties": false
    },
    "blob": {
      "description": "バイナリの結果",
      "type": "object",
      "properties": {
        "id": { "description": "番号", "type": "string" },
        "kind": { "description": "種類", "$ref": "#/$defs/blob_kind" }
      },
      "required": ["id", "kind"],
      "additionalProperties": false
    },
    "blob_kind": {
      "description": "バイナリの結果の種類",
      "type": "string",
      "enum": ["file"]
    }
  }
}"##;
        let mut violations = Vec::new();
        check_messages_json(base_json, breaking_json, &mut violations).unwrap();
        let found = keys(&violations);
        for expected in [
            "messages:object.closed_changed:response",
            "messages:field.type_changed:response.v",
            "messages:field.type_changed:response.result",
            "messages:field.made_required:response.result",
            "messages:field.made_optional:response.diagnostics",
            "messages:field.removed:response.blobs",
            "messages:field.required_added:diagnostic.must_pass",
            "messages:field.type_changed:blob.id",
            "messages:field.removed:blob.size",
            "messages:enum.value_removed:blob_kind.image",
        ] {
            assert!(
                found.contains(&expected),
                "missing `{expected}` in {found:?}"
            );
        }

        // response からオブジェクト定義そのものを消した場合も検出する
        let dropped_resp_shape = base_json.replace(
            r##""response": {
      "description": "応答",
      "type": "object",
      "properties": {
        "v": { "description": "メジャーバージョン", "type": "integer", "minimum": 1 },
        "result": { "description": "op ごとの結果" },
        "diagnostics": {
          "description": "診断",
          "type": "array",
          "items": { "$ref": "#/$defs/diagnostic" }
        },
        "blobs": {
          "description": "バイナリの結果",
          "type": "array",
          "items": { "$ref": "#/$defs/blob" }
        }
      },
      "required": ["v", "diagnostics", "blobs"],
      "additionalProperties": false
    }"##,
            r#""response": { "description": "応答" }"#,
        );
        let mut violations = Vec::new();
        check_messages_json(base_json, &dropped_resp_shape, &mut violations).unwrap();
        assert!(
            keys(&violations).contains(&"messages:def.shape_changed:response"),
            "{violations:?}"
        );
    }

    #[test]
    fn detects_boundary_detection_rule_removal_and_reordering() {
        let base_str = r#"
[versions]
abi = 1
schema-major = 1
schema-minor = 10

[[status]]
name = "ok"
value = 0
description = "成功した"

[[functions]]
name = "zm_call"
returns = "status"
description = "要求を渡す"
params = [{ name = "session", type = "session", description = "セッション" }]

[[modules]]
name = "bim"
description = "建物"
formats = ["ifc"]
ops = ["open"]

[[modules]]
name = "drawing"
description = "図面"
formats = ["dxf", "sxf"]
ops = ["open"]

[[modules]]
name = "civil"
description = "土木"
formats = ["fgd"]
ops = ["open"]

[[detection]]
format = "ifc"
module = "bim"
rules = [{ step-schema = "IFC" }]

[[detection]]
format = "dxf"
module = "drawing"
rules = [
    { lines = ["0", "SECTION"] },
    { offset = 0, bytes = "AutoCAD Binary DXF\r\n" },
]

[[detection]]
format = "sxf"
module = "drawing"
rules = [{ lines = ["ISO-10303-21;"] }]

[[detection]]
format = "fgd"
module = "civil"
rules = [{ xml-root = "Dataset", namespace = "http://fgd.gsi.go.jp/spec/2008/FGD_GMLSchema" }]

[[detection]]
format = "sxf"
module = "drawing"
rules = [{ zip-entry = [".p21", ".sfc"] }]

[[detection]]
format = "fgd"
module = "civil"
rules = [{ zip-entry = [".xml", ".zip"], zip-prefix = ["FG-GML-"] }]

[[detection]]
format = "ifc"
module = "bim"
rules = [{ offset = 0, bytes = "PK\u0003\u0004" }]
"#;
        let old: Boundary = toml::from_str(base_str).unwrap();

        // 追加のみ（既存規則の相対順を保ちつつ新形式や zip-entry 拡張子を足す）は許容される
        let additive: Boundary = toml::from_str(
            r#"
[versions]
abi = 1
schema-major = 1
schema-minor = 10

[[status]]
name = "ok"
value = 0
description = "成功した"

[[functions]]
name = "zm_call"
returns = "status"
description = "要求を渡す"
params = [{ name = "session", type = "session", description = "セッション" }]

[[modules]]
name = "bim"
description = "建物"
formats = ["ifc"]
ops = ["open"]

[[modules]]
name = "drawing"
description = "図面"
formats = ["dxf", "sxf", "jww"]
ops = ["open"]

[[modules]]
name = "civil"
description = "土木"
formats = ["fgd"]
ops = ["open"]

[[detection]]
format = "ifc"
module = "bim"
rules = [{ step-schema = "IFC" }]

[[detection]]
format = "dxf"
module = "drawing"
rules = [
    { lines = ["0", "SECTION"] },
    { offset = 0, bytes = "AutoCAD Binary DXF\r\n" },
    { lines = ["999", "DXF"] },
]

[[detection]]
format = "sxf"
module = "drawing"
rules = [{ lines = ["ISO-10303-21;"] }]

[[detection]]
format = "jww"
module = "drawing"
rules = [{ offset = 0, bytes = "JwwData." }]

[[detection]]
format = "fgd"
module = "civil"
rules = [{ xml-root = "Dataset", namespace = "http://fgd.gsi.go.jp/spec/2008/FGD_GMLSchema" }]

[[detection]]
format = "sxf"
module = "drawing"
rules = [{ zip-entry = [".p21", ".sfc"] }]

[[detection]]
format = "fgd"
module = "civil"
rules = [{ zip-entry = [".xml", ".zip", ".gml"], zip-prefix = ["FG-GML-"] }]

[[detection]]
format = "ifc"
module = "bim"
rules = [{ offset = 0, bytes = "PK\u0003\u0004" }]
"#,
        )
        .unwrap();
        let mut violations = Vec::new();
        check_boundary(&old, &additive, &mut violations);
        assert!(violations.is_empty(), "{violations:?}");

        // 個別規則の削除・条件絞り込み・優先順の逆転を検出する
        let breaking: Boundary = toml::from_str(
            r#"
[versions]
abi = 1
schema-major = 1
schema-minor = 10

[[status]]
name = "ok"
value = 0
description = "成功した"

[[functions]]
name = "zm_call"
returns = "status"
description = "要求を渡す"
params = [{ name = "session", type = "session", description = "セッション" }]

[[modules]]
name = "bim"
description = "建物"
formats = ["ifc"]
ops = ["open"]

[[modules]]
name = "drawing"
description = "図面"
formats = ["dxf", "sxf"]
ops = ["open"]

[[modules]]
name = "civil"
description = "土木"
formats = ["fgd"]
ops = ["open"]

[[detection]]
format = "sxf"
module = "drawing"
rules = [{ lines = ["ISO-10303-21;"] }]

[[detection]]
format = "ifc"
module = "bim"
rules = [{ step-schema = "IFC" }]

[[detection]]
format = "dxf"
module = "drawing"
rules = [{ lines = ["0", "SECTION"] }]

[[detection]]
format = "fgd"
module = "civil"
rules = [{ xml-root = "Dataset", namespace = "http://example.invalid/changed" }]

[[detection]]
format = "ifc"
module = "bim"
rules = [{ offset = 0, bytes = "PK\u0003\u0004" }]

[[detection]]
format = "sxf"
module = "drawing"
rules = [{ zip-entry = [".p21"], zip-prefix = ["ONLY-"] }]

[[detection]]
format = "fgd"
module = "civil"
rules = [{ zip-entry = [".xml"], zip-prefix = ["FG-GML-"] }]
"#,
        )
        .unwrap();
        let mut violations = Vec::new();
        check_boundary(&old, &breaking, &mut violations);
        let found = keys(&violations);
        for expected in [
            "boundary:detection.reordered:sxf.drawing:lines:ISO-10303-21;",
            "boundary:detection.rule_removed:dxf.drawing:bytes@0:4175746f4341442042696e617279204458460d0a",
            "boundary:detection.rule_removed:fgd.civil:xml-root:Dataset@http://fgd.gsi.go.jp/spec/2008/FGD_GMLSchema",
            "boundary:detection.rule_removed:sxf.drawing:zip-entry:.p21",
            "boundary:detection.rule_removed:sxf.drawing:zip-entry:.sfc",
            "boundary:detection.rule_removed:fgd.civil:zip-name:FG-GML-*.zip",
            "boundary:detection.reordered:ifc.bim:bytes@0:504b0304",
        ] {
            assert!(
                found.contains(&expected),
                "missing `{expected}` in {found:?}"
            );
        }
    }

    #[test]
    fn enforces_minor_version_bump_on_additions() {
        let old = base_snapshot();

        // 説明文だけの変更は schema-minor や scene.minor を上げなくても通る
        let mut desc_only = base_snapshot();
        desc_only.messages = Some(BASE_MESSAGES.replace("開いた結果", "開いた結果の補足"));
        desc_only.scene = Some(BASE_SCENE.replace("原点", "チャンクの原点"));
        let violations = collect_violations(&old, &desc_only).unwrap();
        assert!(violations.is_empty(), "{violations:?}");

        // フィールド追加で schema-minor を上げ忘れると失敗する
        let mut field_added = base_snapshot();
        field_added.messages = Some(BASE_MESSAGES.replace(
            r#""retries": { "description": "再試行回数", "type": "integer", "minimum": 0, "maximum": 10 }"#,
            r#""retries": { "description": "再試行回数", "type": "integer", "minimum": 0, "maximum": 10 },
        "encoding": { "description": "文字コード", "type": "string" }"#,
        ));
        let violations = collect_violations(&old, &field_added).unwrap();
        assert_eq!(
            keys(&violations),
            ["boundary:version.schema_minor_not_bumped"]
        );

        // 列挙値追加で schema-minor を上げ忘れると失敗する
        let mut enum_added = base_snapshot();
        enum_added.messages = Some(BASE_MESSAGES.replace(
            r#""enum": ["fast", "strict"]"#,
            r#""enum": ["fast", "strict", "lenient"]"#,
        ));
        let violations = collect_violations(&old, &enum_added).unwrap();
        assert_eq!(
            keys(&violations),
            ["boundary:version.schema_minor_not_bumped"]
        );

        // 新しい定義（*_result など）の追加で schema-minor を上げ忘れると失敗する
        let mut def_added = base_snapshot();
        def_added.messages = Some(BASE_MESSAGES.replace(
            r#""response": {
      "description": "応答"
    }"#,
            r#""drawing_result": {
      "description": "図面の要約の結果",
      "type": "object",
      "properties": {
        "count": { "description": "件数", "type": "integer", "minimum": 0 }
      },
      "required": ["count"],
      "additionalProperties": false
    },
    "response": {
      "description": "応答"
    }"#,
        ));
        let violations = collect_violations(&old, &def_added).unwrap();
        assert_eq!(
            keys(&violations),
            ["boundary:version.schema_minor_not_bumped"]
        );

        // schema-minor を上げれば同じ追加が通る
        def_added.boundary = Some(BASE_BOUNDARY.replace("schema-minor = 10", "schema-minor = 11"));
        let violations = collect_violations(&old, &def_added).unwrap();
        assert!(violations.is_empty(), "{violations:?}");

        // scene.toml にセクションまたは値を追加して minor を上げ忘れると失敗する
        let mut scene_sec_added = base_snapshot();
        scene_sec_added.scene = Some(format!(
            "{BASE_SCENE}\n[[sections]]\nname = \"point_xy\"\ntype = \"f32\"\nwidth = 2\ndescription = \"点\"\n"
        ));
        let violations = collect_violations(&old, &scene_sec_added).unwrap();
        assert_eq!(keys(&violations), ["scene:version.minor_not_bumped"]);

        let mut scene_val_added = base_snapshot();
        scene_val_added.scene = Some(BASE_SCENE.replace(
            r#"{ name = "circle", value = 1, description = "円" },"#,
            r#"{ name = "circle", value = 1, description = "円" },
  { name = "point", value = 2, description = "点" },"#,
        ));
        let violations = collect_violations(&old, &scene_val_added).unwrap();
        assert_eq!(keys(&violations), ["scene:version.minor_not_bumped"]);

        // scene3d.toml でもセクション追加で minor 未更新を検出する
        let mut old_3d = base_snapshot();
        old_3d.scene3d = Some(
            r#"
[versions]
major = 1
minor = 1

[[sections]]
name = "chunk_origins"
type = "f64"
width = 3
description = "原点"
"#
            .to_string(),
        );
        let mut new_3d = old_3d.clone();
        new_3d.scene3d = Some(
            r#"
[versions]
major = 1
minor = 1

[[sections]]
name = "chunk_origins"
type = "f64"
width = 3
description = "原点"

[[sections]]
name = "mesh_xyz"
type = "f32"
width = 3
description = "頂点"
"#
            .to_string(),
        );
        let violations = collect_violations(&old_3d, &new_3d).unwrap();
        assert_eq!(keys(&violations), ["scene3d:version.minor_not_bumped"]);

        new_3d.scene3d = new_3d.scene3d.map(|s| s.replace("minor = 1", "minor = 2"));
        let violations = collect_violations(&old_3d, &new_3d).unwrap();
        assert!(violations.is_empty(), "{violations:?}");
    }

    #[test]
    fn checks_wit_backwards_compatibility() {
        // 基準タグに WIT が存在しない場合は新規追加として通る
        let mut old_without_wit = base_snapshot();
        old_without_wit.wit = None;
        let violations = collect_violations(&old_without_wit, &base_snapshot()).unwrap();
        assert!(violations.is_empty(), "{violations:?}");

        let old = parse_wit(BASE_WIT).unwrap();
        let breaking = parse_wit(
            r#"
package zumen:renamed@1.0.0;

interface core {
    enum status {
        failed,
    }

    flags caps {
        write,
        read,
    }

    record meta {
        name: u32,
        extra: bool,
    }

    variant event {
        text(u32),
    }

    type raw-bytes = list<u32>;

    abi-version: func() -> u64;

    resource session {
        constructor();
        push: func(name: string, payload: list<u8>) -> result<_, status>;
    }
}

world zumen-core {
    import host;
}
"#,
        )
        .unwrap();
        let mut violations = Vec::new();
        check_wit(&old, &breaking, &mut violations);
        let found = keys(&violations);
        for expected in [
            "wit:package.changed",
            "wit:version.major_changed",
            "wit:enum.case_removed:core.status.ok",
            "wit:enum.case_removed:core.status.failed",
            "wit:flags.flag_reordered:core.caps.read",
            "wit:flags.flag_reordered:core.caps.write",
            "wit:record.field_removed:core.meta.id",
            "wit:record.field_reordered:core.meta.name",
            "wit:record.field_added:core.meta.extra",
            "wit:variant.case_removed:core.event.empty",
            "wit:variant.case_removed:core.event.text",
            "wit:type.changed:core.raw-bytes",
            "wit:func.return_changed:core.abi-version",
            "wit:func.param_type_changed:core.session.push.data",
            "wit:func.param_name_changed:core.session.push.data",
            "wit:func.removed:core.session.call",
            "wit:world.export_removed:zumen-core.core",
            "wit:world.import_added:zumen-core.host",
        ] {
            assert!(
                found.contains(&expected),
                "missing `{expected}` in {found:?}"
            );
        }

        // interface・resource の削除とマイナーバージョン後退も検出する
        let stripped = parse_wit(
            r#"
package zumen:core@0.0.1;

world zumen-core {
    export core;
}
"#,
        )
        .unwrap();
        let mut violations = Vec::new();
        check_wit(&old, &stripped, &mut violations);
        let found = keys(&violations);
        assert!(found.contains(&"wit:version.minor_regressed"), "{found:?}");
        assert!(found.contains(&"wit:interface.removed:core"), "{found:?}");
    }

    #[test]
    fn checks_display_wire_backwards_compatibility() {
        // 基準タグに display_wire.rs が存在しない場合は新規追加として通る
        let mut old_without_wire = base_snapshot();
        old_without_wire.display_wire = None;
        let violations = collect_violations(&old_without_wire, &base_snapshot()).unwrap();
        assert!(violations.is_empty(), "{violations:?}");

        let old_v2 = parse_display_wire(
            r#"
pub const MAX_PACKET_BYTES: usize = 1 << 30;
pub const COLUMNS_V1: usize = 3;
pub const COLUMNS_V2: usize = 5;
const HEADER: usize = 16;
const COLUMN_HEADER: usize = 16;
const BLOCK_HEADER: usize = 8;
const GLYPH_SHAPES_HEADER: usize = 16;
const WIDTHS: [u32; COLUMNS_V1] = [8, 1, 2];
const WIDTHS_V2: [u32; COLUMNS_V2] = [8, 1, 2, 12, 1];

#[repr(u32)]
pub enum Column {
    Segments,
    SegmentOwner,
    SegmentStyle,
    Triangles,
    TriangleOwner,
}

pub fn parse_glyph_shapes(bytes: &[u8]) -> Result<(), ()> {
    if &bytes[..8] != b"ZLGS\x01\0\0\0" {
        return Err(());
    }
    Ok(())
}

pub struct Packet;
impl Packet {
    pub fn parse(bytes: &[u8]) -> Result<(), ()> {
        if &bytes[..4] != b"ZLDP" {
            return Err(());
        }
        let version: u16 = 2;
        let column_count: u32 = 5;
        match (version, column_count as usize) {
            (1, COLUMNS_V1) | (2, COLUMNS_V2) => {}
            _ => return Err(()),
        }
        Ok(())
    }
}
"#,
        )
        .unwrap();

        let breaking = parse_display_wire(
            r#"
pub const MAX_PACKET_BYTES: usize = 1 << 20;
pub const COLUMNS_V1: usize = 4;
pub const COLUMNS_V2: usize = 5;
const HEADER: usize = 20;
const COLUMN_HEADER: usize = 16;
const BLOCK_HEADER: usize = 8;
const GLYPH_SHAPES_HEADER: usize = 24;
const WIDTHS: [u32; 4] = [4, 2, 1, 12];
const WIDTHS_V2: [u32; 4] = [4, 2, 1, 12];

pub enum Column {
    Segments = 1,
    SegmentStyle,
    SegmentOwner,
    Triangles,
}

pub struct Packet;
impl Packet {
    pub fn parse(bytes: &[u8]) -> Result<(), ()> {
        if &bytes[..4] != b"ZLDP" {
            return Err(());
        }
        let version: u16 = 2;
        let column_count: u32 = 4;
        match (version, column_count as usize) {
            (2, 4) => {}
            _ => return Err(()),
        }
        Ok(())
    }
}
"#,
        )
        .unwrap();

        let mut violations = Vec::new();
        check_display_wire(&old_v2, &breaking, &mut violations);
        let found = keys(&violations);
        for expected in [
            "live_wire:magic.removed:ZLGS",
            "live_wire:column.repr_changed",
            "live_wire:const.changed:HEADER",
            "live_wire:const.changed:GLYPH_SHAPES_HEADER",
            "live_wire:const.shrunk:MAX_PACKET_BYTES",
            "live_wire:const.changed:COLUMNS_V1",
            "live_wire:zldp.version_removed:v1",
            "live_wire:zldp.columns_changed:v2",
            "live_wire:zlgs.version_removed:v1",
            "live_wire:column.id_changed:Segments",
            "live_wire:column.width_changed:Segments",
            "live_wire:column.reordered:SegmentOwner",
            "live_wire:column.reordered:SegmentStyle",
            "live_wire:column.removed:TriangleOwner",
        ] {
            assert!(
                found.contains(&expected),
                "missing `{expected}` in {found:?}"
            );
        }
    }

    #[test]
    fn parses_repository_wit_and_display_wire() {
        let wit = parse_wit(include_str!("../../wit/zumen.wit")).unwrap();
        assert_eq!(wit.package_namespace, "zumen");
        assert_eq!(wit.package_name, "abi");
        assert!(wit.interfaces.iter().any(|i| i.name == "boundary"));
        assert!(
            wit.worlds
                .iter()
                .any(|w| w.name == "zumen" && w.exports.iter().any(|e| e == "boundary"))
        );

        let wire = parse_display_wire(include_str!("../../crates/zumen-live/src/display_wire.rs"))
            .unwrap();
        assert!(wire.has_zldp);
        assert!(wire.has_zlgs);
        assert!(wire.repr_u32);
        assert_eq!(wire.zldp_versions.get(&1), Some(&13));
        assert_eq!(wire.zldp_versions.get(&2), Some(&20));
        assert!(wire.zlgs_versions.contains(&1));
        assert_eq!(wire.columns.len(), 20);
    }
}
