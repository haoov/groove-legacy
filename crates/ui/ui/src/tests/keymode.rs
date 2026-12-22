//! NORMAL and INSERT: a bare key commands until `i`, and the mode stays with its region.

use groove_controllers::{Command, workspace};
use groove_types::{Caret, Edit, Motion};

use super::diff::opened;
use super::{ALT, full_app, press};
use crate::input::{Key, Modifiers};
use crate::views::session::View;
use crate::{Focus, KeyMode, Ui};

const PLAIN: Modifiers = Modifiers {
    ctrl: false,
    shift: false,
    alt: false,
};

fn on_code() -> Ui {
    let mut ui = Ui::default();
    ui.session.view = View::Diff;
    ui.focus = Focus::Middle;
    ui
}

fn edited(commands: &[Command]) -> Option<&Edit> {
    match commands.first() {
        Some(Command::Workspace(workspace::Command::Edit(edit))) => Some(edit),
        _ => None,
    }
}

#[test]
fn the_code_opens_in_normal_and_types_from_i_until_esc() {
    let mut app = opened();
    let buffer = &mut app.workspace.active_mut().expect("a file").new;
    buffer.edit(&Edit::Move(Motion::To(Caret::new(0, 3))));
    let mut ui = on_code();
    assert_eq!(ui.key_mode(&app), KeyMode::Normal);
    for key in [Key::Char('Q'), Key::Enter, Key::Backspace, Key::Tab] {
        assert!(
            press(key, PLAIN, &mut ui, &app).is_empty(),
            "{key:?} edits nothing"
        );
    }
    press(Key::Char('i'), PLAIN, &mut ui, &app);
    assert_eq!(ui.key_mode(&app), KeyMode::Insert);
    let typed = press(Key::Char('x'), PLAIN, &mut ui, &app);
    assert_eq!(edited(&typed), Some(&Edit::Insert("x".into())));
    let left = press(Key::Escape, PLAIN, &mut ui, &app);
    let back = Edit::Move(Motion::To(Caret::new(0, 2)));
    assert_eq!(edited(&left), Some(&back), "esc steps back onto a letter");
    assert_eq!(ui.key_mode(&app), KeyMode::Normal);
    assert!(press(Key::Char('Q'), PLAIN, &mut ui, &app).is_empty());
}

#[test]
fn normal_keys_move_the_caret_and_g_takes_it_to_an_end() {
    let app = opened();
    let mut ui = on_code();
    let down = (0..5)
        .map(|_| press(Key::Char('j'), PLAIN, &mut ui, &app))
        .find(|one| !one.is_empty())
        .expect("j reaches a line");
    let Some(Edit::Move(Motion::To(to))) = edited(&down) else {
        panic!("{down:?}");
    };
    assert!(to.line > 0, "a line further down");
    let end = press(Key::Char('$'), PLAIN, &mut ui, &app);
    assert_eq!(edited(&end), Some(&Edit::Move(Motion::LineEnd)));
    press(Key::Char('g'), PLAIN, &mut ui, &app);
    let top = press(Key::Char('g'), PLAIN, &mut ui, &app);
    let first = Edit::Move(Motion::To(Caret::new(0, 0)));
    assert_eq!(edited(&top), Some(&first));
}

#[test]
fn the_keys_leaving_a_region_take_it_back_to_normal() {
    let app = opened();
    let mut ui = on_code();
    press(Key::Char('i'), PLAIN, &mut ui, &app);
    ui.focus = Focus::Rail;
    ui.settle(&app);
    ui.focus = Focus::Middle;
    ui.settle(&app);
    assert_eq!(ui.key_mode(&app), KeyMode::Normal, "nothing carried over");
}

