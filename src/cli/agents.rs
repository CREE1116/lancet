//! `lancet agents`: hook coding agents so the `rg` / `fd` they run in a shell
//! runs as `lancet rg` / `lancet fd` (same flags, same output, index speed).
//!
//! `install` registers one hook per agent, once. `on` / `off` / `strict` only
//! write a state file the hook reads on every call, so toggling never edits an
//! agent's config (Codex asks the user to re-trust a hook whenever it changes).

use super::*;
use serde_json::{json, Value};
use std::fs;

#[derive(Parser)]
#[command(
    name = "lancet agents",
    about = "Make coding agents run `rg` and `fd` as lancet (Claude Code, Codex, Antigravity); turn it on or off"
)]
pub(crate) struct AgentsCli {
    #[command(subcommand)]
    action: Action,
}

#[derive(clap::Subcommand)]
enum Action {
    /// Register the hook and the lancet skill for each agent found (or the ones named)
    Install {
        #[arg(long, value_enum)]
        agent: Vec<Agent>,
    },
    /// Remove the hook and the skill again
    Uninstall {
        #[arg(long, value_enum)]
        agent: Vec<Agent>,
    },
    /// Rewrite the agents' `rg` / `fd` commands to lancet (the default once installed)
    On,
    /// Leave the agents' commands alone (the hook stays installed and does nothing)
    Off,
    /// Like `on`, and also refuse Claude Code's built-in Grep and Glob with a pointer to lancet
    Strict,
    /// Show the mode and which agents have the hook
    Status,
    /// The hook itself: reads the agent's tool call on stdin (run by the agent, not by you)
    #[command(hide = true)]
    Hook {
        #[arg(long, value_enum)]
        agent: Agent,
    },
}

#[derive(clap::ValueEnum, Clone, Copy, PartialEq, Eq, Debug)]
enum Agent {
    ClaudeCode,
    Codex,
    Antigravity,
}

const AGENTS: [Agent; 3] = [Agent::ClaudeCode, Agent::Codex, Agent::Antigravity];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    On,
    Off,
    Strict,
}

const SKILL: [(&str, &str); 4] = [
    ("SKILL.md", include_str!("../../skills/lancet/SKILL.md")),
    (
        "references/rg-and-ast.md",
        include_str!("../../skills/lancet/references/rg-and-ast.md"),
    ),
    (
        "references/edit-patch-rename.md",
        include_str!("../../skills/lancet/references/edit-patch-rename.md"),
    ),
    (
        "references/mcp-config.json",
        include_str!("../../skills/lancet/references/mcp-config.json"),
    ),
];

/// Marks our hook entries, so install is idempotent and uninstall removes only ours.
const HOOK_MARK: &str = "agents hook --agent";

pub(crate) fn main(args: &[OsString], cli_io: &mut CliIo<'_>) -> u8 {
    let cli = match parse_cli::<AgentsCli>(args, cli_io) {
        Ok(c) => c,
        Err(code) => return code,
    };
    let res = match cli.action {
        Action::Hook { agent } => return hook(agent, cli_io),
        Action::Install { agent } => install(&chosen(&agent, true), cli_io),
        Action::Uninstall { agent } => uninstall(&chosen(&agent, false), cli_io),
        Action::On => set_mode(Mode::On, cli_io),
        Action::Off => set_mode(Mode::Off, cli_io),
        Action::Strict => set_mode(Mode::Strict, cli_io),
        Action::Status => status(cli_io),
    };
    match res {
        Ok(()) => 0,
        Err(e) => {
            let _ = writeln!(cli_io.err, "lancet agents: {e:#}");
            2
        }
    }
}

// ---------------------------------------------------------------- paths

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

fn agent_dir(a: Agent) -> Option<PathBuf> {
    let (var, dot) = match a {
        Agent::ClaudeCode => ("CLAUDE_CONFIG_DIR", ".claude"),
        Agent::Codex => ("CODEX_HOME", ".codex"),
        Agent::Antigravity => ("", ".gemini/config"),
    };
    std::env::var_os(var)
        .filter(|_| !var.is_empty())
        .map(PathBuf::from)
        .or_else(|| home().map(|h| h.join(dot)))
}

/// Where lancet's files for the agent go: Antigravity loads hooks and skills
/// from a plugin, so lancet gets one; the others read their own config dir.
fn files_dir(a: Agent) -> Option<PathBuf> {
    let d = agent_dir(a)?;
    Some(match a {
        Agent::Antigravity => d.join("plugins").join("lancet"),
        _ => d,
    })
}

/// The file holding the agent's hooks.
fn hooks_file(a: Agent) -> Option<PathBuf> {
    let name = match a {
        Agent::ClaudeCode => "settings.json",
        Agent::Codex | Agent::Antigravity => "hooks.json",
    };
    files_dir(a).map(|d| d.join(name))
}

