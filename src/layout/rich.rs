//! Terminal attributes that a Ratatui buffer cannot store.
use super::*;
use crate::overlays::{render_cells, Cell as TerminalCell, Paint};
use ratatui::style::{Color, Modifier};
use std::collections::HashMap;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Default)]
pub struct TextEffects {
    /// OSC 8 parameters and destination separated by a semicolon.
    pub hyperlink: String,
    /// Terminal underline style (single, double, curly, dotted or dashed).
    pub underline: u8,
    pub border_gradient: Vec<Color>,
}
impl TextEffects {
    pub fn linked(destination: &str) -> Self {
        Self {
            hyperlink: format!(";{destination}"),
            ..Self::default()
        }
    }
}

#[derive(Default)]
pub(super) struct Attributes(Option<HashMap<Position, (String, u8)>>);
impl Attributes {
    pub(super) fn set(&mut self, at: Position, link: &str, underline: u8) {
        if let Some(attrs) = &mut self.0 {
            if !link.is_empty() || underline != 0 {
                let entry = attrs.entry(at).or_default();
                if !link.is_empty() {
                    entry.0 = link.to_owned();
                }
                if underline != 0 {
                    entry.1 = underline;
                }
            }
        }
    }
    pub(super) fn group(&mut self, area: Rect, effects: &TextEffects) {
        if self.0.is_some()
            && !area.is_empty()
            && (!effects.hyperlink.is_empty() || effects.underline != 0)
        {
            for p in area.positions() {
                self.set(p, &effects.hyperlink, effects.underline);
            }
        }
    }
}

impl FlexBox {
    /// Renders the same layout with OSC 8 hyperlinks and extended underline styles.
    pub fn render_ansi(&self, area: Rect) -> String {
        let mut buffer = Buffer::empty(area);
        let mut metadata = Attributes(Some(HashMap::new()));
        self.paint(area, area, &mut buffer, &mut metadata);
        let attributes = metadata.0.unwrap();
        let mut result = Vec::with_capacity(area.height.into());
        for y in area.y..area.bottom() {
            let mut row = Vec::new();
            let mut x = area.x;
            while x < area.right() {
                let c = &buffer[(x, y)];
                let width = c.symbol().width().max(1) as u16;
                let extra = attributes.get(&Position::new(x, y));
                row.push(TerminalCell {
                    symbol: c.symbol().into(),
                    width,
                    paint: Paint {
                        foreground: c.fg,
                        background: c.bg,
                        attributes: c.modifier,
                        underline_color: c.underline_color,
                        underline: extra
                            .map_or(0, |e| e.1)
                            .max(u8::from(c.modifier.contains(Modifier::UNDERLINED))),
                        hyperlink: extra.map(|e| e.0.clone()).unwrap_or_default(),
                    },
                });
                x += width;
            }
            result.push(render_cells(&row));
        }
        result.join("\n")
    }
}
