//! Generated combination corpus for Mizan (25 Dec 2026): Mohamed
//! Amine ordered more than 1000 tests. Every table entry below is a
//! distinct input (Arabic/French/English/Hebrew segments combined
//! with numbers, punctuation, quotes, Markdown, links, code and
//! emoji) and expands to its own individually counted #[test]
//! asserting the full invariant bundle:
//!   * visible characters unchanged (modulo stripped bidi controls)
//!   * idempotence, also under explicit rtl/ltr base overrides
//!   * isolate balance: depth never negative, never nested, ends at
//!     zero, no empty isolate, no newline inside an isolate, no
//!     isolate starting/ending with whitespace, no FSI/override/mark
//!     controls in the output
//!   * segment_text reconstructs the (control-stripped) input, with
//!     only known kinds/directions and no empty segments
//!   * HTML: balanced <bdi>, a dir attribute, no isolate characters

use mizan_mcp::{detect_base_direction, segment_text, strip_bidi_controls, to_html, to_plain, LRI, PDI, RLI};

fn strip_isolates(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(c, '\u{2066}' | '\u{2067}' | '\u{2068}' | '\u{2069}'))
        .collect()
}

fn check(input: &str) {
    let want_visible = strip_bidi_controls(input);
    for base in [None, Some("rtl"), Some("ltr")] {
        let out = to_plain(input, base);
        assert_eq!(strip_isolates(&out), want_visible, "visible changed for {input:?} base={base:?}");
        assert_eq!(to_plain(&out, base), out, "not idempotent for {input:?} base={base:?}");
        // Isolate balance / nesting / shape.
        let mut depth = 0i32;
        let mut inner = String::new();
        for ch in out.chars() {
            match ch {
                LRI | RLI => {
                    depth += 1;
                    assert_eq!(depth, 1, "nested isolate in {out:?}");
                    inner.clear();
                }
                PDI => {
                    depth -= 1;
                    assert_eq!(depth, 0, "unbalanced PDI in {out:?}");
                    assert!(!inner.is_empty(), "empty isolate in {out:?}");
                    assert!(!inner.contains('\n'), "isolate spans lines in {out:?}");
                    assert_eq!(inner.trim(), inner, "isolate padded with whitespace in {out:?}");
                }
                '\u{2068}' | '\u{202A}'..='\u{202E}' | '\u{200E}' | '\u{200F}' | '\u{061C}' => {
                    panic!("bidi control {ch:?} survived in {out:?}")
                }
                _ => {
                    if depth == 1 {
                        inner.push(ch);
                    }
                }
            }
        }
        assert_eq!(depth, 0, "unclosed isolate in {out:?}");
    }
    // Segmentation reconstructs the input.
    let segs = segment_text(input);
    let joined: String = segs.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(joined, want_visible, "segments do not reconstruct {input:?}");
    for s in &segs {
        assert!(!s.text.is_empty(), "empty segment in {input:?}");
        assert!(
            matches!(s.kind, "text" | "code" | "url" | "email" | "link" | "number" | "fence" | "break" | "parabreak"),
            "unknown kind {:?} in {input:?}",
            s.kind
        );
        assert!(matches!(s.direction, "ltr" | "rtl" | "neutral"), "unknown direction {:?}", s.direction);
    }
    // HTML shape.
    let html = to_html(input, None, "p");
    assert_eq!(html.matches("<bdi").count(), html.matches("</bdi>").count(), "unbalanced bdi in {html:?}");
    assert!(html.contains("dir=\""), "no dir attribute in {html:?}");
    assert!(!html.contains(LRI) && !html.contains(RLI) && !html.contains(PDI), "isolate in HTML {html:?}");
    assert!(matches!(detect_base_direction(input), "ltr" | "rtl"));
}

macro_rules! corpus_case {
    ($($name:ident: $input:expr;)*) => {
        $(#[test]
        fn $name() {
            check($input);
        })*
    };
}

// ---- ar_term ----
corpus_case! {
    c_ar_term_001: "درس Python اليوم.";
    c_ar_term_002: "راجع Conception SI غدوة، ثم نكمل";
    c_ar_term_003: "قال الأستاذ C++ في القسم؛ وبعدها نرتاح";
    c_ar_term_004: "افتح American Corner Tunis تو؟";
    c_ar_term_005: "الاجتماع حول GitHub صباحا...";
    c_ar_term_006: "نكمل Probabilité بعد العطلة!";
    c_ar_term_007: "حضرت déjà-vu في الدار";
    c_ar_term_008: "الامتحان في React/JSX نهار الاثنين.";
    c_ar_term_009: "درس Firebase اليوم، ثم نكمل";
    c_ar_term_010: "راجع Java غدوة؛ وبعدها نرتاح";
    c_ar_term_011: "قال الأستاذ Visual Studio Code في القسم؟";
    c_ar_term_012: "افتح C# تو...";
    c_ar_term_013: "الاجتماع حول TypeScript صباحا!";
    c_ar_term_014: "نكمل Docker بعد العطلة";
    c_ar_term_015: "حضرت Géométrie في الدار.";
    c_ar_term_016: "الامتحان في Node.js نهار الاثنين، ثم نكمل";
    c_ar_term_017: "درس FST Sidi Bouzid اليوم؛ وبعدها نرتاح";
    c_ar_term_018: "راجع Linux غدوة؟";
    c_ar_term_019: "قال الأستاذ Rust في القسم...";
    c_ar_term_020: "افتح l'examen تو!";
    c_ar_term_021: "الاجتماع حول HTML/CSS صباحا";
    c_ar_term_022: "نكمل Flutter بعد العطلة.";
    c_ar_term_023: "حضرت Python في الدار، ثم نكمل";
    c_ar_term_024: "الامتحان في Conception SI نهار الاثنين؛ وبعدها نرتاح";
    c_ar_term_025: "درس C++ اليوم؟";
    c_ar_term_026: "راجع American Corner Tunis غدوة...";
    c_ar_term_027: "قال الأستاذ GitHub في القسم!";
    c_ar_term_028: "افتح Probabilité تو";
    c_ar_term_029: "الاجتماع حول déjà-vu صباحا.";
    c_ar_term_030: "نكمل React/JSX بعد العطلة، ثم نكمل";
    c_ar_term_031: "حضرت Firebase في الدار؛ وبعدها نرتاح";
    c_ar_term_032: "الامتحان في Java نهار الاثنين؟";
    c_ar_term_033: "درس Visual Studio Code اليوم...";
    c_ar_term_034: "راجع C# غدوة!";
    c_ar_term_035: "قال الأستاذ TypeScript في القسم";
    c_ar_term_036: "افتح Docker تو.";
    c_ar_term_037: "الاجتماع حول Géométrie صباحا، ثم نكمل";
    c_ar_term_038: "نكمل Node.js بعد العطلة؛ وبعدها نرتاح";
    c_ar_term_039: "حضرت FST Sidi Bouzid في الدار؟";
    c_ar_term_040: "الامتحان في Linux نهار الاثنين...";
    c_ar_term_041: "درس Rust اليوم!";
    c_ar_term_042: "راجع l'examen غدوة";
    c_ar_term_043: "قال الأستاذ HTML/CSS في القسم.";
    c_ar_term_044: "افتح Flutter تو، ثم نكمل";
    c_ar_term_045: "الاجتماع حول Python صباحا؛ وبعدها نرتاح";
    c_ar_term_046: "نكمل Conception SI بعد العطلة؟";
    c_ar_term_047: "حضرت C++ في الدار...";
    c_ar_term_048: "الامتحان في American Corner Tunis نهار الاثنين!";
    c_ar_term_049: "درس GitHub اليوم";
    c_ar_term_050: "راجع Probabilité غدوة.";
    c_ar_term_051: "قال الأستاذ déjà-vu في القسم، ثم نكمل";
    c_ar_term_052: "افتح React/JSX تو؛ وبعدها نرتاح";
    c_ar_term_053: "الاجتماع حول Firebase صباحا؟";
    c_ar_term_054: "نكمل Java بعد العطلة...";
    c_ar_term_055: "حضرت Visual Studio Code في الدار!";
    c_ar_term_056: "الامتحان في C# نهار الاثنين";
}

