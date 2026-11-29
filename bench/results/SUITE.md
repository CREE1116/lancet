# Benchmark suite — 0.2.2+perf (Linux 20261129-1618, rest 20261129-1635)

Machine: arm64 macOS-27.3-arm64-arm-64bit-Mach-O. Warm cache, median of 5 runs (hyperfine -N).

Tools: lancet `lancet 0.2.2`, ripgrep `ripgrep 16.0.0`, ugrep `ugrep 7.8.5 aarch64-apple-darwin27.0.0 +neon/AArch64; -P:pcre2jit; -z:zlib,bzip2,lzma,lz4,zstd,brotli,7z,tar/pax/cpio/zip`, git `git version 2.53.0`, fd `fd 10.5.2`, ast-grep `ast-grep 0.51.3`, zoekt `latest (go install)`, hyperfine `hyperfine 2.0.0`

## linux @ v6.12 — 86,680 files, 1,408.3 MiB

Index: lancet 3.29 s, 406 MiB peak, 171.9 MiB on disk, no-op sync 123.45 ms · zoekt 80.79 s, 1206 MiB peak, 2907.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 38 | 982 | 101 | 8 | 976 | 725 | 1140 | 43 | ✓ |
| common identifier | 44,826 | 1001 | 179 | 88 | 977 | 788 | 1115 | 124 | ✓ (other tools: git grep 44,828 lines) |
| ignore case | 26,188 | 987 | 164 | 73 | 965 | 777 | — | — | ✓ |
| word | 11,360 | 978 | 181 | 92 | 972 | 747 | — | — | ✓ |
| regex with literal | 18,377 | 998 | 137 | 44 | 979 | 768 | — | — | ✓ |
| regex, no literal | 9,487 | 949 | 949 | 954 | 946 | 7116 | — | — | ✓ |
| no hit | 0 | 987 | 96 | 2 | 984 | 859 | 1099 | 41 | ✓ |
| count -c | 7,021 | 1077 | 178 | 86 | 984 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `kmalloc($SZ, $FLAGS)` | 4913 / 4913 | 1561 | 1373 | 1890 | 8431 |
| `if ($C) { $$$B }` | 473060 / 592005 | 11300 | 10602 | 10297 | 10269 |

File discovery `-e c`: lancet fd 77 ms, lancet fd --trust-index 18 ms, fd 77 ms

## llvm @ llvmorg-19.1.0 — 146,319 files, 1,575.7 MiB

Index: lancet 4.29 s, 323 MiB peak, 151.0 MiB on disk, no-op sync 277.5 ms · zoekt 54.08 s, 1214 MiB peak, 3704.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 348 | 1975 | 223 | 6 | 1868 | 1316 | 2008 | 44 | ✓ (other tools: zoekt 341 lines) |
| common identifier | 12,703 | 1904 | 265 | 54 | 1975 | 1485 | 2068 | 58 | ✓ (other tools: zoekt 12,056 lines) |
| ignore case | 29,547 | 1987 | 248 | 37 | 1956 | 1349 | — | — | ✓ |
| word | 12,473 | 1917 | 257 | 54 | 1980 | 1349 | — | — | ✓ |
| regex with literal | 923 | 1956 | 241 | 29 | 1943 | 1408 | — | — | ✓ |
| regex, no literal | 2,991 | 1904 | 1875 | 1841 | 1904 | 5201 | — | — | ✓ (other tools: ugrep 2,989 lines) |
| no hit | 0 | 1984 | 224 | 2 | 1991 | 1367 | 2092 | 42 | ✓ |
| count -c | 1,903 | 2023 | 259 | 49 | 1858 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `dyn_cast<$T>($X)` | 23816 / 23104 | 1528 | 1455 | 1603 | 3450 |
| `if ($C) { $$$B }` | 148502 / 185918 | 4450 | 4854 | 4406 | 3691 |

File discovery `-e cpp`: lancet fd 177 ms, lancet fd --trust-index 31 ms, fd 186 ms

## rust @ 1.83.0 — 49,964 files, 127.4 MiB

