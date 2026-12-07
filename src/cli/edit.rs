//! `lancet edit`: command-line arguments and output.

use super::*;

pub(crate) fn main(args: &[OsString], cli_io: &mut CliIo<'_>) -> u8 {
    let cli = match parse_cli::<EditCli>(args, cli_io) {
        Ok(c) => c,
        Err(code) => return code,
    };
    run_edit(cli, cli_io)
}

#[derive(Parser)]
#[command(
    name = "lancet edit",
    about = "Replace, delete, or insert lines addressed like `lancet read`, or exact text with --old-string (dry-run diff unless --apply)",
    group(ArgGroup::new("target").required(true).args(["lines", "symbol", "find", "edits"])),
    group(ArgGroup::new("op").args(["with", "with_file", "delete", "insert_before", "insert_after"]).conflicts_with("edits"))
)]
pub(crate) struct EditCli {
    /// File to edit (plain-text files; documents and archives are read-only).
    /// Optional with --edits when every hunk names its own "path"
    path: Option<PathBuf>,
    /// 1-based line range, as in `lancet read` (`10:50`, `42`, `100:`)
    #[arg(short = 'l', long)]
    lines: Option<String>,
    /// The lines of an AST symbol, exactly as `lancet read --symbol` shows them
    /// (doc comments and attributes above it included: replace them too, or they go)
    #[arg(short = 's', long)]
    symbol: Option<String>,
    /// Exact TEXT to change (not whole lines; may span lines). Refused unless it
    /// occurs exactly once, or pass --replace-all to change every occurrence
    #[arg(
        short = 'f',
        long = "old-string",
        visible_alias = "find",
        allow_hyphen_values = true
    )]
    find: Option<String>,
    /// With --old-string: change every occurrence instead of requiring exactly one
    #[arg(long = "replace-all", visible_alias = "all", requires = "find")]
    all: bool,
    /// With --old-string: require exactly N occurrences and change all of them
    #[arg(long, value_name = "N", requires = "find")]
    expected_replacements: Option<usize>,
    /// Replace the addressed lines (or the --old-string text) with TEXT
    #[arg(
        long = "new-string",
        visible_alias = "with",
        allow_hyphen_values = true
    )]
    with: Option<String>,
    /// Replace the addressed lines with the contents of FILE (`-` reads stdin)
    #[arg(long)]
    with_file: Option<PathBuf>,
    /// Delete the addressed lines
    #[arg(long)]
    delete: bool,
    /// Insert TEXT before the addressed lines
    #[arg(long, allow_hyphen_values = true)]
    insert_before: Option<String>,
    /// Insert TEXT after the addressed lines
    #[arg(long, allow_hyphen_values = true)]
    insert_after: Option<String>,
    /// Several hunks in one atomic call, from a JSON file (`-` reads stdin). Hunks may
    /// name their file (`"path"`, with that file's `"rev"`) to change several files at once:
    /// `[{"lines": "10:12", "with": "…"}, {"symbol": "f", "delete": true}]`.
    /// All hunks use the original file's line numbers.
    #[arg(long)]
    edits: Option<PathBuf>,
    /// Refuse unless the file's content revision equals REV (from read/ast/edit JSON)
    #[arg(long)]
    rev: Option<String>,
    /// Write the change atomically (default: print a dry-run diff)
    #[arg(long)]
    apply: bool,
    /// Write even if the edit adds Tree-sitter syntax errors
    #[arg(long)]
    allow_syntax_errors: bool,
    /// Print machine-readable JSON
    #[arg(long)]
    json: bool,
    /// Omit unified diffs and print only the compact summary (and new rev)
    #[arg(short = 'q', long)]
    quiet: bool,
}

