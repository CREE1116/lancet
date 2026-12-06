//! Model Context Protocol (MCP) stdio server for Lancet (`lancet mcp`).
//!
//! One tool, `lancet`, whose argument is the command line: `{"args": ["rg",
//! "-w", "spin_lock", "src"]}` runs exactly what `lancet rg -w spin_lock src`
//! runs — the same binary, flags, output and exit codes — in the server's root
//! directory. Every CLI feature is available over MCP the day it ships, and the
//! tool's schema stays a few hundred tokens instead of one schema per command.
//!
//! Newline-delimited JSON-RPC 2.0 over stdin/stdout (protocol revisions
//! `2025-03-26` and `2024-11-05`), no async runtime. `--read-only` refuses the
//! commands that write (`edit`, `patch`, `rename`, `index`, anything `--apply`).

use serde_json::{json, Map, Value};
use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::PathBuf;

const DEFAULT_PROTOCOL_VERSION: &str = "2025-03-26";
const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &["2025-03-26", "2024-11-05"];
const DEFAULT_MAX_BYTES: usize = 131_072;
const HARD_MAX_BYTES: usize = 4_194_304;

const TOOL_DESCRIPTION: &str = "\
Run a lancet command in the workspace. `args` is the command line after `lancet`, \
one array element per argument (no shell: no quoting, globbing, pipes or `&&`). \
Output, flags and exit codes are the CLI's: exit 0 = done, 1 = nothing found (not an \
error), 2 = refused or invalid (message on stderr); `fd` keeps fd's codes (0 even when nothing matched).\n\
\n\
Orient:   [\"fd\",\"--tree\",\"--dirs\",\"-d\",\"2\",\".\"]  [\"outline\",\"src/server.rs\"]  \
[\"refs\",\"--rank\",\"*Service\",\"--kind\",\"class\",\".\"]\n\
Search:   [\"rg\",\"-w\",\"spin_lock\",\"src\"]  [\"refs\",\"SearchOptions\",\"src\"]  \
[\"ast\",\"$X.unwrap()\",\"src\",\"--lang\",\"rs\"]\n\
Read:     [\"read\",\"src/x.rs\",\"--symbol\",\"handle\"]  [\"read\",\"src/x.rs:120-180\",\"src/y.rs:10-40\"]  \
— the first line is `# PATH rev REV`; keep REV for edits. Large files: add \"--budget-tokens\",\"800\". \
An image comes back as the image (add \"--ocr\" for its text).\n\
Change (preview unless \"--apply\"; pass the rev you read):\n\
  [\"edit\",\"src/x.rs\",\"--old-string\",\"retries = 3\",\"--new-string\",\"retries = 5\",\"--apply\"] \
(fails unless the text occurs once; --replace-all, --rev REV)\n\
  [\"write\",\"src/new.rs\",\"--with-file\",\"-\",\"--apply\"] with `stdin` = the content (an existing file needs --rev)\n\
  [\"edit\",\"--edits\",\"-\",\"--apply\"] with `stdin` = a JSON array of hunks, each with \
\"path\" (+ \"rev\"), one of \"old_string\"/\"lines\"/\"symbol\", and one of \"new_string\"/\"delete\"/\"insert_before\"/\"insert_after\" \
(or {\"path\", \"content\"} for a whole file): \
several files change together or not at all.\n\
  [\"patch\",\"-\",\"--apply\"] with `stdin` = a unified diff or a Codex `*** Begin Patch`.  [\"rename\",\"src/x.rs:42\",\"count\",\"total\",\"--rev\",\"REV\",\"--apply\"] (local variables).\n\
On a conflict (file changed since REV): read again, redo the change, retry with the new rev. \
Add \"--json\" when you need structured output. `lancet --help` / `lancet <cmd> --help` list everything.";

/// Configuration for the Lancet MCP server.
#[derive(Clone, Debug)]
pub struct McpConfig {
    /// Directory commands run in (relative paths in `args` resolve against it).
    pub root: PathBuf,
    pub read_only: bool,
    /// Add `--trust-index` to searches that don't choose an index mode themselves.
    pub trust_index: bool,
    /// Add `-j N` to searches that don't set it themselves.
    pub threads: Option<usize>,
    /// The `lancet` binary to run (defaults to the running executable).
    pub exe: PathBuf,
    /// No `--root` was given: ask the client for its workspace (MCP `roots/list`)
    /// and use the first root, since clients often start servers elsewhere.
    pub root_from_client: bool,
}