Index: lancet 1.15 s, 261 MiB peak, 33.0 MiB on disk, no-op sync 82.12 ms · zoekt 4.38 s, 774 MiB peak, 326.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 187 | 631 | 69 | 3 | 639 | 400 | 720 | 35 | ✓ |
| common identifier | 20,208 | 652 | 113 | 49 | 599 | 440 | 667 | 61 | ✓ (other tools: git grep 20,141, zoekt 20,185 lines) |
| ignore case | 4,314 | 609 | 74 | 11 | 601 | 408 | — | — | ✓ |
| word | 13,955 | 609 | 109 | 47 | 591 | 434 | — | — | ✓ |
| regex with literal | 74,623 | 635 | 467 | 412 | 596 | 515 | — | — | ✓ |
| regex, no literal | 339 | 604 | 586 | 586 | 594 | 628 | — | — | ✓ |
| no hit | 0 | 605 | 61 | 2 | 592 | 398 | 678 | 35 | ✓ |
| count -c | 3,560 | 640 | 108 | 47 | 605 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `$X.unwrap()` | 9546 / 9547 | 396 | 368 | 566 | 997 |
| `if $C { $$$B }` | 31680 / 54363 | 918 | 886 | 862 | 927 |

File discovery `-e rs`: lancet fd 50 ms, lancet fd --trust-index 13 ms, fd 54 ms

## kubernetes @ v1.31.0 — 26,232 files, 220.0 MiB

Index: lancet 0.88 s, 291 MiB peak, 39.6 MiB on disk, no-op sync 80.66 ms · zoekt 4.04 s, 1009 MiB peak, 537.0 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 17 | 418 | 74 | 3 | 414 | 286 | 420 | 36 | ✓ |
| common identifier | 23,778 | 424 | 120 | 52 | 406 | 300 | 412 | 76 | ✓ (other tools: ugrep 23,769 lines) |
| ignore case | 4,562 | 418 | 83 | 12 | 416 | 288 | — | — | ✓ |
| word | 23,776 | 419 | 123 | 54 | 414 | 304 | — | — | ✓ (other tools: ugrep 23,767 lines) |
| regex with literal | 5,140 | 420 | 94 | 23 | 418 | 332 | — | — | ✓ |
| regex, no literal | 226 | 416 | 404 | 356 | 399 | 706 | — | — | ✓ |
| no hit | 0 | 415 | 74 | 2 | 413 | 285 | 400 | 36 | ✓ |
| count -c | 3,233 | 461 | 121 | 51 | 413 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `fmt.Errorf($A, $B)` | 11936 / 11936 | 840 | 897 | 969 | 2044 |
| `if $C { $$$B }` | 220028 / 232579 | 1802 | 1691 | 1648 | 1664 |

File discovery `-e go`: lancet fd 74 ms, lancet fd --trust-index 8 ms, fd 77 ms

## vscode @ 1.95.0 — 7,708 files, 113.9 MiB

Index: lancet 0.32 s, 175 MiB peak, 18.1 MiB on disk, no-op sync 39.29 ms · zoekt 2.23 s, 552 MiB peak, 244.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 93 | 134 | 37 | 4 | 132 | 97 | 127 | 35 | ✓ |
| common identifier | 7,543 | 138 | 52 | 22 | 135 | 96 | 127 | 84 | ✓ (other tools: git grep 7,544, zoekt 7,544 lines) |
| ignore case | 21,208 | 135 | 73 | 41 | 128 | 95 | — | — | ✓ |
| word | 7,425 | 134 | 56 | 23 | 127 | 96 | — | — | ✓ |
| regex with literal | 39 | 135 | 46 | 13 | 133 | 118 | — | — | ✓ |
| regex, no literal | 106 | 131 | 127 | 100 | 127 | 259 | — | — | ✓ |
| no hit | 0 | 134 | 36 | 2 | 127 | 92 | 131 | 34 | ✓ |
| count -c | 1,195 | 146 | 54 | 22 | 131 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `this._register($X)` | 7366 / 7366 | 187 | 212 | 312 | 643 |
| `if ($C) { $$$B }` | 51456 / 63042 | 630 | 750 | 632 | 598 |

File discovery `-e ts`: lancet fd 34 ms, lancet fd --trust-index 4 ms, fd 36 ms

## django @ 5.1 — 6,815 files, 41.9 MiB

