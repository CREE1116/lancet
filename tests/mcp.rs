use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, BufWriter, Cursor, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use tempfile::TempDir;

struct McpProc {
    child: Child,
    stdin: BufWriter<ChildStdin>,
    stdout: BufReader<ChildStdout>,
    next_id: i64,
}

impl McpProc {
    fn spawn(root: &Path, extra_args: &[&str]) -> Self {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_lancet"));
        cmd.arg("mcp").arg("--root").arg(root);
        for a in extra_args {
            cmd.arg(a);
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn lancet mcp");
        let stdin = BufWriter::new(child.stdin.take().unwrap());
        let stdout = BufReader::new(child.stdout.take().unwrap());
        McpProc {
            child,
            stdin,
            stdout,
            next_id: 1,
        }
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        let msg = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        });
        serde_json::to_writer(&mut self.stdin, &msg).unwrap();
        self.stdin.write_all(b"\n").unwrap();
        self.stdin.flush().unwrap();

        let mut line = String::new();
        let n = self.stdout.read_line(&mut line).unwrap();
        assert!(n > 0, "MCP server closed stdout unexpectedly");
        let reply: Value = serde_json::from_str(line.trim()).unwrap();
        assert_eq!(reply["id"], json!(id));
        reply
    }

    fn notify(&mut self, method: &str, params: Value) {
        let msg = json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params,
        });
        serde_json::to_writer(&mut self.stdin, &msg).unwrap();
        self.stdin.write_all(b"\n").unwrap();
        self.stdin.flush().unwrap();
    }

    /// Call the `lancet` tool; returns (text, isError).
    fn run(&mut self, args: &[&str], stdin: Option<&str>) -> (String, bool) {
        let mut a = json!({ "args": args });
        if let Some(s) = stdin {
            a["stdin"] = json!(s);
        }
        let reply = self.request("tools/call", json!({ "name": "lancet", "arguments": a }));
        assert!(
            reply.get("error").is_none(),
            "unexpected RPC error: {reply}"
        );
        let res = &reply["result"];
        (
            res["content"][0]["text"].as_str().unwrap().to_string(),
            res["isError"].as_bool().unwrap(),
        )
    }

    fn rev(&mut self, path: &str) -> String {
        let (text, err) = self.run(&["read", path, "--json"], None);
        assert!(!err, "{text}");
        let v: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
        v["rev"].as_str().unwrap().to_string()
    }
}

impl Drop for McpProc {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn mcp_protocol_handshake_errors_and_notifications() {
    let dir = TempDir::new().unwrap();
    let mut cfg = lancet::mcp::McpConfig::new(dir.path());
    cfg.exe = env!("CARGO_BIN_EXE_lancet").into();
    let input = concat!(
        "{invalid json\n",
        "\n",
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","method":"notifications/initialized","params":{}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":3,"method":"ping"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/list"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"lancet_rg","arguments":{}}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"lancet","arguments":{"args":[]}}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":7,"method":"does/not/exist"}"#,
        "\n",
    );
    let mut out = Vec::new();
    lancet::mcp::serve(Cursor::new(input.as_bytes()), &mut out, cfg).unwrap();
    let lines: Vec<Value> = String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    // The notification gets no reply.
    assert_eq!(lines.len(), 8);
    assert_eq!(lines[0]["error"]["code"], json!(-32700));
    assert_eq!(lines[1]["result"]["protocolVersion"], json!("2024-11-05"));
    assert_eq!(lines[2]["result"]["protocolVersion"], json!("2025-03-26"));
    assert_eq!(lines[3]["result"], json!({}));
    let tools = lines[4]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 6); // `lancet` plus the typed read, outline, search, edit, write
    assert_eq!(tools[0]["name"], json!("lancet"));
    assert_eq!(tools[0]["inputSchema"]["required"], json!(["args"]));
    assert_eq!(lines[5]["error"]["code"], json!(-32602)); // old per-command tool names
    assert_eq!(lines[6]["result"]["isError"], json!(true)); // empty args
    assert_eq!(lines[7]["error"]["code"], json!(-32601));
}

