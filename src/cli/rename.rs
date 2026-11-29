//! `lancet rename`: command-line arguments and output.

use super::*;

pub(crate) fn main(args: &[OsString], cli_io: &mut CliIo<'_>) -> u8 {
    let cli = match parse_cli::<RenameCli>(args, cli_io) {
        Ok(c) => c,
        Err(code) => return code,
    };
    run_rename(cli, cli_io)
}

#[derive(Parser)]
#[command(
    name = "lancet rename",
    about = "Rename a local variable, parameter or closure/loop variable and every use of it (dry-run diff unless --apply)",
    long_about = "Rename a local binding by position. A per-language scope resolver (17 languages: Rust, Python, JavaScript, TypeScript, Go, C, C++, Zig, Java, C#, Kotlin, Scala, Swift, Ruby, PHP, Bash, Lua) links every use to its declaration, and the file is resolved again after renaming: if any name would refer to something else (shadowing, capture), nothing is written. Names declared outside a function, fields, methods, Python parameters, and names used inside macros or eval are refused rather than guessed."
)]
pub(crate) struct RenameCli {
    /// Where the name occurs: FILE:LINE or FILE:LINE:COL (1-based byte column, as `lancet rg --column` prints)
    target: String,
    /// The current name
    old: String,
    /// The new name
    new: String,
    /// Refuse unless the file's content revision equals REV (from read/edit JSON)
    #[arg(long)]
    rev: Option<String>,
    /// Write the change atomically (default: print a dry-run diff)
    #[arg(long)]
    apply: bool,
    /// Print machine-readable JSON
    #[arg(long)]
    json: bool,
    /// Omit unified diff and print only the compact summary (and new rev)
    #[arg(short = 'q', long)]
    quiet: bool,
}

pub(crate) fn run_rename(cli: RenameCli, cli_io: &mut CliIo<'_>) -> u8 {
    // FILE:LINE[:COL]; the file name itself may contain ':'.
    let mut parts = cli.target.rsplitn(3, ':').collect::<Vec<_>>();
    parts.reverse();
    let nums: Vec<Option<usize>> = parts.iter().map(|p| p.parse().ok()).collect();
    let (file, line, col) = match (parts.as_slice(), nums.as_slice()) {
        ([f, _, _], [_, Some(l), Some(c)]) => (f.to_string(), *l, Some(*c)),
        ([f, rest, _], [_, None, Some(l)]) => (format!("{f}:{rest}"), *l, None),
        ([f, _], [_, Some(l)]) => (f.to_string(), *l, None),
        _ => {
            return cli_invalid(
                cli.json,
                &format!("expected FILE:LINE or FILE:LINE:COL, got `{}`", cli.target),
                cli_io,
            )
        }
    };
    let o = crate::rename::RenameOptions {
        path: PathBuf::from(file),
        line,
        col,
        old: cli.old,
        new: cli.new,
        rev: cli.rev,
        apply: cli.apply,
    };
    let mut resp = crate::rename::rename(&o);
    if cli.json {
        if cli.quiet {
            resp.diff.clear();
        }
        let _ = serde_json::to_writer(&mut *cli_io.out, &resp)
            .map_err(io::Error::other)
            .and_then(|_| writeln!(cli_io.out));
    } else {
        if !cli.quiet {
            let _ = write!(cli_io.out, "{}", resp.diff);
        }
        let _ = cli_io.out.flush();
        if let Some(err) = &resp.error {
            let _ = writeln!(cli_io.err, "error: {}", err.message);
        } else {
            let comments = if resp.comment_mentions > 0 {
                format!(
                    "; {} comment mention(s) of `{}` left unchanged",
                    resp.comment_mentions, resp.old
                )
            } else {
                String::new()
            };
            let _ = writeln!(
                cli_io.err,
                "[lancet rename] {}: `{}` -> `{}`, {} site(s) in {}{comments}; {}",
                resp.mode,
                resp.old,
                resp.new,
                resp.sites.len(),
                resp.path,
                rev_note(resp.applied, resp.rev.as_deref(), resp.rev_after.as_deref()),
            );
        }
    }
    let _ = cli_io.out.flush();
    exit(resp.status)
}
