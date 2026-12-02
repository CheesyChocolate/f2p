# f2p

Fast Finglish to Persian converter (Rust rewrite of the Python `finglish` tool).

```
f2p salam khoobi            # one-shot
echo "man irani hastam" | f2p
f2p -n 3 "mamnoon shoma"    # ranked candidates per word
f2p -c salam                # also copy result to clipboard
f2p                         # REPL (also: f2p -i)
```

REPL: type finglish, see the result plus a numbered candidate table per
ambiguous word. `:N M` picks candidate M for word N, `:c` copies, `:q` quits.

All data is embedded in the binary; the frequency list is compiled to an FST
at build time (`build.rs`), so startup is a few milliseconds.

## Install

```
make                  # fmt, clippy, release build
sudo -A make install  # copies to /usr/local/bin/f2p
```

## Layout

- `src/variations.rs` letter-group segmentation (kh, sh, aa, ...)
- `src/convert.rs` engine: candidates, ranking, tokenizing
- `src/repl.rs`, `src/main.rs`, `src/clipboard.rs` front ends
- `data/` tables, dictionary and frequency list from
  [finglish](https://github.com/elektito/finglish)

## Ideas

- user dictionary overlay in `~/.config/f2p` for names and corrections
- bigram/context ranking, learning from REPL picks
- fzf-style TUI picker
