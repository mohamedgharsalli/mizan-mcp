# Mizan — discoverability status (2026-12-25)

Goal (Mohamed Amine): when someone asks ChatGPT, Claude or any AI engine
for a tool that stops Arabic/mixed-language text flipping, it recommends
Mizan. Honest framing: **no submission guarantees a recommendation.**
What submissions do is put Mizan into the indexes AI engines and MCP
clients actually read (official MCP Registry → aggregators like GitHub's
MCP Registry, PulseMCP, Glama connectors), plus the human/AI-readable
surfaces (GitHub README/topics, llms.txt, awesome lists). Ranking then
depends on usage, stars, maintenance and description quality over time.

Repo state: **public** at https://github.com/mohamedgharsalli/mizan-mcp
(commit cff503b), strict proprietary LICENSE, 1406 tests. Local fixes
made 2026-12-25 after going public (not yet pushed — see "push first"):
`server.json` placeholder note removed, README/llms.txt status corrected
to public, `Dockerfile` added for Glama.

## Push first (one command, needs go-ahead)

Local edits above are not on GitHub yet. Push them before any submission,
so registries read the corrected files:

```bash
cd ~/workspace/mizan-mcp   # or wherever the checkout is
git add server.json README.md llms.txt Dockerfile docs/DISCOVERABILITY-STATUS.md docs/awesome-mcp-servers-pr-draft.md
git commit -m "Discoverability: public status, Dockerfile for Glama, registry metadata"
git push
```

## 1. Official MCP Registry — prepared, blocked on crates.io

