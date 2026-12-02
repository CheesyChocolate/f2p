//! Embedded conversion tables, dictionary and word-frequency list.

use std::collections::HashMap;

const BEGINNING: &str = include_str!("../data/f2p-beginning.txt");
const MIDDLE: &str = include_str!("../data/f2p-middle.txt");
const ENDING: &str = include_str!("../data/f2p-ending.txt");
const DICT: &str = include_str!("../data/f2p-dict.txt");
static FREQ_FST: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/freq.fst"));

static BIGRAM_FST: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bigram.fst"));
static SURFACES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/surf.bin"));

fn u32_at(i: usize) -> usize {
    u32::from_le_bytes(SURFACES[i * 4..i * 4 + 4].try_into().expect("4 bytes")) as usize
}

/// The `idx`-th surface string from the build-time blob.
fn surface(idx: usize) -> &'static str {
    let n = u32_at(0);
    let start = u32_at(1 + idx);
    let end = u32_at(2 + idx);
    let base = 4 * (n + 2);
    std::str::from_utf8(&SURFACES[base + start..base + end]).expect("utf8 surface")
}

/// Letter -> possible Persian renderings (position specific).
pub type Table = HashMap<String, Vec<String>>;

pub struct Data {
    pub beginning: Table,
    pub middle: Table,
    pub ending: Table,
    /// Exact finglish word -> Persian word.
    pub dict: HashMap<String, String>,
    /// Persian word -> corpus frequency.
    pub freq: fst::Map<&'static [u8]>,
    /// "w1 w2" (ZWNJ-stripped) -> pair score, same units as `freq`.
    pub bigrams: fst::Map<&'static [u8]>,
}

fn parse_table(src: &str) -> Table {
    src.lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let key = it.next()?;
            let vals = it
                .map(|v| {
                    if v == "nothing" {
                        String::new()
                    } else {
                        v.to_string()
                    }
                })
                .collect();
            Some((key.to_string(), vals))
        })
        .collect()
}

fn parse_dict(src: &str) -> HashMap<String, String> {
    src.lines()
        .filter_map(|l| {
            let (k, v) = l.trim().split_once(char::is_whitespace)?;
            Some((k.trim().to_string(), v.trim().to_string()))
        })
        .collect()
}

impl Data {
    /// Score and best surface form for a ZWNJ-free spelling, if it is a known word.
    pub fn lookup(&self, key: &str) -> Option<(u64, &'static str)> {
        let v = self.freq.get(key.as_bytes())?;
        let idx = (v & 0xff_ffff) as usize;
        Some((v >> 24, surface(idx)))
    }

    /// Pair score for two ZWNJ-stripped words.
    pub fn bigram(&self, a: &str, b: &str) -> Option<u64> {
        self.bigrams.get(format!("{a} {b}").as_bytes())
    }

    pub fn embedded() -> Self {
        Self {
            beginning: parse_table(BEGINNING),
            middle: parse_table(MIDDLE),
            ending: parse_table(ENDING),
            dict: parse_dict(DICT),
            freq: fst::Map::new(FREQ_FST).expect("valid freq fst"),
            bigrams: fst::Map::new(BIGRAM_FST).expect("valid bigram fst"),
        }
    }
}
