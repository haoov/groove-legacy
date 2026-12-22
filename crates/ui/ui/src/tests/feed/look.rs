//! A feed line's entry, floating beside the rail.

use groove_gfx::Fonts;
use groove_types::Timestamp;

use super::{fed, on_feed};
use crate::hit::Target;
use crate::tests::{click, window};
use crate::{Ui, view};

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
