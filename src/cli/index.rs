//! `lancet index`: command-line arguments and output.

use super::*;

pub(crate) fn main(args: &[OsString], cli_io: &mut CliIo<'_>) -> u8 {
    let cli = match parse_cli::<IndexCli>(args, cli_io) {
        Ok(c) => c,
        Err(code) => return code,
    };
    run_index(cli, cli_io)
}

#[derive(Parser)]
#[command(
    name = "lancet index",
    about = "Build or incrementally update the trigram index"
)]
pub(crate) struct IndexCli {
    #[arg(default_value = ".")]
    path: PathBuf,
    #[arg(long)]
    index_dir: Option<PathBuf>,
    #[arg(long)]
    hidden: bool,
    #[arg(long)]
    no_ignore: bool,
    #[arg(short = 'j', long)]
    threads: Option<usize>,
    /// Discard existing segments and rebuild the index from scratch
    #[arg(long)]
    rebuild: bool,
    /// Force LSM segment merge & tombstone compaction
    #[arg(long, conflicts_with = "rebuild")]
    compact: bool,
    /// Print the index's state (segments, files, size) as JSON and change nothing
    #[arg(long, conflicts_with_all = ["rebuild", "compact"])]
    status: bool,
    /// Enable external OCR (tesseract/pdftoppm) for images and scanned PDFs
    #[arg(long)]
    ocr: bool,
}

pub(crate) fn run_index(cli: IndexCli, cli_io: &mut CliIo<'_>) -> u8 {
    init_threads(cli.threads);
    let dir = cli
        .index_dir
        .clone()
        .unwrap_or_else(|| crate::index::default_dir(&cli.path));
    if cli.status {
        return index_status(dir, cli_io);
    }
    let wopts = WalkOpts {
        hidden: cli.hidden,
        no_ignore: cli.no_ignore,
        threads: cli.threads.unwrap_or(0),
        ..WalkOpts::default()
    };
    let res = if cli.rebuild {
        crate::index::rebuild_with_ocr(&cli.path, &dir, &wopts, cli.ocr)
    } else if cli.compact {
        match crate::index::sync_with_ocr(&cli.path, &dir, &wopts, cli.ocr) {
            Ok(mut rep) => match crate::index::compact(&dir) {
                Ok(n) => {
                    rep.compacted += n;
                    if let Ok(Some(ix)) = Index::open(&dir) {
                        rep.segments = ix.segs.len();
                    }
                    Ok(rep)
                }
                Err(e) => Err(e),
            },
            Err(e) => Err(e),
        }
    } else {
        crate::index::sync_with_ocr(&cli.path, &dir, &wopts, cli.ocr)
    };
    match res {
        Ok(rep) => {
            let _ = writeln!(cli_io.out, "{}", serde_json::to_string(&rep).unwrap());
            0
        }
        Err(e) => {
            let _ = writeln!(cli_io.err, "error: {e:#}");
            2
        }
    }
}

pub(crate) fn index_status(dir: PathBuf, cli_io: &mut CliIo<'_>) -> u8 {
    match Index::open(&dir) {
        Ok(Some(ix)) => {
            let bytes: usize = ix.segs.iter().map(|s| s.disk_bytes()).sum();
            let _ = writeln!(
                cli_io.out,
                "{}",
                serde_json::json!({
                    "index_dir": dir,
                    "segments": ix.segs.len(),
                    "live_docs": ix.live_count(),
                    "dead_docs": ix.dead_count(),
                    "disk_bytes": bytes,
                })
            );
            0
        }
        Ok(None) => {
            let _ = writeln!(
                cli_io.out,
                "{}",
                serde_json::json!({ "index_dir": dir, "exists": false })
            );
            1
        }
        Err(e) => {
            let _ = writeln!(cli_io.err, "error: {e:#}");
            2
        }
    }
}
