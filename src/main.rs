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

    /// Copy the result to the clipboard.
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

fn main() -> Result<()> {
    let cli = Cli::parse();
    let engine = Engine::new();
    let stdin_tty = io::stdin().is_terminal();

    if cli.interactive || (cli.text.is_empty() && stdin_tty) {
        return repl::run(&engine, cli.candidates.max(5), !cli.no_rtl);
    }

    let mut out = Vec::new();
    if cli.text.is_empty() {
        for line in io::stdin().lock().lines() {
            out.push(convert_line(&engine, &line?, cli.candidates));
        }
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
