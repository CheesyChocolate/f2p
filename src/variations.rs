//! Split a finglish word into letter groups ("sh", "kh", "aa", ...).
//!
//! Direct port of the original `variations` function: each returned vector is
//! one possible segmentation of the word into table keys.

const DIGRAPHS: [&str; 7] = ["kh", "gh", "ch", "sh", "zh", "ck", "ph"];
const APOS_AFTER: [&str; 6] = ["a'", "e'", "o'", "i'", "u'", "A'"];
const APOS_BEFORE: [&str; 6] = ["'a", "'e", "'o", "'i", "'u", "'A"];

type Seg = Vec<String>;

fn s(x: &str) -> String {
    x.to_string()
}

fn prepend(head: &[&str], rest: Vec<Seg>) -> Vec<Seg> {
    rest.into_iter()
        .map(|r| head.iter().map(|h| s(h)).chain(r).collect())
        .collect()
}

/// `word` must be ASCII (the tokenizer guarantees this).
pub fn variations(word: &str) -> Vec<Seg> {
    match word {
        "a" | "aa" => return vec![vec![s("A")]],
        "ee" => return vec![vec![s("i")]],
        "ei" => return vec![vec![s("ei")]],
        "oo" | "ou" => return vec![vec![s("u")]],
        "kha" => return vec![vec![s("kha")], vec![s("kh"), s("a")]],
        "'ee" | "'ei" => return vec![vec![s("'i")]],
        "'oo" | "'ou" => return vec![vec![s("'u")]],
        _ => {}
    }
    let b = word.as_bytes();
    if b.is_empty() {
        return Vec::new();
    }
    if b.len() == 1 {
        return vec![vec![s(word)]];
    }
    if DIGRAPHS.contains(&word) || APOS_AFTER.contains(&word) || APOS_BEFORE.contains(&word) {
        return vec![vec![s(word)]];
    }
    if b.len() == 2 && b[0] == b[1] {
        return vec![vec![s(&word[..1])]];
    }

    let h2 = &word[..2.min(word.len())];
    let h3 = &word[..3.min(word.len())];
    let rest = |n: usize| variations(&word[n..]);

    if h2 == "aa" {
        prepend(&["A"], rest(2))
    } else if h2 == "ee" {
        prepend(&["i"], rest(2))
    } else if h2 == "oo" || h2 == "ou" {
        prepend(&["u"], rest(2))
    } else if h3 == "kha" {
        let mut v = prepend(&["kha"], rest(3));
        v.extend(prepend(&["kh", "a"], rest(3)));
        v.extend(prepend(&["k", "h", "a"], rest(3)));
        v
    } else if DIGRAPHS.contains(&h2) {
        let mut v = prepend(&[h2], rest(2));
        v.extend(prepend(&[&word[..1]], rest(1)));
        v
    } else if APOS_AFTER.contains(&h2) {
        prepend(&[h2], rest(2))
    } else if h3 == "'ee" || h3 == "'ei" {
        prepend(&["'i"], rest(3))
    } else if h3 == "'oo" || h3 == "'ou" {
        prepend(&["'u"], rest(3))
    } else if APOS_BEFORE.contains(&h2) {
        prepend(&[h2], rest(2))
    } else if b[0] == b[1] {
        prepend(&[&word[..1]], rest(2))
    } else {
        prepend(&[&word[..1]], rest(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(w: &str) -> Vec<String> {
        variations(w).into_iter().map(|v| v.join("|")).collect()
    }

    #[test]
    fn digraph_and_long_vowel() {
        assert_eq!(flat("khaab"), vec!["kha|a|b", "kh|a|a|b", "k|h|a|a|b"]);
        assert_eq!(flat("shoo"), vec!["sh|u", "s|h|u"]);
    }

    #[test]
    fn empty_input_has_no_variations() {
        assert!(variations("").is_empty());
    }

    #[test]
    fn doubled_letters_collapse() {
        assert_eq!(flat("mm"), vec!["m"]);
        assert_eq!(flat("mmo"), vec!["m|o"]);
    }
}
