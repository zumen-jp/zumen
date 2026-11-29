//! zumen の CLI（決定 0013・0197）。crates.io の zumen-cli で配る（決定 0205）。
//!
//! コアを同じプロセスで動かし、API と同じ要求と応答（`schema/messages.json`）を運ぶ。応答は書き換えない。
//!
//! - `zumen call`: 要求の JSON をそのまま渡す
//! - `zumen <op> [ファイル]`: よく使う op の短い形。ファイルを入力にして open し、その文書で op を呼ぶ
//! - `zumen serve --stdio`: API の関数を、標準入出力の JSON-RPC で出す（`serve.rs`）
//! - `zumen live --stdio`: 文書エンジンを保持し、バイナリで編集と表示を運ぶ（`live.rs`）
//! - `zumen serve --http`: 同じ JSON-RPC を HTTP で受ける（`http.rs`）
//! - `zumen mcp`: MCP のサーバー（標準入出力と `--http`。`mcp.rs`）
//! - `zumen scene-info`: シーンの blob のセクションを要約する（`scene.rs`）
//!
//! 実行ファイルの `zumen` は [`run`] を呼ぶだけ。
//!
//! # 安定性と互換方針
//!
//! この crate は公開安定 CLI の 1 つで、Rust SemVer に従い 1.x 系で後方互換を保つ。

mod host;
#[cfg(feature = "http")]
mod http;
mod live;
#[cfg(feature = "mcp")]
mod mcp;
mod rpc;
mod scene;
mod serve;

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use zumen_abi1::Status;
use zumen_base::CancelToken;
use zumen_json::{Value, Writer};

use crate::host::{Host, blobs, str_field};

fn usage() -> String {
    let mut text = String::from(
        "使い方:\n\
  zumen call [--input 名前=ファイル]... [--options 設定の JSON] [--blobs フォルダー] <要求の JSON のファイル | ->\n\
  zumen <op> [ファイル] [--フィールド 値]... [--blobs フォルダー]\n\
  zumen serve --stdio\n\
  zumen live --stdio\n",
    );
    #[cfg(feature = "http")]
    text.push_str("  zumen serve --http [--listen アドレス:ポート]\n");
    #[cfg(feature = "mcp")]
    text.push_str("  zumen mcp [--stdio] [--root フォルダー]\n");
    #[cfg(all(feature = "mcp", feature = "http"))]
    text.push_str("  zumen mcp --http [--listen アドレス:ポート] [--root フォルダー]\n");
    text.push_str(
        "  zumen scene-info <シーンの blob のファイル | ->\n\
  zumen --version\n\n\
live --stdio はバイナリの文書 IPC、それ以外は応答の JSON を標準出力に書く。\n\
終了コードは API の状態（0 ok・1 failed・2 invalid・3 busy・4 panicked）で、\n\
引数とファイルの誤りは 64。\n\
<op> の短い形は、ファイルを入力にして open し、その文書を doc に入れて op を呼ぶ。open と capabilities は\n\
それだけを呼ぶ。--フィールド の値は JSON として読み、読めなければ文字列にする。v は 1 にする。\n\
--blobs を書くと、応答の blobs を <フォルダー>/<id>.<kind> に書き出す。\n",
    );
    #[cfg(all(feature = "http", feature = "mcp"))]
    text.push_str(
        "serve --http は既定で 127.0.0.1:24180、mcp --http は 127.0.0.1:24181 で待ち受け、アドレスを 1 行目に書く。\n",
    );
    #[cfg(all(feature = "http", not(feature = "mcp")))]
    text.push_str("serve --http は既定で 127.0.0.1:24180 で待ち受け、アドレスを 1 行目に書く。\n");
    text.push_str(
        "scene-info は、scene の op が返すシーンの blob の、セクションごとの行の数を JSON で書く。",
    );
    text
}

/// 引数とファイルの誤り
const USAGE_ERROR: u8 = 64;

/// CLI を動かす。引数は、プロセスの引数から取る。
///
/// プラグインのリポジトリは、[`zumen_abi1::install`] でプラグインを登録してから呼び、「コアとプラグイン」の CLI を
/// 作る（決定 0017・0243）
pub fn run() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match dispatch(&args) {
        Ok(code) => ExitCode::from(code),
        Err(problem) => {
            let _ = writeln!(io::stderr(), "{problem}");
            ExitCode::from(USAGE_ERROR)
        }
    }
}

