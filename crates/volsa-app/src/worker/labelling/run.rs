//! A run of labelling carried out once it has its turn: the scan's sizes checked, the places
//! it fits found, and each place tried in turn until one gives a result or the last fails.

use volsa_core::{Grid, Volume};
use volsa_models::{Device, Model, Room, RunError, Rung, rungs};
use volsa_segment::{LabelError, Sizes, fits, label, sizes};

use super::{
    Job, NO_MODEL, NO_VOLUME, OnRung, does_not_fit, logged_words, passed_over, place, room_of,
};
use crate::worker::Shared;

impl Shared {
    /// Carry out a run once it has its turn: the sizes of the scan, where it fits, and each
    /// place in turn. A run stopped before it has its turn gives up, and says nothing.
    pub(super) fn carry_out(&self, job: &Job) {
        // A network that was running on a card finishes what it was handed before the turn is
        // given back.
        let Some(_turn) = self.labelling.turn(&job.stop) else {
            return;
        };
        if !self.current(job) {
            return;
        }
        let (Some(held), Some(model)) = (&job.volume, &job.model) else {
            let why = if job.volume.is_none() {
                NO_VOLUME
            } else {
                NO_MODEL
            };
            return self.fail(job, why);
        };
        // Too thin or too large is known from the scan's sizes alone, and is said before the
        // copy below is made: a scan too large to label is the one whose copy is largest.
        let whole = job.slices == (0..held.dims()[2]);
        if let Some(why) = fits(held.as_ref()).err().filter(|_| whole) {
            return self.fail(job, &why.to_string());
        }
        // The networks are given 32-bit values of the slices they ask for: made here, for the
        // run only.
        let Some(volume) = held.to_volume(job.slices.clone()) else {
            return self.fail(job, NO_VOLUME);
        };
        let volume = &volume;
        let sizes = match sizes(volume) {
            Ok(sizes) => sizes,
            Err(why) => return self.fail(job, &why.to_string()),
        };
        let labeller = self.labelling.labeller.as_ref();
        let room = room_of(labeller, job.drawing_on.as_deref(), job.held);
        let rungs = rungs(sizes.whole, sizes.head, job.wanted, &room, job.runs_on);
        if rungs.is_empty() {
            return self.fail(job, &does_not_fit(sizes, job.wanted, &room, job.runs_on));
        }
        self.climb(job, volume, sizes, model, &room, rungs);
    }

    /// Try each rung in turn. A card without room, or that stops answering, gives way to the
    /// next rung, and a card that stopped answering is not tried again. Anything else ends
    /// the run, and so does the last rung's failure. A result that no card gave way to says
    /// so if a card was passed over as the run began because programs held most of it.
    fn climb(
        &self,
        job: &Job,
        volume: &Volume,
        sizes: Sizes,
        model: &Model,
        room: &Room,
        rungs: Vec<Rung>,
    ) {
        let opener = self.labelling.labeller.as_ref();
        let (mut gave_way, mut cards_gone, mut why_last) = (None, Vec::new(), RunError::NoRoom);
        for rung in rungs {
            if !self.current(job) {
                return;
            }
            if cards_gone.contains(&rung.device) {
                continue;
            }
            let mut networks = OnRung {
                labeller: opener,
                model,
                rung,
                stop: &job.stop,
            };
            let mut said = |stage| self.stage(job, stage);
            let (cut, lists) = (rung.cut, &model.lists);
            let outcome = label(volume, cut, lists, job.wanted, &mut networks, &mut said);
            let why = match outcome {
                Ok(mut result) => {
                    if gave_way.is_none() {
                        let full = passed_over(job.runs_on, rung, sizes, job.wanted, room);
                        result.notes.extend(full);
                    }
                    return self.done(job, model, room, rung, result, gave_way);
                }
                Err(LabelError::Run(why @ (RunError::NoRoom | RunError::DeviceLost))) => why,
                Err(LabelError::Run(RunError::Stopped)) => return,
                Err(LabelError::Run(RunError::Failed(words))) => {
                    let words = logged_words(&words, model);
                    tracing::warn!("a network of the labelling model could not be run: {words}");
                    let device = place(rung.device, room);
                    return self.fail(job, &format!("The model could not be run on {device}."));
                }
                Err(other) => return self.fail(job, &other.to_string()),
            };
            if let Device::Card(_) = rung.device {
                let lost = why == RunError::DeviceLost;
                cards_gone.extend(lost.then_some(rung.device));
                gave_way = Some((rung.device, lost));
            }
            why_last = why;
        }
        self.fail(job, &why_last.to_string());
    }
}
