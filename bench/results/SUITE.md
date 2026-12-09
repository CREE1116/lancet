# Benchmark suite — 20261209-0827

Machine: x86_64 Linux-7.0.0-1020-azure-x86_64-with-glibc2.43. Warm cache, median of 5 runs (hyperfine -N).

Tools: lancet `lancet 0.2.19`, ripgrep `ripgrep 16.0.0 (rev 669cb4c755)`, ugrep `ugrep 7.5.0 x86_64-pc-linux-gnu +avx2; -P:pcre2jit; -z:zlib,bzip2,lzma,lz4,zstd,brotli,7z,tar/pax/cpio/zip`, git `git version 2.56.1`, fd `fd 10.5.2`, ast-grep `ast-grep 0.51.3`, zoekt `latest (go install)`, hyperfine `hyperfine 1.19.0`

## linux @ v6.12 — 86,680 files, 1,408.3 MiB

Index: lancet 7.92 s, 323 MiB peak, 172.2 MiB on disk, no-op sync 192.84 ms · zoekt 146.88 s, 1365 MiB peak, 2907.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 38 | 310 | 64 | 17 | 296 | 738 | 334 | 80 | ✓ |
| common identifier | 44,830 | 323 | 125 | 79 | 321 | 725 | 382 | 187 | ✓ |
| ignore case | 26,191 | 362 | 132 | 88 | 363 | 714 | — | — | ✓ |
| word | 11,362 | 316 | 116 | 84 | 315 | 746 | — | — | ✓ |
| regex with literal | 18,377 | 320 | 79 | 32 | 314 | 753 | — | — | ✓ |
| regex, no literal | 9,487 | 520 | 554 | 521 | 553 | 15204 | — | — | ✓ |
| no hit | 0 | 311 | 50 | 2 | 303 | 740 | 337 | 75 | ✓ |
| count -c | 7,023 | 315 | 116 | 71 | 311 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `kmalloc($SZ, $FLAGS)` | 4913 / 4913 | 9507 | 9409 | 9705 | 54117 |
| `if ($C) { $$$B }` | 473077 / 592024 | 59492 | 58881 | 60440 | 61924 |

File discovery `-e c`: lancet fd 93 ms, lancet fd --trust-index 29 ms, fd 102 ms

## llvm @ llvmorg-19.1.0 — 146,319 files, 1,575.7 MiB

Index: lancet 8.04 s, 264 MiB peak, 152.0 MiB on disk, no-op sync 389.26 ms · zoekt 99.09 s, 2206 MiB peak, 3704.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 348 | 480 | 93 | 8 | 484 | 831 | 1266 | 86 | ✓ (other tools: zoekt 341 lines) |
| common identifier | 12,703 | 488 | 115 | 34 | 487 | 870 | 1282 | 120 | ✓ (other tools: zoekt 12,056 lines) |
| ignore case | 29,547 | 527 | 122 | 41 | 541 | 860 | — | — | ✓ |
| word | 12,473 | 495 | 117 | 36 | 494 | 872 | — | — | ✓ |
| regex with literal | 923 | 497 | 108 | 23 | 496 | 1148 | — | — | ✓ |
| regex, no literal | 2,991 | 636 | 668 | 588 | 667 | 9939 | — | — | ✓ (other tools: ugrep 2,989 lines) |
| no hit | 0 | 488 | 89 | 2 | 486 | 883 | 1273 | 84 | ✓ |
| count -c | 1,903 | 478 | 113 | 31 | 490 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `dyn_cast<$T>($X)` | 23816 / 23104 | 9233 | 8621 | 8820 | 20293 |
| `if ($C) { $$$B }` | 148502 / 185918 | 25954 | 26018 | 26183 | 22192 |

File discovery `-e cpp`: lancet fd 168 ms, lancet fd --trust-index 45 ms, fd 190 ms

## rust @ 1.83.0 — 49,964 files, 127.4 MiB