#[test]
fn a_terminal_opens_in_normal_types_from_i_and_alt_esc_holds_its_keys_back() {
    let mut app = full_app();
    let session = app.session.selected.clone().expect("a session");
    app.shell.reserve(&session);
    let mut ui = Ui {
        focus: Focus::Drawer,
        ..Ui::default()
    };
    ui.set_input(None);
    assert_eq!(ui.key_mode(&app), KeyMode::Normal);
    assert!(press(Key::Char('x'), PLAIN, &mut ui, &app).is_empty());
    press(Key::Char('i'), PLAIN, &mut ui, &app);
    assert_eq!(ui.key_mode(&app), KeyMode::Insert);
    assert!(
        !press(Key::Char('x'), PLAIN, &mut ui, &app).is_empty(),
        "x types"
    );
    press(Key::Escape, ALT, &mut ui, &app);
    assert_eq!(ui.key_mode(&app), KeyMode::Normal);
}

#[test]
fn j_walks_the_rail_as_the_arrow_does() {
    let mut app = super::rail_drag::four();
    app.session.selected = Some(groove_types::SessionId::new("c"));
    let mut ui = Ui {
        focus: Focus::Rail,
        ..Ui::default()
    };
    let held = |ui: &Ui| super::rail_keys::held(&app, ui);
    let (was, mut arrowed) = (held(&ui), ui.clone());
    press(Key::Down, PLAIN, &mut arrowed, &app);
    press(Key::Char('j'), PLAIN, &mut ui, &app);
    assert_ne!(held(&ui), was);
    assert_eq!(held(&ui), held(&arrowed));
}

#[test]
fn the_status_line_names_the_key_mode() {
    let app = opened();
    let mut ui = on_code();
    let said = |ui: &Ui| {
        let (frame, _) = crate::view(
            &app,
            ui,
            super::window(),
            &mut groove_gfx::Fonts::embedded(),
        );
        super::all_texts(&frame)
    };
    assert!(said(&ui).iter().any(|one| one == "NORMAL"));
    press(Key::Char('i'), PLAIN, &mut ui, &app);
    assert!(said(&ui).iter().any(|one| one == "INSERT"));
}

#[test]
fn ctrl_d_takes_the_caret_half_a_page_down_and_ctrl_u_back() {
    let text: String = (0..200).map(|at| format!("line {at}\n")).collect();
    let mut app = opened();
    super::shows(&mut app, "src/long.rs", &text, &text);
    let mut ui = super::on_file();
    let ctrl = Modifiers {
        ctrl: true,
        ..PLAIN
    };
    let down = press(Key::Char('d'), ctrl, &mut ui, &app);
    let Some(Edit::Move(Motion::To(to))) = edited(&down) else {
        panic!("a move: {down:?}");
    };
    assert!(to.line > 1 && to.line < 199, "half a page: {to:?}");
    let open = app.workspace.active_mut().expect("the open file");
    open.new.edit(&Edit::Move(Motion::To(*to)));
    let up = press(Key::Char('u'), ctrl, &mut ui, &app);
    let back = Edit::Move(Motion::To(Caret::new(0, 0)));
    assert_eq!(edited(&up), Some(&back));
}

#[test]
fn ctrl_d_on_the_rail_moves_its_selection() {
    let mut app = super::rail_drag::four();
    app.session.selected = Some(groove_types::SessionId::new("c"));
    let mut ui = Ui {
        focus: Focus::Rail,
        ..Ui::default()
    };
    let ctrl = Modifiers {
        ctrl: true,
        ..PLAIN
    };
    let was = super::rail_keys::held(&app, &ui);
    assert!(press(Key::Char('d'), ctrl, &mut ui, &app).is_empty());
    assert_ne!(super::rail_keys::held(&app, &ui), was);
}

