//! BT10-065 Assaultmon（アサルトモン） — Black Digimon, Lv.5, DP 10000, play cost 7, Ultimate, Virus, [Cyborg].
//! Digivolve: Black Lv.4: cost 3.
//! Effect: (none — vanilla)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT10-065",
    name: "アサルトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_with_correct_stats() {
        assert_eq!(CARD.number, "BT10-065");
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 10000);
        assert_eq!(CARD.play_cost, 7);
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].cost, 3);
        assert!(CARD.effects.is_empty(), "vanilla — no effects");
    }
}
