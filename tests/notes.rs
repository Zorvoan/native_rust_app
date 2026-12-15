//! Integrační testy modelu: vyhledávání, filtry a řazení nad větší kolekcí.

use chrono::{Duration, Utc};
use lepik::models::{Note, NoteCollection, NoteColor, NoteQuery, Scope, SortOrder};

fn collection() -> NoteCollection {
    let base = Utc::now() - Duration::days(30);
    let data = [
        ("Žádost o stipendium", "Odevzdat do pátku", NoteColor::Blue),
        ("angličtina", "slovíčka lekce 5", NoteColor::Green),
        ("Čtení", "Babička – Božena Němcová", NoteColor::Yellow),
        ("", "lísteček bez názvu", NoteColor::Pink),
        ("Ahoj", "", NoteColor::Yellow),
    ];
    let notes = data
        .iter()
        .enumerate()
        .map(|(i, (title, content, color))| {
            let mut n = Note::new(*title, *color);
            n.content = (*content).to_owned();
            n.created_at = base + Duration::days(i as i64);
            n.updated_at = n.created_at + Duration::days(10 - i as i64);
            n
        })
        .collect();
    NoteCollection::new(notes)
}

fn titles(c: &NoteCollection, q: &NoteQuery) -> Vec<String> {
    c.query(q)
        .into_iter()
        .map(|n| n.display_title().to_owned())
        .collect()
}

#[test]
fn title_sort_ignores_case_and_diacritics() {
    let c = collection();
    let q = NoteQuery {
        sort: SortOrder::TitleAsc,
        ..Default::default()
    };
    assert_eq!(
        titles(&c, &q),
        [
            "Ahoj",
            "angličtina",
            "Bez názvu",
            "Čtení",
            "Žádost o stipendium"
        ]
    );
}

#[test]
fn recently_updated_order() {
    let c = collection();
    let q = NoteQuery {
        sort: SortOrder::RecentlyUpdated,
        ..Default::default()
    };
    // updated_at = base + 10 dní pro všechny → shodné; stabilní řazení zachová pořadí vložení
    assert_eq!(titles(&c, &q).len(), 5);
    assert_eq!(c.recent(2).len(), 2);
}

#[test]
fn search_finds_content_and_title() {
    let c = collection();
    let find = |text: &str| {
        titles(
            &c,
            &NoteQuery {
                text: text.into(),
                ..Default::default()
            },
        )
    };
    assert_eq!(find("nemcova"), ["Čtení"]);
    assert_eq!(find("ZADOST"), ["Žádost o stipendium"]);
    assert_eq!(find("lekce 5"), ["angličtina"]);
    assert_eq!(find("bez nazvu"), ["Bez názvu"]);
    assert!(find("neexistuje").is_empty());
}

#[test]
fn color_filter_combines_with_search() {
    let c = collection();
    let q = NoteQuery {
        color: Some(NoteColor::Yellow),
        text: "ahoj".into(),
        ..Default::default()
    };
    assert_eq!(titles(&c, &q), ["Ahoj"]);
}

#[test]
fn favorites_and_archive_scopes() {
    let mut c = collection();
    let ids: Vec<_> = c.as_slice().iter().map(|n| n.id).collect();
    c.get_mut(ids[0]).unwrap().is_favorite = true;
    c.get_mut(ids[1]).unwrap().is_favorite = true;
    c.get_mut(ids[1]).unwrap().set_archived(true);

    let fav = c.query(&NoteQuery {
        scope: Scope::Favorites,
        ..Default::default()
    });
    assert_eq!(
        fav.len(),
        1,
        "archivované oblíbené se v oblíbených neukazují"
    );
    let arch = c.query(&NoteQuery {
        scope: Scope::Archived,
        ..Default::default()
    });
    assert_eq!(arch.len(), 1);
    let stats = c.stats();
    assert_eq!((stats.total, stats.archived, stats.favorites), (4, 1, 1));
}
