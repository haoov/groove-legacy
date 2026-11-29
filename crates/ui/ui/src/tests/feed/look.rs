//! How the feed stands on the rail's glass: its open runs, its errors, a line's entry.

use groove_gfx::{Color, Fonts};
use groove_types::{TimelineKind, Timestamp};
use groove_ui_kit::base::style::{Role, Styles};
use groove_ui_kit::base::tokens::Tokens;

use super::{fed, on_feed, runs};
use crate::hit::Target;
use crate::tests::{click, window};
use crate::{Ui, view};

/// The quads in `color` the feed drew.
fn grounds(app: &groove_controllers::AppState, ui: &Ui, color: impl Fn(&Styles) -> Color) -> usize {
    let (frame, _) = view(app, ui, window(), &mut Fonts::embedded());
    let feed = crate::layout::Layout::of(window(), ui).sessions;
    let color = color(&Styles::new(app.config.theme(), Tokens::new(1.0)));
    frame.layers()[0]
        .quads
        .iter()
        .filter(|quad| quad.color == color && quad.rect.y >= feed.y && quad.rect.x < feed.right())
        .count()
}

#[test]
fn an_open_run_s_line_is_held_and_its_lines_hang_bare_under_it() {
    let app = runs();
    let mut ui = on_feed();
    let held = |ui: &Ui| grounds(&app, ui, Styles::glass_chosen);
    let shut = held(&ui);
    ui.rail.open = Some(crate::views::rail::RunKey {
        fold: crate::views::rail::Fold::Event(TimelineKind::Commit),
        newest: Timestamp::new(70),
    });
    assert_eq!(
        held(&ui),
        shut + 1,
        "the run's own line, its three lines bare"
    );
}

#[test]
fn an_error_lies_on_its_colour_s_tint() {
    let mut app = fed();
    let tint = |styles: &Styles| styles.row_tint(Role::Bad);
    assert_eq!(grounds(&app, &on_feed(), tint), 0);
    let failed = groove_types::Error::new(groove_types::ErrorKind::Internal, "the walk failed");
    app.errors.push(groove_controllers::Told::now(failed));
    assert_eq!(grounds(&app, &on_feed(), tint), 1);
}

#[test]
fn the_rail_s_head_lights_edge_to_edge_under_the_pointer() {
    let app = fed();
    let layout = crate::layout::Layout::of(window(), &Ui::default());
    let hover = Styles::new(app.config.theme(), Tokens::new(1.0)).glass_hover();
    let lit = Ui {
        hover: Some(Target::RailFold),
        ..Ui::default()
    };
    let (frame, hits) = view(&app, &lit, window(), &mut Fonts::embedded());
    let head = hits.rect_of(&Target::RailFold).expect("the head");
    assert_eq!((head.x, head.w), (layout.sessions.x, layout.sessions.w));
    let ground = frame.layers()[0]
        .quads
        .iter()
        .find(|quad| quad.rect == head && quad.color == hover);
    assert_eq!(ground.expect("lit").shape.radius, 0.0, "square");
}

#[test]
fn a_line_under_the_pointer_floats_its_entry_the_pointer_reaches_it_and_its_copy_copies_it() {
    let app = fed();
    let line = Target::FeedLine(Some(groove_types::SessionId::new("b")), Timestamp::new(20));
    let mut ui = Ui {
        hover: Some(line.clone()),
        ..on_feed()
    };
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let copy = hits
        .regions()
        .iter()
        .find_map(|(rect, target)| match target {
            Target::FeedCopy(text) => Some((*rect, text.clone())),
            _ => None,
        });
    let (button, text) = copy.expect("the entry's copy button");
    assert!(text.contains("push fix/two"), "{text}");
    let rail = crate::layout::Layout::of(window(), &ui).sessions;
    assert!(button.x > rail.right(), "beside the rail");
    let y = hits.rect_of(&line).expect("the line").y + 2.0;
    for x in [rail.right() - 1.0, rail.right() + 2.0] {
        assert_eq!(
            hits.at(x, y).as_ref(),
            Some(&line),
            "the hover holds at {x}"
        );
    }
    let acted = click(button, &mut ui, &app, &hits);
    let copied = acted.iter().any(|one| {
        matches!(one, groove_controllers::Command::Cluster(
            groove_controllers::cluster::Command::CopyValue { text: copied }
        ) if *copied == text)
    });
    assert!(copied, "{acted:?}");
}
