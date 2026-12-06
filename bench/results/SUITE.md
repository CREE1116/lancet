# Benchmark suite — 20261206-2108

Machine: x86_64 Linux-7.0.0-1020-azure-x86_64-with-glibc2.43. Warm cache, median of 5 runs (hyperfine -N).

Tools: lancet `lancet 0.2.12`, ripgrep `ripgrep 16.0.0 (rev 669cb4c755)`, ugrep `ugrep 7.5.0 x86_64-pc-linux-gnu +avx2; -P:pcre2jit; -z:zlib,bzip2,lzma,lz4,zstd,brotli,7z,tar/pax/cpio/zip`, git `git version 2.56.1`, fd `fd 10.5.2`, ast-grep `ast-grep 0.51.3`, zoekt `latest (go install)`, hyperfine `hyperfine 1.19.0`

## linux @ v6.12 — 86,680 files, 1,408.3 MiB

Index: lancet 7.1 s, 327 MiB peak, 171.9 MiB on disk, no-op sync 202.1 ms · zoekt 164.08 s, 1250 MiB peak, 2907.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 38 | 353 | 175 | 28 | 550 | 916 | 436 | 84 | ✓ |
| common identifier | 44,830 | 384 | 275 | 131 | 570 | 950 | 466 | 204 | ✓ |
| ignore case | 26,191 | 406 | 277 | 135 | 598 | 910 | — | — | ✓ |
| word | 11,362 | 370 | 271 | 125 | 561 | 913 | — | — | ✓ |
| regex with literal | 18,377 | 379 | 200 | 54 | 561 | 950 | — | — | ✓ |
| regex, no literal | 9,487 | 594 | 808 | 583 | 804 | 17882 | — | — | ✓ |
| no hit | 0 | 355 | 150 | 2 | 549 | 942 | 427 | 79 | ✓ |
| count -c | 7,023 | 381 | 269 | 123 | 564 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `kmalloc($SZ, $FLAGS)` | 4913 / 4913 | 8796 | 8617 | 9041 | 51664 |
| `if ($C) { $$$B }` | 473077 / 592024 | 55325 | 55343 | 55618 | 59043 |

File discovery `-e c`: lancet fd 96 ms, lancet fd --trust-index 28 ms, fd 111 ms

## llvm @ llvmorg-19.1.0 — 146,319 files, 1,575.7 MiB

Index: lancet 6.83 s, 259 MiB peak, 151.0 MiB on disk, no-op sync 388.66 ms · zoekt 109.25 s, 1880 MiB peak, 3704.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 348 | 601 | 280 | 12 | 850 | 1147 | 1477 | 92 | ✓ (other tools: zoekt 341 lines) |
| common identifier | 12,703 | 608 | 305 | 65 | 855 | 1243 | 1505 | 129 | ✓ (other tools: zoekt 12,056 lines) |
| ignore case | 29,547 | 629 | 312 | 62 | 895 | 1268 | — | — | ✓ |
| word | 12,473 | 604 | 307 | 66 | 860 | 1217 | — | — | ✓ |
| regex with literal | 923 | 599 | 297 | 37 | 841 | 1413 | — | — | ✓ |
| regex, no literal | 2,991 | 751 | 1033 | 687 | 1033 | 11037 | — | — | ✓ (other tools: ugrep 2,989 lines) |
| no hit | 0 | 596 | 276 | 2 | 849 | 1263 | 1506 | 90 | ✓ |
| count -c | 1,903 | 592 | 306 | 63 | 889 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `dyn_cast<$T>($X)` | 23816 / 23104 | 8420 | 8192 | 8534 | 19322 |
| `if ($C) { $$$B }` | 148502 / 185918 | 25078 | 25493 | 24929 | 20983 |

File discovery `-e cpp`: lancet fd 174 ms, lancet fd --trust-index 43 ms, fd 217 ms

## rust @ 1.83.0 — 49,964 files, 127.4 MiB

