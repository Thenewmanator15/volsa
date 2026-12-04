//! The legend of the planes' colours: the bar and its values, in the corner of each panel
//! while the scan is shown in anything but plain grey.

use egui::{Rect, Ui, vec2};

use super::super::legend::legend;
use super::super::pen::{self, Pen};
use crate::state::AppState;

/// How far above the bottom of a panel its legend ends: clear of the scale bar and its label
/// in the corner beneath.
const ABOVE_THE_SCALE: f32 = 26.0;

/// Draw the legend of the scene's scan in the bottom right corner of the panel at `cell`,
/// above its scale bar, the bar's colours on the device the panel is drawn with, where there is
/// one. Says where it stands; `None`, with nothing drawn, for a scan in plain grey.
pub(super) fn show(
    ui: &Ui,
    cell: Rect,
    state: &AppState,
    on_device: Option<super::OnDevice<'_>>,
) -> Option<Rect> {
    let gpu = on_device.map(|(gpu, (_, render))| (gpu.bar(), render));
    let series = state.scene.series.as_ref()?;
    let info = &state.series(series)?.info;
    let unit = crate::susceptibility::unit(state, series, info);
    let legend = legend(state.colour_of_scene(), super::window(state), &unit)?;
    let pen = Pen::over(ui, cell);
    let corner = cell.shrink(pen::INSET).right_bottom() - vec2(0.0, ABOVE_THE_SCALE);
    Some(legend.draw(&pen, corner, gpu))
}

#[cfg(test)]
mod tests {
    use egui::{Rect, pos2, vec2};

    use super::show;
    use crate::action::Action;
    use crate::colours::{ColourAction, ColourMap};
    use crate::reducer::reduce;
    use crate::testing::thick_scan_ready;
    use crate::ui::hand::Hand;

    /// Shows CM-08.
    #[test]
    fn a_plane_in_colour_has_its_legend_in_the_corner_above_the_scale_bar_and_grey_has_none() {
        let mut state = thick_scan_ready();
        let wl = volsa_core::WindowLevel::new(300.0, 200.0);
        reduce(&mut state, Action::SetWindow { viewport: 0, wl });
        let cell = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 300.0));
        let hand = Hand::new(400.0, 300.0);
        let drawn = |state: &crate::state::AppState| {
            let mut stands = None;
            let seen = hand.settle(&mut |ui| stands = show(ui, cell, state, None));
            (seen, stands)
        };
        let (grey, none) = drawn(&state);
        assert!(none.is_none() && grey.words.is_empty(), "{:?}", grey.words);
        let viewport = 0;
        let map = ColourMap::Warm;
        reduce(
            &mut state,
            Action::Colour(ColourAction::Map { viewport, map }),
        );
        let (seen, stands) = drawn(&state);
        let stands = stands.expect("in colour");
        // The planes are shown through the active viewport's window: its ends are the bar's.
        for words in ["200", "400", "Warm"] {
            let at = seen.ink_bounds(words);
            let at = at.unwrap_or_else(|| panic!("{words:?}: {:?}", seen.words));
            assert!(stands.expand(2.0).contains_rect(at), "{words:?} at {at:?}");
        }
        assert!(cell.contains_rect(stands));
        assert!(
            stands.bottom() <= 300.0 - 10.0 - 20.0,
            "above the scale bar"
        );
        assert!(stands.right() > 380.0, "in the right corner: {stands:?}");
    }
}
