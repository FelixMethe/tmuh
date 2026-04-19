use clap::{CommandFactory, Parser, Subcommand};
use log;

use crate::domain::ListEntry;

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

    // Show detailed info about a tmux session or zoxide entry by a given list entry
    //
    // the list entry is one row from the list output, which is tab-separated and has the format:
    // kind \t path/session_name \t display_name
    Preview {
        list_entry_string: String,
    },
    /// Connect to (or create) a tmux session for a given entry
    ///
    /// the list entry is one row from the list output, which is tab-separated and has the format:
    /// kind \t path/session_name \t display_name
    Connect {
        list_entry_string: String,
    },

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
                println!("{}", entry.to_display_string());
            }
        }
        Some(Commands::Preview { list_entry_string }) => {
            let entry = ListEntry::from_display_string(&list_entry_string).unwrap_or_else(|| {
                log::error!("Failed to parse list entry: {}", list_entry_string);
                std::process::exit(1);
            });

            let info = crate::app::preview::preview(&entry);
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
        Some(Commands::Connect { list_entry_string }) => {
            let entry = ListEntry::from_display_string(&list_entry_string).unwrap_or_else(|| {
                log::error!("Failed to parse list entry: {}", list_entry_string);
                std::process::exit(1);
            });

            if let Err(e) = crate::app::connect::connect(&entry) {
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
