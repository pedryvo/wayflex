//! Wayflex Example 3: Responsive Multi-Row Reflow (`flex-wrap`, zero CSS Grid)
//!
//! Computes the exact same pure-Flexbox card tree across 3 viewport widths (360px,
//! 640px, 960px) to illustrate how `flex-wrap + gap + content-start` cleanly replaces
//! CSS Grid for responsive panels, quick settings, and icon galleries.

use wayflex::prelude::*;

fn build_cards() -> Node {
    let mut wrap = row().tw("w-full flex-wrap gap-3 p-4 content-start");
    for i in 0..6 {
        wrap = wrap.child(div().id(format!("tile_{i}")).tw("w-[156px] h-[64px]"));
    }
    wrap
}

fn main() {
    let tree = build_cards();

    for width in [360.0_f32, 640.0, 960.0] {
        let layout = compute_layout(&tree, width, 400.0, 1.0);
        let mut rows: Vec<f32> = Vec::new();
        println!("Viewport width = {width:.0}px:");
        for i in 0..6 {
            let r = layout.find_by_id(&format!("tile_{i}")).unwrap().rect;
            if !rows.iter().any(|&y| (y - r.y).abs() < 0.5) {
                rows.push(r.y);
            }
            println!(
                "  tile_{i}: x={:5.1}, y={:5.1} ({:.0}x{:.0})",
                r.x, r.y, r.width, r.height
            );
        }
        println!("  -> wrapped into {} Flexbox row(s)\n", rows.len());
    }
}