Index: lancet 3.16 s, 213 MiB peak, 33.0 MiB on disk, no-op sync 114.57 ms · zoekt 10.11 s, 800 MiB peak, 326.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 187 | 176 | 89 | 3 | 185 | 446 | 179 | 47 | ✓ |
| common identifier | 20,208 | 187 | 111 | 31 | 197 | 426 | 200 | 133 | ✓ (other tools: git grep 20,141, zoekt 20,185 lines) |
| ignore case | 4,314 | 181 | 94 | 10 | 196 | 486 | — | — | ✓ |
| word | 13,955 | 189 | 111 | 31 | 200 | 416 | — | — | ✓ |
| regex with literal | 74,623 | 218 | 233 | 147 | 229 | 536 | — | — | ✓ |
| regex, no literal | 339 | 198 | 215 | 180 | 213 | 516 | — | — | ✓ |
| no hit | 0 | 176 | 89 | 2 | 190 | 446 | 234 | 53 | ✓ |
| count -c | 3,560 | 191 | 108 | 28 | 193 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `$X.unwrap()` | 9546 / 9547 | 2415 | 2380 | 2473 | 5081 |
| `if $C { $$$B }` | 31680 / 54363 | 3676 | 3613 | 3668 | 5308 |

File discovery `-e rs`: lancet fd 59 ms, lancet fd --trust-index 20 ms, fd 69 ms

## kubernetes @ v1.31.0 — 26,232 files, 220.0 MiB

Index: lancet 2.17 s, 210 MiB peak, 39.6 MiB on disk, no-op sync 76.89 ms · zoekt 9.12 s, 1078 MiB peak, 537.0 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 17 | 142 | 65 | 3 | 154 | 311 | 176 | 50 | ✓ |
| common identifier | 23,778 | 156 | 98 | 37 | 164 | 277 | 194 | 148 | ✓ (other tools: ugrep 23,769 lines) |
| ignore case | 4,562 | 153 | 89 | 27 | 162 | 292 | — | — | ✓ (other tools: rg 4,568 lines) |
| word | 23,776 | 159 | 105 | 46 | 170 | 312 | — | — | ✓ (other tools: ugrep 23,767 lines) |
| regex with literal | 5,140 | 169 | 82 | 20 | 163 | 396 | — | — | ✓ |
| regex, no literal | 226 | 163 | 181 | 145 | 181 | 849 | — | — | ✓ |
| no hit | 0 | 139 | 65 | 2 | 154 | 293 | 172 | 47 | ✓ |
| count -c | 3,233 | 165 | 92 | 32 | 159 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `fmt.Errorf($A, $B)` | 11936 / 11936 | 4025 | 3963 | 4042 | 9037 |
| `if $C { $$$B }` | 220028 / 232579 | 8025 | 7939 | 8025 | 9718 |

File discovery `-e go`: lancet fd 48 ms, lancet fd --trust-index 12 ms, fd 73 ms

## vscode @ 1.95.0 — 7,708 files, 113.9 MiB

Index: lancet 0.78 s, 130 MiB peak, 18.1 MiB on disk, no-op sync 26.33 ms · zoekt 5.25 s, 568 MiB peak, 244.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 93 | 53 | 30 | 9 | 60 | 75 | 50 | 44 | ✓ |
| common identifier | 7,543 | 59 | 34 | 14 | 64 | 71 | 59 | 137 | ✓ (other tools: git grep 7,544, zoekt 7,544 lines) |
| ignore case | 21,208 | 69 | 54 | 34 | 76 | 74 | — | — | ✓ |
| word | 7,425 | 66 | 45 | 25 | 75 | 75 | — | — | ✓ |
| regex with literal | 39 | 57 | 28 | 8 | 62 | 258 | — | — | ✓ |
| regex, no literal | 106 | 85 | 93 | 78 | 76 | 139 | — | — | ✓ |
| no hit | 0 | 53 | 22 | 2 | 60 | 76 | 50 | 43 | ✓ |
| count -c | 1,195 | 63 | 32 | 12 | 61 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `this._register($X)` | 7366 / 7366 | 1023 | 998 | 1837 | 3621 |
| `if ($C) { $$$B }` | 51456 / 63042 | 3427 | 3384 | 3420 | 4075 |

File discovery `-e ts`: lancet fd 19 ms, lancet fd --trust-index 5 ms, fd 32 ms

## django @ 5.1 — 6,815 files, 41.9 MiB

