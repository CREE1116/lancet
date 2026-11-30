//! `lancet completions`: generate shell completion scripts (bash, zsh, fish, elvish, powershell).

use super::*;
use clap_complete::{generate, Shell};

#[derive(Parser)]
#[command(
    name = "completions",
    about = "Generate shell completion scripts (bash, zsh, fish, elvish, powershell)"
)]
pub(crate) struct CompletionsCli {
    /// Target shell
    #[arg(value_enum)]
    shell: Shell,
}

pub(crate) fn main(args: &[OsString], cli_io: &mut CliIo<'_>) -> u8 {
    let cli = match parse_cli::<CompletionsCli>(args, cli_io) {
        Ok(c) => c,
        Err(code) => return code,
    };
    let mut cmd = build_full_command();
    generate(cli.shell, &mut cmd, "lancet", &mut cli_io.out);
    let _ = cli_io.out.flush();
    0
}

fn sub(mut cmd: clap::Command, name: &'static str) -> clap::Command {
    cmd = cmd.name(name);
    cmd
}

fn build_full_command() -> clap::Command {
    clap::Command::new("lancet")
        .version(env!("CARGO_PKG_VERSION"))
        .about(
            "Surgical code, AST, and multi-format document search, inspection, and refactoring CLI",
        )
        .subcommand(sub(super::fd::FdCli::command(), "fd"))
        .subcommand(sub(super::rg::RgCli::command(), "rg"))
        .subcommand(sub(super::read::ReadCli::command(), "read"))
        .subcommand(sub(super::edit::EditCli::command(), "edit"))
        .subcommand(sub(super::write::WriteCli::command(), "write"))
        .subcommand(sub(super::patch::PatchCli::command(), "patch"))
        .subcommand(sub(super::refs::RefsCli::command(), "refs"))
        .subcommand(sub(super::outline::OutlineCli::command(), "outline"))
        .subcommand(sub(super::ast::AstCli::command(), "ast"))
        .subcommand(sub(super::rename::RenameCli::command(), "rename"))
        .subcommand(sub(super::index::IndexCli::command(), "index"))
        .subcommand(sub(super::mcp::McpCli::command(), "mcp"))
        .subcommand(sub(CompletionsCli::command(), "completions"))
        .subcommand(sub(super::agents::AgentsCli::command(), "agents"))
}
