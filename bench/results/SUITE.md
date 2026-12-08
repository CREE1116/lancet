# Benchmark suite — 20261208-2101

Machine: x86_64 Linux-7.0.0-1020-azure-x86_64-with-glibc2.43. Warm cache, median of 5 runs (hyperfine -N).

Tools: lancet `lancet 0.2.16`, ripgrep `ripgrep 16.0.0 (rev 669cb4c755)`, ugrep `ugrep 7.5.0 x86_64-pc-linux-gnu +avx2; -P:pcre2jit; -z:zlib,bzip2,lzma,lz4,zstd,brotli,7z,tar/pax/cpio/zip`, git `git version 2.56.1`, fd `fd 10.5.2`, ast-grep `ast-grep 0.51.3`, zoekt `latest (go install)`, hyperfine `hyperfine 1.19.0`

## linux @ v6.12 — 86,680 files, 1,408.3 MiB

Index: lancet 7.99 s, 323 MiB peak, 172.2 MiB on disk, no-op sync 227.48 ms · zoekt 166.48 s, 1050 MiB peak, 2907.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 38 | 350 | 90 | 29 | 558 | 953 | 410 | 83 | ✓ |
| common identifier | 44,830 | 381 | 192 | 134 | 577 | 938 | 460 | 232 | ✓ |
| ignore case | 26,191 | 406 | 183 | 135 | 597 | 939 | — | — | ✓ |
| word | 11,362 | 367 | 183 | 126 | 563 | 1005 | — | — | ✓ |
| regex with literal | 18,377 | 377 | 103 | 54 | 560 | 995 | — | — | ✓ |
| regex, no literal | 9,487 | 592 | 804 | 580 | 801 | 17612 | — | — | ✓ |
| no hit | 0 | 356 | 70 | 2 | 554 | 971 | 408 | 79 | ✓ |
| count -c | 7,023 | 375 | 186 | 126 | 567 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `kmalloc($SZ, $FLAGS)` | 4913 / 4913 | 8480 | 8469 | 8874 | 51876 |
| `if ($C) { $$$B }` | 473077 / 592024 | 54647 | 54464 | 54843 | 59371 |

File discovery `-e c`: lancet fd 98 ms, lancet fd --trust-index 29 ms, fd 112 ms

## llvm @ llvmorg-19.1.0 — 146,319 files, 1,575.7 MiB

Index: lancet 7.65 s, 264 MiB peak, 152.0 MiB on disk, no-op sync 444.55 ms · zoekt 113.2 s, 2204 MiB peak, 3704.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 348 | 594 | 131 | 13 | 851 | 1232 | 1507 | 90 | ✓ (other tools: zoekt 341 lines) |
| common identifier | 12,703 | 597 | 152 | 67 | 867 | 1241 | 1511 | 129 | ✓ (other tools: zoekt 12,056 lines) |
| ignore case | 29,547 | 624 | 159 | 63 | 894 | 1230 | — | — | ✓ |
| word | 12,473 | 606 | 154 | 68 | 869 | 1257 | — | — | ✓ |
| regex with literal | 923 | 593 | 146 | 37 | 848 | 1482 | — | — | ✓ |
| regex, no literal | 2,991 | 749 | 1037 | 702 | 1042 | 11190 | — | — | ✓ (other tools: ugrep 2,989 lines) |
| no hit | 0 | 589 | 125 | 2 | 849 | 1254 | 1530 | 90 | ✓ |
| count -c | 1,903 | 589 | 153 | 64 | 862 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `dyn_cast<$T>($X)` | 23816 / 23104 | 9008 | 8267 | 8609 | 19304 |
| `if ($C) { $$$B }` | 148502 / 185918 | 25610 | 25078 | 25307 | 21236 |

File discovery `-e cpp`: lancet fd 177 ms, lancet fd --trust-index 46 ms, fd 219 ms

## rust @ 1.83.0 — 49,964 files, 127.4 MiB

