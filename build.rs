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
    // key -> (total score, best surface, best surface score)
    let mut groups: HashMap<String, (u64, String, u64)> = HashMap::new();
    for l in src.lines().filter(|l| !l.starts_with('#')) {
        let mut it = l.split_whitespace();
        let (Some(w), Some(n)) = (it.next(), it.next()) else {
            continue;
        };
        let Ok(n) = n.parse::<u64>() else { continue };
        let key: String = w.chars().filter(|&c| c != ZWNJ).collect();
        let e = groups.entry(key).or_insert((0, String::new(), 0));
        e.0 += n;
        if n > e.2 {
            e.1 = w.to_string();
            e.2 = n;
        }
    }
    let mut entries: Vec<(String, (u64, String, u64))> = groups.into_iter().collect();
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
}
