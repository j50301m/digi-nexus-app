//! [`Difficulty`] and the [`make_brain`] factory — the only place difficulty maps to a brain.
//! `api` parses the wire string here and stores [`Difficulty::as_u8`] in the match record;
//! `live-match` keeps that byte opaque (it never depends on this crate).

use crate::brain::BotBrain;
use crate::heuristic::HeuristicBot;
use crate::random::RandomBot;
use crate::search::{DRIVE_TIME_LIMIT, EXPERT_COMPLEX_TIME_LIMIT, EXPERT_TIME_LIMIT, SearchBot};

/// Bot difficulty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
    /// Level-2 search (multi-world determinization voting) — see `SearchBot::expert`.
    Expert,
}

impl Difficulty {
    /// Parse the api wire value; `None` ⇒ the caller rejects the request (400).
    pub fn parse(s: &str) -> Option<Difficulty> {
        match s {
            "easy" => Some(Difficulty::Easy),
            "medium" => Some(Difficulty::Medium),
            "hard" => Some(Difficulty::Hard),
            "expert" => Some(Difficulty::Expert),
            _ => None,
        }
    }

    /// The compact byte stored in the match record (`live-match` treats it as opaque).
    pub fn as_u8(self) -> u8 {
        match self {
            Difficulty::Easy => 0,
            Difficulty::Medium => 1,
            Difficulty::Hard => 2,
            Difficulty::Expert => 3,
        }
    }

    /// Inverse of [`Difficulty::as_u8`]; any unknown byte defaults to `Medium`.
    pub fn from_u8(v: u8) -> Difficulty {
        match v {
            0 => Difficulty::Easy,
            2 => Difficulty::Hard,
            3 => Difficulty::Expert,
            _ => Difficulty::Medium,
        }
    }
}

/// Build one response's brain; count public battle-area cards, including Tamers, at its start.
/// The selected deadline stays shared even if the board grows during this response.
pub fn make_brain(d: Difficulty, battle_cards: usize) -> Box<dyn BotBrain> {
    match d {
        Difficulty::Easy => Box::new(RandomBot),
        Difficulty::Medium => Box::new(HeuristicBot),
        Difficulty::Hard => Box::new(SearchBot::new().with_time_limit(DRIVE_TIME_LIMIT)),
        Difficulty::Expert => Box::new(SearchBot::expert().with_time_limit(if battle_cards >= 5 {
            EXPERT_COMPLEX_TIME_LIMIT
        } else {
            EXPERT_TIME_LIMIT
        })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_byte_roundtrip() {
        assert_eq!(Difficulty::parse("easy"), Some(Difficulty::Easy));
        assert_eq!(Difficulty::parse("medium"), Some(Difficulty::Medium));
        assert_eq!(Difficulty::parse("hard"), Some(Difficulty::Hard));
        assert_eq!(Difficulty::parse("expert"), Some(Difficulty::Expert));
        assert_eq!(Difficulty::parse("extreme"), None);
        for d in [
            Difficulty::Easy,
            Difficulty::Medium,
            Difficulty::Hard,
            Difficulty::Expert,
        ] {
            assert_eq!(Difficulty::from_u8(d.as_u8()), d);
        }
        assert_eq!(
            Difficulty::from_u8(99),
            Difficulty::Medium,
            "unknown ⇒ medium"
        );
    }
}
