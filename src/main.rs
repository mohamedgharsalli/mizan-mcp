//! Mizan MCP server — stdio JSON-RPC (Model Context Protocol).
//!
//! Works with any MCP client / any AI that can call MCP tools.
//! Tools:
//!   mizan_fix_text          mixed text -> bidi-safe plain text (isolates)
//!   mizan_render_html       mixed text -> safe HTML (dir + <bdi>)
//!   mizan_detect_direction  base direction + segments (JSON)
//!
//! Also usable as a CLI: mizan-mcp fix|html|detect "text..."

mod json;

use json::Json;
use std::io::{BufRead, Write};

const PROTOCOL_FALLBACK: &str = "2024-11-05";

fn tool_defs() -> Json {
    let text_prop = Json::obj(vec![
        ("type", Json::Str("string".into())),
        (
            "description",
            Json::Str("Mixed-direction text in logical (reading) order, e.g. Arabic with English/French terms, numbers, code or links.".into()),
        ),
    ]);
    let base_prop = Json::obj(vec![
        ("type", Json::Str("string".into())),
        (
            "enum",
            Json::Arr(vec![Json::Str("rtl".into()), Json::Str("ltr".into())]),
        ),
        (
            "description",
            Json::Str("Optional paragraph base direction. Default: weighted majority of directional runs.".into()),
        ),
    ]);
    let schema = |extra: Vec<(&str, Json)>| {
        let mut props = vec![("text", text_prop.clone()), ("base", base_prop.clone())];
        props.extend(extra);
        Json::obj(vec![
            ("type", Json::Str("object".into())),
            ("properties", Json::obj(props)),
            ("required", Json::Arr(vec![Json::Str("text".into())])),
        ])
    };
    Json::Arr(vec![
        Json::obj(vec![
            ("name", Json::Str("mizan_fix_text".into())),
            (
                "description",
                Json::Str("Make mixed Arabic/other-language text bidi-safe plain text: opposite-direction segments, code, links, emails, Markdown links and numbers like 85%, 14h30, 50 €, +216 20 000 000 are wrapped in Unicode directional isolates so the sentence never flips on screen. Visible characters are unchanged; fenced code blocks pass through untouched; base direction is per paragraph (headings/list items get their own); idempotent — safe to run on already-fixed text. Use on any AI output mixing Arabic/Hebrew with Latin text, numbers, code or links before showing it to the user.".into()),
            ),
            ("inputSchema", schema(vec![])),
        ]),
        Json::obj(vec![
            ("name", Json::Str("mizan_render_html".into())),
            (
                "description",
                Json::Str("Render mixed-direction text as safe HTML: one block element per paragraph with the correct dir and <bdi> isolates around foreign segments, <code dir=ltr> for code spans, dir=ltr links for links/emails/Markdown links, <pre dir=ltr> for fenced code. Not a full Markdown renderer: headings/lists stay literal text with <br> between lines.".into()),
            ),
            (
                "inputSchema",
                schema(vec![(
                    "tag",
                    Json::obj(vec![
                        ("type", Json::Str("string".into())),
                        ("description", Json::Str("Block tag name, default \"p\".".into())),
                    ]),
                )]),
            ),
        ]),
        Json::obj(vec![
            ("name", Json::Str("mizan_detect_direction".into())),
            (
                "description",
                Json::Str("Detect paragraph base direction (weighted majority of directional runs) and list directional segments with kind (text/code/url/email/link/number/fence/break/parabreak). Use to inspect why a sentence flips.".into()),
            ),
            ("inputSchema", schema(vec![])),
        ]),
    ])
}

fn result(id: Json, value: Json) -> Json {
    Json::obj(vec![
        ("jsonrpc", Json::Str("2.0".into())),
        ("id", id),
        ("result", value),
    ])
}

fn error(id: Json, code: i64, message: &str) -> Json {
    Json::obj(vec![
        ("jsonrpc", Json::Str("2.0".into())),
        ("id", id),
        (
            "error",
            Json::obj(vec![
                ("code", Json::Num(code as f64)),
                ("message", Json::Str(message.into())),
            ]),
        ),
    ])
}

fn text_content(text: String) -> Json {
    Json::obj(vec![
        (
            "content",
            Json::Arr(vec![Json::obj(vec![
                ("type", Json::Str("text".into())),
                ("text", Json::Str(text)),
            ])]),
        ),
        ("isError", Json::Bool(false)),
    ])
}

