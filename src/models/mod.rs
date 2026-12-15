//! Datové modely aplikace (nezávislé na UI).

mod collection;
mod note;

pub use collection::{NoteCollection, NoteQuery, NoteStats, Scope, SortOrder};
pub use note::{Note, NoteColor};
