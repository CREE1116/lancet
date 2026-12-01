# Benchmark suite — 20261201-1655

Machine: x86_64 Linux-7.0.0-1020-azure-x86_64-with-glibc2.43. Warm cache, median of 5 runs (hyperfine -N).

Tools: lancet `lancet 0.2.8`, ripgrep `ripgrep 16.0.0 (rev 669cb4c755)`, ugrep `ugrep 7.5.0 x86_64-pc-linux-gnu +avx2; -P:pcre2jit; -z:zlib,bzip2,lzma,lz4,zstd,brotli,7z,tar/pax/cpio/zip`, git `git version 2.56.1`, fd `fd 10.5.2`, ast-grep `ast-grep 0.51.3`, zoekt `latest (go install)`, hyperfine `hyperfine 1.19.0`

## linux @ v6.12 — 86,680 files, 1,408.3 MiB

Index: lancet 4.96 s, 325 MiB peak, 171.9 MiB on disk, no-op sync 173.65 ms · zoekt 92.31 s, 1212 MiB peak, 2907.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 38 | 254 | 119 | 15 | 286 | 687 | 301 | 56 | ✓ |
| common identifier | 44,830 | 280 | 164 | 62 | 299 | 789 | 336 | 145 | ✓ |
| ignore case | 26,191 | 289 | 171 | 64 | 316 | 791 | — | — | ✓ |
| word | 11,362 | 267 | 164 | 57 | 296 | 756 | — | — | ✓ |
| regex with literal | 18,377 | 266 | 131 | 26 | 294 | 753 | — | — | ✓ |
| regex, no literal | 9,487 | 426 | 464 | 427 | 457 | 9858 | — | — | ✓ |
| no hit | 0 | 253 | 107 | 2 | 285 | 770 | 300 | 56 | ✓ |
| count -c | 7,023 | 270 | 164 | 55 | 296 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `kmalloc($SZ, $FLAGS)` | 4913 / 4913 | 4955 | 4997 | 5192 | 30034 |
| `if ($C) { $$$B }` | 473077 / 592024 | 30705 | 30481 | 30944 | 33739 |

File discovery `-e c`: lancet fd 66 ms, lancet fd --trust-index 21 ms, fd 70 ms

## llvm @ llvmorg-19.1.0 — 146,319 files, 1,575.7 MiB

Index: lancet 4.87 s, 262 MiB peak, 151.0 MiB on disk, no-op sync 316.26 ms · zoekt 69.99 s, 1599 MiB peak, 3704.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 348 | 406 | 196 | 6 | 460 | 981 | 727 | 63 | ✓ (other tools: zoekt 341 lines) |
| common identifier | 12,703 | 413 | 217 | 27 | 461 | 952 | 729 | 88 | ✓ (other tools: zoekt 12,056 lines) |
| ignore case | 29,547 | 439 | 224 | 30 | 489 | 992 | — | — | ✓ |
| word | 12,473 | 418 | 224 | 29 | 484 | 971 | — | — | ✓ |
| regex with literal | 923 | 414 | 215 | 20 | 460 | 1027 | — | — | ✓ |
| regex, no literal | 2,991 | 534 | 597 | 522 | 600 | 6655 | — | — | ✓ (other tools: ugrep 2,989 lines) |
| no hit | 0 | 426 | 205 | 2 | 468 | 966 | 712 | 61 | ✓ |
| count -c | 1,903 | 425 | 222 | 26 | 475 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `dyn_cast<$T>($X)` | 23816 / 23104 | 4819 | 4605 | 4776 | 10964 |
| `if ($C) { $$$B }` | 148502 / 185918 | 14387 | 14371 | 14314 | 12110 |

File discovery `-e cpp`: lancet fd 116 ms, lancet fd --trust-index 29 ms, fd 131 ms

## rust @ 1.83.0 — 49,964 files, 127.4 MiB

