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
