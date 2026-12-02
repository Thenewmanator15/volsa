//! How long the graphics device takes over a piece of work, found without the thread that
//! hands the work over ever waiting for it. A device does its work some time after it is
//! handed over. Where it can, the device itself stamps the time at the start and at the end
//! of the pass, and the two stamps are read back a frame or two later. Where it cannot, the
//! work is handed over when the device has nothing else in hand, and the time is taken from
//! then until the device says it is done, as that is heard.

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

use egui_wgpu::wgpu;

use crate::lost;

/// The bytes of the two stamps of a pass: its start and its end.
const STAMPS_BYTES: wgpu::BufferAddress = 2 * wgpu::QUERY_SIZE as wgpu::BufferAddress;

/// Where the device stamps the start and end of a pass, and where the stamps are read.
struct Stamps {
    set: wgpu::QuerySet,
    /// The stamps as the device writes them out, and a copy that can be read from here.
    resolved: wgpu::Buffer,
    read: wgpu::Buffer,
    /// How many nanoseconds one tick of a stamp is.
    ns_a_tick: f32,
}

/// A piece of work whose time has not come yet.
enum Waiting {
    /// Stamped by the device: said true when the stamps can be read, false if they cannot.
    Stamped(Receiver<bool>),
    /// Timed by the clock: said, when the device is heard to have done it, how long since
    /// it was handed over.
    Clocked(Receiver<Duration>),
}

/// Times pieces of work on a graphics device, one at a time, without waiting for any.
pub struct CardTimer {
    /// `None` on a device that does not stamp its passes.
    stamps: Option<Stamps>,
    waiting: Option<Waiting>,
}

impl CardTimer {
    /// A timer for work on `device`: by the device's own stamps where it has them
    /// ([`wgpu::Features::TIMESTAMP_QUERY`]), otherwise by the clock.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let stamped = device.features().contains(wgpu::Features::TIMESTAMP_QUERY);
        Self {
            stamps: stamped.then(|| Stamps::on(device, queue)),
            waiting: None,
        }
    }

    /// A timer that goes by the clock even on a device that stamps its passes.
    #[cfg(test)]
    pub(crate) fn by_the_clock() -> Self {
        Self {
            stamps: None,
            waiting: None,
        }
    }

    /// Whether a piece of work is being timed and its time has not been taken yet.
    pub fn is_waiting(&self) -> bool {
        self.waiting.is_some()
    }

    /// What the render pass of the work about to be timed is to be given as its
    /// `timestamp_writes`, so that the device stamps its start and end. `None` on a device
    /// that does not, and while another piece of work is being timed.
    pub fn pass_stamps(&self) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        let stamps = self.stamps.as_ref().filter(|_| self.waiting.is_none())?;
        Some(wgpu::RenderPassTimestampWrites {
            query_set: &stamps.set,
            beginning_of_pass_write_index: Some(0),
            end_of_pass_write_index: Some(1),
        })
    }

    /// Hand the device a piece of work, to be timed, and come straight back. Its pass must
    /// have been given [`CardTimer::pass_stamps`] where that gave any. Whether it is being
    /// timed: not while another piece is, and not, going by the clock, when the device had
    /// other work in hand, which the time would be charged with too. The work is handed
    /// over all the same.
    pub fn submit(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        work: wgpu::CommandEncoder,
    ) -> bool {
        if self.waiting.is_some() {
            queue.submit([work.finish()]);
            return false;
        }
        if let Some(stamps) = &self.stamps {
            self.waiting = Some(Waiting::Stamped(stamps.hand_over(queue, work)));
            return true;
        }
        let idle =
            lost::poll(device, wgpu::PollType::Poll).is_some_and(|status| status.is_queue_empty());
        let hand_over = || {
            queue.submit([work.finish()]);
        };
        let hear = |said: Box<dyn FnOnce() + Send>| queue.on_submitted_work_done(said);
        self.waiting = clocked_if(idle, hand_over, hear).map(Waiting::Clocked);
        self.waiting.is_some()
    }

    /// How long the piece of work being timed took, if that is known by now: asking never
    /// waits for the device. The time is given once. A piece whose time cannot be told (its
    /// stamps could not be read, or the device stopped answering) is given up without one.
    pub fn took(&mut self, device: &wgpu::Device) -> Option<Duration> {
        self.waiting.as_ref()?;
        // What the device has finished is heard of here; it is not waited for.
        if lost::poll(device, wgpu::PollType::Poll).is_none() {
            self.waiting = None;
            return None;
        }
        let took = match self.waiting.as_ref()? {
            Waiting::Stamped(readable) => match heard_from(readable) {
                Heard::NotYet => return None,
                Heard::Said(true) => self.stamps.as_ref().and_then(Stamps::read),
                Heard::Said(false) | Heard::Never => None,
            },
            Waiting::Clocked(done) => match heard_from(done) {
                Heard::NotYet => return None,
                Heard::Said(took) => Some(took),
                Heard::Never => None,
            },
        };
        self.waiting = None;
        took
    }
}