impl McpConfig {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        McpConfig {
            root: root.into(),
            read_only: false,
            trust_index: false,
            threads: None,
            exe: std::env::current_exe().unwrap_or_else(|_| PathBuf::from("lancet")),
            root_from_client: false,
        }
    }
}

/// Serve MCP JSON-RPC 2.0 requests on stdin/stdout until EOF.
pub fn serve_stdio(cfg: McpConfig) -> io::Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    serve(
        BufReader::new(stdin.lock()),
        BufWriter::new(stdout.lock()),
        cfg,
    )
}

/// Serve MCP JSON-RPC 2.0 requests over arbitrary buffered streams.
pub fn serve<R: BufRead, W: Write>(
    mut reader: R,
    mut writer: W,
    mut cfg: McpConfig,
) -> io::Result<()> {
    let mut line = String::new();
    let mut client_has_roots = false;
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req = match serde_json::from_str::<Value>(trimmed) {
            Ok(req) => req,
            Err(e) => {
                let err = rpc_error(Value::Null, -32700, &format!("parse error: {e}"));
                write_msg(&mut writer, &err)?;
                continue;
            }
        };
        let method = req.get("method").and_then(Value::as_str);
        // A response to our own request (roots/list) carries no method.
        if method.is_none() && req.get("id") == Some(&json!(ROOTS_REQUEST_ID)) {
            if let Some(root) = first_root(&req) {
                cfg.root = root;
            }
            continue;
        }
        if method == Some("initialize") {
            client_has_roots = req.pointer("/params/capabilities/roots").is_some();
        }
        if let Some(reply) = handle_message(&req, &cfg) {
            write_msg(&mut writer, &reply)?;
        }
        let ask = matches!(
            method,
            Some("notifications/initialized" | "notifications/roots/list_changed")
        );
        if ask && cfg.root_from_client && client_has_roots {
            let ask = json!({ "jsonrpc": "2.0", "id": ROOTS_REQUEST_ID, "method": "roots/list" });
            write_msg(&mut writer, &ask)?;
        }
    }
    Ok(())
}

const ROOTS_REQUEST_ID: &str = "lancet-roots";

fn write_msg<W: Write>(writer: &mut W, msg: &Value) -> io::Result<()> {
    serde_json::to_writer(&mut *writer, msg).map_err(io::Error::other)?;
    writer.write_all(b"\n")?;
    writer.flush()
}

/// The first `file://` root of a roots/list response, as a local directory.
// shortcut: several workspace roots → the first one is used; pick by path if multi-root workspaces matter.
fn first_root(resp: &Value) -> Option<PathBuf> {
    let uri = resp.pointer("/result/roots/0/uri")?.as_str()?;
    let path = percent_decode(uri.strip_prefix("file://")?)?;
    // file:///C:/x on Windows: drop the slash before the drive letter.
    let path = match path.as_bytes() {
        [b'/', d, b':', ..] if d.is_ascii_alphabetic() => path[1..].to_string(),
        _ => path,
    };
    let p = PathBuf::from(path);
    p.is_dir().then_some(p)
}

