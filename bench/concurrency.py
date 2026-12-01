#!/usr/bin/env python3
"""Many simulated agents working on one directory at once.

No model is involved: each agent is a process that loops through what coding
agents do with files (search, read, edit, search again for what it just wrote)
on a shared copy of a corpus, for a fixed time. Run at several concurrency
levels, for lancet and for the tool chain it replaces:

  lancet     lancet rg / read / edit --rev (auto mode, index built once at start)
  trust      the same with `rg --trust-index` (answers from the index alone)
  baseline   rg for search, a plain read, then a plain write-back (what a
             read -> write tool does without a version check)

Measured per run: operations per second, p50/p99 latency per operation,
the rise in system memory in use during the run (Linux; page cache, so the
shared mmap'd index, counts once) and the largest single tool process's RSS,
edits lost (reported written but missing at the end), edit conflicts
detected, and stale searches (an agent searching for the marker it wrote a
moment ago and not finding it).

The op mix is an assumption, not measured from agent logs: 40% rare-literal
search, 15% common-identifier count, 25% range read, 20% edit. Edits go to a
small hot set of files so agents collide as they would on one feature.

Usage:
  python3 bench/concurrency.py CORPUS... [--agents 1 8 32] [--seconds 20]
      [--modes lancet trust baseline] [--hot 32] [--think-ms 50]
Writes bench/results/concurrency-<stamp>.json and CONCURRENCY.md.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import multiprocessing as mp
import os
import platform
import random
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RESULTS = ROOT / "bench" / "results"
LANCET = os.environ.get("LANCET", str(ROOT / "target" / "release" / "lancet"))
RG = shutil.which("rg") or "rg"
MIX = [("search_rare", 40), ("search_common", 15), ("read", 25), ("edit", 20)]
COMMENT = {".py": "#", ".c": "//", ".h": "//", ".rs": "//", ".go": "//", ".ts": "//", ".js": "//", ".java": "//"}
ANCHOR = "LANCET-SIM-ANCHOR"


def run(cmd: list[str], cwd: Path) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=cwd, capture_output=True, stdin=subprocess.DEVNULL)


# ---------------------------------------------------------------- setup

def prepare(src: Path, work: Path, hot: int, seed: int) -> dict:
    """Copy the corpus, pick search terms and a hot set of files to edit."""
    if work.exists():
        shutil.rmtree(work)
    shutil.copytree(src, work, symlinks=True, ignore=shutil.ignore_patterns(".git", ".lancet"))
    rnd = random.Random(seed)
    files = [p for p in run([RG, "--files", "."], work).stdout.decode().splitlines() if Path(p).suffix in COMMENT]
    files = [f[2:] if f.startswith("./") else f for f in files]
    # identifier -> number of files containing it, from a sample of files
    counts: dict[str, int] = {}
    for f in rnd.sample(files, min(400, len(files))):
        try:
            words = set(re.findall(rb"\b[A-Za-z_][A-Za-z0-9_]{9,}\b", (work / f).read_bytes()))
        except OSError:
            continue
        for w in words:
            counts[w.decode()] = counts.get(w.decode(), 0) + 1
    ranked = sorted(counts, key=counts.get)
    rare = [w for w in ranked if counts[w] == 1][:200]
    common = ranked[-50:]
    hot_files = rnd.sample(files, min(hot, len(files)))
    for f in hot_files:
        p = work / f
        p.write_text(p.read_text(errors="replace") + f"\n{COMMENT[p.suffix]} {ANCHOR}\n")
    sized = [(f, sum(1 for _ in open(work / f, "rb"))) for f in rnd.sample(files, min(300, len(files)))]
    return {"files": len(files), "rare": rare, "common": common, "hot": hot_files,
            "read": [(f, n) for f, n in sized if n > 0]}


# ---------------------------------------------------------------- agents

def agent(idx: int, mode: str, work: str, plan: dict, until: float, think: float, out: str, seed: int) -> None:
    rnd = random.Random(seed + idx)
    cwd = Path(work)
    ops, weights = zip(*MIX)
    log = []
    seq = 0
    search = [LANCET, "rg"] + (["--trust-index"] if mode == "trust" else []) if mode != "baseline" else [RG]

    def timed(op: str, fn) -> None:
        t = time.perf_counter()
        extra = fn() or {}
        log.append({"op": op, "ms": (time.perf_counter() - t) * 1000, **extra})

    while time.time() < until:
        op = rnd.choices(ops, weights)[0]
        if op == "search_rare":
            w = rnd.choice(plan["rare"])
            timed(op, lambda: {"n": len(run(search + ["-n", "-F", w, "."], cwd).stdout)})
        elif op == "search_common":
            w = rnd.choice(plan["common"])
            timed(op, lambda: {"n": len(run(search + ["-c", "-F", w, "."], cwd).stdout)})
        elif op == "read":
            f, n = rnd.choice(plan["read"])
            a = rnd.randint(1, n)
            if mode == "baseline":
                timed(op, lambda: {"n": len(run(["sed", "-n", f"{a},{a + 49}p", f], cwd).stdout)})
            else:
                timed(op, lambda: {"n": len(run([LANCET, "read", f, "--lines", f"{a}:{a + 49}"], cwd).stdout)})
        else:
            f = rnd.choice(plan["hot"])
            seq += 1
            marker = f"simprobe_{idx}_{seq}_{rnd.getrandbits(32):08x}"
            note = f"{COMMENT[Path(f).suffix]} {marker}"
            timed("edit", lambda: edit(mode, cwd, f, note, think))
            # read-your-writes: search for what was just written
            timed("probe", lambda: {"found": f.encode() in run(search + ["-l", "-F", marker, "."], cwd).stdout,
                                    "marker": marker, "file": f})
    import resource
    rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    log.append({"op": "_mem", "ms": 0, "maxrss_kib": rss // 1024 if sys.platform == "darwin" else rss})
    Path(out).write_text(json.dumps(log))


def edit(mode: str, cwd: Path, f: str, note: str, think: float) -> dict:
    anchor = f"{COMMENT[Path(f).suffix]} {ANCHOR}"
    if mode == "baseline":
        text = (cwd / f).read_text(errors="replace")       # read
        time.sleep(think)                                    # the model decides
        (cwd / f).write_text(text.replace(anchor, anchor + "\n" + note, 1))  # write back
        return {"written": True, "conflicts": 0}
    conflicts = 0
    while True:
        r = run([LANCET, "read", f, "--lines", "1:1", "--json"], cwd)
        rev = json.loads(r.stdout)["rev"]
        time.sleep(think)
        e = run([LANCET, "edit", f, "--old-string", anchor, "--new-string", anchor + "\n" + note,
                 "--rev", rev, "--apply", "-q", "--json"], cwd)
        if e.returncode == 0:
            return {"written": True, "conflicts": conflicts}
        if b'"conflict"' in e.stdout and conflicts < 50:
            conflicts += 1
            continue
        return {"written": False, "conflicts": conflicts, "err": e.stdout[-200:].decode(errors="replace")}


def mem_used_kib() -> int | None:
    """MemTotal - MemAvailable: memory in use system-wide, not counting reclaimable
    page cache, so a shared mmap'd index counts once. Linux only."""
    try:
        m = dict(l.split(":", 1) for l in Path("/proc/meminfo").read_text().splitlines())
    except OSError:
        return None
    return int(m["MemTotal"].split()[0]) - int(m["MemAvailable"].split()[0])


