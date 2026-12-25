# Mizan — AI discoverability & registry submission checklist

Prepared locally 2026-12-25. **Nothing has been published, pushed, or
submitted anywhere, and no accounts were created.** This file is the plan
for when Mohamed Amine decides to go public.

## Honest prerequisite (read first)

**Every registry/directory below needs a public repository first**
(or a published package / hosted endpoint). Mizan is currently a local
build only; private-vs-public has not been decided. Until a public repo
exists:

- `server.json` in the repo root is a **placeholder**: namespace
  `io.github.mohamedgharsalli/mizan` (GitHub username `mohamedgharsalli`),
  repository URL `https://github.com/mohamedgharsalli/mizan-mcp` is
  **assumed, not confirmed** — update it if the real repo name differs,
  and remove/update the `_meta` status note before publishing.
- The crate `mizan-mcp` is **not on crates.io**. The official registry
  entry points at that crate, so the crate must be published first
  (see step 1). Do not claim otherwise anywhere.
- License decision interacts with discoverability: directories grade the
  license (Glama), awesome lists expect a public installable repo, and
  publishing a crate / public repo exposes the source. Whatever license
  is chosen, make `LICENSE`, `Cargo.toml` and the README agree before
  submitting — a mismatch reads as low quality to reviewers and scanners.

Recommended order once public: **official MCP Registry first** (other
directories ingest from it), then Glama (needed for the awesome list
badge), then awesome-mcp-servers PR, then mcp.so / Smithery as optional
extras. PulseMCP currently needs no action (paused, ingests registry).

---

## 1. Official MCP Registry (do this first)

- Registry: https://registry.modelcontextprotocol.io
- Quickstart: https://modelcontextprotocol.io/registry/quickstart
- Package types (incl. Cargo): https://modelcontextprotocol.io/registry/package-types
- server.json schema (current): https://static.modelcontextprotocol.io/schemas/2025-12-11/server.schema.json
- Requirements reference: https://github.com/modelcontextprotocol/registry/blob/main/docs/reference/server-json/official-registry-requirements.md

Facts (official docs, checked 2026-12-25):

- The registry is **metadata only** — it does not host code. The package
  must already be published (for Mizan: the crate on crates.io) before
  publishing the registry entry. It is still in **preview**: breaking
  changes / data resets are possible before GA.
- `server.json` required root fields: `name`, `description`
  (**max 100 characters** — ours is 87), `version`. Name shape is
  reverse-DNS + slash: `io.github.<username>/<server>`. Versions are
  immutable/unique per publish; ranges like `^1.2.3` are rejected.
- Namespace verification: GitHub auth (`mcp-publisher login github`,
  device-code flow) grants `io.github.mohamedgharsalli/*`. Domain auth
  (DNS TXT on the apex, or `/.well-known/mcp-registry-auth`) would give a
  reverse-DNS namespace instead — not needed for a personal project.
  Note: namespace checks have been case-sensitive; keep the exact case
  of the GitHub login in `name`, the README marker, and the login.
- Cargo is a supported package type: `"registryType": "cargo"`, only
  `https://crates.io` as `registryBaseUrl`, no `runtimeHint`
  (`cargo install` puts the binary on PATH; clients invoke it by name).
  Alternative: `"registryType": "mcpb"` (prebuilt bundle via GitHub
  Releases, needs `fileSha256`) if "no Rust toolchain" matters more.
- **Package ownership marker (cargo gotcha):** the registry checks for
  `mcp-name: io.github.mohamedgharsalli/mizan` in the crate README **as
  rendered on crates.io**. crates.io strips HTML comments, so the marker
  must be **visible Markdown text** (already added to README.md — keep
  it, on its own line, exact match with `server.json` `name`).
- Publishing flow: install `mcp-publisher` (Homebrew
  `brew install mcp-publisher`, or the release tarball from
  https://github.com/modelcontextprotocol/registry/releases/latest/download/
  — see quickstart), then from the repo root:
  `mcp-publisher validate` → `mcp-publisher login github` →
  `mcp-publisher publish`. Verify with
  `curl "https://registry.modelcontextprotocol.io/v0.1/servers?search=io.github.mohamedgharsalli/mizan"`.
  Later releases can automate this in GitHub Actions with OIDC
  (`mcp-publisher login github-oidc`, `id-token: write`), publishing the
  crate first so the marker is live when the registry checks.

Checklist:

- [ ] Public GitHub repo exists; `server.json` `repository.url` updated to the real URL; `_meta` placeholder note removed.
- [ ] Crate published on crates.io at the exact version in `server.json` (both `version` fields), README marker visible in the published crate.
- [ ] `mcp-publisher validate` passes; login as `mohamedgharsalli`; publish; verify via the API search above.

## 2. Glama (needed for the awesome-list badge)

- Directory / submit: https://glama.ai/mcp/servers (Add Server; account required)
- `glama.json` schema: https://glama.ai/mcp/schemas/server.json