// ---- fr_ar ----
corpus_case! {
    c_fr_ar_001: "Bonjour محمد أمين comment ça va.";
    c_fr_ar_002: "Je m'appelle سمر et je suis étudiant !";
    c_fr_ar_003: "Le professeur ريم explique la règle ?";
    c_fr_ar_004: "Merci beaucoup نورهان à demain, merci.";
    c_fr_ar_005: "Où est فارس ce matin.";
    c_fr_ar_006: "Bienvenue خالد dans notre classe !";
    c_fr_ar_007: "Bonjour ياسين comment ça va ?";
    c_fr_ar_008: "Je m'appelle أمين الغرسلي et je suis étudiant, merci.";
    c_fr_ar_009: "Le professeur محمد أمين explique la règle.";
    c_fr_ar_010: "Merci beaucoup سمر à demain !";
    c_fr_ar_011: "Où est ريم ce matin ?";
    c_fr_ar_012: "Bienvenue نورهان dans notre classe, merci.";
    c_fr_ar_013: "Bonjour فارس comment ça va.";
    c_fr_ar_014: "Je m'appelle خالد et je suis étudiant !";
    c_fr_ar_015: "Le professeur ياسين explique la règle ?";
    c_fr_ar_016: "Merci beaucoup أمين الغرسلي à demain, merci.";
    c_fr_ar_017: "Où est محمد أمين ce matin.";
    c_fr_ar_018: "Bienvenue سمر dans notre classe !";
    c_fr_ar_019: "Bonjour ريم comment ça va ?";
    c_fr_ar_020: "Je m'appelle نورهان et je suis étudiant, merci.";
    c_fr_ar_021: "Le professeur فارس explique la règle.";
    c_fr_ar_022: "Merci beaucoup خالد à demain !";
    c_fr_ar_023: "Où est ياسين ce matin ?";
    c_fr_ar_024: "Bienvenue أمين الغرسلي dans notre classe, merci.";
}

// ---- en_rtl ----
corpus_case! {
    c_en_rtl_001: "Hello مرحبا welcome back.";
    c_en_rtl_002: "My friend עולם studies here!";
    c_en_rtl_003: "Thank you شكرا see you soon";
    c_en_rtl_004: "The teacher שלום explains today.";
    c_en_rtl_005: "Hello السلام welcome back!";
    c_en_rtl_006: "My friend בוקר טוב studies here";
    c_en_rtl_007: "Thank you محمد see you soon.";
    c_en_rtl_008: "The teacher תודה explains today!";
    c_en_rtl_009: "Hello مرحبا welcome back";
    c_en_rtl_010: "My friend עולם studies here.";
    c_en_rtl_011: "Thank you شكرا see you soon!";
    c_en_rtl_012: "The teacher שלום explains today";
    c_en_rtl_013: "Hello السلام welcome back.";
    c_en_rtl_014: "My friend בוקר טוב studies here!";
    c_en_rtl_015: "Thank you محمد see you soon";
    c_en_rtl_016: "The teacher תודה explains today.";
    c_en_rtl_017: "Hello مرحبا welcome back!";
    c_en_rtl_018: "My friend עולם studies here";
    c_en_rtl_019: "Thank you شكرا see you soon.";
    c_en_rtl_020: "The teacher שלום explains today!";
    c_en_rtl_021: "Hello السلام welcome back";
    c_en_rtl_022: "My friend בוקר טוב studies here.";
    c_en_rtl_023: "Thank you محمد see you soon!";
    c_en_rtl_024: "The teacher תודה explains today";
}

// ---- he_en ----
corpus_case! {
    c_he_en_001: "שלום Python היום.";
    c_he_en_002: "בוקר טוב l'examen מחר!";
    c_he_en_003: "תודה רבה FST Sidi Bouzid עכשיו";
    c_he_en_004: "השיעור Docker בבוקר.";
    c_he_en_005: "שלום Visual Studio Code היום!";
    c_he_en_006: "בוקר טוב React/JSX מחר";
    c_he_en_007: "תודה רבה GitHub עכשיו.";
    c_he_en_008: "השיעור Conception SI בבוקר!";
    c_he_en_009: "שלום HTML/CSS היום";
    c_he_en_010: "בוקר טוב Linux מחר.";
    c_he_en_011: "תודה רבה Géométrie עכשיו!";
    c_he_en_012: "השיעור C# בבוקר";
    c_he_en_013: "שלום Firebase היום.";
    c_he_en_014: "בוקר טוב Probabilité מחר!";
    c_he_en_015: "תודה רבה C++ עכשיו";
    c_he_en_016: "השיעור Flutter בבוקר.";
    c_he_en_017: "שלום Rust היום!";
    c_he_en_018: "בוקר טוב Node.js מחר";
    c_he_en_019: "תודה רבה TypeScript עכשיו.";
    c_he_en_020: "השיעור Java בבוקר!";
}