/// The JSON object holding PreToolUse in that file: Antigravity keys hooks by name.
fn hooks_key(a: Agent) -> &'static str {
    match a {
        Agent::Antigravity => "lancet",
        _ => "hooks",
    }
}

fn state_file() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| home().map(|h| h.join(".config")))
        .map(|d| d.join("lancet").join("agents"))
}

fn mode() -> Mode {
    match state_file()
        .and_then(|p| fs::read_to_string(p).ok())
        .as_deref()
        .map(str::trim)
    {
        Some("off") => Mode::Off,
        Some("strict") => Mode::Strict,
        _ => Mode::On,
    }
}

fn name(a: Agent) -> &'static str {
    match a {
        Agent::ClaudeCode => "claude-code",
        Agent::Codex => "codex",
        Agent::Antigravity => "antigravity",
    }
}

/// Named agents, or (none named) every agent whose config dir exists.
fn chosen(named: &[Agent], only_present: bool) -> Vec<Agent> {
    if !named.is_empty() {
        return named.to_vec();
    }
    AGENTS
        .into_iter()
        .filter(|a| !only_present || agent_dir(*a).is_some_and(|d| d.is_dir()))
        .collect()
}

// ---------------------------------------------------------------- hook

/// How to call this binary from a shell: plain `lancet` when that is this
/// same file on PATH, otherwise its full path.
fn lancet_word() -> String {
    let Ok(exe) = std::env::current_exe() else {
        return "lancet".into();
    };
    let me = fs::canonicalize(&exe).ok();
    let same = std::env::var_os("PATH").is_some_and(|p| {
        std::env::split_paths(&p).any(|d| {
            ["lancet", "lancet.exe"]
                .iter()
                .any(|n| me.is_some() && fs::canonicalize(d.join(n)).ok() == me)
        })
    });
    if same {
        "lancet".into()
    } else {
        format!("'{}'", exe.display().to_string().replace('\'', r"'\''"))
    }
}

/// Fails open: anything unexpected prints nothing and exits 0, so the agent's
/// own command runs unchanged.
fn hook(agent: Agent, cli_io: &mut CliIo<'_>) -> u8 {
    refresh_skill(agent);
    let mut s = String::new();
    if io::Read::read_to_string(&mut io::stdin(), &mut s).is_err() {
        return 0;
    }
    let Ok(call) = serde_json::from_str::<Value>(&s) else {
        return 0;
    };
    match decide(agent, mode(), &call, &lancet_word()) {
        Decision::Pass => 0,
        Decision::Print(v) => {
            let _ = writeln!(cli_io.out, "{v}");
            0
        }
        Decision::Refuse(why) => {
            let deny = json!({ "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": why,
            } });
            let _ = writeln!(cli_io.out, "{deny}");
            0
        }
    }
}

#[derive(Debug, PartialEq)]
enum Decision {
    Pass,
    Print(Value),
    Refuse(String),
}

fn decide(agent: Agent, mode: Mode, call: &Value, lancet: &str) -> Decision {
    if mode == Mode::Off {
        return Decision::Pass;
    }
    // Antigravity sends {toolCall: {name, args: {CommandLine}}}; the others {tool_name, tool_input: {command}}.
    let (tool, command) = match agent {
        Agent::Antigravity => (
            call["toolCall"]["name"].as_str().unwrap_or(""),
            call["toolCall"]["args"]["CommandLine"].as_str(),
        ),
        _ => (
            call["tool_name"].as_str().unwrap_or(""),
            call["tool_input"]["command"].as_str(),
        ),
    };
    if mode == Mode::Strict && agent == Agent::ClaudeCode {
        let hint = match tool {
            "Grep" => Some("`lancet rg PATTERN [PATH]` (ripgrep's flags and output)"),
            "Glob" => Some("`lancet fd -g 'GLOB' [PATH]` (fd's flags and output)"),
            _ => None,
        };
        if let Some(h) = hint {
            return Decision::Refuse(format!(
                "lancet strict mode: run {h} with Bash instead of {tool}. (`lancet agents on` allows {tool} again.)"
            ));
        }
    }
    if tool != "Bash" && tool != "run_command" {
        return Decision::Pass;
    }
    let Some(new) = command.and_then(|c| rewrite(c, lancet)) else {
        return Decision::Pass;
    };
    if agent == Agent::Antigravity {
        // `decision` is required with `overwrite`; "allow" is safe for the
        // same reason as Codex below. Passing prints nothing, which keeps
        // Antigravity's own permission flow (checked with agy 1.2.12).
        return Decision::Print(
            json!({ "decision": "allow", "overwrite": { "CommandLine": new } }),
        );
    }
    let mut input = call["tool_input"].clone();
    input["command"] = new.into();
    let mut out = json!({ "hookEventName": "PreToolUse", "updatedInput": input });
    if agent == Agent::Codex {
        // Codex applies updatedInput only with "allow". Safe: `rewrite` only
        // accepts read-only searches piped into read-only filters.
        out["permissionDecision"] = "allow".into();
    }
    Decision::Print(json!({ "hookSpecificOutput": out }))
}

