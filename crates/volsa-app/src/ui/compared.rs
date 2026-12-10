//! The scan compared on the graphics card, kept from frame to frame by the window: handed over
//! a little in the frames the scan shown and the labels leave free, counted in the card's
//! ledger with everything else the card holds, and let go when no view compares.
//!
//! The ledger's one rule: the scan compared gives way before the scan shown, and the scan
//! shown never gives way.

use std::sync::{Arc, Weak};

use egui_wgpu::RenderState;
use volsa_core::{Grid, HeldVolume};
use volsa_render::{Answer, CardRoom, Ledger, OnCard, SecondOnCard, SecondVolume, UploadState};

use crate::action::Action;
use crate::compare::{CompareAction, Readiness};
use crate::session::Session;

/// The most bytes of the scan compared handed to the card in one frame. Handed over 16 MiB at a
/// time it made frames of 5 to 12 ms while the comparison began; at 2 MiB, writing a piece took
/// the window's thread 0.9 to 1.6 ms (1.5 ms by a probe) while the workers built the scan and
/// lined it up, which with the rest of a frame passed 2 ms. At 512 KiB it takes about 0.4 ms
/// (docs/measurements/2026-12-03-wipe.md, 10 December 2026). A scan of 26 MB takes 52 frames,
/// under a second at sixty a second, while it is lined up on the workers meanwhile.
pub const COMPARED_BYTES_A_FRAME: u64 = 512 << 10;

/// The scan compared as the window keeps it on the card.
#[derive(Default)]
pub struct Compared {
    second: SecondVolume,
    /// What of the scan compared the card was last given, so it is given once.
    given: Weak<HeldVolume>,
    ledger: Ledger,
    /// Whether the workers have been told the room for the scan compared, and what was told.
    told: bool,
    room_told: Option<u64>,
}

/// What the card holds besides the scan compared, in bytes.
#[derive(Debug, Clone, Copy, Default)]
pub struct Besides {
    /// The scan shown, whole or on its way.
    pub shown: u64,
    /// The labels open.
    pub labels: u64,
    /// The curve through the scan shown, for planes drawn smooth.
    pub curve: u64,
}

impl Compared {
    /// Nothing on a card that holds at most `room` bytes for the window, where that is known.
    pub fn on(room: Option<u64>) -> Self {
        Self {
            ledger: Ledger::of(room),
            ..Self::default()
        }
    }

    /// The scan compared, once the whole of it is on the card.
    pub fn on_card(&self) -> Option<&SecondOnCard> {
        self.second.on_card()
    }

    /// Note what the card holds besides the scan compared. When the scan shown needs room
    /// that only the scan compared can give, the scan compared is let go of first, and what
    /// to say of it is given.
    pub fn note(&mut self, besides: Besides) -> Option<Action> {
        let gives_way = self.ledger.ask(OnCard::Shown, besides.shown) == Answer::WithoutCompared
            || self.ledger.ask(OnCard::Labels, besides.labels) == Answer::WithoutCompared;
        self.ledger.set(OnCard::Shown, besides.shown);
        self.ledger.set(OnCard::Labels, besides.labels);
        self.ledger.set(OnCard::Curve, besides.curve);
        if gives_way && self.second.bytes() > 0 {
            self.second.clear();
            self.ledger.set(OnCard::Compared, 0);
            return Some(Action::Compare(CompareAction::NoRoom));
        }
        None
    }

