//! Sentence-level candidate reranking with word-pair (bigram) statistics.
//!
//! Each run of words separated only by whitespace is decoded with Viterbi
//! over the per-word candidates. Transition probabilities use stupid backoff:
//! `P(w | prev) = bigram(prev, w) / unigram(prev)` when the pair was seen,
//! otherwise `0.4 * P(w)`.

use crate::convert::{Candidate, Engine, Segment};

const ZWNJ: char = '\u{200c}';
/// Scores are weighted parts-per-million * 100.
const SCALE: f64 = 1e8;
const BACKOFF: f64 = 0.4;
/// Probability floor for words absent from the frequency list.
const UNKNOWN: f64 = 1e-9;

fn key(text: &str) -> String {
    text.chars().filter(|&c| c != ZWNJ).collect()
}

impl Engine {
    fn unigram(&self, c: &Candidate) -> f64 {
        match self.data.lookup(&key(&c.text)) {
            Some((s, _)) => (s as f64 / SCALE).max(UNKNOWN),
            None => UNKNOWN,
        }
    }

    /// P(cur | prev) with stupid backoff.
    fn transition(&self, prev: &Candidate, cur: &Candidate) -> f64 {
        let (kp, kc) = (key(&prev.text), key(&cur.text));
        if let (Some(b), Some((up, _))) = (self.data.bigram(&kp, &kc), self.data.lookup(&kp)) {
            if up > 0 {
                return (b as f64 / up as f64).min(1.0).max(UNKNOWN);
            }
        }
        BACKOFF * self.unigram(cur)
    }

    /// Move the best Viterbi path's candidates to the front of each word.
    pub(crate) fn rerank(&self, segs: &mut [Segment]) {
        let mut chain: Vec<usize> = Vec::new(); // indices of Word segments
        for i in 0..=segs.len() {
            let breaks = match segs.get(i) {
                None => true,
                Some(Segment::Word { .. }) => {
                    chain.push(i);
                    false
                }
                Some(Segment::Text(t)) => t.chars().any(|c| !c.is_whitespace()),
            };
            if breaks {
                self.decode(segs, &chain);
                chain.clear();
            }
        }
    }

    fn decode(&self, segs: &mut [Segment], chain: &[usize]) {
        if chain.is_empty() {
            return;
        }
        let cands = |segs: &[Segment], i: usize| -> Vec<Candidate> {
            match &segs[i] {
                Segment::Word { candidates, .. } => candidates.clone(),
                Segment::Text(_) => Vec::new(),
            }
        };
        // best[j][k] = (log prob of best path ending in candidate k of word j, back pointer)
        let mut best: Vec<Vec<(f64, usize)>> = Vec::with_capacity(chain.len());
        let first = cands(segs, chain[0]);
        best.push(first.iter().map(|c| (self.unigram(c).ln(), 0)).collect());
        let mut prev_cands = first;
        for &ci in &chain[1..] {
            let cur = cands(segs, ci);
            let row: Vec<(f64, usize)> = cur
                .iter()
                .map(|c| {
                    let prev_row = best.last().expect("row");
                    prev_cands
                        .iter()
                        .enumerate()
                        .map(|(pk, p)| (prev_row[pk].0 + self.transition(p, c).ln(), pk))
                        .max_by(|a, b| a.0.total_cmp(&b.0))
                        .expect("non-empty candidates")
                })
                .collect();
            best.push(row);
            prev_cands = cur;
        }
        // Backtrack from the best final state.
        let mut k = best
            .last()
            .expect("row")
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.0.total_cmp(&b.1.0))
            .map(|(k, _)| k)
            .expect("non-empty");
        for j in (0..chain.len()).rev() {
            if let Segment::Word { candidates, .. } = &mut segs[chain[j]] {
                candidates[..=k].rotate_right(1);
            }
            k = best[j][k].1;
        }
    }
}
