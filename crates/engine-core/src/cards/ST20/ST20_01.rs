//! ST20-01 Koromon（コロモン） — Black Digi-Egg, Lv.2, In-Training, [Lesser][ADVENTURE].
//! Effect: (none)
//! Inherited: [All Turns] This Digimon with the [ADVENTURE] trait gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

// [All Turns] This Digimon with the [ADVENTURE] trait gets +1000 DP.
fn inherited_adventure_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::st20_01::TRAIT_EXACT_1.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "ST20-01",
    name: "コロモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Black],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::ADVENTURE],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_adventure_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ADV: CardDef = CardDef {
        number: "T-ADV",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A non-[ADVENTURE] Lv.4 that digivolves from any Lv.3 — flips the trait condition off.
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[],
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
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn inherited_plus_1000_while_top_has_adventure_trait() {
        let reg = Registry::new(vec![&CARD, &ADV]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["ST20-01", "T-ADV"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "3000 printed + 1000 inherited (top has [ADVENTURE])"
        );
    }

    #[test]
    fn no_buff_when_top_lacks_adventure_trait() {
        let reg = Registry::new(vec![&CARD, &PLAIN4]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["ST20-01", "T-PL4"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "the top has no [ADVENTURE] trait ⇒ no inherited buff"
        );
    }

    // The condition reads the LIVE top: digivolving the [ADVENTURE] host into a
    // non-[ADVENTURE] Lv.4 (a real engine digivolve) turns the +1000 off.
    #[test]
    fn buff_turns_off_after_digivolving_into_non_adventure_top() {
        let reg = Registry::new(vec![&CARD, &ADV, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["ST20-01", "T-ADV"])); // 3000+1000 before
        g.players[0].hand = vec!["T-PL4".into()];
        g.players[0].deck = vec!["T-ADV".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            5000,
            "new top lacks [ADVENTURE] ⇒ the inherited +1000 no longer applies"
        );
    }
}
