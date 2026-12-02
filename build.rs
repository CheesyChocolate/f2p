//! Compile the word-frequency list into an FST so startup needs no parsing.

use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=data/persian-word-freq.txt");
    println!("cargo:rerun-if-changed=build.rs");

    let src = fs::read_to_string("data/persian-word-freq.txt").expect("read freq list");
    let mut entries: Vec<(String, u64)> = src
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            Some((it.next()?.to_string(), it.next()?.parse().ok()?))
        })
        .collect();
    // FST requires sorted, unique keys; keep the highest frequency on dupes.
    entries.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    entries.dedup_by(|b, a| a.0 == b.0);

    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("freq.fst");
    let map = fst::Map::from_iter(entries).expect("build fst");
    fs::write(out, map.as_fst().as_bytes()).expect("write fst");
}