Index: lancet 3.16 s, 214 MiB peak, 33.2 MiB on disk, no-op sync 115.99 ms · zoekt 9.56 s, 738 MiB peak, 326.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 187 | 135 | 31 | 2 | 127 | 362 | 146 | 44 | ✓ |
| common identifier | 20,208 | 145 | 49 | 21 | 134 | 347 | 161 | 95 | ✓ (other tools: git grep 20,141, zoekt 20,185 lines) |
| ignore case | 4,314 | 141 | 36 | 8 | 134 | 317 | — | — | ✓ |
| word | 13,955 | 148 | 49 | 22 | 136 | 324 | — | — | ✓ |
| regex with literal | 74,623 | 167 | 139 | 115 | 168 | 437 | — | — | ✓ |
| regex, no literal | 339 | 159 | 152 | 140 | 152 | 433 | — | — | ✓ |
| no hit | 0 | 133 | 31 | 2 | 127 | 362 | 146 | 43 | ✓ |
| count -c | 3,560 | 147 | 46 | 18 | 132 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `$X.unwrap()` | 9546 / 9547 | 2683 | 2661 | 2809 | 5331 |
| `if $C { $$$B }` | 31680 / 54363 | 4120 | 4010 | 4100 | 5586 |

File discovery `-e rs`: lancet fd 60 ms, lancet fd --trust-index 20 ms, fd 63 ms

## kubernetes @ v1.31.0 — 26,232 files, 220.0 MiB

Index: lancet 2.27 s, 211 MiB peak, 39.9 MiB on disk, no-op sync 77.63 ms · zoekt 8.42 s, 1031 MiB peak, 537.0 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 17 | 108 | 21 | 2 | 93 | 199 | 166 | 45 | ✓ |
| common identifier | 23,778 | 121 | 43 | 24 | 103 | 206 | 179 | 130 | ✓ (other tools: ugrep 23,769 lines) |
| ignore case | 4,562 | 119 | 39 | 20 | 106 | 218 | — | — | ✗ auto,trust,no-index (other tools: rg 4,572 lines) |
| word | 23,776 | 120 | 50 | 32 | 111 | 209 | — | — | ✓ (other tools: ugrep 23,767 lines) |
| regex with literal | 5,140 | 118 | 36 | 17 | 105 | 332 | — | — | ✓ |
| regex, no literal | 226 | 136 | 122 | 105 | 123 | 713 | — | — | ✓ |
| no hit | 0 | 110 | 22 | 2 | 97 | 209 | 167 | 45 | ✓ |
| count -c | 3,233 | 124 | 39 | 21 | 101 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `fmt.Errorf($A, $B)` | 11936 / 11936 | 4565 | 4413 | 4575 | 9472 |
| `if $C { $$$B }` | 220028 / 232579 | 8977 | 8827 | 8860 | 10169 |

File discovery `-e go`: lancet fd 44 ms, lancet fd --trust-index 12 ms, fd 58 ms

## vscode @ 1.95.0 — 7,708 files, 113.9 MiB

Index: lancet 0.83 s, 130 MiB peak, 18.2 MiB on disk, no-op sync 28.29 ms · zoekt 5.03 s, 517 MiB peak, 244.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 93 | 43 | 13 | 6 | 35 | 51 | 43 | 39 | ✓ |
| common identifier | 7,543 | 46 | 15 | 10 | 38 | 51 | 49 | 126 | ✓ (other tools: git grep 7,544, zoekt 7,544 lines) |
| ignore case | 21,208 | 54 | 33 | 27 | 51 | 53 | — | — | ✓ |
| word | 7,425 | 51 | 27 | 21 | 49 | 52 | — | — | ✓ |
| regex with literal | 39 | 45 | 13 | 8 | 38 | 260 | — | — | ✓ |
| regex, no literal | 106 | 56 | 50 | 43 | 51 | 135 | — | — | ✓ |
| no hit | 0 | 43 | 8 | 2 | 35 | 56 | 43 | 42 | ✓ |
| count -c | 1,195 | 48 | 14 | 8 | 37 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `this._register($X)` | 7366 / 7366 | 1128 | 1113 | 2042 | 3778 |
| `if ($C) { $$$B }` | 51456 / 63042 | 3771 | 3753 | 3737 | 4284 |

File discovery `-e ts`: lancet fd 17 ms, lancet fd --trust-index 5 ms, fd 24 ms

## django @ 5.1 — 6,815 files, 41.9 MiB

