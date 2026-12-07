# Benchmark suite — 20261207-0539

Machine: x86_64 Linux-7.0.0-1020-azure-x86_64-with-glibc2.43. Warm cache, median of 5 runs (hyperfine -N).

Tools: lancet `lancet 0.2.13`, ripgrep `ripgrep 16.0.0 (rev 669cb4c755)`, ugrep `ugrep 7.5.0 x86_64-pc-linux-gnu +avx2; -P:pcre2jit; -z:zlib,bzip2,lzma,lz4,zstd,brotli,7z,tar/pax/cpio/zip`, git `git version 2.56.1`, fd `fd 10.5.2`, ast-grep `ast-grep 0.51.3`, zoekt `latest (go install)`, hyperfine `hyperfine 1.19.0`

## linux @ v6.12 — 86,680 files, 1,408.3 MiB

Index: lancet 6.7 s, 326 MiB peak, 171.9 MiB on disk, no-op sync 148.53 ms · zoekt 113.43 s, 1013 MiB peak, 2907.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 38 | 263 | 117 | 17 | 266 | 674 | 315 | 65 | ✓ |
| common identifier | 44,830 | 278 | 169 | 73 | 278 | 630 | 360 | 151 | ✓ |
| ignore case | 26,191 | 331 | 194 | 93 | 336 | 691 | — | — | ✓ |
| word | 11,362 | 268 | 159 | 65 | 282 | 685 | — | — | ✓ |
| regex with literal | 18,377 | 275 | 130 | 29 | 276 | 671 | — | — | ✓ |
| regex, no literal | 9,487 | 434 | 457 | 446 | 465 | 11273 | — | — | ✓ |
| no hit | 0 | 266 | 98 | 1 | 259 | 735 | 310 | 61 | ✓ |
| count -c | 7,023 | 270 | 162 | 66 | 272 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `kmalloc($SZ, $FLAGS)` | 4913 / 4913 | 6637 | 6337 | 6636 | 36575 |
| `if ($C) { $$$B }` | 473077 / 592024 | 39666 | 39745 | 40958 | 40477 |

File discovery `-e c`: lancet fd 68 ms, lancet fd --trust-index 21 ms, fd 79 ms

## llvm @ llvmorg-19.1.0 — 146,319 files, 1,575.7 MiB

Index: lancet 5.96 s, 261 MiB peak, 151.0 MiB on disk, no-op sync 269.15 ms · zoekt 78.83 s, 1859 MiB peak, 3704.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 348 | 407 | 180 | 6 | 399 | 898 | 1036 | 68 | ✓ (other tools: zoekt 341 lines) |
| common identifier | 12,703 | 401 | 194 | 30 | 411 | 839 | 1037 | 89 | ✓ (other tools: zoekt 12,056 lines) |
| ignore case | 29,547 | 411 | 196 | 33 | 425 | 848 | — | — | ✓ |
| word | 12,473 | 405 | 196 | 29 | 386 | 856 | — | — | ✓ |
| regex with literal | 923 | 376 | 180 | 18 | 391 | 994 | — | — | ✓ |
| regex, no literal | 2,991 | 483 | 506 | 459 | 505 | 6402 | — | — | ✓ (other tools: ugrep 2,989 lines) |
| no hit | 0 | 374 | 167 | 1 | 374 | 790 | 1010 | 61 | ✓ |
| count -c | 1,903 | 368 | 190 | 26 | 378 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `dyn_cast<$T>($X)` | 23816 / 23104 | 5481 | 5421 | 5870 | 13605 |
| `if ($C) { $$$B }` | 148502 / 185918 | 17285 | 17613 | 18143 | 14865 |

File discovery `-e cpp`: lancet fd 129 ms, lancet fd --trust-index 32 ms, fd 141 ms

## rust @ 1.83.0 — 49,964 files, 127.4 MiB

