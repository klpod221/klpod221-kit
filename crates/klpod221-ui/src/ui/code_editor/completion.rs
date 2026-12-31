// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use std::collections::VecDeque;
use std::sync::Arc;

pub(crate) const MAX_VISIBLE_ITEMS: usize = 8;
const MAX_FILTERED_ITEMS: usize = 50;
const MAX_RECENT_ITEMS: usize = 32;

/// Semantic kind of a completion suggestion used for badge label and color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionKind {
    Keyword,
    Table,
    View,
    Column,
    Function,
    Schema,
    Snippet,
    Variable,
    Command,
    Field,
}

impl CompletionKind {
    pub fn badge_label(&self) -> &'static str {
        match self {
            Self::Keyword => "KW",
            Self::Table => "TB",
            Self::View => "VW",
            Self::Column => "CL",
            Self::Function => "FN",
            Self::Schema => "SC",
            Self::Snippet => "SN",
            Self::Variable => "VR",
            Self::Command => "CM",
            Self::Field => "FD",
        }
    }

    pub fn badge_color(&self, is_light: bool) -> u32 {
        match (self, is_light) {
            (Self::Keyword, false) => 0xc084fc,
            (Self::Keyword, true) => 0x7c3aed,
            (Self::Table, false) => 0x38bdf8,
            (Self::Table, true) => 0x0284c7,
            (Self::View, false) => 0x2dd4bf,
            (Self::View, true) => 0x0d9488,
            (Self::Column, false) => 0xa3e635,
            (Self::Column, true) => 0x4d7c0f,
            (Self::Function, false) => 0xfbbf24,
            (Self::Function, true) => 0xb45309,
            (Self::Schema, false) => 0x818cf8,
            (Self::Schema, true) => 0x4f46e5,
            (Self::Snippet, false) => 0xfb7185,
            (Self::Snippet, true) => 0xe11d48,
            (Self::Variable, false) => 0xf472b6,
            (Self::Variable, true) => 0xdb2777,
            (Self::Command, false) => 0xfb923c,
            (Self::Command, true) => 0xc2410c,
            (Self::Field, false) => 0x94a3b8,
            (Self::Field, true) => 0x475569,
        }
    }
}

/// Character column range on the cursor line to replace when accepting a completion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompletionRange {
    pub start_col: usize,
    pub end_col: usize,
}

/// A single suggestion displayed in the editor completion popup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionItem {
    pub label: String,
    pub insert_text: String,
    pub kind: CompletionKind,
    pub detail: Option<String>,
    pub sort_text: Option<String>,
    pub filter_text: Option<String>,
    pub replace_range: Option<CompletionRange>,
}

impl CompletionItem {
    pub fn new(label: impl Into<String>, kind: CompletionKind) -> Self {
        let label = label.into();
        Self {
            insert_text: label.clone(),
            label,
            kind,
            detail: None,
            sort_text: None,
            filter_text: None,
            replace_range: None,
        }
    }

    pub fn insert_text(mut self, text: impl Into<String>) -> Self {
        self.insert_text = text.into();
        self
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn sort_text(mut self, sort_text: impl Into<String>) -> Self {
        self.sort_text = Some(sort_text.into());
        self
    }

    pub fn filter_text(mut self, filter_text: impl Into<String>) -> Self {
        self.filter_text = Some(filter_text.into());
        self
    }

    pub fn replace_range(mut self, range: CompletionRange) -> Self {
        self.replace_range = Some(range);
        self
    }
}

/// Context passed to a [`CompletionProvider`] when querying suggestions.
#[derive(Debug, Clone)]
pub struct CompletionContext<'a> {
    pub text: &'a str,
    pub line: usize,
    pub col: usize,
    pub cursor_byte: usize,
    pub prefix: &'a str,
    pub replace_start_col: usize,
    pub replace_end_col: usize,
    pub trigger: Option<char>,
    pub explicit: bool,
}

/// Result returned by a [`CompletionProvider`].
#[derive(Debug, Clone, Default)]
pub struct CompletionResult {
    pub items: Vec<CompletionItem>,
    pub incomplete: bool,
}

/// Provider callback supplying completion items for the current cursor context.
pub type CompletionProvider = Arc<dyn Fn(&CompletionContext) -> CompletionResult + Send + Sync>;

#[derive(Debug, Clone)]
pub(crate) struct ScoredCompletion {
    pub item: CompletionItem,
    pub score: i32,
    pub matched_indices: Vec<usize>,
}

fn is_word_boundary(prev: char, cur: char) -> bool {
    matches!(prev, '_' | '-' | '.' | ' ' | '/' | ':' | '$')
        || (prev.is_lowercase() && cur.is_uppercase())
}

