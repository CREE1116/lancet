#!/usr/bin/env python3
"""Record the landing page playground: real lancet output on a tiny Rust project.

The page cannot run lancet, so every command it offers is run here, in every state
the demo can be in, and saved to site/assets/playground.json. Re-run after a change
to lancet's output:  python3 scripts/record_playground.py [path/to/lancet]
"""

from __future__ import annotations

import json
import shlex
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LANCET = sys.argv[1] if len(sys.argv) > 1 else str(ROOT / "target" / "release" / "lancet")
OUT = ROOT / "site" / "assets" / "playground.json"

FILES = {
    "src/main.rs": """mod config;
mod net;

fn main() {
    let cfg = config::load("app.conf");
    let limit = net::retry_limit(&cfg);
    println!("{} retries against {}", limit, cfg.host);
}
""",
    "src/config.rs": """pub struct Config {
    pub host: String,
    pub max_retries: Option<u32>,
}

pub fn load(path: &str) -> Config {
    let text = std::fs::read_to_string(path).unwrap();
    let host = text.lines().next().unwrap().to_string();
    Config { host, max_retries: None }
}
""",
    "src/net.rs": """use crate::config::Config;

/// How many times to retry a failed request.
pub fn retry_limit(cfg: &Config) -> u32 {
    let retries = 3;
    cfg.max_retries.unwrap_or(retries)
}
""",
}

# Commands offered in every state; {rev} is the rev of src/net.rs as first read.
COMMON = [
    "lancet fd -e rs",
    "lancet rg -w retries",
    "lancet read src/net.rs",
    "lancet read src/config.rs --symbol load",
    "lancet refs retry_limit",
    "lancet ast '$X.unwrap()' --lang rs",
    "lancet ast '$X.unwrap()' --lang rs --rewrite '$X.expect(\"bad config\")'",
    "lancet outline src",
]
EDIT_A = "lancet edit src/net.rs --old-string 'let retries = 3;' --new-string 'let retries = 5;' --rev {rev} --apply"
EDIT_B = "lancet edit src/net.rs --old-string 'let retries = 3;' --new-string 'let retries = 8;' --rev {rev} --apply"


def run(cwd: Path, cmd: str) -> dict:
    argv = shlex.split(cmd)
    p = subprocess.run([LANCET, *argv[1:]], cwd=cwd, capture_output=True, text=True)
    return {"out": p.stdout + p.stderr, "exit": p.returncode}


def snapshot(cwd: Path) -> dict:
    return {f: (cwd / f).read_text() for f in FILES}


def revs(cwd: Path) -> dict:
    return {f: json.loads(subprocess.check_output([LANCET, "read", f, "--json"], cwd=cwd))["rev"] for f in FILES}


def main() -> int:
    with tempfile.TemporaryDirectory() as d:
        cwd = Path(d)
        for f, text in FILES.items():
            (cwd / f).parent.mkdir(parents=True, exist_ok=True)
            (cwd / f).write_text(text)
        rev = json.loads(subprocess.check_output([LANCET, "read", "src/net.rs", "--json"], cwd=cwd))["rev"]
        cmds = COMMON + [EDIT_A.format(rev=rev), EDIT_B.format(rev=rev)]

        # Before agent A's edit: everything but EDIT_A is read-only, and EDIT_B
        # would apply too, so the page offers it only after EDIT_A.
        before = {"files": snapshot(cwd), "revs": revs(cwd), "outputs": {c: run(cwd, c) for c in COMMON}}
        before["outputs"][cmds[-2]] = run(cwd, cmds[-2])
        assert before["outputs"][cmds[-2]]["exit"] == 0, before["outputs"][cmds[-2]]
        after = {"files": snapshot(cwd), "revs": revs(cwd), "outputs": {c: run(cwd, c) for c in COMMON}}
        after["outputs"][cmds[-1]] = run(cwd, cmds[-1])
        after["outputs"][cmds[-2]] = run(cwd, cmds[-2])
        assert after["outputs"][cmds[-1]]["exit"] == 2, after["outputs"][cmds[-1]]
        assert snapshot(cwd) == after["files"], "a refused edit must write nothing"
        assert not (cwd / ".lancet").exists()

    version = subprocess.check_output([LANCET, "--version"], text=True).strip()
    data = {"version": version, "rev": rev, "common": COMMON, "edit_a": cmds[-2], "edit_b": cmds[-1],
            "states": {"before": before, "after": after}}
    OUT.write_text(json.dumps(data, indent=1, ensure_ascii=False) + "\n")
    print(f"wrote {OUT.relative_to(ROOT)} ({version}, rev {rev})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
