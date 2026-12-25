//! Exact-output coverage for Mizan (25 Dec 2026): full-string
//! expectations for numbers/currency/dates/times/phones, punctuation
//! boundaries, Markdown structures, HTML rendering, direction
//! detection, segmentation, char_direction and control stripping.
//! Each macro case is its own individually counted #[test].

use mizan_mcp::{
    char_direction, detect_base_direction, html_escape, segment_text, strip_bidi_controls,
    to_html, to_plain,
};

macro_rules! exact_plain {
    ($($name:ident: $input:expr => $want:expr;)*) => {
        $(#[test]
        fn $name() {
            assert_eq!(to_plain($input, None), $want);
        })*
    };
}

// ---- num_exact ----
exact_plain! {
    x_num_exact_001: "القيمة 85% اليوم" => "القيمة \u{2066}85%\u{2069} اليوم";
    x_num_exact_002: "القيمة 92.5% اليوم" => "القيمة \u{2066}92.5%\u{2069} اليوم";
    x_num_exact_003: "القيمة 14,75 اليوم" => "القيمة \u{2066}14,75\u{2069} اليوم";
    x_num_exact_004: "القيمة 12.500 اليوم" => "القيمة \u{2066}12.500\u{2069} اليوم";
    x_num_exact_005: "القيمة 50 € اليوم" => "القيمة \u{2066}50 €\u{2069} اليوم";
    x_num_exact_006: "القيمة 200 DT اليوم" => "القيمة \u{2066}200 DT\u{2069} اليوم";
    x_num_exact_007: "القيمة $75 اليوم" => "القيمة \u{2066}$75\u{2069} اليوم";
    x_num_exact_008: "القيمة 25/12/2026 اليوم" => "القيمة \u{2066}25/12/2026\u{2069} اليوم";
    x_num_exact_009: "القيمة 14h30 اليوم" => "القيمة \u{2066}14h30\u{2069} اليوم";
    x_num_exact_010: "القيمة 9:05 اليوم" => "القيمة \u{2066}9:05\u{2069} اليوم";
    x_num_exact_011: "القيمة 16:30 اليوم" => "القيمة \u{2066}16:30\u{2069} اليوم";
    x_num_exact_012: "القيمة +216 56 260 456 اليوم" => "القيمة \u{2066}+216 56 260 456\u{2069} اليوم";
    x_num_exact_013: "القيمة 10-20 اليوم" => "القيمة \u{2066}10-20\u{2069} اليوم";
    x_num_exact_014: "القيمة 10 - 20 اليوم" => "القيمة \u{2066}10 - 20\u{2069} اليوم";
    x_num_exact_015: "القيمة -5°C اليوم" => "القيمة \u{2066}-5°C\u{2069} اليوم";
    x_num_exact_016: "القيمة 37°C اليوم" => "القيمة \u{2066}37°C\u{2069} اليوم";
    x_num_exact_017: "القيمة 12 500 اليوم" => "القيمة \u{2066}12 500\u{2069} اليوم";
    x_num_exact_018: "القيمة 1 000 000 اليوم" => "القيمة \u{2066}1 000 000\u{2069} اليوم";
    x_num_exact_019: "القيمة 1er اليوم" => "القيمة \u{2066}1er\u{2069} اليوم";
    x_num_exact_020: "القيمة 2ème اليوم" => "القيمة \u{2066}2ème\u{2069} اليوم";
    x_num_exact_021: "القيمة 1st اليوم" => "القيمة \u{2066}1st\u{2069} اليوم";
    x_num_exact_022: "القيمة 3rd اليوم" => "القيمة \u{2066}3rd\u{2069} اليوم";
    x_num_exact_023: "القيمة 0xFF اليوم" => "القيمة \u{2066}0xFF\u{2069} اليوم";
    x_num_exact_024: "القيمة 1e5 اليوم" => "القيمة \u{2066}1e5\u{2069} اليوم";
    x_num_exact_025: "القيمة 50kg اليوم" => "القيمة \u{2066}50kg\u{2069} اليوم";
    x_num_exact_026: "القيمة 3D اليوم" => "القيمة \u{2066}3D\u{2069} اليوم";
    x_num_exact_027: "القيمة 1/2 اليوم" => "القيمة \u{2066}1/2\u{2069} اليوم";
    x_num_exact_028: "القيمة 85/100 اليوم" => "القيمة \u{2066}85/100\u{2069} اليوم";
    x_num_exact_029: "القيمة 3.14 اليوم" => "القيمة \u{2066}3.14\u{2069} اليوم";
    x_num_exact_030: "القيمة 0.5 اليوم" => "القيمة \u{2066}0.5\u{2069} اليوم";
    x_num_exact_031: "القيمة +42.5 اليوم" => "القيمة \u{2066}+42.5\u{2069} اليوم";
    x_num_exact_032: "القيمة 12 500,50 اليوم" => "القيمة \u{2066}12 500,50\u{2069} اليوم";
    x_num_exact_033: "القيمة 2026-12-25 اليوم" => "القيمة \u{2066}2026-12-25\u{2069} اليوم";
    x_num_exact_034: "القيمة 23:59 اليوم" => "القيمة \u{2066}23:59\u{2069} اليوم";
    x_num_exact_035: "القيمة 90° اليوم" => "القيمة \u{2066}90°\u{2069} اليوم";
    x_num_exact_036: "القيمة 100 USD اليوم" => "القيمة \u{2066}100 USD\u{2069} اليوم";
    x_num_exact_037: "القيمة €50 اليوم" => "القيمة \u{2066}€50\u{2069} اليوم";
    x_num_exact_038: "القيمة -42 اليوم" => "القيمة \u{2066}-42\u{2069} اليوم";
    x_num_exact_039: "القيمة 1:2 اليوم" => "القيمة \u{2066}1:2\u{2069} اليوم";
    x_num_exact_040: "القيمة 14:30:45 اليوم" => "القيمة \u{2066}14:30:45\u{2069} اليوم";
    x_num_exact_041: "القيمة 9h05 اليوم" => "القيمة \u{2066}9h05\u{2069} اليوم";
    x_num_exact_042: "القيمة 4K اليوم" => "القيمة \u{2066}4K\u{2069} اليوم";
    x_num_exact_043: "القيمة 5G اليوم" => "القيمة \u{2066}5G\u{2069} اليوم";
    x_num_exact_044: "القيمة 2nd اليوم" => "القيمة \u{2066}2nd\u{2069} اليوم";
    x_num_exact_045: "القيمة 1ère اليوم" => "القيمة \u{2066}1ère\u{2069} اليوم";
    x_num_exact_046: "القيمة 0b1010 اليوم" => "القيمة \u{2066}0b1010\u{2069} اليوم";
    x_num_exact_047: "القيمة 86°F اليوم" => "القيمة \u{2066}86°F\u{2069} اليوم";
    x_num_exact_048: "القيمة 20 $ اليوم" => "القيمة \u{2066}20 $\u{2069} اليوم";
    x_num_exact_049: "القيمة 500¥ اليوم" => "القيمة \u{2066}500¥\u{2069} اليوم";
    x_num_exact_050: "القيمة 92% اليوم" => "القيمة \u{2066}92%\u{2069} اليوم";
    x_num_exact_051: "القيمة 7.5% اليوم" => "القيمة \u{2066}7.5%\u{2069} اليوم";
    x_num_exact_052: "القيمة 1 250,75 اليوم" => "القيمة \u{2066}1 250,75\u{2069} اليوم";
    x_num_exact_053: "القيمة 31/12/2026 اليوم" => "القيمة \u{2066}31/12/2026\u{2069} اليوم";
    x_num_exact_054: "القيمة 8h00 اليوم" => "القيمة \u{2066}8h00\u{2069} اليوم";
    x_num_exact_055: "القيمة 0.25 اليوم" => "القيمة \u{2066}0.25\u{2069} اليوم";
    x_num_exact_056: "القيمة 2.5e3 اليوم" => "القيمة \u{2066}2.5e3\u{2069} اليوم";
}

