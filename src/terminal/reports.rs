use super::*;

/// Crossterm exposes OSC and DCS responses as Alt-prefixed key events on Unix.
/// Buffer a potential report briefly and forward unrecognized keys to the app.
#[derive(Default)]
pub(super) struct Reports {
    events: Vec<Event>,
    payload: String,
    deadline: Option<Duration>,
}
impl Reports {
    pub fn deadline(&self) -> Option<Duration> {
        self.deadline
    }
    fn drain(&mut self, app: &mut impl Application, now: Duration) -> Vec<Command> {
        self.deadline = None;
        self.payload.clear();
        self.events
            .drain(..)
            .flat_map(|e| app.on_event(e, now))
            .collect()
    }
    pub fn expire(&mut self, app: &mut impl Application, now: Duration) -> Vec<Command> {
        if self.deadline.is_some_and(|t| now >= t) {
            self.drain(app, now)
        } else {
            vec![]
        }
    }
    pub fn dispatch(
        &mut self,
        app: &mut impl Application,
        e: Event,
        now: Duration,
    ) -> Vec<Command> {
        let Event::Key(k) = &e else {
            return app.on_event(e, now);
        };
        if self.events.is_empty() {
            if k.modifiers.contains(KeyModifiers::ALT) && matches!(k.code, KeyCode::Char(']' | 'P'))
            {
                self.events.push(e);
                self.deadline = Some(now + Duration::from_millis(100));
                return vec![];
            }
            return app.on_event(e, now);
        }
        let finished = (k.code == KeyCode::Char('g')
            && k.modifiers.contains(KeyModifiers::CONTROL))
            || (k.code == KeyCode::Char('\\') && k.modifiers.contains(KeyModifiers::ALT));
        if finished {
            let accepted = if let Some(rgb) = self.payload.strip_prefix("11;rgb:").and_then(rgb) {
                app.report_background(crate::styles::is_dark(rgb), now);
                true
            } else if let Some(v) = self.payload.strip_prefix(">|") {
                app.report_version(v, now);
                true
            } else {
                false
            };
            self.events.push(e);
            if accepted {
                self.deadline = None;
                self.events.clear();
                self.payload.clear();
                return vec![];
            }
            return self.drain(app, now);
        }
        if let KeyCode::Char(c) = k.code {
            if !k
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                && self.payload.len() < 512
            {
                self.payload.push(c);
                self.events.push(e);
                if ["11;rgb:", ">|"]
                    .iter()
                    .any(|p| p.starts_with(&self.payload) || self.payload.starts_with(p))
                {
                    return vec![];
                }
                return self.drain(app, now);
            }
        }
        self.events.push(e);
        self.drain(app, now)
    }
}
fn rgb(value: &str) -> Option<Color> {
    let mut parts = value.split('/').map(|s| {
        if s.is_empty() || s.len() > 4 {
            return None;
        }
        let component = u32::from_str_radix(s, 16).ok()?;
        let maximum = (1u32 << (s.len() * 4)) - 1;
        Some(((component * 255 + maximum / 2) / maximum) as u8)
    });
    let result = Color::Rgb(parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(result)
}
pub(super) fn clipboard(text: &str, w: &mut impl Write) -> io::Result<()> {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    w.write_all(b"\x1b]52;c;")?;
    for chunk in text.as_bytes().chunks(3) {
        let val = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        let mut encoded = [b'='; 4];
        for (i, c) in encoded.iter_mut().take(chunk.len() + 1).enumerate() {
            *c = CHARS[((val >> (18 - 6 * i)) & 63) as usize]
        }
        w.write_all(&encoded)?;
    }
    w.write_all(b"\x07")
}
