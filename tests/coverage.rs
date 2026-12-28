//! Expanded coverage for Mizan (25 Dec 2026): Mohamed Amine's bar is
//! more than 200 passing tests. Every macro case below expands to its
//! own individually counted #[test] with a distinct input/output or
//! invariant assertion — no duplicate padding.

use mizan_mcp::{
    char_direction, detect_base_direction, segment_text, strip_bidi_controls, to_html, to_plain,
    LRI, PDI, RLI,
};
use std::io::Write;
use std::process::{Command, Stdio};

fn lri(s: &str) -> String {
    format!("{LRI}{s}{PDI}")
}
fn rli(s: &str) -> String {
    format!("{RLI}{s}{PDI}")
}
fn strip_isolates(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(c, '\u{2066}' | '\u{2067}' | '\u{2068}' | '\u{2069}'))
        .collect()
}

macro_rules! plain_contains {
    ($($name:ident: $input:expr => $needle:expr;)*) => {
        $(#[test]
        fn $name() {
            let out = to_plain($input, None);
            assert!(out.contains(&$needle), "{:?} not in {:?}", $needle, out);
        })*
    };
}

macro_rules! plain_exact {
    ($($name:ident: $input:expr;)*) => {
        $(#[test]
        fn $name() {
            assert_eq!(to_plain($input, None), $input);
        })*
    };
}

macro_rules! html_contains {
    ($($name:ident: $input:expr => $needle:expr;)*) => {
        $(#[test]
        fn $name() {
            let out = to_html($input, None, "p");
            assert!(out.contains($needle), "{:?} not in {:?}", $needle, out);
        })*
    };
}

macro_rules! detect_is {
    ($($name:ident: $input:expr => $dir:expr;)*) => {
        $(#[test]
        fn $name() {
            assert_eq!(detect_base_direction($input), $dir);
        })*
    };
}

macro_rules! segment_has {
    ($($name:ident: $input:expr => $kind:expr, $text:expr;)*) => {
        $(#[test]
        fn $name() {
            let segs = segment_text($input);
            assert!(
                segs.iter().any(|s| s.kind == $kind && s.text == $text),
                "no {} segment {:?} in {:?}",
                $kind,
                $text,
                segs
            );
        })*
    };
}

macro_rules! idempotent_case {
    ($($name:ident: $input:expr;)*) => {
        $(#[test]
        fn $name() {
            let once = to_plain($input, None);
            assert_eq!(to_plain(&once, None), once, "not idempotent for {:?}", $input);
        })*
    };
}

macro_rules! visible_case {
    ($($name:ident: $input:expr;)*) => {
        $(#[test]
        fn $name() {
            assert_eq!(strip_isolates(&to_plain($input, None)), $input);
        })*
    };
}

