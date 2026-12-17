//! A grid row draws only characters every mono face carries.

use groove_gfx::{Family, Font, Fonts, Frame, Rect, Weight};
use groove_types::chat::Heard;

use super::mr::acts::{on_mr, owned};
use super::overview::overview;
use super::plan::{planned, two_steps};
use crate::hit::{Hits, Target};
use crate::tests::chat::{chat_ui, ran, talking};
use crate::tests::window;

type Room = fn(&Hits) -> Rect;

/// The non-ASCII mono characters `frame` draws inside `room`.
fn drawn(frame: &Frame, room: Rect) -> String {
    let runs = frame.layers().iter().flat_map(|one| one.texts.iter());
    let mono = runs.filter(|run| run.style.font == Font::Mono);
    let inside = mono.filter(|run| room.contains(run.x + 1.0, run.y + 1.0));
    inside
        .flat_map(|run| run.text.chars().filter(|one| !one.is_ascii()))
        .collect()
}

/// The Kubernetes list's rows, its header and its band over them.
fn listed(hits: &Hits) -> Rect {
    let rows = hits.listed().room;
    let top = hits
        .rect_of(&Target::ResourcePin)
        .map_or(rows.y, |one| one.y);
    Rect {
        y: top,
        h: rows.bottom() - top,
        ..rows
    }
}

/// A conversation with every kind of row, its steps and its sent agent open.
fn talked() -> (groove_controllers::AppState, crate::Ui) {
    let app = talking(vec![
        Heard::You("go".into()),
        Heard::Said("- one\n- two\n\n> quoted".into()),
        ran("cargo test"),
        Heard::Edit {
            id: "e1".into(),
            path: "/elsewhere/src/lib.rs".into(),
            created: true,
        },
        Heard::Subagent {
            id: "s1".into(),
            kind: "Explore".into(),
            task: "find it".into(),
        },
        Heard::Proposed {
            id: "p1".into(),
            line: "ls".into(),
            reason: Some("look".into()),
        },
        Heard::Failed("it broke\nbecause".into()),
        Heard::Interrupted,
        Heard::Queued("then".into()),
    ]);
    let mut ui = chat_ui();
    ui.agent.opened.extend(["cargo test".into(), "s1".into()]);
    (app, ui)
}

#[test]
fn a_grid_row_draws_only_characters_the_mono_faces_carry() {
    let mut planned_app = talking(Vec::new());
    planned(&mut planned_app, two_steps());
    let (chat_app, chat) = talked();
    let (list_app, list) = crate::tests::resources::listing();
    let panes: [(_, _, Room); 4] = [
        (chat_app, chat, |hits| hits.chat().room),
        (planned_app, overview(), |hits| hits.overview().room),
        (owned(), on_mr(), |hits| hits.forge().room),
        (list_app, list, listed),
    ];
    let mut seen = String::new();
    for (app, ui, room) in panes {
        let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
        seen.push_str(&drawn(&frame, room(&hits)));
    }
    assert!(seen.contains('─'), "the panes drew their rules: {seen}");
    let mut fonts = Fonts::embedded();
    let mut missing = Vec::new();
    for family in [Family::Plex, Family::JetBrainsMono, Family::Lilex] {
        fonts.set_mono(family);
        for weight in [Weight::Light, Weight::Regular] {
            let lacks = seen
                .chars()
                .filter(|one| !fonts.covers(&one.to_string(), weight));
            missing.extend(lacks.map(|one| (family, weight, one)));
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}
