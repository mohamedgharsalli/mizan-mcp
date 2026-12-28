//! Mizan core: bidi-safe mixed-direction text.
//!
//! Mizan is not a new encoding: it emits Unicode directional isolates
//! (LRI U+2066, RLI U+2067, PDI U+2069) in plain text and
//! dir + <bdi> in HTML, so Arabic mixed with any other language,
//! numbers, code or links never flips on screen.
//!
//! Guarantees (v0.2.0):
//! - Visible characters are unchanged: stripping the isolates from the
//!   output returns the input (unless the input already contained bidi
//!   control characters — those are removed and re-derived, which also
//!   makes the transform idempotent and strips Trojan-Source style
//!   embedding/override controls).
//! - Fenced code blocks (``` / ~~~) pass through untouched.
//! - Base direction is per paragraph; Markdown headings, list items and
//!   blockquotes get their own base direction. Isolates never span lines.
//! - Markdown links/images, autolinks, emails, inline code, dates,
//!   times (14h30), currency (50 €, $50, 200 DT) and phone numbers
//!   (+216 20 000 000) are treated as single LTR units.

pub const LRI: char = '\u{2066}';
pub const RLI: char = '\u{2067}';
pub const PDI: char = '\u{2069}';

#[derive(Debug, Clone, PartialEq)]
pub struct Segment {
    pub text: String,
    pub direction: &'static str, // "ltr" | "rtl" | "neutral"
    pub kind: &'static str,      // "text"|"code"|"url"|"email"|"link"|"number"|"fence"|"break"
}

impl Segment {
    fn new(text: impl Into<String>, direction: &'static str, kind: &'static str) -> Self {
        Segment { text: text.into(), direction, kind }
    }
}

const RTL_RANGES: &[(u32, u32)] = &[
    (0x0590, 0x05FF), // Hebrew
    (0x0600, 0x06FF), // Arabic
    (0x0700, 0x074F), // Syriac
    (0x0750, 0x077F), // Arabic Supplement
    (0x0780, 0x07BF), // Thaana
    (0x07C0, 0x07FF), // NKo
    (0x08A0, 0x08FF), // Arabic Extended-A
    (0xFB1D, 0xFDFF), // presentation forms-A
    (0xFE70, 0xFEFF), // presentation forms-B
];

pub fn char_direction(ch: char) -> &'static str {
    let cp = ch as u32;
    if ch.is_alphabetic() {
        for &(lo, hi) in RTL_RANGES {
            if cp >= lo && cp <= hi {
                return "rtl";
            }
        }
        return "ltr";
    }
    "neutral"
}

/// Remove existing bidi controls (isolates, embeddings, overrides,
/// marks). Mizan re-derives the isolates it needs, so feeding already
/// fixed text back in never double-wraps (idempotence), and hostile
/// override controls (Trojan Source) cannot survive the transform.
pub fn strip_bidi_controls(text: &str) -> String {
    text.chars()
        .filter(|c| {
            !matches!(
                c,
                '\u{2066}' | '\u{2067}' | '\u{2068}' | '\u{2069}' // isolates
                | '\u{202A}'..='\u{202E}' // embeddings / overrides
                | '\u{200E}' | '\u{200F}' | '\u{061C}' // LRM / RLM / ALM
            )
        })
        .collect()
}

fn first_strong(text: &str) -> Option<&'static str> {
    for ch in text.chars() {
        let d = char_direction(ch);
        if d != "neutral" {
            return Some(d);
        }
    }
    None
}

/// Words that count toward base-direction detection, as
/// (direction, weight). Fenced code, inline code, URLs/emails and
/// Markdown link destinations do not count: they are always-LTR units,
/// not paragraph language. A long quoted span (>3 words) counts at
/// quarter weight, so a French paragraph quoting a long Arabic passage
/// stays LTR; a short quote counts fully.
fn counted_words(text: &str) -> Vec<(&'static str, f64)> {
    fn push_run(words: &mut Vec<(&'static str, f64)>, run: &str, weight: f64) {
        // A glued mixed run like «الـPython» counts as one word per
        // direction stretch, not by letter majority.
        let mut current: Option<&'static str> = None;
        for ch in run.chars() {
            let dir = char_direction(ch);
            if dir == "neutral" {
                continue;
            }
            if current != Some(dir) {
                words.push((dir, weight));
                current = Some(dir);
            }
        }
    }
    fn scan(chunk: &str, weight: f64, words: &mut Vec<(&'static str, f64)>) {
        let chars: Vec<char> = chunk.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let ch = chars[i];
            // Inline code span: skip to closing backtick.
            if ch == '`' {
                i += 1;
                while i < chars.len() && chars[i] != '`' && chars[i] != '\n' {
                    i += 1;
                }
                i += 1;
                continue;
            }
            // Quoted span: long quotes count at quarter weight.
            let close = match ch {
                '«' => Some('»'),
                '“' => Some('”'),
                '"' => Some('"'),
                _ => None,
            };
            if let Some(close) = close {
                if let Some(rel) = chars[i + 1..].iter().position(|c| *c == close) {
                    let inner: String = chars[i + 1..i + 1 + rel].iter().collect();
                    let mut inner_words = Vec::new();
                    scan(&inner, 1.0, &mut inner_words);
                    let factor = if inner_words.len() > 3 { 0.25 } else { 1.0 };
                    for (dir, w) in inner_words {
                        words.push((dir, w * weight * factor));
                    }
                    i += rel + 2;
                    continue;
                }
            }
            // Inline/display math $...$ / $$...$$: not paragraph
            // language (same guard as segmentation, so two currency
            // amounts never pair up).
            if ch == '$' {
                let rest: String = chars[i..].iter().collect();
                let (open, close) = if rest.starts_with("$$") { (2, "$$") } else { (1, "$") };
                if let Some(rel) = rest[open..].find(close) {
                    let inner = &rest[open..open + rel];
                    if !inner.is_empty()
                        && !inner.contains('\n')
                        && !inner.starts_with(' ')
                        && !inner.ends_with(' ')
                        && first_strong(inner) != Some("rtl")
                        && inner.chars().any(|c| c.is_alphabetic())
                    {
                        i += rest[..open + rel + close.len()].chars().count();
                        continue;
                    }
                }
            }
            // Task-list checkbox [x] / [ ]: not a word.
            if ch == '['
                && matches!(chars.get(i + 1), Some('x' | 'X' | ' '))
                && chars.get(i + 2) == Some(&']')
            {
                i += 3;
                continue;
            }
            // Markdown link destination ]( ... ): skip.
            if ch == ']' && chars.get(i + 1) == Some(&'(') {
                i += 2;
                while i < chars.len() && chars[i] != ')' {
                    i += 1;
                }
                i += 1;
                continue;
            }
            if ch.is_alphabetic() {
                let start = i;
                while i < chars.len() && chars[i].is_alphabetic() {
                    i += 1;
                }
                let run: String = chars[start..i].iter().collect();
                // Always-LTR units do not count as paragraph
                // language: URLs, emails (wherever the '@' sits in
                // the token), www hosts and Unix paths. (Hashtags
                // and mentions keep counting: their script is real
                // paragraph language.) Token bounds are char
                // indices — byte
                // arithmetic here panicked on NBSP (U+00A0).
                let mut ts = start;
                while ts > 0 && !chars[ts - 1].is_whitespace() {
                    ts -= 1;
                }
                let mut te = i;
                while te < chars.len() && !chars[te].is_whitespace() {
                    te += 1;
                }
                let token: String = chars[ts..te].iter().collect();
                let bare = token.trim_start_matches(['(', '[', '{', '«', '"', '\'', '<']);
                // A Markdown link label is visible text and counts;
                // only its destination is skipped (the ]( rule).
                let is_md_link = (token.starts_with('[') || token.starts_with("!["))
                    && token.contains("](");
                if !is_md_link
                    && (token.contains('@')
                    || token.contains("://")
                    || bare.starts_with("www.")
                    || bare.starts_with('/')
                    || bare.starts_with("~/")
                    || bare.starts_with("./")
                    || bare.starts_with("../"))
                {
                    i = te;
                    continue;
                }
                push_run(words, &run, weight);
                continue;
            }
            i += 1;
        }
    }
    let mut words = Vec::new();
    for (fence, chunk) in split_fences(text) {
        if !fence {
            scan(&chunk, 1.0, &mut words);
        }
    }
    words
}

/// Paragraph base direction by weighted majority of directional runs:
/// consecutive same-direction words form one run weighted by the square
/// root of its word count (see `counted_words` for exclusions), and
/// the first strong word's direction gets a bonus of a quarter of the
/// total weight. The square root keeps one long foreign sentence from
/// outvoting the Arabic sentences around it, while a short Latin label
/// before an Arabic-majority paragraph ("2. Public + License صارمة:
/// ...") no longer flips the paragraph LTR. Near-ties keep the
/// first-strong direction, matching the Unicode rule where it is
/// unambiguous. An explicit base override always wins.
/// Base direction of a "LatinLabel: Arabic content" line, taken from
/// the content after the colon — never from the label. Status lines such as
/// "Rakcha: تحت ثانية، tests 42." are Arabic lines with a Latin label;
/// detecting them LTR wrapped the Arabic in RLI isolates, which made
/// the renderer pick an LTR paragraph and flipped the line worse than
/// no transform at all (caught 28 Dec 2026 on an 8-line status block
/// whose labels outvoted its Arabic). With the label LRI-isolated
/// instead, the first strong character outside an isolate is Arabic
/// and the paragraph renders RTL. A label is 1-3 same-direction words
/// with no sentence punctuation; anything else (a French sentence
/// ending in a colon, a URL, a time) is not a label line.
fn label_line_base(line: &str) -> Option<&'static str> {
    let mut t = line.trim();
    // Strip list / heading / quote markers and a leading "1." / "2)".
    loop {
        let u = t.trim_start_matches([' ', '\t', '#', '>', '-', '*', '+']);
        if u == t {
            break;
        }
        t = u;
    }
    let digits: usize = t.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 {
        let rest = &t[digits..];
        if rest.starts_with(". ") || rest.starts_with(") ") {
            t = rest[2..].trim_start();
        }
    }
    let colon = t.find([':', '：'])?;
    let (label, rest) = (&t[..colon], t[colon..].trim_start_matches([':', '：', ' ', '\t']));
    if label.is_empty()
        || label.chars().count() > 40
        || label.split_whitespace().count() > 3
        || label.chars().any(|c| matches!(c, '.' | '!' | '?' | '،' | '؛' | '؟' | '/' | '@' | '(' | '[' | '"' | '«' | '`' | '$' | '=' | '<' | '>' | '|'))
        || rest.is_empty()
        || rest.starts_with('/')
    {
        return None;
    }
    let label_words = counted_words(label);
    // Only a Latin label over Arabic content needs rescuing: it is
    // the first strong character, so it drags the whole paragraph
    // LTR. An Arabic label already anchors an RTL paragraph, and
    // "قال: Python، Java، و Rust لغات." must stay Arabic-framed even
    // though its list is mostly Latin — normal detection handles it.
    if label_words.first()?.0 != "ltr" || label_words.iter().any(|(d, _)| *d != "ltr") {
        return None;
    }
    let rest_words = counted_words(rest);
    let first_rest = rest_words.first()?.0;
    let rtl: f64 = rest_words.iter().filter(|(d, _)| *d == "rtl").map(|(_, w)| w).sum();
    let ltr: f64 = rest_words.iter().filter(|(d, _)| *d == "ltr").map(|(_, w)| w).sum();
    if rtl > ltr || (rtl == ltr && first_rest == "rtl") {
        Some("rtl")
    } else {
        None
    }
}

