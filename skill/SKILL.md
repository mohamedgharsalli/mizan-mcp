---
name: mizan-bidi-safe-output
description: Use whenever output mixes Arabic or Hebrew with Latin-script text, numbers, percentages, code, links, or punctuation — prevents sentences flipping/reordering on screen. Works with the mizan-mcp MCP server (Rust) when available, with manual fallback rules when not.
---

# Mizan (ميزان) — writing that does not flip

Mizan (ميزان, "balance"), by Mohamed Amine Gharsalli, balances RTL and
LTR writing in one sentence.

Mizan (idea by Mohamed Amine Gharsalli, 22 Dec 2026) fixes a rendering bug:
an AI writes Arabic mixed with French/English, numbers, code or a URL in
correct reading order, but on screen the sentence flips — `85%` shows as
`%85`, the period jumps to the wrong side, the English word lands at the
start of the line. The text is right; the display reorders it, because
digits, `%`, punctuation and spaces are direction-neutral and take their
direction from neighbours (Unicode Bidirectional Algorithm, UAX #9).

## When to use

Apply Mizan to any output that mixes:
- Arabic/Hebrew with Latin-script words (names, terms, brands)
- RTL text with numbers, `%`, dates, times, prices, phone numbers
  (`85%`, `12.500`, `25/12/2026`, `14h30`, `50 €`, `+216 56 260 456`)
- RTL text with code, commands, file paths, Markdown links, or links
- Latin text containing an Arabic/Hebrew name or quote

Pure single-direction text needs nothing.

## Preferred: call the MCP tools

If the `mizan-mcp` MCP server is connected, do not hand-fix text. Call:

1. `mizan_fix_text` — for chat/plain text/Markdown. Input: `{"text": "..."}`.
   Returns the same visible text with Unicode directional isolates
   (LRI U+2066 / RLI U+2067 … PDI U+2069) around foreign segments.
   Show the returned text to the user exactly as returned.
   Guarantees (v0.2.0): visible characters unchanged; fenced code
   blocks untouched; base direction per paragraph (headings/list items
   get their own); Markdown markers, quotes and Arabic punctuation stay
   outside isolates; links are isolated whole, never inside the
   destination; **idempotent** — safe to run on already-fixed text.
2. `mizan_render_html` — for HTML output. Returns one block element per
   paragraph with the correct `dir` and `<bdi>` isolates; code becomes
   `<code dir="ltr">`, links/emails/Markdown links become `dir="ltr"`
   links, fenced code becomes `<pre dir="ltr">`. Optional `tag`.
   Not a full Markdown renderer: headings/lists stay literal text.
3. `mizan_detect_direction` — to inspect base direction and segments when
   debugging why something flipped.

Optional `base` argument (`"rtl"` / `"ltr"`) overrides the automatic
detection (weighted majority of directional runs with a first-strong
bonus, so an Arabic-majority paragraph starting with a Latin label or
emoji, e.g. `🎉 Python درس اليوم`, is already detected RTL). Use it
only for genuinely balanced paragraphs where you know the intent.

## Fallback: no MCP available

Follow these rules yourself when writing mixed-direction output:

1. Always write in logical (reading) order. Never pre-reverse text.
2. Paragraph direction = direction of its majority language, not
   merely its first word: a short Latin label before Arabic text does
   not make the paragraph LTR, and a long foreign quote inside a
   French paragraph does not make it RTL. When balanced, the first
   strong word decides.
3. Wrap every opposite-direction segment in directional isolates:
   LTR segment inside RTL text → `U+2066 … U+2069`;
   RTL segment inside LTR text → `U+2067 … U+2069`.
   In HTML use `<bdi dir="ltr">…</bdi>` / `<bdi dir="rtl">…</bdi>` and
   set `dir` on the block element.
4. Code, links, emails, paths and Markdown links are always single LTR
   units, even inside Arabic. Never put an isolate inside a link
   destination or inside a fenced code block.
5. Numbers with `%`, separators, currency, time or phone shape
   (`85%`, `12.500`, `14h30`, `50 €`, `+216 56 260 456`) are isolates
   inside RTL text. Pure digits and Arabic-Indic digits (`١٢٣`, `٤٥٪`)
   need nothing.
6. Sentence punctuation (`.`, `!`, `?`, `)`, `،`), quotes, brackets and
   Markdown markers (`**`, `*`) belong to the paragraph: keep them
   OUTSIDE the isolate, or they jump to the other side.
7. Never change visible characters; isolates are invisible controls.
   Stripping them must return the original text. Never emit embedding
   or override controls (U+202A–U+202E).

## Examples

Input (logical order):
`النتيجة كانت 85% في درس Python اليوم.`
Mizan plain output (isolates shown as ⁦ ⁩):
`النتيجة كانت ⁦85%⁩ في درس ⁦Python⁩ اليوم.`

Input: `راجع **[الدرس](https://example.com)** على 14h30، الثمن 50 €.`
Mizan plain output:
`راجع **⁦[الدرس](https://example.com)⁩** على ⁦14h30⁩، الثمن ⁦50 €⁩.`

Input: `Je m'appelle محمد أمين et je suis étudiant.`
Mizan HTML:
`<p dir="ltr">Je m'appelle <bdi dir="rtl">محمد أمين</bdi> et je suis étudiant.</p>`

## Limits

- Isolates help in UBA-conformant renderers (browsers, Android/iOS, most
  chat apps). A renderer ignoring isolates will still flip — that is a
  renderer bug, not a text bug.
- First-strong detection can misread emoji-first or Latin-first Arabic
  paragraphs; pass `base` explicitly there.
- Reference-style Markdown links and bare domains without scheme/`www.`
  are best-effort.