fn percent_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = std::str::from_utf8(b.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn handle_message(req: &Value, cfg: &McpConfig) -> Option<Value> {
    let Some(obj) = req.as_object() else {
        return Some(rpc_error(Value::Null, -32600, "invalid request"));
    };
    let id = obj.get("id").cloned();
    let Some(method) = obj.get("method").and_then(Value::as_str) else {
        return id.map(|req_id| rpc_error(req_id, -32600, "missing string `method`"));
    };
    let params = obj
        .get("params")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    // Notifications carry no `id` and get no response.
    let req_id = id?;
    if method.starts_with("notifications/") {
        return None;
    }
    Some(match method {
        "initialize" => rpc_ok(req_id, handle_initialize(&params, cfg)),
        "ping" => rpc_ok(req_id, json!({})),
        "tools/list" => {
            let mut tools = vec![tool_definition(cfg)];
            tools.extend(typed_tools(cfg));
            rpc_ok(req_id, json!({ "tools": tools }))
        }
        "tools/call" => handle_tools_call(req_id, &params, cfg),
        "prompts/list" => rpc_ok(req_id, json!({ "prompts": [] })),
        _ => rpc_error(req_id, -32601, &format!("method not found: `{method}`")),
    })
}

fn rpc_ok(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn rpc_error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn handle_initialize(params: &Map<String, Value>, cfg: &McpConfig) -> Value {
    let requested = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_PROTOCOL_VERSION);
    let protocol_version = if SUPPORTED_PROTOCOL_VERSIONS.contains(&requested) {
        requested
    } else {
        DEFAULT_PROTOCOL_VERSION
    };
    let mut instructions = String::from(
        "Lancet finds, reads and changes code and documents on one index and one coordinate \
         system. Use the `lancet` tool with the same arguments as the CLI: orient (fd --tree \
         --dirs, outline, refs --rank), locate (rg, refs, ast), read the exact slice and note \
         its rev, then edit/patch/rename with --rev and --apply (it prints the diff it wrote; leave --apply \
         out only to preview a broad change). `read`, `outline`, `search`, `edit` and `write` \
         are the common calls as plain JSON fields.",
    );
    if cfg.read_only {
        instructions.push_str(
            " This server is read-only: edit, write, patch, rename, index and --apply are refused.",
        );
    }
    json!({
        "protocolVersion": protocol_version,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": { "name": "lancet", "version": env!("CARGO_PKG_VERSION") },
        "instructions": instructions,
    })
}

fn tool_definition(cfg: &McpConfig) -> Value {
    let mut description = TOOL_DESCRIPTION.to_string();
    if cfg.read_only {
        description.push_str(
            " (Read-only server: edit, write, patch, rename, index and --apply are refused.)",
        );
    }
    json!({
        "name": "lancet",
        "description": description,
        "inputSchema": {
            "type": "object",
            "properties": {
                "args": {
                    "type": "array",
                    "items": { "type": "string" },
                    "minItems": 1,
                    "description": "Arguments after `lancet`, one per element, e.g. [\"rg\", \"-w\", \"foo\", \"src\"]"
                },
                "stdin": {
                    "type": "string",
                    "description": "Text for a `-` argument: the hunks for `edit --edits -`, the diff for `patch -`, the text for `--with-file -`"
                },
                "max_output_bytes": {
                    "type": "integer",
                    "minimum": 256,
                    "default": DEFAULT_MAX_BYTES,
                    "description": "Truncate output beyond this many bytes"
                }
            },
            "required": ["args"],
            "additionalProperties": false
        },
        "annotations": {
            "title": "lancet",
            "readOnlyHint": cfg.read_only,
            "destructiveHint": false,
            "idempotentHint": false,
            "openWorldHint": false
        }
    })
}

/// The common calls with plain JSON fields, so nothing passes through a shell.
/// Each becomes `lancet` CLI arguments; a read-only server leaves out the writers.
fn typed_tools(cfg: &McpConfig) -> Vec<Value> {
    let str_ = |d: &str| json!({ "type": "string", "description": d });
    let int_ = |d: &str| json!({ "type": "integer", "minimum": 1, "description": d });
    let bool_ = |d: &str| json!({ "type": "boolean", "description": d });
    let tool = |name: &str, desc: &str, props: Value, req: &[&str], ro: bool| {
        json!({
            "name": name,
            "description": desc,
            "inputSchema": { "type": "object", "properties": props, "required": req, "additionalProperties": false },
            "annotations": { "title": name, "readOnlyHint": ro, "destructiveHint": false, "idempotentHint": ro, "openWorldHint": false }
        })
    };
    let mut tools = vec![
        tool("read", "Read a file (code, PDF, Office, HWP, notebook) with line numbers; line 1 is `# PATH rev REV`. Long reads stop and say where to resume.",
            json!({ "path": str_("File to read"), "offset": int_("First line"), "limit": int_("Number of lines"), "symbol": str_("Read just this declaration, e.g. `Parser::parse`") }),
            &["path"], true),
        tool("outline", "Declarations of a file or directory with their line ranges, without reading the bodies.",
            json!({ "path": str_("File or directory") }), &["path"], true),
        tool("search", "ripgrep search (regex), always fresh: `PATH:LINE:TEXT` lines.",
            json!({ "pattern": str_("Regex (Rust syntax)"), "paths": { "type": "array", "items": { "type": "string" }, "description": "Where to search (default: the root)" },
                    "glob": str_("Only files matching this glob, e.g. `*.rs`"), "ignore_case": bool_("Case-insensitive"),
                    "context": int_("Lines of context around each match"), "files_only": bool_("Print only the names of files that match") }),
            &["pattern"], true),
    ];
    if !cfg.read_only {
        tools.push(tool("edit", "Replace exact text in a file and write it at once (all-or-nothing); prints the diff it wrote. With `rev`, refused if the file changed since you read it.",
            json!({ "path": str_("File to change"), "old_string": str_("Exact text to replace (must occur once unless replace_all)"),
                    "new_string": str_("Replacement text"), "replace_all": bool_("Replace every occurrence"), "rev": str_("The rev `read` printed") }),
            &["path", "old_string", "new_string"], false));
        tools.push(tool("write", "Create a file, or replace one you read (pass its `rev`), atomically.",
            json!({ "path": str_("File to write"), "content": str_("Full new content"), "rev": str_("Required to replace an existing file: the rev `read` printed") }),
            &["path", "content"], false));
    }
    tools
}

/// `lancet`-tool arguments for a typed call.
fn typed_args(name: &str, a: &Map<String, Value>) -> Result<Map<String, Value>, String> {
    let s = |k: &str| a.get(k).and_then(Value::as_str);
    let need = |k: &str| {
        s(k).map(str::to_string)
            .ok_or(format!("`{k}` (a string) is required"))
    };
    let flag = |k: &str| a.get(k).and_then(Value::as_bool).unwrap_or(false);
    let num = |k: &str| a.get(k).and_then(Value::as_u64);
    let mut argv: Vec<String> = vec![name.into()];
    let mut stdin = None;
    let opt = |argv: &mut Vec<String>, f: &str, v: Option<String>| {
        if let Some(v) = v {
            argv.push(format!("{f}={v}"));
        }
    };
    match name {
        "read" => {
            argv.push(need("path")?);
            opt(&mut argv, "--offset", num("offset").map(|n| n.to_string()));
            opt(&mut argv, "--limit", num("limit").map(|n| n.to_string()));
            opt(&mut argv, "--symbol", s("symbol").map(str::to_string));
        }
        "outline" => argv.push(need("path")?),
        "search" => {
            argv = vec!["rg".into(), "-n".into()];
            if flag("ignore_case") {
                argv.push("-i".into());
            }
            if flag("files_only") {
                argv.push("-l".into());
            }
            opt(&mut argv, "--glob", s("glob").map(str::to_string));
            opt(
                &mut argv,
                "--context",
                num("context").map(|n| n.to_string()),
            );
            argv.push("--regexp".into());
            argv.push(need("pattern")?);
            if let Some(Value::Array(ps)) = a.get("paths") {
                argv.extend(ps.iter().filter_map(Value::as_str).map(str::to_string));
            }
        }
        "edit" => {
            argv.push(need("path")?);
            argv.push(format!("--old-string={}", need("old_string")?));
            argv.push(format!(
                "--new-string={}",
                s("new_string").ok_or("`new_string` (a string) is required")?
            ));
            if flag("replace_all") {
                argv.push("--replace-all".into());
            }
            opt(&mut argv, "--rev", s("rev").map(str::to_string));
            argv.push("--apply".into());
        }
        "write" => {
            argv.push(need("path")?);
            argv.extend(["--with-file".into(), "-".into(), "--apply".into()]);
            opt(&mut argv, "--rev", s("rev").map(str::to_string));
            stdin = Some(Value::String(
                s("content")
                    .ok_or("`content` (a string) is required")?
                    .into(),
            ));
        }
        _ => return Err(format!("unknown tool `{name}`")),
    }
    let mut out = Map::new();
    out.insert("args".into(), argv.into());
    if let Some(v) = stdin {
        out.insert("stdin".into(), v);
    }
    Ok(out)
}

fn tool_result(content: Vec<Value>, is_error: bool) -> Value {
    json!({ "content": content, "isError": is_error })
}

/// Images a client can display, up to this size each (larger ones stay as their description).
const MAX_IMAGE_BYTES: u64 = 5 * 1024 * 1024;

/// Arguments after the subcommand up to (and excluding) `--`.
fn flags_before_sep(args: &[String]) -> &[String] {
    let rest = args.get(1..).unwrap_or(&[]);
    match rest.iter().position(|a| a == "--") {
        Some(i) => &rest[..i],
        None => rest,
    }
}

/// The image files a `read` command names (without `--ocr`), with their MIME types.
fn read_images(argv: &[String], cfg: &McpConfig) -> Vec<(PathBuf, &'static str)> {
    if subcommand(argv).map(|c| c.name) != Some("read")
        || flags_before_sep(argv).iter().any(|a| a == "--ocr")
    {
        return Vec::new();
    }
    const TAKES_VALUE: &[&str] = &[
        "-l",
        "--lines",
        "--offset",
        "--limit",
        "-s",
        "--symbol",
        "-p",
        "--page",
        "--sheet",
        "--rows",
        "--cols",
        "-e",
        "--entry",
        "--budget-tokens",
    ];
    let mut out = Vec::new();
    let mut after_sep = false;
    let mut it = argv.iter().skip(1);
    while let Some(a) = it.next() {
        if !after_sep {
            if a == "--" {
                after_sep = true;
                continue;
            }
            if TAKES_VALUE.contains(&a.as_str()) {
                it.next();
                continue;
            }
            if a.starts_with('-') {
                continue;
            }
        }
        if a.contains('!') {
            continue;
        }
        let path = cfg.root.join(a);
        let mime = crate::read_cmd::image_mime(&path)
            .filter(|m| matches!(*m, "image/png" | "image/jpeg" | "image/gif" | "image/webp"));
        if let Some(m) = mime {
            if std::fs::metadata(&path).is_ok_and(|md| md.is_file() && md.len() <= MAX_IMAGE_BYTES)
            {
                out.push((path, m));
            }
        }
    }
    out
}

fn handle_tools_call(req_id: Value, params: &Map<String, Value>, cfg: &McpConfig) -> Value {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    let args = params
        .get("arguments")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let args = match name {
        "lancet" => Ok(args),
        _ if typed_tools(cfg).iter().any(|t| t["name"] == name) => typed_args(name, &args),
        _ => {
            return rpc_error(
                req_id,
                -32602,
                &format!("unknown tool `{name}` (see tools/list)"),
            )
        }
    };
    let result = match args.and_then(|a| run_tool(&a, cfg)) {
        Ok((content, is_error)) => tool_result(content, is_error),
        Err(msg) => tool_result(
            vec![json!({ "type": "text", "text": format!("error: {msg}") })],
            true,
        ),
    };
    rpc_ok(req_id, result)
}

/// The command an argument list runs (`None` if it isn't one).
fn subcommand(args: &[String]) -> Option<&'static crate::commands::CommandSpec> {
    args.first().and_then(|a| crate::commands::get(a))
}

