//! `lancet write`: command-line arguments and output.

use super::*;

pub(crate) fn main(args: &[OsString], cli_io: &mut CliIo<'_>) -> u8 {
    let cli = match parse_cli::<WriteCli>(args, cli_io) {
        Ok(c) => c,
        Err(code) => return code,
    };
    run_write(cli, cli_io)
}

#[derive(Parser)]
#[command(
    name = "lancet write",
    about = "Create a file, or replace a whole file you have read (--rev); preview unless --apply"
)]
pub(crate) struct WriteCli {
    /// File to create or replace
    path: PathBuf,
    /// The new content
    #[arg(long, allow_hyphen_values = true, conflicts_with = "with_file")]
    content: Option<String>,
    /// Read the new content from FILE (`-` reads stdin)
    #[arg(long, value_name = "FILE")]
    with_file: Option<PathBuf>,
    /// Required to replace an existing file: the rev you read it at
    #[arg(long)]
    rev: Option<String>,
    /// Write the file (default: print a preview diff)
    #[arg(long)]
    apply: bool,
    /// Write even if the content has more Tree-sitter syntax errors than the file it replaces
    #[arg(long)]
    allow_syntax_errors: bool,
    /// Print machine-readable JSON
    #[arg(long)]
    json: bool,
    /// Omit unified diff and print only the compact summary (and new rev)
    #[arg(short = 'q', long)]
    quiet: bool,
}

pub(crate) fn run_write(cli: WriteCli, cli_io: &mut CliIo<'_>) -> u8 {
    let content = match (cli.content, &cli.with_file) {
        (Some(c), _) => c,
        (None, Some(f)) => match read_text_arg(f, cli_io) {
            Ok(t) => t,
            Err(e) => {
                return cli_invalid(
                    cli.json,
                    &format!("cannot read {}: {e}", f.display()),
                    cli_io,
                )
            }
        },
        (None, None) => {
            return cli_invalid(
                cli.json,
                "give the content with --content TEXT or --with-file FILE (`-` = stdin)",
                cli_io,
            )
        }
    };
    let o = crate::edit_cmd::WriteOptions {
        path: cli.path,
        content,
        rev: cli.rev,
        apply: cli.apply,
        allow_syntax_errors: cli.allow_syntax_errors,
    };
    let mut resp = crate::edit_cmd::write_file(&o);
    if cli.json {
        if cli.quiet {
            resp.diff.clear();
        }
        let _ = serde_json::to_writer(&mut *cli_io.out, &resp)
            .map_err(io::Error::other)
            .and_then(|_| writeln!(cli_io.out));
    } else if let Some(err) = &resp.error {
        // Refused: nothing was written, so no diff.
        let _ = writeln!(cli_io.err, "error: {}", err.message);
    } else if resp.status == Status::Empty {
        let _ = writeln!(
            cli_io.err,
            "[lancet write] no change: {} already has that content",
            resp.path
        );
    } else {
        let after = resp.rev_after.as_deref().unwrap_or("-");
        match (resp.applied, resp.rev.as_deref()) {
            // A new file's diff would only echo the content just sent: summarize it.
            (false, None) => {
                let _ = writeln!(
                    cli_io.err,
                    "[lancet write] dry-run, nothing written: would create {} ({} lines); re-run with --apply",
                    resp.path, resp.end_line
                );
            }
            (true, None) => {
                let _ = writeln!(
                    cli_io.err,
                    "[lancet write] created {} ({} lines, rev {after})",
                    resp.path, resp.end_line
                );
            }
            (false, Some(r)) => {
                let _ = writeln!(
                    cli_io.err,
                    "[lancet write] dry-run, nothing written: {}; {}",
                    resp.path,
                    rev_note(false, Some(r), Some(after))
                );
                if !cli.quiet {
                    let _ = write!(cli_io.out, "{}", resp.diff);
                }
            }
            (true, Some(r)) => {
                if !cli.quiet {
                    let _ = write!(cli_io.out, "{}", resp.diff);
                    let _ = cli_io.out.flush();
                }
                let _ = writeln!(
                    cli_io.err,
                    "[lancet write] applied: {}; {}",
                    resp.path,
                    rev_note(true, Some(r), Some(after))
                );
            }
        }
    }
    let _ = cli_io.out.flush();
    exit(resp.status)
}
