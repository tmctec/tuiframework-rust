use super::*;
use crate::{
    layout::{render_band, FrameBands},
    styles::{Border, FrameStyle},
};
use ratatui::{
    buffer::Buffer,
    layout::Margin,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Widget, Wrap},
};
use unicode_width::UnicodeWidthStr;

type Row = Line<'static>;
fn spaced(n: u16, style: Style) -> Span<'static> {
    Span::styled(" ".repeat(n.into()), style)
}
fn tab(label: String, style: &FrameStyle, width: usize, margin: bool) -> Vec<Span<'static>> {
    let padding = style.padding;
    let extra = width.saturating_sub(label.width() + usize::from(padding.left + padding.right));
    let pad = Style::default().bg(style.text.bg.unwrap_or(Color::Reset));
    let mut spans = vec![
        spaced(padding.left, pad),
        Span::styled(label, style.text),
        spaced(padding.right.saturating_add(extra as u16), pad),
    ];
    if margin {
        spans.push(spaced(style.margin.right, Style::default()))
    }
    spans
}
fn frame(
    area: Rect,
    buf: &mut Buffer,
    f: Frame,
    themed: Border,
    color: Color,
    fill: Style,
) -> Rect {
    if f == Frame::Fill {
        if let Some(bg) = fill.bg {
            buf.set_style(area, Style::new().bg(bg));
        }
        return area.inner(Margin::new(1, 0));
    }
    if !f.bordered() {
        return area;
    }
    let b = match f {
        Frame::Single => Border::Plain,
        Frame::Double => Border::Double,
        _ => themed,
    };
    Block::default()
        .borders(Borders::ALL)
        .border_set(b.symbols())
        .border_style(Style::new().fg(color))
        .render(area, buf);
    area.inner(Margin::new(1, 1))
}
fn render_rows(lines: &[Row], area: Rect, buf: &mut Buffer, bottom: bool, wrap: bool) {
    if area.is_empty() {
        return;
    }
    // Wrap each logical line independently so explicitly padded tabs keep their leading spaces.
    let rows: Vec<_> = lines
        .iter()
        .map(|line| {
            let rows = if wrap && line.width() > area.width.into() {
                line.width().saturating_add(1).min(u16::MAX as usize) as u16
            } else {
                1
            };
            let mut scratch = Buffer::empty(Rect::new(0, 0, area.width, rows.max(1)));
            let mut p = Paragraph::new(line.clone());
            if rows > 1 {
                p = p.wrap(Wrap { trim: true })
            }
            p.render(scratch.area, &mut scratch);
            let used = scratch
                .content
                .chunks(usize::from(area.width))
                .rposition(|row| {
                    row.iter()
                        .any(|c| c.symbol() != " " || c.bg != Color::Reset)
                })
                .map_or(1, |i| i + 1);
            (scratch, used)
        })
        .collect();
    let total = rows.iter().map(|r| r.1).sum::<usize>();
    let offset = if bottom {
        isize::try_from(area.height).unwrap() - total as isize
    } else {
        0
    };
    let mut y = offset;
    for (scratch, count) in rows {
        for source in 0..count {
            if y >= area.height as isize {
                return;
            }
            if y >= 0 {
                for x in 0..area.width {
                    buf[(area.x + x, area.y + y as u16)] = scratch[(x, source as u16)].clone()
                }
            }
            y += 1;
        }
    }
}
impl<S, M: Clone> TabApp<S, M> {
    fn hint(&self, text: &str) -> Row {
        let prefix = if !self.model.navigating && !self.forward_key.is_empty() {
            let mut chars = self.forward_key.chars();
            let mut k = chars.next().unwrap().to_uppercase().to_string();
            k.push_str(chars.as_str());
            format!("{k}: nav mode • ")
        } else {
            String::new()
        };
        Line::styled(format!("{prefix}{text}"), self.model.theme.footer)
    }
    fn nav_rows(&self) -> Vec<Row> {
        let theme = &self.model.theme;
        let focus = self.nav_level.min(self.page_level());
        let cell_padding = [
            &theme.tab_active,
            &theme.tab_inactive,
            &theme.tab_selected_muted,
        ]
        .into_iter()
        .map(|s| usize::from(s.padding.left) + usize::from(s.padding.right))
        .max()
        .unwrap_or(0);
        let mode = self.model.nav_mode;
        let list_keys = "▴▾ item • ◂▸ level • ⏎ open • ⌫ back";
        let children = |level: usize| {
            self.section_at(level)
                .into_iter()
                .flat_map(|s| {
                    (0..s.len()).map(move |i| (i, s.name_at(i).unwrap_or(""), i < s.sections.len()))
                })
                .collect::<Vec<_>>()
        };
        let style = |selected: bool, focused: bool| {
            if !selected {
                &theme.tab_inactive
            } else if focused {
                &theme.tab_active
            } else {
                &theme.tab_selected_muted
            }
        };
        let mut lines = vec![];
        if self.model.nav_position == NavPosition::Left {
            lines.push(self.hint(list_keys));
            let width = usize::from(self.side_width.saturating_sub(if self.model.nav_border {
                2
            } else {
                0
            }));
            let padding =
                usize::from(theme.tab_active.padding.left + theme.tab_active.padding.right);
            let label = |prefix: String, name: &str| {
                let available = width.saturating_sub(padding + prefix.width()).max(1);
                if name.width() <= available {
                    format!("{prefix}{name}")
                } else {
                    let mut text = String::new();
                    for c in name.chars() {
                        if text.width() + unicode_width::UnicodeWidthChar::width(c).unwrap_or(0)
                            >= available
                        {
                            break;
                        }
                        text.push(c)
                    }
                    format!("{prefix}{text}…")
                }
            };
            if matches!(mode, NavMode::Expanded | NavMode::Columns) {
                let mut work: Vec<_> = children(0)
                    .into_iter()
                    .rev()
                    .map(|item| (0, item))
                    .collect();
                while let Some((level, (idx, name, section))) = work.pop() {
                    let selected = idx == self.path[level];
                    let prefix =
                        format!("{}{}", "  ".repeat(level), if section { "▸ " } else { "" });
                    lines.push(Line::from(tab(
                        label(prefix, name),
                        style(selected, level == focus),
                        width,
                        false,
                    )));
                    if selected && section && level < focus {
                        work.extend(
                            children(level + 1)
                                .into_iter()
                                .rev()
                                .map(|item| (level + 1, item)),
                        )
                    }
                }
            } else {
                for level in 0..focus {
                    if let Some(name) = self
                        .section_at(level)
                        .and_then(|s| s.name_at(self.path[level]))
                    {
                        lines.push(Line::from(tab(
                            label("◂ ".into(), name),
                            style(true, false),
                            width,
                            false,
                        )));
                    }
                }
                for (i, name, section) in children(focus) {
                    lines.push(Line::from(tab(
                        label(if section { "▸ ".into() } else { "  ".into() }, name),
                        style(i == self.path[focus], true),
                        width,
                        false,
                    )));
                }
            }
            return lines;
        }
        if mode == NavMode::Path {
            let mut line = vec![];
            let mut shift = 0;
            for l in 0..=self.page_level() {
                if let Some(s) = self.section_at(l) {
                    if l > 0 {
                        line.push(Span::styled(" › ", theme.footer))
                    }
                    if l == focus {
                        shift = line.iter().map(Span::width).sum()
                    }
                    let label = s.name_at(self.path[l]).unwrap_or("");
                    line.extend(tab(
                        label.to_owned(),
                        style(
                            true,
                            if self.model.navigating {
                                l == focus
                            } else {
                                l == self.page_level()
                            },
                        ),
                        0,
                        false,
                    ));
                }
            }
            lines.push(Line::from(line));
            if self.model.navigating {
                let items = children(focus);
                let width = items
                    .iter()
                    .map(|it| it.1.width() + 2 + cell_padding)
                    .max()
                    .unwrap_or(0);
                for (i, name, section) in items {
                    let mut line = vec![spaced(shift as u16, Style::new())];
                    line.extend(tab(
                        format!("{}{name}", if section { "▾ " } else { "  " }),
                        style(i == self.path[focus], true),
                        width,
                        false,
                    ));
                    lines.push(Line::from(line))
                }
            }
            lines.push(self.hint(list_keys));
            return lines;
        }
        if mode == NavMode::Columns {
            fn rows<S, M>(s: &Section<S, M>) -> usize {
                s.sections.iter().map(rows).fold(s.len(), usize::max)
            }
            let height = self.root.as_ref().map_or(0, rows);
            let mut grid = vec![Vec::new(); height];
            for l in 0..self.depth() {
                let items = children(l);
                let Some(width) = items.iter().map(|it| it.1.width() + 2 + cell_padding).max()
                else {
                    continue;
                };
                for (r, line) in grid.iter_mut().enumerate() {
                    if l > 0 {
                        line.push(Span::styled(" │ ", theme.footer))
                    }
                    if let Some(&(i, name, s)) = items.get(r) {
                        line.extend(tab(
                            format!("{}{name}", if s { "▾ " } else { "  " }),
                            style(i == self.path[l], self.model.navigating && focus == l),
                            width,
                            false,
                        ))
                    } else {
                        line.push(spaced(width as u16, Style::default()))
                    }
                }
            }
            lines.extend(grid.into_iter().map(Line::from));
            lines.push(self.hint(list_keys));
            return lines;
        }
        let expanded = mode == NavMode::Expanded && self.depth() > 1;
        for l in if expanded {
            0..self.depth()
        } else {
            focus..focus + 1
        } {
            if expanded
                && (self.section_at(l).is_none() || (self.model.navigating && l > focus + 1))
            {
                continue;
            }
            let mut line = vec![];
            if !expanded {
                for c in 0..l {
                    if let Some(s) = self.section_at(c) {
                        line.extend(tab(
                            format!("▴ {}", s.name_at(self.path[c]).unwrap_or("")),
                            style(true, self.focused_crumb == Some(c)),
                            0,
                            true,
                        ))
                    }
                }
            } else {
                line.push(if self.model.navigating && l == focus {
                    Span::styled("▸ ", theme.footer_key)
                } else {
                    Span::raw("  ")
                })
            }
            for (i, name, section) in children(l) {
                let active = if expanded {
                    self.model.navigating && l == focus
                } else {
                    self.focused_crumb.is_none()
                };
                line.extend(tab(
                    format!("{}{name}", if section { "▾ " } else { "" }),
                    style(
                        i == self.path[l] && !(expanded && self.model.navigating && l > focus),
                        active,
                    ),
                    0,
                    true,
                ))
            }
            lines.push(Line::from(line))
        }
        lines.push(self.hint(if expanded {
            "◂▸ move • ▴▾ level"
        } else if self.depth() > 1 {
            "◂▸ move • ⏎ open • ⌫ back"
        } else {
            "◂▸ move • ⏎ open"
        }));
        lines
    }
    pub fn footer_line(&self) -> Row {
        let fallback = || {
            let theme = &self.model.theme;
            let style = if self.model.footer_frame == Frame::Fill {
                theme.footer.patch(theme.footer_fill)
            } else {
                theme.footer
            };
            Line::styled("Tab: Navigate • Ctrl+Q: Quit", style)
        };
        let Some(page) = self.page() else {
            return fallback();
        };
        let mut labels: BTreeMap<_, _> = self
            .bindings
            .iter()
            .chain(page.bindings.iter())
            .filter(|(_, b)| !b.label.is_empty())
            .map(|(k, b)| (k.as_str(), b.label.as_str()))
            .collect();
        labels.extend(page.footer.iter().map(|(k, l)| (k.as_str(), l.as_str())));
        if labels.is_empty() {
            return fallback();
        }
        let mut ordered = Vec::new();
        for k in ["↑/↓", "←/→", "Enter", "Space", "Tab", "Esc", "q"] {
            if let Some(v) = labels.remove(k) {
                ordered.push((k, v))
            }
        }
        ordered.extend(labels);
        let mut spans = Vec::new();
        let theme = &self.model.theme;
        let filled = self.model.footer_frame == Frame::Fill;
        let value_style = if filled {
            theme.footer_fill
        } else {
            theme.footer_value
        };
        let key_style = if filled {
            theme
                .footer_fill
                .add_modifier(ratatui::style::Modifier::BOLD)
        } else {
            theme.footer_key
        };
        for (k, v) in ordered {
            if !spans.is_empty() {
                spans.push(Span::styled(self.footer_separator.clone(), value_style))
            }
            spans.push(Span::styled(
                k.to_owned(),
                if self.glow_key.as_deref() == Some(k) {
                    if filled {
                        theme.footer_glow.bg(theme.palette.bg0)
                    } else {
                        theme.footer_glow
                    }
                } else {
                    key_style
                },
            ));
            spans.push(Span::raw(" "));
            spans.push(Span::styled(v.to_owned(), value_style))
        }
        Line::from(spans)
    }
    pub fn render(&self, area: Rect, buf: &mut Buffer) {
        if area.is_empty() {
            return;
        }
        let m = &self.model;
        let t = &m.theme;
        if self.root.as_ref().is_none_or(Section::is_empty) {
            Paragraph::new("No content. Use AddPage(), AddSection(), or SetRoot() to add content.")
                .render(area, buf);
            return;
        }
        let nav = self.nav_rows();
        let header = if self.header.is_some() && m.header_height > 0 {
            m.header_height
                .saturating_add(2 * u16::from(m.header_frame.bordered()))
        } else {
            0
        };
        let footer = if m.footer_height > 0 {
            m.footer_height
                .saturating_add(2 * u16::from(m.footer_frame.bordered()))
        } else {
            0
        };
        let hidden = m.nav_auto_hide && self.nav_hidden;
        let bands = match m.nav_position {
            NavPosition::Left => FrameBands::side(
                area,
                header,
                if hidden { 0 } else { self.side_width },
                footer,
            ),
            NavPosition::Top => {
                let height = if hidden {
                    0
                } else {
                    let h = if matches!(m.nav_mode, NavMode::Columns | NavMode::Path) {
                        nav.len() as u16
                    } else {
                        m.nav_height
                    };
                    h.saturating_add(2 * u16::from(m.nav_border))
                };
                FrameBands::top(area, header, height, footer, m.nav_below_header)
            }
        };
        if let Some(header) = &self.header {
            let r = frame(
                bands.header,
                buf,
                m.header_frame,
                t.content_border,
                t.header_border_color,
                t.header_fill,
            );
            render_band(r, buf, |grid| header(grid, m));
        }
        let navarea = frame(
            bands.navigation,
            buf,
            if m.nav_border {
                Frame::Theme
            } else {
                Frame::None
            },
            t.nav_bar_border,
            t.nav_bar_border_color,
            Style::new(),
        );
        if m.nav_border && t.border_blend.len() >= 2 {
            crate::overlays::border_gradient(buf, bands.navigation, &t.border_blend);
        }
        render_rows(
            &nav,
            navarea,
            buf,
            false,
            m.nav_position == NavPosition::Left
                || !matches!(m.nav_mode, NavMode::Columns | NavMode::Path),
        );
        if let Some(p) = self.page() {
            let r = frame(
                bands.page,
                buf,
                if m.content_border {
                    Frame::Theme
                } else {
                    Frame::None
                },
                p.border_style.unwrap_or(t.content_border),
                p.border_color.unwrap_or(t.content_border_color),
                Style::new(),
            );
            if m.content_border && p.border_color.is_none() && t.border_blend.len() >= 2 {
                crate::overlays::border_gradient(buf, bands.page, &t.border_blend);
            }
            p.render_content(r, buf, m, m.nav_height, m.footer_height);
        } else {
            Paragraph::new("No content").render(bands.page, buf)
        }
        let foot = frame(
            bands.footer,
            buf,
            m.footer_frame,
            t.footer_border,
            t.footer_border_color,
            t.footer_fill,
        );
        render_rows(&[self.footer_line()], foot, buf, true, true);
        for (region, frame, fill) in [
            (bands.header, m.header_frame, t.header_fill),
            (bands.footer, m.footer_frame, t.footer_fill),
        ] {
            if frame != Frame::Fill {
                continue;
            }
            let inner = region.inner(Margin::new(1, 0));
            for y in inner.y..inner.bottom() {
                for x in inner.x..inner.right() {
                    let cell = &mut buf[(x, y)];
                    if cell.fg != Color::Reset || !cell.modifier.is_empty() {
                        break;
                    }
                    cell.set_fg(fill.fg.unwrap_or(Color::Reset));
                }
            }
        }
        for y in area.y..area.bottom() {
            for x in area.x..area.right() {
                if buf[(x, y)].bg == Color::Reset {
                    let pos = (x, y).into();
                    buf[(x, y)].bg = if bands.header.contains(pos) && m.header_frame == Frame::Fill
                    {
                        t.header_fill.bg.unwrap_or(t.palette.bg0)
                    } else if bands.footer.contains(pos) && m.footer_frame == Frame::Fill {
                        t.footer_fill.bg.unwrap_or(t.palette.bg0)
                    } else if bands.header.contains(pos) || bands.page.contains(pos) {
                        m.content_background.unwrap_or(t.palette.bg0)
                    } else {
                        t.palette.bg0
                    };
                }
            }
        }
        self.overlays.render(area, buf, t.palette.bg0);
    }
}
