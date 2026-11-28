//! BT9-039 DarkSuperStarmon（ダークスーパースターモン） — Yellow/Black Digimon, Lv.5, DP 9000, play cost 7, Ultimate,
//! [Mutant], Virus.
//! Digivolve: Yellow/Black Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Ultimate. The "Yellow/Black Lv.4 cost 3" source line is satisfied by a Lv.4 source of
//! EITHER colour (§8-1-2-1 OR) — so TWO single-colour `DigivolveReq` lines (the ST10-04 convention;
//! `digivolve_line_ok` ANDs a line's `colors`, OR across lines). No effects.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-039",
    name: "ダークスーパースターモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_vanilla_ultimate_two_color() {
        let reg = Registry::new(vec![&CARD]);
        assert!(reg.get("BT9-039").is_some());
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
        assert_eq!(CARD.colors, &[Color::Yellow, Color::Black]);
        assert_eq!(CARD.digivolve.len(), 2, "two single-colour OR source lines");
    }
}