// ---- untouched ----
exact_plain! {
    x_untouched_001: "العدد 2026 في الدرس" => "العدد 2026 في الدرس";
    x_untouched_002: "العدد ١٢٣٤ في الدرس" => "العدد ١٢٣٤ في الدرس";
    x_untouched_003: "العدد ۱۲۳۴ فارسي" => "العدد ۱۲۳۴ فارسي";
    x_untouched_004: "هذا نص عربي كامل اليوم." => "هذا نص عربي كامل اليوم.";
    x_untouched_005: "The exam starts tomorrow." => "The exam starts tomorrow.";
    x_untouched_006: "שלום עולם היום מחר" => "שלום עולם היום מחר";
    x_untouched_007: "ܫܠܡܐ ܒܥܠܡܐ" => "ܫܠܡܐ ܒܥܠܡܐ";
    x_untouched_008: "123 456 789" => "123 456 789";
    x_untouched_009: "🎉✅📚🚀" => "🎉✅📚🚀";
    x_untouched_010: "\t \t" => "\t \t";
    x_untouched_011: "مرحبا שלום עולם بالعالم" => "مرحبا שלום עולם بالعالم";
    x_untouched_012: "Bonjour le monde entier" => "Bonjour le monde entier";
    x_untouched_013: "Hello beautiful world" => "Hello beautiful world";
}

