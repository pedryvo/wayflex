//! HiDPI `tiny-skia` + `cosmic-text` + `resvg` tactile glass painter for `wayflex`.

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, SwashCache, Weight, Wrap};
use thiserror::Error;
use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap,
    PixmapPaint, Point as SkPoint, Rect, SpreadMode, Stroke, Transform,
};

use crate::layout::{ComputedLayout, ComputedNode, LayoutRect};
use crate::node::NodeKind;
use crate::paint::WayflexPainter;
use crate::style::{ShadowLevel, SurfaceMaterial, TextAlign};
use crate::theme::{Rgba, ThemeTokens};

/// Error returned by [`TinySkiaPainter`].
#[derive(Debug, Error)]
pub enum PaintError {
    #[error("failed to allocate {0}x{1} pixmap")]
    Allocation(u32, u32),
}

/// CPU/HiDPI vector painter supporting Frutiger Aero glass, bevels, Metro flat surfaces,
/// SVG icon caching (`resvg`), clipped overflow containers, and `cosmic-text` typography.
pub struct TinySkiaPainter {
    font_system: FontSystem,
    swash_cache: SwashCache,
    svg_cache: HashMap<(u64, u32), Pixmap>,
}

impl Default for TinySkiaPainter {
    fn default() -> Self {
        Self::new()
    }
}

impl TinySkiaPainter {
    /// Creates a new [`TinySkiaPainter`] with system font discovery and an empty SVG cache.
    #[must_use]
    pub fn new() -> Self {
        Self {
            font_system: FontSystem::new(),
            swash_cache: SwashCache::new(),
            svg_cache: HashMap::new(),
        }
    }