/// Monaco-style fuzzy subsequence matcher returning `(score, matched_char_indices)`.
pub fn fuzzy_match(pattern: &str, candidate: &str) -> Option<(i32, Vec<usize>)> {
    if pattern.is_empty() {
        return Some((0, Vec::new()));
    }

    let pat_chars: Vec<char> = pattern.chars().collect();
    let cand_chars: Vec<char> = candidate.chars().collect();
    if pat_chars.len() > cand_chars.len() {
        return None;
    }

    let pat_lower: Vec<char> = pat_chars
        .iter()
        .flat_map(|c| c.to_lowercase())
        .collect();
    let cand_lower: Vec<char> = cand_chars
        .iter()
        .flat_map(|c| c.to_lowercase())
        .collect();

    // Check exact prefix match for a strong bonus.
    let is_prefix = cand_lower.len() >= pat_lower.len()
        && pat_lower
            .iter()
            .zip(cand_lower.iter())
            .all(|(p, c)| p == c);

    // Greedy left-to-right subsequence match with boundary awareness.
    let mut indices = Vec::with_capacity(pat_chars.len());
    let mut score: i32 = if is_prefix { 100 } else { 0 };
    let mut c_idx = 0usize;
    let mut prev_match: Option<usize> = None;

    for (p_idx, &p_ch) in pat_chars.iter().enumerate() {
        let p_low = p_ch.to_lowercase().next().unwrap_or(p_ch);
        let mut found: Option<usize> = None;

        // Prefer a boundary match first when not matching as an exact prefix.
        if !is_prefix {
            let mut scan = c_idx;
            while scan < cand_chars.len() {
                let c_ch = cand_chars[scan];
                let c_low = c_ch.to_lowercase().next().unwrap_or(c_ch);
                if c_low == p_low && (scan == 0 || is_word_boundary(cand_chars[scan - 1], c_ch)) {
                    found = Some(scan);
                    break;
                }
                scan += 1;
            }
        }

        // Fall back to first matching char from c_idx.
        if found.is_none() {
            let mut scan = c_idx;
            while scan < cand_chars.len() {
                let c_ch = cand_chars[scan];
                let c_low = c_ch.to_lowercase().next().unwrap_or(c_ch);
                if c_low == p_low {
                    found = Some(scan);
                    break;
                }
                scan += 1;
            }
        }

        let pos = found?;
        if pos == 0 {
            score += 40;
        } else if is_word_boundary(cand_chars[pos - 1], cand_chars[pos]) {
            score += 30;
        }

        if let Some(prev) = prev_match {
            if pos == prev + 1 {
                score += 20;
            } else {
                let gap = (pos - prev - 1) as i32;
                score -= gap.min(12);
            }
        } else if p_idx == 0 {
            score -= (pos as i32).min(15);
        }

        if cand_chars[pos] == p_ch {
            score += 4;
        }

        indices.push(pos);
        prev_match = Some(pos);
        c_idx = pos + 1;
    }

    // Slightly favor shorter candidates when scores tie.
    let len_diff = (cand_chars.len().saturating_sub(pat_chars.len())) as i32;
    score -= len_diff.min(20);

    Some((score, indices))
}

/// Client-side completion state with cached results and LRU recency memory.
pub(crate) struct CompletionState {
    open: bool,
    cached_items: Vec<CompletionItem>,
    cached_incomplete: bool,
    anchor_line: usize,
    anchor_start_col: usize,
    filtered: Vec<ScoredCompletion>,
    selected: usize,
    scroll_offset: usize,
    recent: VecDeque<String>,
}

impl CompletionState {
    pub(crate) fn new() -> Self {
        Self {
            open: false,
            cached_items: Vec::new(),
            cached_incomplete: false,
            anchor_line: 0,
            anchor_start_col: 0,
            filtered: Vec::new(),
            selected: 0,
            scroll_offset: 0,
            recent: VecDeque::new(),
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open && !self.filtered.is_empty()
    }

    pub(crate) fn anchor_line(&self) -> usize {
        self.anchor_line
    }

    pub(crate) fn anchor_start_col(&self) -> usize {
        self.anchor_start_col
    }

    pub(crate) fn cached_incomplete(&self) -> bool {
        self.cached_incomplete
    }

    pub(crate) fn filtered(&self) -> &[ScoredCompletion] {
        &self.filtered
    }

    pub(crate) fn selected(&self) -> usize {
        self.selected
    }

    pub(crate) fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }

    pub(crate) fn open_with(
        &mut self,
        line: usize,
        start_col: usize,
        prefix: &str,
        result: CompletionResult,
    ) {
        self.anchor_line = line;
        self.anchor_start_col = start_col;
        self.cached_items = result.items;
        self.cached_incomplete = result.incomplete;
        self.open = !self.cached_items.is_empty();
        self.refilter(prefix);
    }

