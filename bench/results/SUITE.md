# Benchmark suite — 20261129-0205

Machine: arm64 macOS-27.3-arm64-arm-64bit-Mach-O. Warm cache, median of 5 runs (hyperfine -N).

Tools: lancet `lancet 0.2.0`, ripgrep `ripgrep 16.0.0`, ugrep `ugrep 7.8.5 aarch64-apple-darwin27.0.0 +neon/AArch64; -P:pcre2jit; -z:zlib,bzip2,lzma,lz4,zstd,brotli,7z,tar/pax/cpio/zip`, git `git version 2.53.0`, fd `fd 10.5.2`, ast-grep `ast-grep 0.51.3`, zoekt `latest (go install)`, hyperfine `hyperfine 2.0.0`

## linux @ v6.12 — 86,680 files, 1,408.3 MiB

Index: lancet 4.94 s, 353 MiB peak, 133.6 MiB on disk, no-op sync 161.29 ms · zoekt 123.15 s, 1135 MiB peak, 2907.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 38 | 1336 | 187 | 53 | 1424 | 1107 | 1463 | 62 | ✓ |
| common identifier | 44,826 | 1352 | 246 | 111 | 1419 | 1140 | 1425 | 114 | ✓ (other tools: git grep 44,828 lines) |
| ignore case | 26,188 | 1386 | 225 | 90 | 1459 | 1131 | — | — | ✓ |
| word | 11,360 | 1394 | 253 | 118 | 1476 | 1111 | — | — | ✓ |
| regex with literal | 18,377 | 1407 | 193 | 60 | 1469 | 1122 | — | — | ✓ |
| regex, no literal | 9,487 | 1351 | 1549 | 1437 | 1506 | 10974 | — | — | ✓ |
| no hit | 0 | 1313 | 138 | 4 | 1400 | 1106 | 1417 | 59 | ✓ |
| count -c | 7,021 | 1410 | 250 | 110 | 1386 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `kmalloc($SZ, $FLAGS)` | 4913 / 4913 | 2826 | 2554 | 2754 | 16014 |
| `if ($C) { $$$B }` | 473060 / 592005 | 16987 | 18423 | 17498 | 16718 |

File discovery `-e c`: lancet fd 105 ms, lancet fd --trust-index 42 ms, fd 94 ms

## llvm @ llvmorg-19.1.0 — 146,319 files, 1,575.7 MiB

Index: lancet 6.1 s, 279 MiB peak, 122.0 MiB on disk, no-op sync 348.53 ms · zoekt 76.71 s, 1606 MiB peak, 3704.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 348 | 2579 | 321 | 8 | 2708 | 1977 | 2365 | 65 | ✓ (other tools: zoekt 341 lines) |
| common identifier | 12,703 | 2547 | 383 | 77 | 2687 | 1978 | 2568 | 82 | ✓ (other tools: zoekt 12,056 lines) |
| ignore case | 29,547 | 2462 | 375 | 48 | 2568 | 2200 | — | — | ✓ |
| word | 12,473 | 2385 | 363 | 76 | 2550 | 1945 | — | — | ✓ |
| regex with literal | 923 | 2394 | 358 | 62 | 2558 | 2040 | — | — | ✓ |
| regex, no literal | 2,991 | 2784 | 2453 | 1583 | 1828 | 5059 | — | — | ✓ (other tools: ugrep 2,989 lines) |
| no hit | 0 | 1848 | 232 | 3 | 1921 | 1357 | 1880 | 44 | ✓ |
| count -c | 1,903 | 1758 | 271 | 52 | 1851 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `dyn_cast<$T>($X)` | 23816 / 23104 | 1554 | 1304 | 1839 | 3153 |
| `if ($C) { $$$B }` | 148502 / 185918 | 4557 | 4645 | 4887 | 3926 |

File discovery `-e cpp`: lancet fd 188 ms, lancet fd --trust-index 42 ms, fd 170 ms

## rust @ 1.83.0 — 49,964 files, 127.4 MiB

