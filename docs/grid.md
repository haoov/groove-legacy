# The grid

Every pane draws on one character grid. A pane is a grid of rows, and a view only builds
rows. One engine lays them out, walks them, paints them and answers their keys. This file
holds the layers of that engine and the rules each layer follows. The engine lives in
`crates/ui/ui/src/views/grid.rs` and its directory.

## The layers

| Layer | Holds | Rule |
|---|---|---|
| L0 Cells | one cell size, the sight over the rows, the place of the caret | one mono size for every grid, terminals included |
| L1 Row | spans of text on one line, and what the row does | a row is pure: no pointer, no clock, no drag, no held state |
| L2 Block | the rows of one meaning, under a key and a stamp | a block lays out again only when its stamp or the width changes |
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
- **A key is a meaning, never a position.** A block's key and a row's key name what it shows,
  so the held row stays on its meaning when rows come and go. Keys are unique in a grid.
- **A stamp is a revision counter, never a content hash.** The source of a block counts its
  changes; the block lays out again when the count moves.
- **Time is resolved at paint.** A row holds the instant; the painter writes `3m` or `now`, so
  the clock never lays a block out again.
- **The overlay paints the place.** The held band, the hover, the drop mark, the search hits,
  VISUAL and the asked tint come from the place each frame. A row never carries them.
- **Only what shows is built.** A block lays out the rows in sight; a fold builds its body
  only while open.

## The components

| Component | Is | Covers |
|---|---|---|
| Fold | a head row and a body, a rule or a node | object sections, resource kinds, sync stages, MR cards, steps |
| Table | whole-cell columns under a sticky header that sorts and drags | the Kubernetes list, resources, the board; a list is a table with no header |
| Field | one row: text, toggle, count, choice, state or pick, maybe secret | filters, tabs, one-line messages, settings |
| Prose | wrapped text with code, quotes and tables | the conversation, MR bodies, task bodies |
| Slot | pixels in a box of whole cells | charts and images |

A tab strip is a choice field. A menu is a popup pane whose held row is the pick.

## The terminal

The drawer holds one terminal. It is a pane: the lines it keeps and its screen are one block
of rows, laid a page at a time, each span in the pen the terminal printed it in. The block's
stamp is the terminal's revision, which moves with each chunk the shell prints. The kit paints
these rows as terminal cells. NORMAL walks the rows. INSERT passes each key to the shell, and
its cursor stands solid on the shell's cursor. The status line and the agent's line stay frame.

## A frame

1. The frame lays out the boxes. Each pane gets its rows and columns in whole cells.
2. Each pane counts its blocks. A block whose key, stamp and width did not change keeps its
   laid rows.
3. The sight takes the rows in view, under the pinned rows.
4. The painter draws the rows, then the overlay from the place.
5. A key walks the rows of the last frame and answers one change of place or one command.