#[test]
fn mcp_runs_cli_commands_with_cli_output_and_exit_codes() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("src/a.rs"),
        "fn a() -> u32 {\n    let n = old(1);\n    n\n}\n",
    )
    .unwrap();
    fs::write(root.join("src/b.rs"), "fn b() { old(2); old(3); }\n").unwrap();
    let mut m = McpProc::spawn(root, &[]);
    m.request("initialize", json!({ "protocolVersion": "2025-03-26" }));
    m.notify("notifications/initialized", json!({}));

    // Same output as the CLI, paths relative to --root.
    let (text, err) = m.run(&["rg", "-w", "old", "src"], None);
    assert!(!err);
    assert_eq!(
        text,
        "src/a.rs:2:    let n = old(1);\nsrc/b.rs:1:fn b() { old(2); old(3); }\n"
    );
    let (text, err) = m.run(&["rg", "zzz", "src"], None);
    assert!(!err && text.contains("exit 1"), "{text}"); // nothing found is not an error
    let (text, err) = m.run(&["fd", ".", "nope"], None);
    assert!(
        err && text.contains("\"nope\" is not a directory"),
        "{text}"
    );
    let (text, _) = m.run(&["read", "src/a.rs:2"], None);
    assert!(text.starts_with("# src/a.rs rev "), "{text}");

    // Edits: preview, apply with the rev, a stale rev is a conflict.
    let rev_a = m.rev("src/a.rs");
    let (text, err) = m.run(
        &[
            "edit", "src/a.rs", "--find", "old(1)", "--with", "new(1)", "--rev", &rev_a,
        ],
        None,
    );
    assert!(!err && text.contains("+    let n = new(1);"), "{text}");
    assert!(fs::read_to_string(root.join("src/a.rs"))
        .unwrap()
        .contains("old(1)"));
    let (_, err) = m.run(
        &[
            "edit", "src/a.rs", "--find", "old(1)", "--with", "new(1)", "--rev", &rev_a, "--apply",
        ],
        None,
    );
    assert!(!err);
    let (text, err) = m.run(
        &[
            "edit", "src/a.rs", "--find", "new(1)", "--with", "x(1)", "--rev", &rev_a, "--apply",
        ],
        None,
    );
    assert!(err && text.contains("changed since rev"), "{text}");

    // Several files through stdin.
    let hunks = json!([
        {"path": "src/a.rs", "rev": m.rev("src/a.rs"), "find": "new(1)", "with": "z(1)"},
        {"path": "src/b.rs", "rev": m.rev("src/b.rs"), "find": "old(", "with": "z(", "all": true},
    ])
    .to_string();
    let (text, err) = m.run(&["edit", "--edits", "-", "--apply"], Some(&hunks));
    assert!(!err, "{text}");
    assert_eq!(
        fs::read_to_string(root.join("src/b.rs")).unwrap(),
        "fn b() { z(2); z(3); }\n"
    );

    // A diff through stdin, a local rename, a structural rewrite.
    let diff =
        "--- a/src/b.rs\n+++ b/src/b.rs\n@@ -1 +1 @@\n-fn b() { z(2); z(3); }\n+fn b() { z(2); }\n";
    let (text, err) = m.run(&["patch", "-", "--apply"], Some(diff));
    assert!(!err, "{text}");
    let (text, err) = m.run(&["rename", "src/a.rs:2", "n", "total", "--apply"], None);
    assert!(!err, "{text}");
    assert!(fs::read_to_string(root.join("src/a.rs"))
        .unwrap()
        .contains("    total\n"));
    let (text, err) = m.run(
        &[
            "ast",
            "z($X)",
            "src",
            "--lang",
            "rs",
            "--rewrite",
            "w($X)",
            "--apply",
        ],
        None,
    );
    assert!(!err, "{text}");
    assert_eq!(
        fs::read_to_string(root.join("src/b.rs")).unwrap(),
        "fn b() { w(2); }\n"
    );

    // Output is capped.
    let (text, _) = m.run(&["read", "src/a.rs"], None);
    let full = text.len();
    let reply = m.request(
        "tools/call",
        json!({"name": "lancet", "arguments": {"args": ["read", "src/a.rs"], "max_output_bytes": 256}}),
    );
    assert!(
        full < 256
            || reply["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("truncated")
    );
}

