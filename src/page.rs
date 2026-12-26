//! Page content, labeled key bindings, and per-page appearance.
use crate::layout::FlexBox;
use crate::styles::Border;
use ratatui::style::Color;
use std::{collections::BTreeMap, rc::Rc};

pub fn normalize_key(key: &str) -> &str {
    if key == " " {
        "space"
    } else {
        key
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyBinding<M> {
    pub key: String,
    pub label: String,
    pub message: M,
}

pub type Content<S> = Rc<dyn Fn(&mut FlexBox, &S, u16, u16)>;

#[derive(Clone)]
pub struct Page<S = (), M = ()> {
    pub name: String,
    pub content: Option<Content<S>>,
    pub footer: BTreeMap<String, String>,
    pub bindings: BTreeMap<String, KeyBinding<M>>,
    pub border_color: Option<Color>,
    pub border_style: Option<Border>,
}

impl<S, M> Default for Page<S, M> {
    fn default() -> Self {
        Self::new("")
    }
}

impl<S, M> Page<S, M> {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            content: None,
            footer: BTreeMap::new(),
            bindings: BTreeMap::new(),
            border_color: None,
            border_style: None,
        }
    }
    pub fn set_content(
        &mut self,
        build: impl Fn(&mut FlexBox, &S, u16, u16) + 'static,
    ) -> &mut Self {
        self.content = Some(Rc::new(build));
        self
    }
    pub fn set_footer(&mut self, entries: BTreeMap<String, String>) -> &mut Self {
        self.footer = entries;
        self
    }
    pub fn add_footer_item(
        &mut self,
        key: impl Into<String>,
        label: impl Into<String>,
    ) -> &mut Self {
        self.footer.insert(key.into(), label.into());
        self
    }
    pub fn bind_key(&mut self, key: &str, label: impl Into<String>, message: M) -> &mut Self {
        let key = normalize_key(key).to_owned();
        self.bindings.insert(
            key.clone(),
            KeyBinding {
                key,
                label: label.into(),
                message,
            },
        );
        self
    }
    pub fn unbind_key(&mut self, key: &str) -> &mut Self {
        self.bindings.remove(normalize_key(key));
        self
    }
    pub fn has_key(&self, key: &str) -> bool {
        self.bindings.contains_key(normalize_key(key))
    }
    pub fn set_border_color(&mut self, color: Color) -> &mut Self {
        self.border_color = Some(color);
        self
    }
    pub fn set_border_style(&mut self, style: Border) -> &mut Self {
        self.border_style = Some(style);
        self
    }
}