fn dispatch(args: &[String]) -> Result<u8, String> {
    let Some((command, rest)) = args.split_first() else {
        return Err(usage());
    };
    match command.as_str() {
        "--version" | "version" => {
            write_out(format!("zumen {}\n", env!("CARGO_PKG_VERSION")).as_bytes())?;
            Ok(0)
        }
        "--help" | "help" | "-h" => {
            write_out(format!("{}\n", usage()).as_bytes())?;
            Ok(0)
        }
        "serve" => match rest {
            [flag] if flag == "--stdio" => {
                rpc::serve(serve::Serve::new());
                Ok(0)
            }
            #[cfg(feature = "http")]
            [flag] if flag == "--http" => {
                http::serve(http::DEFAULT_LISTEN, http::Limits::default())?;
                Ok(0)
            }
            #[cfg(feature = "http")]
            [flag, listen, address] if flag == "--http" && listen == "--listen" => {
                http::serve(address, http::Limits::default())?;
                Ok(0)
            }
            #[cfg(not(feature = "http"))]
            [flag, ..] if flag == "--http" => Err(
                "この実行ファイルは http 機能なしでビルドされているため、serve --http は使えない"
                    .to_string(),
            ),
            _ => Err(usage()),
        },
        "live" => match rest {
            [flag] if flag == "--stdio" => {
                live::serve()?;
                Ok(0)
            }
            _ => Err(usage()),
        },
        #[cfg(feature = "mcp")]
        "mcp" => {
            let parsed = parse_mcp_args(rest)?;
            let root = match parsed.root {
                Some(root) => {
                    Some(fs::canonicalize(&root).map_err(|e| format!("{root} を開けない: {e}"))?)
                }
                None => None,
            };
            #[cfg(feature = "http")]
            if let Some(listen) = parsed.http_listen {
                mcp::http::serve(&listen, root, http::Limits::default())?;
                return Ok(0);
            }
            #[cfg(not(feature = "http"))]
            if parsed.http_listen.is_some() {
                return Err(
                    "この実行ファイルは http 機能なしでビルドされているため、mcp --http は使えない"
                        .to_string(),
                );
            }
            rpc::serve(mcp::Mcp::new(root, mcp::Limits::default()));
            Ok(0)
        }
        #[cfg(not(feature = "mcp"))]
        "mcp" => {
            Err("この実行ファイルは mcp 機能なしでビルドされているため、mcp は使えない".to_string())
        }
        "call" => call(rest),
        "scene-info" => match rest {
            [path] => {
                let mut summary = scene::summary(&read_file(path)?)?;
                summary.push(b'\n');
                write_out(&summary)?;
                Ok(0)
            }
            _ => Err(usage()),
        },
        op if !op.starts_with('-') => short(op, rest),
        _ => Err(usage()),
    }
}

#[cfg(feature = "mcp")]
#[derive(Debug, PartialEq, Eq)]
struct McpArgs {
    http_listen: Option<String>,
    root: Option<String>,
}

#[cfg(feature = "mcp")]
fn parse_mcp_args(args: &[String]) -> Result<McpArgs, String> {
    #[cfg(feature = "http")]
    const DEFAULT_MCP_HTTP_LISTEN: &str = mcp::http::DEFAULT_LISTEN;
    #[cfg(not(feature = "http"))]
    const DEFAULT_MCP_HTTP_LISTEN: &str = "127.0.0.1:24181";

    let mut stdio = false;
    let mut http = false;
    let mut listen: Option<String> = None;
    let mut root: Option<String> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--stdio" => {
                if stdio || http {
                    return Err(usage());
                }
                stdio = true;
            }
            "--http" => {
                if http || stdio {
                    return Err(usage());
                }
                http = true;
            }
            "--listen" => {
                if listen.is_some() {
                    return Err(usage());
                }
                listen = Some(flag_value(&mut iter, arg)?.clone());
            }
            "--root" => {
                if root.is_some() {
                    return Err(usage());
                }
                root = Some(flag_value(&mut iter, arg)?.clone());
            }
            _ => return Err(usage()),
        }
    }
    if !http && listen.is_some() {
        return Err(usage());
    }
    Ok(McpArgs {
        http_listen: http.then(|| listen.unwrap_or_else(|| DEFAULT_MCP_HTTP_LISTEN.to_string())),
        root,
    })
}

fn write_out(bytes: &[u8]) -> Result<(), String> {
    let mut out = io::stdout().lock();
    out.write_all(bytes)
        .and_then(|()| out.flush())
        .map_err(|e| format!("標準出力に書けない: {e}"))
}

