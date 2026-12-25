//! MCP protocol + CLI coverage for Mizan (25 Dec 2026): JSON-RPC over
//! stdio edge cases (id shapes, notifications, malformed input,
//! argument validation) and the small CLI. Each case is its own
//! individually counted #[test] spawning the real binary.

use std::io::Write;
use std::process::{Command, Stdio};

fn run_mcp(lines: &[&str]) -> Vec<String> {
    let bin = env!("CARGO_BIN_EXE_mizan-mcp");
    let mut child = Command::new(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn mizan-mcp");
    {
        let stdin = child.stdin.as_mut().unwrap();
        for line in lines {
            writeln!(stdin, "{line}").unwrap();
        }
    }
    let out = child.wait_with_output().expect("wait mizan-mcp");
    assert!(out.status.success(), "server exited with {:?}", out.status);
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|s| s.to_string())
        .collect()
}

fn one(line: &str) -> String {
    let r = run_mcp(&[line]);
    assert_eq!(r.len(), 1, "expected one reply for {line:?}, got {r:?}");
    r.into_iter().next().unwrap()
}

/// Reply must contain every needle.
macro_rules! mcp_contains {
    ($($name:ident: $line:expr => [$($needle:expr),+];)*) => {
        $(#[test]
        fn $name() {
            let r = one($line);
            $(assert!(r.contains($needle), "{:?} not in {:?}", $needle, r);)+
        })*
    };
}

/// Reply must be an error with this code.
macro_rules! mcp_error {
    ($($name:ident: $line:expr => $code:expr;)*) => {
        $(#[test]
        fn $name() {
            let r = one($line);
            assert!(r.contains(&format!("\"code\":{}", $code)), "want {} in {:?}", $code, r);
            assert!(r.contains("\"error\""), "{r:?}");
        })*
    };
}

/// No reply at all (notifications).
macro_rules! mcp_silent {
    ($($name:ident: $line:expr;)*) => {
        $(#[test]
        fn $name() {
            assert!(run_mcp(&[$line]).is_empty());
        })*
    };
}

mcp_contains! {
    init_no_params_fallback_version: r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"# => ["\"protocolVersion\":\"2024-11-05\"", "\"name\":\"mizan\""];
    init_echoes_newer_version: r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"# => ["\"protocolVersion\":\"2025-06-18\""];
    init_server_info_version: r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"# => ["\"serverInfo\"", "\"version\":\"0.2.0\""];
    init_capabilities_tools: r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"# => ["\"capabilities\":{\"tools\":{}}"];
    init_instructions: r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"# => ["mizan_fix_text"];
    ping_id_zero: r#"{"jsonrpc":"2.0","id":0,"method":"ping"}"# => ["\"id\":0", "\"result\":{}"];
    ping_id_negative: r#"{"jsonrpc":"2.0","id":-3,"method":"ping"}"# => ["\"id\":-3"];
    ping_id_float: r#"{"jsonrpc":"2.0","id":1.5,"method":"ping"}"# => ["\"id\":1.5"];
    ping_id_string: r#"{"jsonrpc":"2.0","id":"req-9","method":"ping"}"# => ["\"id\":\"req-9\""];
    ping_id_null: r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"# => ["\"id\":null", "\"result\""];
    ping_with_params: r#"{"jsonrpc":"2.0","id":2,"method":"ping","params":{"x":1}}"# => ["\"result\":{}"];
    tools_list_schemas: r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"# => ["inputSchema", "\"required\":[\"text\"]"];
    tools_list_base_enum: r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"# => ["\"enum\":[\"rtl\",\"ltr\"]"];
    tools_list_tag_prop: r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"# => ["\"tag\""];
    call_fix_empty_text: r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":""}}}"# => ["\"isError\":false"];
    call_fix_base_null_ok: r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":"درس Python","base":null}}}"# => ["Python", "\"isError\":false"];
    call_fix_unicode_escapes: r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":"\u062f\u0631\u0633 Python"}}}"# => ["درس", "Python"];
    call_fix_surrogate_pair_emoji: r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":"\ud83c\udf89 Python"}}}"# => ["🎉", "Python"];
    call_fix_lone_surrogate_keeps_text: r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":"\ud800ab"}}}"# => ["ab"];
    call_html_tag_null_ok: r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"mizan_render_html","arguments":{"text":"درس Python","tag":null}}}"# => ["<p dir="];
    call_html_tag_sanitized: r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"mizan_render_html","arguments":{"text":"x","tag":"p onclick=evil"}}}"# => ["ponclickevil"];
    call_detect_segments_json: r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"mizan_detect_direction","arguments":{"text":"النتيجة 85%"}}}"# => ["base_direction", "number", "85%"];
    call_detect_base_override: r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"mizan_detect_direction","arguments":{"text":"hello","base":"rtl"}}}"# => ["rtl"];
    call_extra_arguments_ignored: r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":"درس Python","extra":42}}}"# => ["Python", "\"isError\":false"];
}