    pub(crate) fn refilter(&mut self, prefix: &str) {
        if !self.open {
            return;
        }
        let mut scored: Vec<ScoredCompletion> = self
            .cached_items
            .iter()
            .filter_map(|item| {
                let target = item.filter_text.as_deref().unwrap_or(&item.label);
                let (mut score, matched_indices) = fuzzy_match(prefix, target)?;
                if let Some(pos) = self.recent.iter().position(|r| r == &item.label) {
                    let bonus = 60 + (MAX_RECENT_ITEMS.saturating_sub(pos) as i32);
                    score += bonus;
                }
                Some(ScoredCompletion {
                    item: item.clone(),
                    score,
                    matched_indices,
                })
            })
            .collect();

        scored.sort_by(|a, b| {
            b.score.cmp(&a.score).then_with(|| {
                let ka = a.item.sort_text.as_deref().unwrap_or(&a.item.label);
                let kb = b.item.sort_text.as_deref().unwrap_or(&b.item.label);
                ka.cmp(kb)
            })
        });
        scored.truncate(MAX_FILTERED_ITEMS);

        self.filtered = scored;
        self.selected = 0;
        self.scroll_offset = 0;
        if self.filtered.is_empty() {
            self.open = false;
        }
    }

    pub(crate) fn move_selection(&mut self, delta: isize) {
        let len = self.filtered.len();
        if len == 0 {
            return;
        }
        let cur = self.selected as isize;
        let next = (cur + delta).rem_euclid(len as isize) as usize;
        self.selected = next;
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else if self.selected >= self.scroll_offset + MAX_VISIBLE_ITEMS {
            self.scroll_offset = self.selected + 1 - MAX_VISIBLE_ITEMS;
        }
    }

    pub(crate) fn select_index(&mut self, idx: usize) {
        if idx < self.filtered.len() {
            self.selected = idx;
        }
    }

    pub(crate) fn accept_selected(&mut self) -> Option<CompletionItem> {
        if !self.is_open() {
            return None;
        }
        let item = self.filtered.get(self.selected)?.item.clone();
        self.recent.retain(|r| r != &item.label);
        self.recent.push_front(item.label.clone());
        if self.recent.len() > MAX_RECENT_ITEMS {
            self.recent.pop_back();
        }
        self.close();
        Some(item)
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.filtered.clear();
        self.selected = 0;
        self.scroll_offset = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_match_prefix_ranks_higher_than_subsequence() {
        let (p_score, p_idx) = fuzzy_match("us", "users").unwrap();
        let (s_score, _) = fuzzy_match("us", "audit_logs_summary").unwrap();
        assert_eq!(p_idx, vec![0, 1]);
        assert!(p_score > s_score);
    }

    #[test]
    fn fuzzy_match_snake_case_boundary() {
        let (score, idx) = fuzzy_match("ca", "created_at").unwrap();
        assert_eq!(idx, vec![0, 8]);
        assert!(score > 0);
    }

    #[test]
    fn fuzzy_match_camel_case_boundary() {
        let (_, idx) = fuzzy_match("uId", "userId").unwrap();
        assert_eq!(idx, vec![0, 4, 5]);
    }

    #[test]
    fn fuzzy_match_non_match_returns_none() {
        assert!(fuzzy_match("xyz", "users").is_none());
    }

    #[test]
    fn completion_state_refilter_and_recency_boost() {
        let mut state = CompletionState::new();
        let items = vec![
            CompletionItem::new("select_all", CompletionKind::Keyword),
            CompletionItem::new("selected_at", CompletionKind::Column),
            CompletionItem::new("users", CompletionKind::Table),
        ];
        state.open_with(
            0,
            0,
            "sel",
            CompletionResult {
                items,
                incomplete: false,
            },
        );
        assert!(state.is_open());
        assert_eq!(state.filtered().len(), 2);

        // Select second item and accept it so it moves to the front of recent LRU.
        state.move_selection(1);
        let accepted = state.accept_selected().unwrap();
        assert_eq!(accepted.label, "selected_at");
        assert!(!state.is_open());

        // Re-opening should boost `selected_at` to index 0.
        state.open_with(
            1,
            0,
            "sel",
            CompletionResult {
                items: vec![
                    CompletionItem::new("select_all", CompletionKind::Keyword),
                    CompletionItem::new("selected_at", CompletionKind::Column),
                ],
                incomplete: false,
            },
        );
        assert_eq!(state.filtered()[0].item.label, "selected_at");
    }

    #[test]
    fn completion_state_selection_wraps_and_scrolls() {
        let mut state = CompletionState::new();
        let items: Vec<CompletionItem> = (0..12)
            .map(|i| CompletionItem::new(format!("col_{i:02}"), CompletionKind::Column))
            .collect();
        state.open_with(
            0,
            0,
            "col",
            CompletionResult {
                items,
                incomplete: false,
            },
        );
        assert_eq!(state.selected(), 0);
        state.move_selection(-1);
        assert_eq!(state.selected(), 11);
        assert_eq!(state.scroll_offset(), 11 + 1 - MAX_VISIBLE_ITEMS);
        state.move_selection(1);
        assert_eq!(state.selected(), 0);
        assert_eq!(state.scroll_offset(), 0);
    }
}
