// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The lighting state history behind Lighting Back.
//!
//! Every time the lights change (a lighting cue, a linked sound + lighting cue), the host
//! records the state that was showing *before* the change. Lighting Back takes the newest
//! record off the stack and fades back to it. Going back never records anything, so pressing
//! Lighting Back again keeps stepping further back, one state at a time. Sound is not touched.
//!
//! The state type is the host's own (Stagecraft uses "scene as saved" or a list of fixture
//! levels), so this stays independent of the 3D stage.

/// One earlier lighting state and what produced it (e.g. "Q3 · Sunset").
#[derive(Clone, Debug, PartialEq)]
pub struct LightEntry<T> {
    pub label: String,
    pub state: T,
}

#[derive(Clone, Debug)]
pub struct LightingHistory<T> {
    entries: Vec<LightEntry<T>>,
    /// The oldest states are dropped beyond this many.
    pub max: usize,
}

impl<T> Default for LightingHistory<T> {
    fn default() -> Self {
        LightingHistory { entries: Vec::new(), max: 64 }
    }
}

impl<T: Clone + PartialEq> LightingHistory<T> {
    /// Remember the state that was showing before a lighting change.
    /// Recording the same state twice in a row keeps one entry.
    pub fn record(&mut self, label: impl Into<String>, before: T) {
        if self.entries.last().map(|e| e.state == before).unwrap_or(false) {
            return;
        }
        self.entries.push(LightEntry { label: label.into(), state: before });
        if self.entries.len() > self.max {
            let extra = self.entries.len() - self.max;
            self.entries.drain(..extra);
        }
    }
    /// Step back one state: the newest record, removed from the stack.
    pub fn back(&mut self) -> Option<LightEntry<T>> {
        self.entries.pop()
    }
    /// Step back to the record at `index` (0 = oldest); it and everything newer are removed.
    pub fn back_to(&mut self, index: usize) -> Option<LightEntry<T>> {
        let e = self.entries.get(index)?.clone();
        self.entries.truncate(index);
        Some(e)
    }
    /// Oldest first.
    pub fn entries(&self) -> &[LightEntry<T>] {
        &self.entries
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_steps_through_earlier_states_without_recording() {
        // States: None = the scene as saved, Some(level) = a cue's look.
        let mut h: LightingHistory<Option<u8>> = LightingHistory::default();
        let mut showing: (String, Option<u8>) = ("Scene as saved".into(), None);
        let mut change = |h: &mut LightingHistory<Option<u8>>, label: &str, to: Option<u8>| {
            h.record(showing.0.clone(), showing.1);
            showing = (label.into(), to);
        };
        change(&mut h, "Q1 Preset", Some(10));
        change(&mut h, "Q2 Lights up", Some(80));
        change(&mut h, "Q3 Sunset", Some(40));
        assert_eq!(h.len(), 3);
        let b = h.back().unwrap();
        assert_eq!((b.label.as_str(), b.state), ("Q2 Lights up", Some(80)));
        let b = h.back().unwrap();
        assert_eq!((b.label.as_str(), b.state), ("Q1 Preset", Some(10)));
        let b = h.back().unwrap();
        assert_eq!((b.label.as_str(), b.state), ("Scene as saved", None));
        assert!(h.back().is_none(), "nothing earlier");
    }

    #[test]
    fn duplicates_back_to_and_the_size_limit() {
        let mut h: LightingHistory<u8> = LightingHistory { max: 3, ..Default::default() };
        h.record("a", 1);
        h.record("a again", 1);
        assert_eq!(h.len(), 1, "same state twice in a row is kept once");
        for (i, l) in ["b", "c", "d"].iter().enumerate() {
            h.record(*l, i as u8 + 2);
        }
        assert_eq!(h.entries().iter().map(|e| e.label.as_str()).collect::<Vec<_>>(), vec!["b", "c", "d"], "oldest dropped");
        let e = h.back_to(1).unwrap();
        assert_eq!(e.label, "c");
        assert_eq!(h.len(), 1);
        assert!(h.back_to(5).is_none());
    }
}
