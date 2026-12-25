use std::collections::VecDeque;

use sss_zine_document::Sheet;

use super::{
    Selection,
    writing::{Run, Writing},
};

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
    run: Option<Run>,
    has_step: bool,
}

impl History {
    pub(super) fn can_undo(&self, sheet: Option<&Sheet>) -> bool {
        self.undo.len() > usize::from(self.is_run_back_at_its_start(sheet))
    }

    pub(super) fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    fn is_run_back_at_its_start(&self, sheet: Option<&Sheet>) -> bool {
        self.run.is_some() && self.is_step_equal_to(sheet)
    }

    fn is_step_equal_to(&self, sheet: Option<&Sheet>) -> bool {
        self.has_step && self.undo.back().map(|step| &step.sheet) == sheet
    }

    pub(super) fn cut(&mut self, sheet: Option<&Sheet>) {
        if self.is_run_back_at_its_start(sheet) {
            self.drop_step();
        }
        self.run = None;
    }

    pub(super) fn cut_arrow_keys(&mut self, sheet: Option<&Sheet>) {
        if self.run.is_some_and(Run::is_of_arrow_keys) {
            self.cut(sheet);
        }
    }

    pub(super) fn answered(&mut self, sheet: Option<&Sheet>) {
        if self.is_step_equal_to(sheet) {
            self.drop_step();
        }
    }

    fn drop_step(&mut self) {
        self.undo.pop_back();
        self.has_step = false;
    }

    pub(super) fn needs_step(&mut self, writing: Writing, sheet: Option<&Sheet>) -> bool {
        match writing {
            Writing::Nothing | Writing::Replacing => false,
            Writing::Once => {
                self.cut(sheet);
                true
            }
            Writing::Answer => !self.has_step,
            Writing::Continuing(run) if self.run == Some(run) => !self.has_step,
            Writing::Continuing(run) => {
                self.cut(sheet);
                self.run = Some(run);
                self.has_step = false;
                true
            }
        }
    }

    pub(super) fn push(&mut self, step: Step) {
        if self.undo.len() == STEP_LIMIT {
            self.undo.pop_front();
        }
        self.undo.push_back(step);
        self.redo.clear();
        self.has_step = true;
    }

    pub(super) fn undo(&mut self, now: Step) -> Option<Step> {
        let step = self.undo.pop_back()?;
        self.has_step = false;
        self.redo.push(now);
        Some(step)
    }

    pub(super) fn redo(&mut self, now: Step) -> Option<Step> {
        let step = self.redo.pop()?;
        self.has_step = false;
        self.undo.push_back(now);
        Some(step)
    }
}
