# Benchmark suite — 20261208-2314

Machine: x86_64 Linux-7.0.0-1020-azure-x86_64-with-glibc2.43. Warm cache, median of 5 runs (hyperfine -N).

Tools: lancet `lancet 0.2.18`, ripgrep `ripgrep 16.0.0 (rev 669cb4c755)`, ugrep `ugrep 7.5.0 x86_64-pc-linux-gnu +avx2; -P:pcre2jit; -z:zlib,bzip2,lzma,lz4,zstd,brotli,7z,tar/pax/cpio/zip`, git `git version 2.56.1`, fd `fd 10.5.2`, ast-grep `ast-grep 0.51.3`, zoekt `latest (go install)`, hyperfine `hyperfine 1.19.0`

## linux @ v6.12 — 86,680 files, 1,408.3 MiB

Index: lancet 7.12 s, 325 MiB peak, 172.2 MiB on disk, no-op sync 275.25 ms · zoekt 164.97 s, 1199 MiB peak, 2907.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 38 | 351 | 90 | 28 | 553 | 938 | 413 | 81 | ✓ |
| common identifier | 44,830 | 380 | 187 | 131 | 567 | 942 | 462 | 206 | ✓ |
| ignore case | 26,191 | 404 | 182 | 134 | 593 | 935 | — | — | ✓ |
| word | 11,362 | 367 | 182 | 124 | 564 | 933 | — | — | ✓ |
| regex with literal | 18,377 | 374 | 99 | 53 | 564 | 962 | — | — | ✓ |
| regex, no literal | 9,487 | 589 | 809 | 584 | 809 | 17886 | — | — | ✓ |
| no hit | 0 | 352 | 71 | 2 | 551 | 937 | 402 | 77 | ✓ |
| count -c | 7,023 | 376 | 183 | 124 | 565 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `kmalloc($SZ, $FLAGS)` | 4913 / 4913 | 8622 | 8537 | 8873 | 51602 |
| `if ($C) { $$$B }` | 473077 / 592024 | 55065 | 54920 | 55418 | 59118 |

File discovery `-e c`: lancet fd 97 ms, lancet fd --trust-index 30 ms, fd 111 ms

## llvm @ llvmorg-19.1.0 — 146,319 files, 1,575.7 MiB

Index: lancet 7.31 s, 263 MiB peak, 152.0 MiB on disk, no-op sync 448.62 ms · zoekt 111.04 s, 1772 MiB peak, 3704.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 348 | 602 | 132 | 12 | 858 | 1234 | 1485 | 93 | ✓ (other tools: zoekt 341 lines) |
| common identifier | 12,703 | 608 | 154 | 67 | 865 | 1247 | 1512 | 130 | ✓ (other tools: zoekt 12,056 lines) |
| ignore case | 29,547 | 643 | 192 | 86 | 901 | 1260 | — | — | ✓ |
| word | 12,473 | 612 | 156 | 67 | 871 | 1242 | — | — | ✓ |
| regex with literal | 923 | 606 | 143 | 38 | 854 | 1461 | — | — | ✓ |
| regex, no literal | 2,991 | 756 | 1047 | 696 | 1044 | 11150 | — | — | ✓ (other tools: ugrep 2,989 lines) |
| no hit | 0 | 598 | 124 | 2 | 859 | 1286 | 1520 | 90 | ✓ |
| count -c | 1,903 | 587 | 149 | 63 | 859 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `dyn_cast<$T>($X)` | 23816 / 23104 | 8831 | 8298 | 8526 | 19274 |
| `if ($C) { $$$B }` | 148502 / 185918 | 25045 | 24927 | 24984 | 20923 |

File discovery `-e cpp`: lancet fd 176 ms, lancet fd --trust-index 45 ms, fd 220 ms

## rust @ 1.83.0 — 49,964 files, 127.4 MiB