Index: lancet 2.54 s, 213 MiB peak, 33.0 MiB on disk, no-op sync 90.14 ms · zoekt 6.02 s, 793 MiB peak, 326.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 187 | 125 | 66 | 2 | 130 | 344 | 138 | 36 | ✓ |
| common identifier | 20,208 | 133 | 81 | 19 | 135 | 331 | 147 | 83 | ✓ (other tools: git grep 20,141, zoekt 20,185 lines) |
| ignore case | 4,314 | 127 | 70 | 7 | 135 | 344 | — | — | ✓ |
| word | 13,955 | 134 | 81 | 19 | 137 | 330 | — | — | ✓ |
| regex with literal | 74,623 | 156 | 177 | 110 | 161 | 410 | — | — | ✓ |
| regex, no literal | 339 | 144 | 149 | 138 | 154 | 371 | — | — | ✓ |
| no hit | 0 | 126 | 66 | 2 | 131 | 305 | 136 | 33 | ✓ |
| count -c | 3,560 | 137 | 80 | 16 | 136 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `$X.unwrap()` | 9546 / 9547 | 1427 | 1355 | 1499 | 2959 |
| `if $C { $$$B }` | 31680 / 54363 | 2195 | 2160 | 2195 | 3141 |

File discovery `-e rs`: lancet fd 41 ms, lancet fd --trust-index 14 ms, fd 47 ms

## kubernetes @ v1.31.0 — 26,232 files, 220.0 MiB

Index: lancet 2.01 s, 209 MiB peak, 39.6 MiB on disk, no-op sync 58.77 ms · zoekt 5.54 s, 1043 MiB peak, 537.0 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 17 | 98 | 49 | 2 | 93 | 203 | 95 | 36 | ✓ |
| common identifier | 23,778 | 104 | 70 | 23 | 101 | 178 | 110 | 110 | ✓ (other tools: ugrep 23,769 lines) |
| ignore case | 4,562 | 103 | 62 | 15 | 99 | 183 | — | — | ✓ (other tools: rg 4,573 lines) |
| word | 23,776 | 102 | 73 | 27 | 104 | 179 | — | — | ✓ (other tools: ugrep 23,767 lines) |
| regex with literal | 5,140 | 100 | 61 | 14 | 103 | 269 | — | — | ✓ |
| regex, no literal | 226 | 111 | 112 | 97 | 113 | 499 | — | — | ✓ |
| no hit | 0 | 96 | 48 | 2 | 95 | 183 | 96 | 36 | ✓ |
| count -c | 3,233 | 104 | 68 | 18 | 96 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `fmt.Errorf($A, $B)` | 11936 / 11936 | 2353 | 2253 | 2339 | 5161 |
| `if $C { $$$B }` | 220028 / 232579 | 4702 | 4815 | 4782 | 5863 |

File discovery `-e go`: lancet fd 35 ms, lancet fd --trust-index 9 ms, fd 45 ms

## vscode @ 1.95.0 — 7,708 files, 113.9 MiB

Index: lancet 0.69 s, 130 MiB peak, 18.1 MiB on disk, no-op sync 21.66 ms · zoekt 3.62 s, 564 MiB peak, 244.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 93 | 39 | 23 | 6 | 35 | 53 | 36 | 34 | ✓ |
| common identifier | 7,543 | 39 | 25 | 9 | 38 | 53 | 42 | 101 | ✓ (other tools: git grep 7,544, zoekt 7,544 lines) |
| ignore case | 21,208 | 46 | 40 | 23 | 47 | 56 | — | — | ✓ |
| word | 7,425 | 41 | 32 | 17 | 45 | 49 | — | — | ✓ |
| regex with literal | 39 | 39 | 22 | 6 | 36 | 178 | — | — | ✓ |
| regex, no literal | 106 | 48 | 47 | 40 | 47 | 98 | — | — | ✓ |
| no hit | 0 | 37 | 19 | 2 | 36 | 53 | 35 | 34 | ✓ |
| count -c | 1,195 | 40 | 24 | 8 | 37 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `this._register($X)` | 7366 / 7366 | 603 | 603 | 1097 | 2095 |
| `if ($C) { $$$B }` | 51456 / 63042 | 2075 | 2064 | 2043 | 2349 |

File discovery `-e ts`: lancet fd 15 ms, lancet fd --trust-index 4 ms, fd 19 ms

## django @ 5.1 — 6,815 files, 41.9 MiB