pub(crate) fn run_edit(cli: EditCli, cli_io: &mut CliIo<'_>) -> u8 {
    if let Some(f) = &cli.edits {
        let files = match read_text_arg(f, cli_io)
            .map_err(|e| format!("cannot read {}: {e}", f.display()))
            .and_then(|j| {
                crate::edit_cmd::parse_file_hunks(&j, cli.path.as_deref(), cli.rev.as_deref())
            }) {
            Ok(fs) => fs,
            Err(msg) => return cli_invalid(cli.json, &msg, cli_io),
        };
        let unguarded: Vec<String> = files
            .iter()
            .filter(|f| {
                f.rev.is_none()
                    && f.hunks
                        .iter()
                        .any(|h| matches!(h.target, Target::Lines(..)))
            })
            .map(|f| f.path.display().to_string())
            .collect();
        if let ([one], Some(p)) = (files.as_slice(), &cli.path) {
            if one.path == *p {
                // Every hunk is for PATH: the single-file edit, same output as before.
                let mut opts = EditOptions::multi(p.clone(), one.hunks.clone());
                opts.rev = one.rev.clone();
                opts.apply = cli.apply;
                opts.allow_syntax_errors = cli.allow_syntax_errors;
                let resp = edit_file(&opts);
                let applied = resp.applied;
                let code = report_edit(resp, cli.json, cli.quiet, cli_io);
                warn_unguarded(applied && !cli.json, &unguarded, cli_io);
                return code;
            }
        }
        let resp = crate::edit_cmd::edit_files(&files, cli.apply, cli.allow_syntax_errors);
        let applied = resp.applied;
        let code = report_multi_edit(resp, cli.json, cli.quiet, cli_io);
        warn_unguarded(applied && !cli.json, &unguarded, cli_io);
        return code;
    }
    let Some(path) = cli.path.clone() else {
        return cli_invalid(
            cli.json,
            "give the file to edit (or --edits with a \"path\" in every hunk)",
            cli_io,
        );
    };
    let target = match (&cli.lines, cli.symbol, cli.find) {
        (Some(l), _, _) => match parse_line_spec(l) {
            Ok((a, b)) => Target::Lines(a, b),
            Err(msg) => return cli_invalid(cli.json, &msg, cli_io),
        },
        (None, Some(s), _) => Target::Symbol(s),
        (None, None, Some(text)) => Target::Find {
            text,
            all: cli.all,
            count: cli.expected_replacements,
        },
        (None, None, None) => unreachable!("clap requires --lines, --symbol, --find or --edits"),
    };
    let op = if cli.delete {
        Op::Delete
    } else if let Some(t) = cli.with {
        Op::Replace(t)
    } else if let Some(f) = cli.with_file {
        match read_text_arg(&f, cli_io) {
            Ok(t) => Op::Replace(t),
            Err(e) => {
                return cli_invalid(
                    cli.json,
                    &format!("cannot read {}: {e}", f.display()),
                    cli_io,
                )
            }
        }
    } else if let Some(t) = cli.insert_before {
        Op::InsertBefore(t)
    } else if let Some(t) = cli.insert_after {
        Op::InsertAfter(t)
    } else {
        return cli_invalid(
            cli.json,
            "give one of --new-string, --with-file, --delete, --insert-before, --insert-after (or --edits)",
            cli_io,
        );
    };

    let unguarded = match (&target, &cli.rev) {
        (Target::Lines(..), None) => vec![path.display().to_string()],
        _ => Vec::new(),
    };
    let mut opts = EditOptions::new(path, target, op);
    opts.rev = cli.rev;
    opts.apply = cli.apply;
    opts.allow_syntax_errors = cli.allow_syntax_errors;
    let resp = edit_file(&opts);
    let applied = resp.applied;
    let code = report_edit(resp, cli.json, cli.quiet, cli_io);
    warn_unguarded(applied && !cli.json, &unguarded, cli_io);
    code
}