# ---------------------------------------------------------------- one run

def one_run(mode: str, n: int, src: Path, seconds: float, hot: int, think: float, seed: int) -> dict:
    work = Path(tempfile.mkdtemp(prefix="lancet-sim-")) / "repo"
    plan = prepare(src, work, hot, seed)
    if mode != "baseline":
        run([LANCET, "index", "."], work)
    outs = [str(work.parent / f"agent{i}.json") for i in range(n)]
    until = time.time() + seconds
    procs = [mp.Process(target=agent, args=(i, mode, str(work), plan, until, think, outs[i], seed)) for i in range(n)]
    base, peak, stop = mem_used_kib(), [0], threading.Event()

    def sample() -> None:
        while not stop.wait(0.05):
            peak[0] = max(peak[0], mem_used_kib() or 0)

    threading.Thread(target=sample, daemon=True).start()
    t0 = time.time()
    for p in procs:
        p.start()
    for p in procs:
        p.join()
    stop.set()
    wall = time.time() - t0
    log = [e for o in outs for e in json.loads(Path(o).read_text())]
    mem = [e["maxrss_kib"] for e in log if e["op"] == "_mem"]
    log = [e for e in log if e["op"] != "_mem"]
    # lost updates: markers reported written but not in the file at the end
    probes = [e for e in log if e["op"] == "probe"]
    edits = [e for e in log if e["op"] == "edit"]
    final = {f: (work / f).read_text(errors="replace") for f in plan["hot"]}
    written = [p for p, e in zip(probes, edits) if e.get("written")]
    lost = sum(1 for p in written if p["marker"] not in final[p["file"]])
    res = {
        "mode": mode, "agents": n, "seconds": round(wall, 2), "files": plan["files"],
        "ops": len([e for e in log if e["op"] != "probe"]),
        "ops_per_s": round(len([e for e in log if e["op"] != "probe"]) / wall, 1),
        "latency_ms": {},
        # largest single tool process, and the sum of each agent's largest: an upper
        # bound on memory in use at once (RSS counts the shared mmap'd index once per process)
        "max_rss_mib": round(max(mem) / 1024, 1),
        "sum_max_rss_mib": round(sum(mem) / 1024, 1),
        # rise in system memory in use during the run (includes the agent processes themselves)
        "mem_used_mib": round((peak[0] - base) / 1024, 1) if base is not None else None,
        "edits_written": len(written),
        "edits_lost": lost,
        "edit_conflicts_retried": sum(e.get("conflicts", 0) for e in edits),
        "edits_failed": sum(1 for e in edits if not e.get("written")),
        # not found right after writing, although the marker is still in the file
        # (a marker overwritten by another agent counts as lost, not stale)
        "stale_searches": sum(1 for p in written if not p["found"] and p["marker"] in final[p["file"]]),
    }
    for op in ("search_rare", "search_common", "read", "edit", "probe"):
        ms = sorted(e["ms"] for e in log if e["op"] == op)
        if ms:
            res["latency_ms"][op] = {"p50": round(statistics.median(ms), 1),
                                     "p99": round(ms[min(len(ms) - 1, int(len(ms) * 0.99))], 1), "n": len(ms)}
    shutil.rmtree(work.parent, ignore_errors=True)
    return res