#[test]
fn mcp_read_only_mode_blocks_all_mutations() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join("a.rs"), "fn a() { old(1); }\n").unwrap();
    let mut m = McpProc::spawn(root, &["--read-only"]);
    m.request("initialize", json!({ "protocolVersion": "2025-03-26" }));
    let list = m.request("tools/list", json!({}));
    assert_eq!(
        list["result"]["tools"][0]["annotations"]["readOnlyHint"],
        json!(true)
    );
    for args in [
        &["edit", "a.rs", "--find", "old", "--with", "new", "--apply"][..],
        &["edit", "a.rs", "--find", "old", "--with", "new"],
        &["patch", "-"],
        &["rename", "a.rs:1", "a", "b"],
        &["index", "."],
        &[
            "ast",
            "old($X)",
            ".",
            "--lang",
            "rs",
            "--rewrite",
            "new($X)",
            "--apply",
        ],
    ] {
        let (text, err) = m.run(args, Some(""));
        assert!(err && text.contains("read-only"), "{args:?}: {text}");
    }
    assert_eq!(
        fs::read_to_string(root.join("a.rs")).unwrap(),
        "fn a() { old(1); }\n"
    );
    let (text, err) = m.run(&["read", "a.rs"], None);
    assert!(!err && text.contains("old(1)"));
    let (text, err) = m.run(
        &[
            "ast",
            "old($X)",
            ".",
            "--lang",
            "rs",
            "--rewrite",
            "new($X)",
        ],
        None,
    );
    assert!(!err && text.contains("+fn a() { new(1); }"), "{text}");
}

#[test]
fn mcp_read_returns_images_themselves() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    // A real 1x1 PNG.
    let png: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, 0x49, 0x48, 0x44, 0x52, 0, 0,
        0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1f, 0x15, 0xc4, 0x89, 0, 0, 0, 10, 0x49, 0x44, 0x41,
        0x54, 0x78, 0x9c, 0x63, 0, 1, 0, 0, 5, 0, 1, 0x0d, 0x0a, 0x2d, 0xb4, 0, 0, 0, 0, 0x49,
        0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];
    fs::write(root.join("dot.png"), png).unwrap();
    let mut m = McpProc::spawn(root, &[]);
    m.request("initialize", json!({ "protocolVersion": "2025-03-26" }));
    let reply = m.request(
        "tools/call",
        json!({"name": "lancet", "arguments": {"args": ["read", "dot.png"]}}),
    );
    let content = reply["result"]["content"].as_array().unwrap();
    assert!(content[0]["text"]
        .as_str()
        .unwrap()
        .contains("image/png 1x1"));
    assert_eq!(content[1]["type"], json!("image"));
    assert_eq!(content[1]["mimeType"], json!("image/png"));
    assert_eq!(content[1]["data"], json!("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAACklEQVR4nGMAAQAABQABDQottAAAAABJRU5ErkJggg=="));
    // With --ocr the text is asked for instead: no image block.
    let reply = m.request(
        "tools/call",
        json!({"name": "lancet", "arguments": {"args": ["read", "dot.png", "--ocr"]}}),
    );
    assert!(reply["result"]["content"]
        .as_array()
        .unwrap()
        .iter()
        .all(|c| c["type"] == "text"));
}

