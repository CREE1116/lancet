# Benchmark suite — 20261208-2210

Machine: x86_64 Linux-7.0.0-1020-azure-x86_64-with-glibc2.43. Warm cache, median of 5 runs (hyperfine -N).

Tools: lancet `lancet 0.2.17`, ripgrep `ripgrep 16.0.0 (rev 669cb4c755)`, ugrep `ugrep 7.5.0 x86_64-pc-linux-gnu +avx2; -P:pcre2jit; -z:zlib,bzip2,lzma,lz4,zstd,brotli,7z,tar/pax/cpio/zip`, git `git version 2.56.1`, fd `fd 10.5.2`, ast-grep `ast-grep 0.51.3`, zoekt `latest (go install)`, hyperfine `hyperfine 1.19.0`

## linux @ v6.12 — 86,680 files, 1,408.3 MiB

Index: lancet 7.99 s, 326 MiB peak, 172.2 MiB on disk, no-op sync 176.81 ms · zoekt 136.66 s, 1316 MiB peak, 2907.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 38 | 289 | 65 | 17 | 286 | 728 | 326 | 70 | ✓ |
| common identifier | 44,830 | 306 | 121 | 75 | 307 | 734 | 377 | 170 | ✓ |
| ignore case | 26,191 | 342 | 129 | 85 | 340 | 740 | — | — | ✓ |
| word | 11,362 | 299 | 113 | 68 | 297 | 749 | — | — | ✓ |
| regex with literal | 18,377 | 305 | 77 | 30 | 299 | 741 | — | — | ✓ |
| regex, no literal | 9,487 | 504 | 535 | 508 | 535 | 14059 | — | — | ✓ |
| no hit | 0 | 288 | 49 | 1 | 283 | 741 | 334 | 64 | ✓ |
| count -c | 7,023 | 295 | 115 | 68 | 296 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `kmalloc($SZ, $FLAGS)` | 4913 / 4913 | 8410 | 8302 | 8594 | 48969 |
| `if ($C) { $$$B }` | 473077 / 592024 | 52067 | 51829 | 51949 | 55072 |

File discovery `-e c`: lancet fd 87 ms, lancet fd --trust-index 27 ms, fd 95 ms

## llvm @ llvmorg-19.1.0 — 146,319 files, 1,575.7 MiB

Index: lancet 7.33 s, 261 MiB peak, 152.0 MiB on disk, no-op sync 348.65 ms · zoekt 96.8 s, 1811 MiB peak, 3704.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 348 | 452 | 91 | 6 | 451 | 855 | 1262 | 77 | ✓ (other tools: zoekt 341 lines) |
| common identifier | 12,703 | 452 | 112 | 31 | 457 | 830 | 1285 | 112 | ✓ (other tools: zoekt 12,056 lines) |
| ignore case | 29,547 | 486 | 118 | 38 | 500 | 888 | — | — | ✓ |
| word | 12,473 | 456 | 114 | 33 | 461 | 869 | — | — | ✓ |
| regex with literal | 923 | 457 | 103 | 21 | 455 | 1089 | — | — | ✓ |
| regex, no literal | 2,991 | 596 | 632 | 569 | 633 | 8591 | — | — | ✓ (other tools: ugrep 2,989 lines) |
| no hit | 0 | 446 | 86 | 2 | 448 | 814 | 1270 | 75 | ✓ |
| count -c | 1,903 | 448 | 111 | 29 | 456 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `dyn_cast<$T>($X)` | 23816 / 23104 | 8581 | 7862 | 8124 | 18382 |
| `if ($C) { $$$B }` | 148502 / 185918 | 23606 | 23415 | 23664 | 19913 |

File discovery `-e cpp`: lancet fd 159 ms, lancet fd --trust-index 42 ms, fd 170 ms

## rust @ 1.83.0 — 49,964 files, 127.4 MiB

