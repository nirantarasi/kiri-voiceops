//! Rune Motion integration: analytic springs and curves for Kai Desktop.

pub use rune_motion::tokens as tokens;
pub use rune_motion::{Curve, Easing, Spring};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KaiMotion;

impl KaiMotion {
    /// Small controls answering a click: indicators, widths that lead, exits.
    pub const SNAP: Spring = tokens::SNAP;
    /// The default state change. Arrives and stops, no drama.
    pub const SETTLE: Spring = tokens::SETTLE;
    /// Layout moving out of the way: siblings sliding into a gap, containers resizing.
    pub const REFLOW: Spring = tokens::REFLOW;
    /// Big surfaces travelling: drawers, sheets, modals, pages.
    pub const GLIDE: Spring = tokens::GLIDE;
    /// A release with a little life in it. Presses and confirmations.
    pub const POP: Spring = tokens::POP;
    /// Pointer-tied: takes the edge off a jump without lagging.
    pub const INSTANT: Spring = tokens::INSTANT;
    /// CSS enter curve: 150ms cubic-bezier(.2, .8, .2, 1).
    pub const CSS_ENTER: Curve = tokens::CSS_ENTER;

    /// Calculate smooth percentage for container distribution meters.
    pub fn calculate_ratio(value: usize, total: usize) -> f32 {
        if total == 0 {
            0.0
        } else {
            (value as f32 / total as f32) * 100.0
        }
    }
}
