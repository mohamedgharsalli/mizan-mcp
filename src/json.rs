//! Minimal JSON parser/serializer (zero dependencies).
//! Enough for JSON-RPC: objects, arrays, strings (with \u escapes and
//! surrogate pairs), numbers, booleans, null.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(m) => m.get(key),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn obj(pairs: Vec<(&str, Json)>) -> Json {
        Json::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }
    pub fn to_string_compact(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }
    fn write(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Num(n) => {
                if !n.is_finite() {
                    // NaN/inf are not JSON; never emit them raw.
                    out.push_str("null");
                } else if n.fract() == 0.0 && n.abs() < 9e15 {
                    out.push_str(&format!("{}", *n as i64));
                } else {
                    out.push_str(&format!("{n}"));
                }
            }
            Json::Str(s) => write_json_string(s, out),
            Json::Arr(items) => {
                out.push('[');
                for (i, it) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    it.write(out);
                }
                out.push(']');
            }
            Json::Obj(map) => {
                out.push('{');
                for (i, (k, v)) in map.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_json_string(k, out);
                    out.push(':');
                    v.write(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_json_string(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

pub struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    _src: &'a str,
}

pub fn parse(src: &str) -> Result<Json, String> {
    let mut p = Parser { chars: src.chars().collect(), pos: 0, _src: src };
    p.skip_ws();
    let v = p.value(0)?;
    p.skip_ws();
    if p.pos != p.chars.len() {
        return Err("trailing characters".into());
    }
    Ok(v)
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn bump(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }
    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t' | '\n' | '\r')) {
            self.pos += 1;
        }
    }
    fn expect(&mut self, lit: &str) -> Result<(), String> {
        for ch in lit.chars() {
            if self.bump() != Some(ch) {
                return Err(format!("expected {lit}"));
            }
        }
        Ok(())
    }
    fn value(&mut self, depth: usize) -> Result<Json, String> {
        // Bounded nesting: a hostile "[[[[…" line must be a parse
        // error, not a stack-overflow abort of the MCP server.
        if depth > 128 {
            return Err("nesting too deep".into());
        }
        self.skip_ws();
        match self.peek() {
            Some('{') => {
                self.bump();
                let mut map = BTreeMap::new();
                self.skip_ws();
                if self.peek() == Some('}') {
                    self.bump();
                    return Ok(Json::Obj(map));
                }
                loop {
                    self.skip_ws();
                    let key = match self.value(depth + 1)? {
                        Json::Str(s) => s,
                        _ => return Err("object key must be string".into()),
                    };
                    self.skip_ws();
                    if self.bump() != Some(':') {
                        return Err("expected :".into());
                    }
                    let val = self.value(depth + 1)?;
                    map.insert(key, val);
                    self.skip_ws();
                    match self.bump() {
                        Some(',') => continue,
                        Some('}') => break,
                        _ => return Err("expected , or }".into()),
                    }
                }
                Ok(Json::Obj(map))
            }
            Some('[') => {
                self.bump();
                let mut items = Vec::new();
                self.skip_ws();
                if self.peek() == Some(']') {
                    self.bump();
                    return Ok(Json::Arr(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    self.skip_ws();
                    match self.bump() {
                        Some(',') => continue,
                        Some(']') => break,
                        _ => return Err("expected , or ]".into()),
                    }
                }
                Ok(Json::Arr(items))
            }
            Some('"') => Ok(Json::Str(self.string()?)),
            Some('t') => {
                self.expect("true")?;
                Ok(Json::Bool(true))
            }
            Some('f') => {
                self.expect("false")?;
                Ok(Json::Bool(false))
            }
            Some('n') => {
                self.expect("null")?;
                Ok(Json::Null)
            }
            Some(c) if c == '-' || c.is_ascii_digit() => self.number(),
            _ => Err("unexpected character".into()),
        }
    }
    fn number(&mut self) -> Result<Json, String> {
        // Strict JSON number grammar:
        // -?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?
        let start = self.pos;
        if self.peek() == Some('-') {
            self.pos += 1;
        }
        match self.peek() {
            Some('0') => self.pos += 1,
            Some(c) if c.is_ascii_digit() => {
                while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                    self.pos += 1;
                }
            }
            _ => return Err("bad number".into()),
        }
        if self.peek() == Some('.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                return Err("bad number".into());
            }
            while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some('+' | '-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                return Err("bad number".into());
            }
            while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        let s: String = self.chars[start..self.pos].iter().collect();
        let n: f64 = s.parse().map_err(|_| "bad number".to_string())?;
        if !n.is_finite() {
            // 1e999 overflows f64; rejecting beats echoing "inf".
            return Err("number out of range".into());
        }
        Ok(Json::Num(n))
    }
    fn hex4(&mut self) -> Result<u32, String> {
        let mut v: u32 = 0;
        for _ in 0..4 {
            let c = self.bump().ok_or("bad \\u escape")?;
            let d = c.to_digit(16).ok_or("bad \\u escape")?;
            v = v * 16 + d;
        }
        Ok(v)
    }
    /// If the next six chars are \uDC00–\uDFFF, return that value
    /// without consuming anything.
    fn peek_low_surrogate(&self) -> Option<u32> {
        let c = &self.chars;
        if c.get(self.pos) != Some(&'\\') || c.get(self.pos + 1) != Some(&'u') {
            return None;
        }
        let mut v: u32 = 0;
        for k in 0..4 {
            v = v * 16 + c.get(self.pos + 2 + k)?.to_digit(16)?;
        }
        if (0xDC00..0xE000).contains(&v) {
            Some(v)
        } else {
            None
        }
    }
    fn string(&mut self) -> Result<String, String> {
        if self.bump() != Some('"') {
            return Err("expected quote".into());
        }
        let mut out = String::new();
        loop {
            match self.bump() {
                None => return Err("unterminated string".into()),
                Some('"') => break,
                Some('\\') => match self.bump() {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('/') => out.push('/'),
                    Some('b') => out.push('\u{08}'),
                    Some('f') => out.push('\u{0C}'),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('u') => {
                        let hi = self.hex4()?;
                        if (0xD800..0xDC00).contains(&hi) {
                            // High surrogate: only consume a following
                            // \uXXXX if it is a real low surrogate.
                            // Anything else stays in the stream —
                            // "\ud800ab" must not lose the 'a'.
                            let lo = self.peek_low_surrogate();
                            match lo {
                                Some(lo) => {
                                    self.pos += 6; // \uXXXX
                                    let cp = 0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00);
                                    out.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
                                }
                                None => out.push('\u{FFFD}'),
                            }
                        } else {
                            out.push(char::from_u32(hi).unwrap_or('\u{FFFD}'));
                        }
                    }
                    _ => return Err("bad escape".into()),
                },
                Some(c) if (c as u32) < 0x20 => {
                    return Err("control character in string".into());
                }
                Some(c) => out.push(c),
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_arabic() {
        let v = parse(r#"{"text":"النتيجة 85%","n":3,"a":[true,null]}"#).unwrap();
        assert_eq!(v.get("text").unwrap().as_str(), Some("النتيجة 85%"));
        let s = v.to_string_compact();
        assert_eq!(parse(&s).unwrap(), v);
    }
    #[test]
    fn unicode_escapes() {
        let v = parse(r#""\u2066Python\u2069 😀""#).unwrap();
        assert_eq!(v.as_str(), Some("\u{2066}Python\u{2069} 😀"));
    }
    #[test]
    fn escapes_out() {
        let v = Json::Str("a\"b\nc".into());
        assert_eq!(v.to_string_compact(), "\"a\\\"b\\nc\"");
    }

    macro_rules! parse_ok {
        ($($name:ident: $src:expr => $want:expr;)*) => {
            $(#[test]
            fn $name() {
                assert_eq!(parse($src).unwrap(), $want);
            })*
        };
    }
    macro_rules! parse_err {
        ($($name:ident: $src:expr;)*) => {
            $(#[test]
            fn $name() {
                assert!(parse($src).is_err(), "expected error for {:?}", $src);
            })*
        };
    }

    parse_ok! {
        j_null: "null" => Json::Null;
        j_true: "true" => Json::Bool(true);
        j_false: "false" => Json::Bool(false);
        j_int: "42" => Json::Num(42.0);
        j_negative: "-7" => Json::Num(-7.0);
        j_float: "1.5" => Json::Num(1.5);
        j_exponent: "1e3" => Json::Num(1000.0);
        j_exponent_negative: "2.5e-2" => Json::Num(0.025);
        j_string: "\"hello\"" => Json::Str("hello".into());
        j_string_arabic: "\"مرحبا\"" => Json::Str("مرحبا".into());
        j_empty_string: "\"\"" => Json::Str(String::new());
        j_empty_array: "[]" => Json::Arr(vec![]);
        j_empty_object: "{}" => Json::Obj(Default::default());
        j_array_mixed: "[1,\"a\",true,null]" => Json::Arr(vec![Json::Num(1.0), Json::Str("a".into()), Json::Bool(true), Json::Null]);
        j_nested_array: "[[1],[2,3]]" => Json::Arr(vec![Json::Arr(vec![Json::Num(1.0)]), Json::Arr(vec![Json::Num(2.0), Json::Num(3.0)])]);
        j_whitespace: "  {  \"a\"  :  1  }  " => Json::obj(vec![("a", Json::Num(1.0))]);
        j_escape_newline: r#""a\nb""# => Json::Str("a\nb".into());
        j_escape_tab: r#""a\tb""# => Json::Str("a\tb".into());
        j_escape_quote: r#""a\"b""# => Json::Str("a\"b".into());
        j_escape_backslash: r#""a\\b""# => Json::Str("a\\b".into());
        j_escape_slash: r#""a\/b""# => Json::Str("a/b".into());
        j_escape_unicode_arabic: r#""\u0645""# => Json::Str("م".into());
        j_surrogate_pair: r#""\ud83c\udf89""# => Json::Str("🎉".into());
    }

    parse_err! {
        j_err_empty: "";
        j_err_trailing: "{} garbage";
        j_err_unterminated_string: "\"abc";
        j_err_unterminated_object: "{\"a\":1";
        j_err_unterminated_array: "[1,2";
        j_err_bad_escape: r#""a\xb""#;
        j_err_bad_unicode_escape: r#""\u00zz""#;
        j_err_key_not_string: "{1:2}";
        j_err_missing_colon: "{\"a\" 1}";
        j_err_missing_comma_array: "[1 2]";
        j_err_bare_word: "hello";
        j_err_single_quotes: "'a'";
    }

    #[test]
    fn j_get_missing_key() {
        let v = parse(r#"{"a":1}"#).unwrap();
        assert_eq!(v.get("b"), None);
    }
    #[test]
    fn j_get_on_non_object() {
        assert_eq!(Json::Num(1.0).get("a"), None);
    }
    #[test]
    fn j_as_str_on_number() {
        assert_eq!(Json::Num(1.0).as_str(), None);
    }
    #[test]
    fn j_num_format_int() {
        assert_eq!(Json::Num(42.0).to_string_compact(), "42");
    }
    #[test]
    fn j_num_format_float() {
        assert_eq!(Json::Num(1.5).to_string_compact(), "1.5");
    }
    #[test]
    fn j_num_format_error_code() {
        assert_eq!(Json::Num(-32602.0).to_string_compact(), "-32602");
    }
    #[test]
    fn j_control_char_escaped_out() {
        assert_eq!(Json::Str("a\u{01}b".into()).to_string_compact(), "\"a\\u0001b\"");
    }
    #[test]
    fn j_roundtrip_nested_mcp_like() {
        let src = r#"{"jsonrpc":"2.0","id":1,"params":{"text":"درس Python","arr":[1,2.5,null]}}"#;
        let v = parse(src).unwrap();
        assert_eq!(parse(&v.to_string_compact()).unwrap(), v);
    }

    // ---- expanded JSON coverage (25 Dec 2026) ----
    parse_ok! {
        j2_zero: "0" => Json::Num(0.0);
        j2_negative_zero: "-0" => Json::Num(0.0);
        j2_half: "0.5" => Json::Num(0.5);
        j2_negative_half: "-0.5" => Json::Num(-0.5);
        j2_big_int: "123456789" => Json::Num(123456789.0);
        j2_exp_upper: "1E10" => Json::Num(1e10);
        j2_exp_plus: "1e+10" => Json::Num(1e10);
        j2_exp_small: "1e-10" => Json::Num(1e-10);
        j2_float_exp: "2.5E-2" => Json::Num(0.025);
        j2_escape_backspace: r#""a\bb""# => Json::Str("a\u{08}b".into());
        j2_escape_formfeed: r#""a\fb""# => Json::Str("a\u{0C}b".into());
        j2_escape_cr: r#""a\rb""# => Json::Str("a\rb".into());
        j2_unicode_hebrew: r#""\u05e9""# => Json::Str("ש".into());
        j2_unicode_isolate: r#""\u2066x\u2069""# => Json::Str("\u{2066}x\u{2069}".into());
        j2_surrogate_rocket: r#""\ud83d\ude80""# => Json::Str("🚀".into());
        j2_lone_high_surrogate_keeps_rest: r#""\ud800ab""# => Json::Str("\u{FFFD}ab".into());
        j2_lone_high_surrogate_keeps_escape: r#""\ud800\nX""# => Json::Str("\u{FFFD}\nX".into());
        j2_high_then_non_low_escape: r#""\ud800\u0041""# => Json::Str("\u{FFFD}A".into());
        j2_lone_low_surrogate: r#""\udc00x""# => Json::Str("\u{FFFD}x".into());
        j2_array_of_arrays: "[[[]]]" => Json::Arr(vec![Json::Arr(vec![Json::Arr(vec![])])]);
        j2_object_in_array: "[{\"a\":1}]" => Json::Arr(vec![Json::obj(vec![("a", Json::Num(1.0))])]);
        j2_array_in_object: "{\"a\":[1,2]}" => Json::obj(vec![("a", Json::Arr(vec![Json::Num(1.0), Json::Num(2.0)]))]);
        j2_duplicate_keys_last_wins: "{\"a\":1,\"a\":2}" => Json::obj(vec![("a", Json::Num(2.0))]);
        j2_unicode_key: "{\"درس\":\"Python\"}" => Json::obj(vec![("درس", Json::Str("Python".into()))]);
        j2_ws_tabs_newlines: "\t\n [ 1 ,\r\n 2 ] \t" => Json::Arr(vec![Json::Num(1.0), Json::Num(2.0)]);
        j2_string_with_braces: "\"{[}]\"" => Json::Str("{[}]".into());
        j2_string_emoji: "\"🎉✅\"" => Json::Str("🎉✅".into());
        j2_nested_mcp_params: "{\"params\":{\"arguments\":{\"text\":\"x\"}}}" => Json::obj(vec![("params", Json::obj(vec![("arguments", Json::obj(vec![("text", Json::Str("x".into()))]))]))]);
    }

    parse_err! {
        j2_err_leading_zero: "01";
        j2_err_trailing_dot: "1.";
        j2_err_leading_dot: ".5";
        j2_err_plus: "+1";
        j2_err_exp_no_digits: "1e";
        j2_err_exp_sign_no_digits: "1e+";
        j2_err_double_minus: "--1";
        j2_err_minus_only: "-";
        j2_err_nan: "NaN";
        j2_err_infinity: "Infinity";
        j2_err_undefined: "undefined";
        j2_err_trailing_comma_array: "[1,]";
        j2_err_trailing_comma_object: "{\"a\":1,}";
        j2_err_missing_value: "{\"a\":}";
        j2_err_missing_key: "{:1}";
        j2_err_overflow: "1e999";
        j2_err_negative_overflow: "-1e999";
        j2_err_hex: "0x10";
        j2_err_underscore_number: "1_000";
        j2_err_two_values: "1 2";
        j2_err_unclosed_nested: "[[1],[2]";
        j2_err_bad_hex_escape: r#""\u00g0""#;
        j2_err_short_unicode_escape: r#""\u041""#;
    }

    #[test]
    fn j2_err_control_char_in_string() {
        assert!(parse("\"a\u{0001}b\"").is_err());
    }
    #[test]
    fn j2_err_deep_nesting() {
        let src = "[".repeat(500) + &"]".repeat(500);
        assert!(parse(&src).is_err());
    }
    #[test]
    fn j2_moderate_nesting_ok() {
        let src = "[".repeat(50) + &"]".repeat(50);
        assert!(parse(&src).is_ok());
    }
    #[test]
    fn j2_serialize_sorted_keys() {
        let v = Json::obj(vec![("b", Json::Num(2.0)), ("a", Json::Num(1.0))]);
        assert_eq!(v.to_string_compact(), "{\"a\":1,\"b\":2}");
    }
    #[test]
    fn j2_serialize_nested() {
        let v = Json::Arr(vec![Json::obj(vec![("x", Json::Bool(true))]), Json::Null]);
        assert_eq!(v.to_string_compact(), "[{\"x\":true},null]");
    }
    #[test]
    fn j2_serialize_all_escapes() {
        let v = Json::Str("\"\\/\n\r\t\u{08}\u{0C}".into());
        assert_eq!(v.to_string_compact(), "\"\\\"\\\\/\\n\\r\\t\\b\\f\"");
    }
    #[test]
    fn j2_serialize_nonfinite_as_null() {
        assert_eq!(Json::Num(f64::INFINITY).to_string_compact(), "null");
        assert_eq!(Json::Num(f64::NAN).to_string_compact(), "null");
    }
    #[test]
    fn j2_serialize_negative_zero() {
        assert_eq!(Json::Num(-0.0).to_string_compact(), "0");
    }
    #[test]
    fn j2_serialize_fraction() {
        assert_eq!(Json::Num(0.25).to_string_compact(), "0.25");
    }
    #[test]
    fn j2_roundtrip_arabic_mcp_call() {
        let src = "{\"method\":\"tools/call\",\"params\":{\"name\":\"mizan_fix_text\",\"arguments\":{\"text\":\"النتيجة 85% في Python\",\"base\":\"rtl\"}}}";
        let v = parse(src).unwrap();
        assert_eq!(parse(&v.to_string_compact()).unwrap(), v);
    }
    #[test]
    fn j2_get_nested() {
        let v = parse("{\"a\":{\"b\":\"c\"}}").unwrap();
        assert_eq!(v.get("a").unwrap().get("b").unwrap().as_str(), Some("c"));
    }
    #[test]
    fn j2_as_str_on_bool() {
        assert_eq!(Json::Bool(true).as_str(), None);
    }
    #[test]
    fn j2_clone_equality() {
        let v = parse("[1,\"a\",{\"k\":null}]").unwrap();
        assert_eq!(v.clone(), v);
    }
}