Index: lancet 1.05 s, 192 MiB peak, 28.8 MiB on disk, no-op sync 76.64 ms · zoekt 4.31 s, 772 MiB peak, 326.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 187 | 582 | 69 | 3 | 619 | 409 | 644 | 37 | ✓ |
| common identifier | 20,208 | 585 | 110 | 44 | 618 | 448 | 612 | 66 | ✓ (other tools: git grep 20,141, zoekt 20,185 lines) |
| ignore case | 4,314 | 580 | 76 | 11 | 621 | 559 | — | — | ✓ |
| word | 13,955 | 586 | 113 | 47 | 623 | 621 | — | — | ✓ |
| regex with literal | 74,623 | 610 | 470 | 411 | 635 | 533 | — | — | ✓ |
| regex, no literal | 339 | 576 | 613 | 568 | 601 | 644 | — | — | ✓ |
| no hit | 0 | 586 | 72 | 3 | 641 | 538 | 656 | 36 | ✓ |
| count -c | 3,560 | 619 | 111 | 45 | 614 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `$X.unwrap()` | 9546 / 9547 | 434 | 412 | 582 | 843 |
| `if $C { $$$B }` | 31680 / 54363 | 946 | 961 | 1040 | 894 |

File discovery `-e rs`: lancet fd 60 ms, lancet fd --trust-index 22 ms, fd 50 ms

## kubernetes @ v1.31.0 — 26,232 files, 220.0 MiB

Index: lancet 0.98 s, 221 MiB peak, 30.1 MiB on disk, no-op sync 78.19 ms · zoekt 4.21 s, 1003 MiB peak, 537.0 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 17 | 402 | 76 | 3 | 417 | 288 | 397 | 37 | ✓ |
| common identifier | 23,778 | 407 | 119 | 49 | 411 | 301 | 391 | 77 | ✓ (other tools: ugrep 23,769 lines) |
| ignore case | 4,562 | 398 | 85 | 12 | 411 | 291 | — | — | ✓ |
| word | 23,776 | 407 | 122 | 51 | 409 | 302 | — | — | ✓ (other tools: ugrep 23,767 lines) |
| regex with literal | 5,140 | 399 | 101 | 27 | 415 | 334 | — | — | ✓ |
| regex, no literal | 226 | 395 | 389 | 318 | 383 | 676 | — | — | ✓ |
| no hit | 0 | 403 | 75 | 2 | 413 | 287 | 401 | 36 | ✓ |
| count -c | 3,233 | 435 | 116 | 46 | 410 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `fmt.Errorf($A, $B)` | 11936 / 11936 | 966 | 830 | 905 | 1724 |
| `if $C { $$$B }` | 220028 / 232579 | 1662 | 1650 | 2341 | 1905 |

File discovery `-e go`: lancet fd 70 ms, lancet fd --trust-index 13 ms, fd 69 ms

## vscode @ 1.95.0 — 7,708 files, 113.9 MiB

Index: lancet 0.41 s, 114 MiB peak, 11.9 MiB on disk, no-op sync 35.95 ms · zoekt 2.34 s, 588 MiB peak, 244.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 93 | 118 | 36 | 4 | 128 | 98 | 108 | 39 | ✓ |
| common identifier | 7,543 | 130 | 61 | 24 | 149 | 145 | 123 | 86 | ✓ (other tools: git grep 7,544, zoekt 7,544 lines) |
| ignore case | 21,208 | 126 | 70 | 39 | 132 | 101 | — | — | ✓ |
| word | 7,425 | 130 | 69 | 36 | 123 | 93 | — | — | ✓ |
| regex with literal | 39 | 128 | 45 | 13 | 132 | 125 | — | — | ✓ |
| regex, no literal | 106 | 126 | 118 | 87 | 118 | 298 | — | — | ✓ |
| no hit | 0 | 126 | 33 | 2 | 133 | 133 | 132 | 37 | ✓ |
| count -c | 1,195 | 143 | 51 | 20 | 130 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `this._register($X)` | 7366 / 7366 | 186 | 156 | 319 | 712 |
| `if ($C) { $$$B }` | 51456 / 63042 | 979 | 827 | 1032 | 622 |

File discovery `-e ts`: lancet fd 35 ms, lancet fd --trust-index 6 ms, fd 34 ms

## django @ 5.1 — 6,815 files, 41.9 MiB