pub fn detect_base_direction(text: &str) -> &'static str {
    let stripped = strip_bidi_controls(text);
    // A single label line, or a block made mostly of label lines
    // (a status list), takes its base from the label contents.
    let lines: Vec<&str> = stripped.lines().filter(|l| !l.trim().is_empty()).collect();
    let label_bases: Vec<&'static str> = lines.iter().filter_map(|l| label_line_base(l)).collect();
    if !label_bases.is_empty() && (lines.len() == 1 || label_bases.len() * 2 > lines.len()) {
        let rtl = label_bases.iter().filter(|b| **b == "rtl").count();
        let ltr = label_bases.len() - rtl;
        if rtl != ltr {
            return if rtl > ltr { "rtl" } else { "ltr" };
        }
        if lines.len() == 1 {
            return label_bases[0];
        }
    }
    let words = counted_words(&stripped);
    let Some(&(first, _)) = words.first() else {
        return "ltr";
    };
    // Compress consecutive same-direction words into sqrt-weighted runs.
    let mut runs: Vec<(&'static str, f64)> = Vec::new();
    for (dir, w) in words {
        if let Some(last) = runs.last_mut() {
            if last.0 == dir {
                last.1 += w;
                continue;
            }
        }
        runs.push((dir, w));
    }
    let total: f64 = runs.iter().map(|(_, w)| w.sqrt()).sum();
    let mut rtl: f64 = runs
        .iter()
        .filter(|(d, _)| *d == "rtl")
        .map(|(_, w)| w.sqrt())
        .sum();
    let mut ltr: f64 = runs
        .iter()
        .filter(|(d, _)| *d == "ltr")
        .map(|(_, w)| w.sqrt())
        .sum();
    // The first-strong bonus is stronger when the paragraph actually
    // starts with that word (only whitespace/list/heading markers
    // before it) than when an emoji or symbol precedes it: "- راجع
    // Conception SI" is Arabic, "🎉 Python درس اليوم" is Arabic too,
    // although both are one word against a two-word foreign run.
    let anchored = stripped
        .chars()
        .take_while(|c| !c.is_alphabetic())
        .all(|c| c.is_whitespace() || "#>*-+0123456789.)".contains(c));
    let bonus = if anchored { total / 4.0 } else { total / 8.0 };
    if first == "rtl" {
        rtl += bonus;
    } else {
        ltr += bonus;
    }
    if rtl > ltr {
        "rtl"
    } else if ltr > rtl {
        "ltr"
    } else {
        first
    }
}

fn is_digit(ch: char) -> bool {
    ch.is_ascii_digit() || ('\u{0660}' <= ch && ch <= '\u{0669}') || ('\u{06F0}' <= ch && ch <= '\u{06F9}')
}

fn is_arabic_indic(ch: char) -> bool {
    ('\u{0660}' <= ch && ch <= '\u{0669}') || ('\u{06F0}' <= ch && ch <= '\u{06F9}')
}

fn slice(chars: &[(usize, char)], text: &str, a: usize, b: usize) -> String {
    let start = if a < chars.len() { chars[a].0 } else { text.len() };
    let end = if b < chars.len() { chars[b].0 } else { text.len() };
    text[start..end].to_string()
}

