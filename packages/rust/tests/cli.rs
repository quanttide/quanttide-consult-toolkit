#![cfg(feature = "cli")]

//! CLI 契约测试：命令树形状、位置参数文件与旧参数被拒。

use std::path::Path;

use clap::Parser;
use quanttide_consult::cli::SolutionCommand;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: SolutionCommand,
}

fn parse(args: &[&str]) -> SolutionCommand {
    Cli::try_parse_from(args).unwrap().command
}

#[test]
fn parses_five_verbs() {
    assert!(matches!(
        parse(&["tool", "list", "--parent", "devops-engineering"]),
        SolutionCommand::List { parent: Some(parent) } if parent == "devops-engineering"
    ));
    assert!(matches!(
        parse(&["tool", "get", "vibe-coding"]),
        SolutionCommand::Get { target } if target == "vibe-coding"
    ));
    assert!(matches!(
        parse(&["tool", "create", "vibe.json"]),
        SolutionCommand::Create { file } if file.as_path() == Path::new("vibe.json")
    ));
    assert!(matches!(
        parse(&["tool", "update", "vibe-coding", "vibe.json"]),
        SolutionCommand::Update { target, file }
            if target == "vibe-coding" && file.as_path() == Path::new("vibe.json")
    ));
    assert!(matches!(
        parse(&["tool", "delete", "vibe-coding"]),
        SolutionCommand::Delete { target } if target == "vibe-coding"
    ));
}

#[test]
fn rejects_legacy_file_flag() {
    assert!(Cli::try_parse_from(["tool", "update", "vibe-coding", "-f", "vibe.json"]).is_err());
}
