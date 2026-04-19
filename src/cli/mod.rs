use clap::{CommandFactory, Parser, Subcommand};
use log;

#[derive(Parser)]
#[command(version, about = "tmuh is a session manager for tmux")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// List tmux sessions and zoxide entries
    List {
        #[command(flatten)]
        options: ListOptions,
    },
    /// Show preview info for a path
    Preview { path: String },
    /// Connect to (or create) a tmux session for a path
    Connect { path: String },
    /// Create a new tmux session for a path
    #[command(name = "create-session")]
    CreateSession {
        path: String,
        #[arg(short, long)]
        name: Option<String>,
    },
}

#[derive(Parser)]
struct ListOptions {
    /// Only show tmux sessions
    #[clap(long)]
    tmux_only: bool,

    /// Only show zoxide entries
    #[clap(long)]
    zoxide_only: bool,
}

pub fn run() {
    let cli = Cli::parse();
    match cli.command {
        Some(Commands::List { options }) => {
            if options.tmux_only && options.zoxide_only {
                log::warn!("Both --tmux-only and --zoxide-only are set, ignoring zoxide-only");
            }

            let entries = crate::app::list::list(
                options.tmux_only,
                if options.tmux_only {
                    false
                } else {
                    options.zoxide_only
                },
            );

            for entry in &entries {
                use crate::domain::ListEntry;
                let (kind_str, kind_icon, path, display) = match entry {
                    ListEntry::Session(s) => ("session", "\u{ebc8}", s.root.as_str(), s.name.as_str()),
                    ListEntry::Directory(d) => ("dir", "\u{f114}", d.path.as_str(), d.short_path.as_str()),
                };
                println!(
                    "{}\t{}\t{}",
                    kind_str,
                    path,
                    format!("\x1b[38;5;33m{}\x1b[0m {}", kind_icon, display),
                );
            }
        }
        Some(Commands::Preview { path }) => {
            let info = crate::app::preview::preview(&path);
            let kind = match info.kind {
                crate::domain::PreviewInfoKind::Dir => "dir",
                crate::domain::PreviewInfoKind::Session => "session",
            };
            println!("{:<12}{}", "Kind:", kind);
            println!("{:<12}{}", "Path:", info.path);
            println!("{:<12}{}", "Session:", info.session_name);
            if let Some(root) = &info.git_root {
                println!("{:<12}{}", "Git root:", root);
            }
            if let Some(cfg) = &info.tmuxinator_config {
                println!("{:<12}{}", "Tmuxinator:", cfg);
            }
        }
        Some(Commands::Connect { path }) => {
            if let Err(e) = crate::app::connect::connect(&path) {
                log::error!("{e}");
                std::process::exit(1);
            }
        }
        Some(Commands::CreateSession { path, name }) => {
            if let Err(e) = crate::app::create_session::create_session_cmd(&path, name.as_deref()) {
                log::error!("{e}");
                std::process::exit(1);
            }
        }
        None => {
            Cli::command().print_help().unwrap();
        }
    }
}