/// Match a number-like unit at char position `i`.
/// Returns (end char index, force_segment).
/// Covers: 85%, 12.500, 12,5, 25/12/2026, 14:30, 14h30, 14h,
/// 50 €, $50, 200 DT, +216 20 000 000, -5, 12 500, 1er.
fn match_number(chars: &[(usize, char)], text: &str, i: usize) -> Option<(usize, bool)> {
    if i >= chars.len() {
        return None;
    }
    let ch = chars[i].1;
    let mut force = false;
    let mut j = i;

    // Currency prefix: $50, €50
    if matches!(ch, '$' | '€' | '£' | '¥') {
        let mut k = i + 1;
        if k < chars.len() && matches!(chars[k].1, ' ' | '\u{00A0}' | '\u{202F}') {
            k += 1;
        }
        if k < chars.len() && is_digit(chars[k].1) {
            j = k;
            force = true;
        } else {
            return None;
        }
    } else if (ch == '+' || ch == '-' || ch == '\u{2212}')
        && i + 1 < chars.len()
        && is_digit(chars[i + 1].1)
    {
        // Signed number / phone country code. A '-' glued to a preceding
        // digit was already consumed as a range separator by that number.
        j = i + 1;
        force = true;
        if ch == '+' {
            // Phone: +216 20 000 000 (digit groups separated by spaces).
            // Only a spaced-group pattern is a phone; +42.5, +85%,
            // +30°C, +50 € and +216-20-000-000 fall through to the
            // normal number rules below so they stay one unit.
            let mut k = j;
            while k < chars.len() && is_digit(chars[k].1) {
                k += 1;
            }
            let mut groups = 0;
            loop {
                let mut m = k;
                if m < chars.len() && chars[m].1 == ' ' {
                    m += 1;
                    let g = m;
                    while m < chars.len() && is_digit(chars[m].1) {
                        m += 1;
                    }
                    if m > g && m - g <= 4 {
                        k = m;
                        groups += 1;
                        continue;
                    }
                }
                break;
            }
            if groups > 0 {
                return Some((k, true));
            }
        }
    } else if ch == '.' && i + 1 < chars.len() && is_digit(chars[i + 1].1) {
        // Leading decimal: .5
        j = i + 1;
        force = true;
    } else if !is_digit(ch) {
        return None;
    }

    let int_start = j;
    while j < chars.len() && is_digit(chars[j].1) {
        j += 1;
    }
    let int_len = j - int_start;
    // Hex / binary / octal literals: 0xFF, 0b1010, 0o17.
    if int_len == 1 && chars[int_start].1 == '0' && j < chars.len() {
        let radix_ok: Option<fn(char) -> bool> = match chars[j].1 {
            'x' | 'X' => Some(|c: char| c.is_ascii_hexdigit()),
            'b' | 'B' => Some(|c: char| c == '0' || c == '1'),
            'o' | 'O' => Some(|c: char| ('0'..='7').contains(&c)),
            _ => None,
        };
        if let Some(ok) = radix_ok {
            if j + 1 < chars.len() && ok(chars[j + 1].1) {
                j += 1;
                while j < chars.len() && ok(chars[j].1) {
                    j += 1;
                }
                return Some((j, true));
            }
        }
    }
    let mut had_sep = false;
    loop {
        if j + 1 < chars.len()
            && matches!(chars[j].1, '.' | ',' | ':' | '/' | '-' | '–' | '—')
            && is_digit(chars[j + 1].1)
        {
            had_sep = true;
            j += 1;
            while j < chars.len() && is_digit(chars[j].1) {
                j += 1;
            }
        } else {
            break;
        }
    }
    // Spaced range: 10 - 20, 10 – 20, 10 — 20 (one unit).
    if j + 3 < chars.len()
        && chars[j].1 == ' '
        && matches!(chars[j + 1].1, '-' | '–' | '—')
        && chars[j + 2].1 == ' '
        && is_digit(chars[j + 3].1)
    {
        j += 3;
        while j < chars.len() && is_digit(chars[j].1) {
            j += 1;
        }
        loop {
            if j + 1 < chars.len()
                && matches!(chars[j].1, '.' | ',' | ':' | '/')
                && is_digit(chars[j + 1].1)
            {
                j += 1;
                while j < chars.len() && is_digit(chars[j].1) {
                    j += 1;
                }
            } else {
                break;
            }
        }
        force = true;
        had_sep = true;
    }
    // French time: 14h30, 14h
    if !had_sep && int_len <= 2 && j < chars.len() && matches!(chars[j].1, 'h' | 'H') {
        let after = chars.get(j + 1).map(|c| c.1);
        if after.map(|c| is_digit(c)).unwrap_or(true)
            || after.map(|c| !c.is_alphabetic()).unwrap_or(true)
        {
            j += 1;
            while j < chars.len() && is_digit(chars[j].1) {
                j += 1;
            }
            force = true;
        }
    }
    // Thousands groups: 12 500 / 1 000 000 (also narrow nbsp)
    if !had_sep && int_len <= 3 {
        loop {
            let mut m = j;
            if m < chars.len() && matches!(chars[m].1, ' ' | '\u{00A0}' | '\u{202F}') {
                m += 1;
                let g = m;
                while m < chars.len() && is_digit(chars[m].1) {
                    m += 1;
                }
                if m - g == 3 {
                    j = m;
                    force = true;
                    continue;
                }
            }
            break;
        }
    }
    // Decimal part after thousands groups: 12 500,50 / 1 000.50.
    if force
        && !had_sep
        && j + 1 < chars.len()
        && matches!(chars[j].1, '.' | ',')
        && is_digit(chars[j + 1].1)
    {
        j += 1;
        while j < chars.len() && is_digit(chars[j].1) {
            j += 1;
        }
        had_sep = true;
    }
    // Scientific notation: 1e5, 1.5e-3 (but not the ordinal 1er).
    if j < chars.len() && matches!(chars[j].1, 'e' | 'E') {
        let mut m = j + 1;
        if m < chars.len() && matches!(chars[m].1, '+' | '-') {
            m += 1;
        }
        let g = m;
        while m < chars.len() && is_digit(chars[m].1) {
            m += 1;
        }
        if m > g && (m >= chars.len() || !chars[m].1.is_alphabetic()) {
            j = m;
            force = true;
            had_sep = true;
        }
    }
    // Ordinal suffix: 1er, 1ère, 2ème, 1st, 2nd, 3rd, 4th.
    if !had_sep {
        let rest = &text[chars.get(j).map(|c| c.0).unwrap_or(text.len())..];
        for suf in ["ème", "ère", "eme", "ere", "er", "re", "st", "nd", "rd", "th"] {
            if let Some(tail) = rest.strip_prefix(suf) {
                if tail.chars().next().map(|c| !c.is_alphabetic()).unwrap_or(true) {
                    j += suf.chars().count();
                    force = true;
                    break;
                }
            }
        }
    }
    // Currency suffix: 50 €, 50€, 200 DT
    {
        let mut m = j;
        if m < chars.len() && matches!(chars[m].1, ' ' | '\u{00A0}' | '\u{202F}') {
            m += 1;
        }
        if m < chars.len() && matches!(chars[m].1, '€' | '$' | '£' | '¥') {
            j = m + 1;
            force = true;
        } else {
            // Currency code suffix, spaced or glued: 200 DT, 200DT, 100 USD
            let rest = &text[chars.get(m).map(|c| c.0).unwrap_or(text.len())..];
            for code in ["TND", "USD", "EUR", "GBP", "DT"] {
                if let Some(tail) = rest.strip_prefix(code) {
                    if tail.chars().next().map(|c| !c.is_alphabetic()).unwrap_or(true) {
                        j = m + code.len();
                        force = true;
                        break;
                    }
                }
            }
        }
    }
    // Degree: -5°C, 30°
    if j < chars.len() && chars[j].1 == '°' {
        j += 1;
        if j < chars.len() && matches!(chars[j].1, 'C' | 'F' | 'K') {
            j += 1;
        }
        force = true;
    }
    // Percent: 85%, 85 %, 85٪
    if j < chars.len() && matches!(chars[j].1, '%' | '٪') {
        j += 1;
        force = true;
    } else if j + 1 < chars.len() && matches!(chars[j].1, ' ' | '\u{00A0}' | '\u{202F}') && chars[j + 1].1 == '%' {
        j += 2;
        force = true;
    }
    Some((j, force))
}

fn number_is_segment(chars: &[(usize, char)], text: &str, i: usize) -> Option<usize> {
    let (end, force) = match_number(chars, text, i)?;
    if force || end - i > 1 {
        Some(end)
    } else {
        None
    }
}

/// Parse a Markdown link/image at byte start: [label](dest) / ![alt](dest).
/// Returns byte end.
fn match_link(rest: &str) -> Option<usize> {
    let inner_start = if rest.starts_with("![") {
        2
    } else if rest.starts_with('[') {
        1
    } else {
        return None;
    };
    let close = rest[inner_start..].find("](")? + inner_start;
    let dest_start = close + 2;
    let mut depth = 1i32;
    for (idx, ch) in rest[dest_start..].char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    let dest = &rest[dest_start..dest_start + idx];
                    let first = dest.split_whitespace().next().unwrap_or("");
                    if first.is_empty() || first.contains('\n') {
                        return None;
                    }
                    return Some(dest_start + idx + 1);
                }
            }
            '\n' => return None,
            _ => {}
        }
    }
    None
}

/// Parse an email at byte start. Returns byte end.
fn match_email(rest: &str) -> Option<usize> {
    let mut seen_at = false;
    let mut end = 0usize;
    for (idx, ch) in rest.char_indices() {
        let ok = if !seen_at {
            if ch == '@' {
                seen_at = true;
                true
            } else {
                ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '%' | '+' | '-')
            }
        } else {
            ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-')
        };
        if !ok {
            break;
        }
        end = idx + ch.len_utf8();
    }
    if !seen_at {
        return None;
    }
    let cand = rest[..end].trim_end_matches('.');
    let (local, domain) = cand.split_once('@')?;
    if local.is_empty() || local.starts_with('.') || local.ends_with('.') {
        return None;
    }
    let (host, tld) = domain.rsplit_once('.')?;
    if host.is_empty() || tld.len() < 2 || !tld.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some(cand.len())
}

/// Scan a bare URL at byte start. Returns (url_len, trailing_len):
/// trailing sentence/Arabic punctuation and unmatched brackets are
/// not part of the URL.
fn match_url(rest: &str) -> Option<(usize, usize)> {
    if !(rest.starts_with("http://") || rest.starts_with("https://") || rest.starts_with("www.")) {
        return None;
    }
    let mut end = rest.len();
    let mut paren = 0i32;
    let mut bracket = 0i32;
    for (idx, ch) in rest.char_indices() {
        match ch {
            c if c.is_whitespace() => {
                end = idx;
                break;
            }
            '<' | '>' | '"' | '\'' | '«' | '»' | '`' => {
                end = idx;
                break;
            }
            '(' => paren += 1,
            ')' => {
                if paren == 0 {
                    end = idx;
                    break;
                }
                paren -= 1;
            }
            '[' => bracket += 1,
            ']' => {
                if bracket == 0 {
                    end = idx;
                    break;
                }
                bracket -= 1;
            }
            _ => {}
        }
    }
    let mut url = &rest[..end];
    loop {
        let trimmed = url.trim_end_matches([
            '.', ',', ';', ':', '!', '?', '،', '؛', '؟', '*', '_', '~', '…',
        ]);
        // Unmatched closing brackets belong to the sentence.
        let trimmed = if trimmed.ends_with(')') && trimmed.matches('(').count() < trimmed.matches(')').count() {
            &trimmed[..trimmed.len() - 1]
        } else if trimmed.ends_with(']') && trimmed.matches('[').count() < trimmed.matches(']').count() {
            &trimmed[..trimmed.len() - 1]
        } else {
            trimmed
        };
        if trimmed.len() == url.len() {
            break;
        }
        url = trimmed;
    }
    if url.len() <= "www.".len() && url.starts_with("www.") {
        return None;
    }
    Some((url.len(), end - url.len()))
}

