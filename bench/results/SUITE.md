# Benchmark suite — 20261207-1101

Machine: x86_64 Linux-7.0.0-1020-azure-x86_64-with-glibc2.43. Warm cache, median of 5 runs (hyperfine -N).

Tools: lancet `lancet 0.2.14`, ripgrep `ripgrep 16.0.0 (rev 669cb4c755)`, ugrep `ugrep 7.5.0 x86_64-pc-linux-gnu +avx2; -P:pcre2jit; -z:zlib,bzip2,lzma,lz4,zstd,brotli,7z,tar/pax/cpio/zip`, git `git version 2.56.1`, fd `fd 10.5.2`, ast-grep `ast-grep 0.51.3`, zoekt `latest (go install)`, hyperfine `hyperfine 1.19.0`

## linux @ v6.12 — 86,680 files, 1,408.3 MiB

Index: lancet 7.28 s, 315 MiB peak, 171.9 MiB on disk, no-op sync 196.42 ms · zoekt 164.08 s, 1209 MiB peak, 2907.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 38 | 349 | 174 | 28 | 550 | 935 | 407 | 81 | ✓ |
| common identifier | 44,830 | 385 | 276 | 133 | 574 | 946 | 462 | 199 | ✓ |
| ignore case | 26,191 | 402 | 277 | 133 | 592 | 922 | — | — | ✓ |
| word | 11,362 | 366 | 269 | 126 | 559 | 966 | — | — | ✓ |
| regex with literal | 18,377 | 372 | 200 | 54 | 563 | 951 | — | — | ✓ |
| regex, no literal | 9,487 | 587 | 797 | 573 | 796 | 18190 | — | — | ✓ |
| no hit | 0 | 352 | 149 | 2 | 550 | 937 | 403 | 75 | ✓ |
| count -c | 7,023 | 374 | 269 | 125 | 565 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `kmalloc($SZ, $FLAGS)` | 4913 / 4913 | 8589 | 8412 | 8759 | 51305 |
| `if ($C) { $$$B }` | 473077 / 592024 | 54292 | 53988 | 54186 | 58634 |

File discovery `-e c`: lancet fd 96 ms, lancet fd --trust-index 28 ms, fd 111 ms

## llvm @ llvmorg-19.1.0 — 146,319 files, 1,575.7 MiB

Index: lancet 6.91 s, 260 MiB peak, 151.0 MiB on disk, no-op sync 375.7 ms · zoekt 110.89 s, 2446 MiB peak, 3704.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 348 | 586 | 281 | 12 | 847 | 1314 | 1483 | 90 | ✓ (other tools: zoekt 341 lines) |
| common identifier | 12,703 | 592 | 307 | 66 | 858 | 1292 | 1492 | 133 | ✓ (other tools: zoekt 12,056 lines) |
| ignore case | 29,547 | 616 | 313 | 63 | 887 | 1283 | — | — | ✓ |
| word | 12,473 | 595 | 309 | 67 | 858 | 1249 | — | — | ✓ |
| regex with literal | 923 | 671 | 296 | 37 | 845 | 1473 | — | — | ✓ |
| regex, no literal | 2,991 | 736 | 1027 | 680 | 1027 | 10881 | — | — | ✓ (other tools: ugrep 2,989 lines) |
| no hit | 0 | 591 | 278 | 2 | 853 | 1259 | 1499 | 89 | ✓ |
| count -c | 1,903 | 581 | 306 | 63 | 849 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `dyn_cast<$T>($X)` | 23816 / 23104 | 8474 | 8208 | 8579 | 19097 |
| `if ($C) { $$$B }` | 148502 / 185918 | 24845 | 24562 | 25125 | 20743 |

File discovery `-e cpp`: lancet fd 174 ms, lancet fd --trust-index 44 ms, fd 217 ms

## rust @ 1.83.0 — 49,964 files, 127.4 MiB

