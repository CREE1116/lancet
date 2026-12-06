# Benchmark suite — 20261206-1853

Machine: x86_64 Linux-7.0.0-1020-azure-x86_64-with-glibc2.43. Warm cache, median of 5 runs (hyperfine -N).

Tools: lancet `lancet 0.2.9`, ripgrep `ripgrep 16.0.0 (rev 669cb4c755)`, ugrep `ugrep 7.5.0 x86_64-pc-linux-gnu +avx2; -P:pcre2jit; -z:zlib,bzip2,lzma,lz4,zstd,brotli,7z,tar/pax/cpio/zip`, git `git version 2.56.1`, fd `fd 10.5.2`, ast-grep `ast-grep 0.51.3`, zoekt `latest (go install)`, hyperfine `hyperfine 1.19.0`

## linux @ v6.12 — 86,680 files, 1,408.3 MiB

Index: lancet 8.35 s, 324 MiB peak, 171.9 MiB on disk, no-op sync 161.13 ms · zoekt 145.51 s, 1331 MiB peak, 2907.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 38 | 300 | 133 | 17 | 290 | 738 | 326 | 77 | ✓ |
| common identifier | 44,830 | 318 | 191 | 76 | 310 | 708 | 371 | 171 | ✓ |
| ignore case | 26,191 | 348 | 202 | 87 | 352 | 736 | — | — | ✓ |
| word | 11,362 | 309 | 183 | 69 | 301 | 723 | — | — | ✓ |
| regex with literal | 18,377 | 318 | 147 | 32 | 305 | 730 | — | — | ✓ |
| regex, no literal | 9,487 | 511 | 543 | 514 | 544 | 15413 | — | — | ✓ |
| no hit | 0 | 296 | 116 | 1 | 289 | 741 | 320 | 74 | ✓ |
| count -c | 7,023 | 305 | 183 | 68 | 301 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `kmalloc($SZ, $FLAGS)` | 4913 / 4913 | 9293 | 9207 | 9489 | 52967 |
| `if ($C) { $$$B }` | 473077 / 592024 | 58007 | 57374 | 58061 | 60288 |

File discovery `-e c`: lancet fd 90 ms, lancet fd --trust-index 28 ms, fd 98 ms

## llvm @ llvmorg-19.1.0 — 146,319 files, 1,575.7 MiB

Index: lancet 7.83 s, 262 MiB peak, 151.0 MiB on disk, no-op sync 324.86 ms · zoekt 97.18 s, 1843 MiB peak, 3704.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 348 | 467 | 225 | 7 | 462 | 815 | 1269 | 89 | ✓ (other tools: zoekt 341 lines) |
| common identifier | 12,703 | 466 | 246 | 33 | 468 | 822 | 1287 | 113 | ✓ (other tools: zoekt 12,056 lines) |
| ignore case | 29,547 | 504 | 254 | 41 | 519 | 826 | — | — | ✓ |
| word | 12,473 | 470 | 249 | 34 | 472 | 803 | — | — | ✓ |
| regex with literal | 923 | 473 | 240 | 22 | 466 | 1027 | — | — | ✓ |
| regex, no literal | 2,991 | 616 | 642 | 570 | 643 | 9455 | — | — | ✓ (other tools: ugrep 2,989 lines) |
| no hit | 0 | 465 | 220 | 1 | 459 | 829 | 1276 | 85 | ✓ |
| count -c | 1,903 | 454 | 248 | 30 | 462 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `dyn_cast<$T>($X)` | 23816 / 23104 | 8469 | 8265 | 8546 | 19740 |
| `if ($C) { $$$B }` | 148502 / 185918 | 25108 | 24894 | 25181 | 21548 |

File discovery `-e cpp`: lancet fd 165 ms, lancet fd --trust-index 43 ms, fd 183 ms

## rust @ 1.83.0 — 49,964 files, 127.4 MiB

