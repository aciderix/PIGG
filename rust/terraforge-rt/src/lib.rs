//! terraforge-rt: what the game's C# takes from .NET and from Godot's value types, bit for bit (docs/RUST.md). The generated code
//! (terraforge-core) stands on it; the sources it follows are .NET 8's and GodotSharp 4.7.2's, both under the MIT licence.
#![allow(non_snake_case, non_upper_case_globals, clippy::new_ret_no_self, clippy::missing_safety_doc, clippy::type_complexity, clippy::new_without_default)]

/// What the translator could not carry over (it says so and fails: none is left in what is built).
#[macro_export]
macro_rules! unsupported { () => { $crate::mem::throw("NotSupportedException", "not carried over") } }

pub mod coll;
pub mod dl;
pub mod io;
pub mod json;
pub mod maths;
pub mod mem;
pub mod par;
pub mod rnd;
pub mod sort;
pub mod text;
pub mod vec;
pub mod wire;

pub use coll::*;
pub use dl::*;
pub use io::{BinaryReader, BinaryReaderV, BinaryWriter, BinaryWriterV, Dispose, Stream, StreamV, Using};
pub use json::Json;
pub use maths as m;
pub use mem::*;
pub use par::{parallel_for, parallel_for_local, try_, Stopwatch, StopwatchV, TimeSpan};
pub use rnd::{Random, RandomV};
pub use sort::{Ord_, PriorityQueue, PriorityQueueV};
pub use text::{fmt_pad, to_str, Fmt, Str, StringBuilder, StringBuilderV};
pub use vec::*;