// ---- ar_num ----
corpus_case! {
    c_ar_num_001: "النتيجة 85% اليوم.";
    c_ar_num_002: "الثمن 25/12/2026 فقط...";
    c_ar_num_003: "الامتحان -5°C غدوة، ثم نكمل";
    c_ar_num_004: "القيمة 3rd في الدرس!";
    c_ar_num_005: "المعدل 3.14 من عشرين؛ وبعدها نرتاح";
    c_ar_num_006: "الحرارة 100 USD برا";
    c_ar_num_007: "النتيجة 5G اليوم؟";
    c_ar_num_008: "الثمن 85% فقط.";
    c_ar_num_009: "الامتحان 25/12/2026 غدوة...";
    c_ar_num_010: "القيمة -5°C في الدرس، ثم نكمل";
    c_ar_num_011: "المعدل 3rd من عشرين!";
    c_ar_num_012: "الحرارة 3.14 برا؛ وبعدها نرتاح";
    c_ar_num_013: "النتيجة 100 USD اليوم";
    c_ar_num_014: "الثمن 5G فقط؟";
    c_ar_num_015: "الامتحان 85% غدوة.";
    c_ar_num_016: "القيمة 25/12/2026 في الدرس...";
    c_ar_num_017: "المعدل -5°C من عشرين، ثم نكمل";
    c_ar_num_018: "الحرارة 3rd برا!";
    c_ar_num_019: "النتيجة 3.14 اليوم؛ وبعدها نرتاح";
    c_ar_num_020: "الثمن 100 USD فقط";
    c_ar_num_021: "الامتحان 5G غدوة؟";
    c_ar_num_022: "القيمة 85% في الدرس.";
    c_ar_num_023: "المعدل 25/12/2026 من عشرين...";
    c_ar_num_024: "الحرارة -5°C برا، ثم نكمل";
    c_ar_num_025: "النتيجة 3rd اليوم!";
    c_ar_num_026: "الثمن 3.14 فقط؛ وبعدها نرتاح";
    c_ar_num_027: "الامتحان 100 USD غدوة";
    c_ar_num_028: "القيمة 5G في الدرس؟";
    c_ar_num_029: "المعدل 85% من عشرين.";
    c_ar_num_030: "الحرارة 25/12/2026 برا...";
    c_ar_num_031: "النتيجة -5°C اليوم، ثم نكمل";
    c_ar_num_032: "الثمن 3rd فقط!";
    c_ar_num_033: "الامتحان 3.14 غدوة؛ وبعدها نرتاح";
    c_ar_num_034: "القيمة 100 USD في الدرس";
    c_ar_num_035: "المعدل 5G من عشرين؟";
    c_ar_num_036: "الحرارة 85% برا.";
    c_ar_num_037: "النتيجة 25/12/2026 اليوم...";
    c_ar_num_038: "الثمن -5°C فقط، ثم نكمل";
    c_ar_num_039: "الامتحان 3rd غدوة!";
    c_ar_num_040: "القيمة 3.14 في الدرس؛ وبعدها نرتاح";
    c_ar_num_041: "المعدل 100 USD من عشرين";
    c_ar_num_042: "الحرارة 5G برا؟";
}

// ---- mixed4 ----
corpus_case! {
    c_mixed4_001: "مرحبا שלום Python 85% اليوم";
    c_mixed4_002: "السلام עולם Node.js +216 56 260 456 غدوة";
    c_mixed4_003: "أهلا תודה Firebase 0xFF تو";
    c_mixed4_004: "صباح الخير שלום Conception SI 23:59 اليوم";
    c_mixed4_005: "مرحبا עולם FST Sidi Bouzid 1ère غدوة";
    c_mixed4_006: "السلام תודה Java $75 تو";
    c_mixed4_007: "أهلا שלום C++ 1 000 000 اليوم";
    c_mixed4_008: "صباح الخير עולם Linux 3.14 غدوة";
    c_mixed4_009: "مرحبا תודה Visual Studio Code 14:30:45 تو";
    c_mixed4_010: "السلام שלום American Corner Tunis 92.5% اليوم";
    c_mixed4_011: "أهلا עולם Rust 10-20 غدوة";
    c_mixed4_012: "صباح الخير תודה C# 1e5 تو";
    c_mixed4_013: "مرحبا שלום GitHub 90° اليوم";
    c_mixed4_014: "السلام עולם l'examen 0b1010 غدوة";
    c_mixed4_015: "أهلا תודה TypeScript 25/12/2026 تو";
    c_mixed4_016: "صباح الخير שלום Probabilité 1er اليوم";
    c_mixed4_017: "مرحبا עולם HTML/CSS 0.5 غدوة";
    c_mixed4_018: "السلام תודה Docker 9h05 تو";
    c_mixed4_019: "أهلا שלום déjà-vu 14,75 اليوم";
    c_mixed4_020: "صباح الخير עולם Flutter 10 - 20 غدوة";
    c_mixed4_021: "مرحبا תודה Géométrie 50kg تو";
    c_mixed4_022: "السلام שלום React/JSX 100 USD اليوم";
    c_mixed4_023: "أهلا עולם Python 86°F غدوة";
    c_mixed4_024: "صباح الخير תודה Node.js 14h30 تو";
    c_mixed4_025: "مرحبا שלום Firebase 2ème اليوم";
    c_mixed4_026: "السلام עולם Conception SI +42.5 غدوة";
    c_mixed4_027: "أهلا תודה FST Sidi Bouzid 4K تو";
    c_mixed4_028: "صباح الخير שלום Java 12.500 اليوم";
}

// ---- fr_num_ar ----
corpus_case! {
    c_fr_num_ar_001: "Le prix est 85% pour محمد أمين.";
    c_fr_num_ar_002: "Bonjour سمر, le cours commence à 9:05.";
    c_fr_num_ar_003: "Le prix est 1/2 pour ياسين.";
    c_fr_num_ar_004: "Bonjour نورهان, le cours commence à 8h00.";
    c_fr_num_ar_005: "Le prix est 12.500 pour فارس.";
    c_fr_num_ar_006: "Bonjour خالد, le cours commence à 9:05.";
    c_fr_num_ar_007: "Le prix est 0.5 pour ريم.";
    c_fr_num_ar_008: "Bonjour أمين الغرسلي, le cours commence à 8h00.";
    c_fr_num_ar_009: "Le prix est $75 pour محمد أمين.";
    c_fr_num_ar_010: "Le prix est 2026-12-25 pour ياسين.";
    c_fr_num_ar_011: "Le prix est 9:05 pour فارس.";
    c_fr_num_ar_012: "Le prix est 100 USD pour ريم.";
    c_fr_num_ar_013: "Le prix est 10-20 pour محمد أمين.";
    c_fr_num_ar_014: "Le prix est 1:2 pour ياسين.";
    c_fr_num_ar_015: "Le prix est 37°C pour فارس.";
    c_fr_num_ar_016: "Le prix est 4K pour ريم.";
}