// ---- punct_exact ----
exact_plain! {
    x_punct_exact_001: "قال Java، ثم كمل" => "قال \u{2066}Java\u{2069}، ثم كمل";
    x_punct_exact_002: "قال Rust؛ ثم كمل" => "قال \u{2066}Rust\u{2069}؛ ثم كمل";
    x_punct_exact_003: "قال Go؟ ثم كمل" => "قال \u{2066}Go\u{2069}؟ ثم كمل";
    x_punct_exact_004: "قال Docker! ثم كمل" => "قال \u{2066}Docker\u{2069}! ثم كمل";
    x_punct_exact_005: "قال Linux: ثم كمل" => "قال \u{2066}Linux\u{2069}: ثم كمل";
    x_punct_exact_006: "قال Git... ثم كمل" => "قال \u{2066}Git\u{2069}... ثم كمل";
    x_punct_exact_007: "قال SQL… ثم كمل" => "قال \u{2066}SQL\u{2069}… ثم كمل";
}

// ---- wrap_exact ----
exact_plain! {
    x_wrap_exact_001: "هذا «Python» مهم" => "هذا «\u{2066}Python\u{2069}» مهم";
    x_wrap_exact_002: "هذا \"Python\" مهم" => "هذا \"\u{2066}Python\u{2069}\" مهم";
    x_wrap_exact_003: "هذا (Python) مهم" => "هذا (\u{2066}Python\u{2069}) مهم";
    x_wrap_exact_004: "هذا [Python] مهم" => "هذا [\u{2066}Python\u{2069}] مهم";
    x_wrap_exact_005: "هذا {Python} مهم" => "هذا {\u{2066}Python\u{2069}} مهم";
    x_wrap_exact_006: "هذا “Python” مهم" => "هذا “\u{2066}Python\u{2069}” مهم";
    x_wrap_exact_007: "هذا ‘Python’ مهم" => "هذا ‘\u{2066}Python\u{2069}’ مهم";
    x_wrap_exact_008: "هذا *Python* مهم" => "هذا *\u{2066}Python\u{2069}* مهم";
}

// ---- md_exact ----
exact_plain! {
    x_md_exact_001: "# درس Python ##" => "# درس \u{2066}Python\u{2069} ##";
    x_md_exact_002: "- راجع Python" => "- راجع \u{2066}Python\u{2069}";
    x_md_exact_003: "- [x] درس Python" => "- [x] درس \u{2066}Python\u{2069}";
    x_md_exact_004: "- [ ] درس Java" => "- [ ] درس \u{2066}Java\u{2069}";
    x_md_exact_005: "1. أولا Java" => "1. أولا \u{2066}Java\u{2069}";
    x_md_exact_006: "| الاسم | Python |" => "| الاسم | \u{2066}Python\u{2069} |";
    x_md_exact_007: "راجع [الدرس](https://example.com/x) غدوة" => "راجع \u{2066}[الدرس](https://example.com/x)\u{2069} غدوة";
    x_md_exact_008: "شغل ``ls `x` `` تو" => "شغل \u{2066}``ls `x` ``\u{2069} تو";
    x_md_exact_009: "المعادلة $x^2+1$ اليوم" => "المعادلة \u{2066}$x^2+1$\u{2069} اليوم";
    x_md_exact_010: "المعادلة $$y=2x$$ اليوم" => "المعادلة \u{2066}$$y=2x$$\u{2069} اليوم";
    x_md_exact_011: "المسار ../file.txt موجود" => "المسار \u{2066}../file.txt\u{2069} موجود";
    x_md_exact_012: "المسار ~/file.txt موجود" => "المسار \u{2066}~/file.txt\u{2069} موجود";
    x_md_exact_013: "المسار /etc/hosts موجود" => "المسار \u{2066}/etc/hosts\u{2069} موجود";
    x_md_exact_014: "الذكر @mohamed.amine اليوم" => "الذكر \u{2066}@mohamed.amine\u{2069} اليوم";
    x_md_exact_015: "راجع https://example.com/x?a=1 تو" => "راجع \u{2066}https://example.com/x?a=1\u{2069} تو";
    x_md_exact_016: "راجع <https://example.com/x> تو" => "راجع \u{2066}<https://example.com/x>\u{2069} تو";
    x_md_exact_017: "```python\nprint('مرحبا')\n```\nدرس Java" => "```python\nprint('مرحبا')\n```\nدرس \u{2066}Java\u{2069}";
    x_md_exact_018: "~~~\ncode مرحبا\n~~~\nدرس Rust" => "~~~\ncode مرحبا\n~~~\nدرس \u{2066}Rust\u{2069}";
    x_md_exact_019: "Hello שלום world" => "Hello \u{2067}שלום\u{2069} world";
    x_md_exact_020: "שלום hello עולם" => "שלום \u{2066}hello\u{2069} עולם";
    x_md_exact_021: "أحسنت 🎉 في Python اليوم" => "أحسنت 🎉 في \u{2066}Python\u{2069} اليوم";
    x_md_exact_022: "درس Python 🎉 غدوة" => "درس \u{2066}Python\u{2069} 🎉 غدوة";
    x_md_exact_023: "الثمن +42.5 اليوم" => "الثمن \u{2066}+42.5\u{2069} اليوم";
    x_md_exact_024: "النسبة +85% اليوم" => "النسبة \u{2066}+85%\u{2069} اليوم";
    x_md_exact_025: "الحرارة +30°C اليوم" => "الحرارة \u{2066}+30°C\u{2069} اليوم";
    x_md_exact_026: "الثمن 12 500,50 دينار" => "الثمن \u{2066}12 500,50\u{2069} دينار";
    x_md_exact_027: "الوزن 50kg اليوم" => "الوزن \u{2066}50kg\u{2069} اليوم";
    x_md_exact_028: "تقنية 3D اليوم" => "تقنية \u{2066}3D\u{2069} اليوم";
    x_md_exact_029: "درس C++17 اليوم" => "درس \u{2066}C++17\u{2069} اليوم";
    x_md_exact_030: "التاريخ 25/12/2026 14h30 تو" => "التاريخ \u{2066}25/12/2026\u{2069} \u{2066}14h30\u{2069} تو";
    x_md_exact_031: "المدى -10 - -5 اليوم" => "المدى \u{2066}-10\u{2069} - \u{2066}-5\u{2069} اليوم";
    x_md_exact_032: "a@b.com مرحبا بالعالم" => "\u{2066}a@b.com\u{2069} مرحبا بالعالم";
}

