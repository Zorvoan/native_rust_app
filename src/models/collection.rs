//! Kolekce lístečků – vytváření, mazání, vyhledávání, filtrování a statistiky.

use uuid::Uuid;

use super::note::{Note, NoteColor};

/// Která skupina lístečků se má zobrazit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scope {
    /// Všechny nearchivované.
    #[default]
    All,
    /// Oblíbené (nearchivované).
    Favorites,
    /// Pouze archivované.
    Archived,
}

/// Způsob řazení.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortOrder {
    #[default]
    NewestFirst,
    OldestFirst,
    RecentlyUpdated,
    TitleAsc,
    TitleDesc,
}

impl SortOrder {
    pub const ALL: [SortOrder; 5] = [
        SortOrder::NewestFirst,
        SortOrder::OldestFirst,
        SortOrder::RecentlyUpdated,
        SortOrder::TitleAsc,
        SortOrder::TitleDesc,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SortOrder::NewestFirst => "Nejnovější",
            SortOrder::OldestFirst => "Nejstarší",
            SortOrder::RecentlyUpdated => "Naposledy upravené",
            SortOrder::TitleAsc => "Název A–Z",
            SortOrder::TitleDesc => "Název Z–A",
        }
    }
}

/// Parametry výpisu lístečků.
#[derive(Debug, Clone, Default)]
pub struct NoteQuery {
    pub scope: Scope,
    pub text: String,
    pub color: Option<NoteColor>,
    pub sort: SortOrder,
}

/// Souhrnné počty pro dashboard.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoteStats {
    /// Všechny nearchivované lístečky.
    pub total: usize,
    /// Nearchivované a nedokončené.
    pub active: usize,
    /// Dokončené úkoly (nearchivované).
    pub completed: usize,
    /// Právě zobrazené na ploše.
    pub on_desktop: usize,
    pub favorites: usize,
    pub archived: usize,
}

#[derive(Debug, Clone, Default)]
pub struct NoteCollection {
    notes: Vec<Note>,
}

impl NoteCollection {
    pub fn new(mut notes: Vec<Note>) -> Self {
        // Odstraní případné duplicitní ID (poškozená data) a opraví hodnoty.
        let mut seen = std::collections::HashSet::new();
        notes.retain(|n| seen.insert(n.id));
        for note in &mut notes {
            note.sanitize();
        }
        Self { notes }
    }

    pub fn as_slice(&self) -> &[Note] {
        &self.notes
    }

    pub fn len(&self) -> usize {
        self.notes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.notes.is_empty()
    }

    pub fn get(&self, id: Uuid) -> Option<&Note> {
        self.notes.iter().find(|n| n.id == id)
    }

    pub fn get_mut(&mut self, id: Uuid) -> Option<&mut Note> {
        self.notes.iter_mut().find(|n| n.id == id)
    }

    /// Vytvoří nový lísteček a umístí ho kaskádovitě, aby nové lístečky
    /// nepřekrývaly přesně ty předchozí. Vrací jeho ID.
    pub fn create(&mut self, color: NoteColor, pinned: bool) -> Uuid {
        let mut note = Note::new("", color);
        let (x, y) = self.next_cascade_position();
        note.position_x = x;
        note.position_y = y;
        note.is_pinned = pinned;
        let id = note.id;
        self.notes.push(note);
        id
    }

    /// Vloží existující lísteček (např. při "Vrátit zpět" po smazání).
    pub fn insert(&mut self, note: Note) {
        if self.get(note.id).is_none() {
            self.notes.push(note);
        }
    }

    pub fn remove(&mut self, id: Uuid) -> Option<Note> {
        let index = self.notes.iter().position(|n| n.id == id)?;
        Some(self.notes.remove(index))
    }

    fn next_cascade_position(&self) -> (f32, f32) {
        const STEP: f32 = 34.0;
        const SLOTS: usize = 10;
        let occupied = |x: f32, y: f32| {
            self.notes.iter().any(|n| {
                n.is_on_desktop()
                    && (n.position_x - x).abs() < 4.0
                    && (n.position_y - y).abs() < 4.0
            })
        };
        for i in 0..SLOTS {
            let (x, y) = (
                Note::DEFAULT_X + STEP * i as f32,
                Note::DEFAULT_Y + STEP * i as f32,
            );
            if !occupied(x, y) {
                return (x, y);
            }
        }
        let k = (self.notes.len() % SLOTS) as f32;
        (Note::DEFAULT_X + STEP * k, Note::DEFAULT_Y + STEP * k)
    }