/// Line numbers come from an earlier `read`; without `--rev` nothing checked
/// that the file is still the one they were read from.
fn warn_unguarded(applied: bool, paths: &[String], cli_io: &mut CliIo<'_>) {
    if !applied || paths.is_empty() {
        return;
    }
    let _ = writeln!(
        cli_io.err,
        "[lancet edit] warning: edited {} by line numbers without --rev, so nothing checked the lines were still the ones you read (check the diff); pass --rev from `read` to refuse instead",
        paths.join(", ")
    );
}

pub(crate) fn report_multi_edit(
    mut resp: crate::edit_cmd::MultiEditResponse,
    json: bool,
    quiet: bool,
    cli_io: &mut CliIo<'_>,
) -> u8 {
    if json {
        if quiet {
            for f in &mut resp.files {
                f.diff.clear();
            }
        }
        let _ = serde_json::to_writer(&mut *cli_io.out, &resp)
            .map_err(io::Error::other)
            .and_then(|_| writeln!(cli_io.out));
    } else if let Some(err) = &resp.error {
        // Refused: nothing was written, so no diffs (not even of the files that passed).
        let _ = writeln!(cli_io.err, "error: {}", err.message);
    } else if resp.status == Status::Empty {
        let _ = writeln!(cli_io.err, "[lancet edit] no change");
    } else {
        let mut note = if resp.applied {
            format!(
                "[lancet edit] {}: {} file(s) (pass each file's new rev to its next edit)\n",
                resp.mode,
                resp.files.len()
            )
        } else {
            format!(
                "[lancet edit] dry-run, nothing written: {} file(s) — re-run with --apply (a hunk's \"rev\" refuses the write if that file changes first)\n",
                resp.files.len()
            )
        };
        for f in &resp.files {
            let (r, a) = (
                f.rev.as_deref().unwrap_or("-"),
                f.rev_after.as_deref().unwrap_or("-"),
            );
            note += &if resp.applied {
                format!("  {}: rev {r} -> {a}\n", f.path)
            } else {
                format!("  {}: at rev {r}\n", f.path)
            };
        }
        // A preview says so before its diffs; a write reports after them.
        if !resp.applied {
            let _ = write!(cli_io.err, "{note}");
        }
        if !quiet {
            for f in &resp.files {
                let _ = write!(cli_io.out, "{}", f.diff);
            }
            let _ = cli_io.out.flush();
        }
        if resp.applied {
            let _ = write!(cli_io.err, "{note}");
        }
    }
    let _ = cli_io.out.flush();
    exit(resp.status)
}

pub(crate) fn report_edit(
    mut resp: crate::edit_cmd::EditResponse,
    json: bool,
    quiet: bool,
    cli_io: &mut CliIo<'_>,
) -> u8 {
    if json {
        if quiet {
            resp.diff.clear();
        }
        let _ = serde_json::to_writer(&mut *cli_io.out, &resp)
            .map_err(io::Error::other)
            .and_then(|_| writeln!(cli_io.out));
    } else if let Some(err) = &resp.error {
        // Refused: nothing was written, so no diff.
        let _ = writeln!(cli_io.err, "error: {}", err.message);
    } else if resp.status == Status::Empty {
        let _ = writeln!(cli_io.err, "[lancet edit] no change");
    } else {
        let what = if resp.hunks.len() > 1 {
            format!("{} hunks", resp.hunks.len())
        } else {
            format!("lines {}-{}", resp.start_line, resp.end_line)
        };
        let note = format!(
            "{what} of {}; {}",
            resp.path,
            rev_note(resp.applied, resp.rev.as_deref(), resp.rev_after.as_deref()),
        );
        // A preview says so before its diff; a write reports after it.
        if !resp.applied {
            let _ = writeln!(cli_io.err, "[lancet edit] dry-run, nothing written: {note}");
        }
        if !quiet {
            let _ = write!(cli_io.out, "{}", resp.diff);
            let _ = cli_io.out.flush();
        }
        if resp.applied {
            let _ = writeln!(cli_io.err, "[lancet edit] {}: {note}", resp.mode);
        }
    }
    let _ = cli_io.out.flush();
    exit(resp.status)
}
