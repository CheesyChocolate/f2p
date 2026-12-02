//! Compile the word-frequency list into an FST so startup needs no parsing.
//!
//! Input rows are `surface<TAB>score`. The engine can only generate spellings
//! without ZWNJ, so scores are grouped by the ZWNJ-stripped key and the most
//! frequent surface form of each key is stored alongside it.
//!
//! Outputs (in OUT_DIR):
//! - `freq.fst`: key -> (score << 24 | surface index)
//! - `surf.bin`: u32 n, (n + 1) u32 offsets, then the surface strings

use std::{collections::HashMap, env, fs, path::PathBuf};

const ZWNJ: char = '\u{200c}';

fn main() {
    println!("cargo:rerun-if-changed=data/persian-word-freq.txt");
    println!("cargo:rerun-if-changed=build.rs");

    let src = fs::read_to_string("data/persian-word-freq.txt").expect("read freq list");
    // key -> every surface spelling with its score
    let mut groups: HashMap<String, Vec<(String, u64)>> = HashMap::new();
    for l in src.lines().filter(|l| !l.starts_with('#')) {
        let mut it = l.split_whitespace();
        let (Some(w), Some(n)) = (it.next(), it.next()) else {
            continue;
        };
        let Ok(n) = n.parse::<u64>() else { continue };
        let key: String = w.chars().filter(|&c| c != ZWNJ).collect();
        groups.entry(key).or_default().push((w.to_string(), n));
    }
    // (key, (total score, chosen surface, _))
    let mut entries: Vec<(String, (u64, String, u64))> = groups
        .into_iter()
        .map(|(key, forms)| {
            let total: u64 = forms.iter().map(|f| f.1).sum();
            // People often type words without the ZWNJ the orthography wants
            // (میخوام), so prefer a ZWNJ spelling once it holds >= 10% of the mass.
            let best_of = |only_zwnj: bool| {
                forms
                    .iter()
                    .filter(|f| !only_zwnj || f.0.contains(ZWNJ))
                    .max_by_key(|f| f.1)
            };
            // Verb prefixes می and نمی always take a ZWNJ (میرم is just a
            // common typo), whatever its share.
            let prefixed = |f: &&(String, u64)| {
                f.0.starts_with("می\u{200c}") || f.0.starts_with("نمی\u{200c}")
            };
            let chosen = match best_of(true) {
                Some(z) if z.1 * 10 >= total || prefixed(&z) => z,
                _ => best_of(false).expect("non-empty group"),
            };
            (key, (total, chosen.0.clone(), chosen.1))
        })
        .collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let mut offsets: Vec<u32> = vec![0];
    let mut text = String::new();
    let mut fst_entries = Vec::with_capacity(entries.len());
    for (i, (key, (score, surface, _))) in entries.iter().enumerate() {
        text.push_str(surface);
        offsets.push(text.len() as u32);
        assert!(*score < (1 << 39), "score too large");
        fst_entries.push((key.clone(), (score << 24) | i as u64));
    }
    assert!(entries.len() < (1 << 24), "too many words");

    let mut surf = Vec::new();
    surf.extend((entries.len() as u32).to_le_bytes());
    for o in &offsets {
        surf.extend(o.to_le_bytes());
    }
    surf.extend(text.as_bytes());

    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let map = fst::Map::from_iter(fst_entries).expect("build fst");
    fs::write(out.join("freq.fst"), map.as_fst().as_bytes()).expect("write fst");
    fs::write(out.join("surf.bin"), surf).expect("write surfaces");

    // Bigrams: rows `w1<TAB>w2<TAB>score`, words already ZWNJ-stripped.
    // The file is optional so the engine still builds without it.
    println!("cargo:rerun-if-changed=data/persian-bigrams.txt");
    let bi_src = fs::read_to_string("data/persian-bigrams.txt").unwrap_or_default();
    let mut pairs: Vec<(String, u64)> = bi_src
        .lines()
        .filter_map(|l| {
            let mut it = l.split('\t');
            let (a, b, n) = (it.next()?, it.next()?, it.next()?);
            Some((format!("{a} {b}"), n.trim().parse().ok()?))
        })
        .collect();
    pairs.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    pairs.dedup_by(|b, a| a.0 == b.0);
    let bi = fst::Map::from_iter(pairs).expect("build bigram fst");
    fs::write(out.join("bigram.fst"), bi.as_fst().as_bytes()).expect("write bigram fst");
}
