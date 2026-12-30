use f2p::Engine;

fn engine() -> Engine {
    Engine::new()
}

#[test]
fn common_phrase() {
    assert_eq!(engine().convert("salam khoobi"), "سلام خوبی");
}

#[test]
fn punctuation_is_kept_and_localised() {
    assert_eq!(engine().convert("shoma, khoobi?"), "شما، خوبی؟");
}

#[test]
fn digits_and_unknown_symbols_pass_through() {
    assert_eq!(engine().convert("123 ??"), "123 ؟؟");
}

#[test]
fn tokens_with_digits_are_untouched() {
    assert_eq!(engine().convert("mp3 html5 v2"), "mp3 html5 v2");
    assert_eq!(engine().convert("salam mp3"), "سلام mp3");
}

#[test]
fn unknown_candidates_dropped_when_known_exist() {
    let segs = engine().phrase("chetori", 10);
    if let f2p::Segment::Word { candidates, .. } = &segs[0] {
        assert!(candidates.iter().all(|c| c.freq > 0));
    }
}

#[test]
fn candidates_are_ranked_and_nonempty() {
    let segs = engine().phrase("chetori", 5);
    match &segs[0] {
        f2p::Segment::Word { candidates, .. } => {
            assert!(!candidates.is_empty());
            assert!(candidates.windows(2).all(|w| w[0].freq >= w[1].freq));
        }
        _ => panic!("expected a word"),
    }
}

#[test]
fn very_long_word_is_unchanged() {
    let w = "a".repeat(40);
    assert_eq!(engine().convert(&w), w);
}

#[test]
fn glide_y_between_i_and_vowel() {
    assert_eq!(engine().convert("biyam"), "بیام");
}

#[test]
fn c_and_ph_letters() {
    assert_eq!(engine().convert("cafe"), "کافه");
    assert!(engine().word("phone", 5).iter().any(|c| c.text == "فون"));
}

#[test]
fn braces_keep_english() {
    let e = engine();
    assert_eq!(e.convert("salam {meeting} khoobi"), "سلام meeting خوبی");
    assert_eq!(e.convert("{Pull request, ok?}"), "Pull request, ok?");
    // Endings glued to the closing brace are still converted.
    assert_eq!(
        e.convert("{commit}ha"),
        format!("commit{}", e.convert("ha"))
    );
}

#[test]
fn unpaired_or_empty_braces_are_plain_text() {
    let e = engine();
    assert_eq!(e.convert("{salam"), "{سلام");
    assert_eq!(e.convert("salam}"), "سلام}");
    assert_eq!(e.convert("salam {}"), "سلام {}");
    assert_eq!(e.convert("{salam\nsalam}"), "{سلام\nسلام}");
}

#[test]
fn code_spans_are_untouched() {
    let e = engine();
    assert_eq!(
        e.convert("salam `git commit` khoobi"),
        "سلام `git commit` خوبی"
    );
    assert_eq!(e.convert("`fn main() {}`"), "`fn main() {}`");
    assert_eq!(e.convert("`` a ` {b} ``"), "`` a ` {b} ``");
    assert_eq!(
        e.convert("```\nls, {a}\n```\nsalam"),
        "```\nls, {a}\n```\nسلام"
    );
}

#[test]
fn unclosed_backticks_are_plain_text() {
    let e = engine();
    assert_eq!(e.convert("`salam"), "`سلام");
    assert_eq!(e.convert("``salam`"), "``سلام`");
    assert_eq!(e.convert("`salam\nsalam`"), "`سلام\nسلام`");
}