// ---------- plain text: foreign terms in Arabic ----------
plain_contains! {
    pc_probabilite_term: "راجع درس Probabilité غدوة" => lri("Probabilité");
    pc_geometrie_term: "راجع درس Géométrie غدوة" => lri("Géométrie");
    pc_rust_term: "اللغة Rust سريعة" => lri("Rust");
    pc_flutter_term: "استعمل Flutter في المشروع" => lri("Flutter");
    pc_multiword_ltr: "افتح Visual Studio Code تو" => lri("Visual Studio Code");
    pc_place_name: "الاجتماع في American Corner Tunis غدوة" => lri("American Corner Tunis");
    pc_two_terms: "اليوم Java وغدوة Python" => lri("Java");
    pc_two_terms_second: "بين Java و Python اختر" => lri("Python");
    pc_city_pair: "من Tunis إلى Sidi Bouzid نسافر" => lri("Sidi Bouzid");
    pc_university: "الجامعة Université de Kairouan كبيرة" => lri("Université de Kairouan");
    pc_faculty: "في FST Sidi Bouzid نقرا" => lri("FST Sidi Bouzid");
    pc_version: "استعمل Python 3.11 تو" => lri("Python 3.11");
    pc_semver: "النسخة v2.0.1 جديدة" => lri("v2.0.1");
    pc_cpp: "درس C++ اليوم" => lri("C++");
    pc_csharp: "درس C# اليوم" => lri("C#");
    pc_nodejs: "استعمل Node.js تو" => lri("Node.js");
    pc_react_jsx: "استعمل React/JSX تو" => lri("React/JSX");
    pc_html_css: "الصفحة HTML/CSS اليوم" => lri("HTML/CSS");
    pc_filename_pdf: "الملف report.pdf موجود" => lri("report.pdf");
    pc_filename_rs: "الملف main.rs موجود" => lri("main.rs");
    pc_bare_domain_path: "افتح google.com/search?q=python تو" => lri("google.com/search?q=python");
    pc_url_parens: "الرابط https://example.com/a_(b) تو" => lri("https://example.com/a_(b)");
    pc_www: "افتح www.example.com تو" => lri("www.example.com");
    pc_bare_domain: "افتح example.com تو" => lri("example.com");
    pc_home_path: "المسار ~/workspace/file.rs موجود" => lri("~/workspace/file.rs");
    pc_windows_path: "المسار C:\\Users\\ghars موجود" => lri("C:\\Users\\ghars");
    pc_hashtag: "الوسم #Tunisie اليوم" => lri("#Tunisie");
    pc_mention: "الذكر @gharsalli اليوم" => lri("@gharsalli");
    pc_inline_math: "المعادلة $E=mc^2$ مشهورة" => lri("$E=mc^2$");
    pc_display_math: "المعادلة $$x+y$$ مشهورة" => lri("$$x+y$$");
    pc_code_cargo: "شغل `cargo test` تو" => lri("`cargo test`");
    pc_code_git: "شغل `git status` تو" => lri("`git status`");
    pc_code_short: "الأمر `ls` بسيط" => lri("`ls`");
    pc_apostrophe_fr: "درس l'algèbre اليوم" => lri("l'algèbre");
    pc_apostrophe_curly: "درس l’algèbre اليوم" => lri("l’algèbre");
    pc_hyphen_fr: "كلمة déjà-vu فرنسية" => lri("déjà-vu");
    pc_hyphen_city: "المدينة Saint-Étienne بعيدة" => lri("Saint-Étienne");
    pc_emoji_before_term: "درس 🎉 Python اليوم" => lri("Python");
    pc_emoji_after_term_outside: "درس Python 📚 غدوة" => format!("{} 📚", lri("Python"));
    pc_emoji_percent: "النتيجة ✅ 85% اليوم" => lri("85%");
    pc_heading_arabic: "# درس Python اليوم" => lri("Python");
    pc_blockquote: "> قال Python اليوم" => lri("Python");
    pc_list_dash: "- درس Python" => lri("Python");
    pc_list_star: "* درس Python" => lri("Python");
    pc_list_plus: "+ درس Python" => lri("Python");
    pc_list_numbered_dot: "1. درس Python" => lri("Python");
    pc_list_numbered_paren: "2) درس Python" => lri("Python");
    pc_image_md: "راجع ![صورة](https://example.com/a.png) تو" => lri("![صورة](https://example.com/a.png)");
    pc_link_ltr_label: "راجع [Python](https://python.org) تو" => lri("[Python](https://python.org)");
    pc_autolink_email: "راجع <mohamed@example.com> تو" => lri("<mohamed@example.com>");
    pc_underscore_italic: "هذا _Python_ مهم" => format!("_{}_", lri("Python"));
    pc_underscore_bold: "هذا __Python__ مهم" => format!("__{}__", lri("Python"));
    pc_strikethrough: "هذا ~~Python~~ مهم" => format!("~~{}~~", lri("Python"));
    pc_bold_italic: "هذا ***Python*** مهم" => format!("***{}***", lri("Python"));
}

// ---------- plain text: numbers ----------
plain_contains! {
    pn_percent_100: "النتيجة 100% كاملة" => lri("100%");
    pn_percent_0: "النتيجة 0% للأسف" => lri("0%");
    pn_percent_spaced: "النتيجة 85 % اليوم" => lri("85 %");
    pn_percent_arabic_sign_western_digits: "النتيجة 85٪ اليوم" => lri("85٪");
    pn_decimal_dot: "المعدل 14.75 من 20" => lri("14.75");
    pn_decimal_comma: "المعدل 14,75 من 20" => lri("14,75");
    pn_thousands_dots: "الثمن 1.000.000 دينار" => lri("1.000.000");
    pn_range_hyphen: "المدى 10-20 درجة" => lri("10-20");
    pn_range_spaced: "المدى 10 - 20 درجة" => lri("10 - 20");
    pn_range_endash: "المدى 10–20 درجة" => lri("10–20");
    pn_range_emdash_spaced: "المدى 10 — 20 درجة" => lri("10 — 20");
    pn_negative: "العدد -42 في الدرس" => lri("-42");
    pn_positive: "العدد +42 في الدرس" => lri("+42");
    pn_pi: "النسبة 3.14 تقريبا" => lri("3.14");
    pn_fraction: "الكسر 1/2 من الكل" => lri("1/2");
    pn_time_905: "الوقت 9:05 صباحا" => lri("9:05");
    pn_time_2359: "الوقت 23:59 ليلا" => lri("23:59");
    pn_time_seconds: "الساعة 14:30:45 تو" => lri("14:30:45");
    pn_time_pm: "الوقت 12:00 PM ظهرا" => lri("12:00 PM");
    pn_time_am: "الوقت 12:00 AM ليلا" => lri("12:00 AM");
    pn_date_slashes: "التاريخ 01/01/2027 بداية" => lri("01/01/2027");
    pn_date_iso: "التاريخ 2026-12-25 اليوم" => lri("2026-12-25");
    pn_ordinal_er: "الترتيب 1er في القسم" => lri("1er");
    pn_ordinal_eme: "الترتيب 2ème في القسم" => lri("2ème");
    pn_degree_c: "الحرارة 37°C عادية" => lri("37°C");
    pn_degree_f: "الحرارة 86°F اليوم" => lri("86°F");
    pn_degree_plain: "الزاوية 90° قائمة" => lri("90°");
    pn_currency_suffix_glued: "الثمن 50€ فقط" => lri("50€");
    pn_currency_prefix_euro: "الثمن €50 فقط" => lri("€50");
    pn_currency_suffix_dollar_spaced: "الثمن 20 $ فقط" => lri("20 $");
    pn_currency_pound: "الثمن £30 فقط" => lri("£30");
    pn_currency_dt_glued: "الثمن 200DT اليوم" => lri("200DT");
    pn_currency_tnd: "الثمن 200 TND اليوم" => lri("200 TND");
    pn_currency_usd: "الثمن 100 USD اليوم" => lri("100 USD");
    pn_phone_fr: "اتصل +33 1 42 68 53 00 غدوة" => lri("+33 1 42 68 53 00");
    pn_phone_local_groups: "الرقم 20 000 000 متاعي" => lri("20 000 000");
    pn_ratio: "النسبة 1:2 في الخلط" => lri("1:2");
    pn_coordinates_first: "الإحداثيات 35.82, 10.64 هنا" => lri("35.82");
    pn_coordinates_second: "الإحداثيات 35.82, 10.64 هنا" => format!(", {}", lri("10.64"));
    pn_half: "العدد 0.5 نصف" => lri("0.5");
    pn_leading_decimal: "العدد .5 نصف" => lri(".5");
    pn_negative_decimal: "النتيجة -0.5 اليوم" => lri("-0.5");
    pn_date_en_month: "يوم 25 Dec 2026 عطلة" => lri("25 Dec 2026");
}

