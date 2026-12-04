//! A card of the rail while the patient's details are hidden: a scanned page, a radiotherapy
//! image or a dose shows an icon, never a small picture of itself.

use egui::{Color32, ColorImage, TextureOptions};
use volsa_core::SeriesInfo;

use super::tests::{Drawn, WIDE, card_at, export, pass_wide, series};
use super::*;
use crate::ui::seen;

/// Shows UI-13.
#[test]
fn pages_show_an_icon_not_a_thumbnail_while_details_are_off() {
    let page = series(1, "SC", "made-up page", 1);
    let scan = series(2, "MR", "made-up t1", 20);
    let mut state = export(vec![(
        "MADE-UP-1",
        "Made^Up",
        vec![page.clone(), scan.clone()],
    )]);
    let (ctx, mut rail) = (seen::context(1.0), RailState::default());
    rail.other_open = true;
    let picture = |name: &str| {
        let grey = ColorImage::filled([2, 2], Color32::GRAY);
        ctx.load_texture(name, grey, TextureOptions::default())
    };
    let mut thumbnails = Thumbnails::default();
    thumbnails.insert(page.id.clone(), picture("made-up page"));
    thumbnails.insert(scan.id.clone(), picture("made-up scan"));
    let ids = |drawn: &Drawn, info: &SeriesInfo| {
        let card = card_at(&drawn.seen, info);
        let on = drawn
            .seen
            .images
            .iter()
            .filter(|(_, at)| card.contains_rect(*at));
        on.map(|(texture, _)| *texture).collect::<Vec<_>>()
    };
    let drawn = pass_wide(&ctx, &state, &mut rail, &thumbnails, WIDE, Vec::new());
    assert_eq!(ids(&drawn, &page), [], "no picture of the page");
    assert_eq!(
        ids(&drawn, &scan),
        [thumbnails[&scan.id].id()],
        "the scan's own"
    );
    state.show_patient = true;
    let drawn = pass_wide(&ctx, &state, &mut rail, &thumbnails, WIDE, Vec::new());
    assert_eq!(
        ids(&drawn, &page),
        [thumbnails[&page.id].id()],
        "shown with the details"
    );
}

/// Shows UI-13.
#[test]
fn radiotherapy_images_and_doses_show_an_icon_too_while_details_are_off() {
    let image = series(1, "RTIMAGE", "made-up portal image", 1);
    let dose = series(2, "RTDOSE", "made-up dose", 1);
    let segmentation = series(3, "SEG", "made-up segmentation", 1);
    let mut state = export(vec![(
        "MADE-UP-1",
        "Made^Up",
        vec![image.clone(), dose.clone(), segmentation.clone()],
    )]);
    let (ctx, mut rail) = (seen::context(1.0), RailState::default());
    rail.other_open = true;
    let mut thumbnails = Thumbnails::default();
    for info in [&image, &dose, &segmentation] {
        let grey = ColorImage::filled([2, 2], Color32::GRAY);
        let texture = ctx.load_texture(&info.description, grey, TextureOptions::default());
        thumbnails.insert(info.id.clone(), texture);
    }
    let pictures = |drawn: &Drawn, info: &SeriesInfo| {
        let card = card_at(&drawn.seen, info);
        let images = drawn.seen.images.iter();
        images.filter(|(_, at)| card.contains_rect(*at)).count()
    };
    let drawn = pass_wide(&ctx, &state, &mut rail, &thumbnails, WIDE, Vec::new());
    assert_eq!(
        pictures(&drawn, &image),
        0,
        "a portal image may carry a name"
    );
    assert_eq!(pictures(&drawn, &dose), 0, "so may a dose");
    assert_eq!(
        pictures(&drawn, &segmentation),
        1,
        "a segmentation has none to carry"
    );
    state.show_patient = true;
    let drawn = pass_wide(&ctx, &state, &mut rail, &thumbnails, WIDE, Vec::new());
    assert_eq!(pictures(&drawn, &image), 1, "shown with the details");
    assert_eq!(pictures(&drawn, &dose), 1);
}
