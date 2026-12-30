//! Wayflex Example 1: Wayland Desktop Shell Layout & Automatic HitTree
//!
//! Demonstrates a complete 3-pane Wayland shell / app window layout using 100% pure
//! Flexbox (`wayflex`), edge-snapped HiDPI `PhysicalRect` calculation, and `HitTree`
//! click + scroll routing — with zero graphics backend dependencies.

use wayflex::prelude::*;

fn build_shell_layout() -> Node {
    let cards = (0..6).map(|i| {
        col()
            .id(format!("card.{i}"))
            .tw("w-[160px] h-[92px] p-3 gap-2")
            .children([
                div().id(format!("card.{i}.icon")).tw("w-[28px] h-[28px]"),
                div().id(format!("card.{i}.label")).tw("w-full h-[18px]"),
            ])
    });

    col()
        .id("root")
        .tw("w-full h-full overflow-hidden")
        .children([
            // Top Panel
            row()
                .id("topbar")
                .tw("h-[44px] px-4 gap-3 items-center justify-between border-b")
                .children([
                    row().tw("gap-2 items-center").children([
                        div().id("btn.launcher").tw("w-[32px] h-[28px]"),
                        div().id("breadcrumb").tw("w-[240px] h-[24px]"),
                    ]),
                    row().tw("gap-2 items-center shrink-0").children([
                        div().id("tray.wifi").tw("w-[28px] h-[28px]"),
                        div().id("tray.clock").tw("w-[64px] h-[28px]"),
                    ]),
                ]),
            // 3-Column Fluid Workspace (Sidebar + flex-wrap Canvas + Inspector)
            row()
                .id("workspace")
                .tw("flex-1 min-h-0 overflow-hidden")
                .children([
                    col()
                        .id("sidebar")
                        .tw("w-[200px] shrink-0 p-3 gap-2 border-r")
                        .children([
                            div().id("nav.home").tw("h-[32px] w-full"),
                            div().id("nav.files").tw("h-[32px] w-full"),
                            div().id("nav.settings").tw("h-[32px] w-full"),
                            spacer(),
                            div().id("nav.status").tw("h-[44px] w-full"),
                        ]),
                    row()
                        .id("canvas_scroll")
                        .tw("flex-1 min-w-0 flex-wrap gap-3 p-4 content-start overflow-y-auto")
                        .scroll_y(0.0)
                        .children(cards),
                    col()
                        .id("inspector")
                        .tw("w-[240px] shrink-0 p-4 gap-3 border-l")
                        .children([
                            div().id("preview.thumb").tw("w-full h-[120px]"),
                            div().id("preview.meta").tw("w-full h-[96px]"),
                            spacer(),
                            row().tw("gap-2").children([
                                div().id("btn.open").tw("flex-1 h-[32px]"),
                                div().id("btn.copy").tw("flex-1 h-[32px]"),
                            ]),
                        ]),
                ]),
            // Bottom Status Bar
            row()
                .id("statusbar")
                .tw("h-[28px] px-4 items-center justify-between border-t")
                .children([
                    div().id("status.left").tw("w-[280px] h-[16px]"),
                    div().id("status.right").tw("w-[120px] h-[16px]"),
                ]),
        ])
}

fn main() {
    let ui = build_shell_layout();
    let layout = compute_layout(&ui, 1024.0, 640.0, 1.5);
    let hits = layout.hit_tree();

    println!(
        "Wayflex Shell Layout: logical {}x{} -> physical {:?} (scale {:.2}x)",
        layout.viewport_width,
        layout.viewport_height,
        layout.physical_size(),
        layout.scale_factor
    );
    println!("{:-<78}", "");

    for id in [
        "topbar",
        "btn.launcher",
        "tray.clock",
        "sidebar",
        "canvas_scroll",
        "card.0",
        "card.3",
        "inspector",
        "btn.open",
        "statusbar",
    ] {
        if let Some(rect) = hits.rect_of(id) {
            let phys = layout.physical_rect(rect);
            println!(
                "{:<16} logical=({:6.1}, {:5.1} {:6.1}x{:5.1})  physical=({:4}, {:4} {:4}x{:4})",
                id,
                rect.x,
                rect.y,
                rect.width,
                rect.height,
                phys.x,
                phys.y,
                phys.width,
                phys.height
            );
        }
    }

    let open_rect = hits.rect_of("btn.open").expect("btn.open hitbox");
    let hit = hits.hit_test(open_rect.x + 8.0, open_rect.y + 8.0);
    let scroll = hits.scroll_target(420.0, 260.0);
    println!("{:-<78}", "");
    println!("hit_test(btn.open center)  = {hit:?}");
    println!("scroll_target(canvas area) = {scroll:?}");
    assert_eq!(hit, Some("btn.open"));
    assert_eq!(scroll, Some("canvas_scroll"));
}