// ---- HTML exact rendering ----
macro_rules! exact_html {
    ($($name:ident: $input:expr => $want:expr;)*) => {
        $(#[test]
        fn $name() {
            assert_eq!(to_html($input, None, "p"), $want);
        })*
    };
}
exact_html! {
    h_ar_term: "درس Python اليوم" => "<p dir=\"rtl\">درس <bdi dir=\"ltr\">Python</bdi> اليوم</p>";
    h_fr_name: "Bonjour محمد أمين" => "<p dir=\"ltr\">Bonjour <bdi dir=\"rtl\">محمد أمين</bdi></p>";
    h_en_hebrew: "Hello שלום world" => "<p dir=\"ltr\">Hello <bdi dir=\"rtl\">שלום</bdi> world</p>";
    h_hebrew_en: "שלום hello עולם" => "<p dir=\"rtl\">שלום <bdi dir=\"ltr\">hello</bdi> עולם</p>";
    h_percent: "النتيجة 85% اليوم" => "<p dir=\"rtl\">النتيجة <bdi dir=\"ltr\">85%</bdi> اليوم</p>";
    h_currency: "الثمن 50 € اليوم" => "<p dir=\"rtl\">الثمن <bdi dir=\"ltr\">50 €</bdi> اليوم</p>";
    h_date_time: "الامتحان 25/12/2026 على 14h30" => "<p dir=\"rtl\">الامتحان <bdi dir=\"ltr\">25/12/2026</bdi> على <bdi dir=\"ltr\">14h30</bdi></p>";
    h_phone: "اتصل +216 56 260 456 غدوة" => "<p dir=\"rtl\">اتصل <bdi dir=\"ltr\">+216 56 260 456</bdi> غدوة</p>";
    h_code: "شغل `cargo test` تو" => "<p dir=\"rtl\">شغل <code dir=\"ltr\">cargo test</code> تو</p>";
    h_url_query: "راجع https://example.com/x?a=1&b=2 تو" => "<p dir=\"rtl\">راجع <a dir=\"ltr\" href=\"https://example.com/x?a=1&amp;b=2\">https://example.com/x?a=1&amp;b=2</a> تو</p>";
    h_www: "راجع www.example.com تو" => "<p dir=\"rtl\">راجع <a dir=\"ltr\" href=\"https://www.example.com\">www.example.com</a> تو</p>";
    h_email: "ابعت mohamed@example.com تو" => "<p dir=\"rtl\">ابعت <a dir=\"ltr\" href=\"mailto:mohamed@example.com\">mohamed@example.com</a> تو</p>";
    h_link_rtl_label: "راجع [الدرس](https://example.com/x) تو" => "<p dir=\"rtl\">راجع <a dir=\"ltr\" href=\"https://example.com/x\"><bdi dir=\"rtl\">الدرس</bdi></a> تو</p>";
    h_link_ltr_label: "راجع [Python](https://python.org) تو" => "<p dir=\"rtl\">راجع <a dir=\"ltr\" href=\"https://python.org\">Python</a> تو</p>";
    h_image: "راجع ![صورة](https://example.com/a.png) تو" => "<p dir=\"rtl\">راجع <img dir=\"ltr\" src=\"https://example.com/a.png\" alt=\"صورة\"> تو</p>";
    h_guillemets: "قال «Python» اليوم" => "<p dir=\"rtl\">قال «<bdi dir=\"ltr\">Python</bdi>» اليوم</p>";
    h_bold_literal: "هذا **Python** مهم" => "<p dir=\"rtl\">هذا **<bdi dir=\"ltr\">Python</bdi>** مهم</p>";
    h_escape_all: "a < b & c > d" => "<p dir=\"ltr\">a &lt; b &amp; c &gt; d</p>";
    h_escape_quote: "قال \"Python\" اليوم" => "<p dir=\"rtl\">قال &quot;<bdi dir=\"ltr\">Python</bdi>&quot; اليوم</p>";
    h_line_break: "درس Python\nنكمل Java" => "<p dir=\"rtl\">درس <bdi dir=\"ltr\">Python</bdi><br>\nنكمل <bdi dir=\"ltr\">Java</bdi></p>";
    h_two_paras: "درس Python\n\nBonjour محمد" => "<p dir=\"rtl\">درس <bdi dir=\"ltr\">Python</bdi></p><p dir=\"ltr\">Bonjour <bdi dir=\"rtl\">محمد</bdi></p>";
    h_heading_literal: "# درس Python" => "<p dir=\"rtl\"># درس <bdi dir=\"ltr\">Python</bdi></p>";
    h_list_literal: "- راجع Python\n- راجع Java" => "<p dir=\"rtl\">- راجع <bdi dir=\"ltr\">Python</bdi><br>\n- راجع <bdi dir=\"ltr\">Java</bdi></p>";
    h_table_literal: "| الاسم | Python |" => "<p dir=\"rtl\">| الاسم | <bdi dir=\"ltr\">Python</bdi> |</p>";
    h_math: "المعادلة $x^2+1$ اليوم" => "<p dir=\"rtl\">المعادلة <code dir=\"ltr\">$x^2+1$</code> اليوم</p>";
    h_path: "المسار /home/user/file.txt موجود" => "<p dir=\"rtl\">المسار <code dir=\"ltr\">/home/user/file.txt</code> موجود</p>";
    h_hashtag: "الوسم #Tunisie اليوم" => "<p dir=\"rtl\">الوسم <bdi dir=\"ltr\">#Tunisie</bdi> اليوم</p>";
    h_mention: "الذكر @mohamed.amine اليوم" => "<p dir=\"rtl\">الذكر <bdi dir=\"ltr\">@mohamed.amine</bdi> اليوم</p>";
    h_fence: "```python\nprint('مرحبا')\n```" => "<pre dir=\"ltr\"><code>print('مرحبا')\n</code></pre>";
    h_para_fence: "درس Java\n\n```\ncode <x>\n```" => "<p dir=\"rtl\">درس <bdi dir=\"ltr\">Java</bdi></p><pre dir=\"ltr\"><code>code &lt;x&gt;\n</code></pre>";
    h_pure_ar: "مرحبا بالعالم" => "<p dir=\"rtl\">مرحبا بالعالم</p>";
    h_pure_en: "Hello world" => "<p dir=\"ltr\">Hello world</p>";
    h_empty: "" => "<p dir=\"ltr\"></p>";
    h_spaces: "   " => "<p dir=\"ltr\"></p>";
    h_emoji_only: "🎉✅" => "<p dir=\"ltr\">🎉✅</p>";
    h_emoji_term: "أحسنت 🎉 في Python" => "<p dir=\"rtl\">أحسنت 🎉 في <bdi dir=\"ltr\">Python</bdi></p>";
    h_glued_unit: "الوزن 50kg اليوم" => "<p dir=\"rtl\">الوزن <bdi dir=\"ltr\">50kg</bdi> اليوم</p>";
    h_task_list: "- [x] درس Python" => "<p dir=\"rtl\">- [x] درس <bdi dir=\"ltr\">Python</bdi></p>";
    h_parens: "قال (Python) اليوم" => "<p dir=\"rtl\">قال (<bdi dir=\"ltr\">Python</bdi>) اليوم</p>";
    h_autolink: "راجع <https://example.com/x> تو" => "<p dir=\"rtl\">راجع <a dir=\"ltr\" href=\"https://example.com/x\">https://example.com/x</a> تو</p>";
    h_autolink_email: "راجع <a@b.com> تو" => "<p dir=\"rtl\">راجع <a dir=\"ltr\" href=\"mailto:a@b.com\">a@b.com</a> تو</p>";
    h_two_currency: "الثمن $50 و $60 اليوم" => "<p dir=\"rtl\">الثمن <bdi dir=\"ltr\">$50</bdi> و <bdi dir=\"ltr\">$60</bdi> اليوم</p>";
}