#[test]
fn call_html_tag_no_attribute_injection() {
    let r = one(r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"mizan_render_html","arguments":{"text":"x","tag":"p onclick=evil"}}}"#);
    assert!(!r.contains(" onclick="), "{r:?}");
}

mcp_error! {
    err_unknown_method: r#"{"jsonrpc":"2.0","id":9,"method":"resources/list"}"# => -32601;
    err_missing_method: r#"{"jsonrpc":"2.0","id":9}"# => -32601;
    err_method_wrong_type: r#"{"jsonrpc":"2.0","id":9,"method":42}"# => -32601;
    err_call_no_params: r#"{"jsonrpc":"2.0","id":6,"method":"tools/call"}"# => -32602;
    err_call_no_arguments: r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"mizan_fix_text"}}"# => -32602;
    err_text_number: r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":42}}}"# => -32602;
    err_text_bool: r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":true}}}"# => -32602;
    err_text_array: r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":["x"]}}}"# => -32602;
    err_text_object: r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":{"x":1}}}}"# => -32602;
    err_text_null: r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":null}}}"# => -32602;
    err_base_number: r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":"x","base":42}}}"# => -32602;
    err_base_uppercase: r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":"x","base":"RTL"}}}"# => -32602;
    err_tag_number: r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"mizan_render_html","arguments":{"text":"x","tag":42}}}"# => -32602;
    err_name_number: r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":42,"arguments":{"text":"x"}}}"# => -32602;
    err_parse_trailing: r#"{"jsonrpc":"2.0","id":1,"method":"ping"} garbage"# => -32700;
    err_parse_unterminated: r#"{"jsonrpc":"2.0","id":1,"method":"pin"# => -32700;
    err_parse_bad_escape: r#"{"jsonrpc":"2.0","id":1,"method":"pin\x67"}"# => -32700;
    err_parse_leading_zero_id: r#"{"jsonrpc":"2.0","id":01,"method":"ping"}"# => -32700;
    err_parse_overflow_id: r#"{"jsonrpc":"2.0","id":1e999,"method":"ping"}"# => -32700;
    err_parse_single_quotes: r#"{'jsonrpc':'2.0'}"# => -32700;
    err_parse_bare_word: "hello" => -32700;
    err_parse_trailing_comma: r#"{"jsonrpc":"2.0","id":1,"method":"ping",}"# => -32700;
}

#[test]
fn err_parse_deep_nesting_no_crash() {
    let line = "[".repeat(5000) + &"]".repeat(5000);
    let r = one(&line);
    assert!(r.contains("-32700"), "{r:?}");
    assert!(r.contains("nesting too deep"), "{r:?}");
}

#[test]
fn err_parse_control_char_in_string() {
    let line = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"pin\u{0001}g\"}";
    let r = one(line);
    assert!(r.contains("-32700"), "{r:?}");
}

