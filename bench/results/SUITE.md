# Benchmark suite — 20261206-1959

Machine: x86_64 Linux-7.0.0-1020-azure-x86_64-with-glibc2.43. Warm cache, median of 5 runs (hyperfine -N).

Tools: lancet `lancet 0.2.11`, ripgrep `ripgrep 16.0.0 (rev 669cb4c755)`, ugrep `ugrep 7.5.0 x86_64-pc-linux-gnu +avx2; -P:pcre2jit; -z:zlib,bzip2,lzma,lz4,zstd,brotli,7z,tar/pax/cpio/zip`, git `git version 2.56.1`, fd `fd 10.5.2`, ast-grep `ast-grep 0.51.3`, zoekt `latest (go install)`, hyperfine `hyperfine 1.19.0`

## linux @ v6.12 — 86,680 files, 1,408.3 MiB

Index: lancet 7.13 s, 327 MiB peak, 171.9 MiB on disk, no-op sync 200.16 ms · zoekt 164.41 s, 998 MiB peak, 2907.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 38 | 352 | 177 | 28 | 556 | 935 | 489 | 82 | ✓ |
| common identifier | 44,830 | 383 | 280 | 136 | 579 | 935 | 457 | 201 | ✓ |
| ignore case | 26,191 | 403 | 283 | 135 | 600 | 904 | — | — | ✓ |
| word | 11,362 | 369 | 275 | 125 | 568 | 916 | — | — | ✓ |
| regex with literal | 18,377 | 376 | 204 | 55 | 566 | 975 | — | — | ✓ |
| regex, no literal | 9,487 | 591 | 803 | 578 | 800 | 17709 | — | — | ✓ |
| no hit | 0 | 352 | 152 | 2 | 551 | 916 | 409 | 76 | ✓ |
| count -c | 7,023 | 378 | 274 | 125 | 566 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `kmalloc($SZ, $FLAGS)` | 4913 / 4913 | 8744 | 8676 | 8874 | 51656 |
| `if ($C) { $$$B }` | 473077 / 592024 | 54859 | 54685 | 55125 | 58970 |

File discovery `-e c`: lancet fd 97 ms, lancet fd --trust-index 29 ms, fd 111 ms

## llvm @ llvmorg-19.1.0 — 146,319 files, 1,575.7 MiB

Index: lancet 6.75 s, 262 MiB peak, 151.0 MiB on disk, no-op sync 386.69 ms · zoekt 111.29 s, 1839 MiB peak, 3704.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 348 | 598 | 284 | 12 | 854 | 1198 | 1478 | 89 | ✓ (other tools: zoekt 341 lines) |
| common identifier | 12,703 | 598 | 311 | 66 | 861 | 1249 | 1508 | 127 | ✓ (other tools: zoekt 12,056 lines) |
| ignore case | 29,547 | 626 | 314 | 64 | 906 | 1226 | — | — | ✓ |
| word | 12,473 | 601 | 313 | 68 | 867 | 1238 | — | — | ✓ |
| regex with literal | 923 | 601 | 300 | 38 | 850 | 1437 | — | — | ✓ |
| regex, no literal | 2,991 | 753 | 1033 | 687 | 1029 | 11082 | — | — | ✓ (other tools: ugrep 2,989 lines) |
| no hit | 0 | 589 | 279 | 2 | 847 | 1186 | 1505 | 86 | ✓ |
| count -c | 1,903 | 593 | 308 | 63 | 856 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `dyn_cast<$T>($X)` | 23816 / 23104 | 8300 | 8119 | 8448 | 19085 |
| `if ($C) { $$$B }` | 148502 / 185918 | 24735 | 25032 | 24784 | 20941 |

File discovery `-e cpp`: lancet fd 177 ms, lancet fd --trust-index 46 ms, fd 212 ms

## rust @ 1.83.0 — 49,964 files, 127.4 MiB

