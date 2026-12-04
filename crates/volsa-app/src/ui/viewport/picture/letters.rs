//! Type for writing into a picture's own pixels: capitals, figures and a few marks, each 5
//! pixels wide and 7 high, drawn here and not taken from any typeface. A saved picture is made
//! of pixels alone, with no interface to write its words, so what it has to say is written in
//! these. A small letter is written as its capital; anything else there is no letter for is
//! written as a box, so that nothing goes missing unseen.

/// How wide and how high a letter is, in its own pixels, and how far one letter is from the
/// next.
pub(super) const WIDE: usize = 5;
pub(super) const HIGH: usize = 7;
pub(super) const STEP: usize = WIDE + 1;

/// What is written for a character there is no letter for: a box.
const BOX: [u8; HIGH] = [0x1F, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1F];

/// Each letter, row by row from the top: a row's five pixels are its five low bits, the
/// leftmost the highest.
const LETTERS: [(char, [u8; HIGH]); 49] = [
    (' ', [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]),
    ('0', [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E]),
    ('1', [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E]),
    ('2', [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F]),
    ('3', [0x1E, 0x01, 0x01, 0x0E, 0x01, 0x01, 0x1E]),
    ('4', [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02]),
    ('5', [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E]),
    ('6', [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E]),
    ('7', [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08]),
    ('8', [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E]),
    ('9', [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C]),
    ('A', [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11]),
    ('B', [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E]),
    ('C', [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E]),
    ('D', [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E]),
    ('E', [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F]),
    ('F', [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10]),
    ('G', [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F]),
    ('H', [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11]),
    ('I', [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E]),
    ('J', [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C]),
    ('K', [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11]),
    ('L', [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F]),
    ('M', [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11]),
    ('N', [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11]),
    ('O', [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E]),
    ('P', [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10]),
    ('Q', [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D]),
    ('R', [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11]),
    ('S', [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E]),
    ('T', [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04]),
    ('U', [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E]),
    ('V', [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04]),
    ('W', [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11]),
    ('X', [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11]),
    ('Y', [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04]),
    ('Z', [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F]),
    ('-', [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00]),
    ('.', [0x00, 0x00, 0x00, 0x00, 0x00, 0x06, 0x06]),
    (',', [0x00, 0x00, 0x00, 0x00, 0x06, 0x04, 0x08]),
    ('_', [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F]),
    ('/', [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10]),
    ('%', [0x19, 0x1A, 0x02, 0x04, 0x08, 0x0B, 0x13]),
    ('+', [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00]),
    ('(', [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02]),
    (')', [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08]),
    (':', [0x00, 0x06, 0x06, 0x00, 0x06, 0x06, 0x00]),
    ('^', [0x04, 0x0A, 0x11, 0x00, 0x00, 0x00, 0x00]),
    ('=', [0x00, 0x00, 0x1F, 0x00, 0x1F, 0x00, 0x00]),
];

/// The rows of the letter a character is written as.
pub(super) fn rows(character: char) -> [u8; HIGH] {
    let capital = character.to_ascii_uppercase();
    let found = LETTERS.iter().find(|(letter, _)| *letter == capital);
    found.map_or(BOX, |(_, rows)| *rows)
}

/// How wide `text` is written with each of a letter's pixels `scale` pixels of the picture.
pub(super) fn width(text: &str, scale: usize) -> usize {
    let letters = text.chars().count();
    (letters * STEP).saturating_sub(1) * scale
}

/// The pixels of `text` that are inked, from its own top left corner, with each of a letter's
/// pixels `scale` pixels of the picture each way.
pub(super) fn inked(text: &str, scale: usize) -> impl Iterator<Item = [usize; 2]> + '_ {
    let letters = text.chars().enumerate();
    let pixels = letters.flat_map(|(at, character)| {
        let rows = rows(character);
        (0..HIGH).flat_map(move |row| {
            let bits = rows.get(row).copied().unwrap_or(0);
            let on = (0..WIDE).filter(move |col| bits >> (WIDE - 1 - col) & 1 == 1);
            on.map(move |col| [at * STEP + col, row])
        })
    });
    pixels.flat_map(move |[x, y]| {
        (0..scale * scale).map(move |part| [x * scale + part % scale, y * scale + part / scale])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A letter as seven lines of dots and hashes.
    fn drawn(character: char) -> Vec<String> {
        let mut lines = vec![vec!['.'; WIDE]; HIGH];
        for [x, y] in inked(&character.to_string(), 1) {
            lines[y][x] = '#';
        }
        lines.into_iter().map(String::from_iter).collect()
    }

    /// Shows CM-09.
    #[test]
    fn a_figure_is_drawn_as_it_is_read() {
        let one = [
            "..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###.",
        ];
        assert_eq!(drawn('1'), one);
        let minus = [
            ".....", ".....", ".....", "#####", ".....", ".....", ".....",
        ];
        assert_eq!(drawn('-'), minus);
        let seven = [
            "#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#...",
        ];
        assert_eq!(drawn('7'), seven);
    }

    /// Shows CM-09.
    #[test]
    fn no_two_letters_are_alike_and_every_figure_and_capital_has_one() {
        for (at, (letter, rows)) in LETTERS.iter().enumerate() {
            let twin = LETTERS.iter().skip(at + 1).find(|(_, other)| other == rows);
            assert!(twin.is_none(), "{letter:?} is drawn as {twin:?}");
            assert!(rows.iter().all(|row| *row < 32), "{letter:?} is too wide");
        }
        let needed = ('0'..='9').chain('A'..='Z').chain(" -.,".chars());
        for character in needed {
            let has = LETTERS.iter().any(|(letter, _)| *letter == character);
            assert!(has, "no letter for {character:?}");
        }
    }

    /// Shows CM-09.
    #[test]
    fn a_small_letter_is_its_capital_and_what_has_no_letter_is_a_box() {
        assert_eq!(rows('h'), rows('H'));
        assert_ne!(rows('H'), BOX);
        assert_eq!(rows('é'), BOX);
        assert_eq!(drawn('~')[0], "#####");
    }

    /// Shows CM-09.
    #[test]
    fn text_is_as_wide_as_its_letters_and_scales_whole() {
        assert_eq!(width("", 1), 0);
        assert_eq!(width("1", 1), 5);
        assert_eq!(width("-12", 1), 17);
        assert_eq!(width("-12", 3), 51);
        let once: Vec<[usize; 2]> = inked("4", 1).collect();
        let twice: Vec<[usize; 2]> = inked("4", 2).collect();
        assert_eq!(twice.len(), once.len() * 4);
        assert!(twice.iter().all(|[x, y]| *x < 10 && *y < 14));
    }
}
