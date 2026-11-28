//! API のバージョン・状態コード・関数（`schema/boundary.toml`）から、
//! WebAssembly Component Model の WIT 定義（`wit/zumen.wit`）を生成し、構文と契約を検査する（決定 0011・0012・#948）。
//!
//! - 外部の WIT パッケージ（`wit/deps`）と WASI への import を持たない自己完結の定義にする
//! - 文字列・要求 JSON・入力名も `list<u8>` で受け渡し、不正な UTF-8 を含む適合テストと決定性を保つ
//! - コアモジュール専用の線形メモリ管理関数は Canonical ABI に置き換える

use std::collections::BTreeSet;
use std::fmt::Write;

use crate::boundary::{self, Boundary, Function};

/// 生成する WIT ファイルの置き場所（リポジトリの根からの相対パス）
pub const OUTPUT: &str = "wit/zumen.wit";

const PACKAGE_NAMESPACE: &str = "zumen";
const PACKAGE_NAME: &str = "abi";
const INTERFACE_NAME: &str = "boundary";
const WORLD_NAME: &str = "zumen";

/// WIT の予約語。識別子が重なるときは `%` でエスケープする
const WIT_KEYWORDS: &[&str] = &[
    "as",
    "async",
    "bool",
    "borrow",
    "callback",
    "char",
    "constructor",
    "enum",
    "error-context",
    "export",
    "f32",
    "f64",
    "flags",
    "from",
    "func",
    "future",
    "import",
    "include",
    "interface",
    "list",
    "option",
    "own",
    "package",
    "record",
    "resource",
    "result",
    "s8",
    "s16",
    "s32",
    "s64",
    "static",
    "stream",
    "string",
    "tuple",
    "type",
    "u8",
    "u16",
    "u32",
    "u64",
    "use",
    "variant",
    "with",
    "world",
];