    fn paint_node(
        &mut self,
        dst: &mut Pixmap,
        node: &ComputedNode,
        tokens: &ThemeTokens,
        scale: f32,
    ) {
        if node.style.hidden || node.style.opacity <= 0.001 {
            return;
        }
        if node.rect.width <= 0.0 || node.rect.height <= 0.0 {
            return;
        }

        let clip_mask = node
            .clip_rect
            .and_then(|cr| build_clip_mask(dst.width(), dst.height(), cr, scale));

        let x = node.rect.x * scale;
        let y = node.rect.y * scale;
        let w = node.rect.width * scale;
        let h = node.rect.height * scale;
        let raw_r = node.style.corner_radius * scale * tokens.radius_scale;
        let r = if tokens.flat_mode {
            0.0
        } else {
            raw_r.min(w * 0.5).min(h * 0.5).max(0.0)
        };
        let op = node.style.opacity.clamp(0.0, 1.0);

        // 1. Elevation soft shadow (skipped in Metro flat mode)
        if !tokens.flat_mode && node.style.shadow != ShadowLevel::None {
            draw_soft_shadow(
                dst,
                x,
                y,
                w,
                h,
                r,
                node.style.shadow,
                tokens.shadow.with_alpha(op),
                scale,
                clip_mask.as_ref(),
            );
        }

        // 2. Surface fill & material
        match node.style.material {
            SurfaceMaterial::Solid => {
                if let Some(bg_ref) = node.style.background {
                    let bg = bg_ref.resolve(tokens).with_alpha(op);
                    if bg.a > 0 {
                        fill_rounded_solid(dst, x, y, w, h, r, bg, clip_mask.as_ref());
                    }
                }
            }
            SurfaceMaterial::Glass => {
                let top = node
                    .style
                    .background
                    .map(|c| c.resolve(tokens))
                    .unwrap_or(tokens.glass_top)
                    .with_alpha(op);
                let bot = node
                    .style
                    .background
                    .map(|c| c.resolve(tokens).blend(tokens.glass_bottom, 0.35))
                    .unwrap_or(tokens.glass_bottom)
                    .with_alpha(op);
                draw_glass_surface(
                    dst,
                    x,
                    y,
                    w,
                    h,
                    r,
                    top,
                    bot,
                    tokens.highlight.with_alpha(op),
                    tokens.flat_mode,
                    scale,
                    clip_mask.as_ref(),
                );
            }
            SurfaceMaterial::GlassDark => {
                let top = tokens.glass_dark_top.with_alpha(op);
                let bot = tokens.glass_dark_bottom.with_alpha(op);
                draw_glass_surface(
                    dst,
                    x,
                    y,
                    w,
                    h,
                    r,
                    top,
                    bot,
                    tokens.highlight.with_alpha(0.55 * op),
                    tokens.flat_mode,
                    scale,
                    clip_mask.as_ref(),
                );
            }
            SurfaceMaterial::Bevel => {
                let base = node
                    .style
                    .background
                    .map(|c| c.resolve(tokens))
                    .unwrap_or(tokens.panel)
                    .with_alpha(op);
                let top = base.blend(Rgba::WHITE, if tokens.flat_mode { 0.0 } else { 0.24 });
                let bot = base.blend(Rgba::BLACK, if tokens.flat_mode { 0.0 } else { 0.10 });
                draw_glass_surface(
                    dst,
                    x,
                    y,
                    w,
                    h,
                    r,
                    top,
                    bot,
                    tokens.highlight.with_alpha(0.75 * op),
                    tokens.flat_mode,
                    scale,
                    clip_mask.as_ref(),
                );
            }
            SurfaceMaterial::AeroGradient => {
                let top = tokens.accent_bright.with_alpha(op);
                let bot = tokens.accent.with_alpha(op);
                draw_glass_surface(
                    dst,
                    x,
                    y,
                    w,
                    h,
                    r,
                    top,
                    bot,
                    tokens.highlight.with_alpha(0.70 * op),
                    tokens.flat_mode,
                    scale,
                    clip_mask.as_ref(),
                );
            }
        }

        // 3. Borders (uniform rounded outline or individual edges)
        let bw = node.style.border_widths;
        let has_border = bw.top > 0.0 || bw.right > 0.0 || bw.bottom > 0.0 || bw.left > 0.0;
        if has_border {
            let border_rgba = node
                .style
                .border_color
                .map(|c| c.resolve(tokens))
                .unwrap_or(tokens.border)
                .with_alpha(op);
            let uniform = (bw.top - bw.right).abs() < 0.01
                && (bw.top - bw.bottom).abs() < 0.01
                && (bw.top - bw.left).abs() < 0.01;
            if uniform && bw.top > 0.0 {
                stroke_rounded_border(
                    dst,
                    x,
                    y,
                    w,
                    h,
                    r,
                    border_rgba,
                    (bw.top * scale).max(1.0),
                    clip_mask.as_ref(),
                );
            } else {
                if bw.top > 0.0 {
                    fill_rounded_solid(
                        dst,
                        x,
                        y,
                        w,
                        (bw.top * scale).max(1.0),
                        0.0,
                        border_rgba,
                        clip_mask.as_ref(),
                    );
                }
                if bw.bottom > 0.0 {
                    let th = (bw.bottom * scale).max(1.0);
                    fill_rounded_solid(
                        dst,
                        x,
                        y + h - th,
                        w,
                        th,
                        0.0,
                        border_rgba,
                        clip_mask.as_ref(),
                    );
                }
                if bw.left > 0.0 {
                    fill_rounded_solid(
                        dst,
                        x,
                        y,
                        (bw.left * scale).max(1.0),
                        h,
                        0.0,
                        border_rgba,
                        clip_mask.as_ref(),
                    );
                }
                if bw.right > 0.0 {
                    let tw = (bw.right * scale).max(1.0);
                    fill_rounded_solid(
                        dst,
                        x + w - tw,
                        y,
                        tw,
                        h,
                        0.0,
                        border_rgba,
                        clip_mask.as_ref(),
                    );
                }
            }
        }

        // 4. Leaf content (Text, SVG Icon, Progress Bar)
        match &node.kind {
            NodeKind::Text(content) => {
                self.paint_text(
                    dst,
                    content,
                    node,
                    tokens,
                    scale,
                    x,
                    y,
                    w,
                    h,
                    op,
                    node.clip_rect,
                );
            }
            NodeKind::SvgIcon { svg, .. } => {
                let target_px = w.min(h).round().max(4.0) as u32;
                if let Some(icon_pix) = self.rasterize_svg_cached(svg, target_px) {
                    let ix = (x + (w - icon_pix.width() as f32) * 0.5).round() as i32;
                    let iy = (y + (h - icon_pix.height() as f32) * 0.5).round() as i32;
                    dst.draw_pixmap(
                        ix,
                        iy,
                        icon_pix.as_ref(),
                        &PixmapPaint {
                            opacity: op,
                            ..PixmapPaint::default()
                        },
                        Transform::identity(),
                        clip_mask.as_ref(),
                    );
                }
            }
            NodeKind::Progress { value } => {
                let track = tokens.border.with_alpha(0.35 * op);
                fill_rounded_solid(dst, x, y, w, h, r, track, clip_mask.as_ref());
                let fill_w = (w * value.clamp(0.0, 1.0)).max(0.0);
                if fill_w > 0.5 {
                    let fill_top = tokens.accent_bright.with_alpha(op);
                    let fill_bot = tokens.accent.with_alpha(op);
                    draw_glass_surface(
                        dst,
                        x,
                        y,
                        fill_w,
                        h,
                        r,
                        fill_top,
                        fill_bot,
                        tokens.highlight.with_alpha(0.55 * op),
                        tokens.flat_mode,
                        scale,
                        clip_mask.as_ref(),
                    );
                }
            }
            NodeKind::Box | NodeKind::Spacer => {}
        }

        // 5. Children
        for child in &node.children {
            self.paint_node(dst, child, tokens, scale);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_text(
        &mut self,
        dst: &mut Pixmap,
        content: &str,
        node: &ComputedNode,
        tokens: &ThemeTokens,
        scale: f32,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        opacity: f32,
        clip_rect: Option<LayoutRect>,
    ) {
        if content.is_empty() || w <= 1.0 || h <= 1.0 {
            return;
        }
        let color = node
            .style
            .text_color
            .map(|c| c.resolve(tokens))
            .unwrap_or(tokens.text)
            .with_alpha(opacity);
        let font_px = (node.style.effective_font_size() * scale).max(6.0);
        let line_h = (font_px * 1.32).ceil();
        let is_mono = node.style.effective_font_mono();
        let is_bold = node.style.effective_font_bold();

        let family = if is_mono {
            Family::Name(&tokens.font_mono)
        } else {
            Family::Name(&tokens.font_ui)
        };
        let mut attrs = Attrs::new().family(family);
        if is_bold {
            attrs = attrs.weight(Weight::BOLD);
        }

        let metrics = Metrics::new(font_px, line_h);
        let rendered = if node.style.truncate {
            fit_text_with_ellipsis(&mut self.font_system, content, w, metrics, attrs)
        } else {
            content.to_string()
        };

        let mut buffer = Buffer::new(&mut self.font_system, metrics);
        buffer.set_wrap(&mut self.font_system, Wrap::None);
        buffer.set_size(&mut self.font_system, Some(w + 2.0), Some(h.max(line_h)));
        buffer.set_text(&mut self.font_system, &rendered, attrs, Shaping::Advanced);
        buffer.shape_until_scroll(&mut self.font_system, false);

        // Measure actual text run width for horizontal centering/right-align.
        let run_w = buffer
            .layout_runs()
            .next()
            .map(|r| r.line_w)
            .unwrap_or(0.0)
            .min(w);
        let offset_x = match node.style.effective_text_align() {
            TextAlign::Left => 0.0,
            TextAlign::Center => ((w - run_w) * 0.5).max(0.0),
            TextAlign::Right => (w - run_w).max(0.0),
        };
        let offset_y = ((h - line_h) * 0.5).max(0.0);

        let clip_phys = clip_rect.map(|cr| cr.to_physical_i32(scale));
        let box_right = (x + w).ceil() as i32;
        let box_bottom = (y + h).ceil() as i32;
        let dst_w = dst.width() as i32;
        let dst_h = dst.height() as i32;
        let pixels = dst.data_mut();

        for run in buffer.layout_runs() {
            for glyph in run.glyphs.iter() {
                let phys = glyph.physical((x + offset_x, y + offset_y + run.line_y), 1.0);
                let Some(image) = self
                    .swash_cache
                    .get_image(&mut self.font_system, phys.cache_key)
                else {
                    continue;
                };
                let gx = phys.x + image.placement.left;
                let gy = phys.y - image.placement.top;
                let iw = image.placement.width as i32;
                let ih = image.placement.height as i32;
                for row in 0..ih {
                    let py = gy + row;
                    if py < 0 || py >= dst_h || py >= box_bottom {
                        continue;
                    }
                    if let Some((_, cy, _, ch)) = clip_phys
                        && (py < cy || py >= cy + ch as i32)
                    {
                        continue;
                    }
                    for col in 0..iw {
                        let px = gx + col;
                        if px < 0 || px >= dst_w || px >= box_right {
                            continue;
                        }
                        if let Some((cx, _, cw, _)) = clip_phys
                            && (px < cx || px >= cx + cw as i32)
                        {
                            continue;
                        }
                        let alpha = match image.content {
                            cosmic_text::SwashContent::Mask => {
                                image.data[(row * iw + col) as usize]
                            }
                            cosmic_text::SwashContent::SubpixelMask => {
                                let idx = ((row * iw + col) * 4) as usize;
                                image.data[idx + 3]
                            }
                            cosmic_text::SwashContent::Color => {
                                let idx = ((row * iw + col) * 4) as usize;
                                image.data[idx + 3]
                            }
                        };
                        if alpha == 0 {
                            continue;
                        }
                        let eff_a = ((u32::from(alpha) * u32::from(color.a)) / 255) as u8;
                        blend_pixel_premul(
                            pixels,
                            dst_w as usize,
                            px as usize,
                            py as usize,
                            color.r,
                            color.g,
                            color.b,
                            eff_a,
                        );
                    }
                }
            }
        }
    }

    fn rasterize_svg_cached(&mut self, svg: &str, size_px: u32) -> Option<Pixmap> {
        let mut hasher = DefaultHasher::new();
        svg.hash(&mut hasher);
        let key = (hasher.finish(), size_px);
        if let Some(existing) = self.svg_cache.get(&key) {
            return Some(existing.clone());
        }
        let opt = resvg::usvg::Options::default();
        let tree = resvg::usvg::Tree::from_str(svg, &opt).ok()?;
        let mut pixmap = Pixmap::new(size_px, size_px)?;
        let sz = tree.size();
        let sx = size_px as f32 / sz.width().max(1.0);
        let sy = size_px as f32 / sz.height().max(1.0);
        let s = sx.min(sy);
        let tx = (size_px as f32 - sz.width() * s) * 0.5;
        let ty = (size_px as f32 - sz.height() * s) * 0.5;
        resvg::render(
            &tree,
            Transform::from_scale(s, s).post_translate(tx, ty),
            &mut pixmap.as_mut(),
        );
        self.svg_cache.insert(key, pixmap.clone());
        Some(pixmap)
    }
}

impl WayflexPainter for TinySkiaPainter {
    type Output = Pixmap;
    type Error = PaintError;

    fn paint(
        &mut self,
        layout: &ComputedLayout,
        tokens: &ThemeTokens,
    ) -> Result<Pixmap, PaintError> {
        let (pw, ph) = layout.physical_size();
        let mut dst = Pixmap::new(pw, ph).ok_or(PaintError::Allocation(pw, ph))?;
        self.paint_node(&mut dst, &layout.root, tokens, layout.scale_factor);
        Ok(dst)
    }
}

fn to_skia_color(c: Rgba) -> Color {
    Color::from_rgba8(c.r, c.g, c.b, c.a)
}

fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let rad = r.clamp(0.0, w.min(h) * 0.5);
    if rad <= 0.25 {
        return Some(PathBuilder::from_rect(Rect::from_xywh(x, y, w, h)?));
    }
    let mut pb = PathBuilder::new();
    pb.move_to(x + rad, y);
    pb.line_to(x + w - rad, y);
    pb.quad_to(x + w, y, x + w, y + rad);
    pb.line_to(x + w, y + h - rad);
    pb.quad_to(x + w, y + h, x + w - rad, y + h);
    pb.line_to(x + rad, y + h);
    pb.quad_to(x, y + h, x, y + h - rad);
    pb.line_to(x, y + rad);
    pb.quad_to(x, y, x + rad, y);
    pb.close();
    pb.finish()
}

fn build_clip_mask(w: u32, h: u32, clip: LayoutRect, scale: f32) -> Option<Mask> {
    let mut mask = Mask::new(w, h)?;
    let (cx, cy, cw, ch) = clip.to_physical_i32(scale);
    if cw == 0 || ch == 0 {
        return Some(mask);
    }
    if let Some(rect) = Rect::from_xywh(cx as f32, cy as f32, cw as f32, ch as f32) {
        let path = PathBuilder::from_rect(rect);
        mask.fill_path(&path, FillRule::Winding, false, Transform::identity());
    }
    Some(mask)
}

#[allow(clippy::too_many_arguments)]
fn fill_rounded_solid(
    dst: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    color: Rgba,
    mask: Option<&Mask>,
) {
    let Some(path) = rounded_rect_path(x, y, w, h, r) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(to_skia_color(color));
    paint.anti_alias = true;
    dst.fill_path(
        &path,
        &paint,
        FillRule::Winding,
        Transform::identity(),
        mask,
    );
}

#[allow(clippy::too_many_arguments)]
fn stroke_rounded_border(
    dst: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    color: Rgba,
    width: f32,
    mask: Option<&Mask>,
) {
    let inset = width * 0.5;
    let Some(path) = rounded_rect_path(
        x + inset,
        y + inset,
        (w - width).max(0.5),
        (h - width).max(0.5),
        (r - inset).max(0.0),
    ) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(to_skia_color(color));
    paint.anti_alias = true;
    let stroke = Stroke {
        width,
        ..Stroke::default()
    };
    dst.stroke_path(&path, &paint, &stroke, Transform::identity(), mask);
}

#[allow(clippy::too_many_arguments)]
fn draw_glass_surface(
    dst: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    top: Rgba,
    bot: Rgba,
    highlight: Rgba,
    flat_mode: bool,
    scale: f32,
    mask: Option<&Mask>,
) {
    let Some(path) = rounded_rect_path(x, y, w, h, r) else {
        return;
    };
    let mut paint = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    if flat_mode {
        paint.set_color(to_skia_color(top));
    } else if let Some(grad) = LinearGradient::new(
        SkPoint::from_xy(x, y),
        SkPoint::from_xy(x, y + h),
        vec![
            GradientStop::new(0.0, to_skia_color(top)),
            GradientStop::new(1.0, to_skia_color(bot)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        paint.shader = grad;
    } else {
        paint.set_color(to_skia_color(top));
    }
    dst.fill_path(
        &path,
        &paint,
        FillRule::Winding,
        Transform::identity(),
        mask,
    );

    if flat_mode {
        return;
    }

    // Upper translucent specular glass sheen (classic Frutiger Aero)
    let sheen_h = (h * 0.46).max(2.0);
    if let Some(sheen_path) = rounded_rect_path(
        x + scale,
        y + scale,
        (w - 2.0 * scale).max(1.0),
        sheen_h,
        (r - scale).max(0.0),
    ) {
        let mut sheen_paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        if let Some(grad) = LinearGradient::new(
            SkPoint::from_xy(x, y),
            SkPoint::from_xy(x, y + sheen_h),
            vec![
                GradientStop::new(0.0, to_skia_color(highlight.with_alpha(0.38))),
                GradientStop::new(1.0, to_skia_color(highlight.with_alpha(0.02))),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            sheen_paint.shader = grad;
            dst.fill_path(
                &sheen_path,
                &sheen_paint,
                FillRule::Winding,
                Transform::identity(),
                mask,
            );
        }
    }

    // Inner bright 1px glass rim
    stroke_rounded_border(
        dst,
        x + 0.5,
        y + 0.5,
        (w - 1.0).max(1.0),
        (h - 1.0).max(1.0),
        (r - 0.5).max(0.0),
        highlight.with_alpha(0.45),
        1.0,
        mask,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_soft_shadow(
    dst: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    level: ShadowLevel,
    shadow_color: Rgba,
    scale: f32,
    mask: Option<&Mask>,
) {
    let (layers, spread_step, dy) = match level {
        ShadowLevel::None => return,
        ShadowLevel::Sm => (3, 1.5 * scale, 2.0 * scale),
        ShadowLevel::Md => (5, 2.2 * scale, 4.0 * scale),
        ShadowLevel::Lg => (7, 2.8 * scale, 7.0 * scale),
    };
    for i in 1..=layers {
        let expand = i as f32 * spread_step;
        let frac = 1.0 - (i as f32 / (layers as f32 + 1.5));
        let col = shadow_color.with_alpha(0.24 * frac);
        fill_rounded_solid(
            dst,
            x - expand * 0.5,
            y + dy - expand * 0.25,
            w + expand,
            h + expand,
            r + expand * 0.5,
            col,
            mask,
        );
    }
}

fn measure_single_line_width(
    font_system: &mut FontSystem,
    text: &str,
    metrics: Metrics,
    attrs: Attrs<'_>,
) -> f32 {
    let mut buf = Buffer::new(font_system, metrics);
    buf.set_wrap(font_system, Wrap::None);
    buf.set_size(
        font_system,
        Some(100_000.0),
        Some(metrics.line_height * 2.0),
    );
    buf.set_text(font_system, text, attrs, Shaping::Advanced);
    buf.shape_until_scroll(font_system, false);
    buf.layout_runs().next().map(|r| r.line_w).unwrap_or(0.0)
}

fn fit_text_with_ellipsis(
    font_system: &mut FontSystem,
    text: &str,
    max_w_px: f32,
    metrics: Metrics,
    attrs: Attrs<'_>,
) -> String {
    if measure_single_line_width(font_system, text, metrics, attrs) <= max_w_px + 1.5 {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return String::new();
    }
    let mut lo = 0usize;
    let mut hi = chars.len();
    let mut best = "…".to_string();
    while lo < hi {
        let mid = lo + (hi - lo).div_ceil(2);
        let mut candidate: String = chars[..mid].iter().collect();
        candidate.push('…');
        if measure_single_line_width(font_system, &candidate, metrics, attrs) <= max_w_px {
            best = candidate;
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    best
}

#[allow(clippy::too_many_arguments)]
fn blend_pixel_premul(
    buf: &mut [u8],
    stride_px: usize,
    x: usize,
    y: usize,
    sr: u8,
    sg: u8,
    sb: u8,
    sa: u8,
) {
    let idx = (y * stride_px + x) * 4;
    if idx + 3 >= buf.len() {
        return;
    }
    let a = f32::from(sa) / 255.0;
    let inv = 1.0 - a;
    let sr_p = f32::from(sr) * a;
    let sg_p = f32::from(sg) * a;
    let sb_p = f32::from(sb) * a;
    let dr = f32::from(buf[idx]);
    let dg = f32::from(buf[idx + 1]);
    let db = f32::from(buf[idx + 2]);
    let da = f32::from(buf[idx + 3]);
    buf[idx] = (sr_p + dr * inv).round().clamp(0.0, 255.0) as u8;
    buf[idx + 1] = (sg_p + dg * inv).round().clamp(0.0, 255.0) as u8;
    buf[idx + 2] = (sb_p + db * inv).round().clamp(0.0, 255.0) as u8;
    buf[idx + 3] = (f32::from(sa) + da * inv).round().clamp(0.0, 255.0) as u8;
}