Verified against the live schema
(https://static.modelcontextprotocol.io/schemas/2025-12-11/server.schema.json)
and current guides (checked 2026-12-25):

- `server.json` is schema-valid in shape: `name`
  `io.github.mohamedgharsalli/mizan` (reverse-DNS + slash; GitHub-auth
  namespace `io.github.mohamedgharsalli/*`), `description` 87/100 chars,
  `version` 0.2.0, `repository.url` = the real public repo, one package:
  `registryType: cargo`, `identifier: mizan-mcp`,
  `registryBaseUrl: https://crates.io`, `transport: stdio`. No `remotes`
  (correct: stdio binary, no hosted endpoint). Name choice `mizan` vs
  `mizan-mcp` is free either way; `mizan` is already the marker in the
  README, keep it.
- **Blocker:** the registry is metadata-only and validates against the
  *published* package. The crate `mizan-mcp` is **not on crates.io yet**,
  so `mcp-publisher publish` would fail validation today. The visible
  ownership marker `mcp-name: io.github.mohamedgharsalli/mizan` is already
  in README.md (crates.io strips HTML comments, so it must stay visible).
- crates.io publishing needs a crates.io account + API token (his action,
  one-time; sign in with GitHub at https://crates.io). Note the tension:
  publishing the crate exposes the source tarball under the proprietary
  LICENSE — same exposure as the public repo, no new leak. Alternative
  that avoids crates.io: an `mcpb` bundle attached to a GitHub Release
  (`registryType: mcpb`, identifier = release download URL, `fileSha256`
  required) — more packaging work, per-platform binaries.
- Exact commands once the crate exists:

```bash
# one-time: crates.io account + token, then
cargo publish            # publishes mizan-mcp 0.2.0 with the marker README
# install publisher (Homebrew or release tarball from
# https://github.com/modelcontextprotocol/registry/releases)
brew install mcp-publisher
cd ~/workspace/mizan-mcp
mcp-publisher validate
mcp-publisher login github     # device-code flow as mohamedgharsalli
mcp-publisher publish
curl "https://registry.modelcontextprotocol.io/v0.1/servers?search=io.github.mohamedgharsalli/mizan"
```

Payoff: aggregators sync from the official registry (GitHub's MCP
Registry at github.com/mcp lists registry servers automatically;
PulseMCP says it will import from it when submissions reopen; Glama
connectors scrape it). This is the single highest-leverage submission.

## 2. Glama — manual submit, Dockerfile now ready

- Glama server listings do **not** auto-index a new GitHub repo:
  submit at https://glama.ai/mcp/servers → Add Server (GitHub sign-in,
  human/automated review), then claim via the `glama.json` already in the
  repo root (`maintainers: ["mohamedgharsalli"]`).
- Scoring needs Glama to build and introspect the server: it uses a
  Dockerfile (repo or admin page). `Dockerfile` added locally
  (multi-stage rust:slim → slim runtime, stdio entrypoint, no secrets).
  Test `docker build .` before submitting if Docker is available.
- Proprietary license will grade lower on Glama's license axis than MIT;
  that is the accepted cost of the protection decision. Tool-definition
  quality (70% of score) should be strong: descriptions already state
  what/when/returns.
- Exact steps for him (one-click-ish, ~5 min): push first (above) →
  https://glama.ai/mcp/servers → Add Server → repo URL
  `https://github.com/mohamedgharsalli/mizan-mcp`, name `mizan`,
  description from server.json → sign in with GitHub to claim → provide
  the Dockerfile if asked → wait for score → badge URL becomes
  `https://glama.ai/mcp/servers/mohamedgharsalli/mizan-mcp/badges/score.svg`.

## 3. awesome-mcp-servers — draft ready, do not submit before Glama

Requirements (CONTRIBUTING + CI `check-glama.yml`, rechecked 2026-12-25):
public installable repo, fork → branch → one-line entry in the right
category, alphabetical, Glama score badge mandatory and resolving,
emojis from the whitelist only (🦀 Rust, 🏠 local; 🏎️ is Go — an earlier
draft note saying otherwise was wrong). Merge is gated on a Glama quality
score existing, so Glama (step 2) must come first.
Exact entry line + PR title/body: `docs/awesome-mcp-servers-pr-draft.md`.
Opening the PR is a public action in his name — **prepared, not
submitted; needs his explicit go-ahead.**

## 4. GitHub repo metadata — needs his PC browser (connector cannot)

The GitHub connector here has no topics/description write tool, so set
these in the repo About box (gear icon) on his PC:

- Description: `Mizan (ميزان): MCP server in Rust that makes Arabic mixed with English/French, numbers, code and links bidi-safe — no more RTL/LTR sentences flipping. Unicode isolates for plain text, dir + <bdi> for HTML. Zero dependencies, 1406 tests.`
- Website: leave empty until a docs site exists (or the Glama page once listed).
- Topics (12): `mcp` `mcp-server` `model-context-protocol` `arabic`
  `rtl` `bidi` `bidirectional-text` `unicode` `i18n` `arabic-nlp`
  `rust` `ai-tools`
- Also: social preview image 1280×640 (Settings → Social preview) and a
  `v0.2.0` tagged release — both are maintenance/quality signals
  directories and AI crawlers read.

## 5. Other registries (free, automatic or low-effort)

- **GitHub MCP Registry** (github.com/mcp): automatic once in the
  official registry. No separate submission.
- **PulseMCP**: submissions paused (notice 2026-09-03); says it will
  import from the official registry. No action.
- **Glama connectors**: scraped from the official registry (~1h).
  Automatic after step 1; the repo-based Glama server listing (step 2)
  is separate and produces the score badge.
- **mcp.so**: submission form leads with paid placement ($69+ reported);
  a free GitHub-issue route is reported but unverified. Recommendation:
  skip or free-only, never pay for a first listing.
- **Smithery**: hosting/CLI shut down 2026-10-31; directory-only now, no
  published submission process. Skip.
- **Claude Connectors Directory / ChatGPT directory**: reviewed,
  in-app directories — but they list hosted/remote connectors, not local
  stdio binaries. Not applicable unless Mizan gets a hosted HTTP variant.
- **Docker MCP Catalog**: PR-based, expects a Docker image; possible
  later with the new Dockerfile, lower priority than steps 1–3.

## What needs Mohamed Amine (in order)

1. Go-ahead to push the local discoverability fixes (or push himself).
2. Set About description + topics on his PC (2 minutes, text above).
3. crates.io account + `cargo publish` (or choose the mcpb-bundle route).
4. `mcp-publisher login github` + `publish` (device code needs him).
5. Glama Add Server + claim (GitHub sign-in).
6. Explicit go-ahead for the awesome-mcp-servers PR (draft ready).

Nothing above was submitted, no accounts created, no PR opened.

## Sources (checked 2026-12-25)

- Official schema: https://static.modelcontextprotocol.io/schemas/2025-12-11/server.schema.json
- Registry publish flow/markers: https://mcptower.com/blog/publish-mcp-server-to-mcp-registry ; https://aidtoolstack.com/blog/publishing-an-mcp-server-to-the-registry
- Glama submission/claim: https://mcpserverlist.io/directories/glama ; https://github.com/tarasshyn/skills/blob/HEAD/skills/mcp-directory-submission/references/glama.md
- awesome-mcp-servers rules: https://github.com/punkpeye/awesome-mcp-servers/pull/9890 (maintainer requirements) ; https://instagit.com/punkpeye/awesome-mcp-servers/how-to-contribute-to-awesome-mcp-servers/
- Directory landscape Dec 2026: https://mcplisted.com/blog/mcp-directories-compared/ ; https://www.aitools-directory.com/blog/best-mcp-server-directories-2026/ ; https://awwtomation.com/blog/mcp-server-directory-comparison/