#[test]
fn the_code_stays_in_normal_when_the_keys_come_from_the_agent_s_line() {
    let app = opened();
    let mut ui = on_code();
    ui.set_input(Some(crate::views::session::agent_pane::Band::Agent));
    ui.focus = Focus::Drawer;
    assert_eq!(ui.key_mode(&app), KeyMode::Insert, "the line types");
    ui.focus = Focus::Middle;
    ui.settle(&app);
    assert_eq!(ui.key_mode(&app), KeyMode::Normal);
    assert!(press(Key::Char('Q'), PLAIN, &mut ui, &app).is_empty());
    press(Key::Char('i'), PLAIN, &mut ui, &app);
    press(Key::Escape, PLAIN, &mut ui, &app);
    assert_eq!(ui.key_mode(&app), KeyMode::Normal, "esc stops typing");
}

#[test]
fn alt_shift_j_and_k_go_between_the_middle_and_the_terminal_while_typing() {
    let mut app = opened();
    let session = app.session.selected.clone().expect("a session");
    app.shell.reserve(&session);
    let mut ui = on_code();
    press(Key::Char('i'), PLAIN, &mut ui, &app);
    let alt_shift = Modifiers {
        alt: true,
        shift: true,
        ctrl: false,
    };
    press(Key::Char('J'), alt_shift, &mut ui, &app);
    assert_eq!(ui.focus, Focus::Drawer, "down to the terminal");
    press(Key::Char('K'), alt_shift, &mut ui, &app);
    assert_eq!(ui.focus, Focus::Middle, "up to the code");
}

#[test]
fn alt_shift_k_from_the_agent_s_line_hands_the_conversation_the_keys_and_keeps_the_line() {
    let app = full_app();
    let mut ui = Ui::default();
    press(Key::Char('a'), ALT, &mut ui, &app);
    assert!(ui.on_line());
    let alt_shift = Modifiers {
        alt: true,
        shift: true,
        ctrl: false,
    };
    press(Key::Char('K'), alt_shift, &mut ui, &app);
    assert_eq!((ui.focus, ui.session.view), (Focus::Middle, View::Agent));
    assert!(ui.prompting(), "the drawer keeps its line");
    press(Key::Char('J'), alt_shift, &mut ui, &app);
    assert!(ui.on_line(), "back down on the same line");
}

#[test]
fn the_diff_with_the_keys_opens_the_file_it_shows_at_its_first_change() {
    use groove_types::Selection;
    let mut app = full_app();
    super::shows(&mut app, "src/model.py", "class Quote:\n", "class Quote:\n");
    super::changed_files(&mut app, &[("src/cache.py", "a\nb\n", "a\nc\n")]);
    let mut ui = Ui::default();
    ui.session.view = View::Diff;
    assert_eq!(
        ui.region(&app),
        crate::Region::Reading,
        "no key moves a hidden file"
    );
    let open = workspace::Command::OpenFile {
        path: "src/cache.py".into(),
        at: Some(Selection::at(Caret::new(1, 0))),
    };
    let asked = crate::frame_commands(&app, &ui, crate::tests::window());
    assert!(asked.contains(&Command::Workspace(open)), "{asked:?}");
    ui.focus = Focus::Sidebar;
    let asked = crate::frame_commands(&app, &ui, crate::tests::window());
    assert!(!asked.iter().any(|one| one.id() == "workspace.open_file"));
}

#[test]
fn j_through_a_short_line_comes_back_to_the_column_it_left() {
    let mut app = opened();
    let open = app.workspace.active_mut().expect("the open file");
    open.new.edit(&Edit::Move(Motion::To(Caret::new(0, 0))));
    open.new
        .edit(&Edit::Insert("one two three\n\nfour five six\n".into()));
    open.new.edit(&Edit::Move(Motion::To(Caret::new(0, 9))));
    let mut ui = on_code();
    ui.session.view = View::Files;
    let moved = |app: &mut groove_controllers::AppState, ui: &mut Ui| {
        let sent = press(Key::Char('j'), PLAIN, ui, app);
        let Some(Edit::Move(Motion::To(to))) = edited(&sent).cloned() else {
            panic!("{sent:?}");
        };
        let open = app.workspace.active_mut().expect("the open file");
        open.new.edit(&Edit::Move(Motion::To(to)));
        to
    };
    assert_eq!(moved(&mut app, &mut ui), Caret::new(1, 0), "the empty line");
    assert_eq!(
        moved(&mut app, &mut ui),
        Caret::new(2, 9),
        "the column it left"
    );
}

