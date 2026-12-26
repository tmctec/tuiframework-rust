use super::*;
use crate::overlays::KeyResult;

impl<S, M: Clone> TabApp<S, M> {
    pub fn init(&mut self, now: Duration) -> Vec<Command> {
        let mut out = self.arm_hide(now);
        out.push(Command::RequestBackground);
        out.extend(self.startup.iter().cloned());
        out
    }
    fn arm_hide(&mut self, now: Duration) -> Vec<Command> {
        if !self.model.nav_auto_hide {
            return vec![];
        }
        self.nav_hidden = false;
        let at = now.saturating_add(self.model.nav_timeout);
        self.nav_deadline = Some(at);
        vec![Command::WakeAt(at)]
    }
    fn arm_nav(&mut self, now: Duration) -> Vec<Command> {
        let at = now.saturating_add(self.model.tab_timeout);
        self.tab_deadline = Some(at);
        let mut out = vec![Command::WakeAt(at)];
        out.extend(self.arm_hide(now));
        out
    }
    fn leave_nav(&mut self) {
        self.model.navigating = false;
        self.focused_crumb = None;
        if self.model.nav_auto_hide {
            self.nav_hidden = true
        }
    }
    pub fn next_deadline(&self) -> Option<Duration> {
        [
            self.nav_deadline,
            self.tab_deadline,
            self.glow_deadline,
            self.overlays.next_deadline(),
        ]
        .into_iter()
        .flatten()
        .min()
    }
    pub fn tick(&mut self, now: Duration) {
        if self.nav_deadline.is_some_and(|t| t <= now) {
            self.nav_deadline = None;
            if self.model.nav_auto_hide {
                self.nav_hidden = true
            }
        }
        if self.tab_deadline.is_some_and(|t| t <= now) {
            self.tab_deadline = None;
            self.model.navigating = false;
            self.focused_crumb = None
        }
        if self.glow_deadline.is_some_and(|t| t <= now) {
            self.glow_deadline = None;
            self.glow_key = None
        }
        self.overlays.expire(now);
        self.sync_overlays();
    }
    pub fn set_mode(&mut self, mode: NavMode) {
        self.model.nav_mode = mode;
        self.focused_crumb = None;
        self.nav_level = self.page_level();
        if mode == NavMode::Expanded {
            self.nav_hidden = false
        }
    }
    pub fn set_position(&mut self, p: NavPosition) {
        self.model.nav_position = p;
        self.focused_crumb = None;
        if p == NavPosition::Left && self.model.nav_mode == NavMode::Expanded {
            self.nav_level = self.page_level()
        }
    }
    fn set_page_relative(&mut self, delta: isize) {
        let count = self
            .section_at(self.page_level())
            .map_or(0, |s| s.pages.len());
        if count != 0 {
            self.select_page(
                (self.model.active_page as isize + delta).rem_euclid(count as isize) as usize,
            )
        }
    }
    fn dispatch_binding(&mut self, key: &str, msg: Msg<M>, now: Duration) -> Vec<Command> {
        let mut out = self.update(msg, now);
        if self.model.key_glow {
            self.glow_key = Some(key.into());
            let t = now.saturating_add(self.glow_duration);
            self.glow_deadline = Some(t);
            out.insert(0, Command::WakeAt(t))
        }
        out
    }
    fn key(&mut self, key: &str, now: Duration) -> Vec<Command> {
        let key = normalize_key(key);
        if Self::reserved(key) {
            return vec![Command::Quit];
        }
        match self.overlays.handle_key(key) {
            KeyResult::Dismissed(_) => {
                self.sync_overlays();
                return vec![];
            }
            KeyResult::Captured => return vec![],
            KeyResult::Message(m) => return self.update(m, now),
            KeyResult::Pass => {}
        }
        let strip =
            self.model.nav_mode == NavMode::Compact && self.model.nav_position == NavPosition::Top;
        let rows =
            self.model.nav_mode == NavMode::Expanded && self.model.nav_position == NavPosition::Top;
        if key == self.forward_key || key == self.reverse_key {
            if !self.model.navigating {
                self.model.navigating = true;
                self.nav_level = self.page_level();
                self.focused_crumb = None
            }
            self.move_highlight(if key == self.reverse_key { -1 } else { 1 }, strip);
            return self.arm_nav(now);
        }
        if self.model.navigating {
            match key {
                "esc" => self.leave_nav(),
                "left" | "right" if strip || rows => {
                    self.move_highlight(if key == "left" { -1 } else { 1 }, strip);
                    return self.arm_nav(now);
                }
                "up" | "backspace" if strip => {
                    self.focused_crumb = None;
                    self.nav_level = self.nav_level.saturating_sub(1);
                    return self.arm_nav(now);
                }
                "enter" | "down" if strip => {
                    if let Some(level) = self.focused_crumb.take() {
                        self.nav_level = level
                    } else if !self.descend() {
                        self.leave_nav();
                        return vec![];
                    }
                    return self.arm_nav(now);
                }
                "up" if rows => {
                    self.nav_level = self.nav_level.saturating_sub(1);
                    return self.arm_nav(now);
                }
                "down" if rows => {
                    self.descend();
                    return self.arm_nav(now);
                }
                "up" | "down" if !rows => {
                    self.move_highlight(if key == "up" { -1 } else { 1 }, false);
                    return self.arm_nav(now);
                }
                "left" | "backspace" if !rows => {
                    self.nav_level = self.nav_level.saturating_sub(1);
                    return self.arm_nav(now);
                }
                "right" if !rows => {
                    self.descend();
                    return self.arm_nav(now);
                }
                "enter" if !rows => {
                    if self.descend() {
                        return self.arm_nav(now);
                    }
                    self.leave_nav();
                    return vec![];
                }
                _ => {}
            }
        }
        if let Some(binding) = self.bindings.get(key) {
            return self.dispatch_binding(key, binding.message.clone(), now);
        }
        if self.root.as_ref().is_some_and(|s| !s.sections.is_empty())
            && self.model.nav_mode == NavMode::Expanded
        {
            match key {
                "ctrl+right" | "ctrl+l" => return self.update(Msg::NextSection, now),
                "ctrl+left" | "ctrl+h" => return self.update(Msg::PrevSection, now),
                _ => {}
            }
        }
        if let Some(b) = self.page().and_then(|p| p.bindings.get(key)) {
            return self.dispatch_binding(key, b.message.clone(), now);
        }
        if let [d @ b'1'..=b'9'] = key.as_bytes() {
            self.select_page((d - b'1') as usize)
        }
        vec![]
    }
    fn follow_background(&mut self) {
        if let Some((light, dark)) = self.adaptive.clone() {
            self.apply_theme(if self.model.dark_background {
                &dark
            } else {
                &light
            })
        }
    }
    fn forward(&mut self, msg: &Msg<M>) -> Vec<Command> {
        self.handler.as_mut().map_or_else(Vec::new, |f| {
            let (handled, cmds) = f(&mut self.model, msg);
            if handled
                || matches!(
                    msg,
                    Msg::Focus(_)
                        | Msg::Background(_)
                        | Msg::ColorProfile(_)
                        | Msg::KeyDisambiguation(_)
                )
            {
                cmds
            } else {
                vec![]
            }
        })
    }
    pub fn update(&mut self, msg: Msg<M>, now: Duration) -> Vec<Command> {
        use Msg::*;
        match msg {
            NoOp => {}
            Quit => return vec![Command::Quit],
            Key(ref k) => return self.key(k, now),
            Resize(w, h) => self.viewport = Rect::new(0, 0, w, h),
            Tick => self.tick(now),
            Custom(_) | Input(_) | TerminalVersion(_) => return self.forward(&msg),
            Focus(f) => {
                self.model.focused = f || !self.model.report_focus;
                return self.forward(&msg);
            }
            Background(dark) => {
                self.model.dark_background = dark;
                self.model.background_known = true;
                self.follow_background();
                return self.forward(&msg);
            }
            KeyDisambiguation(v) => {
                self.model.key_disambiguation = v;
                return self.forward(&msg);
            }
            ColorProfile(p) => {
                self.model.color_profile = p;
                return self.forward(&msg);
            }
            SetMode(m) => self.set_mode(m),
            CycleMode => self.set_mode(match self.model.nav_mode {
                NavMode::Compact => NavMode::Expanded,
                NavMode::Expanded => NavMode::Path,
                NavMode::Path => NavMode::Columns,
                NavMode::Columns => NavMode::Compact,
            }),
            TogglePosition { left_width } => {
                if self.model.nav_position == NavPosition::Top {
                    if left_width > 0 {
                        self.side_width = left_width.max(10)
                    }
                    self.set_position(NavPosition::Left)
                } else {
                    self.set_position(NavPosition::Top)
                }
            }
            SetSideWidth(w) => {
                if w > 0 {
                    self.side_width = w.max(10)
                }
            }
            ToggleAutoHide => {
                self.model.nav_auto_hide = !self.model.nav_auto_hide;
                self.nav_hidden = false;
                return self.arm_hide(now);
            }
            SetNavTimeout(d) => self.model.nav_timeout = d,
            SetTabTimeout(d) => self.model.tab_timeout = d,
            AdjustNavTimeout(ms) => {
                self.model.nav_timeout = adjust(self.model.nav_timeout, ms, 1000, 30000)
            }
            AdjustTabTimeout(ms) => {
                self.model.tab_timeout = adjust(self.model.tab_timeout, ms, 500, 10000)
            }
            SetHeaderHeight(h) => self.model.header_height = h,
            SetFooterHeight(h) => self.model.footer_height = h,
            SetHeaderFrame(f) => self.model.header_frame = f,
            SetFooterFrame(f) => self.model.footer_frame = f,
            ToggleHeaderBorder => self.model.header_frame = toggle(self.model.header_frame),
            ToggleFooterBorder => self.model.footer_frame = toggle(self.model.footer_frame),
            ToggleContentBorder => self.model.content_border = !self.model.content_border,
            ToggleNavBorder => self.model.nav_border = !self.model.nav_border,
            ToggleNavBelowHeader => self.model.nav_below_header = !self.model.nav_below_header,
            ToggleKeyGlow => {
                self.model.key_glow = !self.model.key_glow;
                if !self.model.key_glow {
                    self.glow_key = None;
                    self.glow_deadline = None;
                }
            }
            NextSection | PrevSection => {
                if self.nav_level + 1 < self.depth() {
                    self.move_highlight(if matches!(msg, NextSection) { 1 } else { -1 }, false)
                }
            }
            Page(i) => self.select_page(i),
            NextPage => self.set_page_relative(1),
            PrevPage => self.set_page_relative(-1),
            Path(p) => {
                let _ = self.navigate(&p);
                return self.arm_hide(now);
            }
            EnterSection(l, i) => {
                let _ = self.enter_section(l, i);
            }
            PopBreadcrumb(i) => {
                let _ = self.pop_breadcrumb(i);
            }
            Theme(t) => {
                self.adaptive = None;
                self.model.follows_background = false;
                self.apply_theme(&t)
            }
            CycleTheme(themes, dir) => {
                if !themes.is_empty() {
                    let n = themes.len() as i64;
                    let i = themes
                        .iter()
                        .position(|t| t.palette.name == self.model.theme.palette.name)
                        .map(|i| (i as i64 + dir as i64).rem_euclid(n))
                        .unwrap_or(if dir < 0 { n - 1 } else { 0 });
                    return self.update(Msg::Theme(themes[i as usize].clone()), now);
                }
            }
            AdaptiveTheme(l, d) => {
                self.adaptive = Some((l, d));
                self.model.follows_background = true;
                self.follow_background()
            }
            DismissOverlay => {
                self.overlays.hide();
                self.sync_overlays()
            }
            ClearOverlays => {
                self.overlays.clear();
                self.sync_overlays()
            }
            BringToFront(name) => {
                if let Some(&id) = self.model.open_modals.get(&name) {
                    self.overlays.bring_to_front(id)
                }
            }
            Notify(text, level, z) => {
                let mut ov = crate::overlays::notification(text, level);
                ov.set_z_index(z);
                let _ = self.show(ov, now);
                return self
                    .overlays
                    .next_deadline()
                    .map(Command::WakeAt)
                    .into_iter()
                    .collect();
            }
            ShowModal {
                title,
                content,
                size,
                z,
            } => {
                let mut ov = Overlay::modal();
                ov.set_title(title)
                    .set_content(content)
                    .set_exit_key("esc")
                    .set_z_index(z);
                if size > 0 {
                    ov.set_size(size);
                }
                let _ = self.show(ov, now);
            }
            ToggleModal {
                title,
                content,
                width,
                height,
                z,
                exit_key,
                border_color,
            } => {
                if let Some(&id) = self.model.open_modals.get(&title) {
                    self.hide_by_id(id);
                } else {
                    let mut ov = Overlay::modal();
                    ov.set_content(content)
                        .set_title(&title)
                        .set_exit_key(&exit_key)
                        .set_blocking(false)
                        .set_z_index(z);
                    if let Some(color) = border_color {
                        ov.set_border_color(color);
                    }
                    if width == height && width > 0 {
                        ov.set_size(width);
                    }
                    if width > 0 {
                        ov.set_width_pct(width);
                    }
                    if height > 0 {
                        ov.set_height_pct(height);
                    }
                    if let Ok(id) = self.show(ov, now) {
                        self.model.open_modals.insert(title, id);
                    }
                }
            }
            Title(t) => self.model.title = t,
            ToggleTerminalColors => self.model.terminal_colors = !self.model.terminal_colors,
            ToggleReportFocus => {
                self.model.report_focus = !self.model.report_focus;
                if !self.model.report_focus {
                    self.model.focused = true
                }
            }
            MouseMode(m) => self.model.mouse_mode = m,
            Progress(p, v) => {
                self.model.progress = p;
                self.model.progress_value = v.min(100)
            }
        }
        vec![]
    }
}
fn toggle(frame: Frame) -> Frame {
    if frame == Frame::None {
        Frame::Theme
    } else {
        Frame::None
    }
}
fn adjust(value: Duration, delta: i64, min: i64, max: i64) -> Duration {
    Duration::from_millis(
        (value.as_millis().min(i64::MAX as u128) as i64)
            .saturating_add(delta)
            .clamp(min, max) as u64,
    )
}
