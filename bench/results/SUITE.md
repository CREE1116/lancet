# Benchmark suite — 20261208-1918

Machine: x86_64 Linux-7.0.0-1020-azure-x86_64-with-glibc2.43. Warm cache, median of 5 runs (hyperfine -N).

Tools: lancet `lancet 0.2.15`, ripgrep `ripgrep 16.0.0 (rev 669cb4c755)`, ugrep `ugrep 7.5.0 x86_64-pc-linux-gnu +avx2; -P:pcre2jit; -z:zlib,bzip2,lzma,lz4,zstd,brotli,7z,tar/pax/cpio/zip`, git `git version 2.56.1`, fd `fd 10.5.2`, ast-grep `ast-grep 0.51.3`, zoekt `latest (go install)`, hyperfine `hyperfine 1.19.0`

## linux @ v6.12 — 86,680 files, 1,408.3 MiB

Index: lancet 7.75 s, 326 MiB peak, 172.2 MiB on disk, no-op sync 232.5 ms · zoekt 165.56 s, 1252 MiB peak, 2907.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 38 | 353 | 88 | 28 | 551 | 957 | 463 | 81 | ✓ |
| common identifier | 44,830 | 379 | 188 | 131 | 568 | 923 | 480 | 224 | ✓ |
| ignore case | 26,191 | 406 | 183 | 135 | 603 | 959 | — | — | ✓ |
| word | 11,362 | 367 | 184 | 124 | 565 | 964 | — | — | ✓ |
| regex with literal | 18,377 | 376 | 100 | 55 | 563 | 956 | — | — | ✓ |
| regex, no literal | 9,487 | 591 | 806 | 586 | 805 | 17647 | — | — | ✓ |
| no hit | 0 | 350 | 69 | 2 | 553 | 929 | 405 | 75 | ✓ |
| count -c | 7,023 | 382 | 198 | 124 | 565 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `kmalloc($SZ, $FLAGS)` | 4913 / 4913 | 8776 | 8819 | 9077 | 51767 |
| `if ($C) { $$$B }` | 473077 / 592024 | 56130 | 55512 | 55867 | 59163 |

File discovery `-e c`: lancet fd 97 ms, lancet fd --trust-index 29 ms, fd 111 ms

## llvm @ llvmorg-19.1.0 — 146,319 files, 1,575.7 MiB

Index: lancet 7.57 s, 263 MiB peak, 152.0 MiB on disk, no-op sync 451.6 ms · zoekt 111.41 s, 1815 MiB peak, 3704.9 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 348 | 600 | 128 | 12 | 853 | 1284 | 1486 | 88 | ✓ (other tools: zoekt 341 lines) |
| common identifier | 12,703 | 605 | 150 | 65 | 856 | 1224 | 1512 | 157 | ✓ (other tools: zoekt 12,056 lines) |
| ignore case | 29,547 | 629 | 156 | 63 | 892 | 1185 | — | — | ✓ |
| word | 12,473 | 604 | 154 | 67 | 867 | 1217 | — | — | ✓ |
| regex with literal | 923 | 601 | 142 | 39 | 847 | 1390 | — | — | ✓ |
| regex, no literal | 2,991 | 750 | 1037 | 693 | 1037 | 11243 | — | — | ✓ (other tools: ugrep 2,989 lines) |
| no hit | 0 | 593 | 124 | 2 | 852 | 1231 | 1518 | 87 | ✓ |
| count -c | 1,903 | 569 | 147 | 62 | 848 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `dyn_cast<$T>($X)` | 23816 / 23104 | 8916 | 8365 | 8614 | 19139 |
| `if ($C) { $$$B }` | 148502 / 185918 | 25086 | 24961 | 25181 | 20967 |

File discovery `-e cpp`: lancet fd 176 ms, lancet fd --trust-index 46 ms, fd 219 ms

## rust @ 1.83.0 — 49,964 files, 127.4 MiB