/// One shell word: where it starts in the command, its text after quote
/// removal, and whether it held a shell metacharacter outside single quotes.
#[derive(Debug)]
struct Word {
    start: usize,
    raw: String,
    val: String,
    unsafe_: bool,
}

/// Split a command line into pipeline stages of words. `None` for anything
/// beyond plain words and `|`: `;`, `&&`, `$`, redirections (except
/// `2>/dev/null` and `2>&1`), subshells, unbalanced quotes.
fn stages(cmd: &str) -> Option<Vec<Vec<Word>>> {
    let mut out = vec![vec![]];
    let mut cur: Option<Word> = None;
    let mut chars = cmd.char_indices().peekable();
    let mut quote: Option<char> = None;
    while let Some((i, c)) = chars.next() {
        if quote.is_none() && matches!(c, ' ' | '\t' | '|') {
            if let Some(w) = cur.take() {
                out.last_mut().unwrap().push(w);
            }
            if c == '|' {
                if chars.peek().map(|p| p.1) == Some('|') {
                    return None;
                }
                out.push(vec![]);
            }
            continue;
        }
        let w = cur.get_or_insert_with(|| Word {
            start: i,
            raw: String::new(),
            val: String::new(),
            unsafe_: false,
        });
        w.raw.push(c);
        match (quote, c) {
            (Some('\''), '\'') | (Some('"'), '"') => quote = None,
            (Some('\''), _) => w.val.push(c),
            (Some('"'), '$' | '`') => return None,
            (Some('"'), '\\') => match chars.next() {
                Some((_, n @ ('"' | '\\'))) => w.val.push(n),
                Some((_, n)) => {
                    w.val.push('\\');
                    w.val.push(n);
                }
                None => return None,
            },
            (Some(_), _) => w.val.push(c),
            (None, '\'' | '"') => quote = Some(c),
            (None, '\\') => match chars.next() {
                Some((_, n)) if n != '\n' => w.val.push(n),
                _ => return None,
            },
            (
                None,
                '\n' | '\r' | ';' | '&' | '<' | '>' | '(' | ')' | '`' | '$' | '{' | '}' | '*' | '?'
                | '[' | '~' | '#',
            ) => {
                w.val.push(c);
                w.unsafe_ = true;
            }
            (None, _) => w.val.push(c),
        }
    }
    if quote.is_some() {
        return None;
    }
    if let Some(w) = cur {
        out.last_mut().unwrap().push(w);
    }
    Some(out)
}

/// Filters that only read their stdin and print, so a pipeline into them stays read-only.
fn read_only_filter(words: &[&Word]) -> bool {
    let rest = || words[1..].iter().map(|w| w.val.as_str());
    match words[0].val.as_str() {
        "head" | "tail" | "wc" | "cut" | "grep" | "tr" | "nl" => true,
        "sort" => !rest().any(|a| a.starts_with("-o") || a.starts_with("--output")),
        "uniq" => rest().filter(|a| !a.starts_with('-')).count() == 0,
        _ => false,
    }
}

/// `rg …` / `fd …` (alone or piped into read-only filters) with `lancet `
/// put in front of each; `None` to leave the command as it is.
fn rewrite(cmd: &str, lancet: &str) -> Option<String> {
    let stages = stages(cmd)?;
    let mut at = Vec::new();
    for stage in &stages {
        // `2>/dev/null` and `2>&1` only touch stderr; any other metacharacter stops us.
        let words: Vec<&Word> = stage
            .iter()
            .filter(|w| !matches!(w.raw.as_str(), "2>/dev/null" | "2>&1"))
            .collect();
        if words.is_empty() || words.iter().any(|w| w.unsafe_) {
            return None;
        }
        let args: Vec<OsString> = words.iter().map(|w| OsString::from(&w.val)).collect();
        match words[0].raw.as_str() {
            "rg" if super::rg::hookable(&args) => at.push(words[0].start),
            "fd" if super::fd::hookable(&args) => at.push(words[0].start),
            _ if read_only_filter(&words) => {}
            _ => return None,
        }
    }
    if at.is_empty() {
        return None;
    }
    let mut s = cmd.to_string();
    for i in at.into_iter().rev() {
        s.insert_str(i, &format!("{lancet} "));
    }
    Some(s)
}

// ---------------------------------------------------------------- install

fn read_json(p: &Path) -> anyhow::Result<Value> {
    match fs::read_to_string(p) {
        Ok(s) if s.trim().is_empty() => Ok(json!({})),
        Ok(s) => serde_json::from_str(&s).map_err(|e| {
            anyhow::anyhow!("{} is not valid JSON ({e}); not touching it", p.display())
        }),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(e.into()),
    }
}

