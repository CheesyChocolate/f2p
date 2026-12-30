//! Finglish -> Persian conversion engine.

use crate::data::{Data, Table};
use crate::variations::variations;

/// Hard cap on candidate combinations per word (protects against blow-up).
const MAX_COMBOS: usize = 20_000;
/// Words longer than this are passed through unchanged.
const MAX_WORD_LEN: usize = 24;

#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub text: String,
    /// Corpus frequency (0 = unknown word).
    pub freq: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Segment {
    /// A finglish word with ranked candidates (best first, never empty).
    Word {
        src: String,
        candidates: Vec<Candidate>,
    },
    /// Spaces, punctuation, digits, anything left as is.
    Text(String),
}

pub struct Engine {
    pub(crate) data: Data,
}

/// Candidates kept per word while the sentence context is decoded.
const CONTEXT_K: usize = 8;

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '\''
}

/// Remove the `y` of `iy` when a vowel follows ("biyam" -> "biam").
fn drop_glide(w: &str) -> String {
    let b = w.as_bytes();
    let mut out = String::with_capacity(w.len());
    for i in 0..b.len() {
        let glide = b[i] == b'y'
            && i > 0
            && b[i - 1] == b'i'
            && b.get(i + 1).is_some_and(|c| b"aeou".contains(c));
        if !glide {
            out.push(b[i] as char);
        }
    }
    out
}

fn map_punct(c: char) -> char {
    match c {
        ',' => '،',
        '?' => '؟',
        ';' => '؛',
        c => c,
    }
}

/// Text at the start of `rest` that must not be converted: how many chars it
/// takes up in the input, and what to output for them.
fn literal(rest: &[char]) -> Option<(usize, String)> {
    match rest.first()? {
        // {meeting} stays English and loses its braces.
        '{' => {
            let end = rest
                .iter()
                .take_while(|&&c| c != '\n')
                .position(|&c| c == '}')?;
            // An empty pair marks nothing, so it is ordinary text.
            (end > 1).then(|| (end + 1, rest[1..end].iter().collect()))
        }
        // `code` and ```blocks``` stay as typed, backticks included.
        '`' => {
            let ticks = |s: &[char]| s.iter().take_while(|&&c| c == '`').count();
            let n = ticks(rest);
            let mut i = n;
            while i < rest.len() {
                // Only a fenced block may span lines.
                if rest[i] == '\n' && n < 3 {
                    break;
                }
                // A span is closed by a run of the same length.
                let run = ticks(&rest[i..]);
                if run == n {
                    return Some((i + n, rest[..i + n].iter().collect()));
                }
                i += run.max(1);
            }
            // Never closed: step over the whole run, it is ordinary text.
            Some((n, rest[..n].iter().collect()))
        }
        _ => None,
    }
}

impl Engine {
    pub fn new() -> Self {
        Self {
            data: Data::embedded(),
        }
    }

    /// Ranked candidates for a single word (at most `limit`, at least one).
    pub fn word(&self, word: &str, limit: usize) -> Vec<Candidate> {
        let lower = word.to_ascii_lowercase();
        if let Some(p) = self.data.dict.get(&lower) {
            return vec![Candidate {
                text: p.clone(),
                freq: u64::MAX,
            }];
        }
        if lower.len() > MAX_WORD_LEN {
            return vec![Candidate {
                text: word.to_string(),
                freq: 0,
            }];
        }

        let mut out: Vec<Candidate> = Vec::new();
        // "biyam" is also read as "biam": a y between i and a vowel is
        // usually just a glide that Persian spells with one ی.
        let mut spellings = vec![lower.clone()];
        let glide = drop_glide(&lower);
        if glide != lower {
            spellings.push(glide);
        }
        for seg in spellings.iter().flat_map(|w| variations(w)) {
            for text in self.expand(&seg) {
                // Known words are shown in their most common surface form
                // (which may contain ZWNJ the letter tables cannot emit).
                let (text, freq) = match self.data.lookup(&text) {
                    Some((score, surface)) => (surface.to_string(), score),
                    None => (text, 0),
                };
                if !out.iter().any(|c| c.text == text) {
                    out.push(Candidate { text, freq });
                }
            }
        }
        // Stable sort keeps generation order (most likely spelling first)
        // among equally frequent (usually unknown) candidates.
        out.sort_by_key(|c| std::cmp::Reverse(c.freq));
        // Known words beat guesses: drop unknown spellings when any word is known.
        if out.first().is_some_and(|c| c.freq > 0) {
            out.retain(|c| c.freq > 0);
        }
        out.truncate(limit.max(1));
        if out.is_empty() {
            out.push(Candidate {
                text: word.to_string(),
                freq: 0,
            });
        }
        out
    }

