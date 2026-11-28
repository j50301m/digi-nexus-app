//! BT12-079 Jokermon（ジョーカーモン） — Digimon / Purple / Lv.5 / DP 6000 / play 5 / digivolve Purple Lv.4: cost 2
//! Form: Ultimate · Attribute: Virus · Traits: [Wizard]
//! [Effect] (none)
//! [Inherited] (none)
//! [Security] (none)
//!
//! A vanilla Ultimate: a single printed digivolve line, no boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT12-079",
    name: "ジョーカーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 6000);
        assert_eq!(CARD.play_cost, 5);
        assert!(CARD.effects.is_empty(), "vanilla: no boxes");
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(4) && r.cost == 2)
        );
    }
}
