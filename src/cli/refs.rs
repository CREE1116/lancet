//! `lancet refs`: command-line arguments and output.

use super::*;

pub(crate) fn main(args: &[OsString], cli_io: &mut CliIo<'_>) -> u8 {
    let cli = match parse_cli::<RefsCli>(args, cli_io) {
        Ok(c) => c,
        Err(code) => return code,
    };
    run_refs(cli, cli_io)
}

pub(crate) fn run_rank(
    opts: &RefsOptions,
    kinds: &[String],
    json: bool,
    cli_io: &mut CliIo<'_>,
) -> u8 {
    let resp = crate::refs::rank_symbols(opts, kinds);
    if json {
        let _ = serde_json::to_writer(&mut *cli_io.out, &resp)
            .map_err(io::Error::other)
            .and_then(|_| writeln!(cli_io.out));
    } else {
        let w = resp
            .entries
            .iter()
            .map(|e| e.references.to_string().len())
            .max()
            .unwrap_or(1);
        for e in &resp.entries {
            let shared = if e.definitions > 1 {
                format!("  (name shared by {} declarations)", e.definitions)
            } else {
                String::new()
            };
            let _ = writeln!(
                cli_io.out,
                "{:>w$}  {:<9} {}  {}:{}{shared}",
                e.references, e.kind, e.name, e.path, e.line
            );
        }
        if resp.truncated {
            let _ = writeln!(
                cli_io.out,
                "… {} more (raise --limit)",
                resp.total - resp.entries.len()
            );
        }
    }
    let _ = cli_io.out.flush();
    if let Some(err) = &resp.error {
        let _ = writeln!(cli_io.err, "error: {}", err.message);
    }
    for w in &resp.warnings {
        let _ = writeln!(cli_io.err, "[lancet refs] warning: {w}");
    }
    exit(resp.status)
}

#[derive(Parser)]
#[command(
    name = "lancet refs",
    about = "Find symbol definitions and lexical AST references (excluding comments & strings)",
    after_help = "Rank declarations by how often they are used:\n  lancet refs --rank '*Service' --kind class src     # the most used *Service classes\n  lancet refs --rank '*' --kind function --limit 10 ."
)]
pub(crate) struct RefsCli {
    /// Exact identifier / symbol name (with --rank: a glob such as `*Service`)
    symbol: String,
    /// List the declarations whose name matches SYMBOL (a glob), most referenced first
    #[arg(long)]
    rank: bool,
    /// With --rank: only these declaration kinds, as the language names them
    /// (class, interface, struct, enum, trait, function, method; Go: type, function, method)
    #[arg(long = "kind", value_delimiter = ',', requires = "rank")]
    kinds: Vec<String>,
    /// Directories or files to search
    #[arg(default_value = ".", value_name = "PATH")]
    roots: Vec<PathBuf>,
    /// Restrict to one AST language: rs, py, js, ts, tsx, go, c, cpp, zig, java, cs, kt, scala, swift, rb, php, sh, lua, hcl, html, css, json, yaml, toml, sql, proto, nix
    #[arg(short = 'l', long)]
    lang: Option<String>,
    /// Filter by file extension (comma-separated or repeatable)
    #[arg(short = 'e', long = "ext", value_delimiter = ',')]
    exts: Vec<String>,
    /// Restrict search to files matching path glob (repeatable)
    #[arg(long = "path")]
    paths: Vec<String>,
    /// Search non-code files (docs, configs, logs) as well
    #[arg(long)]
    all_files: bool,
    /// Maximum number of references returned (definitions are always shown)
    #[arg(long)]
    limit: Option<usize>,
    /// Leave out tests: test files (tests/, *_test.go, test_*.py, *.spec.ts...) and
    /// in-file tests (Rust #[test] / #[cfg(test)], Python test_*, JS describe/it/test)
    #[arg(long)]
    no_tests: bool,
    /// Rename every definition and reference shown to NEW, in every file at once
    /// (preview; add --apply to write). Comments, strings and the uses refs leaves
    /// out are not changed.
    #[arg(long, value_name = "NEW", conflicts_with_all = ["rank", "limit", "no_tests"])]
    rename_to: Option<String>,
    /// With --rename-to: write the change (all files or none)
    #[arg(long, requires = "rename_to")]
    apply: bool,
    /// With --rename-to: print only the summary, not the diffs
    #[arg(short = 'q', long, requires = "rename_to")]
    quiet: bool,
    /// Ignore the Lancet trigram index
    #[arg(long, hide = true)]
    no_index: bool,
    /// Use the index without checking mtime/size on disk (fastest)
    #[arg(long, conflicts_with = "no_index", hide = true)]
    trust_index: bool,
    /// Custom index directory (default: PATH/.lancet or ancestor)
    #[arg(long, hide = true)]
    index_dir: Option<PathBuf>,
    /// Search hidden files and directories
    #[arg(long)]
    hidden: bool,
    /// Don't respect .gitignore/.ignore files
    #[arg(long)]
    no_ignore: bool,
    /// Worker threads (default: number of CPUs)
    #[arg(short = 'j', long)]
    threads: Option<usize>,
    /// Print machine-readable JSON
    #[arg(long)]
    json: bool,
    /// Print execution statistics to stderr
    #[arg(long, hide = true)]
    stats: bool,
}

