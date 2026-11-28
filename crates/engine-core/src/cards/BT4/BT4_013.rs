//! BT4-013 BurningGreymon（ヴリトラモン） — Red Digimon, Lv.4, DP 6000, play cost 6, Hybrid, [Dark Dragon], Variable.
//! Digivolve: Red Lv.3: Cost 3.
//! Effect: You may Digivolve this card from your hand onto one of your red Tamers as if the Tamer
//!         is a level 3 Digimon.
//!         [Your Turn] This Digimon gets +3000 DP.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1164, Q4634.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-013",
    name: "ヴリトラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DARK_DRAGON],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Red),

        cost: SpiritCost::PrintedLine,
        names: &[],

        ..SpiritEvolution::EMPTY
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(3000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn spirit_evolves_and_gets_your_turn_dp() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-RTMR"]));
        g.players[0].hand = vec!["BT4-013".into()];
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
            vec!["T-RTMR".to_string(), "BT4-013".to_string()]
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            9000,
            "6000 + 3000 [Your Turn]"
        );
    }

    #[test]
    fn no_dp_buff_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-013"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000, "no +3000 off-turn");
    }
}