/// First pass on one line: pull out code spans, links, autolinks,
/// links and emails (all single LTR units).
fn split_special(text: &str) -> Vec<Segment> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut out: Vec<Segment> = Vec::new();
    let mut i = 0usize;
    let mut plain_start = 0usize;
    let push_plain = |out: &mut Vec<Segment>, from: usize, to: usize| {
        if from < to {
            out.push(Segment::new(slice(&chars, text, from, to), "neutral", "text"));
        }
    };
    while i < chars.len() {
        let byte = chars[i].0;
        let rest = &text[byte..];
        let mut special: Option<(usize, &'static str, &'static str)> = None; // (byte len, kind, direction)

        if chars[i].1 == '`' {
            // Code span: opening run of n backticks, closing run of n.
            let n = rest.chars().take_while(|c| *c == '`').count();
            let mut search = n;
            while let Some(rel) = rest[search..].find('`') {
                let pos = search + rel;
                let run = rest[pos..].chars().take_while(|c| *c == '`').count();
                if run == n {
                    let inner = &rest[n..pos];
                    if !inner.is_empty() && !inner.contains('\n') {
                        special = Some((pos + run, "code", "ltr"));
                    }
                    break;
                }
                search = pos + run;
            }
        } else if chars[i].1 == '[' || (chars[i].1 == '!' && rest.starts_with("![")) {
            if let Some(len) = match_link(rest) {
                let label_end = rest.find("](").unwrap_or(rest.len());
                let dir = first_strong(&rest[..label_end]).unwrap_or("ltr");
                special = Some((len, "link", dir));
            }
        } else if chars[i].1 == '<' {
            // Autolink <https://…> or <mail@example.com>
            if let Some(close) = rest.find('>') {
                let inner = &rest[1..close];
                if match_url(inner).map(|(l, t)| l + t == inner.len()).unwrap_or(false) {
                    special = Some((close + 1, "url", "ltr"));
                } else if match_email(inner) == Some(inner.len()) {
                    special = Some((close + 1, "email", "ltr"));
                }
            }
        }
        if special.is_none() && rest.starts_with("$$") {
            // Display math $$...$$ as one LTR unit.
            if let Some(close) = rest[2..].find("$$") {
                let inner = &rest[2..2 + close];
                if !inner.is_empty() && !inner.contains('\n') && first_strong(inner) != Some("rtl") {
                    special = Some((close + 4, "code", "ltr"));
                }
            }
        }
        if special.is_none() && chars[i].1 == '$' && !rest.starts_with("$$") {
            // Inline math $...$ (never pair two currency amounts:
            // the inside must contain no RTL strong character).
            if let Some(close) = rest[1..].find('$') {
                let inner = &rest[1..1 + close];
                if !inner.is_empty()
                    && !inner.contains('\n')
                    && !inner.starts_with(' ')
                    && !inner.ends_with(' ')
                    && first_strong(inner) != Some("rtl")
                    && inner.chars().any(|c| c.is_alphabetic())
                {
                    special = Some((close + 2, "code", "ltr"));
                }
            }
        }
        if special.is_none()
            && (chars[i].1 == '/' || rest.starts_with("~/") || rest.starts_with("./") || rest.starts_with("../"))
        {
            // Unix path /home/user/file.txt as one LTR unit.
            let prev_ok = i == 0 || matches!(chars[i - 1].1, ' ' | '\t' | '(' | '[' | '"' | '\'' | '«');
            if prev_ok {
                let mut end = 0usize;
                for (idx, ch) in rest.char_indices() {
                    if ch.is_ascii_alphanumeric() || matches!(ch, '/' | '.' | '_' | '-' | '~') {
                        end = idx + ch.len_utf8();
                    } else {
                        break;
                    }
                }
                let cand = rest[..end].trim_end_matches(['.', ',']);
                // /etc, ~/file.txt, ./file.txt and ../file.txt are
                // units too, not only multi-slash paths. The prev_ok
                // boundary check above keeps و/أو and a/b out.
                if cand.matches('/').count() >= 1 && cand.chars().any(|c| c.is_ascii_alphabetic()) {
                    special = Some((cand.len(), "code", "ltr"));
                }
            }
        }
        if special.is_none() && matches!(chars[i].1, '#' | '@') {
            // Hashtag / mention as one unit (#ff0000, @mohamed, #تونس).
            let prev_ok = i == 0 || chars[i - 1].1.is_whitespace();
            if prev_ok {
                let mut end = 0usize;
                let body: Vec<(usize, char)> = rest[1..].char_indices().collect();
                for (n, &(idx, ch)) in body.iter().enumerate() {
                    // Mentions may contain dots: @mohamed.amine
                    // (a trailing sentence dot stays outside).
                    let dot_inside = ch == '.'
                        && chars[i].1 == '@'
                        && end > 1
                        && body.get(n + 1).map(|(_, c)| c.is_alphanumeric()).unwrap_or(false);
                    if ch.is_alphanumeric() || ch == '_' || dot_inside {
                        end = 1 + idx + ch.len_utf8();
                    } else {
                        break;
                    }
                }
                if end > 1 {
                    let dir = first_strong(&rest[..end]).unwrap_or("ltr");
                    special = Some((end, "text", dir));
                }
            }
        }
        if special.is_none() {
            if let Some((url_len, trail_len)) = match_url(rest) {
                push_plain(&mut out, plain_start, i);
                out.push(Segment::new(&rest[..url_len], "ltr", "url"));
                if trail_len > 0 {
                    out.push(Segment::new(&rest[url_len..url_len + trail_len], "neutral", "text"));
                }
                let end_byte = byte + url_len + trail_len;
                while i < chars.len() && chars[i].0 < end_byte {
                    i += 1;
                }
                plain_start = i;
                continue;
            }
            // Email only at a word boundary.
            let prev_ok = i == 0
                || !(chars[i - 1].1.is_ascii_alphanumeric()
                    || matches!(chars[i - 1].1, '.' | '_' | '%' | '+' | '-' | '@'));
            if prev_ok && chars[i].1.is_ascii_alphanumeric() {
                if let Some(len) = match_email(rest) {
                    special = Some((len, "email", "ltr"));
                }
            }
        }
        if let Some((len, kind, dir)) = special {
            push_plain(&mut out, plain_start, i);
            out.push(Segment::new(&rest[..len], dir, kind));
            let end_byte = byte + len;
            while i < chars.len() && chars[i].0 < end_byte {
                i += 1;
            }
            plain_start = i;
            continue;
        }
        i += 1;
    }
    push_plain(&mut out, plain_start, chars.len());
    out
}

fn is_space_neutral(seg: &Segment) -> bool {
    seg.direction == "neutral" && seg.text.chars().all(|c| matches!(c, ' ' | '\t' | '\u{00A0}' | '\u{202F}'))
}

fn has_arabic_punct(s: &str) -> bool {
    s.chars().any(|c| matches!(c, '،' | '؛' | '؟'))
}

fn has_markdown_marker(s: &str) -> bool {
    s.chars().any(|c| matches!(c, '*' | '_' | '~' | '|' | '#'))
}

/// Merge a run of same-direction words separated by spaces / neutral
/// punctuation into ONE segment, and keep numbers that sit inside a
/// foreign-direction run inside that run instead of splitting it.
/// Standalone numbers in base-direction text stay their own segment.
/// Markdown markers and Arabic punctuation never join a foreign run.
fn merge_runs(mut tokens: Vec<Segment>, base: &str) -> Vec<Segment> {
    fn merged(parts: &[Segment], direction: &'static str) -> Segment {
        Segment::new(parts.iter().map(|p| p.text.as_str()).collect::<String>(), direction, "text")
    }
    'outer: loop {
        for i in 0..tokens.len() {
            // Task-list checkbox: "- [x] درس" — the x is a marker,
            // not a foreign word to isolate.
            if i + 2 < tokens.len()
                && tokens[i].direction == "neutral"
                && tokens[i].text.ends_with('[')
                && (tokens[i].text.len() == 1
                    || tokens[i].text[..tokens[i].text.len() - 1]
                        .ends_with(|c| matches!(c, ' ' | '-' | '*' | '+' | '.' | ')' | '\t')))
                && tokens[i + 1].kind == "text"
                && matches!(tokens[i + 1].text.as_str(), "x" | "X")
                && tokens[i + 2].direction == "neutral"
                && tokens[i + 2].text.starts_with(']')
            {
                let m = merged(&tokens[i..i + 3], "neutral");
                tokens.splice(i..i + 3, [m]);
                continue 'outer;
            }
            // Single glued digit + foreign word: 3D, 4K, 5G. The
            // digit may share its neutral token with a leading
            // space/bracket (" 3", "(3"); a trailing space ("5 ")
            // means it is not glued.
            if base == "rtl"
                && i + 1 < tokens.len()
                && tokens[i].direction == "neutral"
                && {
                    let t: Vec<char> = tokens[i].text.chars().collect();
                    t.last().map(|c| is_digit(*c)).unwrap_or(false)
                        && (t.len() == 1
                            || matches!(t[t.len() - 2], ' ' | '\t' | '(' | '[' | '{'))
                }
                && tokens[i + 1].kind == "text"
                && tokens[i + 1].direction == "ltr"
            {
                let m = merged(&tokens[i..i + 2], "ltr");
                tokens.splice(i..i + 2, [m]);
                continue 'outer;
            }
            // Glued units in RTL text: 50kg, 3D, Python85, C++17,
            // 50-kg. A number glued to a foreign (LTR) word, or the
            // reverse, is one isolate, never a bare 50 next to an isolated kg.
            if base == "rtl" && i + 1 < tokens.len() {
                let glued_pair = (tokens[i].kind == "number"
                    && tokens[i + 1].kind == "text"
                    && tokens[i + 1].direction == "ltr")
                    || (tokens[i].kind == "text"
                        && tokens[i].direction == "ltr"
                        && tokens[i + 1].kind == "number");
                if glued_pair {
                    let m = merged(&tokens[i..i + 2], "ltr");
                    tokens.splice(i..i + 2, [m]);
                    continue 'outer;
                }
                if i + 2 < tokens.len()
                    && tokens[i + 1].direction == "neutral"
                    && !tokens[i + 1].text.is_empty()
                    && tokens[i + 1]
                        .text
                        .chars()
                        .all(|c| matches!(c, '+' | '#' | '-' | '/' | '.'))
                    && ((tokens[i].kind == "number"
                        && tokens[i + 2].kind == "text"
                        && tokens[i + 2].direction == "ltr")
                        || (tokens[i].kind == "text"
                            && tokens[i].direction == "ltr"
                            && tokens[i + 2].kind == "number"))
                {
                    let m = merged(&tokens[i..i + 3], "ltr");
                    tokens.splice(i..i + 3, [m]);
                    continue 'outer;
                }
            }
            if i + 2 < tokens.len()
                && tokens[i].kind == "text"
                && tokens[i].direction != "neutral"
                && tokens[i + 1].direction == "neutral"
                && !has_arabic_punct(&tokens[i + 1].text)
                && !has_markdown_marker(&tokens[i + 1].text)
                && tokens[i + 2].kind == "text"
                && tokens[i + 2].direction == tokens[i].direction
            {
                let dir = tokens[i].direction;
                let m = merged(&tokens[i..i + 3], dir);
                tokens.splice(i..i + 3, [m]);
                continue 'outer;
            }
            if tokens[i].kind == "text"
                && tokens[i].direction != "neutral"
                && tokens[i].direction != base
            {
                let dir = tokens[i].direction;
                let mut j = i + 1;
                if j < tokens.len() && is_space_neutral(&tokens[j]) {
                    j += 1;
                }
                if j < tokens.len() && tokens[j].kind == "number" {
                    let mut k = j + 1;
                    if k < tokens.len()
                        && tokens[k].direction == "neutral"
                        && !has_arabic_punct(&tokens[k].text)
                        && !tokens[k].text.chars().any(|c| matches!(c, '.' | '!' | '?'))
                    {
                        k += 1;
                    }
                    if k < tokens.len()
                        && tokens[k].kind == "text"
                        && tokens[k].direction == dir
                    {
                        let m = merged(&tokens[i..=k], dir);
                        tokens.splice(i..=k, [m]);
                        continue 'outer;
                    }
                    if k >= tokens.len()
                        || tokens[k].direction == base
                        || has_arabic_punct(&tokens[k].text)
                    {
                        let m = merged(&tokens[i..=j], dir);
                        tokens.splice(i..=j, [m]);
                        continue 'outer;
                    }
                }
            }
            if tokens[i].kind == "number"
                && i + 2 < tokens.len()
                && is_space_neutral(&tokens[i + 1])
                && tokens[i + 2].kind == "text"
                && tokens[i + 2].direction != "neutral"
                && tokens[i + 2].direction != base
            {
                let dir = tokens[i + 2].direction;
                let m = merged(&tokens[i..i + 3], dir);
                tokens.splice(i..i + 3, [m]);
                continue 'outer;
            }
        }
        break;
    }
    tokens
}