// ---- en_num_ar ----
corpus_case! {
    c_en_num_ar_001: "The score is 85% for محمد أمين today.";
    c_en_num_ar_002: "The score is 1 000 000 for أمين الغرسلي today.";
    c_en_num_ar_003: "The score is 90° for ياسين today.";
    c_en_num_ar_004: "The score is 14,75 for خالد today.";
    c_en_num_ar_005: "The score is 2ème for فارس today.";
    c_en_num_ar_006: "The score is €50 for نورهان today.";
    c_en_num_ar_007: "The score is 50 € for ريم today.";
    c_en_num_ar_008: "The score is 3rd for سمر today.";
    c_en_num_ar_009: "The score is 1:2 for محمد أمين today.";
    c_en_num_ar_010: "The score is $75 for أمين الغرسلي today.";
    c_en_num_ar_011: "The score is 1e5 for ياسين today.";
    c_en_num_ar_012: "The score is 9h05 for خالد today.";
    c_en_num_ar_013: "The score is 14h30 for فارس today.";
    c_en_num_ar_014: "The score is 3D for نورهان today.";
    c_en_num_ar_015: "The score is 5G for ريم today.";
    c_en_num_ar_016: "The score is 16:30 for سمر today.";
}

// ---- wrap_term ----
corpus_case! {
    c_wrap_term_001: "قال «Python» اليوم غدوة";
    c_wrap_term_002: "قال \"Conception SI\" اليوم غدوة";
    c_wrap_term_003: "قال 'C++' اليوم غدوة";
    c_wrap_term_004: "قال (American Corner Tunis) اليوم غدوة";
    c_wrap_term_005: "قال [GitHub] اليوم غدوة";
    c_wrap_term_006: "قال {Probabilité} اليوم غدوة";
    c_wrap_term_007: "قال **déjà-vu** اليوم غدوة";
    c_wrap_term_008: "قال *React/JSX* اليوم غدوة";
    c_wrap_term_009: "قال _Firebase_ اليوم غدوة";
    c_wrap_term_010: "قال ~~Java~~ اليوم غدوة";
    c_wrap_term_011: "قال “Visual Studio Code” اليوم غدوة";
    c_wrap_term_012: "قال ‘C#’ اليوم غدوة";
    c_wrap_term_013: "قال ***TypeScript*** اليوم غدوة";
    c_wrap_term_014: "قال __Docker__ اليوم غدوة";
    c_wrap_term_015: "قال «Géométrie» اليوم غدوة";
    c_wrap_term_016: "قال \"Node.js\" اليوم غدوة";
    c_wrap_term_017: "قال 'FST Sidi Bouzid' اليوم غدوة";
    c_wrap_term_018: "قال (Linux) اليوم غدوة";
    c_wrap_term_019: "قال [Rust] اليوم غدوة";
    c_wrap_term_020: "قال {l'examen} اليوم غدوة";
    c_wrap_term_021: "قال **HTML/CSS** اليوم غدوة";
    c_wrap_term_022: "قال *Flutter* اليوم غدوة";
    c_wrap_term_023: "قال _Python_ اليوم غدوة";
    c_wrap_term_024: "قال ~~Conception SI~~ اليوم غدوة";
    c_wrap_term_025: "قال “C++” اليوم غدوة";
    c_wrap_term_026: "قال ‘American Corner Tunis’ اليوم غدوة";
    c_wrap_term_027: "قال ***GitHub*** اليوم غدوة";
    c_wrap_term_028: "قال __Probabilité__ اليوم غدوة";
    c_wrap_term_029: "قال «déjà-vu» اليوم غدوة";
    c_wrap_term_030: "قال \"React/JSX\" اليوم غدوة";
    c_wrap_term_031: "قال 'Firebase' اليوم غدوة";
    c_wrap_term_032: "قال (Java) اليوم غدوة";
    c_wrap_term_033: "قال [Visual Studio Code] اليوم غدوة";
    c_wrap_term_034: "قال {C#} اليوم غدوة";
    c_wrap_term_035: "قال **TypeScript** اليوم غدوة";
    c_wrap_term_036: "قال *Docker* اليوم غدوة";
    c_wrap_term_037: "قال _Géométrie_ اليوم غدوة";
    c_wrap_term_038: "قال ~~Node.js~~ اليوم غدوة";
    c_wrap_term_039: "قال “FST Sidi Bouzid” اليوم غدوة";
    c_wrap_term_040: "قال ‘Linux’ اليوم غدوة";
    c_wrap_term_041: "قال ***Rust*** اليوم غدوة";
    c_wrap_term_042: "قال __l'examen__ اليوم غدوة";
}

// ---- wrap_ar_in_fr ----
corpus_case! {
    c_wrap_ar_in_fr_001: "Il a dit «محمد أمين» hier matin.";
    c_wrap_ar_in_fr_002: "Il a dit (سمر) hier matin.";
    c_wrap_ar_in_fr_003: "Il a dit **ريم** hier matin.";
    c_wrap_ar_in_fr_004: "Il a dit ~~نورهان~~ hier matin.";
    c_wrap_ar_in_fr_005: "Il a dit ***فارس*** hier matin.";
    c_wrap_ar_in_fr_006: "Il a dit \"خالد\" hier matin.";
    c_wrap_ar_in_fr_007: "Il a dit [ياسين] hier matin.";
    c_wrap_ar_in_fr_008: "Il a dit *أمين الغرسلي* hier matin.";
    c_wrap_ar_in_fr_009: "Il a dit “محمد أمين” hier matin.";
    c_wrap_ar_in_fr_010: "Il a dit __سمر__ hier matin.";
    c_wrap_ar_in_fr_011: "Il a dit 'ريم' hier matin.";
    c_wrap_ar_in_fr_012: "Il a dit {نورهان} hier matin.";
    c_wrap_ar_in_fr_013: "Il a dit _فارس_ hier matin.";
    c_wrap_ar_in_fr_014: "Il a dit ‘خالد’ hier matin.";
    c_wrap_ar_in_fr_015: "Il a dit «ياسين» hier matin.";
    c_wrap_ar_in_fr_016: "Il a dit (أمين الغرسلي) hier matin.";
    c_wrap_ar_in_fr_017: "Il a dit **محمد أمين** hier matin.";
    c_wrap_ar_in_fr_018: "Il a dit ~~سمر~~ hier matin.";
    c_wrap_ar_in_fr_019: "Il a dit ***ريم*** hier matin.";
    c_wrap_ar_in_fr_020: "Il a dit \"نورهان\" hier matin.";
}