#[test]
fn h_tag_div() {
    assert_eq!(to_html("درس Python", None, "div"), "<div dir=\"rtl\">درس <bdi dir=\"ltr\">Python</bdi></div>");
}
#[test]
fn h_tag_section() {
    assert_eq!(to_html("Bonjour محمد", None, "section"), "<section dir=\"ltr\">Bonjour <bdi dir=\"rtl\">محمد</bdi></section>");
}
#[test]
fn h_tag_h2() {
    assert_eq!(to_html("درس Java", None, "h2"), "<h2 dir=\"rtl\">درس <bdi dir=\"ltr\">Java</bdi></h2>");
}
#[test]
fn h_base_rtl_override() {
    assert_eq!(to_html("hello مرحبا", Some("rtl"), "p"), "<p dir=\"rtl\"><bdi dir=\"ltr\">hello</bdi> مرحبا</p>");
}
#[test]
fn h_base_ltr_override() {
    assert_eq!(to_html("مرحبا hello", Some("ltr"), "p"), "<p dir=\"ltr\"><bdi dir=\"rtl\">مرحبا</bdi> hello</p>");
}

// ---- detect_direction exact ----
macro_rules! exact_detect {
    ($($name:ident: $input:expr => $want:expr;)*) => {
        $(#[test]
        fn $name() {
            assert_eq!(detect_base_direction($input), $want);
        })*
    };
}
exact_detect! {
    d_pure_ar: "مرحبا بالعالم اليوم" => "rtl";
    d_pure_fr: "Bonjour le monde entier" => "ltr";
    d_pure_en: "Hello world today" => "ltr";
    d_pure_he: "שלום עולם היום" => "rtl";
    d_syriac: "ܫܠܡܐ ܒܥܠܡܐ ܛܒܐ" => "rtl";
    d_nko: "ߊߟߎ ߞߊ߲" => "rtl";
    d_thaana: "ދިވެހި ބަސް" => "rtl";
    d_ar_term: "درس Python" => "rtl";
    d_term_ar: "Python درس" => "ltr";
    d_ar_majority: "درس اليوم Python Java" => "rtl";
    d_ltr_majority: "Python Java درس اليوم" => "ltr";
    d_fr_course: "Le cours de Probabilité commence demain matin" => "ltr";
    d_ar_course: "راجع درس Probabilité غدوة صباحا" => "rtl";
    d_emoji_ar: "🎉🎉 مرحبا بالعالم" => "rtl";
    d_emoji_fr: "🎉🎉 Bonjour le monde" => "ltr";
    d_percent_ar: "85% مرحبا" => "rtl";
    d_percent_fr: "85% Bonjour" => "ltr";
    d_code_ar: "`python code here` مرحبا" => "rtl";
    d_code_fr: "`python code here` Bonjour" => "ltr";
    d_url_ar: "https://example.com/a/b مرحبا بالعالم" => "rtl";
    d_url_fr: "https://example.com/a/b Bonjour le monde" => "ltr";
    d_email_ar: "a@b.com مرحبا بالعالم" => "rtl";
    d_email_fr: "a@b.com Bonjour le monde" => "ltr";
    d_path_ar: "/home/user موجود هنا" => "rtl";
    d_checkbox_ar: "- [x] درس Python اليوم" => "rtl";
    d_checkbox_empty_ar: "- [ ] درس Python اليوم" => "rtl";
    d_heading_ltr_first: "# Python Java\n\nدرس اليوم غدوة صباحا" => "ltr";
    d_heading_rtl_first: "# درس اليوم\n\nPython Java Rust" => "rtl";
    d_quoted_term_ar: "قال «Python» اليوم غدوة" => "rtl";
    d_quoted_ar_fr: "Il a dit «مرحبا» hier matin" => "ltr";
    d_numbered_ar: "1. درس Python" => "rtl";
    d_label_ar_majority: "2. Python درس اليوم غدوة صباحا مساء" => "rtl";
    d_ar_en_ar: "مرحبا hello بالعالم اليوم" => "rtl";
    d_fr_ar_fr: "Bonjour مرحبا le monde entier" => "ltr";
    d_he_en_he: "שלום hello עולם היום" => "rtl";
    d_en_he_en: "Hello שלום world today" => "ltr";
    d_link_ar_label: "[درس](https://example.com) Python" => "rtl";
    d_numbers_only: "12345" => "ltr";
    d_punct_only: "!?.," => "ltr";
    d_emoji_only: "🎉✅📚" => "ltr";
    d_empty: "" => "ltr";
    d_spaces: "   " => "ltr";
    d_newlines: "\n\n" => "ltr";
    d_single_ar: "مرحبا" => "rtl";
    d_single_fr: "Bonjour" => "ltr";
    d_single_he: "שלום" => "rtl";
    d_nbsp_ar: "مرحبا\u{00A0}Python اليوم" => "rtl";
    d_math_ar: "المعادلة $x+y$ اليوم غدوة" => "rtl";
}

