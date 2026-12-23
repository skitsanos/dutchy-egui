// The Showcase always bundles the Dutchy fonts, so only the shape helpers are
// shared with the library tests.
#[path = "../../../../tests/common/galleys.rs"]
mod galleys;

pub use dutchy_egui::install;
#[allow(unused_imports)]
pub use galleys::galleys;