Index: lancet 2.69 s, 213 MiB peak, 33.0 MiB on disk, no-op sync 87.96 ms · zoekt 7.26 s, 689 MiB peak, 326.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 187 | 103 | 58 | 2 | 97 | 295 | 137 | 37 | ✓ |
| common identifier | 20,208 | 115 | 76 | 17 | 111 | 314 | 149 | 89 | ✓ (other tools: git grep 20,141, zoekt 20,185 lines) |
| ignore case | 4,314 | 109 | 65 | 6 | 113 | 310 | — | — | ✓ |
| word | 13,955 | 119 | 76 | 19 | 114 | 329 | — | — | ✓ |
| regex with literal | 74,623 | 148 | 160 | 98 | 137 | 420 | — | — | ✓ |
| regex, no literal | 339 | 125 | 123 | 117 | 125 | 391 | — | — | ✓ |
| no hit | 0 | 106 | 59 | 1 | 101 | 330 | 133 | 42 | ✓ |
| count -c | 3,560 | 120 | 73 | 15 | 107 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `$X.unwrap()` | 9546 / 9547 | 1775 | 1757 | 1818 | 3581 |
| `if $C { $$$B }` | 31680 / 54363 | 2759 | 2720 | 2824 | 3820 |

File discovery `-e rs`: lancet fd 47 ms, lancet fd --trust-index 16 ms, fd 51 ms

## kubernetes @ v1.31.0 — 26,232 files, 220.0 MiB

Index: lancet 2.16 s, 210 MiB peak, 39.6 MiB on disk, no-op sync 54.59 ms · zoekt 7.06 s, 1184 MiB peak, 537.0 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 17 | 93 | 44 | 2 | 78 | 190 | 145 | 40 | ✓ |
| common identifier | 23,778 | 103 | 63 | 23 | 88 | 193 | 163 | 119 | ✓ (other tools: ugrep 23,769 lines) |
| ignore case | 4,562 | 98 | 60 | 18 | 89 | 208 | — | — | ✓ (other tools: rg 4,573 lines) |
| word | 23,776 | 105 | 69 | 28 | 94 | 203 | — | — | ✓ (other tools: ugrep 23,767 lines) |
| regex with literal | 5,140 | 100 | 57 | 14 | 88 | 281 | — | — | ✓ |
| regex, no literal | 226 | 113 | 100 | 92 | 102 | 578 | — | — | ✓ |
| no hit | 0 | 94 | 44 | 1 | 79 | 210 | 148 | 41 | ✓ |
| count -c | 3,233 | 102 | 60 | 18 | 85 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `fmt.Errorf($A, $B)` | 11936 / 11936 | 2901 | 2953 | 2965 | 6020 |
| `if $C { $$$B }` | 220028 / 232579 | 5916 | 5731 | 5832 | 6642 |

File discovery `-e go`: lancet fd 34 ms, lancet fd --trust-index 9 ms, fd 45 ms

## vscode @ 1.95.0 — 7,708 files, 113.9 MiB

Index: lancet 0.74 s, 129 MiB peak, 18.1 MiB on disk, no-op sync 17.16 ms · zoekt 3.94 s, 562 MiB peak, 244.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 93 | 37 | 18 | 4 | 28 | 47 | 35 | 34 | ✓ |
| common identifier | 7,543 | 37 | 20 | 8 | 33 | 46 | 42 | 103 | ✓ (other tools: git grep 7,544, zoekt 7,544 lines) |
| ignore case | 21,208 | 44 | 37 | 23 | 42 | 53 | — | — | ✓ |
| word | 7,425 | 40 | 31 | 17 | 39 | 47 | — | — | ✓ |
| regex with literal | 39 | 37 | 19 | 6 | 30 | 219 | — | — | ✓ |
| regex, no literal | 106 | 45 | 41 | 34 | 41 | 93 | — | — | ✓ |
| no hit | 0 | 36 | 15 | 1 | 29 | 50 | 38 | 34 | ✓ |
| count -c | 1,195 | 39 | 19 | 6 | 30 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `this._register($X)` | 7366 / 7366 | 712 | 720 | 1316 | 2447 |
| `if ($C) { $$$B }` | 51456 / 63042 | 2496 | 2387 | 2412 | 2745 |

File discovery `-e ts`: lancet fd 13 ms, lancet fd --trust-index 4 ms, fd 20 ms

## django @ 5.1 — 6,815 files, 41.9 MiB