Index: lancet 3.3 s, 213 MiB peak, 33.2 MiB on disk, no-op sync 125.12 ms · zoekt 9.97 s, 784 MiB peak, 326.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 187 | 172 | 43 | 3 | 190 | 450 | 179 | 47 | ✓ |
| common identifier | 20,208 | 187 | 62 | 32 | 201 | 411 | 198 | 111 | ✓ (other tools: git grep 20,141, zoekt 20,185 lines) |
| ignore case | 4,314 | 181 | 48 | 11 | 199 | 462 | — | — | ✓ |
| word | 13,955 | 189 | 62 | 32 | 202 | 434 | — | — | ✓ |
| regex with literal | 74,623 | 212 | 181 | 147 | 231 | 540 | — | — | ✓ |
| regex, no literal | 339 | 196 | 215 | 182 | 215 | 518 | — | — | ✓ |
| no hit | 0 | 175 | 42 | 2 | 190 | 412 | 178 | 45 | ✓ |
| count -c | 3,560 | 186 | 57 | 27 | 197 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `$X.unwrap()` | 9546 / 9547 | 2414 | 2355 | 2465 | 5060 |
| `if $C { $$$B }` | 31680 / 54363 | 3706 | 3590 | 3650 | 5301 |

File discovery `-e rs`: lancet fd 60 ms, lancet fd --trust-index 20 ms, fd 69 ms

## kubernetes @ v1.31.0 — 26,232 files, 220.0 MiB

Index: lancet 2.53 s, 211 MiB peak, 39.9 MiB on disk, no-op sync 95.5 ms · zoekt 9.0 s, 1076 MiB peak, 537.0 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 17 | 141 | 29 | 3 | 155 | 294 | 174 | 48 | ✓ |
| common identifier | 23,778 | 156 | 56 | 37 | 163 | 290 | 197 | 154 | ✓ (other tools: ugrep 23,769 lines) |
| ignore case | 4,562 | 152 | 52 | 26 | 163 | 305 | — | — | ✗ auto,trust,no-index (other tools: rg 4,573 lines) |
| word | 23,776 | 158 | 70 | 45 | 173 | 271 | — | — | ✓ (other tools: ugrep 23,767 lines) |
| regex with literal | 5,140 | 151 | 45 | 20 | 164 | 394 | — | — | ✓ |
| regex, no literal | 226 | 161 | 182 | 148 | 184 | 846 | — | — | ✓ |
| no hit | 0 | 139 | 28 | 2 | 155 | 317 | 173 | 53 | ✓ |
| count -c | 3,233 | 164 | 53 | 34 | 162 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `fmt.Errorf($A, $B)` | 11936 / 11936 | 4112 | 3941 | 4120 | 8932 |
| `if $C { $$$B }` | 220028 / 232579 | 7981 | 8068 | 8026 | 9730 |

File discovery `-e go`: lancet fd 49 ms, lancet fd --trust-index 12 ms, fd 74 ms

## vscode @ 1.95.0 — 7,708 files, 113.9 MiB

Index: lancet 0.85 s, 130 MiB peak, 18.2 MiB on disk, no-op sync 33.57 ms · zoekt 5.19 s, 525 MiB peak, 244.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 93 | 53 | 18 | 10 | 61 | 71 | 50 | 43 | ✓ |
| common identifier | 7,543 | 58 | 21 | 14 | 65 | 71 | 60 | 138 | ✓ (other tools: git grep 7,544, zoekt 7,544 lines) |
| ignore case | 21,208 | 68 | 40 | 37 | 77 | 72 | — | — | ✓ |
| word | 7,425 | 67 | 33 | 26 | 75 | 73 | — | — | ✓ |
| regex with literal | 39 | 57 | 17 | 9 | 63 | 263 | — | — | ✓ |
| regex, no literal | 106 | 70 | 77 | 65 | 78 | 141 | — | — | ✓ |
| no hit | 0 | 54 | 10 | 2 | 61 | 84 | 49 | 42 | ✓ |
| count -c | 1,195 | 63 | 20 | 13 | 63 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `this._register($X)` | 7366 / 7366 | 1000 | 993 | 1870 | 3611 |
| `if ($C) { $$$B }` | 51456 / 63042 | 3380 | 3331 | 3430 | 4099 |

File discovery `-e ts`: lancet fd 20 ms, lancet fd --trust-index 5 ms, fd 31 ms

## django @ 5.1 — 6,815 files, 41.9 MiB