Index: lancet 0.49 s, 90 MiB peak, 8.4 MiB on disk, no-op sync 30.57 ms · zoekt 2.35 s, 283 MiB peak, 94.6 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 63 | 41 | 9 | 2 | 29 | 61 | 33 | 40 | ✓ |
| common identifier | 16,981 | 45 | 15 | 8 | 33 | 59 | 40 | 126 | ✓ |
| ignore case | 4,365 | 44 | 13 | 7 | 33 | 56 | — | — | ✓ |
| word | 16,981 | 48 | 22 | 16 | 42 | 58 | — | — | ✓ |
| regex with literal | 13,336 | 49 | 23 | 17 | 40 | 216 | — | — | ✓ |
| regex, no literal | 54 | 53 | 40 | 27 | 40 | 137 | — | — | ✓ |
| no hit | 0 | 41 | 8 | 2 | 29 | 56 | 34 | 39 | ✓ |
| count -c | 685 | 45 | 12 | 6 | 30 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `self.assertEqual($A, $B)` | 16797 / 16797 | 670 | 668 | 686 | 1119 |
| `if $C:
    $$$B` | 10012 / 10012 | 913 | 897 | 900 | 1126 |

File discovery `-e py`: lancet fd 19 ms, lancet fd --trust-index 4 ms, fd 31 ms

## cpython @ v3.13.0 — 4,882 files, 101.2 MiB

Index: lancet 0.66 s, 130 MiB peak, 13.9 MiB on disk, no-op sync 15.49 ms · zoekt 7.92 s, 494 MiB peak, 226.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 9 | 26 | 7 | 4 | 26 | 46 | 34 | 42 | ✓ (other tools: zoekt 7 lines) |
| common identifier | 7,675 | 27 | 9 | 7 | 27 | 41 | 35 | 58 | ✓ (other tools: zoekt 7,670 lines) |
| ignore case | 51,824 | 39 | 26 | 23 | 43 | 45 | — | — | ✓ |
| word | 7,572 | 28 | 10 | 7 | 28 | 42 | — | — | ✓ |
| regex with literal | 2,933 | 33 | 15 | 12 | 33 | 260 | — | — | ✓ |
| regex, no literal | 561 | 51 | 54 | 49 | 54 | 709 | — | — | ✓ |
| no hit | 0 | 25 | 5 | 2 | 25 | 44 | 31 | 39 | ✓ |
| count -c | 332 | 26 | 9 | 6 | 26 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Py_DECREF($X);` | 7220 / 7220 | 936 | 936 | 933 | 2149 |
| `if ($C) { $$$B }` | 37344 / 43124 | 1808 | 1786 | 1794 | 2252 |

File discovery `-e c`: lancet fd 10 ms, lancet fd --trust-index 3 ms, fd 12 ms

## spring-framework @ v6.1.14 — 10,163 files, 52.9 MiB

Index: lancet 0.87 s, 158 MiB peak, 15.9 MiB on disk, no-op sync 34.19 ms · zoekt 4.01 s, 346 MiB peak, 146.3 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 54 | 43 | 11 | 3 | 37 | 74 | 38 | 39 | ✓ |
| common identifier | 2,600 | 47 | 15 | 7 | 38 | 79 | 41 | 57 | ✓ |
| ignore case | 7,436 | 51 | 19 | 11 | 46 | 79 | — | — | ✓ |
| word | 2,600 | 48 | 21 | 13 | 43 | 78 | — | — | ✓ |
| regex with literal | 62 | 48 | 16 | 8 | 41 | 111 | — | — | ✓ |
| regex, no literal | 54 | 56 | 46 | 38 | 45 | 108 | — | — | ✓ |
| no hit | 0 | 43 | 11 | 2 | 37 | 75 | 38 | 39 | ✓ |
| count -c | 1,024 | 55 | 16 | 7 | 39 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Assert.notNull($A, $B)` | 2596 / 2596 | 392 | 373 | 408 | 2007 |
| `if ($C) { $$$B }` | 18670 / 24480 | 1903 | 1868 | 1912 | 2300 |

File discovery `-e java`: lancet fd 22 ms, lancet fd --trust-index 7 ms, fd 27 ms
