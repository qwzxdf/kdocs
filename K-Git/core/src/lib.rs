//! git.exe を呼んで、結果を画面向けの形に直す層。UI には依存しない。
pub mod conflict;
pub mod encoding;
pub mod github;
pub mod graph;
pub mod inline;
pub mod parse;
pub mod publish;
pub mod run;
pub mod settings;
pub mod sync;
pub mod types;
pub mod update;

pub use run::{GitResult, run_git};
pub use types::*;
