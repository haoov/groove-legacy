# Design

Three surfaces, three scopes, and settings beside them. Information never leaks upward:
what belongs in a session does not reach the board, and the board reaches the rail only as
its row.

| Surface | Scope | Holds | Capability |
|---|---|---|---|
| Board | large | every task, live or not, on a panel over the session | Tasks |
| Rail | mid | the sessions actually open, and what their agents do | Agent › Multi-agent |
| Session | small | one session, in full | Sessions, Workspace |
| Settings | large | setup, providers, agent, appearance, preferences, keymap, on a panel over the session | Config |

## Rules

- **Colour means state. Motion means activity.** One colour per state: an ask is peach, a
  working agent is blue, CI and diff carry green and red. Text carries the colour, never a
  background. If it moves, an agent works, or the user just opened it: what opens
  over the window — a menu, a scope panel — fades in over 140 ms; closing is a cut. A panel folds and opens at once. Nothing moves by itself, and
  with *reduce motion* on nothing moves at all. Enforced by `a_fold_stands_at_once`,
  `a_menu_fades_in_as_it_opens_then_stands_whole` and
  `with_reduced_motion_a_menu_stands_at_once`.
- **A fact clears when the world changes, never when the user looks at it.** No dismiss.
- **Suggest, never auto-send.** The action of a state is the skill that fixes it, shown as
  a button. Groove never runs it by itself.
- **Everything is reachable from the keyboard.** The `:` line is the front door to every
  action. The mouse is a shortcut.
- **Selection is a background**: a ground one step above the hover's, neutral wherever it
  stands.
- **Tabs are terminal words.** A set of tabs stands edge to edge, with no box. The selected one
  stands on a tint of the accent, its label in the accent; on the status line of the region with
  the keys, both take the key mode's colour, and on another status line it is the text's colour
  alone. The others keep a blank cell on
  each side and their labels are faint; the one under the pointer is lit. A label is mono at the
  label's size, on the grid a cell a character, a word in capitals — `DIFF`, `ALL` — and a name as it is given: a file, a terminal, an
  object, a container. Enforced by
  `a_set_of_tabs_stands_edge_to_edge_and_the_chosen_one_stands_on_its_own_ground`.