// ---- segmentation exact ----
fn seg_list(input: &str) -> Vec<(&'static str, &'static str, String)> {
    segment_text(input).into_iter().map(|s| (s.kind, s.direction, s.text)).collect()
}
macro_rules! exact_segments {
    ($($name:ident: $input:expr => [$($kind:expr, $dir:expr, $text:expr);*];)*) => {
        $(#[test]
        fn $name() {
            let want: Vec<(&'static str, &'static str, String)> =
                vec![$(($kind, $dir, $text.to_string())),*];
            assert_eq!(seg_list($input), want);
        })*
    };
}
exact_segments! {
    s_ar_term: "درس Python اليوم" => ["text", "rtl", "درس "; "text", "ltr", "Python "; "text", "rtl", "اليوم"];
    s_percent: "النتيجة 85% اليوم" => ["text", "rtl", "النتيجة "; "number", "ltr", "85%"; "text", "neutral", " "; "text", "rtl", "اليوم"];
    s_code: "شغل `ls` تو" => ["text", "rtl", "شغل "; "code", "ltr", "`ls`"; "text", "neutral", " "; "text", "rtl", "تو"];
    s_url: "راجع https://example.com تو" => ["text", "rtl", "راجع "; "url", "ltr", "https://example.com"; "text", "neutral", " "; "text", "rtl", "تو"];
    s_email: "ابعت a@b.com تو" => ["text", "rtl", "ابعت "; "email", "ltr", "a@b.com"; "text", "neutral", " "; "text", "rtl", "تو"];
    s_link: "راجع [درس](https://example.com) تو" => ["text", "rtl", "راجع "; "link", "rtl", "[درس](https://example.com)"; "text", "neutral", " "; "text", "rtl", "تو"];
    s_phone: "اتصل +216 56 260 456 غدوة" => ["text", "rtl", "اتصل "; "number", "ltr", "+216 56 260 456"; "text", "neutral", " "; "text", "rtl", "غدوة"];
    s_date_time: "التاريخ 25/12/2026 14h30 تو" => ["text", "rtl", "التاريخ "; "number", "ltr", "25/12/2026"; "text", "neutral", " "; "number", "ltr", "14h30"; "text", "neutral", " "; "text", "rtl", "تو"];
    s_break: "درس Python\nنكمل Java" => ["text", "rtl", "درس "; "text", "ltr", "Python"; "break", "neutral", "\n"; "text", "rtl", "نكمل "; "text", "ltr", "Java"];
    s_parabreak: "درس Python\n\nBonjour محمد" => ["text", "rtl", "درس "; "text", "ltr", "Python"; "break", "neutral", "\n"; "parabreak", "neutral", "\n"; "text", "ltr", "Bonjour "; "text", "rtl", "محمد"];
    s_fence: "```py\nx=1\n```\nدرس Java" => ["fence", "ltr", "```py\nx=1\n```\n"; "text", "rtl", "درس "; "text", "ltr", "Java"];
    s_glued: "الوزن 50kg اليوم" => ["text", "rtl", "الوزن "; "text", "ltr", "50kg "; "text", "rtl", "اليوم"];
    s_checkbox: "- [x] درس Python" => ["text", "neutral", "- [x] "; "text", "rtl", "درس "; "text", "ltr", "Python"];
    s_math: "المعادلة $x^2$ اليوم" => ["text", "rtl", "المعادلة "; "code", "ltr", "$x^2$"; "text", "neutral", " "; "text", "rtl", "اليوم"];
    s_path: "المسار /etc/hosts موجود" => ["text", "rtl", "المسار "; "code", "ltr", "/etc/hosts"; "text", "neutral", " "; "text", "rtl", "موجود"];
    s_currency: "الثمن 50 € اليوم" => ["text", "rtl", "الثمن "; "number", "ltr", "50 €"; "text", "neutral", " "; "text", "rtl", "اليوم"];
    s_fr_name: "Bonjour محمد" => ["text", "ltr", "Bonjour "; "text", "rtl", "محمد"];
    s_empty: "" => [];
}

