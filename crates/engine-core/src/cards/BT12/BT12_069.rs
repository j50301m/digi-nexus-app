//! BT12-069 Footmon（フットモン） — Digimon / Black / Lv.5 / DP 9000 / play 8 / digivolve Black Lv.4: cost 2
//! Form: Ultimate · Attribute: Vaccine · Traits: [Cyborg]
//! [Effect] (none)
//! [Inherited] (none)
//! [Security] (none)
//!
//! A vanilla Ultimate: a single printed digivolve line, no boxes. Nothing to author beyond the
//! `CardDef` stats; the standard digivolve machinery handles the line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT12-069",
    name: "フットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 9000);
        assert_eq!(CARD.play_cost, 8);
        assert!(CARD.effects.is_empty(), "vanilla: no boxes");
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(4) && r.cost == 2)
        );
    }
}
