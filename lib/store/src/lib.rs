mod history;
pub mod preference;
mod write;

pub use history::History;
pub use write::{atomic_write, atomic_write_with};
