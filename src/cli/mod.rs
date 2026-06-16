use std::path::PathBuf;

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

    /// Show detailed info about a tmux session or zoxide entry for a given path
    ///
    /// `path` is a filesystem path (or the path of an active tmux session) to preview.
    Preview {
        path: String,
    },
    /// Connect to (or create) a tmux session for a given path
    ///
    /// `path` is a filesystem path (or the path of an active tmux session) to connect to.
    Connect {
        path: String,
    },
    /// Manage session config files
    SessionConfig {
        #[command(subcommand)]
        command: SessionConfigCommands,
    },
}

#[derive(Subcommand)]
enum SessionConfigCommands {
    /// Create a starter session config file
    Create {
        /// Output format (json or yml/yaml)
        #[arg(long = "type", value_enum)]
        format: SessionConfigFormat,
        /// Path to write the config file to
        file_path: PathBuf,
    },
}

#[derive(clap::ValueEnum, Clone)]
enum SessionConfigFormat {
    Json,
    Yml,
    #[value(alias = "yaml")]
    Yaml,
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
            if let Some(cfg) = &info.session_config {
                println!("{:<12}{}", "Session config:", cfg);
            }
        }
        Some(Commands::Connect { path }) => {
            if let Err(e) = crate::app::connect::connect(&path) {
                log::error!("{e}");
                std::process::exit(1);
            }
        }
        Some(Commands::SessionConfig { command }) => match command {
            SessionConfigCommands::Create { format, file_path } => {
                let file_type = match format {
                    SessionConfigFormat::Json => {
                        crate::infrastructure::session_config::create::FileType::Json
                    }
                    SessionConfigFormat::Yml | SessionConfigFormat::Yaml => {
                        crate::infrastructure::session_config::create::FileType::Yaml
                    }
                };
                if let Err(e) = crate::infrastructure::session_config::create::create(
                    file_type,
                    &file_path,
                ) {
                    log::error!("{e}");
                    std::process::exit(1);
                }
                println!("created {}", file_path.display());
            }
        },
        None => {
            Cli::command().print_help().unwrap();
        }
    }
}