Index: lancet 0.44 s, 88 MiB peak, 8.2 MiB on disk, no-op sync 18.87 ms · zoekt 1.83 s, 277 MiB peak, 94.6 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 63 | 35 | 16 | 2 | 23 | 53 | 30 | 31 | ✓ |
| common identifier | 16,981 | 37 | 21 | 7 | 27 | 51 | 36 | 101 | ✓ |
| ignore case | 4,365 | 37 | 20 | 5 | 27 | 54 | — | — | ✓ |
| word | 16,981 | 41 | 27 | 13 | 33 | 56 | — | — | ✓ |
| regex with literal | 13,336 | 42 | 29 | 14 | 34 | 194 | — | — | ✓ |
| regex, no literal | 54 | 46 | 34 | 23 | 33 | 100 | — | — | ✓ |
| no hit | 0 | 35 | 16 | 1 | 24 | 54 | 31 | 33 | ✓ |
| count -c | 685 | 38 | 19 | 4 | 25 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `self.assertEqual($A, $B)` | 16797 / 16797 | 452 | 430 | 413 | 670 |
| `if $C:
    $$$B` | 10012 / 10012 | 571 | 562 | 540 | 681 |

File discovery `-e py`: lancet fd 14 ms, lancet fd --trust-index 3 ms, fd 22 ms

## cpython @ v3.13.0 — 4,882 files, 101.2 MiB

Index: lancet 0.58 s, 130 MiB peak, 13.9 MiB on disk, no-op sync 11.85 ms · zoekt 5.83 s, 506 MiB peak, 226.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 9 | 22 | 12 | 3 | 20 | 36 | 28 | 38 | ✓ (other tools: zoekt 7 lines) |
| common identifier | 7,675 | 24 | 14 | 5 | 22 | 35 | 28 | 46 | ✓ (other tools: zoekt 7,670 lines) |
| ignore case | 51,824 | 32 | 26 | 17 | 35 | 36 | — | — | ✓ |
| word | 7,572 | 23 | 13 | 5 | 24 | 42 | — | — | ✓ |
| regex with literal | 2,933 | 26 | 18 | 9 | 27 | 211 | — | — | ✓ |
| regex, no literal | 561 | 40 | 48 | 44 | 47 | 595 | — | — | ✓ |
| no hit | 0 | 22 | 9 | 1 | 19 | 38 | 25 | 35 | ✓ |
| count -c | 332 | 24 | 14 | 4 | 21 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Py_DECREF($X);` | 7220 / 7220 | 599 | 638 | 640 | 1520 |
| `if ($C) { $$$B }` | 37344 / 43124 | 1218 | 1244 | 1272 | 1547 |

File discovery `-e c`: lancet fd 8 ms, lancet fd --trust-index 2 ms, fd 10 ms

## spring-framework @ v6.1.14 — 10,163 files, 52.9 MiB

Index: lancet 0.79 s, 157 MiB peak, 15.7 MiB on disk, no-op sync 23.32 ms · zoekt 2.99 s, 342 MiB peak, 146.3 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 54 | 35 | 18 | 2 | 27 | 72 | 34 | 34 | ✓ |
| common identifier | 2,600 | 37 | 22 | 5 | 31 | 75 | 35 | 41 | ✓ |
| ignore case | 7,436 | 37 | 23 | 7 | 32 | 72 | — | — | ✓ |
| word | 2,600 | 38 | 25 | 9 | 30 | 71 | — | — | ✓ |
| regex with literal | 62 | 36 | 21 | 5 | 29 | 99 | — | — | ✓ |
| regex, no literal | 54 | 41 | 32 | 27 | 33 | 95 | — | — | ✓ |
| no hit | 0 | 34 | 19 | 1 | 28 | 79 | 34 | 35 | ✓ |
| count -c | 1,024 | 36 | 19 | 4 | 26 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Assert.notNull($A, $B)` | 2596 / 2596 | 259 | 221 | 243 | 1208 |
| `if ($C) { $$$B }` | 18670 / 24480 | 1160 | 1147 | 1152 | 1382 |

File discovery `-e java`: lancet fd 16 ms, lancet fd --trust-index 5 ms, fd 20 ms
