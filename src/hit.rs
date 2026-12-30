//! Automatic front-to-back pointer hit-testing (`HitTree`) derived directly from [`ComputedLayout`].

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::layout::{ComputedLayout, ComputedNode, LayoutRect, PhysicalRect};
use crate::style::OverflowMode;

/// Hit-testable entry generated from a laid-out node carrying an `.id(...)`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct HitEntry {
    pub id: String,
    pub rect: LayoutRect,
    pub clip_rect: Option<LayoutRect>,
    pub scrollable_y: bool,
}

impl HitEntry {
    /// Returns `true` if logical pointer `(px, py)` hits this entry respecting ancestor clipping.
    #[must_use]
    pub fn hits(&self, px: f32, py: f32) -> bool {
        if !self.rect.contains(px, py) {
            return false;
        }
        if let Some(clip) = self.clip_rect {
            clip.contains(px, py)
        } else {
            true
        }
    }
}

/// Ordered collection of laid-out hitboxes supporting front-to-back hit-testing and scroll routing.
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct HitTree {
    entries: Vec<HitEntry>,
}

impl HitTree {
    /// Extracts all visible, non-empty `.id(...)` nodes in paint order.
    #[must_use]
    pub fn from_layout<T>(layout: &ComputedLayout<T>) -> Self {
        let mut entries = Vec::new();
        collect_entries(&layout.root, &mut entries);
        Self { entries }
    }

    /// Returns the topmost node ID at logical pointer `(px, py)` (front-to-back).
    #[must_use]
    pub fn hit_test(&self, px: f32, py: f32) -> Option<&str> {
        self.entries
            .iter()
            .rev()
            .find(|e| e.hits(px, py))
            .map(|e| e.id.as_str())
    }

    /// Returns every node ID under `(px, py)` ordered from topmost to bottommost.
    #[must_use]
    pub fn hit_all(&self, px: f32, py: f32) -> Vec<&str> {
        self.entries
            .iter()
            .rev()
            .filter(|e| e.hits(px, py))
            .map(|e| e.id.as_str())
            .collect()
    }

    /// Returns the topmost `overflow-y-auto` scrollable container ID under `(px, py)`.
    #[must_use]
    pub fn scroll_target(&self, px: f32, py: f32) -> Option<&str> {
        self.entries
            .iter()
            .rev()
            .find(|e| e.scrollable_y && e.hits(px, py))
            .map(|e| e.id.as_str())
    }

    /// Looks up the logical [`LayoutRect`] for `id`.
    #[must_use]
    pub fn rect_of(&self, id: &str) -> Option<LayoutRect> {
        self.entries.iter().find(|e| e.id == id).map(|e| e.rect)
    }

    /// Looks up the edge-snapped [`PhysicalRect`] for `id` at `scale_factor`.
    #[must_use]
    pub fn physical_rect_of(&self, id: &str, scale_factor: f32) -> Option<PhysicalRect> {
        self.rect_of(id).map(|r| r.to_physical(scale_factor))
    }

    /// Returns all collected hit entries in paint order.
    #[must_use]
    pub fn entries(&self) -> &[HitEntry] {
        &self.entries
    }
}

fn collect_entries<T>(node: &ComputedNode<T>, out: &mut Vec<HitEntry>) {
    if node.style.hidden || node.rect.width <= 0.0 || node.rect.height <= 0.0 {
        return;
    }
    if let Some(id) = &node.id {
        out.push(HitEntry {
            id: id.clone(),
            rect: node.rect,
            clip_rect: node.clip_rect,
            scrollable_y: node.style.overflow == OverflowMode::ScrollY,
        });
    }
    for child in &node.children {
        collect_entries(child, out);
    }
}