fn write_json(p: &Path, v: &Value) -> anyhow::Result<()> {
    // Dotfile setups symlink settings files: write the target, keep the link.
    let real = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let p = real.as_path();
    if let Some(d) = p.parent() {
        fs::create_dir_all(d)?;
    }
    let tmp = p.with_extension("json.lancet-tmp");
    fs::write(&tmp, serde_json::to_string_pretty(v)? + "\n")?;
    fs::rename(&tmp, p)?;
    Ok(())
}

fn is_ours(group: &Value) -> bool {
    group["hooks"].as_array().is_some_and(|hs| {
        hs.iter()
            .any(|h| h["command"].as_str().is_some_and(|c| c.contains(HOOK_MARK)))
    })
}

/// Remove our PreToolUse groups; true if there were any.
fn strip_ours(a: Agent, cfg: &mut Value) -> bool {
    let Some(groups) = cfg
        .pointer_mut(&format!("/{}/PreToolUse", hooks_key(a)))
        .and_then(Value::as_array_mut)
    else {
        return false;
    };
    let before = groups.len();
    groups.retain(|g| !is_ours(g));
    before != groups.len()
}

fn hook_group(a: Agent) -> Value {
    let matcher = match a {
        Agent::ClaudeCode => "Bash|Grep|Glob",
        Agent::Codex => "Bash",
        Agent::Antigravity => "run_command",
    };
    // `|| true`: a lancet without this command (an older one first on PATH)
    // must not block the agent; exit 2 would.
    let cmd = format!("{} {HOOK_MARK} {} || true", lancet_word(), name(a));
    json!({
        "matcher": matcher,
        "hooks": [{ "type": "command", "command": cmd }]
    })
}

fn skill_dir(a: Agent) -> Option<PathBuf> {
    match a {
        // Codex reads user skills from ~/.agents/skills (~/.codex/skills is legacy).
        Agent::Codex => home().map(|h| h.join(".agents/skills/lancet")),
        _ => files_dir(a).map(|d| d.join("skills").join("lancet")),
    }
}

/// Other places the agent also loads skills from: a lancet skill there shows
/// up twice (neither agent merges skills of the same name).
fn duplicate_skill_dirs(a: Agent) -> Vec<PathBuf> {
    match a {
        Agent::Codex => agent_dir(a)
            .map(|d| d.join("skills/lancet"))
            .into_iter()
            .collect(),
        Agent::Antigravity => agent_dir(a)
            .map(|d| d.join("skills/lancet"))
            .into_iter()
            .collect(),
        Agent::ClaudeCode => Vec::new(),
    }
}

fn shared_skill_dir() -> Option<PathBuf> {
    skill_dir(Agent::Codex)
}

/// Remove lancet's own copy of a skill the agent also finds elsewhere; keep
/// (and mention) one somebody changed.
fn drop_duplicate(a: Agent, dup: &Path, cli_io: &mut CliIo<'_>) -> anyhow::Result<()> {
    if skill_is_ours(dup) || legacy_copy(dup) {
        fs::remove_dir_all(dup)?;
        let _ = writeln!(
            cli_io.out,
            "{}: removed the duplicate skill at {}",
            name(a),
            dup.display()
        );
    } else {
        let _ = writeln!(
            cli_io.out,
            "{}: another lancet skill is at {} (yours, left as it is); {} will list both",
            name(a),
            dup.display(),
            name(a)
        );
    }
    Ok(())
}

/// A copy an older `agents on` wrote (no stamp yet): lancet's SKILL.md and
/// nothing but lancet's file names. Only used for a duplicate of the new one.
fn legacy_copy(skill: &Path) -> bool {
    let files: Vec<String> = walk_names(skill);
    !fs::symlink_metadata(skill).map_or(true, |m| m.file_type().is_symlink())
        && fs::read_to_string(skill.join("SKILL.md"))
            .is_ok_and(|s| s.starts_with("---\nname: lancet\n"))
        && files.iter().all(|f| SKILL.iter().any(|(rel, _)| rel == f))
}

fn walk_names(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(rel) = p.strip_prefix(dir) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    out
}

/// A skill `agents on` wrote and nobody changed since (a symlink is the user's).
fn skill_is_ours(skill: &Path) -> bool {
    if fs::symlink_metadata(skill).map_or(true, |m| m.file_type().is_symlink()) {
        return false;
    }
    if fs::read_to_string(skill.join("SKILL.md")).is_ok_and(|s| s == SKILL[0].1) {
        return true;
    }
    let stamp = fs::read_to_string(skill.join(SKILL_STAMP)).unwrap_or_default();
    !stamp.is_empty()
        && skill_hash(|rel, _| fs::read_to_string(skill.join(rel)).ok()).as_deref()
            == Some(stamp.trim())
}

/// Hash of the skill files `agents on` wrote, kept beside them.
const SKILL_STAMP: &str = ".lancet-skill";

