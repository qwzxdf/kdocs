//! git.exe を呼んで、結果を画面向けの形に直す層。UI には依存しない。
pub mod graph;
pub mod parse;
pub mod run;
pub mod types;

pub use run::{run_git, GitResult};
pub use types::*;
