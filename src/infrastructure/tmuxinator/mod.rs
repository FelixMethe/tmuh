pub mod error;
pub mod parse;
pub mod start;

pub use error::{TmuxinatorParseError, TmuxinatorStartError};
pub use parse::parse_name;
pub use start::start_with_config;