#[test]
fn mcp_without_root_uses_the_clients_workspace() {
    // Clients such as Antigravity start the server in a plugin folder; the
    // workspace only arrives through MCP roots.
    let elsewhere = TempDir::new().unwrap();
    let workspace = TempDir::new().unwrap();
    fs::write(workspace.path().join("hello.txt"), "hi\n").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_lancet"))
        .arg("mcp")
        .current_dir(elsewhere.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut p = McpProc {
        stdin: BufWriter::new(child.stdin.take().unwrap()),
        stdout: BufReader::new(child.stdout.take().unwrap()),
        child,
        next_id: 1,
    };
    p.request(
        "initialize",
        json!({ "protocolVersion": "2025-03-26", "capabilities": { "roots": { "listChanged": true } } }),
    );
    p.notify("notifications/initialized", json!({}));
    let mut line = String::new();
    p.stdout.read_line(&mut line).unwrap();
    let ask: Value = serde_json::from_str(line.trim()).unwrap();
    assert_eq!(ask["method"], "roots/list");
    let uri = format!("file://{}", workspace.path().display()).replace(' ', "%20");
    let answer =
        json!({ "jsonrpc": "2.0", "id": ask["id"], "result": { "roots": [{ "uri": uri }] } });
    serde_json::to_writer(&mut p.stdin, &answer).unwrap();
    p.stdin.write_all(b"\n").unwrap();
    p.stdin.flush().unwrap();
    let (text, is_error) = p.run(&["fd", "hello"], None);
    assert!(!is_error, "{text}");
    assert_eq!(text.trim(), "hello.txt");
}

#[test]
fn mcp_typed_tools_take_plain_json_fields() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let src = "fn a() {\n    let s = \"it's $HOME \\\\n\";\n}\n";
    fs::write(root.join("a.rs"), src).unwrap();
    let mut m = McpProc::spawn(root, &[]);
    m.request("initialize", json!({ "protocolVersion": "2025-03-26" }));
    let names: Vec<String> = m.request("tools/list", json!({}))["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        names,
        ["lancet", "read", "outline", "search", "edit", "write"]
    );
    let mut call = |name: &str, args: Value| {
        let r = m.request("tools/call", json!({ "name": name, "arguments": args }));
        let res = &r["result"];
        (
            res["content"][0]["text"].as_str().unwrap().to_string(),
            res["isError"].as_bool().unwrap(),
        )
    };
    let (text, err) = call("read", json!({ "path": "a.rs", "offset": 2, "limit": 1 }));
    assert!(
        !err && text.contains("$HOME") && !text.contains("fn a"),
        "{text}"
    );
    let (text, err) = call("search", json!({ "pattern": "-?HOME", "paths": ["a.rs"] }));
    assert!(!err && text.contains("2:"), "{text}");
    // Quotes, `$`, backslashes and a leading `-` arrive untouched: no shell.
    let (text, err) = call(
        "edit",
        json!({ "path": "a.rs", "old_string": "\"it's $HOME \\\\n\"", "new_string": "-1" }),
    );
    assert!(!err, "{text}");
    assert_eq!(
        fs::read_to_string(root.join("a.rs")).unwrap(),
        "fn a() {\n    let s = -1;\n}\n"
    );
    let (text, err) = call("write", json!({ "path": "b.txt", "content": "new\n" }));
    assert!(!err, "{text}");
    assert_eq!(fs::read_to_string(root.join("b.txt")).unwrap(), "new\n");
    let (text, err) = call("outline", json!({ "path": "a.rs" }));
    assert!(!err && text.contains("fn a"), "{text}");

    let mut ro = McpProc::spawn(root, &["--read-only"]);
    ro.request("initialize", json!({ "protocolVersion": "2025-03-26" }));
    let n = ro.request("tools/list", json!({}))["result"]["tools"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(n, 4);
    let r = ro.request("tools/call", json!({ "name": "edit", "arguments": {} }));
    assert!(r.get("error").is_some(), "{r}");
}