Index: lancet 3.27 s, 213 MiB peak, 33.0 MiB on disk, no-op sync 113.76 ms · zoekt 9.92 s, 763 MiB peak, 326.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 187 | 174 | 90 | 3 | 190 | 457 | 180 | 46 | ✓ |
| common identifier | 20,208 | 187 | 113 | 33 | 201 | 409 | 200 | 127 | ✓ (other tools: git grep 20,141, zoekt 20,185 lines) |
| ignore case | 4,314 | 181 | 95 | 11 | 198 | 466 | — | — | ✓ |
| word | 13,955 | 183 | 113 | 33 | 202 | 457 | — | — | ✓ |
| regex with literal | 74,623 | 217 | 288 | 149 | 230 | 525 | — | — | ✓ |
| regex, no literal | 339 | 197 | 213 | 180 | 214 | 521 | — | — | ✓ |
| no hit | 0 | 174 | 89 | 2 | 190 | 458 | 178 | 47 | ✓ |
| count -c | 3,560 | 189 | 108 | 28 | 193 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `$X.unwrap()` | 9546 / 9547 | 2369 | 2322 | 2546 | 5073 |
| `if $C { $$$B }` | 31680 / 54363 | 3589 | 3621 | 3585 | 5291 |

File discovery `-e rs`: lancet fd 60 ms, lancet fd --trust-index 20 ms, fd 69 ms

## kubernetes @ v1.31.0 — 26,232 files, 220.0 MiB

Index: lancet 2.35 s, 210 MiB peak, 39.6 MiB on disk, no-op sync 77.97 ms · zoekt 9.0 s, 1114 MiB peak, 537.0 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 17 | 139 | 66 | 3 | 155 | 294 | 176 | 47 | ✓ |
| common identifier | 23,778 | 156 | 99 | 39 | 166 | 278 | 194 | 143 | ✓ (other tools: ugrep 23,769 lines) |
| ignore case | 4,562 | 150 | 89 | 26 | 162 | 290 | — | — | ✓ (other tools: rg 4,572 lines) |
| word | 23,776 | 157 | 107 | 46 | 172 | 281 | — | — | ✓ (other tools: ugrep 23,767 lines) |
| regex with literal | 5,140 | 150 | 84 | 21 | 165 | 394 | — | — | ✓ |
| regex, no literal | 226 | 160 | 182 | 149 | 182 | 844 | — | — | ✓ |
| no hit | 0 | 139 | 66 | 2 | 154 | 275 | 173 | 46 | ✓ |
| count -c | 3,233 | 165 | 93 | 33 | 160 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `fmt.Errorf($A, $B)` | 11936 / 11936 | 3957 | 3928 | 3999 | 9026 |
| `if $C { $$$B }` | 220028 / 232579 | 7964 | 7938 | 7932 | 9682 |

File discovery `-e go`: lancet fd 49 ms, lancet fd --trust-index 12 ms, fd 74 ms

## vscode @ 1.95.0 — 7,708 files, 113.9 MiB

Index: lancet 0.95 s, 131 MiB peak, 18.1 MiB on disk, no-op sync 31.67 ms · zoekt 5.14 s, 506 MiB peak, 244.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 93 | 53 | 31 | 9 | 60 | 77 | 50 | 44 | ✓ |
| common identifier | 7,543 | 58 | 36 | 15 | 65 | 70 | 59 | 135 | ✓ (other tools: git grep 7,544, zoekt 7,544 lines) |
| ignore case | 21,208 | 68 | 58 | 35 | 78 | 70 | — | — | ✓ |
| word | 7,425 | 65 | 46 | 26 | 77 | 74 | — | — | ✓ |
| regex with literal | 39 | 56 | 29 | 8 | 63 | 261 | — | — | ✓ |
| regex, no literal | 106 | 69 | 76 | 64 | 76 | 142 | — | — | ✓ |
| no hit | 0 | 52 | 23 | 2 | 60 | 79 | 50 | 43 | ✓ |
| count -c | 1,195 | 63 | 33 | 12 | 62 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `this._register($X)` | 7366 / 7366 | 995 | 973 | 1802 | 3605 |
| `if ($C) { $$$B }` | 51456 / 63042 | 3296 | 3302 | 3332 | 4233 |

File discovery `-e ts`: lancet fd 19 ms, lancet fd --trust-index 5 ms, fd 32 ms

## django @ 5.1 — 6,815 files, 41.9 MiB

