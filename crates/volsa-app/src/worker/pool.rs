//! The threads background work runs on.

use volsa_dicom::READING_STACK_BYTES;

/// How many cores building a volume leaves to the rest: the window's thread, and the slice a
/// viewport asks for while the volume builds, which would otherwise wait for a core.
const LEFT_BESIDE_A_BUILD: usize = 2;

/// A pool of threads named `{name}-0`, `{name}-1` and so on, one for each core, each with the
/// stack a reader of DICOM files is given; `None` when the system would not make them.
///
/// Every file is read on these threads, never on the window's: its stack is smaller still,
/// and a thread that runs out of stack stops the whole program.
pub(super) fn reading(name: &'static str) -> Option<rayon::ThreadPool> {
    of(name, 0)
}

/// A pool as [`reading`] makes, for building volumes: as many threads as there are cores
/// less [`LEFT_BESIDE_A_BUILD`], and one at least.
pub(super) fn building(name: &'static str) -> Option<rayon::ThreadPool> {
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    of(name, cores.saturating_sub(LEFT_BESIDE_A_BUILD).max(1))
}

/// A pool of `threads` threads, or one for each core with 0.
fn of(name: &'static str, threads: usize) -> Option<rayon::ThreadPool> {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .thread_name(move |n| format!("{name}-{n}"))
        .stack_size(READING_STACK_BYTES)
        .build()
        .ok()
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    use super::super::tests::Bench;
    use crate::action::Action;
    use crate::state::{Notice, NoticeKind};

    fn notice(text: &str) -> Notice {
        Notice {
            kind: NoticeKind::Info,
            text: text.to_owned(),
            details: Vec::new(),
            key: Some("stack"),
        }
    }

    /// Use at least `bytes` of the stack below `top`, the address of something on it.
    fn use_stack(top: usize, bytes: usize) -> u8 {
        let room = black_box([1u8; 1024]);
        let here = std::ptr::addr_of!(room).addr();
        if top.saturating_sub(here) >= bytes {
            return room[0];
        }
        // Not a call in tail position, so each level keeps its own room.
        use_stack(top, bytes).wrapping_add(room[1023])
    }

    /// Shows UI-40.
    #[test]
    fn work_runs_on_threads_with_room_for_eight_mebibytes_of_stack() {
        let bench = Bench::with_budget(1 << 20);
        bench.workers.post(notice("stopped"), || {
            let top = 0u8;
            let top = std::ptr::addr_of!(top).addr();
            black_box(use_stack(top, 8 * 1024 * 1024));
            notice("done")
        });
        assert_eq!(bench.next(), Action::Post(notice("done")));
    }
}
