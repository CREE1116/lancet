//! `lancet outline`: command-line arguments and output.

use super::*;

pub(crate) fn main(args: &[OsString], cli_io: &mut CliIo<'_>) -> u8 {
    let cli = match parse_cli::<OutlineCli>(args, cli_io) {
        Ok(c) => c,
        Err(code) => return code,
    };
    run_outline(cli, cli_io)
}

#[derive(Parser)]
#[command(
    name = "lancet outline",
    about = "Extract code symbol skeleton, Markdown headings, spreadsheet sheets, or archive entries"
)]
pub(crate) struct OutlineCli {
    /// Files or directories
    #[arg(default_value = ".")]
    paths: Vec<PathBuf>,
    /// Maximum directory traversal depth when PATH is a directory
    #[arg(short = 'd', long)]
    max_depth: Option<usize>,
    /// Filter by file extension (comma-separated or repeatable)
    #[arg(short = 'e', long = "ext", value_delimiter = ',')]
    exts: Vec<String>,
    /// Maximum number of files returned
    #[arg(long)]
    limit: Option<usize>,
    /// Approximate token budget (~4 bytes/token); selectively keeps top-level types & functions across files
    #[arg(long, value_name = "TOKENS")]
    budget_tokens: Option<usize>,
    /// Include hidden files and directories
    #[arg(long)]
    hidden: bool,
    /// Don't respect .gitignore/.ignore files
    #[arg(long)]
    no_ignore: bool,
    /// Worker threads (default: number of CPUs)
    #[arg(short = 'j', long)]
    threads: Option<usize>,
    /// Enable external OCR for scanned PDFs/images
    #[arg(long)]
    ocr: bool,
    /// Print machine-readable JSON
    #[arg(long)]
    json: bool,
}

pub(crate) fn run_outline(cli: OutlineCli, cli_io: &mut CliIo<'_>) -> u8 {
    init_threads(cli.threads);
    let mut resp = OutlineResponse::merge(
        cli.paths
            .iter()
            .map(|p| {
                let mut opts = OutlineOptions::new(p);
                opts.max_depth = cli.max_depth;
                opts.exts = cli.exts.clone();
                opts.limit = cli.limit;
                opts.walk = WalkOpts {
                    hidden: cli.hidden,
                    no_ignore: cli.no_ignore,
                    threads: cli.threads.unwrap_or(0),
                    ..WalkOpts::default()
                };
                opts.ocr = cli.ocr;
                build_outline(&opts)
            })
            .collect(),
    );
    if let Some(budget) = cli.budget_tokens {
        resp.apply_budget(budget);
    }
    let _ = if cli.json {
        serde_json::to_writer(&mut *cli_io.out, &resp)
            .map_err(io::Error::other)
            .and_then(|_| writeln!(cli_io.out))
    } else {
        print_outline_human(&resp, &mut cli_io.out)
    };
    let _ = cli_io.out.flush();

    if !cli.json && resp.truncated {
        let _ = writeln!(
            cli_io.err,
            "[lancet outline] output truncated to {} files",
            resp.files.len()
        );
    }
    exit(resp.status)
}
