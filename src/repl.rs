//! Interactive mode: convert lines, inspect alternatives, pick, copy.

use crate::clipboard;
use f2p::visual::visual;
use f2p::{Engine, Segment, render};
use rustyline::{DefaultEditor, error::ReadlineError};

const HELP: &str = "\
type finglish to convert it
  :N M   use candidate M for word N (see the table), e.g. `:2 3`
  :c     copy the current result to the clipboard
  :r     toggle the dimmed visual RTL line (display only, do not copy it)
  :h     this help
  :q     quit (also Ctrl-D)";

pub fn run(engine: &Engine, limit: usize, mut rtl: bool) -> anyhow::Result<()> {
    let mut rl = DefaultEditor::new()?;
    let mut segs: Vec<Segment> = Vec::new();
    let mut choices: Vec<usize> = Vec::new();

    loop {
        let line = match rl.readline("f2p> ") {
            Ok(l) => l,
            Err(ReadlineError::Interrupted) => continue,
            Err(ReadlineError::Eof) => break,
            Err(e) => return Err(e.into()),
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let _ = rl.add_history_entry(line);

        if let Some(cmd) = line.strip_prefix(':') {
            match cmd.split_whitespace().collect::<Vec<_>>().as_slice() {
                ["q" | "quit"] => break,
                ["h" | "help"] => println!("{HELP}"),
                ["r" | "rtl"] => {
                    rtl = !rtl;
                    println!("rtl line {}", if rtl { "on" } else { "off" });
                }
                ["c" | "copy"] => match clipboard::copy(&render(&segs, &choices)) {
                    Ok(()) => println!("copied"),
                    Err(e) => eprintln!("{e}"),
                },
                [n, m] => match (n.parse::<usize>(), m.parse::<usize>()) {
                    (Ok(n), Ok(m)) if n >= 1 && n <= choices.len() => {
                        let count = word_candidates(&segs, n - 1);
                        if m >= 1 && m <= count {
                            choices[n - 1] = m - 1;
                            show(&segs, &choices, rtl);
                        } else {
                            eprintln!("word {n} has candidates 1..={count}");
                        }
                    }
                    _ => eprintln!("no such word; see :h"),
                },
                _ => eprintln!("unknown command; see :h"),
            }
            continue;
        }

        segs = engine.phrase(line, limit);
        choices = vec![
            0;
            segs.iter()
                .filter(|s| matches!(s, Segment::Word { .. }))
                .count()
        ];
        show(&segs, &choices, rtl);
    }
    Ok(())
}

fn word_candidates(segs: &[Segment], idx: usize) -> usize {
    segs.iter()
        .filter_map(|s| match s {
            Segment::Word { candidates, .. } => Some(candidates.len()),
            _ => None,
        })
        .nth(idx)
        .unwrap_or(0)
}

fn show(segs: &[Segment], choices: &[usize], rtl: bool) {
    let text = render(segs, choices);
    // Logical line first: this is the one to copy from the terminal.
    println!("{text}");
    if rtl {
        // Display-only visual order, dimmed so it is not mistaken for the copy line.
        println!("\x1b[2m{}\x1b[0m", visual(&text));
    }
    let mut n = 0;
    for s in segs {
        if let Segment::Word { src, candidates } = s {
            n += 1;
            if candidates.len() < 2 {
                continue;
            }
            let chosen = choices.get(n - 1).copied().unwrap_or(0);
            let list: Vec<String> = candidates
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let mark = if i == chosen { "*" } else { "" };
                    let t = if rtl { visual(&c.text) } else { c.text.clone() };
                    format!("{}{mark}{t}", i + 1)
                })
                .collect();
            println!("  {n} {src}: {}", list.join("  "));
        }
    }
}
