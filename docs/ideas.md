# Ideas for later

## dmenu integration

The dmenu in use is stock (no patch that reacts to each keystroke), so it
cannot show a live preview like the REPL. A two-step flow works with it:

1. A first dmenu prompt (`f2p>`) with an empty list: type finglish, Enter.
2. A second dmenu lists candidates: the best whole sentence first, then
   sentences with one ambiguous word swapped.
3. The pick goes to the clipboard (`wl-copy`/`xclip`) or is typed into the
   focused window with `xdotool type`.

Needs an `f2p --menu` mode (one candidate sentence per line) and a small
wrapper script.

Live variants:

- fzf in a floating terminal: `fzf --disable --bind 'change:reload:f2p -n 5 {q}'`
  updates as you type and needs no patch.
- A dmenu patch that re-runs a command per keystroke, at the cost of
  maintaining the fork.

## User dictionary overlay

A hand-edited `~/.config/f2p/dict.txt` (lines `finglish persian`) for names
and personal fixes, for example `behnam بهنام`. An entry would replace the
conversion of that word entirely and win over the built-in dict. Honour
`XDG_CONFIG_HOME`, with an env override so tests never touch the real home.

## Learning from picks

When a candidate other than the top one is chosen with `:N M` in the REPL,
save it (for example to `~/.local/share/f2p/picks.txt`) and move it to the
front next time, keeping the other candidates visible. Needs a `--no-learn`
flag and an easy way to forget a pick. This reverses the earlier "keep it
stateless" decision, so decide that first.

## Better ambiguity handling

Still wrong sometimes: `chai` vs `چی`, `shadi` vs `شدی`, `doostam` vs `دوستم`,
`ali` vs `عالی`. Options: a trigram pass over the same corpora, tuning the
backoff weight, or a prior that favours earlier letter-table options. Judge any
change with `cargo run --release --example eval` on dev, and add gold entries
blind.

## Packaging

- AUR `PKGBUILD` that builds from the tagged GitHub tarball with
  `cargo build --release --locked`.
- A `make dist` target that makes a release tarball (binary, `LICENSE`,
  `NOTICE.md`, `data/LICENSE.md`).

## Mixed-language passthrough

Detect English words (`meeting`, `deadline`, `commit`) and leave them in Latin
letters instead of converting them. Useful for Persian text with English tech
terms. Needs a word list or a classifier. Forcing the English reading already
works with braces (`{meeting}`); a way to force the Persian one is missing.

## Persian digits and punctuation

An option to turn `1234` into `۱۲۳۴` and `%` into `٪`. Digits are left alone
today on purpose (tokens like `mp3` must stay intact), so apply it only to
standalone numbers.

## Library crate and bindings

Publish the engine as a crate with a small C or Python binding, so other tools
can use it without shelling out to the binary. The `Engine` API already
separates conversion from the REPL and CLI.

## Small model instead of tables and data

Idea: replace the tables, dictionary and frequency data with a small
character-level transformer (or seq2seq model) that converts Finglish to
Persian directly.

For: it sees the whole sentence, copes with spellings the tables cannot
produce, and handles ambiguity (`chai` vs `چی`) and silent letters better.

Against:
- There is almost no real Finglish paired with Persian. The Latin side would
  be synthetic (romanised Persian plus noise), so the model learns the
  generator's habits, not real typing. The gold file (272 lines) is too small
  to judge it.
- Ranked alternatives for the `:N M` pick need beam search.
- Startup time and size: a model file of tens of MB and an inference runtime
  (candle, burn or ONNX), against a few milliseconds today.
- A model can invent words; the tables only produce real Persian letters.
- The remaining errors are mostly genuine ambiguity and spelling convention,
  which a model needs the same context data to resolve.

## Small language model as reranker

A safer version of the idea above: keep the tables and dict as the candidate
generator and use a small Persian character or word language model only to
rescore candidates, in the same Viterbi pass that uses bigrams today. Train it
on the corpora already on Olympus, so no synthetic Finglish is needed.

Steps: check whether Olympus has a GPU (decides the model size), train a tiny
Persian LM, compare it against the bigram reranker with the eval file, and
keep it only if it clearly wins on dev and on blind gold entries.