// ---------- plain text: punctuation boundaries ----------
plain_contains! {
    pp_period: "قال Python. ثم كمل" => format!("{}.", lri("Python"));
    pp_arabic_comma: "قال Python، ثم كمل" => format!("{}،", lri("Python"));
    pp_arabic_semicolon: "قال Python؛ ثم كمل" => format!("{}؛", lri("Python"));
    pp_arabic_question: "سأل Python؟ ثم كمل" => format!("{}؟", lri("Python"));
    pp_exclaim: "قال Python! ثم كمل" => format!("{}!", lri("Python"));
    pp_colon: "قال Python: ثم كمل" => format!("{}:", lri("Python"));
    pp_parens: "قال (Python) ثم" => format!("({})", lri("Python"));
    pp_brackets: "قال [Python] ثم" => format!("[{}]", lri("Python"));
    pp_braces: "قال {Python} ثم" => format!("{{{}}}", lri("Python"));
    pp_single_quotes: "قال 'Python' ثم" => format!("'{}'", lri("Python"));
    pp_double_quotes: "قال \"Python\" ثم" => format!("\"{}\"", lri("Python"));
    pp_guillemets: "قال «Python» ثم" => format!("«{}»", lri("Python"));
    pp_curly_double: "قال “Python” ثم" => format!("“{}”", lri("Python"));
    pp_curly_single: "قال ‘Python’ ثم" => format!("‘{}’", lri("Python"));
    pp_ellipsis_dots: "قال Python... ثم" => format!("{}...", lri("Python"));
    pp_ellipsis_char: "قال Python… ثم" => format!("{}…", lri("Python"));
}

// ---------- plain text: Arabic/Hebrew inside LTR ----------
plain_contains! {
    pl_name_in_french: "Bonjour محمد أمين, comment ça va ?" => rli("محمد أمين");
    pl_name_after_apostrophe: "L'examen de محمد est demain." => rli("محمد");
    pl_name_question_fr: "Où est محمد أمين ?" => rli("محمد أمين");
    pl_name_exclaim_fr: "Très bien, merci محمد !" => rli("محمد");
    pl_hebrew_in_french: "Bonjour שלום à tous" => rli("שלום");
    pl_hebrew_arabic_run_in_english: "Hello שלום مرحبا world" => rli("שלום مرحبا");
    pl_arabic_after_english_emoji: "Python 🎉 درس اليوم" => rli("درس اليوم");
    pl_heading_ltr_base: "## Probabilité غدوة" => rli("غدوة");
}

// ---------- plain text: untouched inputs ----------
plain_exact! {
    pe_pure_arabic_sentence: "هذا نص عربي فقط اليوم.";
    pe_pure_french_sentence: "Le cours commence demain matin.";
    pe_pure_english_sentence: "The exam starts tomorrow morning.";
    pe_arabic_indic_100: "العدد ١٠٠ في الدرس";
    pe_arabic_indic_percent: "النسبة ٩٥٪ ممتازة";
    pe_persian_digits: "العدد ۱۲۳ فارسي";
    pe_pure_numbers_arabic: "من 14 إلى 15 معدل";
    pe_pure_numbers_arabic_w: "بين 14 و 15 معدل";
    pe_empty: "";
    pe_spaces: "     ";
    pe_punctuation_only: "!?.,،؛؟";
    pe_emoji_only: "🎉✅📚";
    pe_newlines_only: "\n\n\n";
    pe_hebrew_arabic_only: "مرحبا שלום עולם";
    pe_tabs_only: "\t\t";
}

