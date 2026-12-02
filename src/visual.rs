//! Visual-order rendering for terminals without bidi/shaping support.
//!
//! The result is for looking at only: it is shaped into presentation forms and
//! reordered, so it must not be copied. The logical string stays the source of
//! truth.

use arabic::{Direction, reshape};
use unicode_bidi::{BidiInfo, Level};

pub fn visual(logical: &str) -> String {
    let shaped = reshape(logical, Direction::Logical);
    let info = BidiInfo::new(&shaped, Some(Level::rtl()));
    info.paragraphs
        .iter()
        .map(|p| info.reorder_line(p, p.range.clone()).into_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_order_is_reversed_for_ltr_display() {
        let v = visual("سلام خوبی");
        let words: Vec<&str> = v.split(' ').collect();
        assert_eq!(words.len(), 2);
        // second word of the sentence is drawn first (leftmost)
        assert_eq!(words[0], visual("خوبی"));
        assert_eq!(words[1], visual("سلام"));
    }

    #[test]
    fn latin_runs_keep_their_order() {
        assert!(visual("سلام mp3").starts_with("mp3"));
    }
}
