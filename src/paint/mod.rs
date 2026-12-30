//! Pluggable painting abstraction (`WayflexPainter`) and built-in `tiny-skia` backend.

use crate::layout::ComputedLayout;
use crate::theme::ThemeTokens;

#[cfg(feature = "skia")]
pub mod skia;

#[cfg(feature = "skia")]
pub use skia::{PaintError, TinySkiaPainter};

/// Backend-agnostic painter that converts a [`ComputedLayout`] + [`ThemeTokens`] into rendered output.
pub trait WayflexPainter {
    type Output;
    type Error;

    /// Paints `layout` using `tokens`.
    fn paint(
        &mut self,
        layout: &ComputedLayout,
        tokens: &ThemeTokens,
    ) -> Result<Self::Output, Self::Error>;
}
