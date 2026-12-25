//! Per-project snapshot-based undo/redo history.
//!
//! Each committed edit stores the project as it was before the edit. Continuous
//! interactions (a slider drag, a canvas drag) are coalesced by the builder into
//! a single transaction that is pushed when the gesture ends.

use dawatchface_core::project::Project;

/// Maximum number of undo steps kept per builder session.
pub const UNDO_LIMIT: usize = 100;

#[derive(Clone, Debug, Default)]
pub struct UndoStack {
    undo: Vec<Project>,
    redo: Vec<Project>,
}

/// Compare two projects by content, ignoring `updated_at` (which autosave
/// rewrites on every save).
pub fn project_content_eq(a: &Project, b: &Project) -> bool {
    if a.updated_at == b.updated_at {
        return a == b;
    }
    let mut a = a.clone();
    let mut b = b.clone();
    a.updated_at.clear();
    b.updated_at.clear();
    a == b
}

impl UndoStack {
    pub fn new() -> Self {
        Self::default()
    }

    /// Apply `f` to every stored undo and redo snapshot (used when a
    /// project asset is archived under a new name so history stays valid).
    pub fn rewrite_all(&mut self, mut f: impl FnMut(&mut Project)) {
        for p in self.undo.iter_mut().chain(self.redo.iter_mut()) {
            f(p);
        }
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    /// Record one committed edit from `before` to `after`. No-op when the
    /// content is unchanged. Any redo branch is discarded.
    pub fn push_snapshot(&mut self, before: Project, after: Project) {
        if project_content_eq(&before, &after) {
            return;
        }
        self.undo.push(before);
        if self.undo.len() > UNDO_LIMIT {
            let excess = self.undo.len() - UNDO_LIMIT;
            self.undo.drain(0..excess);
        }
        self.redo.clear();
    }

    /// Pop the previous snapshot, remembering `current` for redo.
    pub fn undo(&mut self, current: &Project) -> Option<Project> {
        let previous = self.undo.pop()?;
        self.redo.push(current.clone());
        if self.redo.len() > UNDO_LIMIT {
            let excess = self.redo.len() - UNDO_LIMIT;
            self.redo.drain(0..excess);
        }
        Some(previous)
    }

    /// Re-apply an undone snapshot, remembering `current` for undo.
    pub fn redo(&mut self, current: &Project) -> Option<Project> {
        let next = self.redo.pop()?;
        self.undo.push(current.clone());
        if self.undo.len() > UNDO_LIMIT {
            let excess = self.undo.len() - UNDO_LIMIT;
            self.undo.drain(0..excess);
        }
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dawatchface_core::project::Element;

    fn with_marker(mut p: Project, name: &str) -> Project {
        p.name = name.to_string();
        p
    }

    #[test]
    fn undo_all_redo_all_round_trip() {
        let mut stack = UndoStack::new();
        let initial = Project::new("Initial");
        let mut cur = initial.clone();
        for i in 1..=3 {
            let mut next = cur.clone();
            next.elements
                .push(Element::new_digital_time(format!("Time {i}")));
            stack.push_snapshot(cur, next.clone());
            cur = next;
        }
        assert_eq!(stack.undo_len(), 3);
        for _ in 0..3 {
            cur = stack.undo(&cur).expect("undo step");
        }
        assert_eq!(cur, initial);
        assert!(!stack.can_undo());
        for _ in 0..3 {
            cur = stack.redo(&cur).expect("redo step");
        }
        assert_eq!(cur.elements.len(), 3);
        assert!(!stack.can_redo());
    }

    #[test]
    fn new_edit_clears_redo() {
        let mut stack = UndoStack::new();
        let a = Project::new("A");
        let b = with_marker(a.clone(), "B");
        let c = with_marker(b.clone(), "C");
        stack.push_snapshot(a.clone(), b.clone());
        stack.push_snapshot(b.clone(), c.clone());
        let undone = stack.undo(&c).unwrap();
        assert_eq!(undone.name, "B");
        assert!(stack.can_redo());
        let d = with_marker(undone.clone(), "D");
        stack.push_snapshot(undone, d);
        assert!(!stack.can_redo());
    }

    #[test]
    fn unchanged_and_timestamp_only_edits_are_ignored() {
        let mut stack = UndoStack::new();
        let a = Project::new("Same");
        let mut b = a.clone();
        b.updated_at = "2099-01-01T00:00:00Z".to_string();
        stack.push_snapshot(a.clone(), b.clone());
        assert!(!stack.can_undo());
        let c = with_marker(a.clone(), "Changed");
        stack.push_snapshot(a, c);
        assert!(stack.can_undo());
    }

    #[test]
    fn limit_drops_oldest() {
        let mut stack = UndoStack::new();
        let base = Project::new("0");
        let mut cur = base.clone();
        for i in 1..=(UNDO_LIMIT + 5) {
            let next = with_marker(cur.clone(), &format!("{i}"));
            stack.push_snapshot(cur, next.clone());
            cur = next;
        }
        assert_eq!(stack.undo_len(), UNDO_LIMIT);
        let last = stack.undo(&cur).unwrap();
        assert_eq!(last.name, (UNDO_LIMIT + 4).to_string());
    }
}