Index: lancet 3.31 s, 213 MiB peak, 33.0 MiB on disk, no-op sync 112.62 ms · zoekt 10.05 s, 785 MiB peak, 326.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 187 | 173 | 89 | 3 | 189 | 456 | 180 | 47 | ✓ |
| common identifier | 20,208 | 181 | 112 | 32 | 193 | 447 | 248 | 110 | ✓ (other tools: git grep 20,141, zoekt 20,185 lines) |
| ignore case | 4,314 | 179 | 93 | 10 | 194 | 479 | — | — | ✓ |
| word | 13,955 | 184 | 110 | 31 | 194 | 425 | — | — | ✓ |
| regex with literal | 74,623 | 212 | 229 | 143 | 224 | 514 | — | — | ✓ |
| regex, no literal | 339 | 194 | 211 | 176 | 210 | 508 | — | — | ✓ |
| no hit | 0 | 169 | 87 | 2 | 186 | 452 | 177 | 45 | ✓ |
| count -c | 3,560 | 187 | 107 | 28 | 191 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `$X.unwrap()` | 9546 / 9547 | 2515 | 2273 | 2442 | 5030 |
| `if $C { $$$B }` | 31680 / 54363 | 3610 | 3542 | 3602 | 5279 |

File discovery `-e rs`: lancet fd 59 ms, lancet fd --trust-index 20 ms, fd 68 ms

## kubernetes @ v1.31.0 — 26,232 files, 220.0 MiB

Index: lancet 2.33 s, 209 MiB peak, 39.6 MiB on disk, no-op sync 78.29 ms · zoekt 8.96 s, 1087 MiB peak, 537.0 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 17 | 140 | 65 | 3 | 154 | 295 | 174 | 47 | ✓ |
| common identifier | 23,778 | 155 | 96 | 37 | 164 | 278 | 193 | 162 | ✓ (other tools: ugrep 23,769 lines) |
| ignore case | 4,562 | 149 | 88 | 26 | 158 | 288 | — | — | ✓ (other tools: rg 4,572 lines) |
| word | 23,776 | 158 | 106 | 45 | 169 | 296 | — | — | ✓ (other tools: ugrep 23,767 lines) |
| regex with literal | 5,140 | 150 | 82 | 20 | 162 | 390 | — | — | ✓ |
| regex, no literal | 226 | 162 | 180 | 146 | 181 | 840 | — | — | ✓ |
| no hit | 0 | 138 | 79 | 2 | 191 | 298 | 174 | 46 | ✓ |
| count -c | 3,233 | 165 | 92 | 32 | 158 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `fmt.Errorf($A, $B)` | 11936 / 11936 | 3958 | 3858 | 4085 | 8837 |
| `if $C { $$$B }` | 220028 / 232579 | 7886 | 8035 | 7914 | 9643 |

File discovery `-e go`: lancet fd 48 ms, lancet fd --trust-index 12 ms, fd 73 ms

## vscode @ 1.95.0 — 7,708 files, 113.9 MiB

Index: lancet 0.83 s, 131 MiB peak, 18.1 MiB on disk, no-op sync 25.58 ms · zoekt 5.11 s, 527 MiB peak, 244.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 93 | 54 | 30 | 9 | 60 | 75 | 50 | 44 | ✓ |
| common identifier | 7,543 | 58 | 35 | 14 | 64 | 76 | 59 | 134 | ✓ (other tools: git grep 7,544, zoekt 7,544 lines) |
| ignore case | 21,208 | 65 | 55 | 33 | 75 | 75 | — | — | ✓ |
| word | 7,425 | 64 | 45 | 26 | 74 | 77 | — | — | ✓ |
| regex with literal | 39 | 56 | 29 | 8 | 63 | 259 | — | — | ✓ |
| regex, no literal | 106 | 69 | 75 | 63 | 75 | 140 | — | — | ✓ |
| no hit | 0 | 53 | 22 | 2 | 60 | 76 | 49 | 43 | ✓ |
| count -c | 1,195 | 62 | 32 | 12 | 62 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `this._register($X)` | 7366 / 7366 | 1011 | 984 | 1896 | 3654 |
| `if ($C) { $$$B }` | 51456 / 63042 | 3378 | 3316 | 3429 | 4094 |

File discovery `-e ts`: lancet fd 18 ms, lancet fd --trust-index 5 ms, fd 32 ms

## django @ 5.1 — 6,815 files, 41.9 MiB

