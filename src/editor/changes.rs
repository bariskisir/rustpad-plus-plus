use crate::foundation::Settings;
use gpui_kit::component::input::{InputEdit, Rope, RopeExt};
use std::{collections::VecDeque, ops::Range, sync::Arc};

impl Settings {
    pub fn tracks_changes(&self) -> bool {
        self.enabled("CHECK_CHANGHISTORYMARGIN") || self.enabled("CHECK_CHANGHISTORYINDICATOR")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Saved,
    Origin,
    Reverted,
    Modified,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub range: Range<usize>,
    pub kind: Kind,
    epoch: u64,
}

struct Step {
    range: Range<usize>,
    replaced: Rope,
    marks: Vec<Mark>,
    epoch: u64,
}

impl Step {
    fn matches(&self, edit: &InputEdit, after: &Rope) -> bool {
        self.range == (edit.start_byte..edit.old_end_byte)
            && self.replaced.len() == edit.new_end_byte - edit.start_byte
            && self.replaced.slice(..) == after.slice(edit.start_byte..edit.new_end_byte)
    }
}

pub struct History {
    text: Rope,
    marks: Arc<Vec<Mark>>,
    undo: VecDeque<Step>,
    redo: Vec<Step>,
    epoch: u64,
    saved: u64,
    pending: Option<Rope>,
}

impl History {
    pub fn new(text: &Rope) -> Self {
        Self {
            text: text.clone(),
            marks: Arc::default(),
            undo: VecDeque::new(),
            redo: vec![],
            epoch: 1,
            saved: 0,
            pending: None,
        }
    }

    pub fn marks(&self) -> Arc<Vec<Mark>> {
        self.marks.clone()
    }

    pub fn clear(&mut self) {
        self.marks = Arc::default();
        self.pending = None;
        self.undo.clear();
        self.redo.clear();
        self.epoch += 1;
    }

    pub fn begin_save(&mut self, text: &Rope) -> u64 {
        let epoch = self.epoch;
        if &self.text == text {
            self.epoch += 1
        } else {
            self.pending = Some(text.clone());
        }
        epoch
    }

    pub fn finish_save(&mut self) {
        if self.pending.take().is_some() {
            self.epoch += 1;
        }
    }

    pub fn saved(&mut self, epoch: u64) {
        self.saved = epoch;
        for mark in Arc::make_mut(&mut self.marks) {
            if mark.epoch <= epoch {
                mark.kind = Kind::Saved;
            }
        }
    }

    pub fn update(&mut self, edit: &InputEdit, after: &Rope, enabled: bool) {
        let old = edit.start_byte..edit.old_end_byte;
        let new = edit.start_byte..edit.new_end_byte;
        if !enabled
            || old.end > self.text.len()
            || !self.text.is_char_boundary(old.start)
            || !self.text.is_char_boundary(old.end)
            || self.text.len() - old.len() + new.len() != after.len()
        {
            self.clear();
            self.text = after.clone();
            return;
        }
        let undo = self.undo.back().is_some_and(|s| s.matches(edit, after));
        let replay = if undo {
            self.undo.pop_back()
        } else if self.redo.last().is_some_and(|s| s.matches(edit, after)) {
            self.redo.pop()
        } else {
            self.redo.clear();
            None
        };
        let epoch = replay.as_ref().map_or(self.epoch, |step| step.epoch);
        let mut step =
            Step { range: new.clone(), replaced: Rope::from(self.text.slice(old.clone())), marks: vec![], epoch };
        let marks = Arc::make_mut(&mut self.marks);
        let mut next = Vec::new();
        let first = marks.partition_point(|m| m.range.end < old.start);
        let last = marks.partition_point(|m| m.range.start <= old.end);
        for m in marks.drain(first..last) {
            if m.range.start < old.start {
                next.push(Mark { range: m.range.start..old.start, ..m });
            }
            if m.range.end > old.end {
                next.push(Mark { range: new.end..new.end + (m.range.end - old.end), ..m });
            }
            if m.range.is_empty() || m.range.end > old.start && m.range.start < old.end {
                step.marks.push(Mark { range: m.range.start.max(old.start)..m.range.end.min(old.end), ..m });
            }
        }
        for m in &mut marks[first..] {
            m.range = m.range.start - old.len() + new.len()..m.range.end - old.len() + new.len();
        }
        match replay {
            Some(previous) if undo && epoch <= self.saved => {
                let kind = if previous.marks.iter().all(|m| m.kind == Kind::Origin) {
                    Kind::Origin
                } else {
                    Kind::Reverted
                };
                next.push(Mark { range: new, kind, epoch: self.epoch });
            }
            Some(previous) => {
                for mut m in previous.marks {
                    if m.epoch <= self.saved {
                        m.kind = Kind::Saved
                    }
                    next.push(m);
                }
            }
            None => next.push(Mark { range: new, kind: Kind::Modified, epoch }),
        }
        next.sort_by_key(|mark| (mark.range.start, mark.range.end));
        next.dedup_by(|right, left| {
            if left.range.end == right.range.start
                && left.epoch == right.epoch
                && left.kind == right.kind
                && !left.range.is_empty()
                && !right.range.is_empty()
            {
                left.range.end = right.range.end;
                true
            } else {
                false
            }
        });
        marks.splice(first..first, next);
        if undo {
            self.redo.push(step)
        } else {
            self.undo.push_back(step);
            if self.undo.len() > 8192 {
                self.undo.pop_front();
            }
        }
        self.text = after.clone();
        if self.pending.as_ref() == Some(after) {
            self.finish_save();
        }
    }

    pub fn adjacent(&self, row: usize, back: bool) -> Option<usize> {
        let mut blocks: Vec<Range<usize>> = vec![];
        for mark in self.marks.iter() {
            let start = self.text.offset_to_point(mark.range.start).row;
            let end = if mark.range.is_empty() {
                start
            } else {
                let mut last = mark.range.end - 1;
                while !self.text.is_char_boundary(last) {
                    last -= 1
                }
                self.text.offset_to_point(last).row
            };
            if let Some(block) = blocks.last_mut()
                && start <= block.end
            {
                block.end = block.end.max(end + 1);
            } else {
                blocks.push(start..end + 1);
            }
        }
        if back {
            blocks.iter().rev().find(|r| r.end <= row).or_else(|| blocks.last()).map(|r| r.end - 1)
        } else {
            blocks.iter().find(|r| r.start > row).or_else(|| blocks.first()).map(|r| r.start)
        }
    }
}