/// `--名前 値` を読む。値がなければ誤り
fn flag_value<'a>(
    args: &mut impl Iterator<Item = &'a String>,
    flag: &str,
) -> Result<&'a String, String> {
    args.next()
        .ok_or(format!("{flag} の値がない\n\n{}", usage()))
}

fn read_file(path: &str) -> Result<Vec<u8>, String> {
    if path == "-" {
        let mut bytes = Vec::new();
        io::stdin()
            .read_to_end(&mut bytes)
            .map_err(|e| format!("標準入力を読めない: {e}"))?;
        return Ok(bytes);
    }
    fs::read(path).map_err(|e| format!("{path} を読めない: {e}"))
}

/// 応答を書き、blobs を書き出し、状態を終了コードにする
fn finish(
    host: &mut Host,
    status: Status,
    response: Option<&[u8]>,
    dir: Option<&Path>,
) -> Result<u8, String> {
    if let Some(response) = response {
        let mut line = response.to_vec();
        line.push(b'\n');
        write_out(&line)?;
        if let Some(dir) = dir {
            fs::create_dir_all(dir).map_err(|e| format!("{} を作れない: {e}", dir.display()))?;
            for (id, kind) in blobs(response) {
                let Some(data) = host.take(id) else { continue };
                let path = dir.join(format!("{id}.{kind}"));
                fs::write(&path, data)
                    .map_err(|e| format!("{} に書けない: {e}", path.display()))?;
            }
        }
    }
    u8::try_from(status.code()).map_err(|_| "状態の値が範囲の外".to_string())
}

fn push(host: &mut Host, name: &str, path: &str) -> Result<(), String> {
    let data = read_file(path)?;
    match host.push(name.as_bytes(), &data) {
        Status::Ok => Ok(()),
        status => Err(format!(
            "入力の名前 {name} を使えない（{}）。/ で区切った相対の名前にする",
            status.name()
        )),
    }
}

fn call(args: &[String]) -> Result<u8, String> {
    let mut inputs = Vec::new();
    let mut options = Vec::new();
    let mut dir = None;
    let mut request = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--input" => {
                let value = flag_value(&mut args, arg)?;
                let (name, path) = value
                    .split_once('=')
                    .ok_or(format!("--input は 名前=ファイル にする: {value}"))?;
                inputs.push((name.to_string(), path.to_string()));
            }
            "--options" => options = flag_value(&mut args, arg)?.as_bytes().to_vec(),
            "--blobs" => dir = Some(PathBuf::from(flag_value(&mut args, arg)?)),
            path if request.is_none() && (path == "-" || !path.starts_with('-')) => {
                request = Some(path.to_string());
            }
            _ => return Err(usage()),
        }
    }
    let request = read_file(&request.ok_or_else(usage)?)?;
    let mut host = match Host::new(&options) {
        Ok(host) => host,
        Err(status) => return Err(format!("--options を使えない（{}）", status.name())),
    };
    for (name, path) in &inputs {
        push(&mut host, name, path)?;
    }
    let answer = host.call(&request, &CancelToken::new());
    finish(
        &mut host,
        answer.status,
        answer.response.as_deref(),
        dir.as_deref(),
    )
}

/// `--フィールド` の値。JSON として読めなければ文字列
fn flag_json(text: &str) -> Value {
    zumen_json::parse(text.as_bytes()).unwrap_or_else(|_| Value::String(text.to_string()))
}

fn request(op: &str, fields: &[(&str, Value)]) -> Vec<u8> {
    let mut out = Writer::new();
    out.begin_object();
    out.key("v");
    out.uint(1);
    out.key("op");
    out.string(op);
    for (key, value) in fields {
        out.key(key);
        out.value(value);
    }
    out.end_object();
    out.into_bytes()
}