    /// Cartesian product of per-letter options for one segmentation.
    fn expand(&self, letters: &[String]) -> Vec<String> {
        let n = letters.len();
        let mut options: Vec<&[String]> = Vec::with_capacity(n);
        for (i, l) in letters.iter().enumerate() {
            let table: &Table = match i {
                0 => &self.data.beginning,
                i if i == n - 1 => &self.data.ending,
                _ => &self.data.middle,
            };
            match table.get(l) {
                Some(v) if !v.is_empty() => options.push(v),
                _ => return Vec::new(),
            }
        }
        let mut combos: usize = 1;
        for o in &options {
            combos = combos.saturating_mul(o.len());
        }
        // Too many combinations: only keep the top options per position.
        let keep = if combos > MAX_COMBOS { 2 } else { usize::MAX };

        let mut acc = vec![String::new()];
        for o in options {
            let o = &o[..o.len().min(keep)];
            let mut next = Vec::with_capacity(acc.len() * o.len());
            for a in &acc {
                for x in o {
                    next.push(format!("{a}{x}"));
                }
            }
            acc = next;
        }
        acc
    }

    /// Split a phrase into words and passthrough text, converting words.
    pub fn phrase(&self, input: &str, limit: usize) -> Vec<Segment> {
        let mut segs = Vec::new();
        let mut buf = String::new();
        let mut in_word = false;
        let flush = |buf: &mut String, in_word: bool, segs: &mut Vec<Segment>| {
            if buf.is_empty() {
                return;
            }
            let t = std::mem::take(buf);
            // Tokens containing digits (mp3, html5, v2) stay untouched.
            if in_word && t.chars().any(|c| c.is_ascii_digit()) {
                segs.push(Segment::Text(t));
            } else if in_word {
                let candidates = self.word(&t, limit.max(CONTEXT_K));
                segs.push(Segment::Word { src: t, candidates });
            } else {
                segs.push(Segment::Text(t.chars().map(map_punct).collect()));
            }
        };
        let chars: Vec<char> = input.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if let Some((len, text)) = literal(&chars[i..]) {
                flush(&mut buf, in_word, &mut segs);
                in_word = false;
                segs.push(Segment::Text(text));
                i += len;
                continue;
            }
            let c = chars[i];
            // An apostrophe only belongs to a word if a letter is adjacent.
            let word_char = if c == '\'' {
                let prev = i > 0 && chars[i - 1].is_ascii_alphabetic();
                let next = chars.get(i + 1).is_some_and(|n| n.is_ascii_alphabetic());
                prev || next
            } else {
                is_word_char(c)
            };
            if word_char != in_word {
                flush(&mut buf, in_word, &mut segs);
                in_word = word_char;
            }
            buf.push(c);
            i += 1;
        }
        flush(&mut buf, in_word, &mut segs);
        self.rerank(&mut segs);
        for s in &mut segs {
            if let Segment::Word { candidates, .. } = s {
                candidates.truncate(limit.max(1));
            }
        }
        segs
    }

    /// Best conversion of a whole phrase.
    pub fn convert(&self, input: &str) -> String {
        render(&self.phrase(input, 1), &[])
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

/// Render segments using `choices[i]` (index of chosen candidate for the
/// i-th word, default 0).
pub fn render(segs: &[Segment], choices: &[usize]) -> String {
    let mut out = String::new();
    let mut w = 0;
    for s in segs {
        match s {
            Segment::Text(t) => out.push_str(t),
            Segment::Word { candidates, .. } => {
                let i = choices
                    .get(w)
                    .copied()
                    .unwrap_or(0)
                    .min(candidates.len() - 1);
                out.push_str(&candidates[i].text);
                w += 1;
            }
        }
    }
    out
}
