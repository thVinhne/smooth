//! What the widgets on the desktop show. Not in the original: see `CUSTOM.md`.

use super::home;
use crate::state::{DeskWidget, State};
use crate::ui::{Ctx, Ui};

/// Size in units of the interface.
pub fn size(st: &State, ctx: Ctx, k: DeskWidget) -> (f32, f32) {
    match k {
        DeskWidget::Calendar => home::month_size(st, ctx),
        DeskWidget::Music => home::desk_music_size(),
    }
}
pub fn draw(ui: &mut Ui, k: DeskWidget) {
    match k {
        DeskWidget::Calendar => home::desk_month(ui),
        DeskWidget::Music => home::desk_music(ui),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Act, Tab, What};
    use crate::ui::tests::{screen, state, Easel};

    #[test]
    fn the_calendar_has_no_field_to_type_in_but_a_way_to_one() {
        let (easel, st, ctx) = (Easel::new(), state(), screen(1080.0));
        let out = easel.draw(&st, ctx, size(&st, ctx, DeskWidget::Calendar), |ui| draw(ui, DeskWidget::Calendar));
        assert!(!out.spots.iter().any(|s| matches!(s.act, Act::Field(_) | Act::Submit(_))));
        assert!(out.spots.iter().any(|s| matches!(s.act, Act::Open(What::Calendar))));
    }
    #[test]
    fn the_music_card_is_there_without_a_song_and_does_not_grow_for_lyrics() {
        let (easel, mut st, ctx) = (Easel::new(), state(), screen(1080.0));
        let quiet = size(&st, ctx, DeskWidget::Music);
        let out = easel.draw(&st, ctx, quiet, |ui| draw(ui, DeskWidget::Music));
        assert!(out.spots.is_empty(), "nothing to press");
        st.tab = Tab::Lyrics;
        assert_eq!(size(&st, ctx, DeskWidget::Music), quiet);
    }
}