Index: lancet 0.47 s, 88 MiB peak, 8.2 MiB on disk, no-op sync 26.82 ms · zoekt 2.5 s, 283 MiB peak, 94.6 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 63 | 55 | 26 | 3 | 43 | 96 | 41 | 41 | ✓ |
| common identifier | 16,981 | 59 | 32 | 10 | 47 | 87 | 48 | 139 | ✓ |
| ignore case | 4,365 | 59 | 30 | 8 | 45 | 89 | — | — | ✓ |
| word | 16,981 | 63 | 39 | 17 | 52 | 90 | — | — | ✓ |
| regex with literal | 13,336 | 67 | 49 | 22 | 67 | 240 | — | — | ✓ |
| regex, no literal | 54 | 67 | 54 | 34 | 54 | 152 | — | — | ✓ |
| no hit | 0 | 55 | 25 | 2 | 44 | 94 | 40 | 44 | ✓ |
| count -c | 685 | 60 | 31 | 8 | 44 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `self.assertEqual($A, $B)` | 16797 / 16797 | 607 | 586 | 610 | 1041 |
| `if $C:
    $$$B` | 10012 / 10012 | 796 | 778 | 799 | 1060 |

File discovery `-e py`: lancet fd 21 ms, lancet fd --trust-index 4 ms, fd 39 ms

## cpython @ v3.13.0 — 4,882 files, 101.2 MiB

Index: lancet 0.62 s, 130 MiB peak, 13.9 MiB on disk, no-op sync 15.96 ms · zoekt 8.1 s, 499 MiB peak, 226.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 9 | 30 | 18 | 5 | 44 | 52 | 36 | 43 | ✓ (other tools: zoekt 7 lines) |
| common identifier | 7,675 | 31 | 21 | 9 | 47 | 53 | 39 | 64 | ✓ (other tools: zoekt 7,670 lines) |
| ignore case | 51,824 | 40 | 39 | 27 | 61 | 55 | — | — | ✓ |
| word | 7,572 | 31 | 22 | 10 | 47 | 52 | — | — | ✓ |
| regex with literal | 2,933 | 37 | 26 | 14 | 52 | 253 | — | — | ✓ |
| regex, no literal | 561 | 55 | 74 | 64 | 74 | 728 | — | — | ✓ |
| no hit | 0 | 28 | 14 | 2 | 44 | 52 | 34 | 45 | ✓ |
| count -c | 332 | 30 | 21 | 8 | 45 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Py_DECREF($X);` | 7220 / 7220 | 884 | 888 | 890 | 2045 |
| `if ($C) { $$$B }` | 37344 / 43124 | 1717 | 1782 | 1732 | 2300 |

File discovery `-e c`: lancet fd 12 ms, lancet fd --trust-index 3 ms, fd 14 ms

## spring-framework @ v6.1.14 — 10,163 files, 52.9 MiB

Index: lancet 0.83 s, 157 MiB peak, 15.7 MiB on disk, no-op sync 33.84 ms · zoekt 4.16 s, 331 MiB peak, 146.3 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 54 | 56 | 29 | 3 | 52 | 117 | 45 | 41 | ✓ |
| common identifier | 2,600 | 61 | 35 | 9 | 54 | 106 | 49 | 58 | ✓ |
| ignore case | 7,436 | 66 | 38 | 12 | 61 | 116 | — | — | ✓ |
| word | 2,600 | 62 | 41 | 15 | 55 | 111 | — | — | ✓ |
| regex with literal | 62 | 62 | 35 | 9 | 54 | 152 | — | — | ✓ |
| regex, no literal | 54 | 70 | 57 | 46 | 57 | 125 | — | — | ✓ |
| no hit | 0 | 56 | 28 | 2 | 52 | 129 | 44 | 41 | ✓ |
| count -c | 1,024 | 67 | 35 | 8 | 53 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Assert.notNull($A, $B)` | 2596 / 2596 | 367 | 339 | 385 | 1900 |
| `if ($C) { $$$B }` | 18670 / 24480 | 1738 | 1706 | 1794 | 2203 |

File discovery `-e java`: lancet fd 23 ms, lancet fd --trust-index 7 ms, fd 34 ms