def summary_md(res: dict) -> str:
    lines = [f"# Concurrency simulation — {res['stamp']}", "",
             f"Machine: {res['env']['machine']}, {res['env']['cpus']} CPUs. "
             f"{res['env']['seconds']} s per run, think time "
             f"{res['env']['think_ms']} ms between read and write, {res['env']['hot']} hot files.", "",
             "| corpus | mode | agents | ops/s | search p50 / p99 ms | read p50 ms | edit p50 / p99 ms | memory used MiB | largest process RSS MiB "
             "| edits | lost | conflicts retried | stale searches |",
             "|---|---|---:|---:|---|---:|---|---:|---:|---:|---:|---:|---:|"]
    for r in res["runs"]:
        L = r["latency_ms"]
        s, rd, ed = L.get("search_rare", {}), L.get("read", {}), L.get("edit", {})
        lines.append(f"| {r['corpus']} ({r['files']:,} files) | {r['mode']} | {r['agents']} | {r['ops_per_s']} | {s.get('p50', '—')} / {s.get('p99', '—')} "
                     f"| {rd.get('p50', '—')} | {ed.get('p50', '—')} / {ed.get('p99', '—')} | {r['mem_used_mib'] if r['mem_used_mib'] is not None else '—'} | {r['max_rss_mib']} "
                     f"| {r['edits_written']} | {r['edits_lost']} | {r['edit_conflicts_retried']} | {r['stale_searches']} |")
    return "\n".join(lines) + "\n"


def corpus_dir(arg: str) -> Path:
    """A directory, or a corpus name from bench/suite.py (cloned at its pinned tag if missing)."""
    if Path(arg).is_dir():
        return Path(arg)
    sys.path.insert(0, str(ROOT / "bench"))
    from suite import CORPORA, CORPORA_DIR  # noqa: E402
    cfg = CORPORA[arg]
    d = CORPORA_DIR / arg
    if not d.is_dir():
        CORPORA_DIR.mkdir(parents=True, exist_ok=True)
        subprocess.run(["git", "clone", "-q", "--depth", "1", "--branch", cfg["tag"], cfg["url"], str(d)], check=True)
    return d


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("corpus", nargs="+", help="directories or bench/suite.py corpus names")
    ap.add_argument("--agents", type=int, nargs="+", default=[1, 8, 32])
    ap.add_argument("--modes", nargs="+", default=["lancet", "trust", "baseline"])
    ap.add_argument("--seconds", type=float, default=20)
    ap.add_argument("--hot", type=int, default=32)
    ap.add_argument("--think-ms", type=float, default=50)
    ap.add_argument("--seed", type=int, default=1)
    a = ap.parse_args()
    res = {"stamp": dt.datetime.now().strftime("%Y%m%d-%H%M"),
           "env": {"machine": f"{platform.machine()} {platform.platform()}", "cpus": os.cpu_count(),
                   "corpora": [Path(c).name for c in a.corpus], "seconds": a.seconds, "think_ms": a.think_ms, "hot": a.hot,
                   "lancet": run([LANCET, "--version"], ROOT).stdout.decode().strip(),
                   "rg": run([RG, "--version"], ROOT).stdout.decode().splitlines()[0], "mix": MIX},
           "runs": []}
    for c in a.corpus:
        src = corpus_dir(c)
        for n in a.agents:
            for mode in a.modes:
                r = one_run(mode, n, src, a.seconds, a.hot, a.think_ms / 1000, a.seed)
                r["corpus"] = src.name
                print(json.dumps(r), flush=True)
                res["runs"].append(r)
    RESULTS.mkdir(parents=True, exist_ok=True)
    (RESULTS / f"concurrency-{res['stamp']}.json").write_text(json.dumps(res, indent=1))
    (RESULTS / "CONCURRENCY.md").write_text(summary_md(res))
    print(summary_md(res))


if __name__ == "__main__":
    main()
