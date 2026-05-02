mod app;
mod cli;
mod domain;
mod infrastructure;
use colog;

fn main() {
    let mut builder = colog::basic_builder();

    // If RUST_LOG is not set, choose default depending on build mode
    if std::env::var("RUST_LOG").is_err() {
        #[cfg(debug_assertions)]
        builder.filter_level(log::LevelFilter::Debug);

        #[cfg(not(debug_assertions))]
        builder.filter_level(log::LevelFilter::Error);
    }

    builder.init();

    crate::infrastructure::config::ensure_schema_written();
    cli::run();
}