mcp_silent! {
    silent_initialized: r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    silent_unknown_notification: r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":1}}"#;
    silent_ping_notification: r#"{"jsonrpc":"2.0","method":"ping"}"#;
    silent_call_notification: r#"{"jsonrpc":"2.0","method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":"درس Python"}}}"#;
}

#[test]
fn session_many_requests_in_order() {
    let r = run_mcp(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":"النتيجة 85% في Python"}}}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"ping"}"#,
    ]);
    assert_eq!(r.len(), 4, "{r:?}");
    assert!(r[0].contains("\"id\":1"), "{:?}", r[0]);
    assert!(r[1].contains("\"id\":2"), "{:?}", r[1]);
    assert!(r[2].contains("85%"), "{:?}", r[2]);
    assert!(r[3].contains("\"id\":4"), "{:?}", r[3]);
}

#[test]
fn session_error_does_not_kill_server() {
    let r = run_mcp(&[
        "{not json",
        r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#,
    ]);
    assert_eq!(r.len(), 2, "{r:?}");
    assert!(r[0].contains("-32700"), "{:?}", r[0]);
    assert!(r[1].contains("\"result\":{}"), "{:?}", r[1]);
}

#[test]
fn session_crlf_lines() {
    let r = run_mcp(&["{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\r"]);
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(r[0].contains("\"result\":{}"), "{:?}", r[0]);
}

#[test]
fn session_long_text() {
    let text = "درس Python ".repeat(500);
    let line = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{{\"name\":\"mizan_fix_text\",\"arguments\":{{\"text\":\"{text}\"}}}}}}"
    );
    let r = one(&line);
    assert!(r.contains("Python"), "long text reply truncated?");
    assert!(r.len() > text.len(), "reply shorter than input");
}

// ---- CLI ----
fn run_cli(args: &[&str]) -> (bool, String, String) {
    let bin = env!("CARGO_BIN_EXE_mizan-mcp");
    let out = Command::new(bin).args(args).output().expect("run cli");
    (
        out.status.success(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

macro_rules! cli_contains {
    ($($name:ident: [$($arg:expr),+] => $needle:expr;)*) => {
        $(#[test]
        fn $name() {
            let (ok, stdout, _) = run_cli(&[$($arg),+]);
            assert!(ok, "cli failed for {:?}", [$($arg),+]);
            assert!(stdout.contains($needle), "{:?} not in {:?}", $needle, stdout);
        })*
    };
}
cli_contains! {
    cli_version_long: ["--version"] => "mizan-mcp 0.2.0";
    cli_version_short: ["-V"] => "mizan-mcp 0.2.0";
    cli_help_long: ["--help"] => "Usage:";
    cli_help_short: ["-h"] => "mizan-mcp fix";
    cli_fix_arabic: ["fix", "النتيجة 85% اليوم"] => "85%";
    cli_fix_joins_words: ["fix", "درس", "Python", "اليوم"] => "Python";
    cli_html_arabic: ["html", "درس Python اليوم"] => "<bdi dir=\"ltr\">Python</bdi>";
    cli_detect_base: ["detect", "مرحبا Python"] => "base: rtl";
    cli_detect_segments: ["detect", "النتيجة 85%"] => "[ltr number]";
    cli_detect_fr: ["detect", "Bonjour محمد"] => "base: ltr";
}

#[test]
fn cli_fix_isolates_present() {
    let (ok, stdout, _) = run_cli(&["fix", "درس Python اليوم"]);
    assert!(ok);
    assert!(stdout.contains('\u{2066}'), "{stdout:?}");
    assert!(stdout.contains('\u{2069}'), "{stdout:?}");
}

#[test]
fn cli_unknown_argument_fails() {
    let (ok, _, stderr) = run_cli(&["frobnicate"]);
    assert!(!ok);
    assert!(stderr.contains("unknown argument"), "{stderr:?}");
}

#[test]
fn cli_fix_no_text_empty_line() {
    let (ok, stdout, _) = run_cli(&["fix"]);
    assert!(ok);
    assert_eq!(stdout, "\n");
}