Index: lancet 0.22 s, 128 MiB peak, 8.2 MiB on disk, no-op sync 47.67 ms · zoekt 1.09 s, 290 MiB peak, 94.6 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 63 | 129 | 46 | 3 | 131 | 100 | 111 | 33 | ✓ |
| common identifier | 16,981 | 133 | 54 | 10 | 127 | 98 | 105 | 74 | ✓ |
| ignore case | 4,365 | 131 | 52 | 8 | 130 | 104 | — | — | ✓ |
| word | 16,981 | 130 | 54 | 12 | 128 | 103 | — | — | ✓ |
| regex with literal | 13,336 | 131 | 57 | 13 | 123 | 136 | — | — | ✓ |
| regex, no literal | 54 | 131 | 127 | 71 | 126 | 258 | — | — | ✓ |
| no hit | 0 | 132 | 46 | 2 | 130 | 101 | 110 | 33 | ✓ |
| count -c | 685 | 139 | 55 | 10 | 133 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `self.assertEqual($A, $B)` | 16797 / 16797 | 168 | 133 | 190 | 247 |
| `if $C:
    $$$B` | 10012 / 10012 | 253 | 254 | 257 | 216 |

File discovery `-e py`: lancet fd 46 ms, lancet fd --trust-index 3 ms, fd 46 ms

## cpython @ v3.13.0 — 4,882 files, 101.2 MiB

Index: lancet 0.23 s, 177 MiB peak, 13.9 MiB on disk, no-op sync 13.35 ms · zoekt 3.53 s, 507 MiB peak, 226.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 9 | 63 | 13 | 3 | 62 | 44 | 68 | 34 | ✓ (other tools: zoekt 7 lines) |
| common identifier | 7,675 | 61 | 16 | 6 | 63 | 44 | 66 | 42 | ✓ (other tools: zoekt 7,670 lines) |
| ignore case | 51,824 | 63 | 23 | 13 | 60 | 47 | — | — | ✓ |
| word | 7,572 | 65 | 17 | 7 | 63 | 43 | — | — | ✓ |
| regex with literal | 2,933 | 65 | 18 | 8 | 62 | 75 | — | — | ✓ |
| regex, no literal | 561 | 61 | 59 | 50 | 58 | 569 | — | — | ✓ |
| no hit | 0 | 63 | 12 | 2 | 62 | 42 | 68 | 34 | ✓ |
| count -c | 332 | 67 | 16 | 6 | 63 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Py_DECREF($X);` | 7220 / 7220 | 144 | 137 | 168 | 386 |
| `if ($C) { $$$B }` | 37344 / 43124 | 434 | 437 | 480 | 351 |

File discovery `-e c`: lancet fd 10 ms, lancet fd --trust-index 3 ms, fd 11 ms

## spring-framework @ v6.1.14 — 10,163 files, 52.9 MiB

Index: lancet 0.33 s, 198 MiB peak, 15.7 MiB on disk, no-op sync 42.2 ms · zoekt 1.95 s, 396 MiB peak, 146.3 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 54 | 214 | 41 | 3 | 214 | 131 | 210 | 34 | ✓ |
| common identifier | 2,600 | 213 | 58 | 21 | 211 | 134 | 205 | 42 | ✓ |
| ignore case | 7,436 | 210 | 53 | 17 | 214 | 133 | — | — | ✓ |
| word | 2,600 | 218 | 72 | 36 | 214 | 134 | — | — | ✓ |
| regex with literal | 62 | 218 | 51 | 15 | 196 | 145 | — | — | ✓ |
| regex, no literal | 54 | 216 | 208 | 191 | 218 | 296 | — | — | ✓ |
| no hit | 0 | 226 | 42 | 2 | 219 | 128 | 186 | 43 | ✓ |
| count -c | 1,024 | 239 | 60 | 23 | 230 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Assert.notNull($A, $B)` | 2596 / 2596 | 99 | 72 | 159 | 297 |
| `if ($C) { $$$B }` | 18670 / 24480 | 344 | 393 | 341 | 383 |

File discovery `-e java`: lancet fd 41 ms, lancet fd --trust-index 5 ms, fd 43 ms
