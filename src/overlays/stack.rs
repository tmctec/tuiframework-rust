use super::{Overlay, OverlayError};
use crate::{page::normalize_key, styles::Theme};
use ratatui::{buffer::Buffer, layout::Rect, style::Color};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyResult<M> {
    Pass,
    Captured,
    Dismissed(u64),
    Message(M),
}

#[derive(Clone)]
struct Entry<M> {
    id: u64,
    overlay: Overlay<M>,
    deadline: Option<Duration>,
}
#[derive(Clone)]
pub struct OverlayStack<M = ()> {
    entries: Vec<Entry<M>>,
    sequence: u64,
}
impl<M> Default for OverlayStack<M> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            sequence: 0,
        }
    }
}
impl<M> OverlayStack<M> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn show(&mut self, mut overlay: Overlay<M>, now: Duration) -> Result<u64, OverlayError> {
        overlay.validate()?;
        for k in overlay.keys.keys() {
            if matches!(k.as_str(), "ctrl+c" | "ctrl+q") {
                return Err(OverlayError::KeyConflict {
                    key: k.clone(),
                    exit: false,
                });
            }
        }
        if matches!(overlay.exit_key.as_str(), "ctrl+c" | "ctrl+q") {
            return Err(OverlayError::KeyConflict {
                key: overlay.exit_key.clone(),
                exit: true,
            });
        }
        self.sequence += 1;
        let id = self.sequence;
        let deadline = (!overlay.timeout.is_zero()).then(|| now.saturating_add(overlay.timeout));
        let pos = self
            .entries
            .partition_point(|entry| entry.overlay.z_index <= overlay.z_index);
        overlay.show();
        self.entries.insert(
            pos,
            Entry {
                id,
                overlay,
                deadline,
            },
        );
        Ok(id)
    }
    pub fn top(&self) -> Option<&Overlay<M>> {
        self.entries.last().map(|e| &e.overlay)
    }
    pub fn get(&self, id: u64) -> Option<&Overlay<M>> {
        self.entries.iter().find(|e| e.id == id).map(|e| &e.overlay)
    }
    pub fn ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.entries.iter().map(|e| e.id)
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn hide(&mut self) -> Option<u64> {
        self.entries.pop().map(|e| e.id)
    }
    pub fn hide_by_id(&mut self, id: u64) -> bool {
        if let Some(pos) = self.entries.iter().position(|e| e.id == id) {
            self.entries.remove(pos);
            true
        } else {
            false
        }
    }
    pub fn clear(&mut self) {
        self.entries.clear();
    }
    pub fn bring_to_front(&mut self, id: u64) {
        if let Some(i) = self.entries.iter().position(|e| e.id == id) {
            let highest = self.entries.last().map_or(0, |e| e.overlay.z_index.max(0));
            let mut entry = self.entries.remove(i);
            entry.overlay.z_index = highest.saturating_add(1);
            self.entries.push(entry);
        }
    }
    pub fn next_deadline(&self) -> Option<Duration> {
        self.entries.iter().filter_map(|e| e.deadline).min()
    }
    pub fn expire(&mut self, now: Duration) {
        self.entries.retain(|e| e.deadline.is_none_or(|t| t > now));
    }
    pub fn handle_key(&mut self, key: &str) -> KeyResult<M>
    where
        M: Clone,
    {
        let key = normalize_key(key);
        for i in (0..self.entries.len()).rev() {
            let e = &self.entries[i];
            if e.overlay.exit_key == key {
                return KeyResult::Dismissed(self.entries.remove(i).id);
            }
            if let Some(m) = e.overlay.keys.get(key) {
                return KeyResult::Message(m.clone());
            }
            if e.overlay.blocking {
                return KeyResult::Captured;
            }
        }
        KeyResult::Pass
    }
    pub fn apply_theme(&mut self, t: &Theme) {
        for e in &mut self.entries {
            if e.overlay.follows_theme() {
                e.overlay.apply_theme(t);
            }
        }
    }
    pub fn render(&self, area: Rect, buffer: &mut Buffer, background: Color) {
        for e in &self.entries {
            e.overlay.render(area, buffer, background);
        }
    }
}