/// Why `args` is refused on a read-only server, if it is.
fn read_only_refusal(args: &[String]) -> Option<String> {
    let flags = flags_before_sep(args);
    let status_only = subcommand(args).is_some_and(|c| c.name == "index")
        && flags.iter().any(|a| a == "--status");
    if let Some(cmd) = subcommand(args)
        .filter(|c| c.writes && !status_only)
        .map(|c| c.name)
    {
        return Some(format!(
            "`{cmd}` writes files; this MCP server is read-only"
        ));
    }
    flags
        .iter()
        .any(|a| a == "--apply")
        .then(|| "`--apply` writes files; this MCP server is read-only".to_string())
}

/// Build the final CLI argument list, injecting server defaults right after the
/// subcommand so they stay ahead of any `--` separator.
fn prepare_argv(argv: &[String], cfg: &McpConfig) -> Vec<String> {
    let mut full = argv.to_vec();
    if subcommand(argv).is_some_and(|c| c.searches) {
        let flags = flags_before_sep(argv);
        let has = |f: &str| flags.iter().any(|a| a == f);
        let has_threads = flags.iter().any(|a| {
            a == "-j"
                || a == "--threads"
                || a.starts_with("--threads=")
                || (a.starts_with("-j") && a.len() > 2)
        });
        let mut inject = Vec::new();
        if cfg.trust_index && !has("--trust-index") && !has("--no-index") {
            inject.push("--trust-index".to_string());
        }
        if let Some(n) = cfg.threads.filter(|_| !has_threads) {
            inject.push("-j".to_string());
            inject.push(n.to_string());
        }
        if !inject.is_empty() {
            full.splice(1..1, inject);
        }
    }
    full
}

