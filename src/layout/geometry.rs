use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellBounds {
    /// Allocated rectangle, including margins and borders.
    pub outer: Rect,
    /// Space available to the content generator.
    pub content: Rect,
    /// Portion of the cell drawn inside its track and grid.
    pub visible: Rect,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackBounds {
    /// Full layout rectangle before row alignment and clipping to its shown width.
    pub allocated: Rect,
    pub outer: Rect,
    pub content: Rect,
    pub cells: Vec<CellBounds>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridGeometry {
    pub content: Rect,
    pub tracks: Vec<TrackBounds>,
}

impl GridGeometry {
    pub fn hit(&self, position: Position) -> Option<(usize, usize)> {
        self.tracks.iter().enumerate().find_map(|(i, track)| {
            track
                .cells
                .iter()
                .position(|cell| cell.visible.contains(position))
                .map(|j| (i, j))
        })
    }
}

pub(super) fn inset(area: Rect, p: Padding) -> Rect {
    Rect::new(
        area.x.saturating_add(p.left),
        area.y.saturating_add(p.top),
        area.width.saturating_sub(p.left.saturating_add(p.right)),
        area.height.saturating_sub(p.top.saturating_add(p.bottom)),
    )
}

impl BoxStyle {
    pub(super) fn resolved(self, parent: Self) -> Self {
        if !parent.pass_style {
            return self;
        }
        Self {
            text: parent.text.patch(self.text),
            border: self.border.or(parent.border),
            horizontal: if !self.own_horizontal && self.horizontal == Alignment::Left {
                parent.horizontal
            } else {
                self.horizontal
            },
            vertical: if !self.own_vertical && self.vertical == VerticalAlignment::Top {
                parent.vertical
            } else {
                self.vertical
            },
            ..self
        }
    }

    pub(super) fn border_padding(self) -> Padding {
        let sides = self.border.map(|b| b.sides).unwrap_or_default();
        Padding::new(
            sides.contains(Borders::LEFT) as u16,
            sides.contains(Borders::RIGHT) as u16,
            sides.contains(Borders::TOP) as u16,
            sides.contains(Borders::BOTTOM) as u16,
        )
    }

    pub(super) fn inner(self, area: Rect) -> Rect {
        inset(
            inset(inset(area, self.margin), self.border_padding()),
            self.padding,
        )
    }
}

pub(super) fn horizontal_offset(gap: u16, align: Alignment, round_up: bool) -> u16 {
    match align {
        Alignment::Left => 0,
        Alignment::Right => gap,
        Alignment::Center if round_up => gap.div_ceil(2),
        Alignment::Center => gap / 2,
    }
}

pub(super) fn vertical_offset(gap: u16, align: VerticalAlignment) -> u16 {
    match align {
        VerticalAlignment::Top => 0,
        VerticalAlignment::Bottom => gap,
        VerticalAlignment::Center => gap / 2,
    }
}

#[derive(Clone, Copy, Default)]
struct Size {
    ratio: u16,
    min: u16,
    fixed: u16,
}

fn sizes(tracks: &[Size], total: u16) -> Vec<u16> {
    let mut result: Vec<u16> = tracks.iter().map(|t| t.fixed).collect();
    let mut flexible: Vec<usize> = (0..tracks.len())
        .filter(|&i| tracks[i].fixed == 0)
        .collect();
    let mut remaining = result.iter().fold(total, |n, &size| n.saturating_sub(size));

    loop {
        let sum: u64 = flexible.iter().map(|&i| u64::from(tracks[i].ratio)).sum();
        let mut leftover = remaining;
        for &i in &flexible {
            result[i] = (u64::from(remaining) * u64::from(tracks[i].ratio))
                .checked_div(sum)
                .unwrap_or(0) as u16;
            leftover -= result[i];
        }
        let mut priority = flexible.clone();
        priority.sort_by_key(|&i| std::cmp::Reverse(tracks[i].ratio));
        for i in priority
            .into_iter()
            .take(usize::from(leftover))
            .take_while(|&i| tracks[i].ratio > 0)
        {
            result[i] += 1;
        }
        let Some(short) = flexible.iter().position(|&i| result[i] < tracks[i].min) else {
            break;
        };
        let i = flexible.remove(short);
        result[i] = tracks[i].min;
        remaining = remaining.saturating_sub(result[i]);
    }
    result
}

impl Cell {
    fn axis(&self, horizontal: bool) -> Size {
        if horizontal {
            Size {
                ratio: self.ratio_x,
                min: self.min_width,
                fixed: self.fixed_width,
            }
        } else {
            Size {
                ratio: self.ratio_y,
                min: self.min_height,
                fixed: self.fixed_height,
            }
        }
    }
}

impl FlexBox {
    fn track_offset(&self, gap: u16, round_up: bool) -> u16 {
        if let Some(pos) = self.track_fraction {
            let raw = f64::from(gap) * pos.clamp(0., 1.);
            if round_up {
                raw.round() as u16
            } else {
                gap - (f64::from(gap) - raw).round() as u16
            }
        } else {
            horizontal_offset(gap, self.track_alignment, round_up)
        }
    }
    pub fn geometry(&self, area: Rect) -> GridGeometry {
        let content = self.decoration.inner(area);
        let columns = self.direction == Direction::Columns;
        let tracks: Vec<_> = self
            .tracks
            .iter()
            .map(|track| {
                let mut size = Size {
                    fixed: track.fixed_size,
                    ..Size::default()
                };
                for cell in &track.cells {
                    let dim = cell.axis(columns);
                    size.ratio = size.ratio.max(dim.ratio);
                    size.min = size.min.max(dim.min);
                    size.fixed = size.fixed.max(dim.fixed);
                }
                if self.fixed_track_size > 0 {
                    size.fixed = self.fixed_track_size;
                }
                size
            })
            .collect();
        let allocated = sizes(
            &tracks,
            if columns {
                content.width
            } else {
                content.height
            },
        );
        let mut measured = Vec::with_capacity(tracks.len());
        let mut group_width: u16 = 0;
        let mut group_height: u16 = 0;
        for (track, size) in self.tracks.iter().zip(allocated) {
            let outer = if columns {
                Rect::new(0, 0, size, content.height)
            } else {
                Rect::new(0, 0, content.width, size)
            };
            let style = track.decoration.resolved(self.decoration);
            let inner = style.inner(outer);
            let main: Vec<_> = track.cells.iter().map(|cell| cell.axis(!columns)).collect();
            let lengths = sizes(&main, if columns { inner.height } else { inner.width });
            let largest = track
                .cells
                .iter()
                .map(|cell| cell.axis(columns).ratio)
                .max()
                .unwrap_or(0);
            let cross = if columns { inner.width } else { inner.height };
            let dimensions: Vec<_> = track
                .cells
                .iter()
                .zip(lengths)
                .map(|(cell, length)| {
                    let cross = (u32::from(cell.axis(columns).ratio) * u32::from(cross))
                        .checked_div(u32::from(largest))
                        .unwrap_or(0) as u16;
                    if columns {
                        (cross, length)
                    } else {
                        (length, cross)
                    }
                })
                .collect();
            let mut width = outer.width;
            if columns {
                group_width = group_width.saturating_add(width);
            } else {
                let cell_width = dimensions
                    .iter()
                    .fold(0u16, |n, &(w, _)| n.saturating_add(w));
                width = width.saturating_sub(inner.width.saturating_sub(cell_width));
                if size > 0 {
                    group_width = group_width.max(width);
                }
                group_height = group_height.saturating_add(size);
            }
            measured.push((width, outer.height, style, dimensions));
        }
        let gap = content.width.saturating_sub(group_width);
        let mut x = content.x.saturating_add(if columns {
            self.track_offset(gap, false)
        } else {
            horizontal_offset(gap, self.decoration.horizontal, false)
        });
        let mut y = content.y.saturating_add(if columns {
            0
        } else {
            vertical_offset(
                content.height.saturating_sub(group_height),
                self.decoration.vertical,
            )
        });
        let mut tracks = Vec::with_capacity(measured.len());
        for (track, (width, height, style, dimensions)) in self.tracks.iter().zip(measured) {
            let track_x = if columns {
                x
            } else {
                x.saturating_add(self.track_offset(group_width.saturating_sub(width), true))
            };
            let outer = Rect::new(track_x, y, width, height);
            let inner = style.inner(outer);
            let clip = inner.intersection(content);
            let mut cx = inner.x;
            let mut cy = inner.y;
            if columns {
                let widest = dimensions
                    .iter()
                    .filter(|(_, h)| *h > 0)
                    .map(|(w, _)| *w)
                    .max()
                    .unwrap_or(0);
                let total = dimensions
                    .iter()
                    .fold(0u16, |n, &(_, h)| n.saturating_add(h));
                cx = cx.saturating_add(horizontal_offset(
                    inner.width.saturating_sub(widest),
                    style.horizontal,
                    false,
                ));
                cy = cy.saturating_add(vertical_offset(
                    inner.height.saturating_sub(total),
                    style.vertical,
                ));
            }
            let cells = track
                .cells
                .iter()
                .zip(dimensions)
                .map(|(cell, (w, h))| {
                    let outer = Rect::new(cx, cy, w, h);
                    if columns {
                        cy = cy.saturating_add(h)
                    } else {
                        cx = cx.saturating_add(w)
                    }
                    CellBounds {
                        outer,
                        content: cell.decoration.resolved(style).inner(outer),
                        visible: outer.intersection(clip),
                    }
                })
                .collect();
            tracks.push(TrackBounds {
                allocated: Rect::new(
                    outer.x,
                    outer.y,
                    if columns { width } else { content.width },
                    height,
                ),
                outer,
                content: inner,
                cells,
            });
            if columns {
                x = x.saturating_add(width)
            } else {
                y = y.saturating_add(height)
            }
        }
        GridGeometry { content, tracks }
    }
}
