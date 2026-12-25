# Mizan — Code Protection Notes

Copyright (c) 2026 Mohamed Amine Gharsalli. All rights reserved.
See [LICENSE](LICENSE). This file is a practical summary, not legal advice.

## Honest conclusion

No GitHub setting and no Rust compiler flag can **block** reverse
engineering of a binary you ship to someone else's machine. They can
only make it harder, slower, and legally riskier for the copier.
The only way to keep source truly secret is to not ship it: keep the
repository private, and/or distribute only a compiled binary, and/or
run the logic as a hosted service (SaaS) where users never receive
the code at all.

## Options, strongest to weakest

### 1. Private repository (strongest on GitHub)
Only you and explicitly invited collaborators can see the source,
issues, and releases. Nobody can fork, clone, or read it without
access. Downside: no public portfolio/discovery value, and free-plan
private repos have fewer security features than public ones.
If you later make a private repo public, everything in its history
becomes visible — check history for secrets first.

### 2. Public repo, binary-only releases — with a catch
GitHub Releases attach downloadable assets (e.g. a compiled
`mizan-mcp` binary) to a tag, **but a public repo's release also
auto-attaches "Source code (zip/tar.gz)" of that tag**, and the source
is browsable anyway. So binary-only distribution only hides source
if the source repo itself is private and the binary is published
somewhere else (a separate public "releases" repo containing only
binaries + README + LICENSE, or your own site). That separate-repo
pattern is the standard way to ship closed-source binaries via GitHub.

### 3. Public source + proprietary LICENSE (current local setup)
Anyone can view and fork a public repo (GitHub's Terms of Service
grant view/fork rights), even with no license or a restrictive one.
The LICENSE does not technically stop copying; it makes copying,
modification, redistribution, and reverse engineering **unauthorized**,
which is what enables takedowns and legal claims. Without any license,
default copyright already reserves all rights — the explicit LICENSE
removes ambiguity. Never use MIT/Apache if you do not want reuse:
those licenses expressly permit copying and modification.

## If someone copies Mizan on GitHub: DMCA route

1. Contact the user first and ask them to remove it (GitHub asks for this).
2. If that fails, file a DMCA takedown notice with GitHub identifying
   your copyrighted work and the infringing URL(s), with the required
   good-faith and perjury statements. GitHub processes valid notices
   and publishes them (redacted) in its transparency repo; the other
   side may file a counter-notice.
3. Keep dated proof of authorship: private repo history, signed
   commits/tags, and release timestamps all help show you were first.

DMCA removes infringing copies **on GitHub**; it does not erase copies
already downloaded, cloned, or hosted elsewhere.

## GitHub settings worth enabling (when/if published)

- **Branch protection / rulesets** on `main`: require pull requests,
  block force-pushes and deletion, optionally require signed commits.
  Protects *your* branch from tampering — it does not stop copying.
- **Signed commits/tags** (GPG or SSH signing key): proves a commit
  really came from you; useful authorship evidence.
- **Secret scanning + push protection**: blocks accidentally committed
  keys/tokens. On by default for public repos.
- **Code scanning (CodeQL)**: finds vulnerability patterns. It is a
  security tool, not anti-copying protection.
- **2FA on the account** and least-privilege collaborators.

## Rust binary hardening (applied in Cargo.toml)

`[profile.release]` now sets `strip = true`, `lto = true`,
`codegen-units = 1`, `panic = "abort"`, `debug = 0`, `opt-level = 3`:

- `strip` removes the symbol table and debug info, so function names
  and source lines are not handed to a disassembler (Ghidra/IDA).
- `lto` + `codegen-units = 1` inline and merge code across crates,
  removing clean function boundaries an analyst would follow.
- `panic = "abort"` drops unwinding/backtrace machinery (and some
  panic-location strings). Tradeoff: a panic aborts the process
  instead of unwinding; fine for this MCP server, and it only affects
  the release profile — `cargo test` (dev profile) still unwinds.
- `publish = false` + `license-file = "LICENSE"` in Cargo.toml prevent
  accidental crates.io publication and replace the old MIT declaration.

Limits: string literals (tool names, messages) remain readable with
`strings`; machine code can always be disassembled and decompiled
approximately; behavior can be copied black-box by testing inputs and
outputs, no decompilation needed. Obfuscation crates (string
encryption such as `obfstr`/`litcrypt`, proc-macro transforms such as
`goldberg`) only raise the cost for the literals/code you annotate,
add dependencies and breakage risk, and decrypt in memory at runtime.
For Mizan — zero dependencies, behavior visible from its outputs —
they are not worth it now. Revisit only if a shipped binary contains
a real secret (it should not: keep secrets server-side).

## Recommendation

Decide first: portfolio value (public) vs secrecy (private).
If secrecy: private source repo + separate public binary-only release
repo with LICENSE/NOTICE. If portfolio: public source with this
proprietary LICENSE, accepting that people can read and fork it but
may not legally reuse it, and using DMCA if they do.