Index: lancet 0.25 s, 74 MiB peak, 6.9 MiB on disk, no-op sync 48.52 ms · zoekt 1.22 s, 284 MiB peak, 94.6 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 63 | 122 | 45 | 3 | 126 | 138 | 104 | 36 | ✓ |
| common identifier | 16,981 | 131 | 50 | 10 | 129 | 101 | 103 | 75 | ✓ |
| ignore case | 4,365 | 126 | 50 | 7 | 127 | 101 | — | — | ✓ |
| word | 16,981 | 125 | 53 | 13 | 123 | 102 | — | — | ✓ |
| regex with literal | 13,336 | 128 | 56 | 14 | 125 | 140 | — | — | ✓ |
| regex, no literal | 54 | 131 | 113 | 66 | 122 | 284 | — | — | ✓ |
| no hit | 0 | 124 | 44 | 2 | 127 | 100 | 107 | 34 | ✓ |
| count -c | 685 | 129 | 54 | 11 | 127 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `self.assertEqual($A, $B)` | 16797 / 16797 | 195 | 162 | 163 | 258 |
| `if $C:
    $$$B` | 10012 / 10012 | 244 | 213 | 272 | 244 |

File discovery `-e py`: lancet fd 43 ms, lancet fd --trust-index 4 ms, fd 44 ms

## cpython @ v3.13.0 — 4,882 files, 101.2 MiB

Index: lancet 0.27 s, 119 MiB peak, 10.3 MiB on disk, no-op sync 13.03 ms · zoekt 3.61 s, 491 MiB peak, 226.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 9 | 61 | 14 | 3 | 62 | 42 | 65 | 35 | ✓ (other tools: zoekt 7 lines) |
| common identifier | 7,675 | 64 | 17 | 7 | 60 | 43 | 66 | 43 | ✓ (other tools: zoekt 7,670 lines) |
| ignore case | 51,824 | 62 | 23 | 14 | 60 | 47 | — | — | ✓ |
| word | 7,572 | 62 | 19 | 8 | 60 | 44 | — | — | ✓ |
| regex with literal | 2,933 | 65 | 21 | 11 | 64 | 76 | — | — | ✓ |
| regex, no literal | 561 | 58 | 87 | 87 | 98 | 579 | — | — | ✓ |
| no hit | 0 | 59 | 13 | 2 | 63 | 41 | 67 | 35 | ✓ |
| count -c | 332 | 64 | 17 | 7 | 62 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Py_DECREF($X);` | 7220 / 7220 | 152 | 138 | 141 | 372 |
| `if ($C) { $$$B }` | 37344 / 43124 | 485 | 453 | 466 | 394 |

File discovery `-e c`: lancet fd 11 ms, lancet fd --trust-index 3 ms, fd 12 ms

## spring-framework @ v6.1.14 — 10,163 files, 52.9 MiB

Index: lancet 0.35 s, 122 MiB peak, 12.2 MiB on disk, no-op sync 46.73 ms · zoekt 1.85 s, 357 MiB peak, 146.3 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 54 | 228 | 45 | 3 | 232 | 130 | 218 | 33 | ✓ |
| common identifier | 2,600 | 229 | 62 | 22 | 231 | 133 | 215 | 42 | ✓ |
| ignore case | 7,436 | 227 | 58 | 16 | 229 | 133 | — | — | ✓ |
| word | 2,600 | 225 | 79 | 35 | 230 | 134 | — | — | ✓ |
| regex with literal | 62 | 227 | 53 | 17 | 228 | 140 | — | — | ✓ |
| regex, no literal | 54 | 228 | 225 | 189 | 229 | 282 | — | — | ✓ |
| no hit | 0 | 231 | 47 | 2 | 232 | 127 | 215 | 33 | ✓ |
| count -c | 1,024 | 242 | 61 | 22 | 228 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Assert.notNull($A, $B)` | 2596 / 2596 | 104 | 59 | 162 | 364 |
| `if ($C) { $$$B }` | 18670 / 24480 | 393 | 341 | 400 | 341 |

File discovery `-e java`: lancet fd 43 ms, lancet fd --trust-index 7 ms, fd 42 ms