Index: lancet 0.54 s, 89 MiB peak, 8.2 MiB on disk, no-op sync 26.51 ms · zoekt 2.5 s, 283 MiB peak, 94.6 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 63 | 56 | 25 | 3 | 42 | 91 | 40 | 42 | ✓ |
| common identifier | 16,981 | 59 | 32 | 10 | 47 | 89 | 47 | 139 | ✓ |
| ignore case | 4,365 | 59 | 29 | 7 | 45 | 89 | — | — | ✓ |
| word | 16,981 | 63 | 39 | 17 | 50 | 93 | — | — | ✓ |
| regex with literal | 13,336 | 66 | 40 | 18 | 53 | 236 | — | — | ✓ |
| regex, no literal | 54 | 69 | 53 | 34 | 53 | 149 | — | — | ✓ |
| no hit | 0 | 56 | 24 | 2 | 43 | 90 | 39 | 41 | ✓ |
| count -c | 685 | 60 | 30 | 8 | 44 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `self.assertEqual($A, $B)` | 16797 / 16797 | 601 | 580 | 604 | 1033 |
| `if $C:
    $$$B` | 10012 / 10012 | 800 | 776 | 794 | 1063 |

File discovery `-e py`: lancet fd 20 ms, lancet fd --trust-index 4 ms, fd 40 ms

## cpython @ v3.13.0 — 4,882 files, 101.2 MiB

Index: lancet 0.65 s, 130 MiB peak, 13.9 MiB on disk, no-op sync 15.63 ms · zoekt 7.96 s, 512 MiB peak, 226.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 9 | 27 | 16 | 4 | 44 | 52 | 35 | 41 | ✓ (other tools: zoekt 7 lines) |
| common identifier | 7,675 | 30 | 21 | 9 | 47 | 53 | 38 | 63 | ✓ (other tools: zoekt 7,670 lines) |
| ignore case | 51,824 | 41 | 39 | 27 | 61 | 54 | — | — | ✓ |
| word | 7,572 | 30 | 22 | 10 | 47 | 54 | — | — | ✓ |
| regex with literal | 2,933 | 37 | 26 | 13 | 51 | 250 | — | — | ✓ |
| regex, no literal | 561 | 56 | 73 | 64 | 73 | 707 | — | — | ✓ |
| no hit | 0 | 28 | 14 | 2 | 45 | 52 | 46 | 56 | ✓ |
| count -c | 332 | 29 | 20 | 8 | 45 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Py_DECREF($X);` | 7220 / 7220 | 845 | 850 | 851 | 2040 |
| `if ($C) { $$$B }` | 37344 / 43124 | 1663 | 1703 | 1656 | 2137 |

File discovery `-e c`: lancet fd 11 ms, lancet fd --trust-index 3 ms, fd 12 ms

## spring-framework @ v6.1.14 — 10,163 files, 52.9 MiB

Index: lancet 0.92 s, 157 MiB peak, 15.7 MiB on disk, no-op sync 32.69 ms · zoekt 4.05 s, 334 MiB peak, 146.3 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 54 | 56 | 28 | 3 | 52 | 107 | 43 | 39 | ✓ |
| common identifier | 2,600 | 61 | 34 | 8 | 53 | 104 | 47 | 56 | ✓ |
| ignore case | 7,436 | 65 | 37 | 11 | 60 | 117 | — | — | ✓ |
| word | 2,600 | 61 | 41 | 14 | 53 | 106 | — | — | ✓ |
| regex with literal | 62 | 61 | 35 | 9 | 52 | 138 | — | — | ✓ |
| regex, no literal | 54 | 68 | 56 | 45 | 56 | 131 | — | — | ✓ |
| no hit | 0 | 55 | 28 | 2 | 50 | 102 | 43 | 39 | ✓ |
| count -c | 1,024 | 66 | 34 | 7 | 53 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Assert.notNull($A, $B)` | 2596 / 2596 | 362 | 334 | 379 | 1883 |
| `if ($C) { $$$B }` | 18670 / 24480 | 1718 | 1691 | 1722 | 2182 |

File discovery `-e java`: lancet fd 23 ms, lancet fd --trust-index 7 ms, fd 33 ms