    /// Keep on the card the scan the state compares, once a worker has it ready: begun when
    /// the ledger has room for it, and handed over a little in a frame that is `free` of the
    /// scan shown's and the labels' bytes. With no comparison, it is let go of. What to say
    /// when the card has no room for it.
    pub fn keep(
        &mut self,
        render: Option<&RenderState>,
        session: &Session,
        (room, free): (CardRoom, bool),
        ctx: &egui::Context,
    ) -> Option<Action> {
        let for_compared = self.ledger.room_for_compared();
        if !self.told || self.room_told != for_compared {
            session.workers().set_room_for_compared(for_compared);
            (self.told, self.room_told) = (true, for_compared);
        }
        let render = render?;
        let wanted = session.state().compared().and_then(|(_, comparing)| {
            matches!(comparing.ready, Readiness::Ready { .. }).then(|| comparing.with.clone())
        });
        let Some((held, _)) = wanted.and_then(|series| session.second_for_card(&series)) else {
            self.let_go();
            return None;
        };
        if !Weak::ptr_eq(&self.given, &Arc::downgrade(&held)) {
            self.let_go();
            self.given = Arc::downgrade(&held);
            let bytes = held.dims().into_iter().map(u64::from).product::<u64>() * 2;
            if self.ledger.ask(OnCard::Compared, bytes) != Answer::Fits
                || self.second.start(&render.device, held, &room).is_err()
            {
                return Some(Action::Compare(CompareAction::NoRoom));
            }
        }
        let said = if free && self.second.is_uploading() {
            self.hand_over(render, ctx)
        } else {
            None
        };
        self.ledger.set(OnCard::Compared, self.second.bytes());
        said
    }

    /// Hand the card one frame's bytes of the scan compared.
    fn hand_over(&mut self, render: &RenderState, ctx: &egui::Context) -> Option<Action> {
        let (device, queue) = (&render.device, &render.queue);
        let handed = crate::stopwatch::handing(|| {
            self.second
                .continue_upload(device, queue, COMPARED_BYTES_A_FRAME)
        });
        match handed {
            UploadState::Going { .. } | UploadState::Done => {
                ctx.request_repaint();
                None
            }
            UploadState::Failed(_) => Some(Action::Compare(CompareAction::NoRoom)),
            UploadState::Idle => None,
        }
    }

    /// Let go of the scan compared on the card.
    fn let_go(&mut self) {
        if self.second.bytes() > 0 || self.given.strong_count() > 0 {
            self.second.clear();
            self.given = Weak::new();
            self.ledger.set(OnCard::Compared, 0);
        }
    }
}

/// Note in the card's ledger what the card holds, and keep the scan compared on it: its bytes
/// are handed over only in a frame that the scan shown (`volume_first`) and the labels leave
/// free.
pub(super) fn keep(
    compared: &mut Compared,
    (session, labels, scene): (&Session, &super::labels::Held, &super::scene::SceneView),
    (render, volume_first): (Option<&RenderState>, bool),
    ctx: &egui::Context,
    actions: &mut Vec<Action>,
) {
    let state = session.state();
    let shown = state.scene.series.as_ref();
    let card = shown.and_then(|series| session.for_card(series));
    let shown = card.map_or(0, |(held, _)| bytes_of(&held));
    let besides = Besides {
        shown,
        labels: labels
            .on_device()
            .map_or(0, volsa_render::LabelsOnDevice::card_bytes),
        curve: if state.planes.smooth { shown } else { 0 },
    };
    actions.extend(compared.note(besides));
    let free = !volume_first && !labels.is_coming();
    let room = scene.card_room();
    let said = compared.keep(render, session, (room, free), ctx);
    actions.extend(said);
}

/// The bytes the card holds of a volume: two a voxel.
fn bytes_of(held: &HeldVolume) -> u64 {
    held.dims().into_iter().map(u64::from).product::<u64>() * 2
}

#[cfg(test)]
mod tests {
    /// Shows WP-09.
    #[test]
    fn the_scan_compared_goes_to_the_card_half_a_mebibyte_a_frame_at_most() {
        // Measured on 10 December 2026: writing 2 MiB took the window's thread 1.5 ms while
        // the workers built and lined up, and 512 KiB 0.4 ms (docs/measurements/2026-12-03-wipe.md).
        const { assert!(super::COMPARED_BYTES_A_FRAME <= 512 << 10) };
        // Whole slices of a 256 x 256 scan of two bytes a voxel: four a frame.
        assert_eq!(super::COMPARED_BYTES_A_FRAME % (256 * 256 * 2), 0);
    }
}