- **Focus is an edge in the accent.** The region that has the keys — the rail, the pane of the
  middle, the sidebar or the drawer — has its edge in the accent; every other edge is neutral.
  The status line of the region with the keys takes a dim tint of the
  [key mode](glossary.md#key-mode)'s colour, the accent in `NORMAL` and green in `INSERT`. A
  pane's or the drawer's leads with the key mode's word, dark on a block of that colour.
  A terminal shows the keys by a solid cursor. Enforced by
  `only_the_region_with_the_keys_has_its_edge_in_the_accent`,
  `in_a_split_only_the_pane_with_the_keys_says_the_key_mode` and
  `a_selection_stays_neutral_in_the_region_that_has_the_keys`.
- **A region is one chord away.** Four regions hold the keys: the rail, the middle, the
  drawer under it and the sidebar. `alt+r`, `alt+o` and `alt+e` hand the keys to the rail, the
  middle and the sidebar. The drawer's input takes a chord: `alt+t` the terminal, `alt+a` the
  agent's line, `alt+:` the `:` line, `alt+?` the `?` line. That chord again, while the input
  has the keys, gives them back to the middle. A region takes keys the same way whatever view
  it shows. `alt+shift` with the arrows walks the rail, the middle and the sidebar, and `j` and
  `k` go down to the drawer and back. The sidebar unfolds
  first, and a press while it holds the keys folds it away. `ctrl+alt` with `h`, `j`, `k` or
  `l` moves the boundary of the region that holds the keys that way.
  Enforced by `alt_and_a_region_s_letter_hand_it_the_keys`,
  `a_second_press_folds_the_sidebar_away`,
  `the_chord_walks_the_panes_left_to_right`,
  `alt_o_gives_the_keys_to_the_middle_and_alt_e_to_the_sidebar_then_folds_it`,
  `alt_shift_k_from_the_agent_s_line_hands_the_conversation_the_keys_and_keeps_the_line`,
  `a_click_on_a_file_hands_the_middle_the_keys` and
  `ctrl_alt_and_a_direction_move_the_focused_pane_s_boundary_that_way`.
- **Alt reaches the session, ctrl what is in it.** An `alt` chord works from every region,
  the agent and the terminal included: the `:` line, a region, the board on `alt+b`,
  closing the session on `alt+shift+q`. A `ctrl` chord acts inside the region and leaves a
  typing terminal's keys to it. Enforced by `alt_shift_q_closes_the_session` and
  `in_the_terminal_ctrl_w_goes_to_its_shell`.
- **A list walks from the keyboard.** `ctrl+j` and `ctrl+k` step down and up any list,
  the rows of the band at the command line's foot included, as the arrows do. Enforced by
  `ctrl_j_and_ctrl_k_walk_a_list_as_the_arrows_do` and
  `ctrl_j_and_ctrl_k_walk_the_band_s_rows_as_the_arrows_do`. The sidebar's body is a
  pane of the grid and a list, as the rail is: `j` `k`, the arrows, `g` `G`, `ctrl+d` `ctrl+u`
  walk its rows, with no motion or selection, and each letter is one act. Enter does what a
  click does and hands a file the keys; `o` does it and keeps them. `s` and `v` open the row
  below and beside, `y` copies it, `Y` copies its absolute path, `r` names it again in the tree
  and `t` shows the change as a tree or a list. `l` opens the folder held; `h` walks a row to its
  folder, then shuts it. The held row is an item, so it stays on its file as rows come.
  Enforced by `the_arrows_walk_the_changed_files_and_enter_hands_over_the_keys`,
  `j_walks_the_worktree_l_opens_the_folder_and_h_goes_up_then_shuts_it`,
  `o_opens_the_file_held_and_the_sidebar_keeps_the_keys`,
  `shift_y_copies_the_held_file_s_absolute_path_and_t_lists_the_change_as_a_tree`,
  `r_names_the_held_file_again_in_the_tree`,
  `v_and_s_on_a_changed_file_held_open_it_beside_and_below_the_diff`,
  `the_file_held_stays_held_when_files_arrive_above_it` and
  `enter_on_a_job_held_opens_its_log_in_the_pane_and_s_and_v_cut_one_for_it`.
- **The rail answers too.** On the rail, Enter hands the keys to the middle.
  `alt+]` and `alt+[` step through the views of the tab shown. Enforced by `on_the_rail_enter_hands_the_keys_to_the_middle`.
- **Kubernetes walks from the keyboard too.** The list is a pane of the grid: `j` and `k` walk
  its rows, Enter opens one on Describe; its menu opens it on its logs (`,l`) and asks to sync an Application (`,s`);
  Tab selects a cell and `y` copies it. Describe and Schema
  are panes of the grid too: `j` and `k` walk their rows, `za` folds the section or the
  field held, Enter opens a link, `y` copies a value selected.
  `ctrl+tab` and `ctrl+shift+tab` walk the open files or objects, `ctrl+w` closes the
  one shown. Enforced by `the_list_s_rows_walk_and_open_on_describe_or_logs`,
  `tab_selects_the_list_s_next_cell_and_y_copies_it_and_l_moves_one_letter`,
  `j_walks_the_described_rows_a_value_selected_is_copied_za_folds_and_enter_follows_a_link`,
  `on_schema_za_unfolds_the_held_field_and_a_child_folds_it_back` and
  `s_on_an_application_row_of_the_list_asks_its_sync`.
- **Long lines wrap on a toggle.** With *wrap long lines* on (Settings › Appearance or
  `: wrap`), the editor and the diff wrap each line to its width; the editor's arrows step row
  by row, a click lands along the line, its number stands on its first row only, and nothing
  scrolls sideways. In split, a row takes the rows of its longer side. A cluster write in the
  ask pane always wraps. Without wrap,
  the diff and the editor scroll sideways to keep the caret in view.
  Enforced by `down_steps_along_a_wrapped_line_before_the_next_one`,
  `a_long_changed_line_wraps_in_the_diff_and_a_click_lands_along_it` and
  `the_diff_wraps_as_the_setting_says_and_a_cluster_write_always`.
- **The editor shows each scope's shape.** A block the syntax tree opens takes a guide down
  its indent, in the comment colour, and a caret in the column after the line numbers. A
  click on the caret folds the block under its line, which then says how many lines it
  hides; a fold the caret stands inside stays open, and a fold follows its block as lines
  come and go above it.
  Enforced by `a_click_on_a_block_s_caret_folds_it_under_its_line_and_says_how_much_it_hides`.
- **The word the caret rests in is grounded with every occurrence on screen**, after 125 ms.
  A selection takes a neutral ground, brighter than theirs; a search match keeps the accent.
  Enforced by `the_word_the_caret_rests_in_is_grounded_wherever_it_stands`.

## Limits

- **No accessibility layer.** Groove draws its own pixels and gives screen readers
  nothing. AccessKit (`accesskit_winit`) is the way in when it is needed. Every view
  draws through the kit, so the kit is the one place that would emit the nodes.
- **No input method.** Dead keys and Compose work; IBus and fcitx5 do not reach Groove.
- **No home-grown layout engine.** Boxes lay out with Taffy, through the kit. Lists and
  cell grids (terminals, code rows, list rows) keep fixed math inside the box Taffy
  gives them. Content shaped like a document opens in the browser or stays plain text.
  Groove never lays out flowing pages.

## Board — large scope

The board is a panel of glass over the session, centred on the window with a margin around it,
the window dimmed under it. `alt+b` opens it and reads its lists again; a second press, a click outside
it or Escape closes it. The session under it stays as it was. Enforced by
`alt_b_opens_the_board_over_the_session_and_escape_closes_it_with_the_session_unchanged`. Over
the board only the `:` line stands; the agent's line and the `?` line wait under it, and their
keys go to the board. Enforced by
`the_agent_s_line_stays_under_the_board_and_leaves_it_the_keys`.

**One list at a time.** Its first row, pinned, holds the two lists as tabs, each with its count:
`UP NEXT 8`, `REVIEW 5`. Every session, open or closed, is reached through `? session`, not here. Nothing else stands on the head. `TAB` and `shift+TAB`
walk the lists. Enforced by `the_head_holds_each_list_and_its_count_as_tabs` and
`tab_walks_the_lists_and_shift_tab_walks_back`.

| List | Holds | Columns | Own order |
|---|---|---|---|
| **Up next** | tasks with no session, in the user's local order — the plan | position, ticket, priority, size, source | the user's order |
| **Review** | the forge queue: MRs where the user is a requested reviewer, neither approved by them nor open in a session | title, project and number, author, reviewers, updated | updated |

**Each list is a pane of the grid**: its header pinned in faint capitals under the lists, no
border and no rule, each column whole cells. The selected row stands on the held band. **It sorts and resizes as the Kubernetes list does:** every header sorts the
list by its column, numbers and ages by value, text by text, and marks it with the sort's
caret; a second click turns the order round, a third gives the list its own order back. Every
column's edge drags its width in whole cells, kept for the list. Enforced by
`every_header_sorts_its_list_a_second_click_turns_it_and_a_third_lets_it_go` and
`a_header_s_edge_drags_its_column_s_width_kept_while_switching_lists`. No icon stands in the panel but the sort's caret: a kind is a word in small
capitals, a state a word in its colour, a priority a word in its level's. Enforced by
`each_list_heads_its_columns_in_small_capitals`,
`review_shows_the_last_updated_first_and_a_header_orders_it_by_title_then_turns_it` and
`the_panel_holds_no_icon_but_the_sort_caret_and_no_attention_text`.

**The keys walk it.** From the moment it shows, `j` and `k` or the arrows walk the rows, up onto
the lists' row, where `h` and `l` or left and right switch the list; `g`, `G` and `y` act as on
any pane. Enforced by `the_arrows_walk_up_from_the_rows_onto_the_lists_and_switch_them` and
`the_board_takes_the_keys_as_soon_as_alt_b_shows_it`.
Enter acts on the row selected: Enter or a
click opens the row and switches to it, the panel closing; `ctrl+Enter` or `ctrl+click` opens it
in the background, beside the selection, and keeps the panel. `ctrl+f`
opens the find row over the table, as over the Kubernetes list: its words narrow the rows by
title, and Escape closes it; a paste lands in it, opening it. Enforced by
`ctrl_f_opens_the_find_row_and_its_words_narrow_the_rows_by_title` and
`a_paste_on_the_board_lands_in_its_find_row_and_narrows_the_rows`.

**Up next.** The order is Groove's and is never written to the provider. A drag of a row, or
`alt+↑` and `alt+↓` on the selected one, moves it, while no header sorts the list: sorted, it
shows the sort and nothing moves a task until a third click brings the plan back. Enforced by
`up_next_sorted_by_a_header_is_not_reordered_until_a_third_click_brings_the_plan_back`. Enter starts the task: its session opens, its
agent briefed with the `start-task` skill. `Start the task` in its menu does it in the
background, beside the selection, the panel kept; the session joins the rail. Its menu holds `Start the task` and
`Open in the browser`. A ticket that gets a session leaves Up next. Enforced by
`up_next_stands_in_the_order_the_plan_gives_it`, `a_task_dragged_lands_where_it_was_dropped`,
`alt_arrows_move_the_selected_task_in_the_user_s_order`,
`up_next_s_menu_starts_the_task_in_the_background_or_opens_it_in_the_browser`,
`a_task_with_a_session_of_its_own_is_live_and_not_up_next` and
`starting_a_task_opens_its_session_beside_on_the_start_task_skill`.

**Review.** Enter opens the review session. Its menu holds `Open the review`, `Co-review in the background`,
`Add to this session` while another session is selected, and `Open on the forge`. A co-review
opens the review session beside the selection, its agent briefed with the `co-review` skill,
and keeps the panel. `Add to this session` checks the MR out in the selected session, a
worktree of the repo it holds or its repo added, and closes the panel. Enforced by
`a_click_on_a_review_opens_it_and_ctrl_click_opens_it_in_the_background`,
`review_s_menu_opens_the_review_co_reviews_it_adds_it_here_or_opens_the_forge`,
`an_mr_joins_the_selected_session_as_a_worktree_of_its_repo`,
`an_approved_mr_or_one_a_session_reviews_leaves_review` and
`a_co_review_opens_the_review_beside_on_the_co_review_skill`.

No timeline, no activity heatmap, no *blocked by*: the task tools draw those better.

## Rail — mid scope

Nothing but the sessions and the feed stands in the rail; Settings opens from its chord and
`: settings`. Enforced by `the_rail_holds_no_settings_row`.
Its status line holds two tabs, `SESSIONS · 4` and `FEED`, the one up held, then
how many rows ask and a `+` that opens a new explorer. Enforced by
`the_sessions_window_is_headed_by_its_name_and_count_and_its_plus_opens_an_explorer` and
`the_feed_tab_shows_the_feed_in_the_panel_and_the_sessions_tab_brings_them_back`.
A click on the head, or on the tab that is up, folds the panel away: a folded panel is not
drawn. `alt+r` opens it as it was and hands it the keys, on the tab it had; pressed while
it has them, it folds it and hands them to the agent. Enforced by
`a_click_on_the_rail_s_head_folds_the_panel_away_and_alt_r_opens_it` and
`the_rail_s_chord_opens_the_rail_with_the_keys_then_folds_it_whatever_its_tab`.
It holds only the sessions actually open, in two sections the user sorts by hand, each
headed with its count: **active** and **paused**. A section with no session is not drawn,
except while a row is carried. A new session lands on top of active. A row stays where the
user put it: it never moves because its agent's state changes. The section and the rank
persist. Enforced by `rows_keep_the_user_s_order_whatever_their_state_and_paused_ones_stand_below`
and `a_new_session_lands_on_top_of_active`. Up and down walk the rows in the order drawn. Enforced
by `the_arrows_walk_the_rows_in_the_order_drawn`. A click on a section's heading folds the
section to it, and a second click opens it. A folded section's rows are not walked. Enforced by
`a_section_s_heading_folds_its_sessions_away_and_opens_them_again`.
**The rail is a pane of the grid and a list.** A session takes three rows: its title, then its
number, what its agent does, its plan and its age, then a blank. The session shown has its title
in the accent. `j` and `k` hold a whole session and show nothing; `o` shows the session held, and
enter shows it and gives it the keys. `h` walks to the section's heading, then folds it, and `l`
opens it. `J` and `K` move the session held down and up its section, `r` types
`session rename` on the `:` line for an explorer, and `y` copies the row. A carried row fades,
and a rule marks where it lands. Enforced by
`j_holds_a_session_without_showing_it_and_k_reaches_its_heading_which_h_folds`,
`o_shows_the_session_held_and_enter_gives_it_the_keys`,
`shift_j_moves_the_session_held_down_its_section`,
`r_on_an_explorer_held_types_session_rename_on_the_colon_line` and
`a_carried_row_fades_and_marks_the_row_it_would_land_over`.

One action, `session.place`, puts a session at an index of a section. Drag and drop, the
`:` line and the row's menu all send it. Enforced by
`pausing_moves_the_session_and_keeps_it_on_disk` and
`a_move_within_its_section_reorders_it`.

**Drag and drop.** A row pressed and moved past the click's slop lifts on glass and follows the
pointer, held where it was gripped; its place stays ghosted, the section under the pointer lights, and a rule marks where
it lands. Released, it lands there. Enforced by `a_row_dropped_lower_in_its_section_lands_there`,
`a_row_dropped_under_the_paused_heading_is_paused` and
`a_press_that_does_not_move_places_nothing`.

**The `:` line and the menu.** The `:` line offers `session pause` or `session resume`, and `session top`,
on the selected session. The row's right-click menu offers the same, and `Close`. No chord.
Enforced by `a_row_s_menu_pauses_its_session_and_a_paused_one_s_resumes_it`.

The sessions' header carries how many rows ask, `· 2 ask`, in the attention colour.

Each row:

1. **Title** — alone on the first line, so a long one reads.
2. **Number** — on the second line, faint: `#148` for a GitHub issue or PR, `!88` for a GitLab
   MR, a Notion task's own id, `explore` for an explorer.
3. **Agent status** — after the number, in the state's colour: `working`, `asks to patch a cluster object`,
   `done`, `idle`, `exited`, `error`. Truncated, never wrapped.
4. **Relative time, right-aligned** — how long the agent has waited, or since it finished.
5. **Plan** — left of the time, a meter and `1/2`, the steps done of all, once the plan has a step.

```
 SESSIONS · 5   FEED                1 ask  +
 ═══════════
 ACTIVE · 3
 ▾ Improve native theme
   #148 working                          now
     Agent conversation
     #150 idle                            1h
     flaky ci on macos
     explore asks to patch a cluster object
 shop-deploy argo sync
 !88 asks to sync an Argo CD application
 PAUSED · 1
 Cluster writes
 #141 idle                                2d
```

Nothing else: no CI, no MR state, no worktree count, no state dot. Rows run edge to edge
across the window with no rule between them, on square, see-through grounds: the selected one
held, the one under the pointer lighter. A row that asks lies on the attention colour's dimmed
tint, a done one not yet seen on the done colour's; the rest are bare. Headings keep the rows'
padding. Enforced by
`the_selected_row_stands_edge_to_edge_on_the_held_ground_and_the_hovered_one_lit`.

A row carries no button. An ask's text is peach, and a click on its row opens the session.
Enforced by
`a_click_on_a_row_that_asks_opens_its_session`. A working status is blue and its glyph moves.

Opening a session shows its conversation; its agent starts on the first words it is told.
Closing a row ends the agent and removes the row; the session stays as it is on disk.

**Feed.** The rail's FEED tab: what Groove did and heard for every opened session, newest
first: commits, pushes, MR events, notes, cluster reads and Groove's own errors and
notes. The agent's turns and asks are never in the feed; asks live on the row. Enforced by
`the_agent_s_turns_stay_out_of_the_feed`.
It reads as a log: one mono line an event, in three columns — how long ago, a short code for its
kind (`git`, `mr`, `note`, `kube`, `err`, `job`), then what happened, cut with `…` when
the panel is narrow; the text leads with the session's number, `#150` or `!88`, else its id. Colour marks
state only: a running job is blue and stands first, its age `··`; an error is red; every other code is faint. Back-to-back events of one kind from one session fold into one
line, `commit ×3` and its fold; a click or `za` opens it, its events hanging under it by `│`
and `└`. A line, clicked or entered, takes the user to its session. Under the pointer, a line floats its whole entry beside the rail, a small gap away; the pointer
crosses to it without losing it, and a copy button that puts the entry on the clipboard. Enforced by
`a_line_under_the_pointer_floats_its_entry_the_pointer_reaches_it_and_its_copy_copies_it`.
Enforced by `a_line_is_its_age_its_code_and_its_text_in_three_mono_columns`,
`back_to_back_events_of_one_kind_fold_into_one_row`,
`a_folded_run_opens_on_a_click_and_its_lines_lead_to_the_session`,
`on_the_feed_j_holds_a_line_and_enter_takes_the_user_to_its_session`,
`l_on_a_folded_run_of_the_feed_opens_it` and
`the_feed_is_monochrome_but_for_its_errors`.

## Session — small scope

The rail at the left, then the session: the [mode](glossary.md#mode) up in the middle from the
window's top, the sidebar at the right and the command line at the middle's foot.

| Part | Holds |
|---|---|
| **Rail** | opened sessions, the feed |
| **Middle** | the mode up: the agent's conversation, the overview, the diff, a file or the cluster |
| **Sidebar** | the mode's own list, at the window's right edge; folds away |
| **Command line** | a drawer docked under the middle: the grids as tall as their rows, the agent's line, the status line at its foot |

**A pane's status line picks the mode.** Each pane's line holds the tabs: `OVERVIEW`, `AGENT`, `CHANGE`,
`KUBERNETES` while the session holds a cluster, then where the caret stands. `CHANGE` holds three views, `FORGE` (the MR), `DIFF` and
`FILES`, which follow its tab; its tab brings back the view last shown. Every tab
shows its whole word.
`alt+1` to `alt+4` pick the tabs, give the middle the keys and refuse a tab not offered; `alt+]` and `alt+[` step through
the views of the tab shown: `FORGE`, `DIFF` and `FILES` on `CHANGE`, the open object's views on
`KUBERNETES`. The Overview's head holds the session's title, cut when long, and what opens its
task's page. Change's line holds the worktree every mode follows, `repo · branch`, which a
click opens the worktree picker on, as `alt+w` does. Enforced by
`change_holds_forge_diff_and_files_and_its_tab_brings_back_the_view_last_shown`,
`the_agent_takes_the_middle_from_the_top_and_its_status_line_holds_the_tabs`,
`a_tab_switches_the_middle_and_no_tab_says_it_comes_next`,
`change_s_status_line_names_the_worktree_and_a_click_picks_another`,
`a_long_title_is_cut_at_the_overview_s_head`,
`alt_brackets_step_through_the_views_of_the_tab_shown`,
`alt_brackets_step_through_the_open_object_s_views`,
`alt_one_to_five_pick_the_tabs_give_them_the_keys_and_the_sidebar_folds_away` and
`alt_4_opens_the_kubernetes_tab_while_the_session_holds_a_cluster`.

**The middle is a tree of [panes](glossary.md#pane).** A pane shows one view, and no view shows twice. `alt+-`
cuts the pane with the keys under, `alt+|` beside; the new pane opens on the first view not
shown, the Agent first, and a pane too small to cut stays whole. `alt+x` closes the pane with the
keys, its room and the keys to the pane beside it. Each pane draws its view as it stands alone
in a thin frame, a gap between panes; the gap drags its cut, lit while held.
`alt+shift+hjkl` gives the keys to the nearest pane that way, and past the middle's edge to the
rail, the sidebar or the terminal under it; `ctrl+alt+hjkl` moves the nearest hairline that
runs that way; `ctrl+alt+shift+hjkl` swaps the pane with the keys and the nearest pane that
way, the keys moving with it. A press in a pane gives it the keys, and the wheel scrolls the pane under the
pointer. A tab of a view another pane shows takes the keys there; any other tab replaces the
view of the pane with the keys. Each code surface (the diff, a file, an object's YAML or logs, a
job's log) keeps its own scroll and lays out apart, so the diff and its file can stand side by
side. A session keeps its panes until it is selected again. Enforced by
`alt_dash_and_alt_bar_cut_the_pane_with_the_keys_and_alt_x_closes_it`,
`alt_shift_hjkl_walks_the_keys_between_panes_and_ctrl_alt_moves_the_hairline`,
`in_a_split_inside_a_split_the_keys_go_to_the_nearest_pane_that_way`,
`ctrl_alt_shift_hjkl_swaps_the_pane_with_the_keys_and_the_keys_follow_it`,
`a_tab_of_another_pane_takes_the_keys_and_any_other_replaces_the_pane_with_them`,
`the_diff_and_its_file_draw_side_by_side_each_on_its_own_surface` and
`a_press_in_a_pane_gives_it_the_keys_and_a_session_keeps_its_panes`.

**A pane shows one view of one mode, and a view opens in the other pane.** Change's views are
`FORGE`, `DIFF`, `FILES` and, while a job is open, `JOB LOG`; Kubernetes shows its list or the
open object, whose own views are `DESCRIBE`, `YAML`, `LOGS` and the rest. A job's menu in FORGE's
pipeline opens its log in split, a changed file's or a tree file's menu the file, and an object's
`LOGS` menu a second Kubernetes pane pinned to that view: the same object, the same band and
views, `LOGS` lit; a view picked there moves that pane only. Two panes never show the same view.
`← MR` closes a job log's pane. Enforced by `a_job_s_menu_opens_its_log_in_split_beside_the_forge`,
`a_changed_file_s_menu_opens_it_in_split_beside_the_diff` and
`the_logs_view_s_menu_pins_a_second_pane_of_the_object_to_its_logs`.

**`FORGE` follows the selected worktree.** It shows that worktree's MR, whoever opened it, on
the conversation's grid: the `▾ MR` section with its state at the rule's end, its title in bold,
its author, branches and description, then its activity. A section's rule folds it. Its sidebar
holds the MR's facts and its pipeline. Another worktree picked, the view follows it; one with
no MR says so and offers a button that asks the agent to open it. Enforced by
`forge_stands_in_change_and_with_no_mr_asks_the_agent_to_open_one` and
`the_mr_tab_holds_its_card_its_activity_its_facts_and_its_pipeline`.

**The activity draws every item one way.** Threads, pushes, rebases, reviews asked and given
and state changes stand oldest first down a `│` gutter, each a `■` in its colour, then who did
what on what and when, then its body, replies on `└` or commits; what people and forges write is
Markdown.
A resolved thread dims; a pushed commit opens its change on `DIFF`. The pipeline stays in the
sidebar. `ALL`, `THREADS` with the open count,
and `COMMITS` filter it. Enforced by `the_activity_runs_oldest_first_whatever_each_item_is` and
`a_chip_keeps_the_threads_or_the_commits_and_all_brings_everything_back` and
`a_pushed_commit_opens_its_change_on_diff`.

**A thread acts from where it stands.** Its keys stand under it, each a click: `o show` opens its
line on `DIFF`; `r reply` opens a box under it, a row a line on the sunk ground, wrapped to the pane, whose `enter`
sends; `x resolve` or `x reopen` asks the forge. The user's own note, first or reply, adds
`e edit`, which puts its words in that box in its place, and `d delete`. In NORMAL, `j` `k` hold a
row, `{` `}` the next item, `za` folds the section, `enter` opens the line or the commit, and
the row's menu acts on the thread, finding or draft the held row stands in. On a rule row, `h` `l` pick
the tab beside the chosen one: the activity's filter, the review's verdict.
`SHOW` sets the diff against the base, where a thread's line stands whether or not the work is
local. On the user's own MR, `FIX` on the activity sends `fix-notes` aimed at this MR
while a thread waits, and `FIX` on a failed pipeline sends `fix-ci` aimed at that pipeline;
someone else's MR offers no `FIX`. Enforced by
`a_thread_offers_show_reply_resolve_and_delete_on_one_s_own`,
`show_opens_the_thread_s_line_on_diff_against_its_base`,
`a_reply_is_typed_under_its_thread_and_sent_on_enter`,
`one_s_own_reply_is_written_again_in_its_place`,
`resolve_and_delete_ask_the_forge`,
`fix_sends_fix_notes_at_the_mr_and_fix_ci_at_its_failed_pipeline` and
`someone_else_s_mr_offers_no_fix`, `forge_holds_a_row_and_its_thread_answers_its_keys` and
`tab_on_the_activity_rule_or_a_row_under_it_shows_its_next_filter`.

**Someone else's MR is reviewed from a draft.** Under the MR section FORGE holds `YOUR REVIEW`:
`a` asks the agent for a draft through the `co-review` skill, aimed at this MR, and again for a
new one. The draft holds a verdict the user picks from the chips on its rule, what the review
says, and each finding down the gutter on its line, its `o show` opening that line on `DIFF`;
`e edit` writes a part again in a box whose `enter` keeps it, `d drop` drops a finding.
`p post the review` sends
the verdict, its words and the findings as one review, and the draft goes. Enforced by
`someone_else_s_mr_asks_the_agent_for_a_review_until_one_is_drafted` and
`the_draft_s_verdict_words_and_findings_are_the_user_s_to_change_then_post`.

**The pipeline folds in the MR's sidebar.** Its row is tinted in its state, then each stage —
GitLab's own, GitHub's workflows — folds over its jobs, each row tinted while it failed or runs;
a failed stage stands open at first. A job opens its log in the tab in place of the MR: a band
names the job, its stage and its state, `FIX` while it failed on one's own MR, and `← MR` back;
the lines stand under it on the grid, read-only, coloured by their levels as a pod's log is, from
its last line, a scrollbar to drag up; opening it gives the middle the keys, and `/` finds in
it as in a pod's log; its sections, GitLab's or GitHub's step groups, are a pinned row of choices
under the band. Enforced by
`a_failed_stage_stands_open_on_its_jobs_and_a_passed_one_folded`,
`a_job_opens_its_log_in_the_tab_and_back_brings_the_mr`,
`a_long_log_opens_at_its_last_line_with_a_scrollbar_to_drag`,
`a_job_s_log_is_searched_as_a_pod_s_is`, `a_match_on_a_wrapped_log_line_lands_in_sight`,
`a_log_s_sections_are_tabs_over_its_lines` and
`gitlab_s_sections_and_github_s_groups_split_the_log_one_shown_at_a_time`.

**The sidebar mirrors the rail.** Its window stands a gap inside the window's right edge, folds
away, the middle then taking the width, and its left border drags as the
rail's right one does. Every mode's sidebar scrolls under one scrollbar whose thumb drags, and
the arrows walk its rows as it draws them. `alt+o` hands the keys to the middle and `alt+e` to
the sidebar, opening it when folded; a second `alt+e` folds it. With the rail folded the
middle runs left across the rail's column; neither folded panel draws anything. Enforced by `the_sidebar_s_edge_drags_as_the_rail_s_does`,
`every_tab_s_sidebar_scrolls_under_one_scrollbar`,
`the_arrows_walk_the_sidebar_s_rows_as_it_draws_them`,
`alt_o_gives_the_keys_to_the_middle_and_alt_e_to_the_sidebar_then_folds_it`,
`with_the_rail_folded_the_middle_takes_the_rail_s_column`,
`with_the_rail_folded_the_agent_takes_the_whole_width` and
`a_folded_rail_or_sidebar_draws_nothing_and_the_middle_takes_its_room`.

**The command line stands open at the middle's foot, as tall as its rows.** Its foot is its
status line: the [key mode](glossary.md#key-mode) while it has the keys, its inputs
`TERMINAL`, `AGENT`, `:` and `?` with the one in use held, and what the agent does; a
click on an input takes it. A session holds one terminal. Over the status line stand the rows it
uses, up to the height the user dragged; the terminal keeps that height, so a row never wraps
again. The agent's line runs across it, with no hint. With no terminal, it says so. `alt+'` gives
the terminal the keys, and opens a new one when none runs; a second press gives them back to
the middle. The terminal is a pane of the [grid](grid.md): the lines it keeps and its
screen are one column of rows, which rests on the pane's foot, and the pointer reads the cell
drawn under it. The wheel and NORMAL's `j`, `k`, `gg`, `G`, `ctrl+d` and `ctrl+u` walk the rows,
and NORMAL's block cursor selects on them, as on every pane of the grid, in place of the shell's
cursor. While the shell waits, Groove's own row stands over its prompt:
the folder's last name, the branch, the cluster and the last command's exit and time. Groove
sets bash's prompt to `$ `. While a command runs, no such row. A full-screen program or a
scrolled column fills the pane. Enforced by
`normal_walks_the_lines_kept_above_the_screen_and_y_copies_one` and
`insert_types_at_the_terminal_again_after_normal`. The command line docks under the middle and pushes it up; no row of the middle
stands under it. Enforced by
`the_command_line_stands_with_no_terminal_and_grows_with_its_rows_across_the_middle`,
`the_terminals_chord_opens_a_terminal_only_when_none_runs`,
`the_drawer_s_line_picks_its_input`,
`a_short_screen_fits_the_command_line_to_its_rows_and_the_pointer_finds_its_first_row`,
`the_prompt_row_is_known_while_the_shell_waits_and_not_while_a_command_runs`,
`a_line_after_two_chevrons_sends_its_output_once_and_a_plain_one_sends_nothing` and
`the_transcript_stays_inside_the_middle_above_the_drawer`.

**The drawer's status line says what the agent does.** While the agent works, `RUNNING` or `WORKING`
stands in the accent, then the step it runs and how long it has run; a click brings `AGENT` up.
At rest, one word says its state: `IDLE`, `ASKS`, `FAILED` or `EXITED`. It takes no room from a
mode. Enforced by `while_the_agent_works_the_status_line_says_what_it_does_on_every_tab` and
`a_working_agent_takes_no_room_from_the_mode_s_end`.

**`AGENT` shows the conversation** with no line at its foot. Its sidebar holds the model, a
click on it opening the models alone, the usage gauges, and the agents it sent, each a click
away from its block in the conversation, then the plan: its progress, a meter, the step at
work and the open ones, whose box ticks them, and how many are done. Enforced by
`the_rail_row_and_the_agent_s_sidebar_show_how_far_the_plan_went`,
`the_sidebar_holds_the_model_and_the_usage_and_the_foot_stays_bare`,
`the_sidebar_holds_three_gauges_and_its_model_row_opens_the_models` and
`the_agents_sent_stand_in_the_sidebar_and_no_dock_over_the_foot`.

**`OVERVIEW` shows the session's task, or the MR under review, on the conversation's grid**:
the head pinned at its top, `o` on it opening the task at its source, the `▾ TASK` section, the `▾ PLAN` section, then `▾ REPOS` with each repo apart and a
row for each worktree. A worktree's row holds its branch, its counts as marks, `↑2 •3`, then its
MR's number, its review and its run as coloured words, `● approved ● ci`, and its open notes. In
NORMAL, `enter` on it selects the worktree, as a click does, and `o` also opens `FORGE` when it
has an MR, else `DIFF`. A
section's rule folds it. Its
sidebar holds the task's fields, the status in its colour, a missing one left out, or the
review's MR threads and pipeline, then the clusters, each context in its hue with its
namespaces. Enforced by
`the_overview_shows_each_repo_apart_with_its_worktree_in_a_row`,
`a_card_s_head_folds_the_card_on_the_overview`,
`a_worktrees_counts_show_as_marks_and_zeros_do_not`,
`o_on_a_worktree_opens_forge_with_an_mr_and_diff_without`,
`enter_on_a_worktree_selects_it_and_stays_on_the_overview`,
`the_overview_s_sidebar_heads_on_the_session_s_kind_and_folds`,
`a_property_the_task_lacks_is_left_out` and
`the_overview_names_each_context_once_with_its_namespaces_under_it`.

**The PLAN section stands under the task or the MR.** Its rule holds `PLAN`, then `+ add` and
`update`, how many steps are done of all and who changed them last; `update` asks the agent for
the summary and to bring the steps up to date. Its body holds RESUME's summary, when it was
written, then a meter and the steps. A step's box ticks it or opens it again; the step at work
stands in the working colour. Under the pointer a step shows its edit and remove buttons, else
who changed it last; the buttons stand right after its words. A double click edits its words, and a drag carries it before another, a
rule showing where it lands. `+ add` opens a field under the steps;
Enter adds the step and keeps the field open for the next, Esc closes it. After RESUME changed
the steps, the summary's line says how many it ticked and added, with `undo`. With no summary
yet, one faint line says what `update` does. In NORMAL, `j` `k` hold a row, `za` folds the
section and `enter` opens the task's page or the step; on a step, its menu ticks it (`x`), edits it
(`e`), removes it (`d`), moves it down or up (`J` `K`) and adds one (`a`).
Enforced by
`a_step_held_in_normal_ticks_with_x_and_moves_with_shift_j_and_k`,
`the_plan_card_asks_for_a_resume_before_one_and_its_button_asks_the_agent`,
`the_plan_card_shows_the_summary_over_the_steps_and_a_box_ticks_or_opens_a_step`,
`add_opens_a_field_whose_enter_adds_the_step_and_stays_open_for_the_next`,
`edit_fills_the_field_with_the_step_s_words_and_enter_keeps_the_new_ones`,
`a_step_carried_above_another_moves_before_it_and_one_let_go_in_place_stays` and
`resume_s_change_says_what_it_did_and_undo_asks_it_back`.

**`DIFF` shows one changed file at a time**, the first in the sidebar's order until a click
picks another. One row of words over its rows holds the file's name, folder and counts, then
`[INLINE] SPLIT`, `[LOCAL] BASE` and its read box `[x]`. A thin map of that file stands beside the
rows, all on the ground. A commit shown says so in a row over the file, `commit 3f2a91c …`, with
`← working tree` putting it back. A gap's `↓` `↑` open its hidden lines. Its sidebar
heads on the whole change, its files and what it added and removed, then the changed files;
the MR's threads live on `FORGE`. The files stand as a tree whose directories fold, or as a list,
a right click switching the two. An edit's link in the conversation opens `DIFF` on that file
at its hunk. Enforced by
`the_middle_shows_the_first_file_alone_when_none_is_chosen`,
`a_click_on_a_file_in_the_sidebar_shows_it_in_the_middle`,
`the_sidebar_s_head_holds_the_whole_change_s_totals`,
`the_list_switches_between_tree_and_list_by_its_right_click`,
`a_directory_of_the_tree_folds_its_files`,
`the_wheel_over_the_middle_scrolls_the_code`,
`the_file_s_head_and_its_switches_share_one_band_over_its_rows`,
`a_commit_says_so_over_the_file_and_offers_the_working_tree_back`,
`a_press_low_on_the_sidebar_s_scrollbar_takes_the_list_to_its_end`,
`an_edit_s_file_opens_on_diff_shown_alone_at_its_hunk`.

**`FILES` shows the open file on the ground under one band**: its path, then its unsaved dot,
counts, faults and language servers. Its sidebar heads on the repo, then holds `OPEN · n`, a row
each open file that a click shows and the middle button or its menu closes, then `WORKTREE`, the
worktree's tree with the changed files marked with their letter. A file opened from elsewhere
brings `FILES` up. Enforced by
`the_middle_shows_the_open_file_under_its_band_and_no_strip_of_tabs`,
`a_click_on_a_file_of_the_tree_opens_it_in_the_middle`,
`the_open_rows_list_the_open_files_and_a_click_shows_one`,
`the_middle_button_or_the_menu_closes_an_open_row`,
`a_directory_of_the_tree_opens_and_folds`,
`alt_o_on_files_gives_the_keys_to_the_code`,
`the_arrows_walk_the_open_rows_then_the_tree_as_drawn` and
`the_wheel_over_the_open_file_scrolls_it`.

**`KUBERNETES` shows the list or the object open on the ground under one band**, one row of
the grid as `DIFF`'s. The list's band names the kind and its count, then each context in its hue
with its namespaces, then `[PIN]` at the right. An object's band holds its name, its kind,
context and namespace, its status in words, then `SYNC  REFRESH` on an Application and its
views as `[DESCRIBE]` tabs at the right; the logs' containers, run and range stand on a
second row under it. **What stays in place over a pane's rows is pinned rows of its grid**: the
band, a table's header, an Application's filters. They stay at the top while the rest scroll, `k`
walks up onto them, Tab and shift+Tab move a row's tabs, and `gt` and `gT` step the object's views. On the band, the menu syncs (`s`) and
refreshes (`r`) an Application and pins the list (`p`). Where the view is not on the grid yet, YAML, the band
stands over it alone. Enforced by
`the_filters_and_header_stay_pinned_and_tab_on_the_filters_moves_them`,
`gt_and_tab_on_the_band_step_an_object_s_views`,
`r_and_s_on_an_application_s_band_refresh_it_and_ask_its_sync` and
`p_on_the_list_s_band_pins_it_as_its_click_does`. Its sidebar heads on the contexts,
then holds `LISTS · n`, the pinned lists, `OPEN · n`, a row each open object that a click shows
and its cross, the middle button or its menu closes, then `KINDS`. The arrows walk the sidebar
as drawn, and an object opened from elsewhere brings `KUBERNETES` up. Enforced by
`the_list_band_names_the_kind_its_count_and_its_scope`,
`a_click_on_a_row_opens_the_object_under_open_and_the_middle_shows_it_with_its_views`,
`an_open_row_shows_its_object_and_its_cross_middle_button_or_menu_close_it`,
`the_arrows_walk_lists_open_and_kinds_as_drawn_and_left_folds_a_heading`,
`alt_o_on_kubernetes_gives_the_middle_the_keys_and_j_walks_its_rows`,
`the_logs_second_row_holds_the_containers_the_run_and_the_range_under_the_band` and
`the_wheel_over_the_middle_scrolls_the_list_and_over_the_sidebar_its_rows`.

On `DIFF` and `FILES` a thin rule stands under the band, and `/` opens the search in a row at
the foot of the rows, as wide as them; on `KUBERNETES` `ctrl+f` opens the list's find row over the
band. Enforced by `slash_opens_the_search_in_a_row_at_the_file_s_foot_as_wide_as_it`.

**The agent pane draws the conversation.** Every agent runs headless: Claude Code's
stream-json on its pipes, no pty. A message, a skill, an interrupt and a model switch go over
that stream, and the transcript draws the blocks. It is a transcript, not a chat: no bubbles,
no avatars, no panes. A turn opens on a rule, `── you · 14m ──` quiet or `── agent · now ──` in
the accent. The user's words are `›` lines; the agent's words are plain text. Steps, edits and
sent agents are rows with a mark in the gutter: `▸` or `▾`, `✎` and `◆`. The conversation is a
grid: every row is one line high, every character one cell wide, and a blank row parts two
blocks. Headings and code take the body's size and differ by colour only; the words to read, the
agent's and the user's, take the light face. A table keeps its columns on the grid: its head
bold over a `─┼─` rule, a faint `│` between columns, each cell wrapped inside its column. Enforced
by `the_conversation_shows_in_the_agent_pane`, `the_agent_speaks_under_its_name_once_a_turn` and
`a_compact_table_lines_its_columns_up_under_a_ruled_head`.

**The conversation has its own keys.** In NORMAL, `j` and `k` hold the next row of the grid,
and the column scrolls to show it; `ctrl+d` and `ctrl+u` move the row held and the column half a
pane. The row held stands on the selected ground, as the caret's row does in the
code. `gg` and `G` hold the first and the last row. `{` and `}` hold
the rule of a turn and stand it at the column's top, or as high as the end lets it. On the row
held, `za` folds steps or an agent's answer, enter opens them or an edit's hunk, `y` copies the
selection, and the menu runs (`r`), edits (`e`) or drops (`d`) a proposed command. A block opens under its head, and the rows
over it stay where they stand. An ask keeps enter, escape and its digits.
Enforced by `the_conversation_has_its_own_keys`,
`j_and_k_walk_the_lines_and_gg_goes_to_the_first`, `braces_jump_to_where_a_turn_starts`,
`za_opens_the_steps_held_and_enter_opens_an_edit_s_hunk`,
`j_and_k_walk_through_an_entry_taller_than_the_pane` and `r_runs_the_proposed_command_held`.

**Steps fold into one block.** Reads, searches, commands and MCP calls back to back are
counted in words, `read 3 · searched 2 · ran 1`, with the time they took, on one line.
A thought says nothing and shows nothing. A click opens a row for each: its kind, its
target wrapped and its time, a command's last lines set in on a sunk ground under it. While the agent works, a
line tinted in the accent stands over the block and says what runs and for how long. Enforced by `a_click_on_the_steps_opens_each_step_with_what_it_printed` and
`while_the_agent_works_past_its_last_record_a_working_line_says_so`.

**Edits are one block.** Files written back to back stand under `✎ edited N files` and their
sum; each file is a link to its hunk in the Diff with its `+N -N`. Enforced by
`edits_back_to_back_stand_in_one_block_each_file_a_link`,
`a_click_on_an_edit_s_file_opens_its_hunk_in_the_diff` and
`an_edit_in_another_worktree_selects_it_first`.

**What asks stands over the pane's foot.** A tool Claude asks leave for is a card on the grid,
glass ringed in the ask's colour. Its head row, on the ask's tint, says `BASH ASKS LEAVE` and
where, with **ALLOW** `ENTER` and **REFUSE** `ESC` at its end; under it, what it runs on the code
ground. Past twelve rows the card stops growing and the wheel scrolls the command under its head.
A question shows one at a time: its head says which of how many, with **BACK** once a pick is
made, which undoes the last pick; then the question, and its options on their digits with what
each means, faint. While the conversation has the keys, Enter allows, Escape refuses and a digit
picks; on a question, `j` and `k` hold an option and Enter picks the one held. With nothing
asked, Escape interrupts the turn. Enforced by
`a_tool_s_ask_is_let_or_refused_from_its_card_and_from_an_empty_prompt`,
`a_question_s_options_are_picked_one_question_at_a_time_then_sent_together`,
`j_and_k_hold_a_question_s_option_and_enter_picks_the_one_held`,
`back_undoes_the_last_pick_of_a_question`,
`a_command_longer_than_the_card_shows_its_last_line_once_scrolled` and
`escape_on_an_empty_prompt_interrupts_the_agent_when_nothing_is_asked`.

**What goes wrong is red.** An API error, a reached limit or the agent ending by itself is a
red-tinted block: `✕` and its title, then what it printed. An interrupt is a rule
across the column, and nothing runs after it. A message typed while the agent works waits faint
under `── you · waits`. Enforced by `what_went_wrong_shows_in_the_conversation` and
`an_interrupt_is_a_rule_across_the_column_and_nothing_runs_after_it`.

**An agent the agent sends is a block**: its type, its task, its state and its time, on one line;
a click opens its steps counted and its whole answer. The sidebar holds one row for each agent
still working, and for each one done since the user last spoke; a click opens its block and
scrolls to it. Enforced by
`a_working_agent_keeps_a_row_in_the_sidebar_that_opens_its_card_far_up_the_conversation` and
`a_finished_agent_leaves_the_sidebar_once_the_user_speaks_again`.

**The agent's line stands at the command line's foot.** There is no other prompt: the
transcript runs to the middle's foot. It is the command line's first input: a second escape on the `:` or
`?` line, a command run or a pick made, and escape in a terminal's NORMAL come back to it. `alt+a` gives the drawer the keys with the agent's line in
place of the shell's prompt band, and opens a terminal when the session has none; `alt+a`
again gives the keys back to the middle, and `alt+t` to the shell. Entering a session that holds
no terminal opens one, once a visit: closing the last one leaves none. Enforced by
`entering_a_session_opens_a_terminal_once_when_it_holds_none`. Escape and a send leave the
line open. Over a running program the line stands under its grid. A click or a chord elsewhere
leaves it open, the keys going there; `alt+a` or a click on it takes the keys back. It stands on the command line's
ground under a hairline, the command line's edge in the accent while it has the keys. Groove's own
row tops it; under it, the commands `/` offers, the agent's then Groove's, each group under its
head, rows of the band up to ten that grow it and push the output up; then what is typed,
growing to the command line's height and then scrolling. Enter sends, shift+Enter
breaks the line, Up in an empty line brings back the user's last message. *Ask the agent*, in
the menu of the diff's lines, puts where they stand in the line and opens it. A drag over the
transcript selects text and copies it.

**Groove's commands stand on a `:` line in the same band.** `alt+:` turns the band to it, and
`alt+a` back to the agent's line, and `alt+?` to the `?` line; each keeps its own text. A command is words: a noun, a verb,
its arguments, and a flag such as `--force`. A noun that is a view opens it. The list shows the
commands the words begin, or the options of the argument they reached, else every command the
text finds. Tab takes the next word of the chosen row. Enter runs a whole line and gives the keys
back to the agent's line; on a line that misses a word it takes the chosen row and runs nothing.
Enforced by `the_line_offers_the_commands_its_words_begin_and_tab_takes_the_next_word`,
`enter_runs_a_whole_line_and_gives_the_keys_back_to_the_agent_s_line`,
`enter_on_an_unfinished_line_takes_the_chosen_row_and_runs_nothing` and
`an_argument_and_a_flag_make_the_flow_s_command`.

**A line typed after `>>` goes to the agent.** Groove's bash strips the `>>` and runs the line;
once it ends, its line, exit code and last 2000 lines go to the agent once, as the user's
message, shown as a chip. A line typed without it stays the user's. A command the agent
proposes stands as tinted rows: its line, its reason, then `r run  e edit  d drop`. *Run* types `>>`, the line and Enter into the last terminal at its
next prompt, *Edit* types them without Enter and gives that terminal the keys, *Drop* does
nothing. Enforced by
`groove_s_bash_sends_a_line_typed_after_two_chevrons_and_runs_it_without_them`,
`a_tagged_command_is_sent_once_with_its_line_output_and_exit_code`,
`a_command_not_tagged_is_never_sent`,
`run_types_the_line_after_two_chevrons_and_enter_and_the_card_stands_typed`,
`edit_types_the_line_without_enter_and_gives_the_terminal_the_keys`,
`drop_types_nothing_and_the_card_stays_dropped_across_frames`,
`a_sent_output_reads_back_as_one_chip_and_no_text` and
`a_proposed_command_is_answered_at_once_and_nothing_runs`.

Enforced by `alt_a_gives_the_line_the_keys_and_alt_a_again_gives_them_back_to_the_middle`,
`alt_a_opens_the_command_line_on_the_agent_s_line_and_a_terminal_when_none`,
`alt_a_over_a_terminal_opens_none_and_alt_t_gives_the_terminal_the_keys`,
`escape_on_the_line_leaves_it_and_its_draft_as_they_are`,
`the_agent_s_line_is_the_drawer_s_first_input_and_esc_comes_back_to_it`,
`enter_sends_the_message_and_the_line_stays`,
`the_prompt_stays_open_while_the_keys_go_elsewhere_and_alt_a_takes_them_back`,
`with_the_prompt_open_the_wheel_still_scrolls_the_transcript`,
`enter_sends_the_prompt_to_the_agent_and_shift_enter_breaks_its_line`,
`up_in_an_empty_prompt_steps_back_through_what_was_sent_and_down_returns`,
`picking_a_model_switches_the_agent_to_it`,
`a_slash_offers_the_agent_s_commands_and_tab_takes_the_chosen_one`,
`the_slash_offers_the_agent_s_commands_then_groove_s_under_their_heads`,
`the_offers_are_rows_of_the_band_and_grow_it`,
`asking_the_agent_about_lines_puts_where_they_stand_in_its_prompt`,
`a_long_line_of_code_the_agent_shows_wraps_instead_of_running_out_of_sight`,
`a_drag_over_the_conversation_copies_what_it_holds`,
`a_double_click_takes_a_word_and_a_triple_click_its_line`,
`ctrl_and_a_click_follow_a_link_or_open_a_file_at_its_line`,
`the_prompt_keeps_its_spaces_and_selects_and_copies_as_a_note_does`,
`a_double_click_in_the_prompt_takes_its_word` and
`the_prompt_follows_its_caret_past_its_tallest_and_the_wheel_scrolls_it`.

The rail and the sidebar each have a width the user drags, kept between runs; the middle takes
what is left and never less than its minimum. A boundary moves the two parts it stands between
and nothing else. Enforced by `a_press_on_a_boundary_takes_hold_of_it`,
`a_drag_never_starves_a_column` and `the_sidebar_edge_leaves_the_middle_its_minimum`.

### Workspace

**Actions are `:` commands.** Finishing the task and deleting the session here are `:`
commands. A button that is one icon alone is a circle. Enforced by
`a_task_is_deleted_here_from_the_palette_and_a_session_with_none_is_not`.

**The scope only tells.** `alt+n` opens `? ns`, from any mode. It lists every namespace the
session holds as `context/namespace`, `context/*` its whole cluster, then the contexts Settings
knows that the session does not hold. The query matches the whole row: `elpis/staging` finds
`eu-cayzn-elpis/testack-staging-client`. Enter on a namespace shows it alone, shuts the band and
brings `KUBERNETES` up. Enter on a context not held attaches it whole and goes on to
`ns context/`. No namespace is attached alone, by the user or the agent. Letting a cluster go
is `: cluster detach`. Enforced by `alt_n_lists_every_held_namespace_then_the_contexts_not_held`,
`a_query_finds_a_namespace_across_its_context_and_its_name_and_shows_it_alone`,
`enter_on_a_known_context_attaches_it_whole_and_goes_on_to_its_namespaces` and
`a_context_held_by_its_namespaces_offers_those_alone`. A title or a label too long
for its line is cut with an ellipsis; no line wraps; an object's status badges keep their room
before the cut, and a badge with no room left is dropped.

**One code surface.** The Files mode's editor and the Diff's two views are one surface,
which the gutter holds together.

| Mode | Shows | Gutter |
|---|---|---|
| files | the file as it is now | a mark on every line the change touched |
| inline | the change as one column | the old and the new line number |
| split | the old beside the new | one number per side |

An added or a removed row wears one tint across its gutter and its text; its numbers stay
quiet. Enforced by
`a_changed_row_wears_one_tint_across_its_gutter_and_its_numbers_stay_quiet`.
In split, a side with no line is hatched, gutter included.

Over the diff, the band names the focused file, then the inline and split switch and the base
and working modes as rounded tabs. Over a file, the band names the file from the left, then what
stands beside it: unsaved, changed, faults, servers. Enforced by
`a_file_s_band_reads_from_the_left_its_counts_right_after_its_path` and
`the_file_s_band_counts_its_errors_and_names_its_server`. No rule stands between the gutter and
the code; a run of unchanged lines stands between two rules, its arrows icon buttons. Enforced by
`no_rule_stands_between_the_gutters_and_the_code` and `a_gap_reads_as_a_band_across_the_rows`.

The new side is editable in every mode. A caret lives in the document, never in a row, so
it stays where the user left it while the rows move under it. A removed line belongs to the
old document and takes no caret. **Where the caret is** is its row on the selected
ground, across the surface, while the code has the keys.

**Word diff.** A run of removed rows and a run of added rows of the same length pair one
for one, and each row shades the words its pair does not have. A line too long, or a pair
too far apart, is left to the row's own ground.

**Keys are modal.** One [key mode](glossary.md#key-mode) holds at a time: the one of the
region with the keys. In NORMAL a bare key commands and never types: `j`/`k` walk a list or
move the caret, `gg`/`G` go to an end, `ctrl+d`/`ctrl+u` turn half a page, `gt`/`gT` show the
next or previous view of every middle, `q` or `:back` leaves a job's log for the MR and a commit
for the working tree, and `:` opens the command line. On a row, `,` opens its menu under it: what a right
click offers, then the row's own actions, each picked by its letter, as `,r` replies to a thread.
A bare letter no longer acts on a row. `za` folds or unfolds, `zo` only unfolds and `zc` only
folds. Enter opens a file, a job or logs in the pane with the keys; `s` and `v` on the sidebar, or
`:open below` and `:open beside` from any pane, cut that pane below or beside and open the row
held in the new one, which takes the keys. `i` types where the region types: the code, the terminal, or the agent's line
from the middle. `esc` leaves INSERT in the code and every line, its caret one letter back as in vim, `alt+esc` in a terminal; `esc` in a terminal's
NORMAL goes to the agent's line in NORMAL, Enter sends the line and leaves it in NORMAL, and `:`
opens the command line from a line in NORMAL. Every region opens
in NORMAL, the drawer's terminal and lines included, and a terminal in NORMAL sends its shell
nothing. The keys leaving a region take it back to NORMAL. Chords with `ctrl` or `alt` run in both. No row, band or action shows a key hint,
and no list of every key stands anywhere. Enforced by `the_code_opens_in_normal_and_types_from_i_until_esc`,
`the_keys_leaving_a_region_take_it_back_to_normal`,
`a_terminal_opens_in_normal_types_from_i_and_alt_esc_holds_its_keys_back`,
`the_drawer_lands_in_normal_hears_space_and_space_a_types_on_the_agent_s_line`,
`the_drawer_s_lines_and_terminal_land_in_normal_and_colon_opens_the_command_line_from_them`,
`gt_steps_the_change_views_and_q_leaves_a_job_s_log_or_a_commit`,
`comma_opens_the_held_row_s_menu_under_it_and_esc_closes_it`,
`colon_opens_the_line_from_a_pane_in_normal`, `zc_only_folds_and_zo_only_unfolds`,
`v_and_s_on_a_changed_file_held_open_it_beside_and_below_the_diff`,
`colon_open_beside_opens_the_row_held_before_the_line_in_a_pane_cut_beside` and
`the_conversation_has_its_own_keys`.

**NORMAL draws a block cursor, and there is always a selection.** On the code and every pane of
the grid but the rail, the sidebar, Settings and the board, the cursor is a block on one cell of
the row held, its letter dark on the caret's colour; INSERT draws a bar. `h` and `l` move a cell;
`0`, `^` and `$` go to the line's start, first letter and end; `H`, `M` and `L` hold the top,
middle and last row in sight. `w` and `b` land on the first letter of the next and the previous
word, `e` on the last letter of a word, and each selects that word; `f`, `t`, `F` and `T`
select up to a letter; `;` brings the selection back to the cursor's cell. A count before a
motion repeats it. Tab and shift+Tab pick a row's next and previous tab, from the tab row or a row under it, and select a table's
next and previous cell. `y` copies the selection and nothing more, at least the cursor's cell.
Enter does what a click on the row does. `zt`, `zz` and `zb` scroll the row held to the top,
middle or foot. On the code, `a`, `A` and `I` start typing after the cursor, at the line's end
and at its first letter. A search hit landed on is selected. Enforced by
`w_b_e_and_f_select_what_they_reach_y_copies_it_and_semicolon_keeps_the_cursor_s_cell`,
`tab_selects_the_list_s_next_cell_and_y_copies_it_and_l_moves_one_letter`,
`w_e_and_f_select_on_the_code_and_y_copies_the_letter_under_the_caret` and
`tab_on_the_activity_rule_or_a_row_under_it_shows_its_next_filter`.

**VISUAL extends the selection, and `mi` or `ma` select an object.** `v` enters VISUAL by cells
and `V` by whole rows, their badge purple: the anchor stays and every motion moves the cursor.
The same key again goes back to NORMAL and keeps the selection, `esc` goes back and drops it;
`y` copies it, a line a row, and goes back too. `mi` selects an object on or after the cursor, `ma` the object with its
marks or blanks: `v` a value or a cell, `i` the rows of an item, its head left out by `mi`. On
the code, `(`, `[`, `{`, `"`, `'` and `` ` `` select brackets and quotes, and `b` the fold's
block. Enforced by `v_and_shift_v_extend_across_rows_y_copies_and_mi_ma_select_a_value_or_an_item`
and `v_extends_the_code_s_selection_shift_v_takes_whole_lines_and_ma_selects_brackets`.

**Every line types and moves as the code does.** The agent's line, the `:` line, a search, a
note and every field take the code's NORMAL and VISUAL keys from one place: its motions, counts,
`f t F T`, `w e b`, `v` and `V`, `y`, `a A I`, its verbs and `mi` `ma` on brackets and quotes.
Each line keeps its own waiting keys and count, and draws NORMAL's block as the code does.
Enforced by `a_line_takes_the_code_s_normal_and_visual_keys`.

**The verbs act on the selection.** `d` deletes it and `c` deletes it and types, the clipboard
kept; `x` cuts it to the clipboard. A line held whole goes with its break. `r` and a letter write that letter over each of its
letters. `p` and `P` put the clipboard after or before it. `u` and `U` undo and redo, and `o`
and `O` open a line below or above and type on it. A buffer that does not write, a log or a
commit, refuses them. Enforced by
`d_x_c_r_u_o_and_p_edit_a_line_s_selection_and_a_commit_refuses_them`.

**`space` leads, and which-key shows what follows.** In NORMAL, `space` starts a key sequence
in every region: `w` the panes, `t` the tabs, `s` the sessions, `f` the finder, `a` the agent's line, `d` the drawer's terminal, `e e` the sidebar, `r` the rail, `b` the
board and `,` Settings, a line's NORMAL included. A prefix that stands 300 ms opens a card at
the window's lower right with the keys after it, a group as `+name`, from the same table that runs them; the next key closes it. `space w r`
enters RESIZE, its badge and tint yellow: `hjkl` or the arrows move the boundary of the pane
with the keys, and `esc` or enter leave. `space s d` deletes the session as `session delete` does. Enforced by `space_runs_the_keys_under_it_as_their_chords_do`,
`space_shows_its_groups_after_a_wait_then_a_group_s_keys_until_the_next_key`,
`a_prefix_shows_the_keys_after_it_until_the_next_key` and
`space_w_r_resizes_with_hjkl_until_esc_or_enter`.

**The Diff's keys edit the file it shows.** While the Diff has the keys, the file it focuses is
the open buffer, opened at its first change. A sidebar click moves the buffer to the file; a
jump to a definition moves the Diff to the jump's file. Enforced by
`the_diff_with_the_keys_opens_the_file_it_shows_at_its_first_change`.

**Editing in INSERT.** Keys do what they do everywhere else: characters type, arrows
move, shift holds, `ctrl+c/x/v` carry, `ctrl+z` undoes, `ctrl+s` writes. Enter opens the
next line at the indent of the one it left. Tab writes what the language's own formatter
writes — a tab in Go, two spaces in YAML and Markdown, four elsewhere.

**Every typed field edits as the code does.** A field, a filter row, a note box and the
`›`, `:` and `?` lines are one input with its caret and selection; only
a terminal edits in its shell. An input opens in INSERT. `esc` stops
typing and leaves the input in NORMAL, where the code's NORMAL keys move in it; a second `esc`
leaves it, cancelling a name or a search and keeping a line's or a box's text. Enter submits
from both modes, and shift+Enter breaks the line of a box. Enforced by
`a_field_edits_with_the_code_s_keys` and
`esc_stops_typing_in_a_field_and_a_second_esc_leaves_it`.

**Search.** `/` opens a query row at the foot of the pane that has the keys, the code's rows and
every pane of the grid alike. Each hit is marked as the query is typed, and the pane holds the
next one from where it stood; the hits are counted only on Enter, as vim counts them. Enter keeps
the hits and the row, `3/12` at its end, and gives the keys back to the rows, where `n` and `N`
step to the next and the previous hit around the ends. One esc closes the search; while it is
typed, the pane goes back to where it stood. A jump to a label on what is in sight is not part of
`/`. `alt+f` opens `? file`, and a second `alt+f` gives the keys back to the middle. Enforced by
`slash_types_at_the_foot_holds_the_first_hit_and_one_esc_goes_back`,
`enter_counts_the_hits_and_n_and_shift_n_step_them_around_the_ends`,
`n_and_shift_n_step_the_matches_and_wrap` and
`alt_f_opens_the_find_line_on_the_worktree_s_files_and_a_second_gives_the_middle_the_keys`.

**Finding your way in a big change.** Two answers, and none of them is a bigger tree:

- **One file at a time.** The Diff shows the focused file alone; the sidebar's tree, or its
  flat list, picks the next.
- **What is left.** One column down the edge holds the focused file: its band, its hunks as
  marks, the viewport as a lens that drags. A file marked read dims.
  Enforced by `the_map_holds_the_focused_file_s_band_and_a_lens_over_the_rows`.

**One deep ground, panels on it.** The deepest ground the theme has holds the session's
middle, the terminal widget and Settings. Its panels stand on it, each edged by a hairline.
The defense themes, dark and light, lay a hex lattice on that deepest ground: the faint edges of
hexes 18 pixels from centre to corner, pointy at the top, counted from the window's corner, under
everything — the panels cover it, and it runs faintly behind the agent's conversation. No other theme
lays one. Enforced by `the_defense_themes_lay_a_hex_lattice_on_the_deep_ground_and_the_others_none`.
While the session's agent works, signals fire across the session's lattice: each starts at a corner
anywhere on the ground, runs the hexes' edges down, fires the corner it reaches and branches on, the edges it
crossed glowing behind it and fading. When the agent stops, so do they. Enforced by
`signals_fire_across_the_lattice_only_while_the_session_s_agent_works`.
Each region ends on its status line, one row of the grid on a bar across its foot: the rail,
each pane of the middle, the sidebar and the drawer. Its tabs are the grid's tabs. A card is headed by its band — a step from its base toward the
theme's first surface — ruled off under it by a hairline. Enforced by
`every_region_ends_on_its_status_line`. An MR thread stands on `FORGE` only: `DIFF` and
`FILES` draw no note among the code, and `o show` on a thread opens its line there.
In NORMAL, `j` `k` walk the rows as drawn: a line takes the caret, and a row no line stands on, a
gap's or a deleted line's, is held on its band. Through a shorter line the caret comes back to the
column it left. `za` folds the scope or opens the gap. Enforced by
`j_stops_on_a_gap_then_steps_onto_the_line_under_it` and
`j_through_a_short_line_comes_back_to_the_column_it_left`.
The sidebar's rows are lit and held across it whole, and its edge takes the accent when it has the
keys. The diff's map runs the column's whole height, square-cornered, its lens too,
and a changed row says so by its ground alone, its numbers left quiet.

**The retro theme shows the window through a colour tube.** Text and ink glow faintly past
their edge, every third pixel row is dimmed, and the corners are shaded. Nothing else changes:
the same rows, the same hues by meaning. Enforced by
`the_tube_glows_faintly_past_ink_and_dims_every_third_row`.

**Every pane is glass.** One kit `Pane` draws every panel and card. Raised on the lattice, it
shows the hex blurred under a see-through tint of the theme's base. Floating over the work, as
every menu, it takes the denser glass. Set into a
pane, it takes the band's ground. Its origin sets its colours: Groove's grey for the rail, the
sidebar, the terminals and Groove's own cards; the accent for what the agent writes, as RESUME and the review draft; orange for what the forge holds, as the MR and its
threads. Nothing bends, magnifies or lights a pane. A menu is ringed by the panels' hairline, and its rows run its whole width with no gap
between them, their ground rounded only where it meets the menu's corners. Enforced by
`a_menu_s_rows_span_its_whole_width_and_a_click_at_its_side_edge_hits_one`. A button on
glass lights under the pointer. Enforced by
`a_button_or_a_row_lights_a_ground_under_the_pointer`.

**The code's popups are cards.** The language servers' popup is ringed and tinted in the worst
diagnostic's colour, muted without one. Each diagnostic stands under a head in small capitals,
its kind and line in its colour, `WARNING · LINE 31`, then its message; the hover stands under
its own head. The completion list keeps its rows under a tinted head that counts them. Enforced
by `a_fault_s_popup_heads_on_its_kind_and_line` and
`a_diagnostic_heads_on_its_kind_and_line_in_its_colour_then_its_title_details_and_source`.

**Three grounds a row can take, and they never share a value.** Under the pointer is the
quietest, a selected row is stronger, and what a click acts on is stronger again. The row
the caret is on, and the row a list stands on — the open file, the shown commit, the kind
listed — take the selected ground. The rail is the exception: see below.

**The `?` line finds; the `:` line acts.** `alt+?` opens Groove's `?` line in the band at the
command line's foot. Its first word names a source: `file`, `grep`, `commit`, `session`,
`worktree`, `ns` or `kind`. Until one is named the band lists the sources alone, and TAB fills
the one chosen. Then one row a hit, ten at most, no preview. The arrows choose a row, TAB fills
it, Enter picks it and shuts the band. A query ranks a match in the file name first. What a
source picked lately stands first before a letter is typed, kept while Groove runs. `grep`
searches every file of the worktree, one row a line as `path:line`, Enter opening it at that
line. `commit` ranks the branch's commits by subject; Enter shows one in DIFF. Enforced by
`the_find_line_lists_only_the_sources_until_one_is_named_and_tab_fills_it`,
`the_find_line_ranks_the_worktree_files_and_opens_the_one_chosen`,
`grep_searches_every_file_lists_a_row_a_line_and_opens_one_at_its_line`,
`commits_are_asked_for_ranked_by_subject_and_one_opens_in_diff`,
`a_pick_comes_back_first_before_a_letter_is_typed`,
`a_namespace_picked_comes_back_first_under_recent` and
`a_text_search_finds_its_lines_and_the_commits_are_listed`.

**A session, a worktree, a kind and a namespace are one chord away.** `alt+f`, `alt+s`,
`alt+w`, `alt+k` and `alt+n` open the `?` line on `file`, `session`, `worktree`, `kind` and
`ns`. A session is found by its title, a worktree as `repo/branch`, a kind by its name, its
short names or its group; Enter lists the kind. The band needs a selected session.
Enforced by `alt_s_finds_a_session_by_its_title_and_selects_it`,
`alt_w_finds_a_worktree_by_repo_and_branch_ranked` and
`alt_k_finds_a_kind_by_its_name_its_short_name_or_its_group_and_lists_it`.

**The MR's text is the agent's.** `: mr` opens it, reads it again, approves or closes the
selected worktree's MR; it writes no title, body or comment. No box in the window holds them.
Push and pull are the shell's.

**A write or a loss asks in a popup.** Closing a file with unsaved edits, deleting a path,
a restart, scale, delete or sync of a cluster object, turning a task source off, letting the
shared repo go and deleting a skill open a popup in the middle of the window,
over the window dimmed. Its rows on the grid name the act and the object, then what the
act sets, a scale's count or a sync's prune, and a sync's counts, never its resources. `ENTER`
answers, `ESC` or a click outside keeps. No row turns into a question. Enforced by
`a_source_turns_off_only_once_confirmed`.

**A menu is a pane of the grid on its glass.** A row a choice; `j` and `k` hold one, enter
picks it, a click picks the row under it. Enforced by
`j_walks_a_menu_s_rows_and_enter_picks_the_one_held`.

### Kubernetes mode

- **List.** The list, under its band of its kind and its count, over the rows of every context
  and namespace in scope: the server's Table columns `kubectl get` shows, behind a cluster
  column and a namespace column where those tell rows apart; a status and a ready count in
  the colour of how the object stands. A time cell, the age or a last schedule, counts up
  live; the age from the object's creation. A header sorts by its column, numbers and ages
  by value, a second click turns the order round and a third lets it go; its edge drags the column's width,
  kept for the kind. `ctrl+f` opens a find bar over the rows: fuzzy name words —
  `bil-eu-st` keeps `billing-eu-staging` — and `label=value` words the server filters
  on. `alt+n` opens `? ns` and `alt+k` `? kind`. The table
  stands on the character grid: its header pinned in capitals, the sorted one lit with its caret, every
  column whole cells two apart, a dragged width kept to whole cells, every row one line at one
  size. The row the keys hold stands on the held band as on `FORGE`; the row a question stands
  on is tinted in the accent, and the row under the pointer is tinted. Enforced by
  `the_list_s_header_and_rows_stand_at_one_size_on_the_grid`. The find bar is a rounded
  field.
- **Object.** A row opens its object under `OPEN` in the sidebar, `describe · yaml · schema`,
  and `logs` for a pod. The object is read, with its events and its owners by name, and a pod's
  usage every 15 s, while it shows. As YAML it is the file editor's own view of the object,
  read-only.
- **Schema.** `schema` shows the fields of the object's kind as a tree of rows, a block each
  field: its type, `required`, then its description wrapped under its name. A click or `za`
  on a field folds its own fields; `za` on a field without any folds the one it stands in. The
  fields come from the cluster's OpenAPI the first time the view shows, kept a day on disk.
  Enforced by `the_schema_view_reads_its_kind_s_fields_and_a_click_unfolds_one`.
- **Describe.** Described, it is a pane of the grid, a block each section under a rule that
  folds it: conditions, a summary of facts a row each, a pod's containers, labels,
  annotations, relations and events. Its relations fold under each group (what owns it with
  its ready count, what it uses and how — mounted at a path, read as env by a container,
  pulling images —, what uses it); its containers are a table of whole cells (state, ready,
  restarts, the last end, CPU and memory each a bar of the usage against the limit with the
  request a tick) whose rows unfold into the image, the usage, probes, ports and mounts a
  row each, the ones not ready unfolded. Annotations, relations and events start folded. A
  name, an address, an image, a label or an event's message copies on a click; `y` copies
  the value of the row held, never its key. A link is underlined; Enter or `ctrl`+click
  opens it. Enforced by `a_condition_stands_on_one_row_with_why_it_is_not_met`,
  `a_container_not_ready_stands_unfolded_with_its_usage_and_a_click_folds_it` and
  `a_click_on_a_value_copies_it`.
- **Logs.** Its logs are rows of the grid, read-only, with a scrollbar whose thumb drags:
  a choice per container and one for all of them, the current run or the previous one, the
  last 5 minutes to 24 hours or from the start, each line after its clock; a line naming an
  error is red, a warning yellow. The file editor's keys walk a caret over the lines, and
  the view keeps it in sight. The view follows the last line until the wheel moves it up;
  `FOLLOW` at the end of the second row then follows it again. A stream holds 10 MB, its
  oldest lines going first, and picks up after a break from its last second. Its
  containers, runs and range are a pinned row under the band, and how the stream stands
  ends it.
- **Argo CD.** Argo CD's Applications list their project, sync, health, auto-sync and
  revision. An Application's heading adds the commit its first git source on a branch
  synced to, short. An Application's describe holds its last sync, red when it failed and blue
  while it runs, its heading included; its conditions; its sync, a table with each source on
  its folding row with where it reads from, then the commit it targets and the one it last
  synced as coloured words, one row when they agree, each with the author, age and first
  line of its message read once from Argo CD; its rule is the sync state with the resources
  out of sync and whether the target moved, on the warning's tint while out of sync; its
  sync policy, automated or not, the sync options, the retry and the project's sync windows,
  open or shut, read again each minute; its heading's REFRESH runs at once and its SYNC
  opens the diff it would apply and asks in a popup, a prune toggle off until switched on,
  then opens the resources on the sync; a row's menu offers sync, refresh and hard refresh,
  the prune left to the popup's toggle; a resource out of sync or to prune offers its own
  sync on its menu and on `s`, asked in the popup. A sync sends no sync options, so the Application's own apply; and
  where it syncs to. The summary names the context the
  destination stands on: the Application's own for the in-cluster address, else the one
  added whose server matches, read once from the kubeconfig without a sign-in check. A
  resource's row opens its object there; under out of sync it opens the diff view on its file
  instead. A row's right-click offers the skills of its kind, as a list row's does. The find key
  opens a find bar over the band, as over the list: its words narrow the rows by name, and
  the filters count what they hold, the bar aside. A git source's address, ctrl+clicked, opens the
  files on its repo, selected in the session or added from the pool, cut from the branch
  the source follows when it is one; a commit of it, ctrl+clicked, shows in the diff as
  a commit of the list does, fetched first when the clone lacks it. Its `diff` view is the
  diff itself, read-only, over what differs between the desired state and the live one as
  Argo CD computes it (hooks left out, a resource to prune all removed, one missing live
  all added), each resource a file of YAML: the stream, its heads and folds, gaps, split,
  colours and find, no seen mark. It reads again when Argo CD compares the Application
  again or its synced revision moves, one read at a time, the stream and its colours made
  off the main thread; the worktree's change comes back once the view is left. Its `resources` view
  filters by degraded (Argo CD's health, out of sync or not), out of sync, syncing or all,
  each in its colour with its count; it opens on the sync while one runs, else on the
  first of degraded and out of sync to hold any, else on all. Its filters are tabs in their
  colours, the chosen one in brackets, pinned over a pinned header. Both it and syncing stand on
  the grid in columns of whole cells, the header sorting each group's rows and its gaps dragging widths kept for both; a group
  is a rule with its counts, which folds it. Resources stand by
  kind, the kinds with something to see first (degraded, out of sync, to prune or failed); under all, a kind with nothing to see stands
  folded. Each resource stands with its health from Argo CD's resource tree, when the
  Application stands on the hub context: Argo CD's API, reached through the hub's API
  server on the token `argocd login --sso` left, which `argocd account get-user-info` refreshes
  once Argo CD refuses it, then asked again once, read once when the view opens, then
  followed on Argo CD's stream while it shows; a kind's rule counts the degraded and
  the progressing. When Argo CD refuses the read, the filters' row says at its right end
  what it answered, and how to sign in again; off the hub, it says so, and the diff view too. Syncing shows the sync's line on its colour, a square bar at its end that
  fills resource by resource, then the PreSync hooks, each wave in order with its Sync
  hooks named in their kind's column, and the hooks after, each step applied, applying, waiting or failed; a
  stage done stands folded.
- **Pins.** **A pinned list keeps its kind and its scope, and belongs to the session.** The
  list's pin keeps it under `LISTS` in the sidebar: the kind, and the contexts and
  namespaces it reads as the list shows them. A click on it brings that list back; the pin
  again or its cross lets it go. A list not pinned stands in the middle alone, and picking a
  kind replaces it. Pins outlive the window. Enforced by
  `pin_keeps_the_list_under_lists_a_click_brings_it_back_and_pin_or_its_cross_lets_it_go`
  and `a_pinned_list_comes_back_with_its_session_and_an_unpinned_one_does_not`.
- **Kinds.** Under `KINDS`, the kinds the contexts serve, indented under headings that fold:
  workloads, network, config, storage, RBAC and other for Kubernetes' own, one a CRD group by
  its name, then cluster for the built-in kinds not namespaced. No counts, no health marks. A
  heading or a kind under the pointer lights, and the kind listed stands on a square held
  ground. Enforced by `a_crd_stands_under_its_own_group_and_the_rbac_kinds_under_theirs`,
  `the_kind_listed_stands_on_a_square_held_ground` and
  `the_arrows_scroll_the_kinds_to_keep_the_line_stood_on_in_sight`.


### Cluster write

**A cluster write or a pod command waits in the ask pane.** It opens in a pane cut beside
the one with the keys, which keeps them; its edge is in the attention peach. Its head row,
on the grid, says what it asks in capitals, then the object, with **APPROVE** and **REFUSE**
at its right once the change is read. A write shows its diff under the head, read-only,
over the object's YAML before → after, its files in the sidebar while the pane has the keys.
A pod command shows the pod, the container, the command, and, faint, the one line the agent
gave on what it does. The write's change holds a slot of its own until it is decided, apart
from the worktree's change, which `DIFF` keeps, and from an Application's drift: each pane
draws the change of the view it shows, whichever pane has the keys. The object stands as
`<context>/<namespace>/<Kind>/<name>.yaml`, as a drifted resource stands as
`argo/<namespace>/<Kind>/<name>.yaml`, both its YAML without status or server fields. With
the ask pane holding the keys, Enter approves and Esc refuses; Esc anywhere else, the `a`
key and the `:` line decide nothing. Closing the pane refuses. The pane shows the ask
only: a tab picked while it has the keys leaves it on the ask. One ask stands at a time.
Closing, deleting or reloading the session is refused until it is answered. Another session
can be selected meanwhile; back on this one, the pane shows again. Once the write is
answered, the pane closes. Enforced by
`a_waiting_write_opens_the_ask_pane_beside_and_leaves_the_keys_where_they_were`,
`diff_keeps_the_worktree_s_change_while_a_write_waits`,
`enter_in_the_ask_pane_approves_and_esc_refuses`,
`esc_in_another_pane_refuses_nothing`,
`closing_the_ask_pane_refuses_the_write`,
`once_the_write_is_answered_the_ask_pane_closes`,
`a_on_the_rail_does_not_approve_the_ask`,
`a_tab_picked_on_the_ask_pane_leaves_it_on_its_ask`,
`the_head_row_s_approve_lets_a_cluster_write_through`,
`a_write_is_answered_only_once_its_change_is_read`,
`an_exec_ask_shows_its_pod_container_command_and_what_it_is_for`,
`once_one_write_is_answered_the_next_one_s_change_is_shown`,
`a_session_waiting_on_a_cluster_write_is_not_closed_before_it_is_answered`,
`a_review_holds_its_change_apart_until_its_own_write_is_decided`,
`a_drift_and_a_cluster_write_each_keep_their_own_slot`,
`a_cluster_write_waiting_leaves_the_application_s_diff_its_drift`,
`the_application_s_diff_and_the_worktree_s_change_each_show_their_own_side_by_side` and
`the_application_s_band_stands_once_when_the_other_pane_takes_the_keys`.

**An object scales, restarts and goes from its row.** A list row's right-click offers
**scale** on a Deployment or a StatefulSet, **restart** on those and a DaemonSet, and
**delete** on every object, above the skills of its kind. Picking one asks in the popup. A scale shows the count the row wants between **−** and **+**, no **−** at none,
and sends the count set to the `scale` subresource. A restart stamps the pod template, as
`kubectl rollout restart` does. A delete takes the object's dependents after it. **keep**
sends nothing; the timeline says what landed. An open object's row offers its own menu, not
the skills. Enforced by
`a_deployment_s_row_asks_its_restart_in_a_popup_and_restart_sends_it`,
`keep_leaves_the_deployment_as_it_is`,
`a_scale_starts_from_the_count_the_row_wants_and_steps_before_it_is_sent`,
`a_scale_to_none_offers_no_step_down`,
`enter_answers_the_popup_and_a_click_outside_keeps`,
`a_pod_s_row_offers_its_shell_then_its_delete_asked_in_a_popup`,
`an_open_object_s_row_opens_its_own_menu_and_not_the_skills`,
`a_restart_stamps_the_pod_template_of_a_workload_and_refuses_a_pod`,
`a_scale_patches_the_scale_subresource_of_a_deployment_and_refuses_a_daemonset` and
`a_dry_run_delete_says_so_in_its_body_on_the_version_seen`.

**A pod's row opens a shell in it.** Its right-click offers **shell** first, one per
container once the pod's tab has read several, kubectl's own pick otherwise. It opens the
terminal drawer, the keys going to it, and types `kubectl exec` with bash where the container
has it, sh otherwise, at the terminal's next prompt. Nothing asks first, and a context set
read-only refuses it. Enforced by
`a_pod_s_shell_opens_the_drawer_with_the_keys_going_to_it`,
`a_pod_s_shell_is_typed_into_the_session_s_terminal`,
`a_read_only_context_refuses_a_pod_s_shell` and
`a_shell_in_a_pod_takes_the_keys_on_a_terminal`.

**An object's YAML is edited from its bar.** A bar between the object's band and its YAML
starts with **EDIT**: until it is pressed the YAML is read-only and no key changes it.
**EDIT**, where the session may write and the context is not read-only, starts a draft from
the YAML as it stands; every key, a paste included, then edits it. **EDIT** gives its place
to **APPLY** and **DISCARD**, which throws the draft away; all are bordered words in capitals, **APPLY** and **EDIT** in peach as **Approve**
is. The draft stands while the object moves on, the bar saying so. **APPLY** reads the
draft back as a merge patch, refused when it does not read, changes nothing or touches what
the server writes, and tries it on the version the draft started from: an object that moved
since is refused there. The edit then waits as a cluster write does, in the ask pane under
**APPLY EDIT TO A CLUSTER OBJECT**; **Approve** makes it on that version and ends the draft,
**Refuse** keeps it. Enforced by
`an_edit_of_the_yaml_is_reviewed_with_the_agent_asleep_then_lands_and_ends_the_draft`,
`an_edit_of_what_the_server_writes_is_refused_and_says_which`,
`the_yaml_stands_read_only_until_edit_is_pressed`,
`a_draft_takes_every_edit_and_stands_while_the_object_moves_on` and
`a_read_only_context_keeps_an_object_s_yaml_read_only`.

## Settings

Config's surface. A panel over the session, as the board's; Esc or a click outside it returns
to where the user was. Reached from its chord, `alt+,`, and `: settings`. Its search stands on
top: `/` or a click types in it, and every section's matching rows show under their section and
group. Under it, a pane of the grid: the sections pinned as one choice, `h` and `l` between
them, then each group under its name, a row a setting, its label left and its fields right.
`j` and `k` walk the rows; enter presses the row's field. Clusters alone is a table,
since each context holds several settings. Enforced by
`l_on_the_sections_row_steps_to_the_next_section` and `enter_on_a_switch_walked_to_flips_it`.

**Setup opens on its own once.** At start Groove checks the environment; when a required
program is missing, claude is signed out or no config file stands, Settings opens on Setup,
once a launch, unless the user acted first. A section that still needs something shows its
count beside its name. Enforced by `setup_opens_once_when_the_first_check_finds_something_left`.

| Section | Rows |
|---|---|
| Setup | the environment check of [config](capabilities/config.md#setup), each program with its version and a mark · claude login · the config file, the state database and the worktree root as paths · next, Providers, while no task source stands |
| Providers | each task source, Notion or GitHub: its toggle with its gaps counted, where it is read from, then its fields, its status values and its priority values under their own headings, each a picker with what its gap costs beside it · forge tokens, gh and glab, present or missing |
| Clusters | a table, not rows: each added context with its hue and name, its read-only and Argo hub toggles, its login and remove; only the toggles and buttons act · then the kubeconfig's other contexts, each with add |
| Agent | the shared repo, by URL and branch · the skills — core, the user's own, shared — each with its toggle |
| Appearance | theme — Defense (teal-black and steel, cyan for what is live and for focus, amber for what asks, coral for what fails; its terminals in the same colours), Defense light (the same by day: pale steel, deep cyan, burnt amber, red), Retro (a colour tube: warm white on near black, the defense hues a step brighter) · Lilex everywhere · one size for all · reduce motion |
| Language servers | each server the config names: its switch, the languages it serves, its program and what the check found it to be |
| Preferences | the forge poll's interval and its stale threshold |
| Keymap | every action with its chords; a chord is rebound by pressing it |