Index: lancet 0.51 s, 89 MiB peak, 8.2 MiB on disk, no-op sync 26.37 ms · zoekt 2.48 s, 283 MiB peak, 94.6 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 63 | 56 | 24 | 3 | 43 | 85 | 40 | 40 | ✓ |
| common identifier | 16,981 | 58 | 33 | 11 | 48 | 87 | 47 | 132 | ✓ |
| ignore case | 4,365 | 59 | 29 | 8 | 46 | 93 | — | — | ✓ |
| word | 16,981 | 62 | 39 | 17 | 52 | 84 | — | — | ✓ |
| regex with literal | 13,336 | 65 | 41 | 19 | 56 | 244 | — | — | ✓ |
| regex, no literal | 54 | 67 | 54 | 34 | 54 | 152 | — | — | ✓ |
| no hit | 0 | 54 | 24 | 2 | 43 | 90 | 40 | 40 | ✓ |
| count -c | 685 | 60 | 30 | 8 | 45 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `self.assertEqual($A, $B)` | 16797 / 16797 | 613 | 585 | 615 | 1060 |
| `if $C:
    $$$B` | 10012 / 10012 | 783 | 773 | 791 | 1057 |

File discovery `-e py`: lancet fd 21 ms, lancet fd --trust-index 4 ms, fd 39 ms

## cpython @ v3.13.0 — 4,882 files, 101.2 MiB

Index: lancet 0.64 s, 130 MiB peak, 13.9 MiB on disk, no-op sync 16.08 ms · zoekt 8.46 s, 514 MiB peak, 226.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 9 | 28 | 17 | 5 | 45 | 51 | 36 | 42 | ✓ (other tools: zoekt 7 lines) |
| common identifier | 7,675 | 30 | 22 | 10 | 47 | 54 | 38 | 74 | ✓ (other tools: zoekt 7,670 lines) |
| ignore case | 51,824 | 41 | 42 | 29 | 65 | 53 | — | — | ✓ |
| word | 7,572 | 31 | 23 | 10 | 48 | 54 | — | — | ✓ |
| regex with literal | 2,933 | 36 | 26 | 14 | 51 | 252 | — | — | ✓ |
| regex, no literal | 561 | 56 | 73 | 63 | 74 | 724 | — | — | ✓ |
| no hit | 0 | 28 | 13 | 2 | 45 | 51 | 35 | 41 | ✓ |
| count -c | 332 | 30 | 21 | 8 | 46 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Py_DECREF($X);` | 7220 / 7220 | 877 | 876 | 886 | 2028 |
| `if ($C) { $$$B }` | 37344 / 43124 | 1718 | 1775 | 1706 | 2164 |

File discovery `-e c`: lancet fd 11 ms, lancet fd --trust-index 3 ms, fd 12 ms

## spring-framework @ v6.1.14 — 10,163 files, 52.9 MiB

Index: lancet 0.89 s, 157 MiB peak, 15.7 MiB on disk, no-op sync 33.3 ms · zoekt 4.06 s, 332 MiB peak, 146.3 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 54 | 56 | 29 | 3 | 52 | 122 | 44 | 40 | ✓ |
| common identifier | 2,600 | 61 | 34 | 9 | 54 | 112 | 49 | 58 | ✓ |
| ignore case | 7,436 | 66 | 39 | 12 | 62 | 112 | — | — | ✓ |
| word | 2,600 | 63 | 42 | 15 | 56 | 97 | — | — | ✓ |
| regex with literal | 62 | 62 | 35 | 8 | 54 | 136 | — | — | ✓ |
| regex, no literal | 54 | 68 | 56 | 46 | 56 | 131 | — | — | ✓ |
| no hit | 0 | 56 | 29 | 2 | 52 | 124 | 44 | 38 | ✓ |
| count -c | 1,024 | 66 | 35 | 8 | 53 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Assert.notNull($A, $B)` | 2596 / 2596 | 360 | 335 | 381 | 1896 |
| `if ($C) { $$$B }` | 18670 / 24480 | 1713 | 1686 | 1715 | 2201 |

File discovery `-e java`: lancet fd 23 ms, lancet fd --trust-index 7 ms, fd 34 ms
