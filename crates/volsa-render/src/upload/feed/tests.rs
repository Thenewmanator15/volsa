use volsa_core::{Affine, Rescale, SliceIn, Stored};

use super::*;
use crate::on_device::largest_in_blocks;
use crate::testing::held::{DIMS, SLICES_A_SLAB, made_up, put_away, texels_as_before};

const AS_STORED: wgpu::TextureFormat = wgpu::TextureFormat::R16Unorm;
const AS_FLOATS: wgpu::TextureFormat = wgpu::TextureFormat::R16Float;

/// Every slab of a feed, each waited for.
fn all_of(feed: &Feed) -> Vec<ReadySlab> {
    std::iter::from_fn(|| feed.wait().ok()).collect()
}

/// Shows NW-03.
#[test]
fn slabs_come_in_order_as_the_texels_the_drawing_thread_used_to_make() {
    for (stored, format) in [
        (Stored::Unsigned16, AS_STORED),
        (Stored::Signed16, AS_STORED),
        (Stored::Unsigned16, AS_FLOATS),
        (Stored::Signed16, AS_FLOATS),
        (Stored::Float32, AS_FLOATS),
    ] {
        let held = made_up(stored);
        let (before, mapped) = texels_as_before(&held, format);
        let feed = Feed::start(Arc::clone(&held), format, false).expect("a thread");
        let slabs = all_of(&feed);
        let firsts: Vec<u32> = slabs.iter().map(|slab| slab.slices.start).collect();
        assert_eq!(firsts, [0, 4, 8, 12, 16], "{stored:?} {format:?}");
        let whole = |slab: &ReadySlab| slab.slices.len() == SLICES_A_SLAB as usize;
        assert!(slabs.iter().all(whole));
        let texels: Vec<u16> = slabs.iter().flat_map(|slab| slab.texels.clone()).collect();
        assert_eq!(texels, before, "{stored:?} {format:?}");
        assert!(slabs.iter().all(|slab| slab.mapping == mapped));
        assert!(slabs.iter().all(|slab| slab.largest.is_none()));
        assert_eq!(feed.ready().err(), Some(Ended), "and then no more");
    }
}

/// Shows NW-03.
#[test]
fn the_largest_value_in_each_block_comes_with_the_last_slab_when_it_is_gathered() {
    for (stored, format) in [(Stored::Signed16, AS_STORED), (Stored::Float32, AS_FLOATS)] {
        let held = made_up(stored);
        let (before, _) = texels_as_before(&held, format);
        let gathered: Vec<u16> = largest_in_blocks(&before, DIMS)
            .into_iter()
            .map(|texel| as_block_value(texel, format))
            .collect();
        let feed = Feed::start(held, format, true).expect("a thread");
        let mut slabs = all_of(&feed);
        let last = slabs.pop().expect("slabs");
        assert!(slabs.iter().all(|slab| slab.largest.is_none()));
        assert_eq!(last.largest, Some(gathered), "{stored:?}");
    }
}

/// Shows NW-01.
#[test]
fn slabs_put_away_are_read_back_by_the_feed_and_come_out_the_same() {
    let here = made_up(Stored::Float32);
    let (before, mapped) = texels_as_before(&here, AS_FLOATS);
    let away = made_up(Stored::Float32);
    let shelf = put_away(&away);
    let feed = Feed::start(Arc::clone(&away), AS_FLOATS, false).expect("a thread");
    let slabs = all_of(&feed);
    let texels: Vec<u16> = slabs.iter().flat_map(|slab| slab.texels.clone()).collect();
    assert_eq!(texels, before);
    assert!(slabs.iter().all(|slab| slab.mapping == mapped));
    let me = std::thread::current().id();
    let readers = shelf.readers();
    assert!(!readers.is_empty(), "the slabs were read back");
    assert!(
        readers.iter().all(|reader| *reader != me),
        "and never by the thread that takes them"
    );
    assert!(
        (0..away.slab_count()).all(|slab| away.is_away(slab)),
        "none was brought back into memory to stay"
    );
}

/// Shows NW-01.
#[test]
fn asking_for_a_slab_never_waits_and_a_feed_let_go_lets_its_volume_go() {
    let held = made_up(Stored::Unsigned16);
    let feed = Feed::start(Arc::clone(&held), AS_STORED, false).expect("a thread");
    assert_eq!(Arc::strong_count(&held), 2, "held by the feed's thread");
    // Whether or not the first is ready yet, asking says so at once.
    let first = loop {
        if let Some(slab) = feed.ready().expect("more to come") {
            break slab;
        }
        std::thread::yield_now();
    };
    assert_eq!(first.slices, 0..4);
    drop(feed);
    let began = std::time::Instant::now();
    while Arc::strong_count(&held) > 1 {
        assert!(began.elapsed().as_secs() < 60, "never let go");
        std::thread::yield_now();
    }
}

/// Shows NW-01.
#[test]
fn a_slab_never_put_comes_with_no_texels() {
    let [cols, rows, _] = DIMS;
    let rescale = Rescale::default();
    let slab_bytes = (cols * rows * 2 * SLICES_A_SLAB) as usize;
    let stored = Stored::Unsigned16;
    let held = HeldVolume::new(DIMS, Affine::identity(), stored, rescale, slab_bytes);
    let held = Arc::new(held.expect("a volume"));
    let numbers = vec![7_u16; (cols * rows) as usize];
    held.put_slice(0, SliceIn::Unsigned(&numbers))
        .expect("fits");
    let feed = Feed::start(held, AS_STORED, false).expect("a thread");
    let slabs = all_of(&feed);
    let lengths: Vec<usize> = slabs.iter().map(|slab| slab.texels.len()).collect();
    let whole = (cols * rows * SLICES_A_SLAB) as usize;
    assert_eq!(lengths, [whole, 0, 0, 0, 0]);
}