// ---- wrap_num ----
corpus_case! {
    c_wrap_num_001: "النتيجة «85%» اليوم";
    c_wrap_num_002: "النتيجة {25/12/2026} اليوم";
    c_wrap_num_003: "النتيجة “-5°C” اليوم";
    c_wrap_num_004: "النتيجة \"3rd\" اليوم";
    c_wrap_num_005: "النتيجة **3.14** اليوم";
    c_wrap_num_006: "النتيجة ‘100 USD’ اليوم";
    c_wrap_num_007: "النتيجة '5G' اليوم";
    c_wrap_num_008: "النتيجة *85%* اليوم";
    c_wrap_num_009: "النتيجة ***25/12/2026*** اليوم";
    c_wrap_num_010: "النتيجة (-5°C) اليوم";
    c_wrap_num_011: "النتيجة _3rd_ اليوم";
    c_wrap_num_012: "النتيجة __3.14__ اليوم";
    c_wrap_num_013: "النتيجة [100 USD] اليوم";
    c_wrap_num_014: "النتيجة ~~5G~~ اليوم";
}

// ---- markdown ----
corpus_case! {
    c_markdown_001: "## l'examen غدوة";
    c_markdown_002: "- راجع FST Sidi Bouzid";
    c_markdown_003: "* راجع Docker";
    c_markdown_004: "+ راجع Visual Studio Code";
    c_markdown_005: "1. أولا React/JSX";
    c_markdown_006: "2) ثانيا GitHub";
    c_markdown_007: "> قال Conception SI اليوم";
    c_markdown_008: "- [x] درس HTML/CSS";
    c_markdown_009: "- [ ] درس Linux";
    c_markdown_010: "| الاسم | Géométrie |";
    c_markdown_011: "### C# في القسم";
    c_markdown_012: "- درس Firebase بنسبة 90°";
    c_markdown_013: "# Probabilité 0b1010";
    c_markdown_014: "> النتيجة 25/12/2026 في C++";
    c_markdown_015: "# درس Flutter اليوم";
    c_markdown_016: "## Rust غدوة";
    c_markdown_017: "- راجع Node.js";
    c_markdown_018: "* راجع TypeScript";
    c_markdown_019: "+ راجع Java";
    c_markdown_020: "1. أولا déjà-vu";
    c_markdown_021: "2) ثانيا American Corner Tunis";
    c_markdown_022: "- [x] درس l'examen";
    c_markdown_023: "- [ ] درس FST Sidi Bouzid";
    c_markdown_024: "| الاسم | Docker |";
    c_markdown_025: "### Visual Studio Code في القسم";
    c_markdown_026: "- درس React/JSX بنسبة 12.500";
    c_markdown_027: "# GitHub -5°C";
    c_markdown_028: "> النتيجة 3D في Conception SI";
    c_markdown_029: "# درس HTML/CSS اليوم";
    c_markdown_030: "## Linux غدوة";
    c_markdown_031: "- راجع Géométrie";
    c_markdown_032: "* راجع C#";
    c_markdown_033: "+ راجع Firebase";
    c_markdown_034: "1. أولا Probabilité";
    c_markdown_035: "2) ثانيا C++";
    c_markdown_036: "> قال Flutter اليوم";
    c_markdown_037: "- [x] درس Rust";
    c_markdown_038: "- [ ] درس Node.js";
    c_markdown_039: "| الاسم | TypeScript |";
    c_markdown_040: "### Java في القسم";
    c_markdown_041: "- درس déjà-vu بنسبة 3rd";
    c_markdown_042: "# American Corner Tunis 2026-12-25";
    c_markdown_043: "> النتيجة 2nd في Python";
    c_markdown_044: "# درس l'examen اليوم";
    c_markdown_045: "## FST Sidi Bouzid غدوة";
    c_markdown_046: "- راجع Docker";
}

// ---- construct_ar ----
corpus_case! {
    c_construct_ar_001: "راجع `cargo test` تو";
    c_construct_ar_002: "افتح <https://example.com/x> غدوة";
    c_construct_ar_003: "شغل ![diagram](img/b.png) اليوم";
    c_construct_ar_004: "ابعت إلى #تونس تو";
    c_construct_ar_005: "المسار هو report.pdf غدوة";
    c_construct_ar_006: "راجع https://example.com/page?a=1&b=2 اليوم";
    c_construct_ar_007: "افتح [الدرس](https://example.com/x) تو";
    c_construct_ar_008: "شغل ../file.txt غدوة";
    c_construct_ar_009: "ابعت إلى $$y=2x$$ اليوم";
    c_construct_ar_010: "المسار هو `git status` تو";
    c_construct_ar_011: "راجع <a@b.com> غدوة";
    c_construct_ar_012: "افتح /home/user/file.txt اليوم";
    c_construct_ar_013: "شغل @gharsalli تو";
    c_construct_ar_014: "ابعت إلى main.rs غدوة";
    c_construct_ar_015: "المسار هو https://python.org/docs اليوم";
    c_construct_ar_016: "افتح /etc/hosts غدوة";
    c_construct_ar_017: "شغل $E=mc^2$ اليوم";
    c_construct_ar_018: "ابعت إلى `python3 main.py` تو";
    c_construct_ar_019: "المسار هو mohamed@example.com غدوة";
    c_construct_ar_020: "راجع ~/workspace/main.rs اليوم";
    c_construct_ar_021: "افتح @mohamed.amine تو";
    c_construct_ar_022: "شغل file.tar.gz غدوة";
    c_construct_ar_023: "ابعت إلى www.example.com/path اليوم";
    c_construct_ar_024: "المسار هو ![صورة](https://example.com/a.png) تو";
    c_construct_ar_025: "راجع #Tunisie غدوة";
    c_construct_ar_026: "افتح example.com/search اليوم";
    c_construct_ar_027: "شغل ``ls `x` `` تو";
    c_construct_ar_028: "ابعت إلى first.last+tag@sub.example.co.uk غدوة";
    c_construct_ar_029: "المسار هو ./src/main.rs اليوم";
    c_construct_ar_030: "راجع $x^2+1$ تو";
    c_construct_ar_031: "افتح `cargo test` غدوة";
    c_construct_ar_032: "شغل <https://example.com/x> اليوم";
    c_construct_ar_033: "ابعت إلى ![diagram](img/b.png) تو";
    c_construct_ar_034: "المسار هو #تونس غدوة";
    c_construct_ar_035: "راجع report.pdf اليوم";
    c_construct_ar_036: "افتح https://example.com/page?a=1&b=2 تو";
    c_construct_ar_037: "شغل [الدرس](https://example.com/x) غدوة";
    c_construct_ar_038: "ابعت إلى ../file.txt اليوم";
    c_construct_ar_039: "المسار هو $$y=2x$$ تو";
    c_construct_ar_040: "راجع `git status` غدوة";
    c_construct_ar_041: "افتح <a@b.com> اليوم";
    c_construct_ar_042: "شغل /home/user/file.txt تو";
    c_construct_ar_043: "ابعت إلى @gharsalli غدوة";
    c_construct_ar_044: "المسار هو main.rs اليوم";
    c_construct_ar_045: "راجع https://python.org/docs تو";
    c_construct_ar_046: "افتح [Python](https://python.org) غدوة";
    c_construct_ar_047: "شغل /etc/hosts اليوم";
}