// ---------- HTML rendering ----------
html_contains! {
    h_rtl_bdi: "درس Python اليوم" => "<p dir=\"rtl\">درس <bdi dir=\"ltr\">Python</bdi> اليوم</p>";
    h_ltr_bdi: "Bonjour محمد أمين" => "<p dir=\"ltr\">Bonjour <bdi dir=\"rtl\">محمد أمين</bdi></p>";
    h_code: "شغل `ls` تو" => "<code dir=\"ltr\">ls</code>";
    h_url: "راجع https://example.com تو" => "<a dir=\"ltr\" href=\"https://example.com\">https://example.com</a>";
    h_www: "راجع www.example.com تو" => "href=\"https://www.example.com\"";
    h_email: "ابعت mohamed@example.com تو" => "href=\"mailto:mohamed@example.com\"";
    h_link_rtl_label: "راجع [درس](https://example.com) تو" => "<bdi dir=\"rtl\">درس</bdi></a>";
    h_image: "راجع ![صورة](https://example.com/a.png) تو" => "<img dir=\"ltr\" src=\"https://example.com/a.png\" alt=\"صورة\">";
    h_percent: "النتيجة 85% اليوم" => "<bdi dir=\"ltr\">85%</bdi>";
    h_currency: "الثمن 50 € اليوم" => "<bdi dir=\"ltr\">50 €</bdi>";
    h_escape_lt: "a < b" => "a &lt; b";
    h_escape_amp: "a & b" => "a &amp; b";
    h_escape_quote: "قال \"Python\" اليوم" => "&quot;<bdi dir=\"ltr\">Python</bdi>&quot;";
    h_line_break: "درس Python\nنكمل Java" => "<br>\nنكمل <bdi dir=\"ltr\">Java</bdi>";
    h_two_paragraphs: "درس Python\n\nBonjour محمد" => "</p><p dir=\"ltr\">Bonjour <bdi dir=\"rtl\">محمد</bdi></p>";
    h_empty: "" => "<p dir=\"ltr\"></p>";
    h_spaces: "   " => "<p dir=\"ltr\"></p>";
    h_pure_arabic: "مرحبا بالعالم" => "<p dir=\"rtl\">مرحبا بالعالم</p>";
    h_pure_english: "Hello world" => "<p dir=\"ltr\">Hello world</p>";
    h_date: "الامتحان 25/12/2026 غدوة" => "<bdi dir=\"ltr\">25/12/2026</bdi>";
    h_guillemets: "قال «Python» اليوم" => "«<bdi dir=\"ltr\">Python</bdi>»";
    h_bold_literal: "هذا **Python** مهم" => "**<bdi dir=\"ltr\">Python</bdi>**";
    h_list_literal: "- درس Python\n- درس Java" => "- درس <bdi dir=\"ltr\">Python</bdi><br>";
    h_heading_literal: "# درس Python" => "<p dir=\"rtl\"># درس <bdi dir=\"ltr\">Python</bdi></p>";
    h_hebrew_base: "שלום hello" => "<p dir=\"rtl\">שלום <bdi dir=\"ltr\">hello</bdi></p>";
    h_hebrew_in_french: "Bonjour שלום" => "<bdi dir=\"rtl\">שלום</bdi>";
    h_math_code: "المعادلة $x^2$ اليوم" => "<code dir=\"ltr\">$x^2$</code>";
    h_path_code: "المسار /home/user موجود" => "<code dir=\"ltr\">/home/user</code>";
    h_hashtag: "الوسم #Tunisie اليوم" => "<bdi dir=\"ltr\">#Tunisie</bdi>";
    h_fence_pre: "درس Java\n\n```python\nprint('مرحبا')\n```" => "<pre dir=\"ltr\"><code>print('مرحبا')\n</code></pre>";
}

#[test]
fn h_custom_tag() {
    let out = to_html("درس Python اليوم", None, "div");
    assert!(out.starts_with("<div dir=\"rtl\">"), "{out}");
    assert!(out.ends_with("</div>"), "{out}");
}
#[test]
fn h_explicit_base_rtl() {
    let out = to_html("hello مرحبا", Some("rtl"), "p");
    assert!(out.starts_with("<p dir=\"rtl\">"), "{out}");
}
#[test]
fn h_explicit_base_ltr() {
    let out = to_html("مرحبا hello", Some("ltr"), "p");
    assert!(out.starts_with("<p dir=\"ltr\">"), "{out}");
    assert!(out.contains("<bdi dir=\"rtl\">مرحبا</bdi>"), "{out}");
}

