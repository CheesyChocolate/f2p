mod clipboard;
mod repl;

use anyhow::Result;
use clap::Parser;
use f2p::{Engine, Segment};
use std::io::{self, BufRead, IsTerminal};

/// Convert Finglish (Persian in Latin letters) to Persian script.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Text to convert. Without it: convert stdin if piped, else start the REPL.
    text: Vec<String>,

    /// Start the interactive REPL even if text is given or stdin is piped.
    #[arg(short, long)]
    interactive: bool,

    /// Show up to N ranked candidates per word instead of only the best.
    #[arg(short = 'n', long, value_name = "N", default_value_t = 1)]
    candidates: usize,

    /// One-shot: also print a display-only visual RTL line to stderr.
    #[arg(short, long)]
    rtl: bool,

    /// REPL: start with the visual RTL line off (toggle with :r).
    #[arg(long)]
    no_rtl: bool,

    /// Copy the result to the clipboard. REPL: copy every result (toggle with :a).
    #[arg(short, long)]
    copy: bool,
}

fn convert_line(engine: &Engine, line: &str, n: usize) -> String {
    if n <= 1 {
        return engine.convert(line);
    }
    // Candidates mode: `word:[a|b|c]` for every word.
    engine
        .phrase(line, n)
        .iter()
        .map(|s| match s {
            Segment::Text(t) => t.clone(),
            Segment::Word { candidates, .. } => {
                let c: Vec<_> = candidates.iter().map(|c| c.text.as_str()).collect();
                format!("[{}]", c.join("|"))
            }
        })
        .collect()
}

/// Length of the backtick run that starts a line, if long enough for a fence,
/// and the text after it.
fn fence(line: &str) -> Option<(usize, &str)> {
    let line = line.trim();
    let rest = line.trim_start_matches('`');
    let n = line.len() - rest.len();
    (n >= 3).then_some((n, rest))
}

/// Convert piped input line by line, leaving fenced code blocks as they are.
fn convert_lines(
    engine: &Engine,
    lines: impl Iterator<Item = io::Result<String>>,
    n: usize,
) -> io::Result<Vec<String>> {
    let mut out = Vec::new();
    let mut open = None; // fence length of the block we are in
    for line in lines {
        let line = line?;
        let mark = fence(&line);
        out.push(match (open, mark) {
            (Some(len), _) => {
                if mark.is_some_and(|(m, rest)| m >= len && rest.is_empty()) {
                    open = None;
                }
                line
            }
            // Backticks later in the line mean an inline span, not a fence.
            (None, Some((m, rest))) if !rest.contains('`') => {
                open = Some(m);
                line
            }
            _ => convert_line(engine, &line, n),
        });
    }
    Ok(out)
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let engine = Engine::new();
    let stdin_tty = io::stdin().is_terminal();

    if cli.interactive || (cli.text.is_empty() && stdin_tty) {
        return repl::run(&engine, cli.candidates.max(5), !cli.no_rtl, cli.copy);
    }

    let mut out = Vec::new();
    if cli.text.is_empty() {
        out = convert_lines(&engine, io::stdin().lock().lines(), cli.candidates)?;
    } else {
        out.push(convert_line(&engine, &cli.text.join(" "), cli.candidates));
    }
    let result = out.join("\n");
    println!("{result}");
    if cli.rtl {
        eprintln!("{}", f2p::visual::visual(&result));
    }
    if cli.copy {
        clipboard::copy(&result)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piped(input: &str) -> String {
        let lines = input.lines().map(|l| Ok(l.to_string()));
        convert_lines(&Engine::new(), lines, 1).unwrap().join("\n")
    }

    #[test]
    fn fenced_blocks_are_left_alone() {
        assert_eq!(
            piped("salam\n```sh\necho salam, {x}\n```\nsalam"),
            "سلام\n```sh\necho salam, {x}\n```\nسلام"
        );
    }

    #[test]
    fn inline_triple_backticks_do_not_open_a_block() {
        assert_eq!(piped("```x``` salam\nsalam"), "```x``` سلام\nسلام");
    }
}
