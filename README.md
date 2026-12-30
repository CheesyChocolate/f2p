# f2p

Fast Finglish to Persian converter (Rust rewrite of the Python `finglish` tool).

```
f2p salam khoobi            # one-shot
echo "man irani hastam" | f2p
f2p -n 3 "mamnoon shoma"    # ranked candidates per word
f2p -c salam                # also copy result to clipboard
f2p                         # REPL (also: f2p -i)
f2p -c                      # REPL that copies every result
```

REPL: a cyan live preview follows your cursor as you type and edit; on Enter you
get the result plus a numbered candidate table per ambiguous word. `:N M` picks
candidate M for word N, `:y` (`:yank`) copies the result once, `:q` (`:quit`)
quits. The full user guide is in the
[wiki](https://github.com/CheesyChocolate/f2p/wiki).

Flags work in both modes, and each has a REPL command with the same short and long name:

| Flag | REPL | Effect | Default |
|---|---|---|---|
| `-c`, `--copy` | `:c`, `:copy` | copy every result | off |
| `-r`, `--rtl` (off: `--no-rtl`) | `:r`, `:rtl` (toggles) | visual RTL line | off in one-shot, on in the REPL |
| `-n N`, `--candidates N` | `:n N`, `:candidates N` | candidates per word | 1 in one-shot, 5 in the REPL |
| `-h`, `--help` | `:h`, `:help` | help | |

All data is embedded in the binary; the frequency list is compiled to an FST
at build time (`build.rs`), so startup is a few milliseconds.

## Tips

- Long vowels: `aa`/`oo`/`ee`. Final `e` is a silent ه only if you type
  `h` (`chandeh`); `chande` reads as `چنده` when it fits the sentence.
- Mixed text and punctuation are kept; `, ? ;` become `، ؟ ؛`. Tokens with
  digits (`mp3`) are left alone.
- Put English in braces to keep it: `man ye {meeting} daram` gives
  `من یه meeting دارم`, and `{commit}ha` still converts the ending.
- Code in backticks and fenced code blocks is left as typed.
- In the shell, put text with braces or backticks in single quotes
  (`f2p '{pull request} ro bebin'`).
- Run `cargo run --release --example eval` to score the converter against
  `tests/gold.tsv`.

## Install

```
make                  # fmt, clippy, release build
sudo -A make install  # copies to /usr/local/bin/f2p
```

## Windows

Download the zip from the latest release and run `f2p.exe`. Windows Terminal is
recommended, since the old console window may lack Persian glyphs. Before
capturing or piping output in PowerShell, set
`[Console]::OutputEncoding = [Text.Encoding]::UTF8`.

## Releases

Pushes to `trunk` run CI (`.github/workflows/ci.yml`: fmt, clippy, tests).
`release.yml` then runs semantic-release: commits starting with `feat:` or
`fix:` (or marked `BREAKING CHANGE`) make a new version, bump `Cargo.toml` and
`Cargo.lock`, update `CHANGELOG.md`, tag, and create the GitHub release. Release
binaries for Linux (x86_64, aarch64), macOS (arm64) and Windows (x86_64) are
built and attached with checksums. `docs:`, `chore:` and `refactor:` commits do not release.

## Layout

- `src/variations.rs` letter-group segmentation (kh, sh, aa, ...)
- `src/convert.rs` engine: candidates, ranking, tokenizing
- `src/repl.rs`, `src/main.rs`, `src/clipboard.rs` front ends
- `src/context.rs` sentence-level Viterbi reranking with word pairs
- `data/` letter tables and dictionary (from
  [finglish](https://github.com/elektito/finglish)), plus frequency and bigram
  lists built from Persian Wikipedia, OpenSubtitles and CC-100
- `docs/` architecture, data pipeline and evaluation; `scripts/` rebuilds data

## Ideas

- user dictionary overlay in `~/.config/f2p` for names and corrections
- learning from REPL picks
- fzf-style TUI picker

## RTL display

For terminals without bidi support the REPL prints the logical (copyable)
line first, then a cyan visual-order line (shaped + reordered) for reading.
The candidate table also uses visual order. Toggle with `:r`, start without it
via `--no-rtl`. In one-shot mode it is off unless you pass `-r`, and it goes to
stderr so stdout stays clean. Never copy the visual line, it is presentation forms in
reversed order.

## License

MIT, see `LICENSE`. Third-party credits are in `NOTICE.md`; data licences
(finglish MIT, Wikipedia CC BY-SA, OpenSubtitles, CC-100) are in
`data/LICENSE.md`.
