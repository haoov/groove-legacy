//! The regions, each ending on its status line, and the tabs and grounds they hold.

use groove_gfx::{Color, Fonts, Frame, Rect};
use groove_ui_kit::base::style::Styles;
use groove_ui_kit::base::tokens::Tokens;

use crate::hit::Target;
use crate::layout::Layout;
use crate::tests::{full_app, window};
use crate::views::session::View;
use crate::{Ui, view};

/// Each quad of the frame in `color`, with its layer and its place in that layer.
fn quads(frame: &Frame, color: Color) -> Vec<(usize, usize, Rect)> {
    let layers = frame.layers().iter().enumerate();
    let all =
        layers.flat_map(|(at, one)| one.quads.iter().enumerate().map(move |(i, q)| (at, i, q)));
    all.filter(|(_, _, quad)| quad.color == color)
        .map(|(at, i, quad)| (at, i, quad.rect))
        .collect()
}

#[test]
fn every_region_ends_on_its_status_line() {
    let app = full_app();
    let ui = Ui::default();
    let (frame, _) = view(&app, &ui, window(), &mut Fonts::embedded());
    let layout = Layout::of(window(), &ui);
    let styles = Styles::new(app.config.theme(), Tokens::new(1.0));
    let lines = quads(&frame, styles.glass_card());
    let bar = Tokens::new(1.0).bar;
    let regions = [
        ("rail", layout.sessions),
        ("middle", layout.agent),
        ("sidebar", layout.sidebar),
        ("drawer", layout.manual),
    ];
    for (name, region) in regions {
        let inside = region.pad(groove_gfx::Edges::all(Tokens::new(1.0).hairline));
        let foot = |rect: &Rect| *rect == Rect::new(inside.x, inside.bottom() - bar, inside.w, bar);
        assert!(
            lines.iter().any(|(_, _, one)| foot(one)),
            "{name}: its line at its foot"
        );
    }
}

#[test]
fn a_set_of_tabs_stands_edge_to_edge_and_the_chosen_one_stands_on_its_own_ground() {
    let app = full_app();
    let mut ui = Ui::default();
    ui.session.view = View::Diff;
    ui.focus = crate::Focus::Middle;
    let (frame, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    use crate::views::session::Mode;
    let at = |group: Mode| hits.rect_of(&Target::ModeTab(group)).expect("a tab");
    let (overview, agent, change) = (at(Mode::Overview), at(Mode::Agent), at(Mode::Change));
    assert!(
        (overview.right() - agent.x).abs() < 0.5 && (agent.right() - change.x).abs() < 0.5,
        "no gap between them"
    );
    let held: Vec<String> = frame
        .layers()
        .iter()
        .flat_map(|one| one.texts.iter())
        .filter(|one| change.contains(one.x + 0.5, one.y + one.height / 2.0))
        .map(|one| one.text.clone())
        .collect();
    assert_eq!(held, ["CHANGE"], "the chosen tab's word in capitals alone");
    let grounds = |tab: Rect| {
        let mut quads = frame.layers().iter().flat_map(|one| one.quads.iter());
        let middle = (tab.x + tab.w / 2.0, tab.y + tab.h / 2.0);
        let within = |one: Rect| one.w <= tab.w + 0.5 && one.contains(middle.0, middle.1);
        quads.any(|one| within(one.rect))
    };
    assert!(grounds(change), "the chosen tab stands on its own ground");
    assert!(!grounds(agent), "another tab stands on none");
}

#[test]
fn the_defense_themes_lay_a_hex_lattice_on_the_deep_ground_and_the_others_none() {
    let lattice_in = |theme: groove_types::ThemeName| {
        let mut app = crate::tests::agent::sourced(full_app(), true, true);
        let mut config = app.config.config.clone().expect("a config");
        config.ui.theme = theme;
        app.config.config = Some(config);
        let ui = Ui::default();
        let (frame, _) = view(&app, &ui, window(), &mut Fonts::embedded());
        let color = Styles::new(theme, Tokens::new(1.0)).lattice();
        let unders = frame.layers().iter().flat_map(|one| one.under.iter());
        let laid: Vec<Rect> = unders
            .filter(|(_, c, shape)| Some(*c) == color && shape.lattice > 0.0)
            .map(|(rect, ..)| *rect)
            .collect();
        (laid, Layout::of(window(), &ui))
    };
    for theme in [
        groove_types::ThemeName::Defense,
        groove_types::ThemeName::DefenseLight,
    ] {
        let (laid, layout) = lattice_in(theme);
        assert!(
            laid.iter()
                .any(|one| one.intersect(layout.agent) == layout.agent),
            "{theme:?}: the lattice runs behind the agent's screen too"
        );
    }
    let (none, _) = lattice_in(groove_types::ThemeName::Retro);
    assert!(none.is_empty(), "no other theme lays one");
}

#[test]
fn a_boundary_is_grabbed_on_the_border_the_user_sees() {
    use crate::layout::Edge;
    let app = full_app();
    let ui = Ui::default();
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let layout = Layout::of(window(), &ui);
    let at = |edge: Edge| hits.rect_of(&Target::Split(edge)).expect("its band");
    let across = |band: Rect, x: f32| band.x <= x && band.right() >= x;
    assert!(
        across(at(Edge::Rail), layout.sessions.right()),
        "the rail's border"
    );
    assert!(
        across(at(Edge::Aside), layout.sidebar.x),
        "the sidebar's border"
    );
}

#[test]
fn signals_fire_across_the_lattice_only_while_the_session_s_agent_works() {
    use groove_types::{AgentStatus, SessionActivity, SessionId, ThemeName, Timestamp};
    let lit = |theme: ThemeName, status: AgentStatus| {
        let mut app = crate::tests::agent::sourced(full_app(), true, true);
        let mut config = app.config.config.clone().expect("a config");
        config.ui.theme = theme;
        app.config.config = Some(config);
        let id = app
            .session
            .selected
            .clone()
            .unwrap_or_else(|| SessionId::new("a"));
        let activity = SessionActivity {
            status,
            changed_at: Timestamp::new(0),
            seen_at: None,
        };
        let agent = groove_controllers::agent_service::Agent {
            stream: None,
            permissions: Vec::new(),
            commands: Vec::new(),
            limits: Default::default(),
            windows: Vec::new(),
            activity,
            launch: 0,
        };
        app.agent.agents.push((id, agent));
        let ui = Ui::default();
        let mut metrics = window();
        metrics.tick = 1900;
        let (frame, _) = view(&app, &ui, metrics, &mut Fonts::embedded());
        let unders = frame.layers().iter().flat_map(|one| one.under.iter());
        let glows = unders.filter(|(_, _, shape)| shape.lattice > 0.0 && shape.blur > 0.0);
        (glows.count() > 0, crate::fires(&app))
    };
    assert_eq!(lit(ThemeName::Defense, AgentStatus::Working), (true, true));
    assert_eq!(
        lit(ThemeName::DefenseLight, AgentStatus::Working),
        (true, true)
    );
    assert_eq!(
        lit(ThemeName::Defense, AgentStatus::Idle),
        (false, false),
        "idle: still"
    );
    assert_eq!(
        lit(ThemeName::Retro, AgentStatus::Working),
        (false, false),
        "no lattice"
    );
}