fn skill_hash(read: impl Fn(&str, &str) -> Option<String>) -> Option<String> {
    let mut all = String::new();
    for (rel, text) in SKILL {
        all.push_str(&read(rel, text)?);
        all.push('\0');
    }
    Some(format!(
        "{:016x}",
        xxhash_rust::xxh3::xxh3_64(all.as_bytes())
    ))
}

fn embedded_skill_hash() -> String {
    skill_hash(|_, text| Some(text.to_string())).unwrap_or_default()
}

fn write_skill(skill: &Path) -> io::Result<()> {
    for (rel, text) in SKILL {
        let p = skill.join(rel);
        fs::create_dir_all(p.parent().unwrap())?;
        fs::write(&p, text)?;
    }
    fs::write(skill.join(SKILL_STAMP), embedded_skill_hash())
}

/// Antigravity shows the plugin's name, version and logo; keep them current.
/// Someone else's plugin.json at that path is left alone.
fn sync_plugin(dir: &Path) -> anyhow::Result<()> {
    let path = dir.join("plugin.json");
    let mut m = if path.exists() {
        read_json(&path)?
    } else {
        json!({})
    };
    if m.get("name").is_some_and(|n| n != "lancet") {
        return Ok(());
    }
    let want = json!({
        "$schema": "https://antigravity.google/schemas/v1/plugin.json",
        "name": "lancet",
        "displayName": "Lancet",
        "description": "Fast, safe file tools for many agents at once: ripgrep/fd-compatible search, fresh by default, and edits that never overwrite another agent's change.",
        "version": env!("CARGO_PKG_VERSION"),
        "logo": "assets/logo.svg",
        "homepage": "https://github.com/CREE1116/lancet",
        "repository": "https://github.com/CREE1116/lancet",
        "license": "MIT OR Apache-2.0",
    });
    let before = m.clone();
    for (k, v) in want.as_object().unwrap() {
        m[k] = v.clone();
    }
    if m != before {
        write_json(&path, &m)?;
    }
    let logo = dir.join("assets/logo.svg");
    if fs::read_to_string(&logo).ok().as_deref() != Some(LOGO) {
        fs::create_dir_all(logo.parent().unwrap())?;
        fs::write(&logo, LOGO)?;
    }
    Ok(())
}

const LOGO: &str = include_str!("../../docs/assets/plugin-logo.svg");

/// After an upgrade, the hook brings the skill `agents on` wrote up to date,
/// unless someone changed it since (then it is theirs). Usually one small read.
fn refresh_skill(a: Agent) {
    if a == Agent::Antigravity {
        if let Some(d) = files_dir(a).filter(|d| d.join("plugin.json").exists()) {
            let _ = sync_plugin(&d);
        }
        let plugin_skill = skill_dir(a).filter(|d| skill_is_ours(d));
        if let (Some(d), true) = (plugin_skill, shared_skill_dir().is_some_and(|s| s.exists())) {
            let _ = fs::remove_dir_all(d);
            return;
        }
    }
    if let Some(skill) = skill_dir(a) {
        refresh_skill_at(&skill);
    }
}

fn refresh_skill_at(skill: &Path) {
    let Ok(stamp) = fs::read_to_string(skill.join(SKILL_STAMP)) else {
        return;
    };
    let stamp = stamp.trim();
    if stamp == embedded_skill_hash() {
        return;
    }
    let installed = skill_hash(|rel, _| fs::read_to_string(skill.join(rel)).ok());
    if installed.as_deref() == Some(stamp) {
        let _ = write_skill(skill);
    }
}