// ---- construct_fr ----
corpus_case! {
    c_construct_fr_001: "Regarde `cargo test` avec محمد أمين demain.";
    c_construct_fr_002: "Regarde [الدرس](https://example.com/x) avec نورهان demain.";
    c_construct_fr_003: "Regarde @gharsalli avec ياسين demain.";
    c_construct_fr_004: "Regarde `python3 main.py` avec سمر demain.";
    c_construct_fr_005: "Regarde ![صورة](https://example.com/a.png) avec فارس demain.";
    c_construct_fr_006: "Regarde $x^2+1$ avec أمين الغرسلي demain.";
    c_construct_fr_007: "Regarde https://example.com/page?a=1&b=2 avec ريم demain.";
    c_construct_fr_008: "Regarde /home/user/file.txt avec خالد demain.";
    c_construct_fr_009: "Regarde $E=mc^2$ avec محمد أمين demain.";
    c_construct_fr_010: "Regarde www.example.com/path avec نورهان demain.";
    c_construct_fr_011: "Regarde ./src/main.rs avec ياسين demain.";
    c_construct_fr_012: "Regarde report.pdf avec سمر demain.";
    c_construct_fr_013: "Regarde <a@b.com> avec فارس demain.";
    c_construct_fr_014: "Regarde /etc/hosts avec أمين الغرسلي demain.";
    c_construct_fr_015: "Regarde file.tar.gz avec ريم demain.";
    c_construct_fr_016: "Regarde first.last+tag@sub.example.co.uk avec خالد demain.";
}

// ---- emoji ----
corpus_case! {
    c_emoji_001: "🎉 درس Python اليوم";
    c_emoji_002: "أحسنت في l'examen 🚀 غدوة";
    c_emoji_003: "النتيجة 📚 0xFF اليوم";
    c_emoji_004: "Bonjour 📝 سمر merci";
    c_emoji_005: "💻 درس GitHub اليوم";
    c_emoji_006: "أحسنت في React/JSX ⭐ غدوة";
    c_emoji_007: "النتيجة 🔥 1 000 000 اليوم";
    c_emoji_008: "Bonjour ✅ خالد merci";
    c_emoji_009: "🎉 درس Firebase اليوم";
    c_emoji_010: "أحسنت في Linux 🚀 غدوة";
    c_emoji_011: "النتيجة 📚 10-20 اليوم";
    c_emoji_012: "💻 درس TypeScript اليوم";
    c_emoji_013: "أحسنت في Probabilité ⭐ غدوة";
    c_emoji_014: "النتيجة 🔥 25/12/2026 اليوم";
    c_emoji_015: "🎉 درس FST Sidi Bouzid اليوم";
    c_emoji_016: "أحسنت في Node.js 🚀 غدوة";
    c_emoji_017: "النتيجة 📚 14,75 اليوم";
    c_emoji_018: "💻 درس HTML/CSS اليوم";
    c_emoji_019: "أحسنت في American Corner Tunis ⭐ غدوة";
    c_emoji_020: "النتيجة 🔥 86°F اليوم";
    c_emoji_021: "🎉 درس C++ اليوم";
    c_emoji_022: "أحسنت في Docker 🚀 غدوة";
    c_emoji_023: "النتيجة 📚 4K اليوم";
    c_emoji_024: "💻 درس déjà-vu اليوم";
    c_emoji_025: "أحسنت في Conception SI ⭐ غدوة";
    c_emoji_026: "النتيجة 🔥 €50 اليوم";
    c_emoji_027: "🎉 درس Visual Studio Code اليوم";
    c_emoji_028: "أحسنت في C# 🚀 غدوة";
    c_emoji_029: "النتيجة 📚 12 500,50 اليوم";
}

// ---- multiline ----
corpus_case! {
    c_multiline_001: "درس Python اليوم\nنكمل Java غدوة";
    c_multiline_002: "مرحبا Probabilité\n\nBonjour نورهان";
    c_multiline_003: "# عنوان Python\n\nدرس اليوم بنسبة 1/2";
    c_multiline_004: "- راجع Docker\n- راجع React/JSX\n- النتيجة 37°C";
    c_multiline_005: "```python\nprint('مرحبا 4')\n```\nبعدها درس déjà-vu";
    c_multiline_006: "Bonjour le monde\n> مرحبا خالد\nMerci beaucoup";
    c_multiline_007: "مرحبا بالعالم\n> Bonjour déjà-vu\nنكمل غدوة";
    c_multiline_008: "| الاسم | النتيجة |\n| Conception SI | 3.14 |";
    c_multiline_009: "درس Firebase اليوم\nنكمل React/JSX غدوة";
    c_multiline_010: "مرحبا Conception SI\n\nBonjour نورهان";
    c_multiline_011: "# عنوان Python\n\nدرس اليوم بنسبة 2026-12-25";
    c_multiline_012: "- راجع C#\n- راجع React/JSX\n- النتيجة $75";
    c_multiline_013: "```python\nprint('مرحبا 12')\n```\nبعدها درس Rust";
    c_multiline_014: "مرحبا بالعالم\n> Bonjour Géométrie\nنكمل غدوة";
    c_multiline_015: "| الاسم | النتيجة |\n| Flutter | 1er |";
    c_multiline_016: "درس FST Sidi Bouzid اليوم\nنكمل Probabilité غدوة";
    c_multiline_017: "مرحبا l'examen\n\nBonjour نورهان";
    c_multiline_018: "# عنوان Python\n\nدرس اليوم بنسبة 1:2";
    c_multiline_019: "- راجع Java\n- راجع React/JSX\n- النتيجة 86°F";
    c_multiline_020: "```python\nprint('مرحبا 20')\n```\nبعدها درس Firebase";
    c_multiline_021: "مرحبا بالعالم\n> Bonjour Python\nنكمل غدوة";
    c_multiline_022: "| الاسم | النتيجة |\n| l'examen | 14h30 |";
    c_multiline_023: "درس C++ اليوم\nنكمل American Corner Tunis غدوة";
    c_multiline_024: "مرحبا Node.js\n\nBonjour نورهان";
    c_multiline_025: "# عنوان Python\n\nدرس اليوم بنسبة 1ère";
    c_multiline_026: "- راجع React/JSX\n- راجع React/JSX\n- النتيجة -42";
    c_multiline_027: "```python\nprint('مرحبا 28')\n```\nبعدها درس HTML/CSS";
    c_multiline_028: "مرحبا بالعالم\n> Bonjour Firebase\nنكمل غدوة";
    c_multiline_029: "| الاسم | النتيجة |\n| Linux | 20 $ |";
    c_multiline_030: "درس Visual Studio Code اليوم\nنكمل Conception SI غدوة";
    c_multiline_031: "مرحبا C#\n\nBonjour نورهان";
    c_multiline_032: "# عنوان Python\n\nدرس اليوم بنسبة 92.5%";
    c_multiline_033: "- راجع Probabilité\n- راجع React/JSX\n- النتيجة 3.14";
}