fn run_tool(args: &Map<String, Value>, cfg: &McpConfig) -> Result<(Vec<Value>, bool), String> {
    let argv: Vec<String> = match args.get("args") {
        Some(Value::Array(xs)) if !xs.is_empty() => xs
            .iter()
            .map(|x| {
                x.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| "every element of `args` must be a string".to_string())
            })
            .collect::<Result<_, _>>()?,
        _ => {
            return Err(
                "`args` must be a non-empty array of strings, e.g. [\"rg\", \"foo\", \"src\"]"
                    .into(),
            )
        }
    };
    if let Some(c) = subcommand(&argv).filter(|c| matches!(c.name, "mcp" | "agents")) {
        return Err(format!(
            "`{}` can't be run from inside the MCP server",
            c.name
        ));
    }
    if cfg.read_only {
        if let Some(why) = read_only_refusal(&argv) {
            return Err(why);
        }
    }
    let stdin = match args.get("stdin") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(_) => return Err("`stdin` must be a string".into()),
    };
    let max_bytes = match args.get("max_output_bytes") {
        None | Some(Value::Null) => DEFAULT_MAX_BYTES,
        Some(v) => v
            .as_u64()
            .map(|n| (n as usize).clamp(256, HARD_MAX_BYTES))
            .ok_or("`max_output_bytes` must be a positive integer")?,
    };

    let full = prepare_argv(&argv, cfg);

    // Run directly in-process (no fork/exec of the 40 MB binary per tool call).
    // Switch cwd to `cfg.root` for the duration of the call and restore on drop
    // so commands like `fd -C` never leak cwd across calls.
    struct CwdGuard(Option<PathBuf>);
    impl Drop for CwdGuard {
        fn drop(&mut self) {
            if let Some(orig) = &self.0 {
                let _ = std::env::set_current_dir(orig);
            }
        }
    }
    let orig_cwd = std::env::current_dir().ok();
    if std::env::set_current_dir(&cfg.root).is_err() {
        return Err(format!("cannot chdir to {}", cfg.root.display()));
    }
    let _guard = CwdGuard(orig_cwd);

    let mut os_args = Vec::with_capacity(full.len() + 1);
    os_args.push(OsString::from("lancet"));
    os_args.extend(full.iter().map(OsString::from));
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let code = {
        let mut cli_io = crate::cli::CliIo {
            out: &mut stdout,
            err: &mut stderr,
            stdin: stdin.as_deref(),
            is_tty: false,
            agent: false,
        };
        crate::cli::dispatch(&os_args, &mut cli_io) as i32
    };

    let mut text = String::from_utf8_lossy(&stdout).into_owned();
    if text.len() > max_bytes {
        let mut cut = max_bytes;
        while !text.is_char_boundary(cut) {
            cut -= 1;
        }
        text.truncate(cut);
        text.push_str(&format!(
            "\n… output truncated at {max_bytes} bytes (narrow the command, or raise max_output_bytes)\n"
        ));
    }
    let err = String::from_utf8_lossy(&stderr);
    if !err.trim().is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(err.trim_end());
        text.push('\n');
    }
    // fd's codes differ: 0 even when nothing matched, 1 for its own errors
    // (except with -q, where 1 means nothing matched).
    let fd_quiet = |a: &String| matches!(a.as_str(), "-q" | "--quiet" | "--has-results");
    let fd_error =
        argv.first().is_some_and(|c| c == "fd") && !flags_before_sep(&argv).iter().any(fd_quiet);
    let error = code >= 2 || (code == 1 && fd_error);
    if code != 0 {
        text.push_str(&format!(
            "[exit {code}{}]\n",
            if code == 1 && !error {
                ": nothing found"
            } else {
                ""
            }
        ));
    }
    // `read` of an image: give the client the image itself, as its own Read would.
    let mut content = vec![json!({ "type": "text", "text": text })];
    for (path, mime) in read_images(&argv, cfg) {
        if let Ok(data) = std::fs::read(&path) {
            content.push(
                json!({ "type": "image", "data": crate::output::base64(&data), "mimeType": mime }),
            );
        }
    }
    Ok((content, error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::base64;

    #[test]
    fn root_comes_from_the_client_when_not_given() {
        let dir = std::env::temp_dir().join("lancet mcp roots é");
        std::fs::create_dir_all(&dir).unwrap();
        let uri = format!(
            "file://{}",
            dir.display()
                .to_string()
                .replace('%', "%25")
                .replace(' ', "%20")
                .replace('é', "%C3%A9")
        );
        let input = [
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{"roots":{"listChanged":true}}}}),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            json!({"jsonrpc":"2.0","id":ROOTS_REQUEST_ID,"result":{"roots":[{"uri":uri}]}}),
        ]
        .iter()
        .map(|m| m.to_string() + "\n")
        .collect::<String>();
        let mut cfg = McpConfig::new(".");
        cfg.root_from_client = true;
        let mut out = Vec::new();
        serve(io::Cursor::new(input.clone()), &mut out, cfg).unwrap();
        let out = String::from_utf8(out).unwrap();
        let lines: Vec<Value> = out
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(
            lines.len(),
            2,
            "initialize reply + roots/list request, nothing for the response: {out}"
        );
        assert_eq!(lines[1]["method"], "roots/list");
        assert_eq!(
            first_root(&serde_json::from_str(input.lines().nth(2).unwrap()).unwrap()),
            Some(dir.clone())
        );
        // With --root given, the client is not asked.
        let mut out = Vec::new();
        serve(io::Cursor::new(input), &mut out, McpConfig::new(".")).unwrap();
        assert_eq!(String::from_utf8(out).unwrap().lines().count(), 1);
    }

    fn v(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn base64_matches_rfc4648() {
        for (raw, enc) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(raw.as_bytes()), enc);
        }
    }

    #[test]
    fn read_only_refuses_writes_only() {
        for w in [
            &["edit", "a.rs", "--find", "x", "--with", "y"][..],
            &["patch", "-"],
            &["rename", "a.rs:1", "a", "b"],
            &["write", "a.rs", "--content", "x"],
            &["index", "."],
            &["ast", "$X", "--rewrite", "$X", "--apply"],
        ] {
            assert!(read_only_refusal(&v(w)).is_some(), "{w:?}");
        }
        for r in [
            &["rg", "edit"][..],
            &["rg", "--", "--apply", "src"],
            &["read", "a.rs"],
            &["ast", "$X", "--rewrite", "$X"],
            &["index", "--status"],
        ] {
            assert!(read_only_refusal(&v(r)).is_none(), "{r:?}");
        }
    }

    #[test]
    fn prepare_argv_injects_flags_before_double_dash() {
        let mut cfg = McpConfig::new(PathBuf::from("."));
        cfg.trust_index = true;
        cfg.threads = Some(4);
        let got = prepare_argv(&v(&["rg", "--", "-foo", "src"]), &cfg);
        assert_eq!(
            got,
            v(&["rg", "--trust-index", "-j", "4", "--", "-foo", "src"])
        );
        // Existing -j2 or --no-index before `--` is respected.
        let got2 = prepare_argv(&v(&["rg", "-j2", "--no-index", "--", "-foo"]), &cfg);
        assert_eq!(got2, v(&["rg", "-j2", "--no-index", "--", "-foo"]));
    }
}
