# Notices

f2p is MIT licensed (see `LICENSE`). Parts of it derive from third-party work,
credited below.

## finglish (MIT)

The letter tables (`data/f2p-beginning.txt`, `f2p-middle.txt`, `f2p-ending.txt`),
the exact-match dictionary (`data/f2p-dict.txt`) and the conversion approach
derive from the `finglish` Python package.

The MIT License (MIT)
Copyright (c) 2017 Mostafa Razavi

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

## Word frequency and bigram data

`data/persian-word-freq.txt` and `data/persian-bigrams.txt` are word and
word-pair counts computed by `scripts/` from these corpora. They contain no
running text.

- Persian Wikipedia dump, Wikimedia Foundation and its contributors, licensed
  CC BY-SA 4.0 (https://creativecommons.org/licenses/by-sa/4.0/). The derived
  counts are shared under the same licence.
- OpenSubtitles (OPUS fa mono, 2018), https://opus.nlpl.eu/OpenSubtitles.php,
  P. Lison and J. Tiedemann, "OpenSubtitles2016". Used under the OpenSubtitles
  and OPUS terms.
- CC-100 (fa), Conneau et al., "Unsupervised Cross-lingual Representation
  Learning at Scale", ACL 2020, and Wenzek et al., "CCNet", LREC 2020. Derived
  from Common Crawl, used under the Common Crawl terms of use.
