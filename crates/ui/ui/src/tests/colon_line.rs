//! Groove's `:` line in the command line's band: commands as words, completed and run.

use groove_controllers::{Command, session};
use groove_types::{SessionId, WorktreeId};

use super::{full_app, press, typed, window};
use crate::Ui;
use crate::input::{Key, Modifiers};
use crate::palette::line;
use crate::views::session::agent_pane::Band;
use groove_gfx::Fonts;

const ALT_SHIFT: Modifiers = Modifiers {
    ctrl: false,
    shift: true,
    alt: true,
};

fn names(app: &groove_controllers::AppState, ui: &Ui) -> Vec<String> {
    let rows = line::rows(app, &ui.agent.command.text());
    rows.into_iter().map(|one| one.name).collect()
}

fn opened(app: &groove_controllers::AppState) -> Ui {
    let mut ui = Ui::default();
    press(Key::Char(';'), ALT_SHIFT, &mut ui, app);
    assert!(
        ui.prompting() && ui.agent.band == Band::Command,
        "alt+: opens the `:` line"
    );
    ui
}

#[test]
fn the_line_offers_the_commands_its_words_begin_and_tab_takes_the_next_word() {
    let app = full_app();
    let mut ui = opened(&app);
    typed("session p", &mut ui, &app);
    assert_eq!(names(&app, &ui), ["session pause"]);
    press(Key::Tab, Modifiers::default(), &mut ui, &app);
    assert_eq!(ui.agent.command.text(), "session pause ");
    let mut ui = opened(&app);
    typed("wor", &mut ui, &app);
    press(Key::Tab, Modifiers::default(), &mut ui, &app);
    assert_eq!(ui.agent.command.text(), "worktree ", "one word at a time");
}

#[test]
fn enter_runs_a_whole_line_and_gives_the_keys_back_to_the_agent_s_line() {
    let app = full_app();
    let mut ui = opened(&app);
    typed("session pause", &mut ui, &app);
    let ran = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert!(
        matches!(
            ran.as_slice(),
            [Command::Session(session::Command::Place { .. })]
        ),
        "{ran:?}"
    );
    assert_eq!(
        ui.input(),
        Some(Band::Agent),
        "the band goes back to the agent's line"
    );
    assert_eq!(ui.focus, crate::Focus::Drawer);
}

#[test]
fn enter_on_an_unfinished_line_takes_the_chosen_row_and_runs_nothing() {
    let app = full_app();
    let mut ui = opened(&app);
    typed("worktree close ", &mut ui, &app);
    assert_eq!(names(&app, &ui)[0], "kiwi/explorer/alpha");
    let ran = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert!(ran.is_empty(), "{ran:?}");
    assert_eq!(
        ui.agent.command.text(),
        "worktree close kiwi/explorer/alpha "
    );
    assert!(ui.prompting());
}

#[test]
fn an_argument_and_a_flag_make_the_flow_s_command() {
    let app = full_app();
    let mut ui = opened(&app);
    typed("worktree close --force kiwi/explorer/alpha", &mut ui, &app);
    let ran = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    let closed = session::Command::CloseWorktree {
        session: SessionId::new("a"),
        worktree: WorktreeId::new("wt-1"),
        force: true,
    };
    assert_eq!(ran, [Command::Session(closed)]);
}

#[test]
fn a_word_that_fits_no_option_runs_nothing() {
    let app = full_app();
    let mut ui = opened(&app);
    typed("worktree close nowhere", &mut ui, &app);
    let ran = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert!(ran.is_empty(), "{ran:?}");
}

#[test]
fn a_word_that_begins_no_command_searches_them_all() {
    let app = full_app();
    let mut ui = opened(&app);
    typed("pause", &mut ui, &app);
    assert!(
        names(&app, &ui).contains(&"session pause".to_string()),
        "{:?}",
        names(&app, &ui)
    );
}

#[test]
fn alt_a_turns_the_band_to_the_agent_s_line_and_each_keeps_its_text() {
    let app = full_app();
    let mut ui = opened(&app);
    typed("diff", &mut ui, &app);
    press(Key::Char('a'), crate::tests::ALT, &mut ui, &app);
    assert!(ui.prompting() && ui.agent.band == Band::Agent);
    typed("hi", &mut ui, &app);
    assert_eq!(ui.agent.prompt.text(), "hi");
    assert_eq!(ui.agent.command.text(), "diff");
}

#[test]
fn a_short_command_line_grows_to_hold_the_rows_it_lists() {
    use crate::hit::Target;
    let app = full_app();
    let mut ui = opened(&app);
    ui.split.manual = groove_ui_kit::base::tokens::MANUAL_MIN;
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let band = hits.rect_of(&Target::Prompt).expect("the band");
    for at in [0, 9] {
        let row = hits.rect_of(&Target::Offered(at)).expect("a listed row");
        assert!(
            band.contains(row.x + 1.0, row.y + 1.0),
            "row {at} in the band"
        );
    }
}

#[test]
fn the_colon_line_reads_the_diff_against_the_base_or_the_local_changes() {
    let app = full_app();
    let mut ui = opened(&app);
    typed("diff local", &mut ui, &app);
    let asked = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    let mode = groove_types::DiffMode::Working;
    let set = groove_controllers::workspace::Command::SetMode { mode };
    assert_eq!(asked, [Command::Workspace(set)]);
    assert_eq!(ui.session.view, crate::views::session::View::Diff);
}

#[test]
fn the_agent_s_line_is_the_drawer_s_first_input_and_esc_comes_back_to_it() {
    let app = full_app();
    let ui = Ui::default();
    assert_eq!(ui.input(), Some(Band::Agent));
    let mut ui = opened(&app);
    typed("sess", &mut ui, &app);
    press(Key::Escape, Modifiers::default(), &mut ui, &app);
    assert_eq!(
        ui.input(),
        Some(Band::Command),
        "the first esc stops typing"
    );
    press(Key::Escape, Modifiers::default(), &mut ui, &app);
    assert_eq!(
        ui.input(),
        Some(Band::Agent),
        "the second leaves the : line"
    );
    assert_eq!(ui.agent.command.text(), "sess", "its draft kept");
    let mut app = app;
    let session = app.session.selected.clone().expect("a session");
    app.shell.reserve(&session);
    ui.set_input(None);
    press(Key::Escape, super::ALT, &mut ui, &app);
    press(Key::Escape, Modifiers::default(), &mut ui, &app);
    assert_eq!(ui.input(), Some(Band::Agent), "esc in a terminal's NORMAL");
    assert_eq!(ui.focus, crate::Focus::Drawer);
}

#[test]
fn colon_opens_the_line_from_a_pane_in_normal() {
    let app = full_app();
    let mut ui = Ui {
        focus: crate::Focus::Middle,
        ..Ui::default()
    };
    assert_eq!(ui.key_mode(&app), crate::KeyMode::Normal);
    press(Key::Char(':'), Modifiers::default(), &mut ui, &app);
    assert!(ui.prompting() && ui.agent.band == Band::Command);
}
