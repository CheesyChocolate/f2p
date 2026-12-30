# Architecture

f2p converts Finglish (Persian typed in Latin letters) to Persian script.

## Pipeline for one word

1. **Dictionary.** An exact match in `data/f2p-dict.txt` wins and returns a
   single candidate.
2. **Segmentation** (`src/variations.rs`). The word is split into letter groups
   such as `kh`, `sh`, `aa`, `oo`. Several segmentations are tried.
3. **Expansion** (`src/convert.rs`). Each group maps to one or more Persian
   letters through the position-specific tables `f2p-beginning.txt`,
   `f2p-middle.txt` and `f2p-ending.txt`. The cartesian product is the
   candidate set (capped by `MAX_COMBOS`).
4. **Unigram ranking.** Candidates are looked up in the frequency list and sorted
   by score. Unknown spellings are dropped when any known word exists.
5. **Context** (`src/context.rs`). For a sentence, a Viterbi pass over the top
   candidates of each word picks the best sequence using word-pair statistics
   with stupid backoff. The winner is moved to the front of each word's list.

## Text that is not converted

`Engine::phrase` (`src/convert.rs`) splits the input into words and plain text.
Before each character, `literal` checks for a part that must stay as typed:

- `{...}` on one line: the content is kept and the braces are dropped. An empty
  pair is ordinary text.
- A backtick run closed by a run of the same length: kept, backticks included.
  Only runs of three or more may span lines.

Without a closing pair, the marker is ordinary text. Kept parts are
`Segment::Text`, so like punctuation they end the word chain used for context.
Words with digits (`mp3`) are also left alone.

Piped input is converted line by line, so `convert_lines` in `src/main.rs`
tracks fenced code blocks across lines.

## Data layout

- `persian-word-freq.txt`: `surface<TAB>score`. Score is weighted parts per
  million times 100. Built by the pipeline in `scripts/`.
- `persian-bigrams.txt`: `w1<TAB>w2<TAB>score`, same units, words stored without
  ZWNJ.
- `build.rs` turns both into FSTs at build time, so startup does no parsing
  (a few milliseconds).

## ZWNJ handling

The letter tables cannot emit U+200C (zero width non-joiner), but correct
Persian needs it (`می‌خوام`). So frequencies are keyed by the ZWNJ-stripped
spelling. For each key the build stores the most common surface form, and a
ZWNJ form is preferred as soon as it holds at least 10% of the key's mass.
Output therefore contains ZWNJ although generation never does.

## Front ends

- `src/main.rs`: CLI (args, stdin) and the flags `-n`, `-c`, `-r`, `--no-rtl`.
  Flags apply to both modes; only the defaults for `-n` and `-r` differ.
- `src/repl.rs`: REPL with live preview, candidate table, `:N M` picks. A new
  flag that makes sense while running should get a command with the same short
  and long name (`-c`, `--copy` and `:c`, `:copy`).
- `src/visual.rs`: display-only shaped and reordered text for terminals
  without bidi. Never copy that line.
- `src/clipboard.rs`: Win32 clipboard on Windows, pbcopy on macOS, else
  wl-copy, xclip or xsel.
