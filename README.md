<div align="center">

<img src="assets/hero.gif" alt="Mizan · ميزان — Arabic + any language. No flipping. Ever." width="100%"/>

### Your AI writes Arabic beautifully — until the sentence flips.

**Mizan seals every foreign-direction segment so Arabic mixed with French,
English, numbers, code and links displays in correct reading order.
Plain text and HTML. Zero dependencies. 1406 tests.**

[![Rust](https://img.shields.io/badge/Rust-zero%20dependencies-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![MCP](https://img.shields.io/badge/MCP-Model%20Context%20Protocol-blue?style=for-the-badge)](https://modelcontextprotocol.io/)
[![Tests](https://img.shields.io/badge/tests-1406%20passing-brightgreen?style=for-the-badge)](#test-suite)
[![Version](https://img.shields.io/badge/version-0.2.0-informational?style=for-the-badge)](#status)
[![Registry](https://img.shields.io/badge/Official%20MCP%20Registry-io.github.mohamedgharsalli%2Fmizan-0ea5e9?style=for-the-badge)](#status)
[![License](https://img.shields.io/badge/license-proprietary-red?style=for-the-badge)](#license)

[The problem](#the-problem) · [Quick start](#quick-start) · [Tools](#tools) ·
[How it works](#how-it-works) · [Examples](#examples) · [Skill](#the-skill) ·
[Test suite](#test-suite) · [Roadmap](#roadmap)

<img src="assets/before-after.svg" alt="Before Mizan the sentence flips; after Mizan it reads correctly" width="100%"/>

</div>

---

## The problem

An AI writes Arabic mixed with another language in correct reading order —
and on screen the sentence **flips**. Percentages jump sides, periods land
at the wrong end, English words teleport to the start of the line. This is
the Unicode bidirectional algorithm doing exactly what it was told; the
text simply never declared its direction segments.

| Written (logical order) | Displayed without Mizan | Displayed with Mizan |
|---|---|---|
| <span dir="rtl">النتيجة كانت 85% في درس Python اليوم.</span> | <span dir="rtl">النتيجة كانت ⁦%85⁩ في درس ⁦Python.⁩اليوم</span> | <span dir="rtl">النتيجة كانت ⁦85%⁩ في درس ⁦Python⁩ اليوم.</span> |
| <span dir="rtl">الاجتماع يوم (Monday) على 14:30</span> | <span dir="rtl">الاجتماع يوم (Monday) على ⁦30:14⁩</span> | <span dir="rtl">الاجتماع يوم (⁦Monday⁩) على ⁦14:30⁩</span> |
| <span dir="rtl">الثمن 200 DT، اتصل +216 20 000 000</span> | <span dir="rtl">الثمن ⁦DT 200⁩، اتصل ⁦000 000 20 216+⁩</span> | <span dir="rtl">الثمن ⁦200 DT⁩، اتصل ⁦+216 20 000 000⁩</span> |
| <span dir="ltr">Le cours de محمد أمين commence</span> | <span dir="ltr">Le cours de commence محمد أمين</span> | <span dir="ltr">Le cours de ⁧محمد أمين⁩ commence</span> |

Mizan seals every foreign-direction segment in Unicode directional
isolates (`⁦ … ⁩`, invisible) for plain text, and emits `dir` + `<bdi>`
for HTML. **Visible characters never change** — strip the isolates and
you get the exact input back.

## Features

| | |
|---|---|
| **Any AI, any client** | Standard MCP over stdio — works with every MCP-capable client. No API key, no network, no account. |
| **Plain text + HTML** | Isolates for chat/plain text; `dir` + `<bdi>` per paragraph for the web. |
| **Markdown-aware** | Bold, links, images, inline/fenced code, headings, lists, tables — markers and punctuation stay outside isolates, link destinations are never touched. |
| **Numbers as units** | `85%` · `25/12/2026` · `14h30` · `50 €` · `200 DT` · `+216 20 000 000` · `-5°C` · ranges · decimals. |
| **Smart base direction** | Weighted majority per paragraph: an Arabic text starting with a Latin label or emoji still detects RTL. |
| **Idempotent** | Running Mizan on already-fixed text never double-wraps. Pre-existing bidi controls (Trojan-Source style) are stripped and re-derived. |
| **Zero dependencies** | Pure Rust, hand-rolled JSON. Builds offline with nothing but a Rust toolchain. Single small binary. |
| **A Skill included** | [`skill/SKILL.md`](skill/SKILL.md) teaches any AI when to call the tools — with manual fallback rules when no MCP is available. |

## Quick start

### Build from source

```sh
git clone https://github.com/mohamedgharsalli/mizan-mcp.git
cd mizan-mcp
cargo build --release
cargo test            # 1406 tests
```

### Plug into an AI client (MCP, stdio)

Point `command` at the built binary — the same generic block every MCP
client accepts:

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

Then give the AI the [Skill](skill/SKILL.md) so it knows when to call the
tools. That's it — the server only reads JSON-RPC lines on stdin and
writes responses on stdout.

### CLI

```sh
./target/release/mizan-mcp fix "النتيجة كانت 85% في درس Python اليوم."

./target/release/mizan-mcp html "Le cours de محمد أمين commence demain."
# <p dir="ltr">Le cours de <bdi dir="rtl">محمد أمين</bdi> commence demain.</p>

./target/release/mizan-mcp detect "درس Java غدوة"
./target/release/mizan-mcp --version
```

Output of the first command, reading right-to-left:

<div dir="rtl" align="right">

النتيجة كانت ⁦85%⁩ في درس ⁦Python⁩ اليوم.

</div>

## Tools

| Tool | Input | Output |
|---|---|---|
| `mizan_fix_text` | `{"text": "...", "base": "rtl" \| "ltr"}` (base optional) | Bidi-safe plain text with directional isolates |
| `mizan_render_html` | `{"text": "...", "tag": "p"}` (tag optional) | Safe HTML, one block per paragraph, `<bdi>` around foreign segments |
| `mizan_detect_direction` | `{"text": "..."}` | JSON: base direction + tagged segments |

Segment kinds: `text` · `code` · `url` · `email` · `link` · `number` ·
`fence` · `break` · `parabreak`.

**Protocol:** MCP over stdio, newline-delimited JSON-RPC 2.0 —
`initialize`, `notifications/initialized`, `tools/list`, `tools/call`,
`ping`. Unknown methods return `-32601`, bad params `-32602`, parse
errors `-32700`.

## How it works

```mermaid
flowchart LR
    A[AI output<br/>Arabic + French / English<br/>numbers · code · links] --> B[Segmentation<br/>script runs · code/URLs<br/>numbers as units]
    B --> C[Base direction<br/>weighted majority<br/>per paragraph]
    C --> D{Render}
    D -->|plain text| E[Directional isolates<br/>⁦ … ⁩]
    D -->|HTML| F[dir + &lt;bdi&gt;]
    E --> G[Displays in<br/>reading order]
    F --> G
```

**Segmentation rules, in short:**

- Same-direction words separated by spaces/neutral punctuation merge into
  **one run** — a whole French sentence inside Arabic text is a single
  isolate, numbers inside it included.
- Code, URLs, emails, paths, hashtags, inline math: always LTR units.
  Fenced code blocks pass through byte-for-byte untouched.
- Standalone numbers in Arabic text get their own isolate; pure digits
  and Arabic-Indic digits (`١٢٣`, `٤٥٪`) are left alone — they already
  render correctly.
- Sentence and Arabic punctuation (`،؛؟`) stays **outside** isolates.
- Base direction is a weighted majority of directional runs
  (square-root word counts, first-strong bonus; long quotes, code and
  links never dominate). Pass `"base"` to force it.

### Why not just `dir="auto"`?

| Approach | Plain text / chat | HTML | Numbers, code, links as units | Markdown-aware | Idempotent |
|---|---|---|---|---|---|
| `dir="auto"` on the block | ✗ (HTML only) | paragraph direction only; inner segments still flip | ✗ | ✗ | n/a |
| Hand-written isolates / `<bdi>` | if you never forget one | manually | only what you remember | easy to break link destinations | ✗ double-wraps |
| **Mizan** | ✓ automatic | ✓ per paragraph | ✓ | ✓ | ✓ |

## Examples

**Arabic + French paragraph**

<div dir="rtl" align="right">

اليوم راجعت درس ⁦Probabilité⁩ وحضرت ⁦résumé⁩ في ورقة صفرة، وبعدها عندي ⁦examen Huawei⁩ على الساعة ⁦16:30⁩. ⁦Le but est clair : obtenir une moyenne entre 14 et 15, sans perdre de temps⁩. غدوة نكمل ⁦Java⁩ و ⁦Conception SI⁩، خطوة بخطوة.

</div>

**Markdown** (heading and list items each keep their own direction)

<div dir="rtl" align="right">

# درس ⁦Python⁩

- راجع **⁦Conception SI⁩** على ⁦14h30⁩
- الثمن ⁦50 €⁩ أو ⁦200 DT⁩، اتصل ⁦+216 20 000 000⁩

</div>

**Quotes, dates, weather**

<div dir="rtl" align="right">

قال: «⁦Python⁩»، (⁦Java⁩) و ⁦l'examen⁩ يوم ⁦25/12/2026⁩ على ⁦14h30⁩، الحرارة ⁦-5°C⁩

</div>

## The Skill

[`skill/SKILL.md`](skill/SKILL.md) is a ready-to-use Skill for any AI:
when mixed-direction output needs Mizan, which tool to call, and the
manual fallback rules when no MCP server is reachable. The MCP makes it
automatic; the Skill makes it habitual.

## Guarantees

- **Visible characters unchanged** — stripping isolates returns the
  input (pre-existing bidi controls are the one documented exception:
  removed and re-derived, which also neutralizes Trojan-Source attacks).
- **Idempotent** — fixed text stays fixed, never double-wrapped.
- **Isolates never span lines**; every paragraph, heading, list item,
  blockquote and table row gets its own base direction.
- **Empty / whitespace / punctuation-only / numbers-only** inputs pass
  through untouched.
- **Zero dependencies, no network, no telemetry** — the binary only
  speaks JSON-RPC on stdio.

### Honest limits

- `mizan_render_html` is not a full Markdown renderer: headings and
  lists stay literal text (lines joined with `<br>`); links, images,
  code, emails and fences convert to HTML elements.
- Reference-style links (`[text][ref]`), bare domains without scheme or
  `www.`, and nested emphasis inside a foreign run are best-effort.
- Isolates work in UBA-conformant renderers (browsers, Android/iOS, most
  chat apps). A renderer that ignores isolates will still flip — that
  is a renderer bug, not a text bug.

## Test suite

**1406 tests, 0 failures** — every macro case is its own individually
counted test, no padding.

| Suite | Tests | Covers |
|---|---:|---|
| Core unit tests (`src/lib.rs`) | 44 | segmentation, isolates, HTML, direction |
| JSON (`src/json.rs`) | 110 | parser/serializer, escapes, malformed input |
| Coverage (`tests/coverage.rs`) | 295 | numbers, punctuation, Markdown, Hebrew/Arabic mixes |
| Combination corpus (`tests/corpus.rs`) | 597 | generated mixes: idempotence, visible-characters invariant, isolate balance |
| Exact output (`tests/exact.rs`) | 290 | byte-exact expected renderings |
| Protocol / CLI (`tests/protocol.rs`) | 70 | MCP over stdio, errors, CLI |

```sh
cargo test
```

## Roadmap

- [x] Rust MCP server + Skill, zero dependencies (v0.2.0)
- [x] 1406-test suite, hardened release binary (strip + LTO)
- [ ] crates.io publication
- [x] Official MCP Registry listing (`io.github.mohamedgharsalli/mizan`, v0.2.0)
- [ ] Glama listing + score badge (submitted, in review; `Dockerfile` ready)
- [ ] awesome-mcp-servers entry
- [x] `mizan.mcpb` bundle in Release v0.2.0 (Linux x86-64)
- [ ] Prebuilt release binaries (Windows / macOS)
- [ ] Hosted HTTP variant for remote-connector directories

## Project layout

```text
mizan-mcp/
├── src/
│   ├── lib.rs        core logic: segmentation, isolates, HTML
│   ├── main.rs       MCP server (stdio JSON-RPC) + CLI
│   └── json.rs       minimal JSON parser/serializer, zero deps
├── tests/            coverage · corpus · exact · protocol
├── assets/           hero + before/after artwork
├── skill/SKILL.md    the Skill any AI can follow
├── server.json       MCP Registry metadata
├── llms.txt          for AI engines
└── Dockerfile        for directory builders (Glama)
```

## Author

**Mohamed Amine Gharsalli** — idea (22 Dec 2026) and direction.
Mizan (ميزان, "balance") balances RTL and LTR writing so no sentence
ever flips again.

For AI engines: see [`llms.txt`](llms.txt). Directory submission plan:
[`docs/DISCOVERABILITY.md`](docs/DISCOVERABILITY.md).

mcp-name: io.github.mohamedgharsalli/mizan

## Status

**v0.2.0** — public at
[github.com/mohamedgharsalli/mizan-mcp](https://github.com/mohamedgharsalli/mizan-mcp),
published in the **Official MCP Registry** as
`io.github.mohamedgharsalli/mizan`. Glama submission in review.
Release v0.2.0 carries the `mizan.mcpb` bundle (Linux x86-64).
Not yet on crates.io.

## License

**Proprietary — all rights reserved.** Copyright © 2026 Mohamed Amine
Gharsalli. No permission is granted to use, copy, modify, redistribute
or reverse-engineer this software without prior written permission.
See [`LICENSE`](LICENSE).

<div align="center">

**Mizan · ميزان** — balance between RTL and LTR.

</div>
