//! The game's generation and loading in Rust, carried over from its C# (docs/RUST.md). `gen` is written by tools/cs2rs:
//! change the C#, then `terraforge rust gen`. `hand` holds the few members that depend on the machine or on the game's threads.
#![allow(
    non_snake_case, non_upper_case_globals, non_camel_case_types, dead_code, unused_variables, unused_mut, unused_parens, unused_braces, unused_assignments, unused_must_use, unused_labels, unused_unsafe,
    unused_imports, unreachable_code, unused_attributes, unsafe_op_in_unsafe_fn, arithmetic_overflow, unconditional_panic, static_mut_refs, redundant_semicolons, dangerous_implicit_autorefs, unused_doc_comments, path_statements,
    clippy::all
)]
#![recursion_limit = "512"]

#[macro_use]
extern crate terraforge_rt;

pub mod api;
pub mod r#gen;
pub mod hand;
