# The grid

Every pane draws on one character grid. A pane is a grid of rows, and a view only builds
rows. One engine lays them out, walks them, paints them and answers their keys. This file
holds the layers of that engine and the rules each layer follows. The engine lives in the
kit, `crates/ui/kit/src/grid.rs` and its directory, generic over the target a click names.
The pane binding lives in `crates/ui/ui/src/grid.rs`: the `Pane` trait, the place, the walk
and the rows aimed at the app's `Target`.

## The layers

| Layer | Holds | Rule |
|---|---|---|
| L0 Cells | one cell size, the sight over the rows, the place of the caret | one mono size for every grid, terminals included |
| L1 Row | spans of text on one line, and what the row does | a row is pure: no pointer, no clock, no drag, no held state |
| L2 Block | the items of one meaning, under a key and a stamp | the block counts its items; only the items in sight are laid |
| L2a Item | the rows of one thing in a block, under an id and a stamp | an item lays out again only when its stamp or the width changes |
| L3 Components | Fold, Table, Field, Prose, Slot | a view builds from components, not from rows by hand |
| L4 Pane | pinned rows, one place, the overlay, the keys | the place is the only state; the overlay paints it each frame |
| L5 Frame | layout, splitters, popups, columns beside a pane, anchored marks | the frame holds no text a key can reach |

## The rules

- **Anything focusable, typed into or keyed is a row.** A header, a filter strip, a band of
  tabs and a one-line message are rows. The frame draws only boxes, rules and pixels.
- **What stays in place over a pane's rows is pinned rows of its grid.** `k` walks onto them,
  and `h` and `l` press their sides.
- **One cell for all.** A cell is as wide as the mono face's advance and as tall as its line.
  A grid row and a terminal row are the same height.
- **A width is counted in cells.** A wide character takes two cells. Column widths, drags and
  the caret move in whole cells.
- **A key is a meaning, never a position.** A held row is its block's key, its item's id and
  its row in the item. Each names what it shows, so the held row stays on its meaning when
  rows come and go. Block keys are unique in a grid, item ids in their block. A block built
  whole names its items as it writes them. Enforced by
  `a_resource_held_stays_held_when_one_comes_above_it_in_its_kind` and
  `a_step_held_stays_held_when_a_step_lands_above_it`.
- **An item gives its height unlaid.** An item tells its row count at a width; a wrapped item
  counts it from cell widths. An item that cannot is laid once to count it.
- **A stamp is a revision counter, never a content hash.** The source of a block counts its
  changes; the block lays out again when the count moves. A store compares a read with the one
  it holds and moves only the counters of what changed: a resource's health, an object's
  one-time reads. Enforced by `a_health_poll_lays_only_the_resources_whose_health_changed`.
- **Time is resolved at paint.** A row holds the instant; the painter writes `3m` or `now`, so
  the clock never lays a block out again. The painter keeps the earliest instant an age it
  wrote turns, and the window redraws once then. A store keeps the instant, never the age it
  reads. Enforced by `a_frame_that_shows_now_asks_a_redraw_when_it_turns_to_a_minute` and
  `a_listed_age_is_painted_from_its_instant_and_wakes_the_frame_when_it_turns`.
- **The overlay paints the place.** The held band, the hover, the drop mark, the search hits,
  VISUAL and the asked tint come from the place each frame. A row never carries them.
- **Only what shows is built.** A block lays out the rows in sight; a fold builds its body
  only while open.
- **A block is an indexed source of items.** It tells its item count, each item's id and
  stamp, and each item's row count at a width. The engine lays only the items in sight and
  keeps each one under its block, id, stamp and width. A view's items, a text's lines and the
  terminal's lines are all such sources; a block built whole is one item. A source that keeps
  where its items start, as a wrapped text does, answers those starts itself; else the engine
  counts them and counts again only what follows a change.
- **A log lays a line once.** A log's lines are its items, each under its number counted
  from the stream's first line. A line that lands lays only itself; a scroll lays only the
  lines new to the sight. Enforced by `a_still_frame_of_a_long_log_lays_no_line`,
  `a_line_landing_while_the_view_follows_lays_that_line_alone` and
  `a_scroll_lays_only_the_lines_new_to_the_sight`.
- **A line keeps its id while it stands; an edit moves its stamp.** Every line of a buffer has
  an id and a stamp. An edit moves the stamps of the lines it touched and gives a new id only
  to a line it adds; a parse moves the stamps of the lines whose colours it changed. A
  keystroke lays its own line and a still frame lays none. Enforced by
  `a_keystroke_lays_its_line_alone_and_a_parse_that_changes_no_colour_lays_none` and
  `a_new_line_lays_the_two_lines_it_made_and_none_after`.
- **The code's text is rows of the grid.** `FILES` and an object's YAML lay each line as an
  item under its id and stamp. `DIFF` lays the focused file as one block, each of its rows an
  item named by its side and line, kept while that line's stamp holds. Split lays the two
  sides as two grids under one scroll. The grounds, the gutter, the bands and the marks are
  painted around those rows each frame, on whole cells: no line is copied for a frame.
  Enforced by
  `a_still_frame_of_a_long_diff_lays_no_row` and
  `a_keystroke_in_a_diffed_line_lays_that_line_s_rows_alone`.
- **A wrapped row never splits a wide character.** A wide character that would start on a row's
  last cell starts the next row, and the cell it leaves stays blank. Enforced by
  `a_wrapped_line_of_wide_characters_never_splits_one_across_two_rows` and
  `down_on_a_wrapped_line_of_wide_characters_keeps_to_its_cell`.

## The components

| Component | Is | Covers |
|---|---|---|
| Fold | a head row and a body, a rule or a node | object sections, resource kinds, sync stages, MR cards, steps, the sidebar's folders and stages |
| Table | whole-cell columns under a sticky header that sorts and drags | the Kubernetes list, resources, the board; a list is a table with no header |
| Field | one row: text, toggle, count, choice, state or pick, maybe secret | filters, tabs, one-line messages, settings |
| Prose | wrapped text with code, quotes and tables | the conversation, MR bodies, task bodies |
| Slot | pixels in a box of whole cells | charts and images |

A tab strip is a choice field. A menu is a popup pane whose held row is the pick.

## The terminal

The drawer holds one terminal. It is a pane: the lines it keeps and its screen are one block,
each line an item laid in the pen the terminal printed it in. A line's id is its number since
the terminal started, so a line keeps it when the scrollback sheds the lines over it. A line
above the screen keeps its stamp until a clear, a resize or new colours; a line on the screen
takes the terminal's revision, which moves with each chunk the shell prints. Enforced by
`the_row_held_in_normal_stays_on_its_line_as_the_scrollback_sheds_its_head`. The kit paints
these rows as terminal cells. NORMAL walks the rows. INSERT passes each key to the shell, and
its cursor stands solid on the shell's cursor. The status line and the agent's line stay frame.

## A frame

1. The frame lays out the boxes. Each pane gets its rows and columns in whole cells.
2. Each pane counts its blocks and their items. An item whose id, stamp and width did not
   change keeps its laid rows.
3. The sight takes the rows in view, under the pinned rows.
4. The painter draws the rows, then the overlay from the place, and keeps when an age turns.
5. A key walks the rows of the last frame and answers one change of place or one command.