// ---------- base direction detection ----------
detect_is! {
    d_arabic: "مرحبا بالعالم" => "rtl";
    d_french: "Bonjour le monde" => "ltr";
    d_number_then_arabic: "123 مرحبا" => "rtl";
    d_number_then_french: "123 Bonjour" => "ltr";
    d_emoji_then_arabic: "🎉 مرحبا" => "rtl";
    d_emoji_then_french: "🎉 Bonjour" => "ltr";
    d_percent_then_arabic: "85% النتيجة" => "rtl";
    d_percent_then_english: "85% result" => "ltr";
    d_empty: "" => "ltr";
    d_spaces: "   " => "ltr";
    d_punct_only: "!?" => "ltr";
    d_hebrew: "שלום עולם" => "rtl";
    d_english_then_hebrew: "hello שלום" => "ltr";
    d_fence_then_arabic: "```\ncode\n```\nمرحبا Python" => "rtl";
    d_fence_then_french: "```\ncode\n```\nBonjour محمد" => "ltr";
    d_heading_english_first: "# Python\n\nدرس Java" => "ltr";
    d_paren_arabic: "(مرحبا) hello" => "rtl";
    d_paren_english: "(hello) مرحبا" => "ltr";
    d_guillemet_arabic: "«مرحبا» hello" => "rtl";
    d_accented_french: "Probabilité غدوة" => "ltr";
    // Regression 25 Dec 2026: Latin label before Arabic-majority text.
    d_latin_label_arabic_majority: "2. Public + License صارمة: الناس تشوف، أما ممنوع قانونياً النسخ والتعديل والاستعمال التجاري من غير إذنك." => "rtl";
    d_emoji_latin_first_arabic: "🎉 Python درس اليوم" => "rtl";
    d_number_latin_label_arabic: "1. Private حماية كاملة للكود متاعك من السرقة والتعديل" => "rtl";
    d_french_long_arabic_quote: "Le professeur a expliqué la règle puis il a cité : « العلم في الصغر كالنقش على الحجر ومن جد وجد ومن زرع حصد » avant de continuer le cours." => "ltr";
    d_english_arabic_name: "My name is محمد أمين and I study computer science in Tunisia." => "ltr";
    d_french_arabic_name_long: "Bonjour, je m'appelle محمد أمين et je suis étudiant en informatique." => "ltr";
    d_tie_latin_first: "abc درس" => "ltr";
    d_tie_arabic_first: "درس abc" => "rtl";
    d_near_tie_latin_first: "Python Java درس اليوم" => "ltr";
    d_near_tie_arabic_first: "درس اليوم Python Java" => "rtl";
    d_slight_majority_within_bonus: "Python Java درس اليوم غدا" => "ltr";
    d_clear_majority_overrides_first: "Python Java درس اليوم غدا صباحا مساء ليلا بعد غدوة" => "rtl";
    d_long_french_sentence_in_arabic: "اليوم راجعت الدرس. Le but est clair : obtenir une moyenne entre 14 et 15, sans perdre de temps. غدوة نكمل المراجعة." => "rtl";
    d_list_line_latin_term: "- راجع Conception SI" => "rtl";
    d_path_in_arabic: "المسار /home/user/file.txt موجود" => "rtl";
    d_arabic_many_latin_terms: "راجع Python و Java و Conception SI و Probabilité" => "rtl";
    d_url_does_not_flip_arabic: "راجع https://example.com/very/long/path تو وكمل الدرس غدوة" => "rtl";
}

#[test]
fn regression_latin_label_line_auto_is_rtl() {
    // Exact line Mohamed Amine caught flipped, 25 Dec 2026. Auto
    // detection must match the forced base="rtl" output.
    let input = "2. Public + License صارمة: الناس تشوف، أما ممنوع قانونياً النسخ والتعديل والاستعمال التجاري من غير إذنك.";
    let expected = format!(
        "2. {} صارمة: الناس تشوف، أما ممنوع قانونياً النسخ والتعديل والاستعمال التجاري من غير إذنك.",
        lri("Public + License")
    );
    assert_eq!(to_plain(input, None), expected);
    assert_eq!(to_plain(input, Some("rtl")), expected);
}

#[test]
fn regression_status_block_labels_do_not_flip_arabic() {
    // Exact 8-line status block Mohamed Amine caught flipped worse
    // after Mizan, 28 Dec 2026: the Latin labels outvoted the Arabic,
    // the block detected LTR and the Arabic was wrapped in RLI.
    // Each "Label: content" line takes its base from its content, so
    // labels are LRI-isolated and the Arabic stays bare (the first
    // strong character outside an isolate is Arabic => RTL paragraph).
    let input = "Ishara: 1,327 إشارة بعينات، 3,822 عينة، 0 متحقق منها من الصم. فتنا 1000.\n\
        Tabr3li: خلفية بيضاء، منطق مصلح، tests 52/52.\n\
        Lycée Dachra: واجهات بيضاء وFlutter.\n\
        Rakcha: تحت ثانية، tests 42.\n\
        حنان: صفحة مبهرة بالـlogo، تستنى الـlist.\n\
        هادي: تستنى عنوان الـcenter.\n\
        ICSC: مرحلة ثانية، أجل 7 أيام.\n\
        الفلوس: 0 دينار تو.";
    assert_eq!(detect_base_direction(input), "rtl");
    let out = to_plain(input, None);
    assert!(!out.contains(RLI), "no RLI around Arabic: {out:?}");
    assert_eq!(
        out,
        format!(
            "{}: {} إشارة بعينات، {} عينة، 0 متحقق منها من الصم. فتنا 1000.\n\
             {}: خلفية بيضاء، منطق مصلح، {} {}.\n\
             {}: واجهات بيضاء و{}.\n\
             {}: تحت ثانية، {} 42.\n\
             حنان: صفحة مبهرة بالـ{}، تستنى الـ{}.\n\
             هادي: تستنى عنوان الـ{}.\n\
             {}: مرحلة ثانية، أجل 7 أيام.\n\
             الفلوس: 0 دينار تو.",
            lri("Ishara"),
            lri("1,327"),
            lri("3,822"),
            lri("Tabr3li"),
            lri("tests"),
            lri("52/52"),
            lri("Lycée Dachra"),
            lri("Flutter"),
            lri("Rakcha"),
            lri("tests"),
            lri("logo"),
            lri("list"),
            lri("center"),
            lri("ICSC"),
        )
    );
    // Idempotent, and visible characters unchanged.
    assert_eq!(to_plain(&out, None), out);
    assert_eq!(strip_isolates(&out), input);
}

