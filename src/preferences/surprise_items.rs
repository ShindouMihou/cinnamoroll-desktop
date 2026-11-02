use super::layout::{Action, Page};
use crate::{command::Command, settings::Settings};

impl Page<'_, '_> {
    pub(super) fn surprise_items(&mut self, s: &Settings) {
        self.toggle(
            121.,
            "Leave little surprises",
            "Occasionally place an item nearby.",
            s.extras.surprise_items,
            Command::SurpriseItems,
        );
        self.divider(196.);
        self.section(220., "Time between discoveries");
        self.note(250., "A gentle interval, with a little randomness.");
        let minutes = s.extras.item_interval_minutes;
        self.painter
            .text("About every", 192., 296., 14., super::paint::INK);
        self.stepper(
            286.,
            &format!("{minutes} min"),
            (Command::AdjustItemInterval(-1), minutes > 1),
            (Command::AdjustItemInterval(1), minutes < 60),
        );
        self.divider(350.);
        self.toggle(
            373.,
            "Remember favorite toys",
            "Toy choices only, saved on this device.",
            s.extras.favorites.enabled,
            Command::RememberFavorites,
        );
        self.button(
            [192., 449., 160., 28.],
            "Reset toy preferences",
            Action::Command(Command::ResetFavorites),
            false,
            s.extras.favorites.has_preferences(),
        );
        self.note(491., "Surprises wait during study, naps, and play.");
        self.button(
            [192., 112. + 397., 130., 24.],
            "Back to Playroom",
            Action::Tab(2),
            false,
            true,
        );
    }
}
