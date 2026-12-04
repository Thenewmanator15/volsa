//! The frame of reference a series was scanned in, kept as a short digest.

/// A short digest of a series' Frame of Reference UID: which sitting's coordinates its
/// positions are given in. Two series with the same one share patient coordinates, so a point
/// of one lies at the same millimetres in the other. Only the digest is kept, never the
/// identifier itself, which is the scanner's own and says where and when a person was scanned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FrameOfReference(u64);

/// Where the 64-bit FNV-1a hash starts, and what it is multiplied by for each byte.
const FNV_START: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

impl FrameOfReference {
    /// The digest of an identifier as a file writes it: its 64-bit FNV-1a hash. The identifier
    /// cannot be had back from it.
    #[must_use]
    pub fn of(uid: &str) -> Self {
        let hashed = uid.bytes().fold(FNV_START, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
        });
        Self(hashed)
    }

    /// The digest as a number, to be kept on this computer in place of the identifier.
    #[must_use]
    pub const fn digest(self) -> u64 {
        self.0
    }

    /// A digest kept by [`FrameOfReference::digest`], read back.
    #[must_use]
    pub const fn from_digest(digest: u64) -> Self {
        Self(digest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shows WP-01.
    #[test]
    fn the_digest_is_the_same_for_one_identifier_and_differs_for_another() {
        let made_up = "1.2.826.0.1.3680043.9.9999.77";
        assert_eq!(FrameOfReference::of(made_up), FrameOfReference::of(made_up));
        assert_ne!(
            FrameOfReference::of(made_up),
            FrameOfReference::of("1.2.826.0.1.3680043.9.9999.78")
        );
    }

    /// Shows WP-01.
    #[test]
    fn the_digest_does_not_give_the_identifier_away() {
        let made_up = "1.2.826.0.1.3680043.9.9999.77";
        let printed = format!("{:?}", FrameOfReference::of(made_up));
        assert!(!printed.contains("9999"), "{printed}");
        // The published test value of 64-bit FNV-1a for the one letter "a".
        assert_eq!(FrameOfReference::of("a").0, 0xaf63_dc4c_8601_ec8c);
    }

    /// Shows WP-H9.
    #[test]
    fn the_digest_is_read_back_as_it_was_kept() {
        let made_up = FrameOfReference::of("1.2.826.0.1.3680043.9.9999.77");
        assert_eq!(FrameOfReference::from_digest(made_up.digest()), made_up);
    }
}
