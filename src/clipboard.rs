//! Copy text to the system clipboard: the Win32 API on Windows, otherwise
//! whichever helper is installed.

use anyhow::Result;
#[cfg(not(windows))]
use anyhow::bail;
#[cfg(not(windows))]
use std::io::Write;
#[cfg(not(windows))]
use std::process::{Command, Stdio};

#[cfg(not(windows))]
const HELPERS: [(&str, &[&str]); 3] = [
    ("wl-copy", &[]),
    ("xclip", &["-selection", "clipboard"]),
    ("xsel", &["--clipboard", "--input"]),
];

#[cfg(windows)]
pub fn copy(text: &str) -> Result<()> {
    clipboard_win::set_clipboard_string(text)
        .map_err(|e| anyhow::anyhow!("could not set the clipboard: {e}"))
}

#[cfg(not(windows))]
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
