use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub struct History<T> {
    undo: VecDeque<T>,
    redo: Vec<T>,
    pending: Option<T>,
    last: Option<Instant>,
    count: usize,
    memory: Option<(usize, fn(&T) -> usize)>,
}

impl<T> History<T> {
    pub fn new(count: usize) -> Self {
        Self { undo: VecDeque::new(), redo: vec![], pending: None, last: None, count: count.max(1), memory: None }
    }

    pub fn with_memory(mut self, bytes: usize, size: fn(&T) -> usize) -> Self {
        self.memory = Some((bytes, size));
        self
    }

    pub fn begin(&mut self, before: impl FnOnce() -> T) {
        if self.pending.is_none() {
            self.pending = Some(before());
        }
    }

    pub fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    pub fn commit(&mut self) {
        if let Some(before) = self.pending.take() {
            self.push(before);
        }
    }

    pub fn record(&mut self, before: T) {
        self.commit();
        self.push(before);
    }

    pub fn record_within(&mut self, before: impl FnOnce() -> T, now: Instant, window: Duration) {
        self.commit();
        let joins = self.last.is_some_and(|last| now.saturating_duration_since(last) <= window) && !self.undo.is_empty();
        if joins {
            self.redo.clear();
        } else {
            self.push(before());
        }
        self.last = Some(now);
    }

    pub fn break_group(&mut self) {
        self.last = None;
    }

    pub fn undo(&mut self, current: &mut T) -> bool {
        self.commit();
        let Some(previous) = self.undo.pop_back() else { return false };
        self.redo.push(std::mem::replace(current, previous));
        self.last = None;
        true
    }

    pub fn redo(&mut self, current: &mut T) -> bool {
        let Some(next) = self.redo.pop() else { return false };
        self.undo.push_back(std::mem::replace(current, next));
        self.trim();
        self.last = None;
        true
    }

    pub fn can_undo(&self) -> bool {
        self.pending.is_some() || !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn steps(&self) -> impl ExactSizeIterator<Item = &T> + DoubleEndedIterator {
        self.undo.iter()
    }

    pub fn redo_steps(&self) -> impl ExactSizeIterator<Item = &T> + DoubleEndedIterator {
        self.redo.iter()
    }

    pub fn set_steps(&mut self, steps: impl IntoIterator<Item = T>) {
        self.pending = None;
        self.redo.clear();
        self.undo = steps.into_iter().collect();
        self.trim();
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.pending = None;
        self.last = None;
    }

    fn push(&mut self, before: T) {
        self.undo.push_back(before);
        self.redo.clear();
        self.trim();
    }

    fn trim(&mut self) {
        while self.undo.len() > 1 && (self.undo.len() > self.count || self.over_memory()) {
            self.undo.pop_front();
        }
    }

    fn over_memory(&self) -> bool {
        self.memory.is_some_and(|(bytes, size)| self.undo.iter().map(size).sum::<usize>() > bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gesture_is_one_step_and_undo_redo_give_back_its_ends() {
        let mut h = History::new(10);
        let mut text = String::from("a");
        for typed in ["ab", "abc", "abcd"] {
            let before = text.clone();
            h.begin(|| before);
            text = typed.into();
        }
        assert!(h.can_undo() && h.is_pending());
        h.commit();
        assert_eq!(h.steps().count(), 1);
        assert!(h.undo(&mut text));
        assert_eq!(text, "a");
        assert!(!h.undo(&mut text));
        assert!(h.redo(&mut text));
        assert_eq!(text, "abcd");
        assert!(!h.redo(&mut text));
    }

    #[test]
    fn undo_during_a_gesture_takes_it_back_and_a_new_change_drops_redo() {
        let mut h = History::new(10);
        let mut v = 1;
        h.record(0);
        h.begin(|| 1);
        v = 5;
        assert!(h.undo(&mut v));
        assert_eq!(v, 1);
        assert!(h.can_redo());
        h.record(v);
        v = 2;
        assert!(!h.can_redo());
        assert!(h.undo(&mut v) && v == 1 && h.undo(&mut v) && v == 0);
    }

    #[test]
    fn the_oldest_steps_go_first_past_the_count_or_the_memory() {
        let mut h = History::new(3);
        for i in 0..5 {
            h.record(i);
        }
        assert_eq!(h.steps().copied().collect::<Vec<_>>(), [2, 3, 4]);
        let mut h = History::new(10).with_memory(10, |s: &String| s.len());
        for s in ["aaaa", "bbbb", "cccc", "dddddddddddddddd"] {
            h.record(s.to_string());
        }
        assert_eq!(h.steps().map(String::as_str).collect::<Vec<_>>(), ["dddddddddddddddd"]);
    }

    #[test]
    fn changes_within_the_window_are_one_step() {
        let mut h = History::new(10);
        let t = Instant::now();
        let mut v = 0;
        for (i, ms) in [0u64, 300, 600, 2000].into_iter().enumerate() {
            let before = v;
            h.record_within(|| before, t + Duration::from_millis(ms), Duration::from_millis(700));
            v = i as i32 + 1;
        }
        assert_eq!(h.steps().copied().collect::<Vec<_>>(), [0, 3]);
        h.break_group();
        let before = v;
        h.record_within(|| before, t + Duration::from_millis(2100), Duration::from_millis(700));
        assert_eq!(h.steps().count(), 3);
    }
}
