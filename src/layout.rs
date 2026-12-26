//! Responsive terminal grids with fixed tracks, weighted tracks and display-cell hit testing.
mod bands;
mod geometry;
mod paint;
mod rich;
pub use rich::TextEffects;

use std::sync::Arc;

use ratatui::{buffer::Buffer, style::Style, text::Text};
pub use ratatui::{
    layout::{Alignment, Position, Rect},
    widgets::{BorderType, Borders, Padding},
};

pub use bands::{render_band, FrameBands};
pub use geometry::{CellBounds, GridGeometry, TrackBounds};
pub use paint::place_text;

/// A border may reserve space with invisible glyphs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Border {
    pub kind: BorderType,
    pub sides: Borders,
    pub style: Style,
    pub hidden: bool,
}

impl Border {
    pub fn new(kind: BorderType, style: Style) -> Self {
        Self {
            kind,
            sides: Borders::ALL,
            style,
            hidden: false,
        }
    }

    pub fn hidden() -> Self {
        Self {
            hidden: true,
            ..Self::new(BorderType::Plain, Style::default())
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VerticalAlignment {
    #[default]
    Top,
    Center,
    Bottom,
}

/// Decorations and alignment for a grid, track or cell.
#[derive(Clone, Copy, Debug, Default)]
pub struct BoxStyle {
    pub text: Style,
    pub border: Option<Border>,
    pub padding: Padding,
    pub margin: Padding,
    pub horizontal: Alignment,
    pub vertical: VerticalAlignment,
    pub pass_style: bool,
    /// Explicit start alignments override alignments inherited from a parent.
    pub own_horizontal: bool,
    pub own_vertical: bool,
    pub padding_char: Option<char>,
    pub margin_char: Option<char>,
}

type DrawWidget = dyn Fn(Rect, &mut Buffer);

#[derive(Clone)]
enum Content {
    Text(Text<'static>),
    Generator(Arc<dyn Fn(CellBounds) -> Text<'static>>),
    Ansi(String),
    Grid(Box<FlexBox>),
    Widget(Arc<DrawWidget>),
}

/// One weighted cell. The containing row or column allocates its dimensions.
#[derive(Clone)]
pub struct Cell {
    pub id: String,
    pub ratio_x: u16,
    pub ratio_y: u16,
    pub min_width: u16,
    pub min_height: u16,
    pub fixed_width: u16,
    pub fixed_height: u16,
    pub decoration: BoxStyle,
    pub effects: TextEffects,
    content: Content,
}

impl Cell {
    pub fn new(ratio_x: u16, ratio_y: u16) -> Self {
        Self {
            id: String::new(),
            ratio_x,
            ratio_y,
            min_width: 0,
            min_height: 0,
            fixed_width: 0,
            fixed_height: 0,
            decoration: BoxStyle::default(),
            effects: TextEffects::default(),
            content: Content::Text(Text::default()),
        }
    }

    pub fn named(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }
    pub fn fixed_width(mut self, size: u16) -> Self {
        self.fixed_width = size;
        self
    }
    pub fn fixed_height(mut self, size: u16) -> Self {
        self.fixed_height = size;
        self
    }
    pub fn minimum(mut self, width: u16, height: u16) -> Self {
        self.min_width = width;
        self.min_height = height;
        self
    }
    pub fn text(mut self, text: impl Into<Text<'static>>) -> Self {
        self.set_text(text);
        self
    }
    pub fn set_text(&mut self, text: impl Into<Text<'static>>) {
        self.content = Content::Text(text.into());
    }
    pub fn generator(mut self, generate: impl Fn(u16, u16) -> Text<'static> + 'static) -> Self {
        self.content = Content::Generator(Arc::new(move |b| {
            generate(b.content.width, b.content.height)
        }));
        self
    }
    pub fn positioned_generator(
        mut self,
        generate: impl Fn(CellBounds) -> Text<'static> + 'static,
    ) -> Self {
        self.content = Content::Generator(Arc::new(generate));
        self
    }
    pub fn ansi(mut self, value: impl Into<String>) -> Self {
        self.content = Content::Ansi(value.into());
        self
    }
    /// Evaluates the content at the allocated bounds before fitting it to the grid.
    pub fn content_at(&self, bounds: CellBounds) -> Option<Text<'static>> {
        match &self.content {
            Content::Text(t) => Some(t.clone()),
            Content::Generator(f) => Some(f(bounds)),
            Content::Ansi(s) => Some(Text::raw(s.clone())),
            _ => None,
        }
    }
    pub fn nested(mut self, grid: FlexBox) -> Self {
        self.content = Content::Grid(Box::new(grid));
        self
    }
    pub fn nested_grid(&self) -> Option<&FlexBox> {
        match &self.content {
            Content::Grid(grid) => Some(grid),
            _ => None,
        }
    }

    pub fn nested_grid_mut(&mut self) -> Option<&mut FlexBox> {
        match &mut self.content {
            Content::Grid(grid) => Some(grid),
            _ => None,
        }
    }

    /// Draws a custom widget inside the visible content rectangle.
    pub fn widget(mut self, draw: impl Fn(Rect, &mut Buffer) + 'static) -> Self {
        self.content = Content::Widget(Arc::new(draw));
        self
    }
    pub fn style(mut self, style: Style) -> Self {
        self.decoration.text = style;
        self
    }
    pub fn border(mut self, border: Border) -> Self {
        self.decoration.border = Some(border);
        self
    }
    pub fn align(mut self, x: Alignment, y: VerticalAlignment) -> Self {
        self.decoration.horizontal = x;
        self.decoration.own_horizontal = true;
        self.decoration.own_vertical = true;
        self.decoration.vertical = y;
        self
    }
    pub fn decorated(mut self, style: BoxStyle) -> Self {
        self.decoration = style;
        self
    }
}

/// A row in a vertical grid, or a column in a horizontal grid.
#[derive(Default, Clone)]
pub struct Row {
    pub cells: Vec<Cell>,
    pub fixed_size: u16,
    pub decoration: BoxStyle,
    pub effects: TextEffects,
}

pub type Column = Row;

impl Row {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn push(&mut self, mut cell: Cell) {
        if cell.id.is_empty() {
            cell.id = self.cells.len().to_string();
        }
        self.cells.push(cell);
    }
    pub fn cell(mut self, cell: Cell) -> Self {
        self.push(cell);
        self
    }
    pub fn fixed(mut self, size: u16) -> Self {
        self.fixed_size = size;
        self
    }
    pub fn decorated(mut self, style: BoxStyle) -> Self {
        self.decoration = style;
        self
    }
    pub fn replace_cell(&mut self, index: usize, mut cell: Cell) -> bool {
        let Some(existing) = self.cells.get_mut(index) else {
            return false;
        };
        if cell.id.is_empty() {
            cell.id = index.to_string();
        }
        *existing = cell;
        true
    }
    pub fn by_id(&self, id: &str) -> Option<&Cell> {
        self.cells.iter().find(|cell| cell.id == id)
    }
}

/// Rows stack from the top. Horizontal grids place columns from the left.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    #[default]
    Rows,
    Columns,
}

#[derive(Clone, Default)]
pub struct FlexBox {
    /// Viewport supplied to a content builder, in terminal coordinates.
    pub area: Rect,
    pub direction: Direction,
    pub tracks: Vec<Row>,
    pub decoration: BoxStyle,
    pub effects: TextEffects,
    pub fixed_track_size: u16,
    pub track_alignment: Alignment,
    /// Fraction of spare space before a short track. Values clamp to the range zero to one.
    pub track_fraction: Option<f64>,
}

impl FlexBox {
    pub fn for_area(area: Rect) -> Self {
        Self {
            area,
            ..Self::default()
        }
    }
    pub fn new() -> Self {
        Self::default()
    }
    pub fn horizontal() -> Self {
        Self {
            direction: Direction::Columns,
            ..Self::default()
        }
    }
    pub fn push(&mut self, track: Row) {
        self.tracks.push(track);
    }
    pub fn track(mut self, track: Row) -> Self {
        self.push(track);
        self
    }
    pub fn cell_mut(&mut self, track: usize, index: usize) -> Option<&mut Cell> {
        self.tracks.get_mut(track)?.cells.get_mut(index)
    }
    pub fn cell_at(&self, area: Rect, pos: Position) -> Option<&Cell> {
        let (track, index) = self.geometry(area).hit(pos)?;
        self.tracks.get(track)?.cells.get(index)
    }
    /// Returns the innermost cell at a terminal position, including nested grids.
    pub fn deepest_cell_at(&self, area: Rect, position: Position) -> Option<&Cell> {
        let geometry = self.geometry(area);
        let (track, index) = geometry.hit(position)?;
        let cell = &self.tracks[track].cells[index];
        let content = geometry.tracks[track].cells[index].content;
        cell.nested_grid()
            .and_then(|child| child.deepest_cell_at(content, position))
            .or(Some(cell))
    }
    pub fn render(&self, area: Rect, buffer: &mut Buffer) {
        self.render_with_geometry(area, buffer);
    }

    pub fn render_with_geometry(&self, area: Rect, buffer: &mut Buffer) -> GridGeometry {
        self.paint(
            area,
            buffer.area.intersection(area),
            buffer,
            &mut rich::Attributes::default(),
        )
    }
}

impl ratatui::widgets::Widget for &FlexBox {
    fn render(self, area: Rect, buf: &mut Buffer) {
        FlexBox::render(self, area, buf);
    }
}
