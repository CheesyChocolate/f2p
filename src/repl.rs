//! Interactive mode: convert lines, inspect alternatives, pick, copy.

use crate::clipboard;
use f2p::visual::visual;
use f2p::{Engine, Segment, render};
use rustyline::highlight::Highlighter;
use rustyline::hint::{Hint, Hinter};
use rustyline::history::DefaultHistory;
use rustyline::{Completer, Context, Editor, Helper, Validator, error::ReadlineError};
use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;

const HELP: &str = "\
type finglish to convert it
  {word}               keep text in braces as English, e.g. `man {meeting} daram`
  :N M                 use candidate M for word N (see the table), e.g. `:2 3`
  :y, :yank            copy the current result once
  :q, :quit            quit (also Ctrl-D)
same letters and names as the command line flags:
  :c, :copy            toggle copying every result
  :r, :rtl             toggle the cyan visual RTL line (display only, do not copy it)
  :n N, :candidates N  show up to N candidates per word from now on
  :h, :help            this help";

/// Live preview: a cyan hint after the cursor, recomputed on every keystroke.
#[derive(Helper, Completer, Validator)]
struct Live<'a> {
    engine: &'a Engine,
    rtl: Rc<Cell<bool>>,
}

/// Preview text. It is display only, so Right arrow must not insert it.
struct Preview(String);

impl Hint for Preview {
    fn display(&self) -> &str {
        &self.0
    }

    fn completion(&self) -> Option<&str> {
        None
    }
}

impl Hinter for Live<'_> {
    type Hint = Preview;

    fn hint(&self, line: &str, _pos: usize, _ctx: &Context<'_>) -> Option<Preview> {
        // Shown wherever the cursor is, but never for :commands.
        if line.trim().is_empty() || line.trim_start().starts_with(':') {
            return None;
        }
        let out = self.engine.convert(line.trim());
        let out = if self.rtl.get() { visual(&out) } else { out };
        Some(Preview(format!("  \u{2192} {out}")))
    }
}

impl Highlighter for Live<'_> {
    fn highlight_hint<'h>(&self, hint: &'h str) -> Cow<'h, str> {
        Cow::Owned(format!("\x1b[36m{hint}\x1b[0m"))
    }
}

/// Legacy consoles (cmd, Windows PowerShell) print ANSI colours as garbage
/// unless asked to interpret them. rustyline only does so while reading a line.
#[cfg(windows)]
fn enable_ansi() {
    use windows_sys::Win32::System::Console::{
        ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, GetStdHandle, STD_OUTPUT_HANDLE,
        SetConsoleMode,
    };
    // SAFETY: plain Win32 calls on our own stdout handle; `mode` outlives the
    // call that writes it. Failure (redirected stdout) leaves things as is.
    unsafe {
        let out = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0;
        if GetConsoleMode(out, &mut mode) != 0 {
            SetConsoleMode(out, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
        }
    }
}

fn auto_copy(segs: &[Segment], choices: &[usize]) {
    if let Err(e) = clipboard::copy(&render(segs, choices)) {
        eprintln!("not copied: {e}");
    }
}

pub fn run(
    engine: &Engine,
    mut limit: usize,
    rtl_init: bool,
    mut copy_each: bool,
) -> anyhow::Result<()> {
    #[cfg(windows)]
    enable_ansi();
    let rtl_cell = Rc::new(Cell::new(rtl_init));
    let mut rl = Editor::<Live, DefaultHistory>::new()?;
    rl.set_helper(Some(Live {
        engine,
        rtl: rtl_cell.clone(),
    }));
    let mut segs: Vec<Segment> = Vec::new();
    let mut choices: Vec<usize> = Vec::new();

    loop {
        let mut rtl = rtl_cell.get();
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
                    rtl_cell.set(rtl);
                    println!("rtl line {}", if rtl { "on" } else { "off" });
                }
                ["y" | "yank"] => match clipboard::copy(&render(&segs, &choices)) {
                    Ok(()) => println!("copied"),
                    Err(e) => eprintln!("{e}"),
                },
                ["c" | "copy"] => {
                    copy_each = !copy_each;
                    println!("copy {}", if copy_each { "on" } else { "off" });
                }
                ["n" | "candidates", n] => match n.parse::<usize>() {
                    Ok(n) if n >= 1 => {
                        limit = n;
                        println!("up to {n} candidates per word");
                    }
                    _ => eprintln!("expected a number from 1, e.g. `:n 5`"),
                },
                [n, m] => match (n.parse::<usize>(), m.parse::<usize>()) {
                    (Ok(n), Ok(m)) if n >= 1 && n <= choices.len() => {
                        let count = word_candidates(&segs, n - 1);
                        if m >= 1 && m <= count {
                            choices[n - 1] = m - 1;
                            show(&segs, &choices, rtl);
                            if copy_each {
                                auto_copy(&segs, &choices);
                            }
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
        if copy_each {
            auto_copy(&segs, &choices);
        }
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
        // Display-only visual order, cyan so it is not mistaken for the copy line.
        println!("\x1b[36m{}\x1b[0m", visual(&text));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_stays_while_editing_mid_line_and_is_never_inserted() {
        let engine = Engine::new();
        let live = Live {
            engine: &engine,
            rtl: Rc::new(Cell::new(false)),
        };
        let history = DefaultHistory::new();
        let ctx = Context::new(&history);
        let preview = live.hint("salam khoobi", 2, &ctx).expect("preview");
        assert!(preview.display().contains("سلام"));
        assert!(preview.completion().is_none());
    }
}
