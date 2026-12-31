# [0.2.0](https://github.com/CheesyChocolate/f2p/compare/v0.1.4...v0.2.0) (2026-12-31)


### Bug Fixes

* leave code spans and fenced blocks unconverted ([f482127](https://github.com/CheesyChocolate/f2p/commit/f482127dd8f03c7c6792d921c1836bc1f37c3554))


### Features

* keep text in braces as English ([8faa23f](https://github.com/CheesyChocolate/f2p/commit/8faa23faa962c59061efa47bfc00b3fd87d418ba))
* optionally copy every REPL result ([e4bc6ba](https://github.com/CheesyChocolate/f2p/commit/e4bc6ba52628d8b9f8b884fab60001a8bad1e56a))
* use the same flags in the REPL and the CLI ([93726e8](https://github.com/CheesyChocolate/f2p/commit/93726e820b763210fc3b7489770156b566eafe4b))

## [0.1.4](https://github.com/CheesyChocolate/f2p/compare/v0.1.3...v0.1.4) (2026-12-16)


### Bug Fixes

* keep the REPL preview while editing mid-line ([c227839](https://github.com/CheesyChocolate/f2p/commit/c227839f794191b9f0e081cf6e86139c84cce044))

## [0.1.3](https://github.com/CheesyChocolate/f2p/compare/v0.1.2...v0.1.3) (2026-12-16)


### Bug Fixes

* copy to the clipboard on macOS ([db5912c](https://github.com/CheesyChocolate/f2p/commit/db5912cef15c8dba7f7b1beae8b383c574599fc2))

## [0.1.2](https://github.com/CheesyChocolate/f2p/compare/v0.1.1...v0.1.2) (2026-12-16)


### Bug Fixes

* copy to the clipboard on Windows ([2bb8208](https://github.com/CheesyChocolate/f2p/commit/2bb8208164298b18a5d0f7eced27dbe9a24b8d9a))
* render REPL colours in legacy Windows consoles ([f6fc943](https://github.com/CheesyChocolate/f2p/commit/f6fc943d4cef709303503dfad84183eb2583d247))

# [0.1.1](https://github.com/CheesyChocolate/f2p/compare/v0.1.0...v0.1.1) (2026-12-02)


### Bug Fixes

* use cyan instead of dim gray for preview text ([efe5bbe](https://github.com/CheesyChocolate/f2p/commit/efe5bbe48082337c5dbe8bc5077c05e380b402ee))

# 0.1.0 (2026-12-02)


### Bug Fixes

* always use ZWNJ after می and نمی prefixes ([4bbef26](https://github.com/CheesyChocolate/f2p/commit/4bbef2696614ab2b3a53a0c88a7c3a604b3b613a))
* drop tanwin from dict adverbs ([daa84d4](https://github.com/CheesyChocolate/f2p/commit/daa84d4e9332730f4ec3fa703390c8d9a44365a1))
* bigram vocab newline bug, separate bigram token total ([648691c](https://github.com/CheesyChocolate/f2p/commit/648691cb1051ed02721ba187ea5047906b232768))
* handle empty input in variations ([8183622](https://github.com/CheesyChocolate/f2p/commit/8183622b8dfb3a33b42a8b69d74622c0bd2388c0))
* leave tokens containing digits untouched, drop unknown candidates when known ones exist ([4dc709f](https://github.com/CheesyChocolate/f2p/commit/4dc709fb895f261dd520bb8c0e118faaf80d2e99))


### Features

* add c and ph letters, glide y after i ([fc773c6](https://github.com/CheesyChocolate/f2p/commit/fc773c60884e55ae5a51349c89b75394ea7e489a))
* add bigram context data ([39a71a1](https://github.com/CheesyChocolate/f2p/commit/39a71a13e50aef6e58bed84e4156d5c376e49060))
* replace frequency list with new multi-corpus unigram data ([d74b5b1](https://github.com/CheesyChocolate/f2p/commit/d74b5b12d6b32d372e9d707a24e77441ba0630a6))
* sentence-level Viterbi reranking with optional bigram data ([fa4c4e5](https://github.com/CheesyChocolate/f2p/commit/fa4c4e5a62e9bdef23da7c007f2edc7d39b6b929))
* prefer ZWNJ surface form when it holds a tenth of a word's frequency ([e731a99](https://github.com/CheesyChocolate/f2p/commit/e731a99c6a9028fe0548c64758ae1e500a58b088))
* key word frequencies by ZWNJ-stripped form and output the most common surface form ([12b1657](https://github.com/CheesyChocolate/f2p/commit/12b1657c4254fd6b4038a9bc1eb82c5b0b64a1f1))
* eval example scoring top-1/top-3 on dev/test split ([c98c875](https://github.com/CheesyChocolate/f2p/commit/c98c875ef55f97a53e035638c23fb9200e5a3a72))
* live conversion preview while typing in the REPL ([dfcf593](https://github.com/CheesyChocolate/f2p/commit/dfcf593041e7fc2d95602cd9eb375633cc467aa5))
* dimmed visual RTL line in REPL and -r flag ([15a95d3](https://github.com/CheesyChocolate/f2p/commit/15a95d33be96e78f2c20688bdaf6a99ce3398967))
* visual-order (shaped, bidi-reordered) rendering for display ([4fc0382](https://github.com/CheesyChocolate/f2p/commit/4fc0382cab1ce14f78547182bfccd8ecfb1a86c8))
* CLI with args, stdin, candidates and copy modes ([f055ee6](https://github.com/CheesyChocolate/f2p/commit/f055ee689424f1ae490917cfd4ca0ca5f7a11620))
* interactive REPL with candidate picking ([e78d578](https://github.com/CheesyChocolate/f2p/commit/e78d57880301112bf428ebdbec2d1e97f681c466))
* clipboard helper ([4aacd67](https://github.com/CheesyChocolate/f2p/commit/4aacd67fdbbbba219465a4128849f7dbae4ca75d))
* conversion engine with ranked candidates and punctuation handling ([0775b6d](https://github.com/CheesyChocolate/f2p/commit/0775b6d7cbd3f64c8708d542907223d2928033c7))
* port finglish letter-group variations ([b68d607](https://github.com/CheesyChocolate/f2p/commit/b68d60791b643f3b33081faa4207af6295dfa6b9))
* embedded data loading ([fa1b472](https://github.com/CheesyChocolate/f2p/commit/fa1b4726096a14edf72252b2973ccd9d9adf2c85))
