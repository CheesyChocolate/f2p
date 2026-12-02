#!/usr/bin/env python3
"""Stream a corpus and count normalised Persian word types.

usage: count.py {wiki|opus|cc100} INPUT OUT_PREFIX [VOCAB_FILE]

Writes OUT_PREFIX.uni.tsv (word<TAB>count, count>=3) and OUT_PREFIX.total
(token count).  With VOCAB_FILE also writes OUT_PREFIX.bi.tsv: counts of
adjacent pairs (on the same line) where both words are in the vocabulary.
"""
import bz2
import gzip
import lzma
import re
import sys
from collections import Counter

ZWNJ = "‌"
TRANS = {
    ord("ي"): "ی", ord("ى"): "ی", ord("ك"): "ک", ord("ة"): "ه", ord("ۀ"): "ه",
    ord("أ"): "ا", ord("إ"): "ا", ord("ٱ"): "ا",
}
# diacritics, tatweel, dagger alef, ZWJ/LRM etc. are dropped
DROP = re.compile("[ً-ٰٟـ‍‎‏﻿]")
# Persian letters (not digits/punctuation) plus ZWNJ
WORD = re.compile("[ء-غف-يپچژکگی‌]+")
PREFIX = {"می", "نمی"}
MAXLEN = 30
MAXLINES = int(__import__("os").environ.get("MAXLINES", 10**12))

TEMPLATE = re.compile(r"\{\{[^{}]*\}\}")
WIKILINK = re.compile(r"\[\[(?:[^\]|]*\|)?([^\]]*)\]\]")
TAG = re.compile(r"<[^>]+>")
URL = re.compile(r"https?://\S+")


def open_any(path):
    if path.endswith(".bz2"):
        return bz2.open(path, "rt", encoding="utf8", errors="replace")
    if path.endswith(".gz"):
        return gzip.open(path, "rt", encoding="utf8", errors="replace")
    if path.endswith(".xz") or path.endswith(".part"):
        return lzma.open(path, "rt", encoding="utf8", errors="replace")
    return open(path, encoding="utf8", errors="replace")


def clean_wiki(line):
    s = line.strip()
    if not s or s[0] in "{|!" or s.startswith("<") and not s.startswith("<text"):
        return ""
    s = TEMPLATE.sub(" ", s)
    s = WIKILINK.sub(r"\1", s)
    s = TAG.sub(" ", s)
    s = URL.sub(" ", s)
    return s


def tokens(line):
    """Yield normalised tokens of a line, joining می/نمی with the next word."""
    line = DROP.sub("", line).translate(TRANS)
    out = []
    for m in WORD.finditer(line):
        w = m.group().strip(ZWNJ)
        if not w or len(w) > MAXLEN:
            out.append(None)
            continue
        out.append((w, m.start(), m.end()))
    res = []
    i = 0
    while i < len(out):
        t = out[i]
        if t is None:
            res.append(None)
            i += 1
            continue
        w, s, e = t
        nxt = out[i + 1] if i + 1 < len(out) else None
        if w in PREFIX and nxt is not None and not line[e:nxt[1]].strip():
            # "می خوام" / "می‌خوام" -> "می‌خوام"
            res.append(w + ZWNJ + nxt[0])
            i += 2
            continue
        res.append(w)
        i += 1
    return res


def main():
    kind, path, prefix = sys.argv[1:4]
    vocab = None
    if len(sys.argv) > 4:
        vocab = set(l.strip().split("\t")[0] for l in open(sys.argv[4], encoding="utf8"))
    uni = Counter()
    bi = Counter()
    total = 0
    n = 0
    with open_any(path) as f:
        try:
            for line in f:
                n += 1
                if n > MAXLINES:
                    break
                if kind == "wiki":
                    line = clean_wiki(line)
                    if not line:
                        continue
                toks = tokens(line)
                prev = None
                for t in toks:
                    if t is None:
                        prev = None
                        continue
                    total += 1
                    if vocab is None:
                        uni[t] += 1
                        continue
                    t = t.replace(ZWNJ, "")  # bigrams are keyed by stripped form
                    if t in vocab:
                        if prev is not None:
                            bi[(prev, t)] += 1
                        prev = t
                    else:
                        prev = None
                if vocab is None and len(uni) > 12_000_000:
                    uni = Counter({k: v for k, v in uni.items() if v > 1})
                if vocab is not None and len(bi) > 20_000_000:
                    bi = Counter({k: v for k, v in bi.items() if v > 1})
                if n % 2_000_000 == 0:
                    print(kind, n, total, len(uni), len(bi), file=sys.stderr, flush=True)
        except (EOFError, lzma.LZMAError, OSError) as e:  # truncated slice
            print("stopped early:", e, file=sys.stderr)
    if vocab is None:
        with open(prefix + ".uni.tsv", "w", encoding="utf8") as o:
            for w, c in uni.most_common():
                if c < 3:
                    break
                o.write(f"{w}\t{c}\n")
    else:
        with open(prefix + ".bi.tsv", "w", encoding="utf8") as o:
            for (a, b), c in bi.most_common():
                if c < 3:
                    break
                o.write(f"{a}\t{b}\t{c}\n")
    # the bigram pass keeps its own total so the unigram one is never clobbered
    with open(prefix + (".total" if vocab is None else ".bi.total"), "w") as o:
        o.write(f"{total}\n")
    print(kind, "done", n, "lines", total, "tokens", file=sys.stderr)


if __name__ == "__main__":
    main()
