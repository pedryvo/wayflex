//! Automatic front-to-back pointer hit-testing generated from [`ComputedLayout`].

use crate::layout::{ComputedLayout, ComputedNode, LayoutRect};
use crate::style::OverflowMode;

/// Single interactive region recorded in a [`HitTree`].
#[derive(Debug, Clone, PartialEq)]
pub struct HitEntry {
    pub id: String,
    pub rect: LayoutRect,
    pub clip_rect: Option<LayoutRect>,
    pub scrollable: bool,
}

impl HitEntry {
    /// Returns `true` if logical point `(x, y)` hits this entry within its clip bounds.
    #[must_use]
    pub fn contains(&self, x: f32, y: f32) -> bool {
        if !self.rect.contains(x, y) {
            return false;
        }
        match self.clip_rect {
            Some(clip) => clip.contains(x, y),
            None => true,
        }
    }
}

/// Ordered list of interactive hitboxes derived directly from a [`ComputedLayout`].
///
/// Entries are stored in **front-to-back** (reverse paint) order, ensuring nested
/// children and overlays always take precedence over background containers, and
/// clipped/scrolled-out elements can never receive stray clicks.
#[derive(Debug, Clone, Default)]
pub struct HitTree {
    entries: Vec<HitEntry>,
}

impl HitTree {
    /// Extracts all identified nodes from `layout` in front-to-back hit order.
    #[must_use]
    pub fn from_layout(layout: &ComputedLayout) -> Self {
        let mut paint_order = Vec::new();
        collect_paint_order(&layout.root, &mut paint_order);
        paint_order.reverse();
        Self {
            entries: paint_order,
        }
    }

    /// Returns the topmost node ID at logical coordinates `(x, y)`, if any.
    #[must_use]
    pub fn hit_test(&self, x: f32, y: f32) -> Option<&str> {
        self.entries
            .iter()
            .find(|e| e.contains(x, y))
            .map(|e| e.id.as_str())
    }

    /// Returns all node IDs under logical coordinates `(x, y)` from front to back.
    #[must_use]
    pub fn hit_all(&self, x: f32, y: f32) -> Vec<&str> {
        self.entries
            .iter()
            .filter(|e| e.contains(x, y))
            .map(|e| e.id.as_str())
            .collect()
    }

    /// Returns the topmost scrollable (`overflow-y-auto`) node ID at `(x, y)`.
    #[must_use]
    pub fn scroll_target(&self, x: f32, y: f32) -> Option<&str> {
        self.entries
            .iter()
            .find(|e| e.scrollable && e.contains(x, y))
            .map(|e| e.id.as_str())
    }

    /// Looks up the logical [`LayoutRect`] for a specific node `id`.
    #[must_use]
    pub fn rect_of(&self, id: &str) -> Option<LayoutRect> {
        self.entries.iter().find(|e| e.id == id).map(|e| e.rect)
    }

    /// Returns all hit entries in front-to-back order.
    #[must_use]
    pub fn entries(&self) -> &[HitEntry] {
        &self.entries
    }
}

fn collect_paint_order(node: &ComputedNode, out: &mut Vec<HitEntry>) {
    if node.style.hidden {
        return;
    }
    if let Some(id) = &node.id {
        out.push(HitEntry {
            id: id.clone(),
            rect: node.rect,
            clip_rect: node.clip_rect,
            scrollable: node.style.overflow == OverflowMode::ScrollY,
        });
    }
    for child in &node.children {
        collect_paint_order(child, out);
    }
}