Index: lancet 3.12 s, 213 MiB peak, 33.0 MiB on disk, no-op sync 95.21 ms · zoekt 8.8 s, 788 MiB peak, 326.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 187 | 127 | 71 | 2 | 121 | 324 | 140 | 43 | ✓ |
| common identifier | 20,208 | 138 | 89 | 21 | 130 | 308 | 156 | 92 | ✓ (other tools: git grep 20,141, zoekt 20,185 lines) |
| ignore case | 4,314 | 133 | 75 | 7 | 128 | 329 | — | — | ✓ |
| word | 13,955 | 137 | 89 | 21 | 130 | 285 | — | — | ✓ |
| regex with literal | 74,623 | 163 | 183 | 116 | 164 | 400 | — | — | ✓ |
| regex, no literal | 339 | 149 | 146 | 133 | 146 | 401 | — | — | ✓ |
| no hit | 0 | 131 | 70 | 1 | 120 | 347 | 141 | 40 | ✓ |
| count -c | 3,560 | 141 | 84 | 16 | 126 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `$X.unwrap()` | 9546 / 9547 | 2645 | 2570 | 2690 | 5200 |
| `if $C { $$$B }` | 31680 / 54363 | 3950 | 3883 | 3970 | 5431 |

File discovery `-e rs`: lancet fd 56 ms, lancet fd --trust-index 18 ms, fd 59 ms

## kubernetes @ v1.31.0 — 26,232 files, 220.0 MiB

Index: lancet 2.17 s, 211 MiB peak, 39.6 MiB on disk, no-op sync 61.83 ms · zoekt 7.88 s, 1079 MiB peak, 537.0 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 17 | 104 | 50 | 2 | 88 | 196 | 165 | 40 | ✓ |
| common identifier | 23,778 | 115 | 74 | 25 | 101 | 197 | 178 | 123 | ✓ (other tools: ugrep 23,769 lines) |
| ignore case | 4,562 | 113 | 67 | 19 | 102 | 193 | — | — | ✓ (other tools: rg 4,572 lines) |
| word | 23,776 | 115 | 81 | 32 | 107 | 192 | — | — | ✓ (other tools: ugrep 23,767 lines) |
| regex with literal | 5,140 | 113 | 65 | 17 | 101 | 325 | — | — | ✓ |
| regex, no literal | 226 | 132 | 118 | 104 | 118 | 704 | — | — | ✓ |
| no hit | 0 | 103 | 50 | 2 | 89 | 185 | 164 | 42 | ✓ |
| count -c | 3,233 | 118 | 68 | 18 | 95 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `fmt.Errorf($A, $B)` | 11936 / 11936 | 4339 | 4325 | 4361 | 9196 |
| `if $C { $$$B }` | 220028 / 232579 | 8624 | 8590 | 8664 | 9957 |

File discovery `-e go`: lancet fd 42 ms, lancet fd --trust-index 11 ms, fd 54 ms

## vscode @ 1.95.0 — 7,708 files, 113.9 MiB

Index: lancet 0.77 s, 129 MiB peak, 18.1 MiB on disk, no-op sync 20.26 ms · zoekt 4.66 s, 518 MiB peak, 244.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 93 | 40 | 22 | 5 | 33 | 50 | 41 | 40 | ✓ |
| common identifier | 7,543 | 44 | 25 | 10 | 37 | 49 | 47 | 131 | ✓ (other tools: git grep 7,544, zoekt 7,544 lines) |
| ignore case | 21,208 | 52 | 45 | 29 | 52 | 51 | — | — | ✓ |
| word | 7,425 | 49 | 37 | 21 | 49 | 53 | — | — | ✓ |
| regex with literal | 39 | 44 | 26 | 7 | 40 | 249 | — | — | ✓ |
| regex, no literal | 106 | 55 | 49 | 41 | 49 | 128 | — | — | ✓ |
| no hit | 0 | 40 | 16 | 1 | 34 | 53 | 41 | 39 | ✓ |
| count -c | 1,195 | 46 | 24 | 7 | 36 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `this._register($X)` | 7366 / 7366 | 1117 | 1095 | 1979 | 3720 |
| `if ($C) { $$$B }` | 51456 / 63042 | 3657 | 3647 | 3620 | 4174 |

File discovery `-e ts`: lancet fd 16 ms, lancet fd --trust-index 4 ms, fd 21 ms

## django @ 5.1 — 6,815 files, 41.9 MiB