Index: lancet 0.41 s, 88 MiB peak, 8.2 MiB on disk, no-op sync 21.41 ms · zoekt 1.74 s, 283 MiB peak, 94.6 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 63 | 36 | 20 | 3 | 31 | 65 | 30 | 32 | ✓ |
| common identifier | 16,981 | 39 | 24 | 7 | 32 | 64 | 35 | 93 | ✓ |
| ignore case | 4,365 | 38 | 23 | 6 | 32 | 67 | — | — | ✓ |
| word | 16,981 | 41 | 29 | 12 | 38 | 64 | — | — | ✓ |
| regex with literal | 13,336 | 43 | 30 | 13 | 37 | 172 | — | — | ✓ |
| regex, no literal | 54 | 43 | 38 | 25 | 38 | 100 | — | — | ✓ |
| no hit | 0 | 36 | 19 | 2 | 30 | 66 | 28 | 31 | ✓ |
| count -c | 685 | 38 | 23 | 5 | 31 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `self.assertEqual($A, $B)` | 16797 / 16797 | 356 | 341 | 362 | 618 |
| `if $C:
    $$$B` | 10012 / 10012 | 470 | 461 | 473 | 610 |

File discovery `-e py`: lancet fd 15 ms, lancet fd --trust-index 3 ms, fd 23 ms

## cpython @ v3.13.0 — 4,882 files, 101.2 MiB

Index: lancet 0.69 s, 130 MiB peak, 13.9 MiB on disk, no-op sync 12.87 ms · zoekt 5.08 s, 488 MiB peak, 226.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 9 | 23 | 15 | 6 | 25 | 50 | 25 | 32 | ✓ (other tools: zoekt 7 lines) |
| common identifier | 7,675 | 23 | 15 | 6 | 24 | 51 | 26 | 47 | ✓ (other tools: zoekt 7,670 lines) |
| ignore case | 51,824 | 32 | 26 | 17 | 35 | 48 | — | — | ✓ |
| word | 7,572 | 24 | 16 | 6 | 26 | 51 | — | — | ✓ |
| regex with literal | 2,933 | 30 | 18 | 10 | 29 | 180 | — | — | ✓ |
| regex, no literal | 561 | 40 | 44 | 40 | 44 | 438 | — | — | ✓ |
| no hit | 0 | 22 | 11 | 2 | 23 | 40 | 22 | 32 | ✓ |
| count -c | 332 | 23 | 13 | 4 | 24 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Py_DECREF($X);` | 7220 / 7220 | 495 | 483 | 498 | 1181 |
| `if ($C) { $$$B }` | 37344 / 43124 | 1030 | 1037 | 1025 | 1264 |

File discovery `-e c`: lancet fd 10 ms, lancet fd --trust-index 2 ms, fd 10 ms

## spring-framework @ v6.1.14 — 10,163 files, 52.9 MiB

Index: lancet 0.72 s, 157 MiB peak, 15.7 MiB on disk, no-op sync 26.84 ms · zoekt 2.61 s, 342 MiB peak, 146.3 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 54 | 41 | 23 | 2 | 38 | 94 | 36 | 31 | ✓ |
| common identifier | 2,600 | 44 | 27 | 7 | 40 | 73 | 38 | 45 | ✓ |
| ignore case | 7,436 | 44 | 30 | 9 | 44 | 73 | — | — | ✓ |
| word | 2,600 | 44 | 33 | 12 | 41 | 89 | — | — | ✓ |
| regex with literal | 62 | 44 | 27 | 7 | 41 | 109 | — | — | ✓ |
| regex, no literal | 54 | 47 | 45 | 36 | 44 | 94 | — | — | ✓ |
| no hit | 0 | 41 | 22 | 2 | 37 | 69 | 35 | 29 | ✓ |
| count -c | 1,024 | 43 | 26 | 6 | 38 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Assert.notNull($A, $B)` | 2596 / 2596 | 212 | 192 | 225 | 1161 |
| `if ($C) { $$$B }` | 18670 / 24480 | 979 | 942 | 970 | 1349 |

File discovery `-e java`: lancet fd 17 ms, lancet fd --trust-index 5 ms, fd 21 ms
