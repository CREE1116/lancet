//! `lancet patch`: command-line arguments and output.

use super::*;

pub(crate) fn main(args: &[OsString], cli_io: &mut CliIo<'_>) -> u8 {
    let cli = match parse_cli::<PatchCli>(args, cli_io) {
        Ok(c) => c,
        Err(code) => return code,
    };
    run_patch(cli, cli_io)
}

#[derive(Parser)]
#[command(
    name = "lancet patch",
    about = "Apply a unified diff (`git diff`, `diff -u`) with lancet edit's guarantees (dry-run unless --apply)"
)]
pub(crate) struct PatchCli {
    /// Patch file (`-` or omitted: stdin)
    patch: Option<PathBuf>,
    /// Directory the patch's paths are relative to
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// Strip N leading path components, like `patch -pN` (1 removes `a/` and `b/`)
    #[arg(short = 'p', long = "strip", default_value_t = 1)]
    strip: usize,
    /// Write the changes (default: verify and print the resulting diff)
    #[arg(long)]
    apply: bool,
    /// Write even if a file gains Tree-sitter syntax errors
    #[arg(long)]
    allow_syntax_errors: bool,
    /// Print machine-readable JSON
    #[arg(long)]
    json: bool,
    /// Omit unified diffs and print only the compact per-file summary (and new rev)
    #[arg(short = 'q', long)]
    quiet: bool,
}

pub(crate) fn run_patch(cli: PatchCli, cli_io: &mut CliIo<'_>) -> u8 {
    let src = cli.patch.as_deref().unwrap_or(Path::new("-"));
    let text = match read_text_arg(src, cli_io) {
        Ok(t) => t,
        Err(e) => {
            return cli_invalid(
                cli.json,
                &format!("cannot read {}: {e}", src.display()),
                cli_io,
            )
        }
    };
    let mut o = crate::patch::PatchOptions::new(text, &cli.root);
    o.strip = cli.strip;
    o.apply = cli.apply;
    o.allow_syntax_errors = cli.allow_syntax_errors;
    let mut resp = crate::patch::apply_patch(&o);
    if cli.json {
        if cli.quiet {
            for f in &mut resp.files {
                f.diff.clear();
            }
        }
        let _ = serde_json::to_writer(&mut *cli_io.out, &resp)
            .map_err(io::Error::other)
            .and_then(|_| writeln!(cli_io.out));
    } else {
        // Refused: nothing was written, so no diffs. A preview says so first.
        if resp.error.is_none() && !resp.applied {
            let _ = writeln!(cli_io.err, "[lancet patch] dry-run, nothing written");
        }
        if !cli.quiet && resp.error.is_none() {
            for f in &resp.files {
                let _ = write!(cli_io.out, "{}", f.diff);
            }
        }
        let _ = cli_io.out.flush();
        if let Some(err) = &resp.error {
            let _ = writeln!(cli_io.err, "error: {}", err.message);
        } else {
            let moved = resp
                .files
                .iter()
                .flat_map(|f| &f.offsets)
                .filter(|o| **o != 0)
                .count();
            let note = if moved > 0 {
                format!(", {moved} hunk(s) found at an offset")
            } else {
                String::new()
            };
            let hint = if resp.applied {
                ""
            } else {
                " (re-run with --apply to write)"
            };
            let _ = writeln!(
                cli_io.err,
                "[lancet patch] {}: {} file(s){note}{hint}",
                resp.mode,
                resp.files.len()
            );
            if cli.quiet {
                for f in &resp.files {
                    let (r, a) = (
                        f.rev.as_deref().unwrap_or("-"),
                        f.rev_after.as_deref().unwrap_or("-"),
                    );
                    let _ = writeln!(cli_io.err, "  {} ({}, rev {r} -> {a})", f.path, f.action);
                }
            }
        }
    }
    let _ = cli_io.out.flush();
    exit(resp.status)
}
