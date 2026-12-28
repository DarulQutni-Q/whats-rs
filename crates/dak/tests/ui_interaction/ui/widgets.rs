// Shim for production ui/widgets.rs. `prod` sees this module as `super`, so it
// re-exports the two items widgets.rs imports from `super` in the real tree.
pub use super::{Element, Message, SEEK};

// `widgets::prod` is one module level deeper than production `widgets`, so its
// `super::theme::Palette` resolves to this tiny facade over `ui::theme`.
mod theme {
    pub use super::super::theme::*;
}

#[path = "../../../src/ui/widgets.rs"]
mod prod;

pub use prod::*;