#[test]
fn label_line_base_comes_from_content_not_label() {
    // Short lines that used to detect LTR on the label + first bonus.
    assert_eq!(detect_base_direction("Rakcha: تحت ثانية، tests 42."), "rtl");
    assert_eq!(detect_base_direction("Lycée Dachra: واجهات بيضاء وFlutter."), "rtl");
    assert_eq!(detect_base_direction("Tabr3li: خلفية بيضاء، منطق مصلح، tests 52/52."), "rtl");
    // An Arabic label already anchors RTL (Arabic frame, as in
    // "قال: Python، Java، و Rust لغات."); only Latin labels rescue.
    assert_eq!(detect_base_direction("ملاحظة: this page is ready now"), "ltr");
    assert_eq!(detect_base_direction("Note: this page is ready now"), "ltr");
    // Not label lines: a sentence ending in a colon, a URL, a time.
    assert_eq!(
        detect_base_direction("Le professeur a expliqué la règle puis il a cité : « العلم في الصغر كالنقش على الحجر ومن جد وجد ومن زرع حصد » avant de continuer le cours."),
        "ltr"
    );
}

// ---------- segmentation ----------
segment_has! {
    s_number_percent: "النتيجة 85% في Python" => "number", "85%";
    s_code_span: "شغل `ls` تو" => "code", "`ls`";
    s_url: "راجع https://example.com تو" => "url", "https://example.com";
    s_email: "ابعت a@b.com تو" => "email", "a@b.com";
    s_link: "راجع [درس](https://example.com) تو" => "link", "[درس](https://example.com)";
    s_parabreak: "درس Python\n\nBonjour محمد" => "parabreak", "\n";
    s_break: "درس Python\nنكمل Java" => "break", "\n";
    s_fence: "```py\nx=1\n```\nدرس Java" => "fence", "```py\nx=1\n```\n";
    s_number_currency: "الثمن 50 € اليوم" => "number", "50 €";
    s_number_date: "الامتحان 25/12/2026 غدوة" => "number", "25/12/2026";
    s_number_time: "الساعة 14h30 تو" => "number", "14h30";
    s_number_phone: "اتصل +216 20 000 000 غدوة" => "number", "+216 20 000 000";
    s_number_range_spaced: "المدى 10 - 20 درجة" => "number", "10 - 20";
    s_math_code: "المعادلة $x^2$ اليوم" => "code", "$x^2$";
    s_display_math_code: "المعادلة $$x+y$$ اليوم" => "code", "$$x+y$$";
}

#[test]
fn s_directions_mixed() {
    let segs = segment_text("مرحبا hello שלום");
    assert!(segs.iter().any(|s| s.direction == "rtl"));
    assert!(segs.iter().any(|s| s.direction == "ltr" && s.text.contains("hello")));
}
#[test]
fn s_reconstructs_input() {
    let input = "النتيجة 85% في درس Python اليوم.";
    let joined: String = segment_text(input).iter().map(|s| s.text.as_str()).collect();
    assert_eq!(joined, input);
}
#[test]
fn s_empty_no_segments_or_neutral() {
    assert!(segment_text("").iter().all(|s| s.text.is_empty() || s.direction == "neutral"));
}

