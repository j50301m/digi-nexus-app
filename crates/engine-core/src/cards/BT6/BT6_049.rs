//! BT6-049 Arbormon（アルボルモン） — Green Digimon, Lv.4, DP 5000, play cost 5, Hybrid, [Cyborg], Variable.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: You may digivolve this card from your hand onto one of your green Tamers as if the Tamer
//!         is a level 3 Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! ＜Spirit Evolution＞ (M2, BT4-011/013/025/027 family): `digivolve_onto_tamer: Some(SpiritEvolution
//! { color: Green })` — the engine adds ONE digivolve line whose legal SOURCE is the controller's
//! GREEN Tamer (treated as a Lv.3 Digimon), cost = this card's printed `digivolve` cost; once declared
//! it is mandatory (Q4637: can't decline after revealing). The whole standard digivolve machinery is
//! reused (Q1435: a real Lv.3 Digimon source still works too; Q1437: §8-1-3 draw-1 still happens;
//! Q1438/Q1439 summoning sickness, Q1440 the Tamer trashes as a digivolution card on deletion).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT6-049",
    name: "アルボルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    // Oracle attribute is "Variable"; the engine's `Attribute` enum has no `Variable` variant
    // (it is irrelevant to any effect), so — like the BT4 Hybrid family (BT4-011/013/025) — use
    // `Unknown`.
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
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
    attribute: Attribute::Variable,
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

    // ＜Spirit Evolution＞: digivolve Arbormon from hand onto a green Tamer (treated as a Lv.3
    // Digimon), paying the printed cost-2 line; the Tamer becomes a digivolution card under Arbormon.
    #[test]
    fn spirit_evolves_onto_green_tamer() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        // A pre-existing green Tamer on the field (entered earlier).
        g.players[0].battle.push(inst(1, &["T-GTMR"]));
        g.players[0].hand = vec!["BT6-049".into()];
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
            vec!["T-GTMR".to_string(), "BT6-049".to_string()],
            "Arbormon stacked onto the green Tamer"
        );
        assert_eq!(c.memory, 3, "paid the cost-2 digivolve");
    }
}