Index: lancet 3.36 s, 214 MiB peak, 33.2 MiB on disk, no-op sync 127.93 ms · zoekt 10.15 s, 787 MiB peak, 326.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 187 | 177 | 43 | 3 | 191 | 450 | 181 | 50 | ✓ |
| common identifier | 20,208 | 189 | 61 | 31 | 200 | 415 | 199 | 114 | ✓ (other tools: git grep 20,141, zoekt 20,185 lines) |
| ignore case | 4,314 | 183 | 48 | 10 | 198 | 465 | — | — | ✓ |
| word | 13,955 | 187 | 62 | 32 | 201 | 396 | — | — | ✓ |
| regex with literal | 74,623 | 212 | 181 | 147 | 229 | 568 | — | — | ✓ |
| regex, no literal | 339 | 197 | 217 | 181 | 215 | 516 | — | — | ✓ |
| no hit | 0 | 174 | 41 | 2 | 190 | 457 | 181 | 47 | ✓ |
| count -c | 3,560 | 191 | 59 | 28 | 197 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `$X.unwrap()` | 9546 / 9547 | 2332 | 2304 | 2471 | 5075 |
| `if $C { $$$B }` | 31680 / 54363 | 3635 | 3600 | 3667 | 5314 |

File discovery `-e rs`: lancet fd 60 ms, lancet fd --trust-index 20 ms, fd 68 ms

## kubernetes @ v1.31.0 — 26,232 files, 220.0 MiB

Index: lancet 2.43 s, 211 MiB peak, 39.9 MiB on disk, no-op sync 96.89 ms · zoekt 9.01 s, 1148 MiB peak, 537.0 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 17 | 141 | 29 | 3 | 154 | 286 | 174 | 47 | ✓ |
| common identifier | 23,778 | 156 | 59 | 38 | 166 | 281 | 196 | 146 | ✓ (other tools: ugrep 23,769 lines) |
| ignore case | 4,562 | 150 | 51 | 26 | 162 | 307 | — | — | ✗ auto,trust,no-index (other tools: rg 4,573 lines) |
| word | 23,776 | 159 | 69 | 45 | 170 | 272 | — | — | ✓ (other tools: ugrep 23,767 lines) |
| regex with literal | 5,140 | 152 | 45 | 20 | 165 | 393 | — | — | ✓ |
| regex, no literal | 226 | 161 | 183 | 152 | 182 | 843 | — | — | ✓ |
| no hit | 0 | 140 | 28 | 2 | 154 | 307 | 175 | 48 | ✓ |
| count -c | 3,233 | 165 | 53 | 33 | 160 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `fmt.Errorf($A, $B)` | 11936 / 11936 | 4020 | 3888 | 4015 | 8967 |
| `if $C { $$$B }` | 220028 / 232579 | 7928 | 7909 | 7956 | 9776 |

File discovery `-e go`: lancet fd 49 ms, lancet fd --trust-index 12 ms, fd 74 ms

## vscode @ 1.95.0 — 7,708 files, 113.9 MiB

Index: lancet 0.88 s, 131 MiB peak, 18.2 MiB on disk, no-op sync 33.45 ms · zoekt 5.25 s, 564 MiB peak, 244.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 93 | 52 | 18 | 9 | 60 | 72 | 50 | 44 | ✓ |
| common identifier | 7,543 | 57 | 21 | 14 | 64 | 73 | 59 | 141 | ✓ (other tools: git grep 7,544, zoekt 7,544 lines) |
| ignore case | 21,208 | 67 | 40 | 33 | 77 | 74 | — | — | ✓ |
| word | 7,425 | 66 | 33 | 25 | 76 | 79 | — | — | ✓ |
| regex with literal | 39 | 57 | 15 | 8 | 62 | 261 | — | — | ✓ |
| regex, no literal | 106 | 70 | 76 | 63 | 76 | 141 | — | — | ✓ |
| no hit | 0 | 53 | 10 | 2 | 60 | 76 | 50 | 43 | ✓ |
| count -c | 1,195 | 63 | 19 | 12 | 62 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `this._register($X)` | 7366 / 7366 | 993 | 993 | 1827 | 3660 |
| `if ($C) { $$$B }` | 51456 / 63042 | 3401 | 3397 | 3411 | 4137 |

File discovery `-e ts`: lancet fd 19 ms, lancet fd --trust-index 5 ms, fd 32 ms

## django @ 5.1 — 6,815 files, 41.9 MiB