Index: lancet 3.31 s, 213 MiB peak, 33.2 MiB on disk, no-op sync 133.75 ms · zoekt 10.57 s, 792 MiB peak, 326.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 187 | 171 | 43 | 3 | 191 | 462 | 178 | 47 | ✓ |
| common identifier | 20,208 | 184 | 62 | 32 | 199 | 428 | 198 | 112 | ✓ (other tools: git grep 20,141, zoekt 20,185 lines) |
| ignore case | 4,314 | 181 | 49 | 10 | 196 | 471 | — | — | ✓ |
| word | 13,955 | 187 | 63 | 32 | 199 | 482 | — | — | ✓ |
| regex with literal | 74,623 | 216 | 182 | 147 | 228 | 522 | — | — | ✓ |
| regex, no literal | 339 | 194 | 211 | 183 | 214 | 521 | — | — | ✓ |
| no hit | 0 | 173 | 42 | 2 | 187 | 478 | 178 | 49 | ✓ |
| count -c | 3,560 | 192 | 60 | 29 | 196 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `$X.unwrap()` | 9546 / 9547 | 2347 | 2347 | 2471 | 5086 |
| `if $C { $$$B }` | 31680 / 54363 | 3645 | 3623 | 3669 | 5326 |

File discovery `-e rs`: lancet fd 60 ms, lancet fd --trust-index 21 ms, fd 72 ms

## kubernetes @ v1.31.0 — 26,232 files, 220.0 MiB

Index: lancet 2.43 s, 210 MiB peak, 39.9 MiB on disk, no-op sync 98.74 ms · zoekt 9.41 s, 1154 MiB peak, 537.0 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 17 | 140 | 29 | 3 | 153 | 299 | 173 | 50 | ✓ |
| common identifier | 23,778 | 158 | 57 | 38 | 166 | 291 | 194 | 142 | ✓ (other tools: ugrep 23,769 lines) |
| ignore case | 4,562 | 150 | 52 | 26 | 164 | 293 | — | — | ✗ auto,trust,no-index (other tools: rg 4,573 lines) |
| word | 23,776 | 159 | 69 | 46 | 171 | 287 | — | — | ✓ (other tools: ugrep 23,767 lines) |
| regex with literal | 5,140 | 152 | 45 | 20 | 165 | 398 | — | — | ✓ |
| regex, no literal | 226 | 167 | 181 | 151 | 182 | 848 | — | — | ✓ |
| no hit | 0 | 140 | 29 | 2 | 153 | 293 | 177 | 48 | ✓ |
| count -c | 3,233 | 158 | 54 | 33 | 160 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `fmt.Errorf($A, $B)` | 11936 / 11936 | 4077 | 3897 | 4026 | 9125 |
| `if $C { $$$B }` | 220028 / 232579 | 8040 | 7973 | 8019 | 9768 |

File discovery `-e go`: lancet fd 49 ms, lancet fd --trust-index 13 ms, fd 74 ms

## vscode @ 1.95.0 — 7,708 files, 113.9 MiB

Index: lancet 0.87 s, 131 MiB peak, 18.2 MiB on disk, no-op sync 33.76 ms · zoekt 5.29 s, 516 MiB peak, 244.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 93 | 53 | 18 | 9 | 61 | 77 | 51 | 44 | ✓ |
| common identifier | 7,543 | 58 | 22 | 14 | 65 | 74 | 59 | 137 | ✓ (other tools: git grep 7,544, zoekt 7,544 lines) |
| ignore case | 21,208 | 70 | 52 | 42 | 98 | 74 | — | — | ✓ |
| word | 7,425 | 63 | 33 | 28 | 75 | 75 | — | — | ✓ |
| regex with literal | 39 | 57 | 17 | 9 | 64 | 264 | — | — | ✓ |
| regex, no literal | 106 | 70 | 77 | 65 | 78 | 145 | — | — | ✓ |
| no hit | 0 | 53 | 11 | 2 | 62 | 85 | 50 | 44 | ✓ |
| count -c | 1,195 | 63 | 20 | 12 | 63 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `this._register($X)` | 7366 / 7366 | 1008 | 980 | 1811 | 3630 |
| `if ($C) { $$$B }` | 51456 / 63042 | 3416 | 3329 | 3331 | 4087 |

File discovery `-e ts`: lancet fd 19 ms, lancet fd --trust-index 5 ms, fd 31 ms

## django @ 5.1 — 6,815 files, 41.9 MiB

