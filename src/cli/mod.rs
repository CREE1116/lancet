//! The command-line interface: one module per command, each with its clap
//! arguments, its `main(args)` and its output; the shared helpers are here.

pub(crate) mod agents;
pub(crate) mod ast;
pub(crate) mod completions;
pub(crate) mod edit;
pub(crate) mod fd;
pub(crate) mod index;
pub(crate) mod mcp;
pub(crate) mod outline;
pub(crate) mod patch;
pub(crate) mod read;
pub(crate) mod refs;
pub(crate) mod rename;
pub(crate) mod rg;
pub(crate) mod write;

pub(crate) use crate::ast_grep::{print_ast_human, search_ast, AstOptions};
pub(crate) use crate::edit_cmd::{edit_file, EditOptions, Op, Target};
pub(crate) use crate::index::Index;
pub(crate) use crate::outline::{
    build_outline, print_outline_human, OutlineOptions, OutlineResponse,
};
pub(crate) use crate::output::Status;
pub(crate) use crate::query::FileType;
pub(crate) use crate::read_cmd::{
    parse_col_spec, parse_line_spec, print_read_human, read_file_range, ReadOptions,
};
pub(crate) use crate::refs::{find_refs, print_refs_human, RefsOptions};
pub(crate) use crate::scope::IndexMode;
pub(crate) use crate::walk::WalkOpts;
pub(crate) use clap::{ArgAction, ArgGroup, CommandFactory, FromArgMatches, Parser};
pub(crate) use std::ffi::OsString;
pub(crate) use std::io::{self, IsTerminal, Write};
pub(crate) use std::path::{Path, PathBuf};
pub(crate) use std::process::ExitCode;

/// I/O streams for a CLI invocation: backed by real stdio in the binary, or
/// in-memory buffers when called in-process by `lancet mcp`.
pub struct CliIo<'a> {
    pub out: &'a mut dyn Write,
    pub err: &'a mut dyn Write,
    pub stdin: Option<&'a str>,
    pub is_tty: bool,
    /// stdout goes straight into an agent's context (see `agent_capture`).
    pub agent: bool,
}

/// Claude Code gives a command's own stdout a regular file (a pipe once it is
/// piped on) and cuts long output, so there lancet caps what it prints itself
/// and says how to see the rest. `LANCET_FULL_OUTPUT=1` turns that off.
fn agent_capture() -> bool {
    std::env::var_os("CLAUDECODE").is_some_and(|v| !v.is_empty())
        && std::env::var_os("LANCET_FULL_OUTPUT").is_none()
        && stdout_is_file()
}

#[cfg(unix)]
fn stdout_is_file() -> bool {
    // fstat on fd 1 itself: stat("/dev/stdout") sometimes misreports on macOS.
    use std::os::fd::AsFd;
    io::stdout().as_fd().try_clone_to_owned().is_ok_and(|fd| {
        std::fs::File::from(fd)
            .metadata()
            .is_ok_and(|m| m.is_file())
    })
}

#[cfg(windows)]
fn stdout_is_file() -> bool {
    use std::os::windows::io::AsHandle;
    io::stdout()
        .as_handle()
        .try_clone_to_owned()
        .is_ok_and(|h| std::fs::File::from(h).metadata().is_ok_and(|m| m.is_file()))
}

#[cfg(not(any(unix, windows)))]
fn stdout_is_file() -> bool {
    false
}

/// Passes the first `max` lines through, then only counts them.
pub(crate) struct LineCap<'a> {
    pub inner: &'a mut dyn Write,
    pub max: usize,
    pub lines: usize,
}

impl Write for LineCap<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut rest = buf;
        while self.lines < self.max && !rest.is_empty() {
            let end = rest
                .iter()
                .position(|&b| b == b'\n')
                .map_or(rest.len(), |p| p + 1);
            self.inner.write_all(&rest[..end])?;
            if rest[end - 1] == b'\n' {
                self.lines += 1;
            }
            rest = &rest[end..];
        }
        self.lines += rest.iter().filter(|&&b| b == b'\n').count();
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

const ABOUT_EXAMPLES: &str =
    "Lancet: surgical code, AST, and multi-format document search, inspection, and refactoring CLI.

Examples:
  lancet fd --tree --dirs -d 2 .
  lancet rg -w spin_lock src
  lancet read src/rg.rs --symbol run
  lancet read report.pdf --page 2
  lancet edit src/net.rs --old-string 'retries = 3' --new-string 'retries = 5' --apply
  lancet refs --rank '*Service' --kind class .
  lancet ast '$X.unwrap()' src --lang rs --rewrite '$X?'";

#[derive(Parser)]
#[command(name = "lancet", version, arg_required_else_help = true)]
struct TopCli {
    /// One of the commands above
    command: String,
    #[arg(trailing_var_arg = true, allow_hyphen_values = true, hide = true)]
    rest: Vec<OsString>,
}

