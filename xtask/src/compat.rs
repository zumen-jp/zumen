//! 前のリリースとのスキーマ・ABI・バイナリ配置・診断 code の後方互換を検査する（決定 0015・#961）。
//!
//! 基準タグ（直前の公開リリース `v*` または `--base <参照>`）と現在の作業ツリーで、次の 6 つの契約ファイルを比較し、
//! 「足すだけ」の規則に反する破壊的変更があれば失敗する。
//!
//! - `schema/boundary.toml`: ABI バージョン・状態コード・関数・引数・モジュール・形式判定
//! - `schema/messages.json`: op・定義・フィールド（削除・必須化・型変更）・列挙値・共用体・スカラー共用体
//! - `schema/scene.toml`・`schema/scene3d.toml`: バージョン・セクション番号/型/幅・値の組
//! - `schema/drawing.toml`: バージョン・型・フィールドと列挙の並び/型/`since`
//! - `catalog/codes.toml`: 出来事の語・診断 code の削除・`retired` の再利用・属性や値の変更
//!
//! パッケージのバージョンが 0.x の期間に意図的に後方互換を壊す場合だけ、明示的な例外ファイル
//! （既定 `schema/compat-allow.toml` または `--allowlist <ファイル>`）で基準タグ・違反キー・理由・移行手順を宣言できる。
//! 0.x のパッチバージョン（例: `0.4.0` → `0.4.1`）と、1.0.0 以降は例外を認めない。

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::boundary::{self, Boundary};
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

/// 比較する 6 つの契約ファイルのスナップショット
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub boundary: Option<String>,
    pub messages: Option<String>,
    pub scene: Option<String>,
    pub scene3d: Option<String>,
    pub drawing: Option<String>,
    pub codes: Option<String>,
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
            check_messages(&old_s, &new_s, out);
            Ok(())
        },
        |n| {
            schema::parse(n.as_bytes()).map_err(|errs| {
                format!("現在の {MESSAGES_PATH} を読めない: {}", errs.join(" / "))
            })?;
            Ok(())
        },
    )?;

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

    Ok(violations)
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
    let mut checked_detections = BTreeSet::new();
    for old_det in &old.detection {
        let pair = (old_det.format.as_str(), old_det.module.as_str());
        if checked_detections.insert(pair) && !new_detections.contains(&pair) {
            out.push(Violation::new(
                format!("boundary:detection.removed:{}.{}", pair.0, pair.1),
                format!(
                    "{BOUNDARY_PATH}: 形式 `{}`（モジュール `{}`）の判定規則が削除された",
                    pair.0, pair.1
                ),
            ));
        }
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

fn classify_roles<'a>(old: &'a Schema, new: &'a Schema) -> BTreeMap<&'a str, Role> {
    let input_roots = ["request", "session_options", "catalog"];
    let old_output_roots: Vec<&str> = old
        .defs
        .iter()
        .map(|d| d.name.as_str())
        .filter(|name| *name == "response" || name.ends_with("_result"))
        .collect();
    let new_output_roots: Vec<&str> = new
        .defs
        .iter()
        .map(|d| d.name.as_str())
        .filter(|name| *name == "response" || name.ends_with("_result"))
        .collect();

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
pub fn check_messages(old: &Schema, new: &Schema, out: &mut Vec<Violation>) {
    let roles = classify_roles(old, new);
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

    fn base_snapshot() -> Snapshot {
        Snapshot {
            boundary: Some(BASE_BOUNDARY.to_string()),
            messages: Some(BASE_MESSAGES.to_string()),
            scene: Some(BASE_SCENE.to_string()),
            scene3d: None,
            drawing: Some(BASE_DRAWING.to_string()),
            codes: Some(BASE_CODES.to_string()),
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
}
