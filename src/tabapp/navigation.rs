use super::*;
pub struct Section<S = (), M = ()> {
    pub name: String,
    pub sections: Vec<Section<S, M>>,
    pub pages: Vec<AppPage<S, M>>,
}
impl<S, M> Section<S, M> {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            sections: vec![],
            pages: vec![],
        }
    }
    pub fn depth(&self) -> usize {
        1 + self.sections.iter().map(Self::depth).max().unwrap_or(0)
    }
    pub fn len(&self) -> usize {
        self.sections.len() + self.pages.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn name_at(&self, index: usize) -> Option<&str> {
        if let Some(child) = self.sections.get(index) {
            Some(&child.name)
        } else {
            self.pages
                .get(index.checked_sub(self.sections.len())?)
                .map(|p| p.name.as_str())
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Breadcrumb {
    pub level: usize,
    pub path: Vec<usize>,
}
impl Breadcrumb {
    pub fn section_index(&self) -> Option<usize> {
        self.path.get(self.level).copied()
    }
    pub fn page_index(&self) -> Option<usize> {
        self.path.last().copied()
    }
}
impl<S, M: Clone> TabApp<S, M> {
    pub fn has_content(&self) -> bool {
        self.root.as_ref().is_some_and(|s| !s.is_empty())
    }
    pub fn has_sections(&self) -> bool {
        self.root.as_ref().is_some_and(|s| !s.sections.is_empty())
    }
    pub fn pages(&self) -> &[AppPage<S, M>] {
        self.section_at(self.page_level())
            .map_or(&[], |s| s.pages.as_slice())
    }
    pub fn current_section_index(&self, level: usize) -> usize {
        self.path.get(level).copied().unwrap_or(0)
    }
    pub fn root(&self) -> Option<&Section<S, M>> {
        self.root.as_ref()
    }
    pub fn path(&self) -> &[usize] {
        &self.path
    }
    pub fn breadcrumbs(&self) -> &[Breadcrumb] {
        &self.crumbs
    }
    fn validate_page(&self, page: &AppPage<S, M>) -> Result<(), String> {
        for key in page.bindings.keys() {
            if Self::reserved(key) {
                return Err(format!("key {key:?} is hardcoded and cannot be overridden"));
            }
            if self.bindings.contains_key(key) {
                return Err(format!(
                    "key {key:?} conflicts with universal binding (use UnbindKey to allow)"
                ));
            }
        }
        Ok(())
    }
    fn validate_section(&self, s: &Section<S, M>) -> Result<(), String> {
        for p in &s.pages {
            self.validate_page(p)?
        }
        for c in &s.sections {
            self.validate_section(c)?
        }
        Ok(())
    }
    pub fn set_root(&mut self, root: Option<Section<S, M>>) -> Result<(), String> {
        if let Some(s) = &root {
            self.validate_section(s)?
        }
        self.root = root;
        self.reset_navigation();
        Ok(())
    }
    pub fn add_page(&mut self, page: AppPage<S, M>) -> Result<(), String> {
        self.validate_page(&page)?;
        self.root
            .get_or_insert_with(|| Section::new(""))
            .pages
            .push(page);
        Ok(())
    }
    pub fn add_section(&mut self, s: Section<S, M>) -> Result<(), String> {
        self.validate_section(&s)?;
        self.root
            .get_or_insert_with(|| Section::new(""))
            .sections
            .push(s);
        if self.path.len() != self.depth() {
            self.reset_navigation()
        }
        Ok(())
    }
    pub fn depth(&self) -> usize {
        self.root.as_ref().map_or(1, Section::depth)
    }
    fn reset_navigation(&mut self) {
        self.path = vec![0; self.depth()];
        self.crumbs.clear();
        self.nav_level = 0;
        self.focused_crumb = None;
        self.sync_active();
    }
    pub fn section_at(&self, level: usize) -> Option<&Section<S, M>> {
        let mut parent = self.root.as_ref()?;
        for &i in self.path.get(..level)? {
            parent = parent.sections.get(i)?
        }
        Some(parent)
    }
    pub fn page_level(&self) -> usize {
        (0..self.path.len())
            .find(|&l| {
                self.section_at(l)
                    .is_some_and(|s| self.path[l] >= s.sections.len() && self.path[l] < s.len())
            })
            .unwrap_or(self.path.len() - 1)
    }
    pub fn page(&self) -> Option<&AppPage<S, M>> {
        let level = self.page_level();
        let s = self.section_at(level)?;
        s.pages.get(self.path[level].checked_sub(s.sections.len())?)
    }
    pub fn page_mut(&mut self) -> Option<&mut AppPage<S, M>> {
        let level = self.page_level();
        let mut s = self.root.as_mut()?;
        for i in self.path.iter().take(level) {
            s = s.sections.get_mut(*i)?
        }
        s.pages
            .get_mut(self.path[level].checked_sub(s.sections.len())?)
    }
    fn sync_active(&mut self) {
        let level = self.page_level();
        self.model.active_page = self
            .section_at(level)
            .map_or(0, |s| self.path[level].saturating_sub(s.sections.len()));
        self.nav_level = self.nav_level.min(level);
    }
    fn select(&mut self, level: usize, index: usize) {
        if self.path[level] != index {
            self.path[level] = index;
            self.path[level + 1..].fill(0);
            self.sync_active()
        }
    }
    pub fn select_page(&mut self, index: usize) {
        let l = self.page_level();
        if let Some(s) = self.section_at(l) {
            if index < s.pages.len() {
                self.select(l, s.sections.len() + index)
            }
        }
    }
    pub fn navigate(&mut self, path: &[usize]) -> Result<(), String> {
        let Some(root) = &self.root else {
            return Err("no content to navigate".into());
        };
        let depth = root.depth();
        if path.len() != depth {
            return Err(format!(
                "path length {} does not match hierarchy depth {depth}",
                path.len()
            ));
        }
        let mut next = vec![0; depth];
        let mut parent = Some(root);
        for (l, &index) in path.iter().enumerate() {
            let Some(s) = parent else { break };
            if index >= s.len() {
                return Err(format!(
                    "index {index} out of range at level {l} (have {} items)",
                    s.len()
                ));
            }
            next[l] = index;
            parent = s.sections.get(index)
        }
        self.path = next;
        self.crumbs.clear();
        self.nav_level = self.page_level();
        self.focused_crumb = None;
        self.sync_active();
        Ok(())
    }
    pub fn navigate_root_item(&mut self, index: usize) -> Result<(), String> {
        let mut path = vec![0; self.depth()];
        path[0] = index;
        self.navigate(&path)
    }
    pub fn switch_section(&mut self, l: usize, i: usize) -> Result<(), String> {
        if l >= self.depth().saturating_sub(1) {
            return Err(format!(
                "level {l} out of range for sections (the deepest section level is {})",
                self.depth() as isize - 2
            ));
        }
        let Some(s) = self.section_at(l) else {
            return Err(format!("no section at level {l}"));
        };
        if i >= s.sections.len() {
            return Err(format!(
                "section index {i} out of range at level {l} (have {} sections)",
                s.sections.len()
            ));
        }
        self.select(l, i);
        Ok(())
    }
    pub fn enter_section(&mut self, level: usize, index: usize) -> Result<(), String> {
        let path = self.path.clone();
        self.switch_section(level, index)?;
        self.crumbs.push(Breadcrumb { level, path });
        Ok(())
    }
    pub fn pop_breadcrumb(&mut self, index: usize) -> Result<(), String> {
        let Some(crumb) = self.crumbs.get(index) else {
            return Err(format!(
                "breadcrumb index {index} out of range (have {} breadcrumbs)",
                self.crumbs.len()
            ));
        };
        if self.path.len() == crumb.path.len() {
            self.path.clone_from(&crumb.path)
        }
        self.crumbs.truncate(index);
        self.sync_active();
        Ok(())
    }
    pub(super) fn move_highlight(&mut self, delta: isize, strip: bool) {
        let level = self.nav_level;
        let count = self.section_at(level).map_or(0, |s| s.len());
        if count == 0 {
            return;
        }
        let crumbs = if strip { level } else { 0 };
        let total = crumbs + count;
        let index = self
            .focused_crumb
            .filter(|_| strip)
            .unwrap_or(crumbs + self.path[level]);
        let next = (index as isize + delta).rem_euclid(total as isize) as usize;
        if next < crumbs {
            self.focused_crumb = Some(next)
        } else {
            self.focused_crumb = None;
            self.select(level, next - crumbs)
        }
    }
    pub(super) fn descend(&mut self) -> bool {
        if self
            .section_at(self.nav_level)
            .is_some_and(|s| self.path[self.nav_level] < s.sections.len())
            && self.nav_level + 1 < self.depth()
        {
            self.nav_level += 1;
            self.focused_crumb = None;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_valid_path_replaces_a_stale_internal_path() {
        let mut app = TabApp::<(), ()>::default();
        let mut root = Section::new("root");
        for label in ["a", "b"] {
            let mut s = Section::new(label);
            s.pages.push(Page::new(label));
            root.sections.push(s);
        }
        app.set_root(Some(root)).unwrap();
        app.path.clear();
        app.navigate(&[1, 0]).unwrap();
        assert_eq!(app.path(), [1, 0]);
        assert_eq!(app.page().unwrap().name, "b");
    }
}
