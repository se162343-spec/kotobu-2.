//! Kotobu's learning engine. Pure functions and plain data: nothing here reads
//! files, the network or the screen. Every function that needs the time takes
//! `now` (milliseconds since 1970) so it can be tested without a clock.
//!
//! Ported from the 1.0 flashcard kit (`flashcard-kit/src`), keeping its rules
//! and its tests, so progress made in 1.0 schedules the same way in 2.0.

pub mod dates;
pub mod fsrs;
pub mod lang;
pub mod path;
pub mod queue;
pub mod rng;
pub mod scheduler;
pub mod session;

pub use rng::Rng;
pub use scheduler::{Card, Memory, Srs};
