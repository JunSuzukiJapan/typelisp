//! The regular expressions of the runtime: the `regex-*` builtins under the
//! prelude's `std::regex`, over the `regex` crate.
//!
//! A compiled expression is an `i32` handle into one table of the process
//! (`regex_builtin`'s `REGEXES`), and the prelude's `Regex` is a `defstruct` holding it, the
//! way a stream holds its handle. The table hands out one handle per distinct
//! pattern, so compiling the same pattern again — a `Regex::new` in a loop —
//! finds the expression it compiled before and the table does not grow.
//!
//! Every position crosses as a *character* index, the unit `length`, `ref`
//! and `substring` count in; the `regex` crate counts bytes of UTF-8, and
//! `regex_builtin`'s `CharIndex` converts.
//!
//! Each builtin has one implementation ([`regex_builtin::regex_builtin`]), which the
//! interpreter calls and the compiled-code shims ([`shims`]) call.

pub mod regex_builtin;
mod shims;

pub use shims::*;