// ---- quotes_long ----
corpus_case! {
    c_quotes_long_001: "Le professeur a cité : « العلم نور والجهل ظلام ومن جد وجد » puis il a continué 0 fois.";
    c_quotes_long_002: "قال الأستاذ: «Conception SI is a programming language for everyone» اليوم.";
    c_quotes_long_003: "Il a dit «ياسين» puis «أمين الغرسلي» hier.";
    c_quotes_long_004: "قال «Docker» و «HTML/CSS» اليوم غدوة.";
    c_quotes_long_005: "Le professeur a cité : « العلم نور والجهل ظلام ومن جد وجد » puis il a continué 4 fois.";
    c_quotes_long_006: "قال الأستاذ: «Probabilité is a programming language for everyone» اليوم.";
    c_quotes_long_007: "Il a dit «ريم» puis «نورهان» hier.";
    c_quotes_long_008: "قال «Conception SI» و «HTML/CSS» اليوم غدوة.";
    c_quotes_long_009: "Le professeur a cité : « العلم نور والجهل ظلام ومن جد وجد » puis il a continué 8 fois.";
    c_quotes_long_010: "قال الأستاذ: «Java is a programming language for everyone» اليوم.";
    c_quotes_long_011: "قال «C#» و «HTML/CSS» اليوم غدوة.";
    c_quotes_long_012: "Le professeur a cité : « العلم نور والجهل ظلام ومن جد وجد » puis il a continué 12 fois.";
    c_quotes_long_013: "قال الأستاذ: «Docker is a programming language for everyone» اليوم.";
    c_quotes_long_014: "قال «Flutter» و «HTML/CSS» اليوم غدوة.";
    c_quotes_long_015: "Le professeur a cité : « العلم نور والجهل ظلام ومن جد وجد » puis il a continué 16 fois.";
    c_quotes_long_016: "قال الأستاذ: «Linux is a programming language for everyone» اليوم.";
    c_quotes_long_017: "قال «Java» و «HTML/CSS» اليوم غدوة.";
    c_quotes_long_018: "Le professeur a cité : « العلم نور والجهل ظلام ومن جد وجد » puis il a continué 20 fois.";
    c_quotes_long_019: "قال الأستاذ: «Flutter is a programming language for everyone» اليوم.";
    c_quotes_long_020: "قال «l'examen» و «HTML/CSS» اليوم غدوة.";
}

// ---- punct_boundary ----
corpus_case! {
    c_punct_boundary_001: "قال Python. ثم كمل الدرس";
    c_punct_boundary_002: "النتيجة 25/12/2026، أحسنت اليوم";
    c_punct_boundary_003: "Bonjour ياسين ? merci beaucoup";
    c_punct_boundary_004: "درس C#, Firebase, و Node.js لغات";
    c_punct_boundary_005: "قال GitHub! ثم كمل الدرس";
    c_punct_boundary_006: "النتيجة 100 USD، أحسنت اليوم";
    c_punct_boundary_007: "Bonjour ريم ? merci beaucoup";
    c_punct_boundary_008: "درس C#, Géométrie, و C# لغات";
    c_punct_boundary_009: "قال Firebase، ثم كمل الدرس";
    c_punct_boundary_010: "النتيجة -5°C، أحسنت اليوم";
    c_punct_boundary_011: "درس C#, HTML/CSS, و React/JSX لغات";
    c_punct_boundary_012: "قال TypeScript: ثم كمل الدرس";
    c_punct_boundary_013: "النتيجة 5G، أحسنت اليوم";
    c_punct_boundary_014: "درس C#, GitHub, و American Corner Tunis لغات";
    c_punct_boundary_015: "قال FST Sidi Bouzid؛ ثم كمل الدرس";
    c_punct_boundary_016: "النتيجة 3rd، أحسنت اليوم";
    c_punct_boundary_017: "درس C#, Visual Studio Code, و Flutter لغات";
    c_punct_boundary_018: "قال HTML/CSS... ثم كمل الدرس";
    c_punct_boundary_019: "النتيجة 85%، أحسنت اليوم";
    c_punct_boundary_020: "درس C#, FST Sidi Bouzid, و Linux لغات";
    c_punct_boundary_021: "قال C++؟ ثم كمل الدرس";
    c_punct_boundary_022: "النتيجة 3.14، أحسنت اليوم";
    c_punct_boundary_023: "درس C#, Python, و Docker لغات";
    c_punct_boundary_024: "قال déjà-vu. ثم كمل الدرس";
    c_punct_boundary_025: "درس C#, déjà-vu, و Java لغات";
    c_punct_boundary_026: "قال Visual Studio Code! ثم كمل الدرس";
    c_punct_boundary_027: "درس C#, TypeScript, و Probabilité لغات";
}

