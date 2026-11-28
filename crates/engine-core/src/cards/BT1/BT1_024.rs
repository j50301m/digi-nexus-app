//! BT1-024 MetalTyrannomon（メタルティラノモン） — Red Lv.5 Digimon, DP 10000, play cost 7, Ultimate, [Cyborg], Virus.
//! Digivolve: cost 3 from a Lv.4 Red.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-024",
    name: "メタルティラノモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CYBORG],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 10000);
        assert_eq!(CARD.play_cost, 7);
        assert_eq!(CARD.attribute.as_trait(), ["ウィルス種"]);
        assert_eq!(CARD.digivolve[0].cost, 3);
    }
}
