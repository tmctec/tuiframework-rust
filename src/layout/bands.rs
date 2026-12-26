use super::*;
use crate::page::Page;

/// Builds content for one header, page or overlay in terminal coordinates.
pub fn render_band(
    area: Rect,
    buffer: &mut Buffer,
    build: impl FnOnce(&mut FlexBox),
) -> GridGeometry {
    let mut grid = FlexBox::for_area(area);
    build(&mut grid);
    grid.render_with_geometry(area, buffer)
}

/// Terminal bands occupied by the header, navigation, active page and footer.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct FrameBands {
    pub header: Rect,
    pub navigation: Rect,
    pub page: Rect,
    pub footer: Rect,
}

impl FrameBands {
    pub fn top(area: Rect, header: u16, nav: u16, footer: u16, nav_below_header: bool) -> Self {
        let mut remaining = area;
        let mut take = |height: u16| {
            let count = height.min(remaining.height);
            let band = Rect::new(remaining.x, remaining.y, remaining.width, count);
            remaining.y += count;
            remaining.height -= count;
            band
        };
        let (header, navigation) = if nav_below_header {
            (take(header), take(nav))
        } else {
            let navigation = take(nav);
            (take(header), navigation)
        };
        let page = Rect::new(
            remaining.x,
            remaining.y,
            remaining.width,
            remaining.height.saturating_sub(footer),
        );
        let footer = Rect::new(
            remaining.x,
            page.bottom(),
            remaining.width,
            remaining.height - page.height,
        );
        Self {
            header,
            navigation,
            page,
            footer,
        }
    }

    pub fn side(area: Rect, header: u16, nav_width: u16, footer: u16) -> Self {
        let mut bands = Self::top(area, header, 0, footer, true);
        let middle = bands.page;
        let nav_width = middle.width.min(nav_width);
        bands.navigation = Rect::new(middle.x, middle.y, nav_width, middle.height);
        bands.page.x += nav_width;
        bands.page.width -= nav_width;
        bands
    }
}

impl<S, M> Page<S, M> {
    /// Invokes the content builder with a fresh grid sized to this frame.
    pub fn render_content(
        &self,
        area: Rect,
        buffer: &mut Buffer,
        model: &S,
        navigation_height: u16,
        footer_height: u16,
    ) -> GridGeometry {
        render_band(area, buffer, |grid| {
            if let Some(build) = &self.content {
                build(grid, model, navigation_height, footer_height);
            }
        })
    }
}