Index: lancet 3.58 s, 213 MiB peak, 33.2 MiB on disk, no-op sync 104.72 ms · zoekt 8.91 s, 792 MiB peak, 326.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 187 | 124 | 30 | 2 | 118 | 360 | 144 | 41 | ✓ |
| common identifier | 20,208 | 132 | 46 | 20 | 126 | 305 | 161 | 93 | ✓ (other tools: git grep 20,141, zoekt 20,185 lines) |
| ignore case | 4,314 | 129 | 35 | 7 | 123 | 313 | — | — | ✓ |
| word | 13,955 | 133 | 47 | 19 | 125 | 326 | — | — | ✓ |
| regex with literal | 74,623 | 155 | 134 | 111 | 159 | 428 | — | — | ✓ |
| regex, no literal | 339 | 147 | 145 | 134 | 144 | 371 | — | — | ✓ |
| no hit | 0 | 124 | 30 | 2 | 120 | 311 | 147 | 41 | ✓ |
| count -c | 3,560 | 133 | 44 | 16 | 122 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `$X.unwrap()` | 9546 / 9547 | 2307 | 2281 | 2390 | 4690 |
| `if $C { $$$B }` | 31680 / 54363 | 3533 | 3464 | 3535 | 4886 |

File discovery `-e rs`: lancet fd 56 ms, lancet fd --trust-index 19 ms, fd 57 ms

## kubernetes @ v1.31.0 — 26,232 files, 220.0 MiB

Index: lancet 2.56 s, 210 MiB peak, 39.9 MiB on disk, no-op sync 75.26 ms · zoekt 8.09 s, 1086 MiB peak, 537.0 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 17 | 100 | 20 | 2 | 88 | 196 | 177 | 45 | ✓ |
| common identifier | 23,778 | 113 | 41 | 23 | 98 | 203 | 190 | 119 | ✓ (other tools: ugrep 23,769 lines) |
| ignore case | 4,562 | 111 | 36 | 19 | 98 | 193 | — | — | ✗ auto,trust,no-index (other tools: rg 4,573 lines) |
| word | 23,776 | 112 | 48 | 30 | 104 | 193 | — | — | ✓ (other tools: ugrep 23,767 lines) |
| regex with literal | 5,140 | 110 | 34 | 16 | 99 | 310 | — | — | ✓ |
| regex, no literal | 226 | 130 | 116 | 102 | 117 | 684 | — | — | ✓ |
| no hit | 0 | 102 | 20 | 2 | 88 | 200 | 179 | 40 | ✓ |
| count -c | 3,233 | 112 | 36 | 18 | 92 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `fmt.Errorf($A, $B)` | 11936 / 11936 | 3960 | 3867 | 3939 | 8326 |
| `if $C { $$$B }` | 220028 / 232579 | 7781 | 7737 | 7778 | 9031 |

File discovery `-e go`: lancet fd 42 ms, lancet fd --trust-index 11 ms, fd 53 ms

## vscode @ 1.95.0 — 7,708 files, 113.9 MiB

Index: lancet 0.98 s, 130 MiB peak, 18.2 MiB on disk, no-op sync 27.88 ms · zoekt 4.94 s, 522 MiB peak, 244.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 93 | 40 | 12 | 5 | 34 | 55 | 43 | 41 | ✓ |
| common identifier | 7,543 | 43 | 15 | 9 | 38 | 51 | 48 | 123 | ✓ (other tools: git grep 7,544, zoekt 7,544 lines) |
| ignore case | 21,208 | 49 | 31 | 26 | 49 | 51 | — | — | ✓ |
| word | 7,425 | 47 | 26 | 20 | 47 | 55 | — | — | ✓ |
| regex with literal | 39 | 43 | 12 | 7 | 36 | 268 | — | — | ✓ |
| regex, no literal | 106 | 55 | 49 | 42 | 49 | 122 | — | — | ✓ |
| no hit | 0 | 39 | 8 | 2 | 33 | 51 | 42 | 39 | ✓ |
| count -c | 1,195 | 44 | 13 | 8 | 35 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `this._register($X)` | 7366 / 7366 | 1025 | 984 | 1754 | 3367 |
| `if ($C) { $$$B }` | 51456 / 63042 | 3220 | 3279 | 3300 | 3752 |

File discovery `-e ts`: lancet fd 16 ms, lancet fd --trust-index 4 ms, fd 21 ms

## django @ 5.1 — 6,815 files, 41.9 MiB