fn short(op: &str, args: &[String]) -> Result<u8, String> {
    let mut file = None;
    let mut fields: Vec<(String, Value)> = Vec::new();
    let mut dir = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if arg == "--blobs" {
            dir = Some(PathBuf::from(flag_value(&mut args, arg)?));
        } else if let Some(key) = arg.strip_prefix("--") {
            let value = flag_value(&mut args, arg)?;
            fields.push((key.to_string(), flag_json(value)));
        } else if file.is_none() {
            file = Some(arg.clone());
        } else {
            return Err(usage());
        }
    }
    let fields: Vec<(&str, Value)> = fields
        .iter()
        .map(|(k, v)| (k.as_str(), v.clone()))
        .collect();
    let mut host =
        Host::new(b"").map_err(|status| format!("セッションを作れない（{}）", status.name()))?;
    let cancel = CancelToken::new();
    let Some(path) = file else {
        let answer = host.call(&request(op, &fields), &cancel);
        return finish(
            &mut host,
            answer.status,
            answer.response.as_deref(),
            dir.as_deref(),
        );
    };
    let name = Path::new(&path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or(format!("{path} はファイルでない"))?;
    push(&mut host, &name, &path)?;
    let mut open_fields = vec![("input", Value::String(name.clone()))];
    if op == "open" {
        open_fields.extend(fields);
        let answer = host.call(&request("open", &open_fields), &cancel);
        return finish(
            &mut host,
            answer.status,
            answer.response.as_deref(),
            dir.as_deref(),
        );
    }
    let opened = host.call(&request("open", &open_fields), &cancel);
    let doc = opened
        .response
        .as_deref()
        .and_then(|response| zumen_json::parse(response).ok())
        .and_then(|response| {
            response
                .pointer("/result")
                .and_then(|r| str_field(r, "doc"))
                .map(str::to_string)
        });
    let Some(doc) = doc.filter(|_| opened.status == Status::Ok) else {
        return finish(&mut host, opened.status, opened.response.as_deref(), None);
    };
    let mut op_fields = vec![("doc", Value::String(doc))];
    op_fields.extend(fields);
    let answer = host.call(&request(op, &op_fields), &cancel);
    finish(
        &mut host,
        answer.status,
        answer.response.as_deref(),
        dir.as_deref(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::compact;

    #[test]
    fn writes_requests_from_flags() {
        let request = request(
            "entities",
            &[("limit", flag_json("2")), ("from", flag_json("space/0"))],
        );
        assert_eq!(
            request,
            br#"{"v":1,"op":"entities","limit":2,"from":"space/0"}"#
        );
        assert_eq!(compact(&flag_json(r#"["bbox"]"#)), br#"["bbox"]"#);
    }

    #[cfg(feature = "mcp")]
    #[test]
    fn parses_mcp_flags() {
        let s =
            |items: &[&str]| -> Vec<String> { items.iter().map(|i| (*i).to_string()).collect() };
        assert_eq!(
            parse_mcp_args(&s(&[])),
            Ok(McpArgs {
                http_listen: None,
                root: None,
            })
        );
        assert_eq!(
            parse_mcp_args(&s(&["--stdio", "--root", "dir"])),
            Ok(McpArgs {
                http_listen: None,
                root: Some("dir".to_string()),
            })
        );
        assert_eq!(
            parse_mcp_args(&s(&["--http"])),
            Ok(McpArgs {
                http_listen: Some("127.0.0.1:24181".to_string()),
                root: None,
            })
        );
        assert_eq!(
            parse_mcp_args(&s(&["--root", "a", "--http", "--listen", "127.0.0.1:0"])),
            Ok(McpArgs {
                http_listen: Some("127.0.0.1:0".to_string()),
                root: Some("a".to_string()),
            })
        );
        assert!(parse_mcp_args(&s(&["--stdio", "--http"])).is_err());
        assert!(parse_mcp_args(&s(&["--listen", "127.0.0.1:0"])).is_err());
        assert!(parse_mcp_args(&s(&["--unknown"])).is_err());
    }

    #[test]
    fn usage_and_disabled_subcommands_match_features() {
        let help = usage();
        assert!(help.contains("zumen serve --stdio"));
        assert_eq!(help.contains("zumen serve --http"), cfg!(feature = "http"));
        assert_eq!(help.contains("zumen mcp [--stdio]"), cfg!(feature = "mcp"));
        assert_eq!(
            help.contains("zumen mcp --http"),
            cfg!(all(feature = "mcp", feature = "http"))
        );

        #[cfg(not(feature = "http"))]
        {
            let err = dispatch(&["serve".to_string(), "--http".to_string()]).unwrap_err();
            assert!(err.contains("http"), "{err}");
        }
        #[cfg(not(feature = "mcp"))]
        {
            let err = dispatch(&["mcp".to_string()]).unwrap_err();
            assert!(err.contains("mcp"), "{err}");
        }
        #[cfg(all(feature = "mcp", not(feature = "http")))]
        {
            let err = dispatch(&["mcp".to_string(), "--http".to_string()]).unwrap_err();
            assert!(err.contains("http"), "{err}");
        }
    }
}
