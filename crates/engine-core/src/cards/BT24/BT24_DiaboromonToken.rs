//! [Diaboromon]（ディアボロモン） Token — created by BT24-052 Keramon (X Antibody):
//!   "[When Moving] [When Digivolving] You may play 1 [Diaboromon] Token without paying the cost.
//!    (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)"
//! Digimon / White / Lv.6 / Mega / Unknown attribute / [Unidentified] / DP 3000 / play cost 14.
//! No effects.
//!
//! W2 §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the
//! field, and can't be a deck/digivolution/link card. Created on the field by `Op::CreateToken`
//! (registry key "BT24-DiaboromonToken"); it is NOT a deck-legal card. Mirrors BT23-Hinukamuy,
//! but this token DOES print level/cost/form (per the BT24-052 reminder text) — the level/name
//! matter: it is a [Diaboromon]-named Digimon for BT24-052's inherited "delete 1 of your other
//! [Diaboromon]" cost and BT24-065's "your Digimon with [Diaboromon] in their names" observers.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT24-DiaboromonToken",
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
        assert!(reg.get("BT24-DiaboromonToken").is_some());
    }
}