Index: lancet 0.46 s, 89 MiB peak, 8.2 MiB on disk, no-op sync 20.12 ms · zoekt 2.18 s, 276 MiB peak, 94.6 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 63 | 38 | 19 | 2 | 27 | 54 | 31 | 36 | ✓ |
| common identifier | 16,981 | 41 | 24 | 8 | 32 | 54 | 38 | 111 | ✓ |
| ignore case | 4,365 | 40 | 22 | 6 | 30 | 55 | — | — | ✓ |
| word | 16,981 | 46 | 33 | 16 | 40 | 53 | — | — | ✓ |
| regex with literal | 13,336 | 45 | 34 | 17 | 38 | 214 | — | — | ✓ |
| regex, no literal | 54 | 49 | 38 | 26 | 39 | 128 | — | — | ✓ |
| no hit | 0 | 37 | 19 | 1 | 27 | 55 | 31 | 34 | ✓ |
| count -c | 685 | 40 | 22 | 5 | 28 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `self.assertEqual($A, $B)` | 16797 / 16797 | 654 | 642 | 661 | 1078 |
| `if $C:
    $$$B` | 10012 / 10012 | 869 | 860 | 866 | 1096 |

File discovery `-e py`: lancet fd 16 ms, lancet fd --trust-index 4 ms, fd 26 ms

## cpython @ v3.13.0 — 4,882 files, 101.2 MiB

Index: lancet 0.63 s, 130 MiB peak, 13.9 MiB on disk, no-op sync 12.53 ms · zoekt 7.32 s, 503 MiB peak, 226.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 9 | 24 | 13 | 3 | 23 | 41 | 31 | 36 | ✓ (other tools: zoekt 7 lines) |
| common identifier | 7,675 | 26 | 16 | 6 | 25 | 42 | 34 | 52 | ✓ (other tools: zoekt 7,670 lines) |
| ignore case | 51,824 | 38 | 34 | 24 | 44 | 45 | — | — | ✓ |
| word | 7,572 | 27 | 16 | 7 | 27 | 46 | — | — | ✓ |
| regex with literal | 2,933 | 31 | 21 | 11 | 32 | 257 | — | — | ✓ |
| regex, no literal | 561 | 50 | 52 | 48 | 52 | 711 | — | — | ✓ |
| no hit | 0 | 24 | 11 | 1 | 23 | 44 | 30 | 39 | ✓ |
| count -c | 332 | 24 | 15 | 5 | 24 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Py_DECREF($X);` | 7220 / 7220 | 904 | 897 | 911 | 2076 |
| `if ($C) { $$$B }` | 37344 / 43124 | 1750 | 1803 | 1760 | 2167 |

File discovery `-e c`: lancet fd 10 ms, lancet fd --trust-index 3 ms, fd 10 ms

## spring-framework @ v6.1.14 — 10,163 files, 52.9 MiB

Index: lancet 0.84 s, 156 MiB peak, 15.7 MiB on disk, no-op sync 26.95 ms · zoekt 3.69 s, 333 MiB peak, 146.3 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 54 | 50 | 22 | 2 | 34 | 72 | 36 | 38 | ✓ |
| common identifier | 2,600 | 43 | 26 | 6 | 37 | 69 | 39 | 51 | ✓ |
| ignore case | 7,436 | 47 | 31 | 10 | 43 | 68 | — | — | ✓ |
| word | 2,600 | 44 | 32 | 12 | 41 | 70 | — | — | ✓ |
| regex with literal | 62 | 44 | 27 | 7 | 39 | 96 | — | — | ✓ |
| regex, no literal | 54 | 51 | 43 | 36 | 42 | 99 | — | — | ✓ |
| no hit | 0 | 40 | 22 | 1 | 34 | 70 | 36 | 33 | ✓ |
| count -c | 1,024 | 46 | 26 | 6 | 35 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Assert.notNull($A, $B)` | 2596 / 2596 | 383 | 361 | 394 | 2049 |
| `if ($C) { $$$B }` | 18670 / 24480 | 1868 | 1819 | 1847 | 2335 |

File discovery `-e java`: lancet fd 20 ms, lancet fd --trust-index 6 ms, fd 25 ms
