#!/usr/bin/env python3
"""Rewrite the benchmark numbers quoted in the docs from one suite JSON.

Every number the docs quote from the suite sits between markers:

    <!--b:KEY-->9.7×<!--/b-->            (inline)

    <!--b:suite_full-->                  (table: header and separator rows are kept,
    | Corpus | ... |                      data rows are regenerated)
    |---|...|
    | Linux v6.12 (C) | ... |
    <!--/b-->

`*.ko.md` files get Korean formatting (`~`, `배`). bench.yml runs this after
every release benchmark, so the docs always quote the latest CI run.

Usage: python3 bench/publish.py [bench/results/suite-linux.json] [--check]
--check exits 1 if any file would change (nothing is written).
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT = ROOT / "bench" / "results" / "suite-linux.json"
FILES = [
    "README.md", "README.ko.md",
    "docs/benchmarks.md", "docs/benchmarks.ko.md",
    "docs/why-one-tool.md", "docs/why-one-tool.ko.md",
    "docs/how-it-works.md", "docs/how-it-works.ko.md",
    "docs/lancet-design.md", "docs/lancet-design.ko.md",
    "docs/site/en/concepts/benchmarks.md", "docs/site/ko/concepts/benchmarks.md",
    "docs/site/en/guides/ast.md", "docs/site/ko/guides/ast.md",
    "site/index.html", "site/ko/index.html",
]
SITE_JS = "site/assets/site.js"
SITE_LANG = {"TS": "TypeScript", "C/Py": "C / Python"}
LIT = ["rare literal", "common identifier", "ignore case", "word", "regex with literal", "no hit", "count -c"]
LABELS = {
    "linux": ("Linux v6.12", "C"), "llvm": ("LLVM 19.1", "C++"), "rust": ("rust 1.83", "Rust"),
    "kubernetes": ("kubernetes 1.31", "Go"), "vscode": ("VS Code 1.95", "TS"),
    "django": ("Django 5.1", "Python"), "cpython": ("CPython 3.13", "C/Py"),
    "spring-framework": ("Spring 6.1", "Java"),
}


def figures(suite: dict) -> dict:
    cs = suite["corpora"]
    missing = set(LABELS) - set(cs)
    if missing:
        sys.exit(f"publish: suite lacks corpora {sorted(missing)}; docs left unchanged")

    def ms(c, q, tool):
        return next(t for t in cs[c]["text"] if t["query"] == q)["ms"][tool]["median"]

    def sp(c, q, mode):  # speedup over rg
        return ms(c, q, "rg") / ms(c, q, mode)

    def lit(c, mode):
        return [sp(c, q, mode) for q in LIT]

    def ast(c, i):
        a = cs[c]["ast"][i]["ms"]
        return a["ast-grep"]["median"] / a["lancet ast"]["median"]

    def zr(key):
        return [cs[c]["zoekt_index"][key] / cs[c]["lancet_index"][key] for c in LABELS]

    AUTO, TRUST = "lancet rg", "lancet rg --trust-index"
    env = suite["env"]
    f = {
        "date": env.get("date", suite["stamp"]),
        "machine": env.get("label", env["machine"]),
        "files_total": f"{sum(cs[c]['files'] for c in LABELS):,}",
        # (lo, hi, decimals) ranges and (value, decimals) scalars, formatted per language below
        "rare_auto_head": _rng([sp(c, "rare literal", AUTO) for c in ("linux", "llvm")], 0),
        "rare_trust_head": _rng([sp(c, "rare literal", TRUST) for c in ("linux", "llvm")], 0),
        "rare_auto_linux": (sp("linux", "rare literal", AUTO), 1),
        "rare_auto_llvm": (sp("llvm", "rare literal", AUTO), 1),
        "rare_trust_linux": (sp("linux", "rare literal", TRUST), 0),
        "rare_trust_llvm": (sp("llvm", "rare literal", TRUST), 0),
        "nohit_trust_linux": (sp("linux", "no hit", TRUST), 0),
        "nohit_trust_llvm": (sp("llvm", "no hit", TRUST), 0),
        "rare_auto_all": _rng([sp(c, "rare literal", AUTO) for c in LABELS]),
        "rare_trust_all": _rng([sp(c, "rare literal", TRUST) for c in LABELS]),
        "foot_build": _rng(zr("build_s")),
        "foot_size": _rng(zr("size_mib")),
        "foot_ram": _rng(zr("peak_rss_mib")),
        "zoekt_x": _rng([cs[c]["zoekt_index"]["size_mib"] / cs[c]["mib"] for c in LABELS], 1),
        "idx_pct": ("%",) + _rng([100 * cs[c]["lancet_index"]["size_mib"] / cs[c]["mib"] for c in LABELS], 0),
        "noliteral_regex": _rng([sp(c, "regex, no literal", AUTO) for c in LABELS], 2),
        "noliteral_ast": _rng([ast(c, 1) for c in LABELS], 1),
    }
    rows = []
    for c in cs:
        if c not in LABELS:
            continue
        li, zo = cs[c]["lancet_index"], cs[c]["zoekt_index"]
        a, t = lit(c, AUTO), lit(c, TRUST)
        rows.append({
            "name": LABELS[c], "files": f"{cs[c]['files']:,}",
            "li": (_s(li["build_s"]), _mb(li["size_mib"]), _mb(li["peak_rss_mib"])),
            "zo": (_s(zo["build_s"]), _mb(zo["size_mib"]), _mb(zo["peak_rss_mib"])),
            "auto": (min(a), max(a), 1), "trust": (min(t), max(t), 0),
            "ast": (ast(c, 0), 1), "nolit": ((sp(c, "regex, no literal", AUTO), 2), (ast(c, 1), 2)),
        })
    f["_rows"] = rows
    return f


def _rng(vals, dec=None):
    lo, hi = min(vals), max(vals)
    return (lo, hi, dec if dec is not None else (1 if hi < 10 else 0))


def _s(v):
    return f"{v:.1f} s" if v < 10 else f"{v:.0f} s"


def _mb(v):
    return f"{v / 1024:.1f} GB" if v >= 1024 else f"{v:.0f} MB"


def fmt(v, ko: bool) -> str:
    x, dash = ("배", "~") if ko else ("×", "–")
    if isinstance(v, str):
        return v
    if v[0] == "%":
        x, v = "%", v[1:]
    if len(v) == 3:
        lo, hi, d = v
        a, b = f"{lo:.{d}f}", f"{hi:.{d}f}"
        return f"{a}{x}" if a == b else f"{a}{dash}{b}{x}"
    val, d = v
    return f"{val:.{d}f}{x}"


def table(kind: str, f: dict, ko: bool) -> list[str]:
    out = []
    for r in f["_rows"]:
        name = f"{r['name'][0]} ({r['name'][1]})"
        nolit = " / ".join(fmt(v, ko) for v in r["nolit"])
        li, zo = r["li"], r["zo"]
        if kind == "suite_short":
            if r["name"][1] == "C/Py":
                name = f"{r['name'][0]} (C/Python)"
            cells = [name, r["files"], f"{li[0]} · {li[1]} / {zo[0]} · {zo[1]}",
                     f"{fmt(r['auto'], ko)} / {fmt(r['trust'], ko)}", fmt(r["ast"], ko), nolit]
        else:
            cells = [name, r["files"], " · ".join(li), " · ".join(zo),
                     fmt(r["auto"], ko), fmt(r["trust"], ko), fmt(r["ast"], ko)]
            if kind == "suite_full":
                cells.append(nolit)
            elif r["name"][1] == "C/Py":
                cells[0] = f"{r['name'][0]} (C/Python)"
        out.append("| " + " | ".join(cells) + " |")
    return out


MARK = re.compile(r"<!--b:(\w+)-->(.*?)<!--/b-->", re.S)


def render(text: str, f: dict, ko: bool) -> str:
    def repl(m: re.Match) -> str:
        key, body = m.group(1), m.group(2)
        if key.startswith("suite_"):
            lines = body.strip("\n").split("\n")
            head = [ln for ln in lines if ln.startswith("|")][:2]
            return f"<!--b:{key}-->\n\n" + "\n".join(head + table(key, f, ko)) + "\n\n<!--/b-->"
        if key not in f:
            sys.exit(f"publish: unknown key {key!r}")
        return f"<!--b:{key}-->{fmt(f[key], ko)}<!--/b-->"

    return MARK.sub(repl, text)


def site_rows(f: dict) -> str:
    rows = []
    for r in f["_rows"]:
        (al, ah, _), (tl, th, _) = r["auto"], r["trust"]
        lang = SITE_LANG.get(r["name"][1], r["name"][1])
        rows.append(f"    ['{r['name'][0]}', '{lang}', {r['files'].replace(',', '')}, '{r['li'][0]} · {r['li'][1]}', "
                    f"[{al:.1f}, {ah:.1f}], [{tl:.0f}, {th:.0f}], '{fmt(r['ast'], False)}'],")
    return "\n".join(rows)


def main() -> None:
    args = [a for a in sys.argv[1:] if a != "--check"]
    check = "--check" in sys.argv
    src = Path(args[0]) if args else DEFAULT
    f = figures(json.loads(src.read_text(encoding="utf-8")))
    changed = []
    for rel in FILES:
        p = ROOT / rel
        old = p.read_text(encoding="utf-8")
        new = render(old, f, rel.endswith(".ko.md") or "/ko/" in rel)
        if new != old:
            changed.append(rel)
            if not check:
                p.write_text(new, encoding="utf-8")
    js = ROOT / SITE_JS
    old = js.read_text(encoding="utf-8")
    new = re.sub(r"/\*b:site_rows\*/\n.*?\n  /\*/b\*/", lambda m: "/*b:site_rows*/\n" + site_rows(f) + "\n  /*/b*/", old, flags=re.S)
    if new != old:
        changed.append(SITE_JS)
        if not check:
            js.write_text(new, encoding="utf-8")
    print(("would change: " if check else "updated: ") + (", ".join(changed) or "nothing"))
    sys.exit(1 if check and changed else 0)


if __name__ == "__main__":
    main()
