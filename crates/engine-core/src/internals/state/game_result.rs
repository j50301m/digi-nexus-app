use crate::Pid;
use serde::{Deserialize, Deserializer, Serialize};

/// A finished game's verdict; absence of a verdict means play is still in progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GameResult {
    Win { player: Pid },
    Draw,
}

impl GameResult {
    pub fn winner(self) -> Option<Pid> {
        match self {
            Self::Win { player } => Some(player),
            Self::Draw => None,
        }
    }
}

impl<'de> Deserialize<'de> for GameResult {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum Verdict {
            Win { player: Pid },
            Draw,
        }
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Saved {
            Verdict(Verdict),
            Winner(Pid),
        }
        match Saved::deserialize(deserializer)? {
            Saved::Verdict(Verdict::Draw) => Ok(Self::Draw),
            Saved::Verdict(Verdict::Win { player }) | Saved::Winner(player) if player < 2 => {
                Ok(Self::Win { player })
            }
            _ => Err(serde::de::Error::custom("winning seat must be 0 or 1")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_both_verdicts_and_legacy_winners_but_rejects_invalid_seats() {
        for result in [
            GameResult::Draw,
            GameResult::Win { player: 0 },
            GameResult::Win { player: 1 },
        ] {
            let saved = serde_json::to_value(result).unwrap();
            assert_eq!(serde_json::from_value::<GameResult>(saved).unwrap(), result);
        }
        assert_eq!(
            serde_json::from_str::<GameResult>("1").unwrap(),
            GameResult::Win { player: 1 }
        );
        for invalid in [
            "2",
            "-1",
            r#"{"kind":"win","player":2}"#,
            r#"{"kind":"unknown"}"#,
        ] {
            assert!(serde_json::from_str::<GameResult>(invalid).is_err());
        }
    }
}