/// Split a plain chunk into directional runs.
fn segment_plain(text: &str, base: &str) -> Vec<Segment> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut tokens: Vec<Segment> = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        if let Some(end) = number_is_segment(&chars, text, i) {
            tokens.push(Segment::new(slice(&chars, text, i, end), "ltr", "number"));
            i = end;
            continue;
        }
        let d = char_direction(chars[i].1);
        let mut j = i + 1;
        while j < chars.len() {
            if number_is_segment(&chars, text, j).is_some() {
                break;
            }
            if char_direction(chars[j].1) != d {
                break;
            }
            j += 1;
        }
        tokens.push(Segment::new(slice(&chars, text, i, j), d, "text"));
        i = j;
    }
    let tokens = merge_runs(tokens, base);
    let mut resolved: Vec<Segment> = Vec::new();
    let mut pending = String::new();
    for tok in tokens {
        if tok.direction == "neutral" {
            pending.push_str(&tok.text);
            continue;
        }
        if !pending.is_empty() {
            let punct_boundary = pending
                .chars()
                .any(|c| matches!(c, '.' | '!' | '?' | ',' | ';' | '،' | '؛' | '؟'));
            let prev_dir = resolved.last().map(|s| s.direction);
            let prev_is_text = resolved.last().map(|s| s.kind == "text").unwrap_or(false);
            if punct_boundary
                && (!prev_is_text
                    || prev_dir != Some(tok.direction)
                    || (has_arabic_punct(&pending) && tok.direction != base))
            {
                resolved.push(Segment::new(std::mem::take(&mut pending), "neutral", "text"));
            } else if prev_is_text {
                // Attach to the previous text run; split_lead_trail
                // keeps sentence punctuation outside its isolate.
                resolved.last_mut().unwrap().text.push_str(&pending);
            } else {
                // Never prepend pending neutrals to the next segment:
                // that put a leading space/dash inside isolates
                // (a space before 14h30 after a date, "- Python" after
                // code). They are their own neutral segment.
                resolved.push(Segment::new(std::mem::take(&mut pending), "neutral", "text"));
            }
            pending.clear();
        }
        if let Some(last) = resolved.last_mut() {
            if last.direction == tok.direction && last.kind == "text" && tok.kind == "text" {
                last.text.push_str(&tok.text);
                continue;
            }
        }
        resolved.push(tok);
    }
    if !pending.is_empty() {
        match resolved.last_mut() {
            Some(last) if last.kind == "text" => last.text.push_str(&pending),
            Some(_) => resolved.push(Segment::new(pending, "neutral", "text")),
            None => resolved.push(Segment::new(pending, "neutral", "text")),
        }
    }
    resolved
}

fn segment_line(line: &str, base: &str) -> Vec<Segment> {
    let mut segments: Vec<Segment> = Vec::new();
    for part in split_special(line) {
        if part.kind == "text" && part.direction == "neutral" {
            segments.extend(segment_plain(&part.text, base));
        } else {
            segments.push(part);
        }
    }
    let mut merged: Vec<Segment> = Vec::new();
    for seg in segments {
        if let Some(last) = merged.last_mut() {
            if seg.kind == "text" && last.kind == "text" && last.direction == seg.direction {
                last.text.push_str(&seg.text);
                continue;
            }
        }
        merged.push(seg);
    }
    merged.retain(|s| !s.text.is_empty());
    merged
}

/// Split into (is_fence, chunk) keeping every byte. A fence starts on a
/// line whose trimmed start is ``` or ~~~ and ends on the next such line
/// with the same marker char; an unclosed fence runs to end of input.
fn split_fences(text: &str) -> Vec<(bool, String)> {
    let mut out: Vec<(bool, String)> = Vec::new();
    let mut cur = String::new();
    let mut in_fence: Option<char> = None;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let marker = if trimmed.starts_with("```") {
            Some('`')
        } else if trimmed.starts_with("~~~") {
            Some('~')
        } else {
            None
        };
        match (in_fence, marker) {
            (None, Some(m)) => {
                if !cur.is_empty() {
                    out.push((false, std::mem::take(&mut cur)));
                }
                in_fence = Some(m);
                cur.push_str(line);
            }
            (Some(m), Some(m2)) if m == m2 => {
                cur.push_str(line);
                out.push((true, std::mem::take(&mut cur)));
                in_fence = None;
            }
            _ => cur.push_str(line),
        }
    }
    if !cur.is_empty() {
        out.push((in_fence.is_some(), cur));
    }
    out
}

fn is_structural_line(line: &str) -> bool {
    let t = line.trim_start();
    if t.starts_with('#') || t.starts_with('>') || t.starts_with('|') {
        return true;
    }
    for m in ["- ", "* ", "+ ", "- [", "* ["] {
        if t.starts_with(m) {
            return true;
        }
    }
    // Numbered list: 1. / 2)
    let digits: usize = t.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 {
        let rest = &t[digits..];
        if rest.starts_with(". ") || rest.starts_with(") ") {
            return true;
        }
    }
    false
}