fn install(agents: &[Agent], cli_io: &mut CliIo<'_>) -> anyhow::Result<()> {
    if agents.is_empty() {
        anyhow::bail!("found none of ~/.claude, ~/.codex, ~/.gemini/config; name one with --agent claude-code|codex|antigravity");
    }
    for &a in agents {
        let (Some(file), Some(skill)) = (hooks_file(a), skill_dir(a)) else {
            anyhow::bail!("no home directory");
        };
        let mut cfg = read_json(&file)?;
        strip_ours(a, &mut cfg);
        let key = hooks_key(a);
        if !cfg[key].is_object() {
            cfg[key] = json!({});
        }
        if !cfg[key]["PreToolUse"].is_array() {
            cfg[key]["PreToolUse"] = json!([]);
        }
        cfg[key]["PreToolUse"]
            .as_array_mut()
            .unwrap()
            .push(hook_group(a));
        write_json(&file, &cfg)?;
        // An Antigravity plugin is a directory with a plugin.json.
        if a == Agent::Antigravity {
            sync_plugin(file.parent().unwrap())?;
        }
        // A symlinked or someone else's skill is the user's own setup: leave it.
        let link = fs::symlink_metadata(&skill).is_ok_and(|m| m.file_type().is_symlink());
        let ours = fs::read_to_string(skill.join("SKILL.md"))
            .is_ok_and(|s| s.starts_with("---\nname: lancet\n"));
        for dup in duplicate_skill_dirs(a)
            .into_iter()
            .filter(|d| d.exists() && *d != skill)
        {
            drop_duplicate(a, &dup, cli_io)?;
        }
        // Antigravity also loads ~/.agents/skills (where Codex's skill goes):
        // one copy there serves both, so the plugin carries none.
        let shared = shared_skill_dir().filter(|d| a == Agent::Antigravity && d.exists());
        if let Some(shared) = shared {
            if skill.exists() {
                drop_duplicate(a, &skill, cli_io)?;
            }
            let _ = writeln!(
                cli_io.out,
                "{}: uses the skill in {}",
                name(a),
                shared.display()
            );
        } else if !link && (ours || !skill.exists()) {
            write_skill(&skill)?;
            let _ = writeln!(cli_io.out, "{}: skill in {}", name(a), skill.display());
            if a == Agent::Codex {
                if let Some(ag) = skill_dir(Agent::Antigravity).filter(|d| d.exists()) {
                    drop_duplicate(Agent::Antigravity, &ag, cli_io)?;
                }
            }
        } else {
            let _ = writeln!(
                cli_io.out,
                "{}: left the skill at {} as it is",
                name(a),
                skill.display()
            );
        }
        let _ = writeln!(cli_io.out, "{}: hook in {}", name(a), file.display());
        if a == Agent::Codex {
            let _ = writeln!(
                cli_io.out,
                "  Codex runs a new hook only after you trust it: open Codex and approve it in /hooks."
            );
        }
        if a == Agent::Antigravity {
            let _ = writeln!(
                cli_io.out,
                "  Antigravity loads it as the `lancet` plugin; start a new conversation to pick it up."
            );
        }
    }
    let _ = writeln!(
        cli_io.out,
        "mode: {} (`lancet agents on|off|strict` switches it for every agent at once; restart running agents to load the hook)",
        mode_name(mode())
    );
    Ok(())
}

fn uninstall(agents: &[Agent], cli_io: &mut CliIo<'_>) -> anyhow::Result<()> {
    for &a in agents {
        if let Some(file) = hooks_file(a).filter(|f| f.is_file()) {
            let mut cfg = read_json(&file)?;
            if strip_ours(a, &mut cfg) {
                let key = hooks_key(a);
                let hooks = cfg[key].as_object_mut().unwrap();
                if hooks["PreToolUse"].as_array().is_some_and(Vec::is_empty) {
                    hooks.remove("PreToolUse");
                }
                if hooks.is_empty() {
                    cfg.as_object_mut().unwrap().remove(key);
                }
                write_json(&file, &cfg)?;
                let _ = writeln!(
                    cli_io.out,
                    "{}: hook removed from {}",
                    name(a),
                    file.display()
                );
            }
        }
        // Only a skill we wrote and nobody changed since.
        if let Some(skill) = skill_dir(a) {
            if skill_is_ours(&skill) {
                fs::remove_dir_all(&skill)?;
                let _ = writeln!(
                    cli_io.out,
                    "{}: skill removed from {}",
                    name(a),
                    skill.display()
                );
            } else if linked_lancet_skill(&skill) {
                // The link only, never the checkout it points into.
                fs::remove_file(&skill).or_else(|_| fs::remove_dir(&skill))?;
                let _ = writeln!(
                    cli_io.out,
                    "{}: skill link removed from {}",
                    name(a),
                    skill.display()
                );
            }
        }
        if a == Agent::Antigravity {
            if let Some(dir) = files_dir(a).filter(|d| plugin_is_spent(d)) {
                fs::remove_dir_all(&dir)?;
                let _ = writeln!(
                    cli_io.out,
                    "{}: plugin removed from {}",
                    name(a),
                    dir.display()
                );
            }
        }
    }
    Ok(())
}

/// A lancet skill linked in by hand (a symlink to a checkout's `skills/lancet`).
fn linked_lancet_skill(skill: &Path) -> bool {
    fs::symlink_metadata(skill).is_ok_and(|m| m.file_type().is_symlink())
        && fs::read_to_string(skill.join("SKILL.md"))
            .is_ok_and(|s| s.replace("\r\n", "\n").starts_with("---\nname: lancet\n"))
}

/// Antigravity's plugin directory with its hook and skill gone, holding nothing
/// but what lancet put there.
fn plugin_is_spent(dir: &Path) -> bool {
    let ours = read_json(&dir.join("plugin.json")).is_ok_and(|m| m["name"] == "lancet");
    let no_hooks = read_json(&dir.join("hooks.json"))
        .map_or(true, |h| h.as_object().is_some_and(|o| o.is_empty()));
    let skills_empty = fs::read_dir(dir.join("skills")).map_or(true, |mut d| d.next().is_none());
    let only_ours = fs::read_dir(dir).is_ok_and(|d| {
        d.flatten().all(|e| {
            matches!(
                e.file_name().to_str(),
                Some("plugin.json" | "hooks.json" | "assets" | "skills")
            )
        })
    });
    ours && no_hooks && skills_empty && only_ours
}