// ---------- idempotence corpus (each its own test) ----------
idempotent_case! {
    i_percent_term: "النتيجة 85% في درس Rust اليوم.";
    i_bold: "هذا **Rust** مهم جدا";
    i_link: "راجع [الدرس](https://example.com/y) غدوة";
    i_code: "شغل `cargo build` تو";
    i_list: "- راجع Rust\n- راجع Java";
    i_paragraphs: "مرحبا Python\n\nBonjour محمد أمين";
    i_date_time_money: "الامتحان 01/01/2027 على 9h05، الثمن 100 DT";
    i_phone: "اتصل على +216 98 765 432 غدوة";
    i_quotes: "قال «Rust» و (Rust) اليوم";
    i_french_name: "Je suis محمد أمين, étudiant.";
    i_range: "المدى 10 - 20 درجة اليوم";
    i_display_math: "المعادلة $$a+b$$ في الدرس";
    i_coordinates: "الإحداثيات 35.82, 10.64 هنا";
    i_table: "| الاسم | Python |\n| محمد | Java |";
    i_heading_list: "# درس Python\n\n- أولا Java\n- ثانيا Rust";
    i_fence: "```rust\nfn main() {}\n```\nبعدها درس Java";
    i_email_url: "ابعت a@b.com أو افتح https://example.com تو";
    i_hebrew_mix: "مرحبا שלום hello بالعالم";
    i_emoji: "أحسنت 🎉 في Python بنسبة 95% ✅";
    i_currency_mix: "الثمن 50 € أو 200DT أو $60 اليوم";
}

// ---------- visible-characters invariant corpus ----------
visible_case! {
    v_term_sentence: "اليوم درست درس Géométrie في الجامعة.";
    v_percent_sentence: "النتيجة كانت 95% في الامتحان النهائي.";
    v_french_name: "Mon ami محمد أمين habite à Tunis.";
    v_code_sentence: "شغل الأمر `python3 main.py` ثم اضغط Enter.";
    v_url_sentence: "الموقع هو https://example.com/page?id=3 للمراجعة.";
    v_quoted: "قال الأستاذ: «الامتحان غدوة» (Monday).";
    v_price: "السعر 12.500 دينار فقط لا غير!";
    v_long_french: "راجعت الدرس. Le but est clair et simple. غدوة نكمل.";
    v_numbers_mix: "المعدل 14,75 والثمن 200 DT والحرارة 30°C.";
    v_markdown_mix: "هذا **Python** و *Java* و `Rust` معا";
    v_link_mix: "راجع [الدرس](https://example.com/x?a=1) غدوة صباحا";
    v_list_mix: "- درس Python\n- درس Conception SI\n- درس Java";
    v_paragraphs_mix: "درس Python اليوم\n\nBonjour محمد أمين\n\nنكمل Java غدوة";
    v_hebrew_mix: "Bonjour שלום et مرحبا à tous les amis";
    v_emoji_mix: "أحسنت 🎉🎉 في درس Python اليوم ✅";
    v_phone_mix: "اتصل على +216 20 000 000 قبل الساعة 14h30";
    v_date_mix: "الامتحان يوم 25/12/2026 على الساعة 16:30 تماما";
    v_path_mix: "المسار /home/user/project موجود على القرص";
    v_math_mix: "المعادلة $x^2 + 1$ و $$y = 2x$$ في الدرس";
    v_range_mix: "الحرارة بين 10 - 20 درجة والمدى 5–15 أيضا";
}

// ---------- misc API ----------
#[test]
fn m_char_direction_arabic() {
    assert_eq!(char_direction('م'), "rtl");
}
#[test]
fn m_char_direction_hebrew() {
    assert_eq!(char_direction('ש'), "rtl");
}
#[test]
fn m_char_direction_latin() {
    assert_eq!(char_direction('P'), "ltr");
}
#[test]
fn m_char_direction_accented() {
    assert_eq!(char_direction('é'), "ltr");
}
#[test]
fn m_char_direction_digit_neutral() {
    assert_eq!(char_direction('5'), "neutral");
}
#[test]
fn m_char_direction_punct_neutral() {
    assert_eq!(char_direction('،'), "neutral");
}
#[test]
fn m_strip_controls_removes_isolates() {
    assert_eq!(strip_bidi_controls(&format!("a{LRI}b{PDI}c")), "abc");
}
#[test]
fn m_strip_controls_removes_override() {
    assert_eq!(strip_bidi_controls("a\u{202E}b"), "ab");
}
#[test]
fn m_strip_controls_removes_marks() {
    assert_eq!(strip_bidi_controls("a\u{200E}b\u{200F}c\u{061C}d"), "abcd");
}
#[test]
fn m_plain_explicit_base_ltr() {
    let out = to_plain("مرحبا hello", Some("ltr"));
    assert!(out.contains(&rli("مرحبا")), "{out:?}");
}
#[test]
fn m_plain_explicit_base_rtl() {
    let out = to_plain("hello مرحبا", Some("rtl"));
    assert!(out.contains(&lri("hello")), "{out:?}");
}
#[test]
fn m_trojan_override_neutralized() {
    let out = to_plain("درس \u{202E}Python اليوم", None);
    assert!(!out.contains('\u{202E}'), "{out:?}");
    assert!(out.contains(&lri("Python")), "{out:?}");
}

// ---------- MCP protocol over stdio ----------
fn run_mcp(lines: &[&str]) -> Vec<String> {
    let bin = env!("CARGO_BIN_EXE_mizan-mcp");
    let mut child = Command::new(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn mizan-mcp");
    {
        let stdin = child.stdin.as_mut().unwrap();
        for line in lines {
            writeln!(stdin, "{line}").unwrap();
        }
    }
    let out = child.wait_with_output().expect("wait mizan-mcp");
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|s| s.to_string())
        .collect()
}