Index: lancet 0.54 s, 89 MiB peak, 8.4 MiB on disk, no-op sync 37.1 ms · zoekt 2.53 s, 277 MiB peak, 94.6 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 63 | 55 | 10 | 3 | 43 | 94 | 40 | 40 | ✓ |
| common identifier | 16,981 | 59 | 23 | 13 | 59 | 87 | 50 | 138 | ✓ |
| ignore case | 4,365 | 59 | 15 | 8 | 46 | 87 | — | — | ✓ |
| word | 16,981 | 64 | 25 | 17 | 51 | 89 | — | — | ✓ |
| regex with literal | 13,336 | 65 | 26 | 18 | 55 | 247 | — | — | ✓ |
| regex, no literal | 54 | 69 | 55 | 34 | 53 | 152 | — | — | ✓ |
| no hit | 0 | 55 | 10 | 2 | 43 | 92 | 40 | 41 | ✓ |
| count -c | 685 | 61 | 17 | 8 | 45 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `self.assertEqual($A, $B)` | 16797 / 16797 | 588 | 586 | 611 | 1046 |
| `if $C:
    $$$B` | 10012 / 10012 | 788 | 776 | 794 | 1060 |

File discovery `-e py`: lancet fd 21 ms, lancet fd --trust-index 4 ms, fd 40 ms

## cpython @ v3.13.0 — 4,882 files, 101.2 MiB

Index: lancet 0.68 s, 130 MiB peak, 13.9 MiB on disk, no-op sync 17.08 ms · zoekt 8.25 s, 517 MiB peak, 226.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 9 | 28 | 9 | 5 | 45 | 51 | 36 | 43 | ✓ (other tools: zoekt 7 lines) |
| common identifier | 7,675 | 30 | 14 | 10 | 47 | 55 | 40 | 76 | ✓ (other tools: zoekt 7,670 lines) |
| ignore case | 51,824 | 41 | 31 | 27 | 61 | 55 | — | — | ✓ |
| word | 7,572 | 32 | 14 | 10 | 47 | 55 | — | — | ✓ |
| regex with literal | 2,933 | 37 | 17 | 17 | 64 | 259 | — | — | ✓ |
| regex, no literal | 561 | 56 | 75 | 65 | 74 | 723 | — | — | ✓ |
| no hit | 0 | 28 | 6 | 2 | 46 | 58 | 35 | 44 | ✓ |
| count -c | 332 | 30 | 13 | 9 | 46 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Py_DECREF($X);` | 7220 / 7220 | 860 | 863 | 857 | 2049 |
| `if ($C) { $$$B }` | 37344 / 43124 | 1718 | 1670 | 1667 | 2180 |

File discovery `-e c`: lancet fd 11 ms, lancet fd --trust-index 3 ms, fd 12 ms

## spring-framework @ v6.1.14 — 10,163 files, 52.9 MiB

Index: lancet 0.94 s, 157 MiB peak, 15.9 MiB on disk, no-op sync 42.19 ms · zoekt 4.12 s, 343 MiB peak, 146.3 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 54 | 57 | 14 | 3 | 51 | 119 | 44 | 41 | ✓ |
| common identifier | 2,600 | 60 | 19 | 9 | 54 | 110 | 48 | 58 | ✓ |
| ignore case | 7,436 | 66 | 22 | 11 | 61 | 112 | — | — | ✓ |
| word | 2,600 | 63 | 26 | 15 | 56 | 106 | — | — | ✓ |
| regex with literal | 62 | 62 | 19 | 9 | 54 | 136 | — | — | ✓ |
| regex, no literal | 54 | 69 | 57 | 48 | 57 | 147 | — | — | ✓ |
| no hit | 0 | 57 | 14 | 2 | 52 | 114 | 45 | 40 | ✓ |
| count -c | 1,024 | 66 | 19 | 8 | 54 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Assert.notNull($A, $B)` | 2596 / 2596 | 354 | 338 | 383 | 1906 |
| `if ($C) { $$$B }` | 18670 / 24480 | 1734 | 1734 | 1730 | 2197 |

File discovery `-e java`: lancet fd 24 ms, lancet fd --trust-index 7 ms, fd 35 ms
