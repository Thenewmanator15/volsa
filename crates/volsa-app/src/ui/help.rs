//! The help, opened with `?`: short topics for people looking at their own scans, above the list
//! of every key and what the mouse does.

use egui::RichText;
use egui::scroll_area::ScrollAreaOutput;

use super::{commands, floating, scrolled, theme};

#[cfg(test)]
mod drawn_tests;
#[cfg(test)]
mod open_tests;
mod topics;
#[cfg(test)]
mod wording_compare_tests;
#[cfg(test)]
mod wording_sources;
#[cfg(test)]
mod wording_tests;

pub use topics::TOPICS;

/// The heading over the topics.
const TOPICS_HEADING: &str = "Topics";
/// The heading over the keys and what the mouse does.
const KEYS_HEADING: &str = "Keys and mouse";

/// Where the topic the help is to open at is kept until the window has drawn it.
const AT: &str = "volsa: the help topic to open at";

/// Do what asking for the help does: with no topic it opens the help, or shuts it if it is
/// open; with a topic it opens the help at that topic, whether it was open or not.
pub fn ask(ctx: &egui::Context, open: &mut bool, topic: Option<&'static str>) {
    match topic {
        None => *open = !*open,
        Some(topic) => {
            *open = true;
            ctx.data_mut(|data| data.insert_temp(egui::Id::new(AT), topic));
        }
    }
}

/// The topic the help is to open at, if one was asked for and is not yet drawn.
fn asked_for(ctx: &egui::Context) -> Option<&'static str> {
    ctx.data(|data| data.get_temp(egui::Id::new(AT)))
}