#[derive(Clone, Debug, PartialEq, Eq)]
struct WitParam {
    name: String,
    ty: String,
    description: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Placement {
    Interface,
    SessionStatic,
    SessionMethod,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct WitFunction {
    wit_name: String,
    placement: Placement,
    description: String,
    params: Vec<WitParam>,
    returns: Option<String>,
}

/// snake_case の識別子を WIT の kebab-case 識別子へ直す。予約語には `%` を付ける
fn wit_ident(snake: &str) -> Result<String, String> {
    if snake.is_empty() {
        return Err("WIT の識別子が空".to_string());
    }
    let mut parts = Vec::new();
    for part in snake.split('_') {
        if part.is_empty() {
            return Err(format!(
                "識別子 `{snake}` に空の区切りがあり WIT の kebab-case にできない"
            ));
        }
        let mut chars = part.chars();
        if !chars.next().is_some_and(|c| c.is_ascii_lowercase())
            || !chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        {
            return Err(format!(
                "識別子 `{snake}` は WIT の kebab-case にできない（英小文字・数字・_ だけを使う）"
            ));
        }
        parts.push(part);
    }
    let kebab = parts.join("-");
    if WIT_KEYWORDS.contains(&kebab.as_str()) {
        Ok(format!("%{kebab}"))
    } else {
        Ok(kebab)
    }
}

/// コアモジュールの線形メモリ操作だけを担う関数か（Canonical ABI で置き換わる）
fn is_linear_memory_helper(function: &Function) -> bool {
    if function.returns == "bytes_mut" || function.params.iter().any(|p| p.ty == "bytes_mut") {
        return true;
    }
    function.returns == "void"
        && function.params.len() == 1
        && function
            .params
            .first()
            .is_some_and(|param| param.ty == "buf")
}

/// 関数の先頭の `zm_` と（セッション所属なら）`session_` を除いて WIT 名を作る
fn function_wit_name(name: &str, in_session: bool) -> Result<String, String> {
    let base = name
        .strip_prefix("zm_")
        .ok_or_else(|| format!("関数 `{name}` は zm_ で始める必要がある"))?;
    let trimmed = if in_session {
        base.strip_prefix("session_").unwrap_or(base)
    } else {
        base
    };
    wit_ident(trimmed)
}

/// `schema/boundary.toml` の 1 関数を WIT の関数へ写す
fn lower_function(function: &Function) -> Result<(WitFunction, bool), String> {
    let name = &function.name;
    let session_out_count = function
        .params
        .iter()
        .filter(|p| p.ty == "session_out")
        .count();
    if session_out_count > 1 {
        return Err(format!("関数 `{name}`: session_out の引数が複数ある"));
    }

    let first_is_session = function
        .params
        .first()
        .is_some_and(|param| param.ty == "session");
    let (placement, start_index) = if session_out_count == 1 {
        if first_is_session {
            return Err(format!(
                "関数 `{name}`: session と session_out を同時に持てない"
            ));
        }
        if function.returns != "status" {
            return Err(format!(
                "関数 `{name}`: session_out を持つ関数の戻り値は status にする"
            ));
        }
        (Placement::SessionStatic, 0)
    } else if first_is_session {
        (Placement::SessionMethod, 1)
    } else {
        (Placement::Interface, 0)
    };

    let mut params = Vec::new();
    let mut has_buf_out = false;
    let mut index = start_index;
    while index < function.params.len() {
        let param = &function.params[index];
        match param.ty.as_str() {
            "session_out" => {
                index += 1;
            }
            "bytes" => {
                let expected_len = format!("{}_len", param.name);
                let next = function.params.get(index + 1);
                match next {
                    Some(len_param) if len_param.ty == "size" && len_param.name == expected_len => {
                        params.push(WitParam {
                            name: wit_ident(&param.name)?,
                            ty: "list<u8>".to_string(),
                            description: param.description.clone(),
                        });
                        index += 2;
                    }
                    _ => {
                        return Err(format!(
                            "関数 `{name}`: bytes 引数 `{}` の直後に size 引数 `{expected_len}` が要る",
                            param.name
                        ));
                    }
                }
            }
            "buf" => {
                if has_buf_out {
                    return Err(format!("関数 `{name}`: buf の出力引数が複数ある"));
                }
                if placement == Placement::SessionStatic {
                    return Err(format!(
                        "関数 `{name}`: session_out と buf を同時に持てない"
                    ));
                }
                if function.returns != "status" {
                    return Err(format!(
                        "関数 `{name}`: buf を出力する関数の戻り値は status にする"
                    ));
                }
                has_buf_out = true;
                index += 1;
            }
            "u32" => {
                params.push(WitParam {
                    name: wit_ident(&param.name)?,
                    ty: "u32".to_string(),
                    description: param.description.clone(),
                });
                index += 1;
            }
            "size" => {
                params.push(WitParam {
                    name: wit_ident(&param.name)?,
                    ty: "u64".to_string(),
                    description: param.description.clone(),
                });
                index += 1;
            }
            "status" => {
                params.push(WitParam {
                    name: wit_ident(&param.name)?,
                    ty: "status".to_string(),
                    description: param.description.clone(),
                });
                index += 1;
            }
            other => {
                return Err(format!(
                    "関数 `{name}`: 引数 `{}` の型 `{other}` は WIT に写せない",
                    param.name
                ));
            }
        }
    }

    let returns = if placement == Placement::SessionStatic {
        Some("result<session, status>".to_string())
    } else if has_buf_out {
        Some("reply".to_string())
    } else {
        match function.returns.as_str() {
            "void" => None,
            "u32" => Some("u32".to_string()),
            "size" => Some("u64".to_string()),
            "status" => Some("status".to_string()),
            other => {
                return Err(format!(
                    "関数 `{name}`: 戻り値の型 `{other}` は WIT に写せない"
                ));
            }
        }
    };

    let in_session = placement != Placement::Interface;
    let wit_name = function_wit_name(name, in_session)?;
    Ok((
        WitFunction {
            wit_name,
            placement,
            description: function.description.clone(),
            params,
            returns,
        },
        has_buf_out,
    ))
}

fn write_doc_comment(out: &mut String, indent: &str, function: &WitFunction) {
    let _ = writeln!(out, "{indent}/// {}", function.description);
    if !function.params.is_empty() {
        let _ = writeln!(out, "{indent}///");
        for param in &function.params {
            let _ = writeln!(out, "{indent}/// {}: {}", param.name, param.description);
        }
    }
}

fn write_signature(out: &mut String, indent: &str, function: &WitFunction) {
    let params = function
        .params
        .iter()
        .map(|param| format!("{}: {}", param.name, param.ty))
        .collect::<Vec<_>>()
        .join(", ");
    let prefix = match function.placement {
        Placement::SessionStatic => "static func",
        Placement::Interface | Placement::SessionMethod => "func",
    };
    match &function.returns {
        Some(ret) => {
            let _ = writeln!(
                out,
                "{indent}{}: {prefix}({params}) -> {ret};",
                function.wit_name
            );
        }
        None => {
            let _ = writeln!(out, "{indent}{}: {prefix}({params});", function.wit_name);
        }
    }
}

/// `wit/zumen.wit` の中身を作り、生成結果を内蔵パーサーと契約検査で確かめる
pub fn render(boundary: &Boundary) -> Result<String, String> {
    if boundary.versions.abi == 0 || boundary.versions.schema_major == 0 {
        return Err("WIT の生成: バージョンは 1 から数える".to_string());
    }
    if boundary.status.is_empty() {
        return Err("WIT の生成: 状態コードが空".to_string());
    }

    let mut status_cases = Vec::with_capacity(boundary.status.len());
    for (index, status) in boundary.status.iter().enumerate() {
        let expected =
            i32::try_from(index).map_err(|_| "WIT の生成: 状態コードが多すぎる".to_string())?;
        if status.value != expected {
            return Err(format!(
                "WIT の生成: 状態 `{}` の値 {} が並び順の識別値 {expected} と合わない",
                status.name, status.value
            ));
        }
        status_cases.push((wit_ident(&status.name)?, status.description.as_str()));
    }

    let mut native_only = Vec::new();
    let mut memory_helpers = Vec::new();
    let mut interface_funcs = Vec::new();
    let mut session_funcs = Vec::new();
    let mut uses_reply = false;
    let mut interface_names = BTreeSet::new();
    let mut session_names = BTreeSet::new();

    for function in &boundary.functions {
        if !boundary::has_target(function, "wasm") {
            native_only.push(function.name.as_str());
            continue;
        }
        if is_linear_memory_helper(function) {
            memory_helpers.push(function.name.as_str());
            continue;
        }
        let (lowered, needs_reply) = lower_function(function)?;
        uses_reply |= needs_reply;
        match lowered.placement {
            Placement::Interface => {
                if !interface_names.insert(lowered.wit_name.clone()) {
                    return Err(format!(
                        "WIT の生成: インターフェース関数 `{}` が重なっている",
                        lowered.wit_name
                    ));
                }
                interface_funcs.push(lowered);
            }
            Placement::SessionStatic | Placement::SessionMethod => {
                if !session_names.insert(lowered.wit_name.clone()) {
                    return Err(format!(
                        "WIT の生成: session のメソッド `{}` が重なっている",
                        lowered.wit_name
                    ));
                }
                session_funcs.push(lowered);
            }
        }
    }

    let mut out = String::new();
    out.push_str("// 生成したファイル。手で直さない。\n");
    out.push_str("// 元は schema/boundary.toml で、`cargo xtask codegen` で作り直す。\n");
    out.push_str("//\n");
    out.push_str(
        "// zumen の API（WebAssembly Component Model の WIT 定義、決定 0011・0012・#948）。\n",
    );
    out.push_str("//\n");
    out.push_str(
        "// - 外部の WIT パッケージ（wit/deps）と WASI への import を持たない自己完結の定義\n",
    );
    let _ = writeln!(
        out,
        "// - ABI のメジャーバージョン: {}（スキーマのメジャーバージョン: {}）",
        boundary.versions.abi, boundary.versions.schema_major
    );
    out.push_str(
        "// - 要求 JSON・入力名・設定も list<u8> で受け渡し、不正な UTF-8 を含む適合テストと決定性を保つ\n",
    );
    if !memory_helpers.is_empty() {
        let _ = writeln!(
            out,
            "// - コアモジュール専用のメモリ管理関数（{}）は Canonical ABI に置き換える",
            memory_helpers.join("・")
        );
    }
    if !native_only.is_empty() {
        let _ = writeln!(
            out,
            "// - ネイティブ専用の関数（{}）は対象外とする",
            native_only.join("・")
        );
    }
    out.push('\n');

    let _ = writeln!(
        out,
        "package {PACKAGE_NAMESPACE}:{PACKAGE_NAME}@{}.0.0;\n",
        boundary.versions.abi
    );

    out.push_str("/// API の型と関数（schema/boundary.toml から生成）\n");
    let _ = writeln!(out, "interface {INTERFACE_NAME} {{");

    out.push_str("    /// 状態コード。理由は応答の診断で返す\n");
    out.push_str("    enum status {\n");
    for (case_name, description) in &status_cases {
        let _ = writeln!(out, "        /// {description}");
        let _ = writeln!(out, "        {case_name},");
    }
    out.push_str("    }\n");

    if uses_reply {
        out.push('\n');
        out.push_str("    /// 状態コードと、コアが返したバイト列の組\n");
        out.push_str("    record reply {\n");
        out.push_str("        /// 状態コード\n");
        out.push_str("        status: status,\n");
        out.push_str("        /// コアが返したバイト列。応答や結果を書かない状態では none\n");
        out.push_str("        data: option<list<u8>>,\n");
        out.push_str("    }\n");
    }

    for function in &interface_funcs {
        out.push('\n');
        write_doc_comment(&mut out, "    ", function);
        write_signature(&mut out, "    ", function);
    }

    if !session_funcs.is_empty() {
        out.push('\n');
        out.push_str("    /// セッション。中身はコアだけが知る\n");
        out.push_str("    resource session {\n");
        for (idx, function) in session_funcs.iter().enumerate() {
            if idx > 0 {
                out.push('\n');
            }
            write_doc_comment(&mut out, "        ", function);
            write_signature(&mut out, "        ", function);
        }
        out.push_str("    }\n");
    }

    out.push_str("}\n\n");
    out.push_str(
        "/// import を持たず、API だけを export する世界（全体版と分割モジュールで共通）\n",
    );
    let _ = writeln!(out, "world {WORLD_NAME} {{");
    let _ = writeln!(out, "    export {INTERFACE_NAME};");
    out.push_str("}\n");

    validate_wit(&out, boundary)?;
    Ok(out)
}

// ── WIT の字句解析・構文解析・構造契約検査 ──

#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
    Ident(String),
    Version(String),
    Colon,
    Semicolon,
    Comma,
    At,
    Arrow,
    LBrace,
    RBrace,
    LParen,
    RParen,
    LAngle,
    RAngle,
}

#[derive(Debug, PartialEq, Eq)]
struct ParsedWit {
    package_namespace: String,
    package_name: String,
    package_version: String,
    interfaces: Vec<ParsedInterface>,
    worlds: Vec<ParsedWorld>,
}

#[derive(Debug, PartialEq, Eq)]
struct ParsedInterface {
    name: String,
    enums: Vec<(String, Vec<String>)>,
    records: Vec<(String, Vec<(String, String)>)>,
    funcs: Vec<ParsedFunc>,
    resources: Vec<ParsedResource>,
    uses: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct ParsedResource {
    name: String,
    funcs: Vec<ParsedFunc>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ParsedFunc {
    name: String,
    is_static: bool,
    params: Vec<(String, String)>,
    returns: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct ParsedWorld {
    name: String,
    imports: Vec<String>,
    exports: Vec<String>,
}

fn tokenize_wit(source: &str) -> Result<Vec<Token>, String> {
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
                tokens.push(Token::Colon);
                i += 1;
            }
            b';' => {
                tokens.push(Token::Semicolon);
                i += 1;
            }
            b',' => {
                tokens.push(Token::Comma);
                i += 1;
            }
            b'@' => {
                tokens.push(Token::At);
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
                tokens.push(Token::Version(version.to_string()));
            }
            b'-' if bytes.get(i + 1) == Some(&b'>') => {
                tokens.push(Token::Arrow);
                i += 2;
            }
            b'{' => {
                tokens.push(Token::LBrace);
                i += 1;
            }
            b'}' => {
                tokens.push(Token::RBrace);
                i += 1;
            }
            b'(' => {
                tokens.push(Token::LParen);
                i += 1;
            }
            b')' => {
                tokens.push(Token::RParen);
                i += 1;
            }
            b'<' => {
                tokens.push(Token::LAngle);
                i += 1;
            }
            b'>' => {
                tokens.push(Token::RAngle);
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
                tokens.push(Token::Ident(ident.to_string()));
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

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Result<Token, String> {
        let token = self
            .tokens
            .get(self.pos)
            .cloned()
            .ok_or_else(|| "WIT が途中で終わった".to_string())?;
        self.pos += 1;
        Ok(token)
    }

    fn expect(&mut self, expected: &Token) -> Result<(), String> {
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
            Token::Ident(ident) if ident == keyword => Ok(()),
            other => Err(format!(
                "WIT の構文: `{keyword}` を期待したが {other:?} だった"
            )),
        }
    }

    fn expect_ident(&mut self) -> Result<String, String> {
        match self.next()? {
            Token::Ident(ident) => Ok(ident),
            other => Err(format!("WIT の構文: 識別子を期待したが {other:?} だった")),
        }
    }

    fn parse_document(&mut self) -> Result<ParsedWit, String> {
        self.expect_keyword("package")?;
        let package_namespace = self.expect_ident()?;
        self.expect(&Token::Colon)?;
        let package_name = self.expect_ident()?;
        self.expect(&Token::At)?;
        let package_version = match self.next()? {
            Token::Version(v) => v,
            other => {
                return Err(format!(
                    "WIT の構文: パッケージのバージョンを期待したが {other:?} だった"
                ));
            }
        };
        self.expect(&Token::Semicolon)?;

        let mut interfaces = Vec::new();
        let mut worlds = Vec::new();
        while let Some(token) = self.peek() {
            match token {
                Token::Ident(kw) if kw == "interface" => {
                    interfaces.push(self.parse_interface()?);
                }
                Token::Ident(kw) if kw == "world" => {
                    worlds.push(self.parse_world()?);
                }
                other => {
                    return Err(format!(
                        "WIT の構文: interface か world を期待したが {other:?} だった"
                    ));
                }
            }
        }
        Ok(ParsedWit {
            package_namespace,
            package_name,
            package_version,
            interfaces,
            worlds,
        })
    }

    fn parse_interface(&mut self) -> Result<ParsedInterface, String> {
        self.expect_keyword("interface")?;
        let name = self.expect_ident()?;
        self.expect(&Token::LBrace)?;
        let mut enums = Vec::new();
        let mut records = Vec::new();
        let mut funcs = Vec::new();
        let mut resources = Vec::new();
        let mut uses = Vec::new();

        while self.peek() != Some(&Token::RBrace) {
            match self.peek() {
                Some(Token::Ident(kw)) if kw == "enum" => {
                    enums.push(self.parse_enum()?);
                }
                Some(Token::Ident(kw)) if kw == "record" => {
                    records.push(self.parse_record()?);
                }
                Some(Token::Ident(kw)) if kw == "resource" => {
                    resources.push(self.parse_resource()?);
                }
                Some(Token::Ident(kw)) if kw == "use" => {
                    self.next()?;
                    let target = self.expect_ident()?;
                    uses.push(target);
                    while self.peek() != Some(&Token::Semicolon) {
                        self.next()?;
                    }
                    self.expect(&Token::Semicolon)?;
                }
                Some(Token::Ident(_)) => {
                    funcs.push(self.parse_func(false)?);
                }
                other => {
                    return Err(format!(
                        "WIT の interface `{name}` に予期しないトークン {other:?}"
                    ));
                }
            }
        }
        self.expect(&Token::RBrace)?;
        Ok(ParsedInterface {
            name,
            enums,
            records,
            funcs,
            resources,
            uses,
        })
    }

    fn parse_enum(&mut self) -> Result<(String, Vec<String>), String> {
        self.expect_keyword("enum")?;
        let name = self.expect_ident()?;
        self.expect(&Token::LBrace)?;
        let mut cases = Vec::new();
        while self.peek() != Some(&Token::RBrace) {
            cases.push(self.expect_ident()?);
            if self.peek() == Some(&Token::Comma) {
                self.next()?;
            } else {
                break;
            }
        }
        self.expect(&Token::RBrace)?;
        if cases.is_empty() {
            return Err(format!("WIT の enum `{name}` に列挙値がない"));
        }
        Ok((name, cases))
    }

    fn parse_record(&mut self) -> Result<(String, Vec<(String, String)>), String> {
        self.expect_keyword("record")?;
        let name = self.expect_ident()?;
        self.expect(&Token::LBrace)?;
        let mut fields = Vec::new();
        while self.peek() != Some(&Token::RBrace) {
            let field = self.expect_ident()?;
            self.expect(&Token::Colon)?;
            let ty = self.parse_type()?;
            fields.push((field, ty));
            if self.peek() == Some(&Token::Comma) {
                self.next()?;
            } else {
                break;
            }
        }
        self.expect(&Token::RBrace)?;
        if fields.is_empty() {
            return Err(format!("WIT の record `{name}` にフィールドがない"));
        }
        Ok((name, fields))
    }

    fn parse_resource(&mut self) -> Result<ParsedResource, String> {
        self.expect_keyword("resource")?;
        let name = self.expect_ident()?;
        self.expect(&Token::LBrace)?;
        let mut funcs = Vec::new();
        while self.peek() != Some(&Token::RBrace) {
            funcs.push(self.parse_func(true)?);
        }
        self.expect(&Token::RBrace)?;
        Ok(ParsedResource { name, funcs })
    }

    fn parse_func(&mut self, allow_static: bool) -> Result<ParsedFunc, String> {
        let name = self.expect_ident()?;
        self.expect(&Token::Colon)?;
        let is_static = match self.peek() {
            Some(Token::Ident(kw)) if kw == "static" => {
                if !allow_static {
                    return Err(format!(
                        "WIT の関数 `{name}`: resource の外で static は使えない"
                    ));
                }
                self.next()?;
                true
            }
            _ => false,
        };
        self.expect_keyword("func")?;
        self.expect(&Token::LParen)?;
        let mut params = Vec::new();
        while self.peek() != Some(&Token::RParen) {
            let param_name = self.expect_ident()?;
            self.expect(&Token::Colon)?;
            let param_ty = self.parse_type()?;
            params.push((param_name, param_ty));
            if self.peek() == Some(&Token::Comma) {
                self.next()?;
            } else {
                break;
            }
        }
        self.expect(&Token::RParen)?;
        let returns = if self.peek() == Some(&Token::Arrow) {
            self.next()?;
            Some(self.parse_type()?)
        } else {
            None
        };
        self.expect(&Token::Semicolon)?;
        Ok(ParsedFunc {
            name,
            is_static,
            params,
            returns,
        })
    }

    fn parse_type(&mut self) -> Result<String, String> {
        let head = self.expect_ident()?;
        match head.as_str() {
            "list" | "option" | "own" | "borrow" => {
                self.expect(&Token::LAngle)?;
                let inner = self.parse_type()?;
                self.expect(&Token::RAngle)?;
                Ok(format!("{head}<{inner}>"))
            }
            "result" => {
                if self.peek() == Some(&Token::LAngle) {
                    self.next()?;
                    let ok = self.parse_type()?;
                    let ty = if self.peek() == Some(&Token::Comma) {
                        self.next()?;
                        let err = self.parse_type()?;
                        format!("result<{ok}, {err}>")
                    } else {
                        format!("result<{ok}>")
                    };
                    self.expect(&Token::RAngle)?;
                    Ok(ty)
                } else {
                    Ok("result".to_string())
                }
            }
            "tuple" => {
                self.expect(&Token::LAngle)?;
                let mut items = Vec::new();
                while self.peek() != Some(&Token::RAngle) {
                    items.push(self.parse_type()?);
                    if self.peek() == Some(&Token::Comma) {
                        self.next()?;
                    } else {
                        break;
                    }
                }
                self.expect(&Token::RAngle)?;
                Ok(format!("tuple<{}>", items.join(", ")))
            }
            _ => Ok(head),
        }
    }

    fn parse_world(&mut self) -> Result<ParsedWorld, String> {
        self.expect_keyword("world")?;
        let name = self.expect_ident()?;
        self.expect(&Token::LBrace)?;
        let mut imports = Vec::new();
        let mut exports = Vec::new();
        while self.peek() != Some(&Token::RBrace) {
            match self.next()? {
                Token::Ident(kw) if kw == "import" => {
                    imports.push(self.expect_ident()?);
                    self.expect(&Token::Semicolon)?;
                }
                Token::Ident(kw) if kw == "export" => {
                    exports.push(self.expect_ident()?);
                    self.expect(&Token::Semicolon)?;
                }
                other => {
                    return Err(format!(
                        "WIT の world `{name}` に予期しないトークン {other:?}"
                    ));
                }
            }
        }
        self.expect(&Token::RBrace)?;
        Ok(ParsedWorld {
            name,
            imports,
            exports,
        })
    }
}

/// WIT ソースの構文と、`schema/boundary.toml` との構造契約を確かめる
pub fn validate_wit(source: &str, boundary: &Boundary) -> Result<(), String> {
    // Doc コメント（///）が直後の要素に付いていることを確かめる（空行のあとに孤立しない）
    let mut prev_doc = false;
    for (line_no, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("///") {
            prev_doc = true;
        } else if prev_doc {
            if trimmed.is_empty() || trimmed.starts_with("package ") {
                return Err(format!(
                    "WIT の {} 行目: doc コメント `///` の直後に要素がない",
                    line_no + 1
                ));
            }
            prev_doc = false;
        }
    }

    let tokens = tokenize_wit(source)?;
    let mut parser = Parser { tokens, pos: 0 };
    let parsed = parser.parse_document()?;

    let expected_version = format!("{}.0.0", boundary.versions.abi);
    if parsed.package_namespace != PACKAGE_NAMESPACE
        || parsed.package_name != PACKAGE_NAME
        || parsed.package_version != expected_version
    {
        return Err(format!(
            "WIT のパッケージ宣言が {}:{}@{}（期待は {PACKAGE_NAMESPACE}:{PACKAGE_NAME}@{expected_version}）",
            parsed.package_namespace, parsed.package_name, parsed.package_version
        ));
    }

    if parsed.interfaces.len() != 1 || parsed.interfaces[0].name != INTERFACE_NAME {
        return Err(format!(
            "WIT は 1 つの interface `{INTERFACE_NAME}` を持つ必要がある"
        ));
    }
    let interface = &parsed.interfaces[0];
    if !interface.uses.is_empty() {
        return Err("WIT の interface は外部の use を持たない自己完結の定義にする".to_string());
    }

    let expected_statuses: Vec<String> = boundary
        .status
        .iter()
        .map(|s| wit_ident(&s.name))
        .collect::<Result<_, _>>()?;
    let actual_statuses = interface
        .enums
        .iter()
        .find(|(name, _)| name == "status")
        .map(|(_, cases)| cases.clone())
        .ok_or("WIT に `enum status` がない")?;
    if actual_statuses != expected_statuses {
        return Err(format!(
            "WIT の `enum status` が合わない: {actual_statuses:?}（期待は {expected_statuses:?}）"
        ));
    }

    let mut expected_interface_funcs = Vec::new();
    let mut expected_session_funcs = Vec::new();
    let mut expects_reply = false;
    for function in &boundary.functions {
        if !boundary::has_target(function, "wasm") || is_linear_memory_helper(function) {
            continue;
        }
        let (lowered, needs_reply) = lower_function(function)?;
        expects_reply |= needs_reply;
        let expected = ParsedFunc {
            name: lowered.wit_name,
            is_static: lowered.placement == Placement::SessionStatic,
            params: lowered.params.into_iter().map(|p| (p.name, p.ty)).collect(),
            returns: lowered.returns,
        };
        if lowered.placement == Placement::Interface {
            expected_interface_funcs.push(expected);
        } else {
            expected_session_funcs.push(expected);
        }
    }

    if expects_reply && !interface.records.iter().any(|(name, _)| name == "reply") {
        return Err("WIT に `record reply` がない".to_string());
    }
    if interface.funcs != expected_interface_funcs {
        return Err(format!(
            "WIT のインターフェース関数が合わない: {:?}（期待は {expected_interface_funcs:?}）",
            interface.funcs
        ));
    }
    let actual_session_funcs = interface
        .resources
        .iter()
        .find(|r| r.name == "session")
        .map(|r| r.funcs.clone())
        .unwrap_or_default();
    if actual_session_funcs != expected_session_funcs {
        return Err(format!(
            "WIT の session リソースのメソッドが合わない: {actual_session_funcs:?}（期待は {expected_session_funcs:?}）"
        ));
    }

    if parsed.worlds.len() != 1 || parsed.worlds[0].name != WORLD_NAME {
        return Err(format!(
            "WIT は 1 つの world `{WORLD_NAME}` を持つ必要がある"
        ));
    }
    let world = &parsed.worlds[0];
    if !world.imports.is_empty() {
        return Err(format!(
            "WIT の world `{WORLD_NAME}` は import を持たない（検出: {:?}）",
            world.imports
        ));
    }
    if world.exports != [INTERFACE_NAME] {
        return Err(format!(
            "WIT の world `{WORLD_NAME}` の export が合わない: {:?}",
            world.exports
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    fn load_repo_boundary() -> Boundary {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let source = fs::read_to_string(root.join("schema/boundary.toml")).unwrap();
        toml::from_str(&source).unwrap()
    }

    #[test]
    fn renders_and_validates_repository_boundary() {
        let boundary = load_repo_boundary();
        let wit = render(&boundary).unwrap();

        assert!(wit.contains("package zumen:abi@1.0.0;"));
        assert!(wit.contains("interface boundary {"));
        assert!(wit.contains("enum status {"));
        assert!(wit.contains("record reply {"));
        assert!(wit.contains("abi-version: func() -> u32;"));
        assert!(wit.contains("resource session {"));
        assert!(wit.contains("new: static func(options: list<u8>) -> result<session, status>;"));
        assert!(wit.contains("push: func(name: list<u8>, data: list<u8>) -> status;"));
        assert!(wit.contains("call: func(request: list<u8>) -> reply;"));
        assert!(wit.contains("take: func(blob: u32) -> reply;"));
        assert!(wit.contains("cancel: func();"));
        assert!(wit.contains("close: func();"));
        assert!(wit.contains("world zumen {\n    export boundary;\n}"));

        // コアモジュール専用のメモリ管理関数とネイティブ専用の関数は WIT の関数宣言に出さない
        assert!(!wit.contains("alloc: func"));
        assert!(!wit.contains("dealloc: func"));
        assert!(!wit.contains("free: func"));
        assert!(!wit.contains("push-owned: func"));
        assert!(!wit.contains("take-arrow: func"));
        // 自己完結（外部 import・use なし）
        assert!(!wit.contains("\n    import "));
        assert!(!wit.contains("\n    use "));

        validate_wit(&wit, &boundary).unwrap();
    }

    #[test]
    fn automatically_tracks_future_boundary_functions() {
        let mut boundary = load_repo_boundary();
        boundary.functions.push(Function {
            name: "zm_schema_minor".to_string(),
            returns: "u32".to_string(),
            description: "スキーマのマイナーバージョンを返す".to_string(),
            params: vec![],
            targets: vec!["native".to_string(), "wasm".to_string()],
        });
        boundary.functions.push(Function {
            name: "zm_inspect_chunk".to_string(),
            returns: "status".to_string(),
            description: "チャンクを調べる".to_string(),
            params: vec![
                boundary::Param {
                    name: "session".to_string(),
                    ty: "session".to_string(),
                    description: "セッション".to_string(),
                },
                boundary::Param {
                    name: "payload".to_string(),
                    ty: "bytes".to_string(),
                    description: "入力バイト列".to_string(),
                },
                boundary::Param {
                    name: "payload_len".to_string(),
                    ty: "size".to_string(),
                    description: "入力バイト数".to_string(),
                },
                boundary::Param {
                    name: "offset".to_string(),
                    ty: "size".to_string(),
                    description: "開始位置".to_string(),
                },
                boundary::Param {
                    name: "out".to_string(),
                    ty: "buf".to_string(),
                    description: "結果".to_string(),
                },
            ],
            targets: vec!["native".to_string(), "wasm".to_string()],
        });
        // ネイティブ専用の関数は WIT へ混ぜない
        boundary.functions.push(Function {
            name: "zm_native_only".to_string(),
            returns: "u32".to_string(),
            description: "ネイティブ専用".to_string(),
            params: vec![],
            targets: vec!["native".to_string()],
        });

        let wit = render(&boundary).unwrap();
        assert!(wit.contains("schema-minor: func() -> u32;"));
        assert!(wit.contains("inspect-chunk: func(payload: list<u8>, offset: u64) -> reply;"));
        assert!(!wit.contains("native-only"));
        validate_wit(&wit, &boundary).unwrap();
    }

    #[test]
    fn escapes_wit_keywords_in_identifiers() {
        assert_eq!(wit_ident("type").unwrap(), "%type");
        assert_eq!(wit_ident("result").unwrap(), "%result");
        assert_eq!(wit_ident("abi_version").unwrap(), "abi-version");
        assert!(wit_ident("BadName").is_err());
        assert!(wit_ident("a__b").is_err());
    }

    #[test]
    fn rejects_non_contiguous_status_values() {
        let mut boundary = load_repo_boundary();
        boundary.status[1].value = 9;
        let err = render(&boundary).unwrap_err();
        assert!(err.contains("識別値"));
    }

    #[test]
    fn rejects_unpaired_bytes_parameter() {
        let mut boundary = load_repo_boundary();
        boundary.functions.push(Function {
            name: "zm_bad_bytes".to_string(),
            returns: "status".to_string(),
            description: "長さ引数がない".to_string(),
            params: vec![boundary::Param {
                name: "raw".to_string(),
                ty: "bytes".to_string(),
                description: "バイト列".to_string(),
            }],
            targets: vec!["wasm".to_string()],
        });
        let err = render(&boundary).unwrap_err();
        assert!(err.contains("raw_len"));
    }

    #[test]
    fn validator_rejects_imports_and_syntax_errors() {
        let boundary = load_repo_boundary();
        let wit = render(&boundary).unwrap();
        let with_import = wit.replace(
            "    export boundary;",
            "    import clocks;\n    export boundary;",
        );
        assert!(validate_wit(&with_import, &boundary).is_err());

        let broken = wit.replace("export boundary;", "export boundary");
        assert!(validate_wit(&broken, &boundary).is_err());
    }
}
