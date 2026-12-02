//! Copy text to the system clipboard via whichever helper is installed.

use anyhow::{Result, bail};
use std::io::Write;
use std::process::{Command, Stdio};

const HELPERS: [(&str, &[&str]); 3] = [
    ("wl-copy", &[]),
    ("xclip", &["-selection", "clipboard"]),
    ("xsel", &["--clipboard", "--input"]),
];

pub fn copy(text: &str) -> Result<()> {
    for (bin, args) in HELPERS {
        let Ok(mut child) = Command::new(bin)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            continue;
        };
        child
            .stdin
            .take()
            .expect("piped stdin")
            .write_all(text.as_bytes())?;
        if child.wait()?.success() {
            return Ok(());
        }
    }
    bail!("no clipboard helper found (install wl-clipboard, xclip or xsel)")
}
