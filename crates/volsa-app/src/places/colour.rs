//! How a place writes the colour map a scan was left in: as a number, since a place holds
//! numbers alone. A map keeps its number for ever, whatever a later Volsa calls it and
//! wherever it stands among the others; a new map takes the next number. A number this Volsa
//! does not know, or anything that is not a number at all, is read as grey: a file kept by a
//! newer Volsa still opens, and its scans are shown as they are first shown.

use serde::{Deserialize, Deserializer, Serializer};
use volsa_render::ColourMap;

/// The number each map is written as.
const NUMBERS: [(ColourMap, u64); 5] = [
    (ColourMap::Grey, 0),
    (ColourMap::Warm, 1),
    (ColourMap::Dusk, 2),
    (ColourMap::Sea, 3),
    (ColourMap::BlueToRed, 4),
];

/// The number a map is written as.
pub(super) fn number(map: ColourMap) -> u64 {
    let found = NUMBERS.iter().find(|(numbered, _)| *numbered == map);
    found.map_or(0, |(_, number)| *number)
}

/// The map written as a number; grey for a number that is none of theirs.
pub(super) fn numbered(number: u64) -> ColourMap {
    let found = NUMBERS.iter().find(|(_, known)| *known == number);
    found.map_or(ColourMap::Grey, |(map, _)| *map)
}

/// Write a map as its number.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "the shape serde asks of a function that writes a field"
)]
pub(super) fn serialize<S: Serializer>(map: &ColourMap, to: S) -> Result<S::Ok, S::Error> {
    to.serialize_u64(number(*map))
}

/// What may stand where a map's number is expected.
#[derive(Deserialize)]
#[serde(untagged)]
enum Written {
    /// A whole number.
    Number(u64),
    /// Anything else, which is passed over.
    Other(serde::de::IgnoredAny),
}

/// Read a map from its number, and grey from anything else.
pub(super) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<ColourMap, D::Error> {
    Ok(match Written::deserialize(from)? {
        Written::Number(number) => numbered(number),
        Written::Other(_) => ColourMap::Grey,
    })
}

#[cfg(test)]
mod tests {
    use volsa_render::{Colour, ColourMap};

    use super::super::Place;
    use super::*;

    /// A place as a file kept before there were colour maps holds it.
    const OLD: &str = r#"{"slice":5,"window":[40.0,400.0],"zoom":2.0,"pan":[3.0,-4.0],
        "flip_h":true,"flip_v":false,"turns":2}"#;

    /// [`OLD`] with something more written before its end.
    fn with(more: &str) -> Result<Place, serde_json::Error> {
        let text = OLD.replace("\"turns\":2", &format!("\"turns\":2,{more}"));
        serde_json::from_str(&text)
    }

    /// Shows CM-10.
    #[test]
    fn every_map_has_a_number_of_its_own_that_reads_back_as_the_map() {
        let numbers: Vec<u64> = ColourMap::ALL.map(number).to_vec();
        assert_eq!(numbers, [0, 1, 2, 3, 4], "a map never changes its number");
        for map in ColourMap::ALL {
            assert_eq!(numbered(number(map)), map);
        }
        assert_eq!(numbered(5), ColourMap::Grey);
        assert_eq!(numbered(u64::MAX), ColourMap::Grey);
    }

    /// Shows CM-10.
    #[test]
    fn a_place_kept_before_there_were_maps_still_opens_in_grey() {
        let old: Place = serde_json::from_str(OLD).expect("still reads");
        assert_eq!((old.slice, old.turns), (5, 2));
        assert!(old.colour().is_plain_grey());
    }

    /// Shows CM-10.
    #[test]
    fn a_place_is_written_with_its_map_as_a_number_and_reads_back_as_it_was() {
        for map in ColourMap::ALL {
            for inverted in [false, true] {
                let colour = Colour { map, inverted };
                let place = Place::fresh(9).coloured(colour);
                let text = serde_json::to_string(&place).expect("writes");
                let wanted = format!("\"map\":{},\"inverted\":{inverted}", number(map));
                assert!(text.contains(&wanted), "{text}");
                assert!(!text.contains(map.name()), "no name is written: {text}");
                let read: Place = serde_json::from_str(&text).expect("reads");
                assert_eq!((read, read.colour()), (place, colour));
                assert_eq!(read.fitted(9), Some(place), "and is a place of its series");
            }
        }
    }

    /// Shows CM-10.
    #[test]
    fn a_map_this_volsa_does_not_know_is_read_as_grey_and_the_rest_of_the_place_is_kept() {
        for unknown in [
            "99",
            "-1",
            "2.5",
            "\"warm\"",
            "null",
            "[1]",
            "{\"a\":1}",
            "true",
        ] {
            let read = with(&format!("\"map\":{unknown},\"inverted\":true"));
            let place = read.unwrap_or_else(|error| panic!("{unknown}: {error}"));
            assert_eq!(place.map, ColourMap::Grey, "{unknown}");
            assert!(place.inverted && place.slice == 5, "{unknown}");
        }
        let known = with("\"map\":3").expect("reads");
        assert_eq!((known.map, known.inverted), (ColourMap::Sea, false));
    }
}