#[test]
fn mcp_initialize() {
    let r = run_mcp(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#,
    ]);
    assert_eq!(r.len(), 1);
    assert!(r[0].contains("\"name\":\"mizan\""), "{}", r[0]);
    assert!(r[0].contains("\"protocolVersion\":\"2024-11-05\""), "{}", r[0]);
}
#[test]
fn mcp_initialized_notification_no_reply() {
    let r = run_mcp(&[r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#]);
    assert!(r.is_empty(), "{r:?}");
}
#[test]
fn mcp_ping() {
    let r = run_mcp(&[r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#]);
    assert_eq!(r.len(), 1);
    assert!(r[0].contains("\"id\":7"), "{}", r[0]);
    assert!(r[0].contains("\"result\":{}"), "{}", r[0]);
}
#[test]
fn mcp_tools_list_three_tools() {
    let r = run_mcp(&[r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#]);
    assert!(r[0].contains("mizan_fix_text"), "{}", r[0]);
    assert!(r[0].contains("mizan_render_html"), "{}", r[0]);
    assert!(r[0].contains("mizan_detect_direction"), "{}", r[0]);
}
#[test]
fn mcp_call_fix_text() {
    let r = run_mcp(&[
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":"النتيجة 85% في Python"}}}"#,
    ]);
    assert!(r[0].contains("\\u2066") || r[0].contains('\u{2066}'), "{}", r[0]);
    assert!(r[0].contains("85%"), "{}", r[0]);
}
#[test]
fn mcp_call_render_html() {
    let r = run_mcp(&[
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"mizan_render_html","arguments":{"text":"درس Python اليوم"}}}"#,
    ]);
    assert!(r[0].contains("dir=\\\"rtl\\\""), "{}", r[0]);
    assert!(r[0].contains("<bdi"), "{}", r[0]);
}
#[test]
fn mcp_call_detect_direction() {
    let r = run_mcp(&[
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"mizan_detect_direction","arguments":{"text":"مرحبا Python"}}}"#,
    ]);
    assert!(r[0].contains("base_direction"), "{}", r[0]);
    assert!(r[0].contains("rtl"), "{}", r[0]);
}
#[test]
fn mcp_call_unknown_tool_error() {
    let r = run_mcp(&[
        r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"nope","arguments":{"text":"x"}}}"#,
    ]);
    assert!(r[0].contains("-32602"), "{}", r[0]);
    assert!(r[0].contains("unknown tool"), "{}", r[0]);
}
#[test]
fn mcp_call_missing_text_error() {
    let r = run_mcp(&[
        r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{}}}"#,
    ]);
    assert!(r[0].contains("-32602"), "{}", r[0]);
}
#[test]
fn mcp_call_missing_name_error() {
    let r = run_mcp(&[
        r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"arguments":{"text":"x"}}}"#,
    ]);
    assert!(r[0].contains("-32602"), "{}", r[0]);
}
#[test]
fn mcp_call_bad_base_error() {
    let r = run_mcp(&[
        r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":"x","base":"sideways"}}}"#,
    ]);
    assert!(r[0].contains("-32602"), "{}", r[0]);
}
#[test]
fn mcp_unknown_method_error() {
    let r = run_mcp(&[r#"{"jsonrpc":"2.0","id":9,"method":"no/such"}"#]);
    assert!(r[0].contains("-32601"), "{}", r[0]);
}
#[test]
fn mcp_malformed_json_parse_error() {
    let r = run_mcp(&["{not json"]);
    assert_eq!(r.len(), 1);
    assert!(r[0].contains("-32700"), "{}", r[0]);
}
#[test]
fn mcp_string_id_preserved() {
    let r = run_mcp(&[r#"{"jsonrpc":"2.0","id":"abc-1","method":"ping"}"#]);
    assert!(r[0].contains("\"id\":\"abc-1\""), "{}", r[0]);
}
#[test]
fn mcp_full_session_sequence() {
    let r = run_mcp(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":"درس Java غدوة"}}}"#,
    ]);
    assert_eq!(r.len(), 3, "{r:?}");
}
#[test]
fn mcp_blank_lines_ignored() {
    let r = run_mcp(&["", "   ", r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#]);
    assert_eq!(r.len(), 1, "{r:?}");
}
#[test]
fn mcp_call_with_base_override() {
    let r = run_mcp(&[
        r#"{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"mizan_fix_text","arguments":{"text":"hello مرحبا","base":"ltr"}}}"#,
    ]);
    assert!(r[0].contains("result"), "{}", r[0]);
    assert!(!r[0].contains("error"), "{}", r[0]);
}
#[test]
fn mcp_call_html_custom_tag() {
    let r = run_mcp(&[
        r#"{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"mizan_render_html","arguments":{"text":"درس Python","tag":"div"}}}"#,
    ]);
    assert!(r[0].contains("<div"), "{}", r[0]);
}