Index: lancet 0.55 s, 89 MiB peak, 8.4 MiB on disk, no-op sync 38.17 ms · zoekt 2.54 s, 283 MiB peak, 94.6 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 63 | 55 | 11 | 3 | 44 | 92 | 41 | 41 | ✓ |
| common identifier | 16,981 | 60 | 18 | 11 | 48 | 93 | 47 | 147 | ✓ |
| ignore case | 4,365 | 59 | 16 | 8 | 47 | 95 | — | — | ✓ |
| word | 16,981 | 64 | 25 | 17 | 51 | 87 | — | — | ✓ |
| regex with literal | 13,336 | 65 | 26 | 19 | 55 | 249 | — | — | ✓ |
| regex, no literal | 54 | 68 | 54 | 34 | 53 | 152 | — | — | ✓ |
| no hit | 0 | 56 | 10 | 2 | 44 | 99 | 40 | 42 | ✓ |
| count -c | 685 | 61 | 15 | 8 | 45 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `self.assertEqual($A, $B)` | 16797 / 16797 | 606 | 588 | 613 | 1042 |
| `if $C:
    $$$B` | 10012 / 10012 | 799 | 782 | 791 | 1088 |

File discovery `-e py`: lancet fd 24 ms, lancet fd --trust-index 4 ms, fd 40 ms

## cpython @ v3.13.0 — 4,882 files, 101.2 MiB

Index: lancet 0.68 s, 131 MiB peak, 13.9 MiB on disk, no-op sync 17.3 ms · zoekt 7.98 s, 490 MiB peak, 226.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 9 | 28 | 9 | 5 | 45 | 53 | 37 | 43 | ✓ (other tools: zoekt 7 lines) |
| common identifier | 7,675 | 31 | 13 | 9 | 46 | 55 | 39 | 64 | ✓ (other tools: zoekt 7,670 lines) |
| ignore case | 51,824 | 40 | 31 | 27 | 61 | 54 | — | — | ✓ |
| word | 7,572 | 31 | 14 | 10 | 47 | 52 | — | — | ✓ |
| regex with literal | 2,933 | 37 | 18 | 14 | 52 | 258 | — | — | ✓ |
| regex, no literal | 561 | 56 | 74 | 64 | 74 | 721 | — | — | ✓ |
| no hit | 0 | 29 | 6 | 2 | 45 | 53 | 34 | 43 | ✓ |
| count -c | 332 | 30 | 12 | 9 | 46 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Py_DECREF($X);` | 7220 / 7220 | 877 | 876 | 898 | 2068 |
| `if ($C) { $$$B }` | 37344 / 43124 | 1741 | 1729 | 1719 | 2172 |

File discovery `-e c`: lancet fd 10 ms, lancet fd --trust-index 3 ms, fd 13 ms

## spring-framework @ v6.1.14 — 10,163 files, 52.9 MiB

Index: lancet 0.94 s, 158 MiB peak, 15.9 MiB on disk, no-op sync 42.15 ms · zoekt 4.16 s, 331 MiB peak, 146.3 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 54 | 57 | 15 | 3 | 53 | 129 | 45 | 42 | ✓ |
| common identifier | 2,600 | 61 | 19 | 9 | 54 | 111 | 49 | 60 | ✓ |
| ignore case | 7,436 | 66 | 23 | 12 | 61 | 105 | — | — | ✓ |
| word | 2,600 | 61 | 26 | 16 | 55 | 103 | — | — | ✓ |
| regex with literal | 62 | 61 | 20 | 9 | 54 | 138 | — | — | ✓ |
| regex, no literal | 54 | 69 | 58 | 47 | 58 | 129 | — | — | ✓ |
| no hit | 0 | 56 | 14 | 2 | 52 | 121 | 44 | 39 | ✓ |
| count -c | 1,024 | 68 | 19 | 9 | 54 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Assert.notNull($A, $B)` | 2596 / 2596 | 350 | 338 | 382 | 1990 |
| `if ($C) { $$$B }` | 18670 / 24480 | 1742 | 1698 | 1733 | 2200 |

File discovery `-e java`: lancet fd 24 ms, lancet fd --trust-index 7 ms, fd 34 ms