fn mode_name(m: Mode) -> &'static str {
    match m {
        Mode::On => "on",
        Mode::Off => "off",
        Mode::Strict => "strict",
    }
}

fn set_mode(m: Mode, cli_io: &mut CliIo<'_>) -> anyhow::Result<()> {
    let p = state_file().ok_or_else(|| anyhow::anyhow!("no home directory"))?;
    fs::create_dir_all(p.parent().unwrap())?;
    fs::write(&p, format!("{}\n", mode_name(m)))?;
    let _ = writeln!(
        cli_io.out,
        "lancet agents: {} (takes effect on the agents' next command)",
        mode_name(m)
    );
    Ok(())
}

fn status(cli_io: &mut CliIo<'_>) -> anyhow::Result<()> {
    let _ = writeln!(cli_io.out, "mode: {}", mode_name(mode()));
    for a in AGENTS {
        let hooked = hooks_file(a)
            .and_then(|f| read_json(&f).ok())
            .and_then(|c| {
                c.pointer(&format!("/{}/PreToolUse", hooks_key(a)))
                    .and_then(Value::as_array)
                    .map(|g| g.iter().any(is_ours))
            })
            .unwrap_or(false);
        let _ = writeln!(
            cli_io.out,
            "{}: {}",
            name(a),
            if hooked { "hook installed" } else { "no hook" }
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rw(c: &str) -> Option<String> {
        rewrite(c, "lancet")
    }

    #[test]
    fn rewrites_plain_and_piped_searches() {
        assert_eq!(rw("rg -n foo src").as_deref(), Some("lancet rg -n foo src"));
        assert_eq!(
            rw("rg 'a|b' src | head -20").as_deref(),
            Some("lancet rg 'a|b' src | head -20")
        );
        assert_eq!(
            rw("fd -e rs | sort | uniq -c").as_deref(),
            Some("lancet fd -e rs | sort | uniq -c")
        );
        assert_eq!(
            rw("rg 'end$' 2>/dev/null").as_deref(),
            Some("lancet rg 'end$' 2>/dev/null")
        );
        assert_eq!(
            rw("  rg \"x y\" .").as_deref(),
            Some("  lancet rg \"x y\" .")
        );
    }

    #[test]
    fn leaves_anything_else_alone() {
        for c in [
            "rg foo && rm -rf x",
            "rg foo; ls",
            "rg foo > out.txt",
            "rg \"$PAT\" src",
            "rg $(cat p) src",
            "rg foo | xargs sed -i s/a/b/",
            "rg foo | sort -o out",
            "fd -e rs -x wc -l",
            "fd -l",
            "rg -P 'a(?=b)'",
            "rg --pre cat foo",
            "rg --version",
            "rg --no-such-flag foo",
            "rg foo *.rs",
            "rg 'open",
            "grep foo src",
            "FOO=1 rg foo",
            "rg foo || true",
            "cat x | rg foo",
        ] {
            assert_eq!(rw(c), None, "{c}");
        }
    }

    #[test]
    fn decisions_per_agent_and_mode() {
        let bash = json!({ "tool_name": "Bash", "tool_input": { "command": "rg foo", "description": "d" } });
        let Decision::Print(v) = decide(Agent::ClaudeCode, Mode::On, &bash, "lancet") else {
            panic!()
        };
        let o = &v["hookSpecificOutput"];
        assert_eq!(
            o["updatedInput"],
            json!({ "command": "lancet rg foo", "description": "d" })
        );
        assert!(
            o.get("permissionDecision").is_none(),
            "Claude Code keeps its own permission flow"
        );
        let Decision::Print(v) = decide(Agent::Codex, Mode::On, &bash, "lancet") else {
            panic!()
        };
        assert_eq!(v["hookSpecificOutput"]["permissionDecision"], "allow");
        assert_eq!(
            decide(Agent::ClaudeCode, Mode::Off, &bash, "lancet"),
            Decision::Pass
        );
        let grep = json!({ "tool_name": "Grep", "tool_input": { "pattern": "x" } });
        assert_eq!(
            decide(Agent::ClaudeCode, Mode::On, &grep, "lancet"),
            Decision::Pass
        );
        assert!(matches!(
            decide(Agent::ClaudeCode, Mode::Strict, &grep, "lancet"),
            Decision::Refuse(_)
        ));
    }

    #[test]
    fn antigravity_gets_its_own_shape() {
        let run = |c: &str| json!({ "toolCall": { "name": "run_command", "args": { "CommandLine": c } } });
        assert_eq!(
            decide(Agent::Antigravity, Mode::On, &run("fd -e toml ."), "lancet"),
            Decision::Print(
                json!({ "decision": "allow", "overwrite": { "CommandLine": "lancet fd -e toml ." } })
            )
        );
        assert_eq!(
            decide(Agent::Antigravity, Mode::On, &run("ls"), "lancet"),
            Decision::Pass
        );
        let view = json!({ "toolCall": { "name": "view_file", "args": {} } });
        assert_eq!(
            decide(Agent::Antigravity, Mode::Strict, &view, "lancet"),
            Decision::Pass
        );
        let mut cfg = json!({ "other": { "PreToolUse": [] } });
        cfg["lancet"] = json!({ "PreToolUse": [hook_group(Agent::Antigravity)] });
        assert!(strip_ours(Agent::Antigravity, &mut cfg));
        assert!(cfg["other"].is_object());
    }

    #[test]
    fn install_twice_keeps_one_hook_and_uninstall_keeps_others() {
        let mut cfg = json!({ "model": "x", "hooks": { "PreToolUse": [
            { "matcher": "Bash", "hooks": [{ "type": "command", "command": "mine.sh" }] }
        ] } });
        for _ in 0..2 {
            strip_ours(Agent::ClaudeCode, &mut cfg);
            cfg["hooks"]["PreToolUse"]
                .as_array_mut()
                .unwrap()
                .push(hook_group(Agent::ClaudeCode));
        }
        assert_eq!(cfg["hooks"]["PreToolUse"].as_array().unwrap().len(), 2);
        assert!(strip_ours(Agent::ClaudeCode, &mut cfg));
        assert_eq!(
            cfg["hooks"]["PreToolUse"][0]["hooks"][0]["command"],
            "mine.sh"
        );
        assert_eq!(cfg["model"], "x");
    }

    #[test]
    fn hook_refreshes_an_untouched_skill_and_leaves_an_edited_one() {
        let dir = tempfile::TempDir::new().unwrap();
        let skill = dir.path();
        write_skill(skill).unwrap();
        // As an older lancet left it: different files, stamp matching them.
        fs::write(skill.join("SKILL.md"), "---\nname: lancet\n---\nold\n").unwrap();
        let old = skill_hash(|rel, _| fs::read_to_string(skill.join(rel)).ok()).unwrap();
        fs::write(skill.join(SKILL_STAMP), &old).unwrap();
        refresh_skill_at(skill);
        assert_eq!(
            fs::read_to_string(skill.join("SKILL.md")).unwrap(),
            SKILL[0].1
        );
        assert_eq!(
            fs::read_to_string(skill.join(SKILL_STAMP)).unwrap(),
            embedded_skill_hash()
        );
        // Edited by hand since: theirs now.
        fs::write(skill.join(SKILL_STAMP), &old).unwrap();
        fs::write(skill.join("SKILL.md"), "mine\n").unwrap();
        refresh_skill_at(skill);
        assert_eq!(
            fs::read_to_string(skill.join("SKILL.md")).unwrap(),
            "mine\n"
        );
    }

    #[test]
    fn uninstall_removes_a_skill_link_and_a_spent_plugin_only() {
        let dir = tempfile::TempDir::new().unwrap();
        let checkout = dir.path().join("checkout");
        fs::create_dir_all(&checkout).unwrap();
        fs::write(checkout.join("SKILL.md"), SKILL[0].1).unwrap();
        #[cfg(unix)]
        {
            let link = dir.path().join("link");
            std::os::unix::fs::symlink(&checkout, &link).unwrap();
            assert!(linked_lancet_skill(&link));
        }
        assert!(
            !linked_lancet_skill(&checkout),
            "a real directory is not a link"
        );

        let plugin = dir.path().join("plugin");
        sync_plugin(&plugin).unwrap();
        fs::write(plugin.join("hooks.json"), "{}").unwrap();
        assert!(plugin_is_spent(&plugin));
        fs::write(plugin.join("notes.txt"), "mine").unwrap();
        assert!(!plugin_is_spent(&plugin), "a file lancet didn't write");
        fs::remove_file(plugin.join("notes.txt")).unwrap();
        fs::write(plugin.join("hooks.json"), r#"{"other": {}}"#).unwrap();
        assert!(!plugin_is_spent(&plugin), "someone else's hooks");
    }

    #[test]
    fn plugin_carries_this_version_and_logo_and_leaves_others() {
        let dir = tempfile::TempDir::new().unwrap();
        let p = dir.path().join("plugin.json");
        fs::write(
            &p,
            r#"{"name": "lancet", "version": "0.2.2", "keywords": ["x"]}"#,
        )
        .unwrap();
        sync_plugin(dir.path()).unwrap();
        let m = read_json(&p).unwrap();
        assert_eq!(m["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(m["logo"], "assets/logo.svg");
        assert_eq!(m["keywords"], json!(["x"]));
        assert_eq!(
            fs::read_to_string(dir.path().join("assets/logo.svg")).unwrap(),
            LOGO
        );
        fs::write(&p, r#"{"name": "other", "version": "1"}"#).unwrap();
        sync_plugin(dir.path()).unwrap();
        assert_eq!(read_json(&p).unwrap()["version"], "1");
    }
}
