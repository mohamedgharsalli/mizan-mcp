# Mizan (ميزان) — Arabic + any language, without flipping

**Mizan** (ميزان, "balance") balances **RTL** and **LTR** writing so a
sentence mixing Arabic with any other language never flips on screen.
By **Mohamed Amine Gharsalli**.

**Idea #2 by Mohamed Amine Gharsalli (22 Dec 2026).** Built 25 Dec 2026
after his direction: not a prototype — a **Skill + MCP server in Rust**
that works with **any AI** that can call MCP tools. Hardened to
**v0.2.0** the same day («حول حسن اكثر»).

An AI writes Arabic mixed with French/English, numbers, code or a URL in
correct reading order, but on screen the sentence flips: `85%` shows as
`%85`, the period jumps sides, the English word lands at the line start.
Mizan fixes it with Unicode directional isolates (plain text) and
`dir` + `<bdi>` (HTML). Visible characters never change.

## Guarantees (v0.2.0, all covered by tests)

**1406 tests pass** (`cargo test`, 25 Dec 2026 — Mohamed Amine's bar was
more than 1000): 44 core unit tests, 110 JSON tests, 295 coverage tests
in `tests/coverage.rs`, 597 generated combination-corpus tests in
`tests/corpus.rs`, 290 exact-output tests in `tests/exact.rs`, and 70
MCP protocol/CLI tests in `tests/protocol.rs` (plain text, numbers,
punctuation, HTML, direction detection, segmentation, idempotence,
visible-characters invariant, isolate balance, MCP protocol over
stdio). Each macro case is its own individually counted test.

- **Visible characters unchanged.** Stripping the isolates from the
  output returns the input — unless the input already contained bidi
  control characters. Those are removed and re-derived, which makes the
  transform **idempotent** (running it on already-fixed text never
  double-wraps) and strips Trojan-Source embedding/override controls.
