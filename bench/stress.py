#!/usr/bin/env python3
"""Every command on the biggest corpora (Linux, LLVM), looking for pathological
cases: a command that takes orders of magnitude longer than its peer tool or
than its siblings (like `refs --rank` did before 0.2.0).

Each case runs once with a timeout and reports wall time and output lines;
where a reference tool answers the same question it runs too. Cases slower
than --flag seconds are marked. No index is used unless the case says so.

Usage: python3 bench/stress.py [--timeout S] [--flag S]
"""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
C = ROOT / "bench" / "corpora"
L = str(ROOT / "target" / "release" / "lancet")
T = ROOT / "bench" / ".cache" / "tools"
RG = shutil.which("rg") or "rg"
FD = str(T / "fd")
SG = str(T / "ast-grep")
LX, LV = str(C / "linux"), str(C / "llvm")
X86 = str(C / "llvm/llvm/lib/Target/X86/X86ISelLowering.cpp")

# (label, lancet args, reference command or None)
CASES = [
    ("rg literal, linux", ["rg", "-c", "spin_lock_irqsave", "--no-index", LX], [RG, "-c", "spin_lock_irqsave", LX]),
    ("rg -i regex, llvm", ["rg", "-il", r"getcontext\(\)", "--no-index", LV], [RG, "-il", r"getcontext\(\)", LV]),
    ("rg -w short, linux", ["rg", "-c", "-w", "if", "--no-index", LX], [RG, "-c", "-w", "if", LX]),
    ("rg literal-free regex, llvm", ["rg", "-c", r"\w+_\d{4}\b", "--no-index", LV], [RG, "-c", r"\w+_\d{4}\b", LV]),
    ("fd -e c, linux", ["fd", "-e", "c", ".", LX], [FD, "-e", "c", ".", LX]),
    ("fd regex, llvm", ["fd", r"^X86.*\.cpp$", LV], [FD, r"^X86.*\.cpp$", LV]),
    ("fd -S +1mi, llvm", ["fd", "-S", "+1mi", ".", LV], [FD, "-S", "+1mi", ".", LV]),
    ("fd --tree -d 2, llvm", ["fd", "--tree", "--dirs", "-d", "2", ".", LV], None),
    ("read whole huge file", ["read", X86], None),
    ("read --symbol, huge file", ["read", X86, "--symbol", "LowerVECTOR_SHUFFLE"], None),
    ("outline huge file", ["outline", X86], None),
    ("outline linux/kernel", ["outline", LX + "/kernel"], None),
    ("outline llvm/lib/IR", ["outline", LV + "/llvm/lib/IR"], None),
    ("refs, linux", ["refs", "kmalloc_array", "--no-index", LX], None),
    ("refs, llvm", ["refs", "getNumOperands", "--no-index", LV + "/llvm/lib"], None),
    ("refs --rank glob, llvm/lib/IR", ["refs", "--rank", "*Inst", "--kind", "class", "--no-index", LV + "/llvm/lib/IR"], None),
    ("ast literal, linux", ["ast", "kfree($X)", "--lang", "c", "--no-index", LX + "/drivers/net"], [SG, "run", "-p", "kfree($X)", "-l", "c", LX + "/drivers/net"]),
    ("ast literal, llvm cpp", ["ast", "$X.getNumOperands()", "--lang", "cpp", "--no-index", LV + "/llvm/lib/IR"], [SG, "run", "-p", "$X.getNumOperands()", "-l", "cpp", LV + "/llvm/lib/IR"]),
    ("ast literal-free, llvm cpp", ["ast", "$A == $A", "--lang", "cpp", "--no-index", LV + "/llvm/lib/IR"], [SG, "run", "-p", "$A == $A", "-l", "cpp", LV + "/llvm/lib/IR"]),
    ("ast $$$ heavy, linux", ["ast", "pr_err($$$A, $B)", "--lang", "c", "--no-index", LX + "/drivers/net"], [SG, "run", "-p", "pr_err($$$A, $B)", "-l", "c", LX + "/drivers/net"]),
    ("ast rewrite preview, llvm", ["ast", "$X.getNumOperands()", "--lang", "cpp", "--rewrite", "$X.numOperands()", "--no-index", LV + "/llvm/lib/IR"], None),
]


def timed(cmd: list[str], timeout: float) -> tuple[float | None, int, int]:
    t = time.perf_counter()
    try:
        p = subprocess.run(cmd, capture_output=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return None, 0, -1
    return time.perf_counter() - t, p.stdout.count(b"\n"), p.returncode


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--timeout", type=float, default=180)
    ap.add_argument("--flag", type=float, default=10)
    args = ap.parse_args()
    print("| Case | lancet s (lines, exit) | reference s (lines) |\n|---|---:|---:|")
    flagged = 0
    for label, largs, ref in CASES:
        s, n, code = timed([L, *largs], args.timeout)
        ls = "TIMEOUT" if s is None else f"{s:.2f} ({n}, {code})"
        rs = ""
        if ref and Path(ref[0]).exists() or (ref and shutil.which(ref[0])):
            r, rn, _ = timed(ref, args.timeout)
            rs = "TIMEOUT" if r is None else f"{r:.2f} ({rn})"
        mark = ""
        if s is None or s > args.flag:
            mark = " ⚠"
            flagged += 1
        print(f"| {label} | {ls}{mark} | {rs} |", flush=True)
    print(f"\n{flagged} case(s) over {args.flag:.0f} s")
    return 0


if __name__ == "__main__":
    sys.exit(main())