#[test]
fn w_e_and_f_select_on_the_code_and_y_copies_the_letter_under_the_caret() {
    let app = opened();
    let mut ui = on_code();
    let at = |column| Motion::To(Caret::new(0, column));
    let selects = |from, to| vec![Edit::Move(at(from)), Edit::Extend(at(to))];
    let mut edits = |key: char| -> Vec<Edit> {
        let sent = press(Key::Char(key), PLAIN, &mut ui, &app);
        let edit = |one: Command| match one {
            Command::Workspace(workspace::Command::Edit(edit)) => Some(edit),
            _ => None,
        };
        sent.into_iter().filter_map(edit).collect()
    };
    assert_eq!(
        edits('w'),
        selects(6, 3),
        "the next word, the caret on its first letter"
    );
    assert_eq!(
        edits('e'),
        selects(0, 1),
        "the word, the caret on its last letter"
    );
    edits('f');
    assert_eq!(edits('('), selects(0, 6), "up to the letter");
    let copied = press(Key::Char('y'), PLAIN, &mut ui, &app);
    let text = "f".to_string();
    assert_eq!(
        copied,
        [Command::Workspace(workspace::Command::CopyText { text })]
    );
}

#[test]
fn v_extends_the_code_s_selection_shift_v_takes_whole_lines_and_ma_selects_brackets() {
    let app = opened();
    let mut ui = on_code();
    let at = |column| Motion::To(Caret::new(0, column));
    let selects = |from, to| vec![Edit::Move(at(from)), Edit::Extend(at(to))];
    let edits = |keys: &str, ui: &mut Ui| -> Vec<Edit> {
        let sent = keys
            .chars()
            .flat_map(|one| press(Key::Char(one), PLAIN, ui, &app));
        let edit = |one: Command| match one {
            Command::Workspace(workspace::Command::Edit(edit)) => Some(edit),
            _ => None,
        };
        sent.filter_map(edit).collect()
    };
    edits("v", &mut ui);
    assert_eq!(ui.key_mode(&app), KeyMode::Visual { rows: false });
    assert_eq!(
        edits("e", &mut ui),
        selects(0, 1),
        "the anchor kept, the head moved"
    );
    assert_eq!(edits("V", &mut ui), selects(0, 10), "the whole line");
    let copied = press(Key::Char('y'), PLAIN, &mut ui, &app);
    let text = "fn one() {}".to_string();
    assert_eq!(
        copied,
        [Command::Workspace(workspace::Command::CopyText { text })]
    );
    assert_eq!(ui.key_mode(&app), KeyMode::Normal, "y leaves VISUAL");
    assert_eq!(edits("ma(", &mut ui), selects(6, 7), "the next brackets");
    assert_eq!(edits("ma{", &mut ui), selects(9, 10));
    assert!(edits("mi(", &mut ui).is_empty(), "nothing inside");
}