/// What has been heard from the device of a piece of work.
#[derive(Debug, PartialEq, Eq)]
enum Heard<T> {
    /// Nothing yet.
    NotYet,
    /// What it said.
    Said(T),
    /// Nothing, and nothing will be: what was to say it is gone.
    Never,
}

/// What a callback has said, if it has: asking never waits.
fn heard_from<T>(said: &Receiver<T>) -> Heard<T> {
    match said.try_recv() {
        Ok(said) => Heard::Said(said),
        Err(TryRecvError::Empty) => Heard::NotYet,
        Err(TryRecvError::Disconnected) => Heard::Never,
    }
}

/// Hand a piece of work over, and time it by the clock only if the device was `idle`: then
/// `hear` is given what to call when the device has done it, which says how long that was
/// after the handing over began. Nothing here waits.
fn clocked_if(
    idle: bool,
    hand_over: impl FnOnce(),
    hear: impl FnOnce(Box<dyn FnOnce() + Send>),
) -> Option<Receiver<Duration>> {
    let started = Instant::now();
    hand_over();
    if !idle {
        return None;
    }
    let (say, done) = channel();
    hear(Box::new(move || {
        // Nobody listening is no reason to stop: the scene has moved on.
        let _ = say.send(started.elapsed());
    }));
    Some(done)
}

impl Stamps {
    /// Somewhere for `device` to stamp one pass at a time.
    fn on(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let set = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("volsa pass stamps"),
            ty: wgpu::QueryType::Timestamp,
            count: 2,
        });
        let buffer = |label, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: STAMPS_BYTES,
                usage,
                mapped_at_creation: false,
            })
        };
        let resolve = wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC;
        let read = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ;
        Self {
            set,
            resolved: buffer("volsa pass stamps, written out", resolve),
            read: buffer("volsa pass stamps, read", read),
            ns_a_tick: queue.get_timestamp_period(),
        }
    }

    /// Hand over `work`, whose pass was stamped, with the stamps written out after it and
    /// copied to where they can be read. What is given says, some time later, whether they
    /// can be.
    fn hand_over(&self, queue: &wgpu::Queue, mut work: wgpu::CommandEncoder) -> Receiver<bool> {
        work.resolve_query_set(&self.set, 0..2, &self.resolved, 0);
        work.copy_buffer_to_buffer(&self.resolved, 0, &self.read, 0, STAMPS_BYTES);
        queue.submit([work.finish()]);
        let (say, readable) = channel();
        self.read.map_async(wgpu::MapMode::Read, .., move |mapped| {
            let _ = say.send(mapped.is_ok());
        });
        readable
    }

    /// The time between the two stamps, now that they can be read, and let them go for the
    /// next pass. `None` when they cannot be read after all, or say nothing: an end before
    /// its start.
    fn read(&self) -> Option<Duration> {
        let ticks = self.read.get_mapped_range(..).ok().and_then(|bytes| {
            let (stamps, _) = bytes.as_chunks::<8>();
            let [start, end] =
                [stamps.first()?, stamps.get(1)?].map(|stamp| u64::from_le_bytes(*stamp));
            end.checked_sub(start)
        });
        self.read.unmap();
        Some(as_time(ticks?, self.ns_a_tick))
    }
}

/// So many ticks of a device's stamps as a time, a tick being `ns_a_tick` nanoseconds.
fn as_time(ticks: u64, ns_a_tick: f32) -> Duration {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a picture takes far fewer than 2^53 ticks"
    )]
    let nanoseconds = ticks as f64 * f64::from(ns_a_tick);
    Duration::try_from_secs_f64(nanoseconds / 1e9).unwrap_or(Duration::ZERO)
}

#[cfg(test)]
mod tests;