Index: lancet 0.54 s, 89 MiB peak, 8.4 MiB on disk, no-op sync 27.86 ms · zoekt 2.26 s, 275 MiB peak, 94.6 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 63 | 37 | 8 | 2 | 27 | 59 | 33 | 34 | ✓ |
| common identifier | 16,981 | 41 | 13 | 7 | 31 | 59 | 39 | 121 | ✓ |
| ignore case | 4,365 | 40 | 12 | 6 | 31 | 56 | — | — | ✓ |
| word | 16,981 | 45 | 21 | 15 | 40 | 58 | — | — | ✓ |
| regex with literal | 13,336 | 45 | 21 | 15 | 37 | 228 | — | — | ✓ |
| regex, no literal | 54 | 48 | 38 | 27 | 38 | 128 | — | — | ✓ |
| no hit | 0 | 36 | 7 | 2 | 27 | 60 | 32 | 37 | ✓ |
| count -c | 685 | 39 | 11 | 5 | 28 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `self.assertEqual($A, $B)` | 16797 / 16797 | 601 | 586 | 598 | 977 |
| `if $C:
    $$$B` | 10012 / 10012 | 786 | 775 | 788 | 995 |

File discovery `-e py`: lancet fd 16 ms, lancet fd --trust-index 4 ms, fd 25 ms

## cpython @ v3.13.0 — 4,882 files, 101.2 MiB

Index: lancet 0.74 s, 131 MiB peak, 13.9 MiB on disk, no-op sync 14.94 ms · zoekt 7.3 s, 493 MiB peak, 226.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 9 | 24 | 6 | 3 | 23 | 42 | 31 | 36 | ✓ (other tools: zoekt 7 lines) |
| common identifier | 7,675 | 26 | 8 | 5 | 25 | 42 | 34 | 57 | ✓ (other tools: zoekt 7,670 lines) |
| ignore case | 51,824 | 37 | 23 | 20 | 39 | 41 | — | — | ✓ |
| word | 7,572 | 25 | 9 | 6 | 26 | 45 | — | — | ✓ |
| regex with literal | 2,933 | 31 | 14 | 11 | 32 | 267 | — | — | ✓ |
| regex, no literal | 561 | 50 | 54 | 49 | 54 | 749 | — | — | ✓ |
| no hit | 0 | 24 | 4 | 1 | 25 | 47 | 31 | 36 | ✓ |
| count -c | 332 | 24 | 7 | 5 | 24 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Py_DECREF($X);` | 7220 / 7220 | 837 | 843 | 851 | 1896 |
| `if ($C) { $$$B }` | 37344 / 43124 | 1596 | 1676 | 1595 | 2016 |

File discovery `-e c`: lancet fd 11 ms, lancet fd --trust-index 3 ms, fd 11 ms

## spring-framework @ v6.1.14 — 10,163 files, 52.9 MiB

Index: lancet 0.93 s, 157 MiB peak, 15.9 MiB on disk, no-op sync 32.89 ms · zoekt 3.8 s, 348 MiB peak, 146.3 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 54 | 39 | 10 | 2 | 34 | 87 | 38 | 36 | ✓ |
| common identifier | 2,600 | 42 | 14 | 6 | 35 | 74 | 41 | 54 | ✓ |
| ignore case | 7,436 | 46 | 17 | 9 | 42 | 74 | — | — | ✓ |
| word | 2,600 | 42 | 19 | 11 | 40 | 80 | — | — | ✓ |
| regex with literal | 62 | 44 | 15 | 7 | 38 | 102 | — | — | ✓ |
| regex, no literal | 54 | 50 | 42 | 36 | 42 | 99 | — | — | ✓ |
| no hit | 0 | 40 | 9 | 1 | 34 | 78 | 38 | 37 | ✓ |
| count -c | 1,024 | 44 | 13 | 6 | 35 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Assert.notNull($A, $B)` | 2596 / 2596 | 339 | 323 | 355 | 1780 |
| `if ($C) { $$$B }` | 18670 / 24480 | 1650 | 1613 | 1642 | 2029 |

File discovery `-e java`: lancet fd 20 ms, lancet fd --trust-index 6 ms, fd 24 ms