    /// Srovná lístečky na ploše kaskádovitě od levého horního rohu hlavní
    /// obrazovky (záchrana lístečků, které se ocitly mimo obrazovku).
    /// Vrací nové pozice zobrazených lístečků.
    pub fn arrange_on_screen(&mut self) -> Vec<(Uuid, f32, f32)> {
        const STEP: f32 = 34.0;
        const PER_COLUMN: usize = 8;
        let mut moved = Vec::new();
        for (i, note) in self
            .notes
            .iter_mut()
            .filter(|n| n.is_on_desktop())
            .enumerate()
        {
            let column = (i / PER_COLUMN) as f32;
            let row = (i % PER_COLUMN) as f32;
            note.position_x = Note::DEFAULT_X + column * (Note::DEFAULT_WIDTH + 24.0) + row * STEP;
            note.position_y = Note::DEFAULT_Y + row * STEP;
            moved.push((note.id, note.position_x, note.position_y));
        }
        moved
    }

    /// ID lístečků, které mají mít otevřené okno na ploše.
    pub fn desktop_ids(&self) -> Vec<Uuid> {
        self.notes
            .iter()
            .filter(|n| n.is_on_desktop())
            .map(|n| n.id)
            .collect()
    }

    /// Zobrazí na ploše všechny nearchivované lístečky. Vrací počet nově zobrazených.
    pub fn show_all(&mut self) -> usize {
        let mut count = 0;
        for note in self
            .notes
            .iter_mut()
            .filter(|n| !n.is_archived && !n.is_visible)
        {
            note.is_visible = true;
            count += 1;
        }
        count
    }

    /// Skryje všechna okna lístečků (obsah zůstává uložen). Vrací počet skrytých.
    pub fn hide_all(&mut self) -> usize {
        let mut count = 0;
        for note in self.notes.iter_mut().filter(|n| n.is_visible) {
            note.is_visible = false;
            count += 1;
        }
        count
    }

    pub fn stats(&self) -> NoteStats {
        let mut s = NoteStats::default();
        for n in &self.notes {
            if n.is_archived {
                s.archived += 1;
                continue;
            }
            s.total += 1;
            if n.is_completed {
                s.completed += 1;
            } else {
                s.active += 1;
            }
            if n.is_visible {
                s.on_desktop += 1;
            }
            if n.is_favorite {
                s.favorites += 1;
            }
        }
        s
    }

    /// Vyfiltruje a seřadí lístečky podle dotazu.
    pub fn query(&self, q: &NoteQuery) -> Vec<&Note> {
        let mut result: Vec<&Note> = self
            .notes
            .iter()
            .filter(|n| match q.scope {
                Scope::All => !n.is_archived,
                Scope::Favorites => n.is_favorite && !n.is_archived,
                Scope::Archived => n.is_archived,
            })
            .filter(|n| q.color.is_none_or(|c| n.color == c))
            .filter(|n| n.matches_query(&q.text))
            .collect();

        let title_key = |n: &Note| super::note::normalize(n.display_title());
        match q.sort {
            SortOrder::NewestFirst => result.sort_by_key(|n| std::cmp::Reverse(n.created_at)),
            SortOrder::OldestFirst => result.sort_by_key(|n| n.created_at),
            SortOrder::RecentlyUpdated => result.sort_by_key(|n| std::cmp::Reverse(n.updated_at)),
            SortOrder::TitleAsc => result.sort_by_cached_key(|n| title_key(n)),
            SortOrder::TitleDesc => {
                result.sort_by_cached_key(|n| title_key(n));
                result.reverse();
            }
        }
        result
    }

    /// Naposledy upravené nearchivované lístečky (pro přehled).
    pub fn recent(&self, limit: usize) -> Vec<&Note> {
        let mut list = self.query(&NoteQuery {
            sort: SortOrder::RecentlyUpdated,
            ..Default::default()
        });
        list.truncate(limit);
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, Utc};

    fn sample() -> NoteCollection {
        let mut c = NoteCollection::default();
        let base = Utc::now();
        let specs = [
            ("Nákupní seznam", NoteColor::Yellow, false, false, false),
            ("Úkoly do školy", NoteColor::Blue, true, false, true),
            ("Archiv", NoteColor::Pink, false, true, false),
            ("Zápisky", NoteColor::Yellow, true, false, false),
        ];
        for (i, (title, color, fav, arch, done)) in specs.into_iter().enumerate() {
            let mut n = Note::new(title, color);
            n.created_at = base + Duration::minutes(i as i64);
            n.updated_at = n.created_at;
            n.is_favorite = fav;
            n.set_archived(arch);
            n.is_completed = done;
            c.insert(n);
        }
        c
    }