fn call_tool(params: &Json) -> Result<Json, (i64, String)> {
    let name = params
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or((-32602, "missing tool name".to_string()))?;
    let args = params.get("arguments").cloned().unwrap_or(Json::Null);
    let text = args
        .get("text")
        .and_then(|v| v.as_str())
        .ok_or((-32602, "missing required argument: text".to_string()))?;
    // base/tag, when present and non-null, must be strings: a
    // wrong-typed value is an error, never silently ignored.
    for key in ["base", "tag"] {
        if let Some(v) = args.get(key) {
            if *v != Json::Null && v.as_str().is_none() {
                return Err((-32602, format!("{key} must be a string")));
            }
        }
    }
    let base = args.get("base").and_then(|v| v.as_str());
    if let Some(b) = base {
        if b != "rtl" && b != "ltr" {
            return Err((-32602, "base must be \"rtl\" or \"ltr\"".into()));
        }
    }
    match name {
        "mizan_fix_text" => Ok(text_content(mizan_mcp::to_plain(text, base))),
        "mizan_render_html" => {
            let tag = args.get("tag").and_then(|v| v.as_str()).unwrap_or("p");
            let tag: String = tag.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            let tag = if tag.is_empty() { "p".to_string() } else { tag };
            Ok(text_content(mizan_mcp::to_html(text, base, &tag)))
        }
        "mizan_detect_direction" => {
            let base_dir = base.unwrap_or_else(|| mizan_mcp::detect_base_direction(text));
            let segs: Vec<Json> = mizan_mcp::segment_text(text)
                .into_iter()
                .map(|s| {
                    Json::obj(vec![
                        ("text", Json::Str(s.text)),
                        ("direction", Json::Str(s.direction.into())),
                        ("kind", Json::Str(s.kind.into())),
                    ])
                })
                .collect();
            let payload = Json::obj(vec![
                ("base_direction", Json::Str(base_dir.into())),
                ("segments", Json::Arr(segs)),
            ]);
            Ok(text_content(payload.to_string_compact()))
        }
        other => Err((-32602, format!("unknown tool: {other}"))),
    }
}

/// Handle one JSON-RPC message. Returns None for notifications.
fn handle(msg: &Json) -> Option<Json> {
    let method = msg.get("method").and_then(|v| v.as_str()).unwrap_or("");
    let id = msg.get("id").cloned();
    let is_notification = id.is_none();
    let id = id.unwrap_or(Json::Null);
    let params = msg.get("params").cloned().unwrap_or(Json::Null);

    let response = match method {
        "initialize" => {
            let client_proto = params
                .get("protocolVersion")
                .and_then(|v| v.as_str())
                .unwrap_or(PROTOCOL_FALLBACK);
            result(
                id,
                Json::obj(vec![
                    ("protocolVersion", Json::Str(client_proto.into())),
                    (
                        "capabilities",
                        Json::obj(vec![("tools", Json::obj(vec![]))]),
                    ),
                    (
                        "serverInfo",
                        Json::obj(vec![
                            ("name", Json::Str("mizan".into())),
                            ("version", Json::Str(env!("CARGO_PKG_VERSION").into())),
                        ]),
                    ),
                    (
                        "instructions",
                        Json::Str("Mizan makes Arabic mixed with other languages render without flipping. Before showing mixed-direction output, call mizan_fix_text (plain text/chat) or mizan_render_html (HTML).".into()),
                    ),
                ]),
            )
        }
        "ping" => result(id, Json::obj(vec![])),
        "tools/list" => result(id, Json::obj(vec![("tools", tool_defs())])),
        "tools/call" => match call_tool(&params) {
            Ok(v) => result(id, v),
            Err((code, message)) => error(id, code, &message),
        },
        _ if is_notification => return None, // notifications/initialized etc.
        _ => error(id, -32601, &format!("method not found: {method}")),
    };
    if is_notification {
        None
    } else {
        Some(response)
    }
}

fn serve_stdio() {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        if line.trim().is_empty() {
            continue;
        }
        let response = match json::parse(&line) {
            Ok(msg) => handle(&msg),
            Err(e) => Some(error(Json::Null, -32700, &format!("parse error: {e}"))),
        };
        if let Some(resp) = response {
            let _ = writeln!(stdout, "{}", resp.to_string_compact());
            let _ = stdout.flush();
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None => serve_stdio(),
        Some("--version") | Some("-V") => {
            println!("mizan-mcp {}", env!("CARGO_PKG_VERSION"));
        }
        Some("--help") | Some("-h") => {
            println!(
                "mizan-mcp — Mizan bidi-safe text, MCP server (stdio)\n\n\
                 Usage:\n  mizan-mcp                 run MCP server on stdio\n  \
                 mizan-mcp fix \"text\"      print bidi-safe plain text\n  \
                 mizan-mcp html \"text\"     print safe HTML\n  \
                 mizan-mcp detect \"text\"   print base direction + segments\n  \
                 mizan-mcp --version"
            );
        }
        Some(cmd @ ("fix" | "html" | "detect")) => {
            let text = args[1..].join(" ");
            match cmd {
                "fix" => println!("{}", mizan_mcp::to_plain(&text, None)),
                "html" => println!("{}", mizan_mcp::to_html(&text, None, "p")),
                _ => {
                    println!("base: {}", mizan_mcp::detect_base_direction(&text));
                    for s in mizan_mcp::segment_text(&text) {
                        println!("[{} {}] {:?}", s.direction, s.kind, s.text);
                    }
                }
            }
        }
        Some(other) => {
            eprintln!("unknown argument: {other} (try --help)");
            std::process::exit(2);
        }
    }
}