// ---- char_direction ----
macro_rules! exact_char_dir {
    ($($name:ident: $ch:expr => $want:expr;)*) => {
        $(#[test]
        fn $name() {
            assert_eq!(char_direction($ch), $want);
        })*
    };
}
exact_char_dir! {
    cd_arabic: 'م' => "rtl";
    cd_arabic_alef: 'ا' => "rtl";
    cd_hebrew: 'ש' => "rtl";
    cd_syriac: 'ܐ' => "rtl";
    cd_thaana: 'ހ' => "rtl";
    cd_nko: 'ߊ' => "rtl";
    cd_arabic_supplement: 'ݐ' => "rtl";
    cd_latin: 'P' => "ltr";
    cd_latin_lower: 'z' => "ltr";
    cd_accented: 'é' => "ltr";
    cd_greek: 'α' => "ltr";
    cd_cyrillic: 'ж' => "ltr";
    cd_armenian: 'ա' => "ltr";
    cd_georgian: 'ა' => "ltr";
    cd_cjk: '中' => "ltr";
    cd_hiragana: 'あ' => "ltr";
    cd_hangul: '한' => "ltr";
    cd_devanagari: 'अ' => "ltr";
    cd_digit: '5' => "neutral";
    cd_arabic_indic_digit: '٥' => "neutral";
    cd_space: ' ' => "neutral";
    cd_arabic_comma: '،' => "neutral";
    cd_arabic_question: '؟' => "neutral";
    cd_percent: '%' => "neutral";
    cd_emoji: '🎉' => "neutral";
    cd_underscore: '_' => "neutral";
    cd_dash: '-' => "neutral";
    cd_euro: '€' => "neutral";
}