pub(crate) fn run_refs(cli: RefsCli, cli_io: &mut CliIo<'_>) -> u8 {
    init_threads(cli.threads);
    let mut opts = RefsOptions::new(&cli.symbol, ".");
    opts.roots = cli.roots;
    opts.lang = cli.lang;
    opts.exts = cli.exts;
    opts.paths = cli.paths;
    opts.all_files = cli.all_files;
    opts.limit = cli.limit;
    opts.no_tests = cli.no_tests;
    opts.walk = WalkOpts {
        hidden: cli.hidden,
        no_ignore: cli.no_ignore,
        threads: cli.threads.unwrap_or(0),
        ..WalkOpts::default()
    };
    opts.index = index_mode(cli.no_index, cli.trust_index);
    opts.index_dir = cli.index_dir;
    if cli.rank {
        return run_rank(&opts, &cli.kinds, cli.json, cli_io);
    }

    let resp = find_refs(&opts);
    if let Some(new) = &cli.rename_to {
        return run_rename(&opts, &resp, new, (cli.apply, cli.quiet), cli.json, cli_io);
    }
    let _ = if cli.json {
        serde_json::to_writer(&mut *cli_io.out, &resp)
            .map_err(io::Error::other)
            .and_then(|_| writeln!(cli_io.out))
    } else {
        print_refs_human(&resp, &mut cli_io.out)
    };
    let _ = cli_io.out.flush();

    for w in &resp.warnings {
        let _ = writeln!(cli_io.err, "[lancet refs] warning: {w}");
    }
    if cli.stats {
        let _ = writeln!(
            cli_io.err,
            "[lancet refs] mode={} defs={} refs={} {}",
            resp.mode,
            resp.definitions.len(),
            resp.total_references,
            serde_json::to_string(&resp.stats).unwrap_or_default()
        );
    }
    exit(resp.status)
}

fn run_rename(
    opts: &RefsOptions,
    resp: &crate::refs::RefsResponse,
    new: &str,
    (apply, quiet): (bool, bool),
    json: bool,
    cli_io: &mut CliIo<'_>,
) -> u8 {
    if let Some(err) = &resp.error {
        let _ = writeln!(cli_io.err, "error: {}", err.message);
        return exit(resp.status);
    }
    if resp.definitions.is_empty() && resp.total_references == 0 {
        let _ = writeln!(
            cli_io.err,
            "error: no definition or use of `{}` found",
            resp.symbol
        );
        return 1;
    }
    let taken = find_refs(&RefsOptions {
        symbol: new.to_string(),
        ..opts.clone()
    });
    let plan = match crate::refs::plan_rename(resp, new, &taken) {
        Ok(p) => p,
        Err(msg) => {
            let _ = writeln!(cli_io.err, "error: {msg}");
            return 2;
        }
    };
    if apply {
        if let Err(e) = crate::change::commit(&plan.changes) {
            let _ = writeln!(cli_io.err, "error: {}", e.message);
            return 2;
        }
    }
    let files = plan.diffs.len();
    if json {
        let _ = serde_json::to_writer(
            &mut *cli_io.out,
            &serde_json::json!({
                "status": "complete", "applied": apply, "plan": plan,
            }),
        )
        .map_err(io::Error::other)
        .and_then(|_| writeln!(cli_io.out));
    } else {
        let what = format!(
            "`{}` -> `{}` at {} site(s) in {files} file(s)",
            plan.symbol, plan.new_name, plan.sites
        );
        if !apply {
            let _ = writeln!(
                cli_io.err,
                "[lancet refs] dry-run, nothing written: rename {what}; re-run with --apply"
            );
        }
        for d in plan.diffs.iter().filter(|_| !quiet) {
            let _ = write!(cli_io.out, "{}", d.diff);
        }
        let _ = cli_io.out.flush();
        if apply {
            let _ = writeln!(cli_io.err, "[lancet refs] renamed {what}");
        }
    }
    for w in resp.warnings.iter().chain(&plan.warnings) {
        let _ = writeln!(cli_io.err, "[lancet refs] warning: {w}");
    }
    if !json {
        let _ = writeln!(
            cli_io.err,
            "[lancet refs] comments, strings and docs are unchanged: `lancet rg -w {}` lists any left",
            plan.symbol
        );
    }
    0
}
