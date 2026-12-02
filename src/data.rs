//! Embedded conversion tables, dictionary and word-frequency list.

use std::collections::HashMap;

const BEGINNING: &str = include_str!("../data/f2p-beginning.txt");
const MIDDLE: &str = include_str!("../data/f2p-middle.txt");
const ENDING: &str = include_str!("../data/f2p-ending.txt");
const DICT: &str = include_str!("../data/f2p-dict.txt");
const FREQ: &str = include_str!("../data/persian-word-freq.txt");

/// Letter -> possible Persian renderings (position specific).
pub type Table = HashMap<String, Vec<String>>;

pub struct Data {
    pub beginning: Table,
    pub middle: Table,
    pub ending: Table,
    /// Exact finglish word -> Persian word.
    pub dict: HashMap<String, String>,
    /// Persian word -> corpus frequency.
    pub freq: HashMap<String, u64>,
}

fn parse_table(src: &str) -> Table {
    src.lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let key = it.next()?;
            let vals = it
                .map(|v| if v == "nothing" { String::new() } else { v.to_string() })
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

fn parse_freq(src: &str) -> HashMap<String, u64> {
    src.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let w = it.next()?;
            let n = it.next()?.parse().ok()?;
            Some((w.to_string(), n))
        })
        .collect()
}

impl Data {
    pub fn embedded() -> Self {
        Self {
            beginning: parse_table(BEGINNING),
            middle: parse_table(MIDDLE),
            ending: parse_table(ENDING),
            dict: parse_dict(DICT),
            freq: parse_freq(FREQ),
        }
    }
}