// ---- strip_bidi_controls / html_escape / explicit base ----
macro_rules! exact_strip {
    ($($name:ident: $input:expr => $want:expr;)*) => {
        $(#[test]
        fn $name() {
            assert_eq!(strip_bidi_controls($input), $want);
        })*
    };
}
exact_strip! {
    st_lri: "a\u{2066}b" => "ab";
    st_rli: "a\u{2067}b" => "ab";
    st_fsi: "a\u{2068}b" => "ab";
    st_pdi: "a\u{2069}b" => "ab";
    st_lre: "a\u{202A}b" => "ab";
    st_rle: "a\u{202B}b" => "ab";
    st_pdf: "a\u{202C}b" => "ab";
    st_lro: "a\u{202D}b" => "ab";
    st_rlo: "a\u{202E}b" => "ab";
    st_lrm: "a\u{200E}b" => "ab";
    st_rlm: "a\u{200F}b" => "ab";
    st_alm: "a\u{061C}b" => "ab";
    st_all: "\u{2066}\u{2067}\u{2068}\u{2069}\u{202A}\u{202B}\u{202C}\u{202D}\u{202E}\u{200E}\u{200F}\u{061C}x" => "x";
    st_keeps_zwj: "a\u{200D}b" => "a\u{200D}b";
    st_keeps_zwnj: "a\u{200C}b" => "a\u{200C}b";
    st_plain: "مرحبا Python 85%" => "مرحبا Python 85%";
    st_empty: "" => "";
}

macro_rules! exact_escape {
    ($($name:ident: $input:expr => $want:expr;)*) => {
        $(#[test]
        fn $name() {
            assert_eq!(html_escape($input), $want);
        })*
    };
}
exact_escape! {
    esc_amp: "a & b" => "a &amp; b";
    esc_lt: "a < b" => "a &lt; b";
    esc_gt: "a > b" => "a &gt; b";
    esc_quote: "say \"hi\"" => "say &quot;hi&quot;";
    esc_all: "<a href=\"x\">&</a>" => "&lt;a href=&quot;x&quot;&gt;&amp;&lt;/a&gt;";
    esc_arabic_kept: "مرحبا <Python>" => "مرحبا &lt;Python&gt;";
    esc_single_quote_kept: "l'examen" => "l'examen";
    esc_empty: "" => "";
    esc_no_double: "&amp;" => "&amp;amp;";
}

#[test]
fn base_rtl_forces_ltr_isolate() {
    assert_eq!(to_plain("hello world", Some("rtl")), "\u{2066}hello world\u{2069}");
}
#[test]
fn base_ltr_forces_rtl_isolate() {
    assert_eq!(to_plain("مرحبا بالعالم", Some("ltr")), "\u{2067}مرحبا بالعالم\u{2069}");
}
#[test]
fn base_rtl_number_isolate() {
    assert_eq!(to_plain("85%", Some("rtl")), "\u{2066}85%\u{2069}");
}
#[test]
fn base_ltr_number_plain() {
    assert_eq!(to_plain("85%", Some("ltr")), "85%");
}
#[test]
fn base_rtl_pure_digits_plain() {
    assert_eq!(to_plain("2026", Some("rtl")), "2026");
}
#[test]
fn base_ltr_code_plain() {
    assert_eq!(to_plain("`ls`", Some("ltr")), "`ls`");
}
#[test]
fn base_rtl_code_isolate() {
    assert_eq!(to_plain("`ls`", Some("rtl")), "\u{2066}`ls`\u{2069}");
}
