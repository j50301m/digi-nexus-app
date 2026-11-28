//! BT6-050 Petaldramon（ペタルドラモン） — Green Digimon, Lv.4, DP 7000, play cost 6, Hybrid, [Vegetation], Variable.
//! Digivolve: Green Lv.3: Cost 3.
//! Effect: You may digivolve this card from your hand onto one of your green Tamers as if the Tamer
//!         is a level 3 Digimon.
//!         ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and survives the
//!         battle, it performs any security checks it normally would.)
//! Inherited: (none)
//! Security: (none)
//!
//! - ＜Spirit Evolution＞ (M2): `digivolve_onto_tamer: Some(SpiritEvolution { color: Green })` — the
//!   BT4-011/013/025/027 family (see BT6-049 for the full Q&A reasoning; identical engine path).
//! - ＜Piercing＞ is a printed keyword icon (§16-7) → an unconditional `Property::Piercing`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT6-050",
    name: "ペタルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    // Oracle attribute is "Variable"; the engine's `Attribute` enum has no `Variable` variant
    // (it is irrelevant to any effect), so — like the BT4 Hybrid family (BT4-011/013/025) — use
    // `Unknown`.
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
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
    traits: &[crate::TypeTrait::VEGETATION],
    attribute: Attribute::Variable,
    properties: &[Property::Piercing],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Green),

        cost: SpiritCost::PrintedLine,
        names: &[],

        ..SpiritEvolution::EMPTY
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTMR",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ＜Spirit Evolution＞ onto a green Tamer (cost-3 line) + printed ＜Piercing＞ present afterwards.
    #[test]
    fn spirit_evolves_and_has_piercing() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-GTMR"]));
        g.players[0].hand = vec!["BT6-050".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let r = if r == StepResult::AwaitDecision {
            e.answer_choice(Answer::Number(0))
        } else {
            r
        };
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let stacked = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            stacked.stack(),
            vec!["T-GTMR".to_string(), "BT6-050".to_string()]
        );
        assert_eq!(c.memory, 2, "paid the cost-3 digivolve");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "printed ＜Piercing＞"
        );
    }
}