#[test]
fn a_line_takes_the_code_s_normal_and_visual_keys() {
    use crate::views::session::agent_pane::Band;
    let mut app = full_app();
    let session = app.session.selected.clone().expect("a session");
    app.shell.reserve(&session);
    let mut ui = Ui::default();
    ui.settle(&app);
    let keys = |text: &str, ui: &mut Ui| {
        let mut sent = Vec::new();
        for one in text.chars() {
            sent = press(Key::Char(one), PLAIN, ui, &app);
        }
        sent
    };
    keys(" ahello (big) world", &mut ui);
    assert_eq!(ui.input(), Some(Band::Agent));
    press(Key::Escape, PLAIN, &mut ui, &app);
    let copied = |text: &str| {
        let text = text.to_string();
        vec![Command::Workspace(workspace::Command::CopyText { text })]
    };
    assert_eq!(
        keys("0wy", &mut ui),
        copied("("),
        "w lands on the next word"
    );
    assert_eq!(keys("0vey", &mut ui), copied("hello"), "v then e extends");
    assert_eq!(ui.key_mode(&app), KeyMode::Normal, "y leaves VISUAL");
    assert_eq!(keys("0mi(y", &mut ui), copied("big"));
    assert_eq!(keys("0f(;y", &mut ui), copied("("));
    keys("V", &mut ui);
    assert_eq!(ui.key_mode(&app), KeyMode::Visual { rows: true });
    press(Key::Escape, PLAIN, &mut ui, &app);
    keys("A!", &mut ui);
    assert_eq!(
        ui.agent.prompt.text(),
        "hello (big) world!",
        "A types at the end"
    );
}

#[test]
fn d_x_c_r_u_o_and_p_edit_a_line_s_selection_and_a_commit_refuses_them() {
    let mut app = full_app();
    let session = app.session.selected.clone().expect("a session");
    app.shell.reserve(&session);
    let mut ui = Ui::default();
    ui.settle(&app);
    let keys = |text: &str, ui: &mut Ui| {
        let mut sent = Vec::new();
        for one in text.chars() {
            sent = press(Key::Char(one), PLAIN, ui, &app);
        }
        sent
    };
    keys(" ahello big world", &mut ui);
    press(Key::Escape, PLAIN, &mut ui, &app);
    let text = |ui: &Ui| ui.agent.prompt.text();
    assert!(keys("0wd", &mut ui).is_empty(), "d leaves the clipboard");
    assert_eq!(text(&ui), "hello  world", "d deletes the selection");
    keys("u", &mut ui);
    assert_eq!(text(&ui), "hello big world", "u undoes");
    keys("U", &mut ui);
    assert_eq!(text(&ui), "hello  world", "U redoes");
    keys("u0wcBIG", &mut ui);
    press(Key::Escape, PLAIN, &mut ui, &app);
    assert_eq!(text(&ui), "hello BIG world", "c cuts and types");
    keys("0rx", &mut ui);
    assert_eq!(text(&ui), "xello BIG world", "r writes its letter over");
    keys("onext", &mut ui);
    press(Key::Escape, PLAIN, &mut ui, &app);
    assert_eq!(text(&ui), "xello BIG world\nnext", "o opens a line below");
    let cut = Command::Workspace(workspace::Command::CopyText {
        text: "xello".into(),
    });
    assert_eq!(keys("ggex", &mut ui), [cut], "x cuts to the clipboard");
    assert_eq!(text(&ui), " BIG world\nnext");
    let read = Command::Workspace(workspace::Command::ReadClipboard);
    assert_eq!(keys("p", &mut ui), [read], "p reads the clipboard in");

    let mut app = opened();
    let mut ui = on_code();
    let sent = press(Key::Char('d'), PLAIN, &mut ui, &app);
    let delete = Command::Workspace(workspace::Command::Edit(Edit::Delete));
    assert_eq!(
        sent.last(),
        Some(&delete),
        "d deletes on the code: {sent:?}"
    );
    app.workspace.commit = Some(groove_types::CommitEntry {
        sha: "3f2a91c0".into(),
        short_sha: "3f2a91c".into(),
        message: "fix(ui): light tints\n".into(),
        author: "Alex".into(),
        at: groove_types::Timestamp::new(0),
        is_base: false,
    });
    assert_eq!(ui.region(&app), crate::Region::Code, "still the code");
    let refused = press(Key::Char('d'), PLAIN, &mut ui, &app);
    assert!(
        refused.is_empty(),
        "a commit refuses the verbs: {refused:?}"
    );
}