type Runner = fn(&[OsString], &mut CliIo<'_>) -> u8;

/// Each command's entry point; `crate::commands::COMMANDS` lists the same names.
const RUNNERS: &[(&str, Runner)] = &[
    ("fd", fd::main),
    ("rg", rg::main),
    ("read", read::main),
    ("edit", edit::main),
    ("write", write::main),
    ("patch", patch::main),
    ("refs", refs::main),
    ("outline", outline::main),
    ("ast", ast::main),
    ("rename", rename::main),
    ("index", index::main),
    ("mcp", mcp::main),
    ("completions", completions::main),
    ("agents", agents::main),
];

/// Entry point for the `lancet` binary.
pub fn run_process() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().collect();
    let stdout = io::stdout();
    let is_tty = stdout.is_terminal();
    let mut out = io::BufWriter::new(stdout.lock());
    let stderr = io::stderr();
    let mut err = stderr.lock();
    let mut cli_io = CliIo {
        out: &mut out,
        err: &mut err,
        stdin: None,
        is_tty,
        agent: !is_tty && agent_capture(),
    };
    let code = dispatch(&args, &mut cli_io);
    let _ = out.flush();
    let _ = err.flush();
    ExitCode::from(code)
}

/// Dispatch a full argv (`["lancet", "<cmd>", ...]`) against `cli_io`, returning
/// the exit code without calling `std::process::exit`.
pub fn dispatch(args: &[OsString], cli_io: &mut CliIo<'_>) -> u8 {
    let name = args.get(1).and_then(|a| a.to_str());
    if let Some((_, run)) = RUNNERS.iter().find(|(n, _)| Some(*n) == name) {
        return run(&args[1..], cli_io);
    }
    let about = format!(
        "{ABOUT_EXAMPLES}\n\nCommands:\n{}",
        crate::commands::help_list()
    );
    let matches = match TopCli::command().about(about).try_get_matches_from(args) {
        Ok(m) => m,
        Err(e) => return write_clap_error(e, cli_io),
    };
    let cli = match TopCli::from_arg_matches(&matches) {
        Ok(c) => c,
        Err(e) => return write_clap_error(e, cli_io),
    };
    let _ = writeln!(
        cli_io.err,
        "error: unknown command `{}` (run `lancet --help` for the list)",
        cli.command
    );
    2
}

pub(crate) fn write_clap_error(e: clap::Error, cli_io: &mut CliIo<'_>) -> u8 {
    if e.use_stderr() {
        let _ = write!(cli_io.err, "{e}");
        e.exit_code() as u8
    } else {
        let _ = write!(cli_io.out, "{e}");
        0
    }
}

pub(crate) fn parse_cli<T: Parser>(args: &[OsString], cli_io: &mut CliIo<'_>) -> Result<T, u8> {
    T::try_parse_from(args).map_err(|e| write_clap_error(e, cli_io))
}

pub(crate) fn init_threads(n: Option<usize>) {
    if let Some(n) = n {
        let _ = rayon::ThreadPoolBuilder::new()
            .num_threads(n)
            .build_global();
    }
}

/// 0 done, 1 nothing found, 2 refused or invalid (as grep and ripgrep).
pub(crate) fn exit(status: Status) -> u8 {
    status.exit_code()
}

pub(crate) fn index_mode(no_index: bool, trust_index: bool) -> IndexMode {
    if no_index {
        IndexMode::Off
    } else if trust_index {
        IndexMode::Trust
    } else {
        IndexMode::Auto
    }
}

pub(crate) fn cli_invalid(json: bool, msg: &str, cli_io: &mut CliIo<'_>) -> u8 {
    if json {
        let _ = writeln!(
            cli_io.out,
            "{}",
            serde_json::json!({ "status": "invalid_query", "error": { "message": msg } })
        );
    } else {
        let _ = writeln!(cli_io.err, "error: {msg}");
    }
    2
}

/// Which revision to pass next: before writing, the file's current rev (what
/// `--rev` must match); after writing, the new one (for the next edit).
pub(crate) fn rev_note(applied: bool, rev: Option<&str>, rev_after: Option<&str>) -> String {
    let (r, a) = (rev.unwrap_or("-"), rev_after.unwrap_or("-"));
    if applied {
        format!("rev {r} -> {a} (pass --rev {a} to the next edit)")
    } else {
        format!("file is at rev {r}: re-run with --rev {r} --apply to write (afterwards it will be at rev {a})")
    }
}

pub(crate) fn read_text_arg(f: &Path, cli_io: &mut CliIo<'_>) -> io::Result<String> {
    if f.as_os_str() == "-" {
        if let Some(s) = cli_io.stdin {
            return Ok(s.to_string());
        }
        let mut s = String::new();
        io::Read::read_to_string(&mut io::stdin(), &mut s).map(|_| s)
    } else {
        std::fs::read_to_string(f)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_listed_command_runs_and_every_runner_is_listed() {
        let listed: Vec<&str> = crate::commands::COMMANDS.iter().map(|c| c.name).collect();
        let run: Vec<&str> = super::RUNNERS.iter().map(|(n, _)| *n).collect();
        assert_eq!(listed, run);
    }
}