/// Full analysis: segments each tagged with the base direction of
/// their paragraph/structural line. Newlines are "break" segments;
/// isolates therefore never span lines or paragraphs.
fn analyze(text: &str, base_override: Option<&str>) -> Vec<(Segment, &'static str)> {
    let base_override: Option<&'static str> = base_override.map(|b| if b == "rtl" { "rtl" } else { "ltr" });
    let stripped = strip_bidi_controls(text);
    let mut out: Vec<(Segment, &'static str)> = Vec::new();
    for (fence, chunk) in split_fences(&stripped) {
        if fence {
            out.push((Segment::new(chunk, "ltr", "fence"), "ltr"));
            continue;
        }
        // Paragraphs separated by blank lines (kept as break segments).
        let mut para: Vec<&str> = Vec::new();
        let flush = |para: &mut Vec<&str>, out: &mut Vec<(Segment, &'static str)>| {
            if para.is_empty() {
                return;
            }
            let joined: String = para.concat();
            let para_base = base_override.unwrap_or_else(|| detect_base_direction(&joined));
            for line in para.drain(..) {
                let (content, ending) = match line.strip_suffix('\n') {
                    Some(c) => (c.strip_suffix('\r').unwrap_or(c), &line[c.len() - usize::from(c.ends_with('\r'))..]),
                    None => (line, ""),
                };
                let base = match base_override {
                    Some(b) => b,
                    // Each "Label: content" line in a status block
                    // gets the base of its own content, even when
                    // the block as a whole detected the other way.
                    None if label_line_base(content).is_some() => label_line_base(content).unwrap(),
                    None if is_structural_line(content) => detect_base_direction(content),
                    None => para_base,
                };
                for seg in segment_line(content, base) {
                    out.push((seg, base));
                }
                if !ending.is_empty() {
                    out.push((Segment::new(ending, "neutral", "break"), base));
                }
            }
        };
        for line in chunk.split_inclusive('\n') {
            if line.trim().is_empty() {
                flush(&mut para, &mut out);
                out.push((Segment::new(line, "neutral", "parabreak"), "ltr"));
            } else {
                para.push(line);
            }
        }
        flush(&mut para, &mut out);
    }
    out
}

pub fn segment_text(text: &str) -> Vec<Segment> {
    analyze(text, None).into_iter().map(|(s, _)| s).collect()
}

fn needs_isolate(seg: &Segment, base: &str) -> bool {
    match seg.kind {
        "fence" | "break" | "parabreak" => false,
        "code" | "url" | "email" => base == "rtl",
        // A link always contains an LTR destination: isolate the whole
        // construct in RTL text (never inside the destination, which
        // would break Markdown parsing), and isolate an RTL-labelled
        // link in LTR text.
        "link" => base == "rtl" || seg.direction != base,
        "number" => {
            if base != "rtl" {
                return false;
            }
            // Pure digits (Western or Arabic-Indic, with Arabic ٪)
            // render fine in RTL text without an isolate.
            !seg.text
                .chars()
                .all(|c| is_digit(c) || (c == '٪' && seg.text.chars().any(is_arabic_indic)))
        }
        _ => seg.direction != "neutral" && seg.direction != base,
    }
}

const LEAD_STRIP: &[char] = &[
    ' ', '\t', '\u{00A0}', '\u{202F}', '*', '_', '~', '|', '«', '(', '[', '{', '"', '\'', '“', '‘', '‹',
];
const TRAIL_STRIP: &[char] = &[
    ' ', '\t', '\u{00A0}', '\u{202F}', '.', ',', ';', ':', '!', '?', ')', ']', '}', '»', '"', '\'', '”', '’', '*', '_',
    '~', '|', '،', '؛', '؟', '…',
];

/// Split a text segment into (lead, core, trail) where lead/trail are
/// Markdown markers, quotes, brackets and sentence punctuation that
/// belong to the paragraph and must stay outside the isolate.
fn is_emoji_like(c: char) -> bool {
    let cp = c as u32;
    cp >= 0x1F000 || (0x2600..=0x27BF).contains(&cp) || cp == 0xFE0F
}

fn split_lead_trail(text: &str) -> (&str, &str, &str) {
    let lead_len = text
        .len()
        - text
            .trim_start_matches(|c| LEAD_STRIP.contains(&c) || is_emoji_like(c))
            .len();
    let rest = &text[lead_len..];
    let mut core = rest.trim_end_matches(|c| TRAIL_STRIP.contains(&c) || is_emoji_like(c));
    // Markdown heading closing hashes stay outside: "Python ##"
    // (but the glued # in C# stays inside).
    let no_hash = core.trim_end_matches('#');
    if no_hash.len() < core.len() && no_hash.ends_with(' ') && !no_hash.trim().is_empty() {
        core = &core[..no_hash.len() - 1];
    }
    if core.is_empty() {
        return ("", text, "");
    }
    (&text[..lead_len], core, &rest[core.len()..])
}

/// Safe plain text: opposite-direction segments wrapped in isolates.
pub fn to_plain(text: &str, base: Option<&str>) -> String {
    let mut out = String::new();
    for (seg, seg_base) in analyze(text, base) {
        if needs_isolate(&seg, seg_base) {
            let opener = if seg_base == "rtl" { LRI } else { RLI };
            if seg.kind == "text" {
                let (lead, core, trail) = split_lead_trail(&seg.text);
                out.push_str(lead);
                out.push(opener);
                out.push_str(core);
                out.push(PDI);
                out.push_str(trail);
            } else {
                out.push(opener);
                out.push_str(&seg.text);
                out.push(PDI);
            }
        } else {
            out.push_str(&seg.text);
        }
    }
    out
}

pub fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

fn segment_html(seg: &Segment, base: &str) -> String {
    match seg.kind {
        "code" => {
            let n = seg.text.chars().take_while(|c| *c == '`').count();
            let inner = &seg.text[n..seg.text.len() - n];
            format!("<code dir=\"ltr\">{}</code>", html_escape(inner))
        }
        "url" => {
            let bare = seg.text.trim_start_matches('<').trim_end_matches('>');
            let href = if bare.contains("://") {
                bare.to_string()
            } else {
                format!("https://{bare}")
            };
            format!(
                "<a dir=\"ltr\" href=\"{}\">{}</a>",
                html_escape(&href),
                html_escape(bare)
            )
        }
        "email" => {
            let bare = seg.text.trim_start_matches('<').trim_end_matches('>');
            format!(
                "<a dir=\"ltr\" href=\"mailto:{}\">{}</a>",
                html_escape(bare),
                html_escape(bare)
            )
        }
        "link" => {
            let image = seg.text.starts_with("![");
            let label_start = if image { 2 } else { 1 };
            let close = seg.text.find("](").unwrap_or(seg.text.len());
            let label = &seg.text[label_start..close];
            let dest = seg.text[close + 2..].trim_end_matches(')');
            let href = dest.split_whitespace().next().unwrap_or("");
            if image {
                format!(
                    "<img dir=\"ltr\" src=\"{}\" alt=\"{}\">",
                    html_escape(href),
                    html_escape(label)
                )
            } else if first_strong(label) == Some("rtl") {
                format!(
                    "<a dir=\"ltr\" href=\"{}\"><bdi dir=\"rtl\">{}</bdi></a>",
                    html_escape(href),
                    html_escape(label)
                )
            } else {
                format!(
                    "<a dir=\"ltr\" href=\"{}\">{}</a>",
                    html_escape(href),
                    html_escape(label)
                )
            }
        }
        _ if needs_isolate(seg, base) => {
            if seg.kind == "text" {
                let (lead, core, trail) = split_lead_trail(&seg.text);
                format!(
                    "{}<bdi dir=\"{}\">{}</bdi>{}",
                    html_escape(lead),
                    seg.direction,
                    html_escape(core),
                    html_escape(trail)
                )
            } else {
                format!(
                    "<bdi dir=\"{}\">{}</bdi>",
                    seg.direction,
                    html_escape(&seg.text)
                )
            }
        }
        _ => html_escape(&seg.text),
    }
}

/// Safe HTML: one block element per paragraph with the correct dir and
/// <bdi> isolates; fenced code becomes <pre dir="ltr"><code>.
/// This is not a Markdown renderer: headings/lists stay literal text
/// (with <br> between lines), only links/images/code/links convert.
pub fn to_html(text: &str, base: Option<&str>, tag: &str) -> String {
    let analyzed = analyze(text, base);
    let mut out = String::new();
    let mut para: Vec<(Segment, &'static str)> = Vec::new();

    fn flush_para(
        para: &mut Vec<(Segment, &'static str)>,
        out: &mut String,
        tag: &str,
        fallback_base: &str,
    ) {
        // Trim leading/trailing single-newline breaks.
        while para.first().map(|(s, _)| s.kind == "break").unwrap_or(false) {
            para.remove(0);
        }
        while para.last().map(|(s, _)| s.kind == "break").unwrap_or(false) {
            para.pop();
        }
        if para.is_empty() {
            return;
        }
        let base = para
            .iter()
            .find(|(s, _)| s.kind != "break")
            .map(|(_, b)| *b)
            .unwrap_or(fallback_base);
        out.push_str(&format!("<{tag} dir=\"{base}\">"));
        for (seg, seg_base) in para.drain(..) {
            if seg.kind == "break" {
                out.push_str("<br>\n");
            } else {
                out.push_str(&segment_html(&seg, seg_base));
            }
        }
        out.push_str(&format!("</{tag}>"));
    }

    let fallback = base.unwrap_or_else(|| detect_base_direction(text));
    for (seg, seg_base) in analyzed {
        match seg.kind {
            "fence" => {
                flush_para(&mut para, &mut out, tag, fallback);
                let mut lines: Vec<&str> = seg.text.split_inclusive('\n').collect();
                if !lines.is_empty() {
                    lines.remove(0); // opening fence line
                }
                if let Some(last) = lines.last() {
                    let t = last.trim_start();
                    if t.starts_with("```") || t.starts_with("~~~") {
                        lines.pop();
                    }
                }
                out.push_str(&format!(
                    "<pre dir=\"ltr\"><code>{}</code></pre>",
                    html_escape(&lines.concat())
                ));
            }
            "parabreak" => {
                flush_para(&mut para, &mut out, tag, fallback);
            }
            _ => para.push((seg, seg_base)),
        }
    }
    flush_para(&mut para, &mut out, tag, fallback);
    if out.is_empty() {
        out = format!("<{tag} dir=\"{fallback}\"></{tag}>");
    }
    out
}


#[cfg(test)]
mod tests {
    use super::*;

    fn strip_isolates(s: &str) -> String {
        s.chars().filter(|c| !matches!(c, '\u{2066}' | '\u{2067}' | '\u{2068}' | '\u{2069}')).collect()
    }

    #[test]
    fn base_arabic() {
        assert_eq!(detect_base_direction("اليوم درست Python"), "rtl");
    }
    #[test]
    fn base_french() {
        assert_eq!(detect_base_direction("Je m'appelle محمد"), "ltr");
    }
    #[test]
    fn base_number_first_uses_first_strong() {
        assert_eq!(detect_base_direction("85% في الامتحان"), "rtl");
    }
    #[test]
    fn base_no_strong() {
        assert_eq!(detect_base_direction("123 !?"), "ltr");
    }
    #[test]
    fn english_term_isolated_in_arabic() {
        let out = to_plain("اليوم درست درس Python في الجامعة.", None);
        assert!(out.contains(&format!("{LRI}Python{PDI}")), "{out:?}");
    }
    #[test]
    fn percent_isolated() {
        let out = to_plain("النتيجة كانت 85% في الامتحان.", None);
        assert!(out.contains(&format!("{LRI}85%{PDI}")), "{out:?}");
    }
    #[test]
    fn arabic_name_isolated_in_french() {
        let out = to_plain("Je m'appelle محمد أمين et je suis étudiant.", None);
        assert!(out.contains(&format!("{RLI}محمد أمين{PDI}")), "{out:?}");
    }
    #[test]
    fn code_isolated_in_arabic() {
        let out = to_plain("شغل الأمر `python3 main.py` ثم اضغط Enter.", None);
        assert!(out.contains(&format!("{LRI}`python3 main.py`{PDI}")), "{out:?}");
        assert!(out.contains(&format!("{LRI}Enter{PDI}")), "{out:?}");
    }
    #[test]
    fn url_isolated_in_arabic() {
        let out = to_plain("الموقع هو https://example.com/page?id=3 للمراجعة.", None);
        assert!(out.contains(&format!("{LRI}https://example.com/page?id=3{PDI}")), "{out:?}");
    }
    #[test]
    fn trailing_period_outside_isolate() {
        let out = to_plain("الامتحان يوم الاثنين (Monday).", None);
        assert!(out.ends_with(&format!("{PDI}).")) || out.contains(&format!("Monday{PDI}")), "{out:?}");
        assert!(!out.contains(&format!(".{PDI}")), "{out:?}");
    }
    #[test]
    fn decimal_number_isolated() {
        let out = to_plain("السعر 12.500 دينار فقط!", None);
        assert!(out.contains(&format!("{LRI}12.500{PDI}")), "{out:?}");
    }
    #[test]
    fn hebrew_arabic_english_mix() {
        let out = to_plain("مرحبا שלום بالعالم hello", None);
        assert!(out.contains(&format!("{LRI}hello{PDI}")), "{out:?}");
        assert_eq!(strip_isolates(&out), "مرحبا שלום بالعالم hello");
    }
    #[test]
    fn visible_chars_unchanged() {
        for line in [
            "اليوم درست درس Python في الجامعة.",
            "النتيجة كانت 85% في الامتحان.",
            "Je m'appelle محمد أمين et je suis étudiant.",
            "شغل الأمر `python3 main.py` ثم اضغط Enter.",
            "الموقع هو https://example.com/page?id=3 للمراجعة.",
            "قال الأستاذ: «الامتحان يوم الاثنين» (Monday).",
            "السعر 12.500 دينار فقط!",
        ] {
            assert_eq!(strip_isolates(&to_plain(line, None)), line);
        }
    }
    #[test]
    fn pure_arabic_untouched() {
        let s = "هذا نص عربي فقط.";
        assert_eq!(to_plain(s, None), s);
    }
    #[test]
    fn pure_english_untouched() {
        let s = "This is English only.";
        assert_eq!(to_plain(s, None), s);
    }
    #[test]
    fn html_rtl_with_bdi() {
        let out = to_html("اليوم درست درس Python في الجامعة.", None, "p");
        assert!(out.starts_with("<p dir=\"rtl\">"), "{out}");
        assert!(out.contains("<bdi dir=\"ltr\">Python</bdi>"), "{out}");
    }
    #[test]
    fn html_ltr_with_bdi() {
        let out = to_html("Je m'appelle محمد أمين.", None, "p");
        assert!(out.starts_with("<p dir=\"ltr\">"), "{out}");
        assert!(out.contains("<bdi dir=\"rtl\">محمد أمين</bdi>"), "{out}");
    }
    #[test]
    fn html_code_and_url() {
        let out = to_html("شغل `ls -la` أو افتح https://example.com الآن", None, "p");
        assert!(out.contains("<code dir=\"ltr\">ls -la</code>"), "{out}");
        assert!(out.contains("<a dir=\"ltr\" href=\"https://example.com\">"), "{out}");
    }
    #[test]
    fn html_escapes() {
        let out = to_html("a < b & c", None, "p");
        assert!(out.contains("&lt;") && out.contains("&amp;"), "{out}");
    }
    #[test]
    fn segments_kinds() {
        let segs = segment_text("النتيجة 85% في Python");
        assert!(segs.iter().any(|s| s.kind == "number" && s.text == "85%"));
        assert!(segs.iter().any(|s| s.direction == "ltr" && s.text.contains("Python")));
        assert!(segs.iter().any(|s| s.direction == "rtl"));
    }
    #[test]
    fn explicit_base_overrides() {
        let out = to_plain("hello مرحبا", Some("ltr"));
        assert!(out.contains(&format!("{RLI}مرحبا{PDI}")), "{out:?}");
    }
    #[test]
    fn long_french_sentence_one_isolate_in_arabic() {
        let fr = "Le but est clair : obtenir une moyenne entre 14 et 15, sans perdre de temps";
        let input = format!("اليوم راجعت الدرس. {fr}. غدوة نكمل المراجعة.");
        let out = to_plain(&input, None);
        assert!(out.contains(&format!("{LRI}{fr}{PDI}")), "{out:?}");
        assert!(!out.contains(&format!("entre{PDI}")), "{out:?}");
        assert_eq!(strip_isolates(&out), input);
    }
    #[test]
    fn regression_paragraph_25dec() {
        let input = "اليوم راجعت درس Probabilité وحضرت résumé في ورقة صفرة، وبعدها عندي examen Huawei على الساعة 16:30. Le but est clair : obtenir une moyenne entre 14 et 15, sans perdre de temps. غدوة نكمل Java و Conception SI، خطوة بخطوة.";
        let out = to_plain(input, None);
        // Whole French sentence = ONE isolate, numbers inside it.
        assert!(
            out.contains(&format!(
                "{LRI}Le but est clair : obtenir une moyenne entre 14 et 15, sans perdre de temps{PDI}"
            )),
            "{out:?}"
        );
        // Standalone time in Arabic text keeps its own isolate,
        // and the sentence period after it stays outside.
        assert!(out.contains(&format!("{LRI}16:30{PDI}.")), "{out:?}");
        // Arabic comma stays outside the foreign isolate.
        assert!(out.contains(&format!("{LRI}Conception SI{PDI}،")), "{out:?}");
        assert!(!out.contains(&format!("SI،{PDI}")), "{out:?}");
        assert_eq!(strip_isolates(&out), input);
    }
    // ---- v0.2.0 hardening ----

    fn assert_idempotent_and_visible(input: &str) {
        let once = to_plain(input, None);
        let twice = to_plain(&once, None);
        assert_eq!(twice, once, "not idempotent for {input:?}");
        assert_eq!(strip_isolates(&once), strip_isolates(input), "visible changed for {input:?}");
    }

    #[test]
    fn idempotent_corpus() {
        for line in [
            "النتيجة كانت 85% في درس Python اليوم.",
            "هذا **Python** مهم و *Java* أيضا",
            "راجع [الدرس](https://example.com/x?a=1&b=2) غدوة",
            "شغل `ls -la` تو",
            "- راجع Python\n- راجع Conception SI",
            "مرحبا بالعالم Python\n\nBonjour le monde محمد",
            "الامتحان 25/12/2026 على 14h30، الثمن 200 DT أو 50 €",
            "اتصل على +216 20 000 000 غدوة",
            "قال «Python» و (Python) اليوم",
            "Je m'appelle محمد أمين.",
        ] {
            assert_idempotent_and_visible(line);
        }
        // Already-fixed text fed back in must not double-wrap.
        let fixed = format!("النتيجة {LRI}85%{PDI} في {LRI}Python{PDI}.");
        assert_eq!(to_plain(&fixed, None), fixed);
    }

    #[test]
    fn markdown_bold_italic_markers_outside_isolate() {
        let out = to_plain("هذا **Python** مهم و *Java* أيضا", None);
        assert!(out.contains(&format!("**{LRI}Python{PDI}**")), "{out:?}");
        assert!(out.contains(&format!("*{LRI}Java{PDI}*")), "{out:?}");
    }

    #[test]
    fn markdown_link_no_isolate_inside_destination() {
        let out = to_plain("راجع [الدرس](https://example.com/x?a=1&b=2) غدوة", None);
        assert!(
            out.contains(&format!("{LRI}[الدرس](https://example.com/x?a=1&b=2){PDI}")),
            "{out:?}"
        );
    }

    #[test]
    fn markdown_heading_own_base() {
        let out = to_plain("# Python\n\nدرس Java اليوم", None);
        assert!(out.starts_with("# Python\n\n"), "{out:?}");
        assert!(out.contains(&format!("درس {LRI}Java{PDI} اليوم")), "{out:?}");
    }

    #[test]
    fn markdown_list_lines_not_merged() {
        let input = "- راجع Python\n- راجع Conception SI\n1. أولا Java\n2. ثانيا Proba";
        let out = to_plain(input, None);
        assert!(out.contains(&format!("- راجع {LRI}Python{PDI}\n- راجع")), "{out:?}");
        assert_eq!(strip_isolates(&out), input);
    }

    #[test]
    fn fenced_code_untouched() {
        let input = "```python\nprint('مرحبا Python')\n```\nبعد الكود نكمل Java";
        let out = to_plain(input, None);
        assert!(out.starts_with("```python\nprint('مرحبا Python')\n```\n"), "{out:?}");
        assert!(out.contains(&format!("بعد الكود نكمل {LRI}Java{PDI}")), "{out:?}");
        assert_eq!(strip_isolates(&out), input);
        // Unclosed fence: rest is code, untouched.
        let open = "درس Java\n```\ncode مرحبا";
        let out2 = to_plain(open, None);
        assert!(out2.contains("```\ncode مرحبا"), "{out2:?}");
        assert_eq!(strip_isolates(&out2), open);
    }

    #[test]
    fn double_backtick_code_span() {
        let out = to_plain("شغل ``ls `x` `` تو في Python", None);
        assert!(out.contains(&format!("{LRI}``ls `x` ``{PDI}")), "{out:?}");
    }

    #[test]
    fn quotes_brackets_around_foreign() {
        let out = to_plain("قال «Python» و (Python) و [Python] و \"Python\" اليوم", None);
        assert_eq!(out.matches(&format!("{LRI}Python{PDI}")).count(), 4, "{out:?}");
        let fr = to_plain("Il a dit «محمد أمين» hier.", None);
        assert!(fr.contains(&format!("«{RLI}محمد أمين{PDI}»")), "{fr:?}");
    }

    #[test]
    fn dates_times_currency_phone() {
        let out = to_plain("الامتحان 25/12/2026 على 14h30، الثمن 200 DT أو 50 €", None);
        assert!(out.contains(&format!("{LRI}25/12/2026{PDI}")), "{out:?}");
        assert!(out.contains(&format!("{LRI}14h30{PDI}")), "{out:?}");
        assert!(out.contains(&format!("{LRI}50 €{PDI}")), "{out:?}");
        let phone = to_plain("اتصل على +216 20 000 000 غدوة", None);
        assert!(phone.contains(&format!("{LRI}+216 20 000 000{PDI}")), "{phone:?}");
        let prefix = to_plain("الثمن $50 فقط و -5 درجات", None);
        assert!(prefix.contains(&format!("{LRI}$50{PDI}")), "{prefix:?}");
        assert!(prefix.contains(&format!("{LRI}-5{PDI}")), "{prefix:?}");
        let thousands = to_plain("الثمن 12 500 دينار", None);
        assert!(thousands.contains(&format!("{LRI}12 500{PDI}")), "{thousands:?}");
    }

    #[test]
    fn arabic_indic_digits_left_alone() {
        let s = "العدد ١٢٣ في الدرس و ٤٥٪ أيضا";
        assert_eq!(to_plain(s, None), s);
    }

    #[test]
    fn url_email_trailing_arabic_punct_outside() {
        let out = to_plain("راجع https://example.com/page?a=1&b=2، ثم كمل", None);
        assert!(
            out.contains(&format!("{LRI}https://example.com/page?a=1&b=2{PDI}،")),
            "{out:?}"
        );
        let mail = to_plain("ابعت إلى mohamed@example.com، غدوة", None);
        assert!(mail.contains(&format!("{LRI}mohamed@example.com{PDI}،")), "{mail:?}");
        let auto = to_plain("راجع <https://example.com/x> غدوة", None);
        assert!(auto.contains(&format!("{LRI}<https://example.com/x>{PDI}")), "{auto:?}");
    }

    #[test]
    fn emoji_and_multiparagraph_bases() {
        let out = to_plain("أحسنت 🎉 في Python اليوم ✅", None);
        assert!(out.contains(&format!("{LRI}Python{PDI}")), "{out:?}");
        let input = "مرحبا بالعالم Python\n\nBonjour le monde محمد\n\nدرس Java غدوة";
        let out = to_plain(input, None);
        assert!(out.contains(&format!("{LRI}Python{PDI}\n\nBonjour le monde {RLI}محمد{PDI}\n\n")), "{out:?}");
        assert!(out.contains(&format!("درس {LRI}Java{PDI} غدوة")), "{out:?}");
        assert_eq!(strip_isolates(&out), input);
    }

    #[test]
    fn hebrew_arabic_english_one_line() {
        let out = to_plain("مرحبا שלום hello بالعالم", None);
        assert!(out.contains(&format!("{LRI}hello{PDI}")), "{out:?}");
        let fr = to_plain("Bonjour שלום et مرحبا à tous", None);
        assert!(fr.contains(&format!("{RLI}שלום{PDI}")), "{fr:?}");
        assert!(fr.contains(&format!("{RLI}مرحبا{PDI}")), "{fr:?}");
    }

    #[test]
    fn arabic_prefix_and_french_apostrophe() {
        let out = to_plain("الـPython لغة قوية", None);
        assert!(out.contains(&format!("الـ{LRI}Python{PDI}")), "{out:?}");
        let fr = to_plain("راجع l'examen و l’examen غدوة", None);
        assert!(fr.contains(&format!("{LRI}l'examen{PDI}")), "{fr:?}");
        assert!(fr.contains(&format!("{LRI}l’examen{PDI}")), "{fr:?}");
    }

    #[test]
    fn empty_and_neutral_inputs_untouched() {
        for s in ["", "   ", "!?.,،؛", "123 45.6", "🎉✅", "\n\n"] {
            assert_eq!(to_plain(s, None), s, "{s:?}");
        }
    }

    #[test]
    fn html_multiparagraph_and_fence() {
        let out = to_html("درس Python اليوم\n\nBonjour محمد", None, "p");
        assert!(out.contains("<p dir=\"rtl\">"), "{out}");
        assert!(out.contains("</p>"), "{out}");
        assert!(out.contains("<p dir=\"ltr\">Bonjour <bdi dir=\"rtl\">محمد</bdi></p>"), "{out}");
        let fenced = to_html("درس Java\n\n```python\nprint('مرحبا')\n```", None, "p");
        assert!(fenced.contains("<pre dir=\"ltr\"><code>print('مرحبا')\n</code></pre>"), "{fenced}");
        assert!(!fenced.contains("```"), "{fenced}");
    }

    #[test]
    fn html_link_and_email() {
        let out = to_html("راجع [الدرس](https://example.com/x) أو mohamed@example.com غدوة", None, "p");
        assert!(out.contains("<a dir=\"ltr\" href=\"https://example.com/x\">"), "{out}");
        assert!(out.contains("<a dir=\"ltr\" href=\"mailto:mohamed@example.com\">mohamed@example.com</a>"), "{out}");
    }

    #[test]
    fn table_math_degree_path_hashtag() {
        let table = to_plain("| الاسم | Python |\n| محمد | Java |", None);
        assert!(table.contains(&format!("{LRI}Python{PDI} |")), "{table:?}");
        let math = to_plain("المعادلة $x^2 + 1$ في الدرس", None);
        assert!(math.contains(&format!("{LRI}$x^2 + 1${PDI}")), "{math:?}");
        // Two currency amounts must not pair up as math.
        let money = to_plain("عندي $50 و $60 اليوم", None);
        assert!(money.contains(&format!("{LRI}$50{PDI}")), "{money:?}");
        assert!(money.contains(&format!("{LRI}$60{PDI}")), "{money:?}");
        let temp = to_plain("درجة الحرارة -5°C اليوم", None);
        assert!(temp.contains(&format!("{LRI}-5°C{PDI}")), "{temp:?}");
        let path = to_plain("المسار /home/user/file.txt موجود", None);
        assert!(path.contains(&format!("{LRI}/home/user/file.txt{PDI}")), "{path:?}");
        let tag = to_plain("اللون #ff0000 و @mohamed اليوم", None);
        assert!(tag.contains(&format!("{LRI}#ff0000{PDI}")), "{tag:?}");
        assert!(tag.contains(&format!("{LRI}@mohamed{PDI}")), "{tag:?}");
    }

    #[test]
    fn arabic_comma_between_foreign_words_outside() {
        let out = to_plain("قال: Python، Java، و Rust لغات.", None);
        assert!(out.contains(&format!("{LRI}Python{PDI}، {LRI}Java{PDI}،")), "{out:?}");
    }

    #[test]
    fn crlf_preserved() {
        let input = "درس Python\r\nنكمل Java غدوة";
        let out = to_plain(input, None);
        assert!(out.contains("\r\n"), "{out:?}");
        assert_eq!(strip_isolates(&out), input);
    }

    #[test]
    fn period_after_trailing_number_outside() {
        let out = to_plain("الثمن 50 €.", None);
        assert!(out.ends_with(&format!("{LRI}50 €{PDI}.")), "{out:?}");
        let out = to_plain("النتيجة 85%.", None);
        assert!(out.ends_with(&format!("{LRI}85%{PDI}.")), "{out:?}");
    }

}