Facts: Glama lists stdio servers from a **public GitHub repo** ("Runs
from source") or hosted HTTPS endpoints; submissions are reviewed.
Claiming uses `glama.json` in the repo root listing the maintainer's
GitHub username — **prepared locally** (`glama.json` in repo root).
Glama builds the server (a **Dockerfile in the repo / configured in
Glama admin** is how it builds and introspects stdio servers:
`initialize` + `tools/list`), then assigns a quality score: Tool
Definition Quality (70% — purpose clarity, usage guidelines, behavioral
transparency, parameter semantics, conciseness, contextual completeness)
+ Server Coherence (30%). License, README and tool descriptions feed the
grades. Glama also syncs entries from the official registry, but the
repo-based listing is the one that produces the score badge
`https://glama.ai/mcp/servers/<owner>/<repo>/badges/score.svg`.

Checklist:

- [ ] Public repo with `glama.json`, README, license file.
- [ ] Add a Dockerfile that builds the Rust binary and runs it on stdio, e.g. multi-stage `rust:slim` → `cargo build --release` → copy `mizan-mcp` into a slim runtime image, `ENTRYPOINT ["mizan-mcp"]`. (Not added yet — decide with the public-repo step; test the build before submitting.)
- [ ] Submit repo URL at https://glama.ai/mcp/servers, claim ownership, check the score page, fix tool-description findings if any.

## 3. awesome-mcp-servers (punkpeye)

- List: https://github.com/punkpeye/awesome-mcp-servers
- Contributing: https://github.com/punkpeye/awesome-mcp-servers/blob/main/CONTRIBUTING.md

Facts: curated list for servers with a **public GitHub repository** you
install and run yourself (remote-only servers go to a different list).
Contribution = fork → branch → edit `README.md` → PR. Entry must be in
the right category, alphabetical within it, one line, format:
`- [owner/repo](https://github.com/owner/repo) [![owner/repo MCP server](https://glama.ai/mcp/servers/owner/repo/badges/score.svg)](https://glama.ai/mcp/servers/owner/repo) 🦀 🏠 - One-sentence description.`
(🦀 = Rust, 🏠 = local/stdio; add platform emojis only if true.)
CI (`check-glama.yml`) validates the Glama badge and emoji; merge is
gated on the server being **evaluated by Glama with a quality score
set** — so Glama (step 2) must come first. Pick the closest existing
category at submission time (check the current README headings; a
text/language/i18n-type category if present).

Draft entry (fill in real repo name; do not submit before Glama score exists):

```markdown
- [mohamedgharsalli/mizan-mcp](https://github.com/mohamedgharsalli/mizan-mcp) [![mohamedgharsalli/mizan-mcp MCP server](https://glama.ai/mcp/servers/mohamedgharsalli/mizan-mcp/badges/score.svg)](https://glama.ai/mcp/servers/mohamedgharsalli/mizan-mcp) 🦀 🏠 - Bidi-safe Arabic/mixed-language AI output: prevents RTL/LTR sentences (numbers, code, links) from flipping, via Unicode isolates or HTML `<bdi>`.
```

## 4. Smithery (optional; re-check status before investing)

- Publish docs: https://smithery.mintlify.dev/docs/build/publish
- Publish flow: https://smithery.ai/new

Facts: current Smithery publishing is (a) **URL** — a public HTTPS
Streamable-HTTP endpoint Smithery proxies to, scanned automatically for
tools/prompts/resources; or (b) **Local (MCPB bundle)** — a `.mcpb`
bundle clients download and run over stdio. The old `smithery.yaml`
GitHub-repo flow is gone; do not add one expecting the old behavior.
Mizan is stdio-only today, so Smithery means building an MCPB bundle
(manifest + binary) or hosting an HTTP variant — real extra work.
Some late-2026 directory roundups report Smithery changes (hosting/CLI
wind-down) that conflict with its docs; **re-verify on smithery.ai
before spending time here**. Lower priority than steps 1–3.

## 5. mcp.so (optional; paid-first)

- Submit: https://mcp.so/submit
- Free route reported by directory roundups: comment/issue in https://github.com/chatmcp/mcpso/issues/1

Facts (its own submit page, checked via search 2026-12-25): enter a
**public GitHub repository URL**; it auto-fetches description and
install config from the README (so README first paragraph + a clear
install/config block matter). The form leads with paid one-time
listings ($69 Standard instant/verified/dofollow, $99 Launch Boost at
check time; prices change). A free GitHub-issue route is reported by
third-party roundups but not shown on the form — verify before relying
on it. Recommendation: free route only, if at all; do not pay for
placement for a first release.

## 6. PulseMCP (no action now)

- Submit page: https://www.pulsemcp.com/submit

Facts: submissions and listing changes are **paused** (notice last
updated 2026-09-03, still paused at Dec 2026 checks). Its own advice:
publish to the **official MCP Registry**; PulseMCP will pick it up
automatically when submissions reopen. So step 1 covers PulseMCP.

---

## GitHub discoverability (set these the day the repo goes public)

GitHub repository search reads **name, description and topics** by
default — the README is only searched with the `in:readme` qualifier
(sources: https://codetrendy.com/blog/github-repository-topics-description-search
and https://orviqa.dev/blog/github-repository-seo, both summarizing
GitHub Docs). External search engines / AI crawlers do read the rendered
README, so the opening lines matter there.

Suggested repo name: `mizan-mcp` (contains the searchable `mcp`).
Suggested description (About box, ≤350 chars):

> Mizan (ميزان): MCP server in Rust that makes Arabic mixed with English/French, numbers, code and links bidi-safe — no more RTL/LTR sentences flipping on screen. Unicode isolates for plain text, dir + <bdi> for HTML. Zero dependencies.

Suggested topics (max 20, lowercase/hyphens; pick ~12 accurate ones):

`mcp`, `mcp-server`, `model-context-protocol`, `arabic`, `rtl`, `bidi`,
`bidirectional-text`, `unicode`, `i18n`, `arabic-nlp`, `rust`,
`ai-tools`, `text-processing`, `hebrew`

Also: social preview image (1280×640) under Settings → Social preview;
a tagged release (directories and humans both read releases as a
maintenance signal); CI badge only once CI actually runs (no fake
badges).

## README structure (mostly done; keep this shape)

1. H1 with name + one-line problem statement containing keywords
   (Arabic, RTL/LTR, flipping, MCP) — first paragraph is what
   directories and AI engines quote.
2. Example input → output near the top.
3. Tools table (`## Tools` heading + table — scrapers look for this).
4. Install + copy-paste MCP client config block near the top
   (`mcpServers` JSON); after crates.io publication add
   `cargo install mizan-mcp` and keep it accurate.
5. Guarantees / known limits (honesty reads as quality to reviewers).
6. Keywords section + visible `mcp-name:` marker line (registry
   ownership; do not hide it in an HTML comment — crates.io strips those).
7. Comparison table (manual isolates vs `dir="auto"` vs Mizan) —
   helps AI engines answer "which tool for X" questions.

## llms.txt

`llms.txt` in the repo root follows the llmstxt.org proposal
(https://llmstxt.org/): H1 title, blockquote summary, detail paragraphs,
H2 sections of `- [name](url): note` links. It is a **proposal, not a
standard** — reading it is up to each AI tool; its proven consumers are
agents pointed at it (coding agents, doc tools), not search ranking.
In a repo it still helps any AI that fetches the repo understand and
recommend Mizan accurately, including its not-yet-published status.
If a docs site is ever hosted, serve the same file at the site root
`/llms.txt` and update links to absolute URLs.

## Tool descriptions = ranking/selection surface

Once connected, a model chooses tools from `name`, `description` and
`inputSchema` alone; directories also score them (Glama TDQS above).
Guidance: verb-led names, description answering what/when/what-comes-back/
what-it-does-not-do, per-parameter descriptions, enums for closed sets
(source: https://mcpshipyard.com/guides/writing-mcp-tool-descriptions-models-pick).
Mizan's current tool definitions already follow this (specific
`mizan_*` names, when-to-use guidance, `base` enum, described params).
Keep them that way in any edit; if Glama scores a tool low, fix the
description text, not the tool count.

## What NOT to do

- No fake badges, star counts, download claims, or "listed on X" claims
  before they are true. Placeholders must say PLACEHOLDER.
- No keyword stuffing / marketing copy in registry descriptions
  (100-char limit; spam is a moderation category).
- Do not pay for directory placement as a first step; free routes cover
  the registries that matter (official, Glama, awesome list, PulseMCP
  via registry).
- Do not publish the crate/repo under a license that contradicts the
  intended protection decision — going public is the decision point.

## Sources

- Official MCP Registry quickstart: https://modelcontextprotocol.io/registry/quickstart
- Official package types (Cargo marker gotcha): https://modelcontextprotocol.io/registry/package-types
- Registry preview announcement: https://blog.modelcontextprotocol.io/posts/2025-09-08-mcp-registry-preview/
- Smithery publish docs: https://smithery.mintlify.dev/docs/build/publish
- Glama servers / submit: https://glama.ai/mcp/servers
- mcp.so submit: https://mcp.so/submit
- PulseMCP submit (paused notice): https://www.pulsemcp.com/submit
- awesome-mcp-servers: https://github.com/punkpeye/awesome-mcp-servers
- llms.txt proposal: https://llmstxt.org/ (explained: https://knownbyllm.com/learn/llms-txt-spec-explained)
- GitHub search fields: https://codetrendy.com/blog/github-repository-topics-description-search ; https://orviqa.dev/blog/github-repository-seo
- Directory landscape cross-checks (Dec 2026): https://justmcp.openany.si/guides/where-to-submit-mcp-server/ ; https://stormproofmcp.com/where-to-submit-mcp-server ; https://agentmcpdirectory.com/guides/get-listed-in-registries
- Tool description guidance: https://mcpshipyard.com/guides/writing-mcp-tool-descriptions-models-pick