Index: lancet 0.54 s, 89 MiB peak, 8.4 MiB on disk, no-op sync 37.36 ms · zoekt 2.5 s, 266 MiB peak, 94.6 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 63 | 55 | 10 | 3 | 43 | 90 | 41 | 40 | ✓ |
| common identifier | 16,981 | 59 | 18 | 10 | 47 | 86 | 48 | 137 | ✓ |
| ignore case | 4,365 | 58 | 16 | 8 | 47 | 88 | — | — | ✓ |
| word | 16,981 | 63 | 25 | 17 | 52 | 92 | — | — | ✓ |
| regex with literal | 13,336 | 64 | 27 | 19 | 55 | 238 | — | — | ✓ |
| regex, no literal | 54 | 67 | 54 | 34 | 54 | 141 | — | — | ✓ |
| no hit | 0 | 55 | 10 | 2 | 43 | 99 | 40 | 40 | ✓ |
| count -c | 685 | 60 | 15 | 8 | 45 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `self.assertEqual($A, $B)` | 16797 / 16797 | 605 | 595 | 614 | 1046 |
| `if $C:
    $$$B` | 10012 / 10012 | 901 | 787 | 800 | 1064 |

File discovery `-e py`: lancet fd 21 ms, lancet fd --trust-index 4 ms, fd 40 ms

## cpython @ v3.13.0 — 4,882 files, 101.2 MiB

Index: lancet 0.69 s, 129 MiB peak, 13.9 MiB on disk, no-op sync 18.41 ms · zoekt 8.11 s, 499 MiB peak, 226.8 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 9 | 28 | 9 | 5 | 44 | 60 | 35 | 44 | ✓ (other tools: zoekt 7 lines) |
| common identifier | 7,675 | 31 | 13 | 9 | 46 | 56 | 39 | 66 | ✓ (other tools: zoekt 7,670 lines) |
| ignore case | 51,824 | 41 | 30 | 27 | 61 | 57 | — | — | ✓ |
| word | 7,572 | 31 | 14 | 10 | 47 | 55 | — | — | ✓ |
| regex with literal | 2,933 | 36 | 19 | 15 | 52 | 250 | — | — | ✓ |
| regex, no literal | 561 | 57 | 74 | 64 | 75 | 722 | — | — | ✓ |
| no hit | 0 | 29 | 6 | 2 | 45 | 54 | 34 | 42 | ✓ |
| count -c | 332 | 31 | 13 | 9 | 45 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Py_DECREF($X);` | 7220 / 7220 | 905 | 914 | 908 | 2057 |
| `if ($C) { $$$B }` | 37344 / 43124 | 1746 | 1841 | 1742 | 2171 |

File discovery `-e c`: lancet fd 11 ms, lancet fd --trust-index 3 ms, fd 13 ms

## spring-framework @ v6.1.14 — 10,163 files, 52.9 MiB

Index: lancet 0.93 s, 157 MiB peak, 15.9 MiB on disk, no-op sync 42.06 ms · zoekt 4.11 s, 332 MiB peak, 146.3 MiB

| query | lines | rg | lancet rg | lancet rg --trust-index | lancet rg --no-index | ugrep | git grep | zoekt | = rg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| rare literal | 54 | 56 | 14 | 3 | 52 | 124 | 44 | 39 | ✓ |
| common identifier | 2,600 | 60 | 19 | 8 | 54 | 114 | 48 | 58 | ✓ |
| ignore case | 7,436 | 65 | 24 | 12 | 61 | 100 | — | — | ✓ |
| word | 2,600 | 63 | 26 | 15 | 55 | 110 | — | — | ✓ |
| regex with literal | 62 | 61 | 20 | 9 | 54 | 143 | — | — | ✓ |
| regex, no literal | 54 | 69 | 57 | 47 | 57 | 127 | — | — | ✓ |
| no hit | 0 | 56 | 14 | 2 | 52 | 130 | 44 | 40 | ✓ |
| count -c | 1,024 | 78 | 23 | 10 | 66 | — | — | — | ✓ |

| AST | lancet / ast-grep matches | lancet ast | --trust-index | --no-index | ast-grep |
|---|---|---:|---:|---:|---:|
| `Assert.notNull($A, $B)` | 2596 / 2596 | 352 | 338 | 386 | 1903 |
| `if ($C) { $$$B }` | 18670 / 24480 | 1736 | 1705 | 1733 | 2206 |

File discovery `-e java`: lancet fd 24 ms, lancet fd --trust-index 7 ms, fd 34 ms
