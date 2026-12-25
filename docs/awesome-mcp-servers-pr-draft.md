# awesome-mcp-servers PR draft — DO NOT SUBMIT YET

Prepared 2026-12-25. Blocked until: (1) Mizan is listed on Glama with a
quality score (badge must resolve), (2) Mohamed Amine gives explicit
go-ahead for a public PR in his name.

## Entry line (one line, alphabetical in its category)

Pick the closest existing category in the current README at submission
time (a text/language/i18n-type section if present; otherwise the
closest utility section). Insert alphabetically by `mohamedgharsalli/…`.

```markdown
- [mohamedgharsalli/mizan-mcp](https://github.com/mohamedgharsalli/mizan-mcp) [![mohamedgharsalli/mizan-mcp MCP server](https://glama.ai/mcp/servers/mohamedgharsalli/mizan-mcp/badges/score.svg)](https://glama.ai/mcp/servers/mohamedgharsalli/mizan-mcp) 🦀 🏠 - Bidi-safe Arabic/mixed-language AI output: prevents RTL/LTR sentences (numbers, code, links) from flipping, via Unicode isolates or HTML `<bdi>`.
```

Emoji check against the whitelist: 🦀 = Rust, 🏠 = local/stdio.
Platform emojis (🍎🪟🐧) only if actually verified on those OSes.

## PR title

```
Add Mizan (mohamedgharsalli/mizan-mcp) — bidi-safe Arabic/mixed-language output
```

(Do not add 🤖🤖🤖 — that opts into the automated-agent fast-track;
this PR should go through normal human review in his name.)

## PR description

```markdown
## Add Mizan — bidi-safe Arabic/mixed-language AI output

Mizan (ميزان) is a local stdio MCP server written in Rust (zero
dependencies) that stops Arabic (or Hebrew) RTL text mixed with
Latin-script text, numbers, percentages, dates, code and links from
flipping/reordering on screen in AI output — e.g. `85%` rendering as
`%85`, or a period jumping to the wrong side of an Arabic sentence.

Tools:
- `mizan_fix_text` — plain text/Markdown with Unicode directional isolates
- `mizan_render_html` — HTML with `dir` + `<bdi>`
- `mizan_detect_direction` — base direction + segment breakdown

Visible characters never change; the transform is idempotent and strips
Trojan-Source bidi controls. 1406 tests pass (`cargo test`).

- Repo: https://github.com/mohamedgharsalli/mizan-mcp
- Glama: https://glama.ai/mcp/servers/mohamedgharsalli/mizan-mcp (listed, claimed, score badge in entry)
- License: proprietary (all rights reserved) — source is public to read and build for personal evaluation per the LICENSE file.

Checklist:
- [x] Server name linked to its repository
- [x] Brief description of functionality
- [x] Categorized under the relevant section
- [x] Alphabetical order maintained within the category
- [x] One server per line
- [x] Emojis from the permitted legend only (🦀 Rust, 🏠 Local)
- [x] Glama score badge after the server link
```

## Submission steps (when unblocked)

```bash
# fork punkpeye/awesome-mcp-servers on GitHub, then:
git clone https://github.com/mohamedgharsalli/awesome-mcp-servers
cd awesome-mcp-servers
git checkout -b add-mizan-mcp
# edit README.md: insert the entry line above, alphabetical in category
git commit -am "Add mohamedgharsalli/mizan-mcp"
git push -u origin add-mizan-mcp
# open PR against punkpeye/awesome-mcp-servers:main with title/body above
```