// ---- glued ----
corpus_case! {
    c_glued_001: "استعمل 50kg اليوم غدوة";
    c_glued_002: "استعمل C++17 اليوم غدوة";
    c_glued_003: "استعمل file.tar.gz اليوم غدوة";
    c_glued_004: "استعمل 10km اليوم غدوة";
    c_glued_005: "استعمل HTML5 اليوم غدوة";
    c_glued_006: "استعمل hello-world اليوم غدوة";
    c_glued_007: "استعمل 5GB اليوم غدوة";
    c_glued_008: "استعمل iPhone15 اليوم غدوة";
    c_glued_009: "استعمل hello_world اليوم غدوة";
    c_glued_010: "استعمل 3D اليوم غدوة";
    c_glued_011: "استعمل GPT-4 اليوم غدوة";
    c_glued_012: "استعمل don't اليوم غدوة";
    c_glued_013: "استعمل 4K اليوم غدوة";
    c_glued_014: "استعمل COVID-19 اليوم غدوة";
    c_glued_015: "استعمل l'examen اليوم غدوة";
    c_glued_016: "استعمل 5G اليوم غدوة";
    c_glued_017: "استعمل Node.js اليوم غدوة";
    c_glued_018: "استعمل 85%Python اليوم غدوة";
    c_glued_019: "استعمل Python3.11 اليوم غدوة";
    c_glued_020: "استعمل v2.0.1 اليوم غدوة";
}

// ---- hostile_controls ----
corpus_case! {
    c_hostile_controls_001: "درس \u{202E}Python\u{202E} اليوم";
    c_hostile_controls_002: "درس \u{202A}Conception SI\u{200E} اليوم";
    c_hostile_controls_003: "درس \u{202B}C++\u{2068} اليوم";
    c_hostile_controls_004: "درس \u{202C}American Corner Tunis\u{202C} اليوم";
    c_hostile_controls_005: "درس \u{202D}GitHub\u{2066} اليوم";
    c_hostile_controls_006: "درس \u{200E}Probabilité\u{202A} اليوم";
    c_hostile_controls_007: "درس \u{200F}déjà-vu\u{200F} اليوم";
    c_hostile_controls_008: "درس \u{061C}React/JSX\u{2069} اليوم";
    c_hostile_controls_009: "درس \u{2066}Firebase\u{202D} اليوم";
    c_hostile_controls_010: "درس \u{2067}Java\u{2067} اليوم";
    c_hostile_controls_011: "درس \u{2068}Visual Studio Code\u{202B} اليوم";
    c_hostile_controls_012: "درس \u{2069}C#\u{061C} اليوم";
    c_hostile_controls_013: "درس \u{202E}TypeScript\u{202E} اليوم";
    c_hostile_controls_014: "درس \u{202A}Docker\u{200E} اليوم";
    c_hostile_controls_015: "درس \u{202B}Géométrie\u{2068} اليوم";
    c_hostile_controls_016: "درس \u{202C}Node.js\u{202C} اليوم";
    c_hostile_controls_017: "درس \u{202D}FST Sidi Bouzid\u{2066} اليوم";
    c_hostile_controls_018: "درس \u{200E}Linux\u{202A} اليوم";
    c_hostile_controls_019: "درس \u{200F}Rust\u{200F} اليوم";
    c_hostile_controls_020: "درس \u{061C}l'examen\u{2069} اليوم";
    c_hostile_controls_021: "درس \u{2066}HTML/CSS\u{202D} اليوم";
    c_hostile_controls_022: "درس \u{2067}Flutter\u{2067} اليوم";
    c_hostile_controls_023: "درس \u{2068}Python\u{202B} اليوم";
    c_hostile_controls_024: "درس \u{2069}Conception SI\u{061C} اليوم";
}

// ---- whitespace ----
corpus_case! {
    c_whitespace_001: "درس\u{00A0}Python\u{00A0}اليوم";
    c_whitespace_002: "النتيجة 25/12/2026 اليوم";
    c_whitespace_003: "درس Python\r\nنكمل غدوة";
    c_whitespace_004: "\tدرس Flutter اليوم\t";
    c_whitespace_005: "  مرحبا   Rust   بالعالم  ";
    c_whitespace_006: "Bonjour\u{00A0}أمين الغرسلي\u{00A0}!";
    c_whitespace_007: "درس\u{00A0}déjà-vu\u{00A0}اليوم";
    c_whitespace_008: "\tدرس l'examen اليوم\t";
    c_whitespace_009: "  مرحبا   TypeScript   بالعالم  ";
    c_whitespace_010: "Bonjour\u{00A0}سمر\u{00A0}!";
    c_whitespace_011: "درس\u{00A0}TypeScript\u{00A0}اليوم";
    c_whitespace_012: "النتيجة 5G اليوم";
    c_whitespace_013: "\tدرس Linux اليوم\t";
    c_whitespace_014: "  مرحبا   déjà-vu   بالعالم  ";
    c_whitespace_015: "Bonjour\u{00A0}نورهان\u{00A0}!";
    c_whitespace_016: "درس\u{00A0}Rust\u{00A0}اليوم";
    c_whitespace_017: "النتيجة 100\u{202F}USD اليوم";
    c_whitespace_018: "\tدرس Node.js اليوم\t";
    c_whitespace_019: "  مرحبا   Python   بالعالم  ";
    c_whitespace_020: "Bonjour\u{00A0}خالد\u{00A0}!";
}

// ---- fence_variants ----
corpus_case! {
    c_fence_variants_001: "~~~\ncode Python مرحبا\n~~~\nدرس Python";
    c_fence_variants_002: "درس C#\n```rust\nfn main() {} // مرحبا\n```";
    c_fence_variants_003: "```\n2 مرحبا Python\n```\n\nBonjour ياسين";
    c_fence_variants_004: "قبل الكود 14:30:45\n~~~\nx = 3\n~~~";
    c_fence_variants_005: "~~~\ncode GitHub مرحبا\n~~~\nدرس Visual Studio Code";
    c_fence_variants_006: "```\n6 مرحبا Python\n```\n\nBonjour ريم";
    c_fence_variants_007: "قبل الكود 5G\n~~~\nx = 7\n~~~";
    c_fence_variants_008: "~~~\ncode Firebase مرحبا\n~~~\nدرس HTML/CSS";
    c_fence_variants_009: "```\n10 مرحبا Python\n```\n\nBonjour ياسين";
    c_fence_variants_010: "قبل الكود 0b1010\n~~~\nx = 11\n~~~";
    c_fence_variants_011: "~~~\ncode TypeScript مرحبا\n~~~\nدرس Firebase";
    c_fence_variants_012: "```\n14 مرحبا Python\n```\n\nBonjour ريم";
    c_fence_variants_013: "قبل الكود 500¥\n~~~\nx = 15\n~~~";
}
