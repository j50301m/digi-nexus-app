//! [Diaboromon]（ディアボロモン） Token — created by EX1-065 Diaboromon:
//!   "[Security] At the end of the battle, you may play 1 [Diaboromon] Token without paying its
//!    memory cost. (Diaboromon Tokens are level 6 white Digimon with a memory cost of 14, 3000 DP,
//!    and Mega/Unknown/Unidentified traits.)"
//! Digimon / White / Lv.6 / Mega / Unknown attribute / [Unidentified] / DP 3000 / play cost 14.
//! No effects.
//!
//! W2 §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the
//! field, and can't be a deck/digivolution/link card. Created on the field by `Op::CreateToken`
//! (registry key "EX1-DiaboromonToken"); it is NOT a deck-legal card. The name is load-bearing:
//! EX1-065's "[Opponent's Turn] All of your [Diaboromon] gain ＜Blocker＞" board grant reads it.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX1-DiaboromonToken",
    name: "ディアボロモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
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
    fn token_static_shape() {
        assert!(CARD.token, "is a token (§4-21)");
        assert_eq!(
            CARD.name, "ディアボロモン",
            "named [Diaboromon] — the name is load-bearing"
        );
        assert_eq!(CARD.colors, [Color::White]);
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.dp, 3000);
        assert_eq!(CARD.play_cost, 14);
        assert_eq!(CARD.form.as_trait(), ["究極体"]);
        assert!(test_base_traits(&CARD).any(|t| t == "種族不明"));
        assert!(CARD.effects.is_empty() && CARD.persistent.is_empty());
    }

    #[test]
    fn token_registry_lookup() {
        let reg = Registry::new(vec![&CARD]);
        assert!(reg.get("EX1-DiaboromonToken").is_some());
    }
}