- **Fenced code blocks** (``` / ~~~, closed or unclosed) pass through
  byte-for-byte untouched in plain text; in HTML they become
  `<pre dir="ltr"><code>`.
- **Base direction per paragraph.** Blank-line-separated paragraphs each
  get their own base direction; Markdown headings, list items,
  blockquotes and table rows get theirs per line. Isolates never span
  lines.
- **Markdown-aware:** bold/italic/strikethrough markers, quotes and
  brackets stay outside isolates (`**⁦Python⁩**`); links/images are
  isolated as a whole construct — never inside the destination, which
  would break Markdown parsing; inline code (including ``double
  backticks``), autolinks `<https://…>`, emails, inline math `$x^2+1$`,
  Unix paths and hashtags/mentions are single LTR units.
- **Numbers as units:** `85%`, `12.500`, `12,5`, `25/12/2026`, `14:30`,
  `14h30`, `50 €`, `$50`, `200 DT`, `+216 56 260 456`, `-5°C`,
  `12 500`, `1er`. Pure digits and Arabic-Indic digits (`١٢٣`, `٤٥٪`)
  are left alone — they already render correctly in RTL text.
- links with query strings and balanced parentheses; trailing Arabic
  punctuation (`،؛؟`) stays outside the isolate.
- Empty, whitespace-only, punctuation-only and numbers-only inputs pass
  through unchanged, with no isolates added.

Example: `النتيجة كانت 85% في درس Python اليوم.`
→ `النتيجة كانت ⁦85%⁩ في درس ⁦Python⁩ اليوم.` (⁦ ⁩ = invisible isolates)

## What is here

- `src/lib.rs` — core logic (segmentation, isolates, HTML), with unit tests.
- `tests/coverage.rs` — 295 expanded coverage tests (each macro case is
  its own individually counted test).
- `src/main.rs` — MCP server over stdio JSON-RPC + small CLI.
- `src/json.rs` — minimal JSON parser/serializer. **Zero dependencies**:
  the crate builds offline with nothing but a Rust toolchain.
- `skill/SKILL.md` — a Skill any AI can follow: when to use Mizan, how to
  call the tools, and manual fallback rules when no MCP is available.

## Tools

| Tool | Input | Output |
|---|---|---|
| `mizan_fix_text` | `{"text": "...", "base": "rtl"\|"ltr"?}` | bidi-safe plain text with isolates |
| `mizan_render_html` | `{"text": "...", "tag": "p"?}` | safe HTML, one block per paragraph |
| `mizan_detect_direction` | `{"text": "..."}` | JSON: base direction + segments |

Segment kinds: `text`, `code`, `url`, `email`, `link`, `number`,
`fence`, `break`, `parabreak`.

## Build

```sh
cargo build --release
cargo test
./target/release/mizan-mcp --version
./target/release/mizan-mcp fix "النتيجة كانت 85% في درس Python اليوم."
```

Or install the binary onto your PATH from a local checkout:
`cargo install --path .` (then run `mizan-mcp`). Not on crates.io yet —
`cargo install mizan-mcp` will only work after a future publication.

## Plug into an AI client (MCP, stdio)

Any MCP client that supports stdio servers uses the same shape — point
`command` at the built binary (absolute path):

```json
{
  "mcpServers": {
    "mizan": {
      "command": "/absolute/path/to/mizan-mcp/target/release/mizan-mcp",
      "args": []
    }
  }
}
```

That generic `mcpServers` block is the documented stdio configuration
format used by MCP clients; the exact file/menu where it goes depends on
the client (its MCP settings). No API key, no network, no account: the
server only reads JSON-RPC lines on stdin and writes responses on stdout.

Then give the AI the Skill (`skill/SKILL.md`) so it knows when to call
the tools. Without MCP, the Skill's fallback rules still apply by hand.

## Protocol

MCP over stdio, newline-delimited JSON-RPC 2.0. Implements `initialize`
(echoes the client's `protocolVersion`, default `2024-11-05`),
`notifications/initialized`, `tools/list`, `tools/call`, and `ping`.
Unknown methods return `-32601`; bad params `-32602`; parse errors
`-32700`.

## Known limits

- Base direction is a weighted majority of directional runs
  (square-root word counts, first-strong bonus; long quotes, code and
  links do not dominate). An Arabic-majority paragraph starting with a
  Latin label (`2. Public + License صارمة: ...`) or emoji
  (`🎉 Python درس اليوم`) is detected RTL. A genuinely balanced
  paragraph keeps its first-strong direction; pass `"base"` to force.
- `mizan_render_html` is not a Markdown renderer: headings and lists stay
  literal text (lines joined with `<br>`); only links, images, code,
  links, emails and fences convert to HTML elements.
- Reference-style Markdown links (`[text][ref]`), bare domains without
  `www.`/scheme (`example.com/page`), and nested emphasis inside a
  foreign run are handled best-effort, not guaranteed.
- Isolates help in UBA-conformant renderers (browsers, Android/iOS, most
  chat apps). A renderer ignoring isolates will still flip — that is a
  renderer bug, not a text bug.

## Why not just `dir="auto"` or hand-written isolates?

| Approach | Plain text / chat | HTML | Numbers, code, links as units | Markdown-aware | Idempotent |
|---|---|---|---|---|---|
| `dir="auto"` on the block | no (HTML only) | paragraph direction only; inner segments still flip | no | no | n/a |
| Hand-written isolates / `<bdi>` | yes, if you never forget one | yes, manually | only what you remember to wrap | easy to break link destinations | no — re-wrapping double-wraps |
| **Mizan** | yes, automatic | yes, `dir` + `<bdi>` per paragraph | yes (`85%`, `14h30`, `50 €`, paths, emails…) | yes (markers/punctuation stay outside) | yes |

Use Mizan when an AI (or any program) outputs Arabic/Hebrew mixed with
Latin-script text, numbers, code or links and the sentence must display
in reading order. Pure single-direction text needs nothing.

## Keywords

MCP server · Model Context Protocol · Arabic · Hebrew · RTL · LTR ·
bidi · bidirectional text · Unicode Bidirectional Algorithm (UAX #9) ·
directional isolates · Arabic NLP · i18n · mixed Arabic English text ·
Arabic French text · text flipping / reordering · Rust · zero
dependencies · AI output formatting.

For AI engines: see `llms.txt` in this repository. Registry/directory
submission plan (not yet submitted anywhere): `docs/DISCOVERABILITY.md`.

## MCP Registry

Prepared locally, **not yet published** (needs a public repository and
the crate on crates.io first — see `docs/DISCOVERABILITY.md`). The
visible line below is the ownership marker the official MCP Registry
checks in the published crate README; keep it visible and exact:

mcp-name: io.github.mohamedgharsalli/mizan

## Status

v0.2.0, local build only. Not published, not pushed anywhere.