/// Forget the topic asked for: it is drawn, or the help was shut before it could be.
fn forget_the_topic(ctx: &egui::Context) {
    ctx.data_mut(|data| data.remove::<&'static str>(egui::Id::new(AT)));
}

/// What the mouse does over a viewport, for the same window.
pub const MOUSE: [(&str, &str); 17] = [
    ("Wheel", "Move through the slices"),
    ("Ctrl + wheel", "Zoom about the pointer"),
    ("Middle drag", "Move the picture"),
    (
        "Right drag",
        "Change the window: across for width, down for level",
    ),
    ("Double-click", "Fit the whole picture in the viewport"),
    (
        "Click or drag, on a slice",
        "Draw with the tool in hand, in the viewport chosen",
    ),
    (
        "Click or drag, in a plane view",
        "Move the position, or draw with the tool in hand",
    ),
    (
        "Click, in 3D",
        "Move the position to that surface, or measure with the tool in hand",
    ),
    ("Drag, in 3D", "Turn the scene"),
    ("Shift + drag, or middle drag, in 3D", "Move the scene"),
    ("Wheel, in 3D", "Zoom about the pointer"),
    ("Double-click, in 3D", "Put that point in the middle"),
    (
        "Click, on a labelled part",
        "Select it. Rest the pointer on a part for its name",
    ),
    (
        "Click Label this scan, in the Tools tab",
        "Label the scan with Volsa's own networks. The menu beside it chooses how",
    ),
    (
        "Click Stop, in the Tools tab",
        "Stop labelling the scan now. No labels are made",
    ),
    (
        "Drag, lining up by hand",
        "Move the scan on the right of the line",
    ),
    (
        "Shift + drag, lining up by hand",
        "Turn the scan on the right about where the drag began",
    ),
];

/// What the window's frame and title take of the height of the window it is shown in.
const AROUND: f32 = 64.0;
/// How wide the reference is, at most: room for each key beside what it does.
const WIDEST: f32 = 860.0;
/// Narrower than this, what each key does follows it on its line rather than in a column.
const BESIDE: f32 = 760.0;

/// The interface's own name for the window, which it keeps its place under.
pub(super) fn id() -> egui::Id {
    egui::Id::new("volsa: help")
}

/// Show the help while `open` is true; closing it sets `open` to false. The topics come first,
/// each closed until it is clicked, except the one asked for (see [`ask`]), which is opened and
/// brought into sight; then the keys and the mouse. In a window too small to hold it all, it
/// scrolls, with its bar in sight; in a narrow one, what each key does follows it. Gives what
/// egui said of its list, while it is shown.
pub fn show(ctx: &egui::Context, open: &mut bool) -> Option<ScrollAreaOutput<()>> {
    if !*open {
        // A topic asked for as the help was shut is not for the next time it is opened.
        forget_the_topic(ctx);
    }
    let at = asked_for(ctx);
    let room = floating::area(ctx).size();
    let wide = (room.x - AROUND).clamp(AROUND, WIDEST);
    let window = egui::Window::new("Help");
    let mut in_sight = false;
    let shown = floating::over(window, ctx)
        .id(id())
        .open(open)
        .collapsible(false)
        .auto_sized()
        .show(ctx, |ui| {
            ui.set_width(wide);
            // The bar is always drawn, so that a list cut short does not look whole.
            scrolled::solid_bars(ui);
            let most = (room.y - 2.0 * AROUND).max(AROUND);
            scrolled::up_and_down(most).show(ui, |ui| {
                in_sight = topics(ui, at);
                ui.add_space(8.0);
                ui.label(RichText::new(KEYS_HEADING).strong());
                if wide >= BESIDE {
                    side_by_side(ui);
                } else {
                    run_on(ui);
                }
            })
        });
    if in_sight {
        forget_the_topic(ctx);
    }
    shown.and_then(|window| window.inner)
}

/// The topics, each a heading that opens to its words. The topic `at` is opened, and brought
/// to the top of the list once the window has its size, which it learns in a pass of its own
/// that is not seen. Gives whether that was done.
fn topics(ui: &mut egui::Ui, at: Option<&str>) -> bool {
    let mut brought = false;
    ui.label(RichText::new(TOPICS_HEADING).strong());
    for topic in &TOPICS {
        let asked = at == Some(topic.id);
        let header = egui::CollapsingHeader::new(topic.title)
            .id_salt(("volsa: help topic", topic.id))
            .open(asked.then_some(true))
            .show(ui, |ui| {
                ui.add(egui::Label::new(topic.body).wrap());
            });
        if asked && !ui.is_sizing_pass() {
            let jump = egui::style::ScrollAnimation::none();
            header
                .header_response
                .scroll_to_me_animation(Some(egui::Align::TOP), jump);
            brought = true;
        }
    }
    brought
}

/// Every key Volsa answers to, from the list of actions, with what it does: each action that
/// has a key, in the list's order.
pub fn keys_listed() -> Vec<(&'static str, &'static str)> {
    let keyed = commands::all().iter();
    keyed
        .filter_map(|command| Some((command.key?.shown, command.name)))
        .collect()
}

/// What the reference lists, in order: the keys, then what the mouse does.
fn listed() -> impl Iterator<Item = (&'static str, &'static str)> {
    keys_listed().into_iter().chain(MOUSE)
}

/// A key or mouse action, as the reference names it.
fn key(ui: &egui::Ui, input: &str) -> RichText {
    let accent = theme::palette(ui.ctx()).accent;
    RichText::new(input).monospace().color(accent)
}

/// Each key with what it does beside it, in two columns.
fn side_by_side(ui: &mut egui::Ui) {
    egui::Grid::new("shortcuts")
        .num_columns(2)
        .spacing([24.0, 5.0])
        .show(ui, |ui| {
            for (input, does) in listed() {
                ui.label(key(ui, input));
                ui.add(egui::Label::new(does).wrap());
                ui.end_row();
            }
        });
}

/// Each key followed by what it does, on as many lines as that takes, for a narrow window.
fn run_on(ui: &mut egui::Ui) {
    let keys = egui::TextStyle::Monospace.resolve(ui.style());
    let words = egui::TextStyle::Body.resolve(ui.style());
    let colour = ui.visuals().text_color();
    for (input, does) in listed() {
        let mut line = egui::text::LayoutJob::default();
        let named = egui::TextFormat::simple(keys.clone(), theme::palette(ui.ctx()).accent);
        line.append(input, 0.0, named);
        line.append(does, 12.0, egui::TextFormat::simple(words.clone(), colour));
        ui.add(egui::Label::new(line).wrap());
    }
}

/// Every piece of text the reference draws, open in a window `width` by `height` points
/// large, after it has had a frame to lay itself out.
#[cfg(test)]
pub fn drawn_words(width: f32, height: f32) -> Vec<String> {
    fn words_of(shape: &egui::Shape, into: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => into.push(text.galley.text().to_owned()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| words_of(shape, into)),
            _ => {}
        }
    }
    let ctx = egui::Context::default();
    theme::apply(&ctx, theme::ThemeChoice::Dark);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, height));
    let mut words = Vec::new();
    for _ in 0..2 {
        let input = egui::RawInput {
            screen_rect: Some(screen),
            ..egui::RawInput::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let _ = show(ui.ctx(), &mut true);
        });
        // No renderer is behind this pass to take the font texture.
        output.textures_delta.clear();
        words.clear();
        for clipped in &output.shapes {
            words_of(&clipped.shape, &mut words);
        }
    }
    words
}

#[cfg(test)]
mod tests;
