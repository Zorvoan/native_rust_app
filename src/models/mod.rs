//! Datové modely aplikace (nezávislé na UI).

mod collection;
mod note;
mod settings;

pub use collection::{NoteCollection, NoteQuery, NoteStats, Scope, SortOrder};
pub use note::{Note, NoteColor};
pub use settings::{Settings, WindowGeometry};
