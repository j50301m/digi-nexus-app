//! [Diaboromon]（ディアボロモン） Token — White Digimon Token, Lv.6 / Mega / DP 3000 / cost 14 / [Unidentified]
//! (BT22 "Cyber Sleuth / Hacker's Memory").
//! Effect: (none — a vanilla token).
//! Created on the field by `Op::CreateToken` (registry key "BT22-Diaboromon-Token"), e.g. by
//! BT22-059 Infermon's inherited box ("play 1 [Diaboromon] Token without paying the cost") and
//! BT22-064 Diaboromon's `[When Digivolving] [When Attacking]` box.
//!
//! SYNTHETIC token — there is NO DB row for it; its printed spec is quoted verbatim from the
//! producers 059/064 ("Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP"). §4-21: a
//! token — `token: true`, so it leaves the GAME (not the trash) when it leaves the field, and can't
//! be a deck / digivolution / link card. `play_cost` / `level` / `form` are display-only for a token
//! (a token is never hard-played), authored to match the printed spec; the rules-relevant stats
//! (colour White / DP 3000 / [Unidentified] trait) drive [Unidentified]-scoped effects (059-INH /
//! 064 react to your [Unidentified] Digimon being deleted / played).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT22-Diaboromon-Token",
    name: "ディアボロモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Unknown,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(14),
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    token: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_static_data() {
        assert!(CARD.token, "is a token (leaves the game)");
        assert_eq!(CARD.dp, 3000);
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.play_cost, 14);
        assert!(CARD.colors.contains(&Color::White));
        assert!(
            test_base_traits(&CARD).any(|t| t == "種族不明"),
            "[Unidentified] trait drives the 059/064 producers' triggers"
        );
    }
}
