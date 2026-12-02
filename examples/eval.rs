//! Score the engine on tests/gold.tsv: `cargo run --release --example eval`.
//! Lines alternate dev/test; tune on dev, report test.

use f2p::{Engine, Segment};

fn main() {
    let e = Engine::new();
    let data = std::fs::read_to_string("tests/gold.tsv").expect("tests/gold.tsv");
    let verbose = std::env::args().any(|a| a == "-v");
    // [split][kind] -> (n, top1, top3)
    let mut stats = [[(0u32, 0u32, 0u32); 2]; 2];
    // `--from N` skips the first N lines (score only the later, unseen entries).
    let from: usize = std::env::args()
        .skip_while(|a| a != "--from")
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    for (i, line) in data.lines().enumerate().skip(from) {
        let Some((src, gold)) = line.split_once('\t') else {
            continue;
        };
        let split = i % 2; // 0 = dev, 1 = test
        let kind = usize::from(src.split_whitespace().count() > 1); // 0 word(s), 1 phrase
        let segs = e.phrase(src, 3);
        let top1 = e.convert(src) == gold;
        let gw: Vec<&str> = gold.split_whitespace().collect();
        let cands: Vec<&Vec<f2p::Candidate>> = segs
            .iter()
            .filter_map(|s| match s {
                Segment::Word { candidates, .. } => Some(candidates),
                _ => None,
            })
            .collect();
        let top3 = cands.len() == gw.len()
            && cands
                .iter()
                .zip(&gw)
                .all(|(c, g)| c.iter().any(|x| x.text == *g));
        let s = &mut stats[split][kind];
        s.0 += 1;
        s.1 += u32::from(top1);
        s.2 += u32::from(top3);
        if verbose && !top1 {
            println!(
                "{}\t{}\t{}\t{}",
                ["dev", "test"][split],
                src,
                gold,
                e.convert(src)
            );
        }
    }
    for (si, name) in ["dev", "test"].iter().enumerate() {
        for (ki, kn) in ["words", "phrases"].iter().enumerate() {
            let (n, a, b) = stats[si][ki];
            println!(
                "{name:4} {kn:8} n={n:3} top1={:5.1}% top3={:5.1}%",
                100.0 * a as f64 / n.max(1) as f64,
                100.0 * b as f64 / n.max(1) as f64
            );
        }
    }
}