    #[test]
    fn create_and_remove() {
        let mut c = NoteCollection::default();
        let id = c.create(NoteColor::Green, true);
        assert_eq!(c.len(), 1);
        let note = c.get(id).unwrap();
        assert!(note.is_pinned && note.is_visible);
        assert_eq!(note.color, NoteColor::Green);
        assert!(c.remove(id).is_some());
        assert!(c.is_empty());
        assert!(c.remove(id).is_none());
    }

    #[test]
    fn new_notes_cascade() {
        let mut c = NoteCollection::default();
        let a = c.create(NoteColor::Yellow, false);
        let b = c.create(NoteColor::Yellow, false);
        let (na, nb) = (c.get(a).unwrap(), c.get(b).unwrap());
        assert_ne!(
            (na.position_x, na.position_y),
            (nb.position_x, nb.position_y)
        );
    }

    #[test]
    fn stats_count_correctly() {
        let s = sample().stats();
        assert_eq!(
            s,
            NoteStats {
                total: 3,
                active: 2,
                completed: 1,
                on_desktop: 3,
                favorites: 2,
                archived: 1,
            }
        );
    }

    #[test]
    fn scopes_filter() {
        let c = sample();
        let all = c.query(&NoteQuery::default());
        assert_eq!(all.len(), 3);
        assert!(all.iter().all(|n| !n.is_archived));
        let fav = c.query(&NoteQuery {
            scope: Scope::Favorites,
            ..Default::default()
        });
        assert_eq!(fav.len(), 2);
        let arch = c.query(&NoteQuery {
            scope: Scope::Archived,
            ..Default::default()
        });
        assert_eq!(arch.len(), 1);
        assert_eq!(arch[0].title, "Archiv");
    }

    #[test]
    fn color_and_text_filters() {
        let c = sample();
        let yellow = c.query(&NoteQuery {
            color: Some(NoteColor::Yellow),
            ..Default::default()
        });
        assert_eq!(yellow.len(), 2);
        let found = c.query(&NoteQuery {
            text: "SKOLY".into(),
            ..Default::default()
        });
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].title, "Úkoly do školy");
    }

    #[test]
    fn sorting() {
        let c = sample();
        let titles = |sort| {
            c.query(&NoteQuery {
                sort,
                ..Default::default()
            })
            .iter()
            .map(|n| n.title.clone())
            .collect::<Vec<_>>()
        };
        assert_eq!(
            titles(SortOrder::NewestFirst),
            ["Zápisky", "Úkoly do školy", "Nákupní seznam"]
        );
        assert_eq!(
            titles(SortOrder::OldestFirst),
            ["Nákupní seznam", "Úkoly do školy", "Zápisky"]
        );
        // Řazení podle názvu ignoruje diakritiku: "Úkoly" patří mezi "U".
        assert_eq!(
            titles(SortOrder::TitleAsc),
            ["Nákupní seznam", "Úkoly do školy", "Zápisky"]
        );
        assert_eq!(
            titles(SortOrder::TitleDesc),
            ["Zápisky", "Úkoly do školy", "Nákupní seznam"]
        );
    }

    #[test]
    fn show_and_hide_all() {
        let mut c = sample();
        assert_eq!(c.desktop_ids().len(), 3);
        assert_eq!(c.hide_all(), 3);
        assert!(c.desktop_ids().is_empty());
        assert_eq!(c.show_all(), 3, "archivované se nezobrazí");
        assert_eq!(c.desktop_ids().len(), 3);
    }

    #[test]
    fn arrange_moves_only_desktop_notes() {
        let mut c = sample();
        let archived = c.query(&NoteQuery {
            scope: Scope::Archived,
            ..Default::default()
        })[0]
            .id;
        for n in c.notes.iter_mut() {
            n.position_x = 50_000.0;
        }
        let moved = c.arrange_on_screen();
        assert_eq!(moved.len(), 3);
        assert!(moved.iter().all(|(_, x, y)| *x < 2000.0 && *y < 2000.0));
        assert_eq!(c.get(archived).unwrap().position_x, 50_000.0);
        let positions: std::collections::HashSet<_> = moved
            .iter()
            .map(|(_, x, y)| (*x as i32, *y as i32))
            .collect();
        assert_eq!(positions.len(), 3, "lístečky se nepřekrývají");
    }

    #[test]
    fn duplicate_ids_are_dropped_on_load() {
        let n = Note::new("x", NoteColor::Yellow);
        let c = NoteCollection::new(vec![n.clone(), n]);
        assert_eq!(c.len(), 1);
    }
}
