pub fn text(number: u8) -> &'static str {
    match number {
        1 => {
            r#"Demo 1: FlexBox Simple

Basic grid of colored cells using ratio-based sizing.

Each cell is created with NewCell(ratioX, ratioY):
- ratioX: width ratio relative to siblings in the row
- ratioY: height ratio relative to other rows

Row 1: 3 cells [1:6] - equal width, tall
Row 2: 7 cells with varying width ratios [2:4] to [4:4]
Row 3: 5 cells [2:5] to [10:5] - center cell widest
Row 4: 5 cells with varying height ratios [1:2] to [1:4]

Press 'a' to close | 'q' to quit"#
        }
        2 => {
            r#"Demo 2: FlexBox Horizontal

Column-based layout using HorizontalFlexBox.

Unlike regular FlexBox (rows stacked vertically),
HorizontalFlexBox arranges columns side-by-side,
with cells stacking vertically within each column.

Column 1: 2 cells [1:1] stacked vertically
Column 2: 1 cell [2:1] - takes 2x width ratio
Column 3: 3 cells with varying heights [1:1], [1:2], [1:1]

Press 'a' to close | 'q' to quit"#
        }
        3 => {
            r#"Demo 3: FlexBox with Table

Embedded table inside a flexbox layout with CSV data.

Shows how to nest a Table component inside a FlexBox cell.
The table is placed in the center cell of row 2: the cell's
content generator sizes the table to the cell and renders it,
and the cell's position tells where a mouse click landed in it.

Navigation:
- Arrow keys, click, wheel: Move cursor in table
- Ctrl+S, click a header: Sort by that column
- Enter/Space: Copy cell value to random flexbox cells
- Type letters, paste: Filter current column
- Backspace: Clear filter character

Press 'a' to close | 'q' to quit"#
        }
        6 => {
            r#"Demo 6: Nested Borders

Recursive FlexBox with nested borders.

Uses ContentGenerator to create infinitely nested
FlexBoxes, each with a colored border. Nesting
continues until the space becomes too small.

The depth counter shows how many levels deep
the recursion reached.

Press 'b' to cycle border types:
Normal → Rounded → Thick → Double

Press 'a' to close | 'q' to quit"#
        }
        7 => {
            r#"Demo 7: Simple Borders

Grid of labeled cells with different border styles.

Each cell shows its label (A-T) and ratio [X:Y].
The ratio determines relative cell size:
- First number: width ratio within the row
- Second number: height ratio for the row
A cell with room for one line shows only its label.

Press 'b' to cycle styles:
Fill → Hidden → Normal → Rounded → Thick → Double

Press 'a' to close | 'q' to quit"#
        }
        8 => {
            r#"Demo 8: Fixed Row Heights

Demonstrates SetFixedHeight for rows.

In Fixed mode (default):
- Header and Footer rows have fixed 3-row height
- Content area expands to fill remaining space

In Dynamic mode:
- All rows use ratio-based heights
- Header/Footer shrink proportionally

Press 'm' to toggle Fixed/Dynamic mode.

Press 'a' to close | 'q' to quit"#
        }
        9 => {
            r#"Demo 9: Fixed Column Widths

Demonstrates SetFixedWidth for cells.

In Fixed mode (default):
- Sidebar: fixed 20 columns
- Info panel: fixed 25 columns
- Content: expands to fill remaining space

In Dynamic mode:
- All cells use ratio-based widths
- Sidebar=1/5, Content=3/5, Info=1/5

Press 'm' to toggle Fixed/Dynamic mode.

Press 'a' to close | 'q' to quit"#
        }
        10 => {
            r#"Demo 10: Mixed Fixed/Dynamic

Combines fixed and dynamic sizing in one layout.

In Fixed mode:
- Row 1: fixed height, sidebar/info fixed width
- Row 2: dynamic height, nav/details fixed width
- Row 3: dynamic height, left/right fixed width
- Row 4: fixed height, first/last cell fixed width

In Dynamic mode:
- All cells use ratio-based sizing

Press 'b' border | 'm' mode | 'h' hide text

Press 'a' to close | 'q' to quit"#
        }
        11 => {
            r#"Demo 11: Per-Cell Configuration

Interactive cell configuration demo.

Select any cell (C-W) to configure it:
- Press 'w' to toggle fixed/dynamic width
- Press 'h' to toggle fixed/dynamic height
- Type numbers to set values
- Press Enter to confirm, ESC to cancel

Cell labels start at C and skip H
(H is used for hide text command).

Press 'b' border | 'h' text visibility

Press 'a' to close | 'q' to quit"#
        }
        12 => {
            r#"Demo 12: Row Alignment

SetRowAlign places whole rows inside the box. A row
narrower than the box sits left, center or right.
Text inside the cells does not move.

Press 'r' to cycle: Left → Center → Right

Rows 6 & 7 have a fixed width of 140. On a wider
terminal they are narrower than the box and show the
effect. On a narrower one they run off the right edge
and are cut. Other rows take full width and never move.

Press 'a' to close | 'q' to quit"#
        }
        13 => {
            r#"Demo 13: Mouse and Cursor

Cells know where they are in the box.

A click selects the cell under the pointer: CellAt turns
the pointer's position into a cell.

The terminal's cursor sits at the start of the selected
cell's content, the position GetContentBounds returns.

Every cell shows its bounds: (left,top)-(right,bottom).

Keys:
- Click: Select the cell under the pointer
- Arrow keys: Select the next or the previous cell

Press 'a' to close | 'q' to quit"#
        }
        _ => "",
    }
}
