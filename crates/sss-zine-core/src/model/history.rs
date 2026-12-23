use std::collections::VecDeque;

use sss_zine_document::Sheet;

use super::Selection;

const STEP_LIMIT: usize = 100;

#[derive(Debug, Clone)]
pub(super) struct Step {
    pub(super) sheet: Sheet,
    pub(super) selection: Selection,
    pub(super) is_text_caret_hidden: bool,
}

#[derive(Debug, Clone, Default)]
pub(super) struct History {
    undo: VecDeque<Step>,
    redo: Vec<Step>,
}

impl History {
    pub(super) fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub(super) fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub(super) fn push(&mut self, step: Step) {
        if self.undo.len() == STEP_LIMIT {
            self.undo.pop_front();
        }
        self.undo.push_back(step);
        self.redo.clear();
    }

    pub(super) fn undo(&mut self, now: Step) -> Option<Step> {
        let step = self.undo.pop_back()?;
        self.redo.push(now);
        Some(step)
    }

    pub(super) fn redo(&mut self, now: Step) -> Option<Step> {
        let step = self.redo.pop()?;
        self.undo.push_back(now);
        Some(step)
    }
}
