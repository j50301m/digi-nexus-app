//! BT4-031 MarineChimairamon（マリンキメラモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Composite],
//! Vaccine, rarity R.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [On Play] You may return 1 of your other Digimon to its owner's hand to return 1 of your
//!         opponent's Digimon with no digivolution cards to its owner's hand. Trash all of the
//!         digivolution cards of your Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1199, §15-7, §15-7-5, §4-21, §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_031::COST_PICK;
use crate::decision::prompt::catalog::bt4_031::GATE;
use crate::decision::prompt::catalog::bt4_031::TARGET_PICK;

const ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::ReturnFieldToHand {
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            let cost_filter = Filter::your_digimon().exclude(Some(me));

            // §15-7-5: offered whenever the "by returning" cost is payable — no eligible opponent Digimon
            // just leaves the half after the cost with nothing to do.
            if ctx.all_digimons(cost_filter.clone()).is_empty() {
                return Vec::new();
            }
            ctx.all_digimons(cost_filter)
        },
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let target_filter = Filter::opponent_digimon().max_digivolution_cards(0);

        let Some(target) = ctx.pick_digimon_prompt(target_filter, false, &TARGET_PICK)? else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT4-031",
    name: "マリンキメラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::COMPOSITE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] You may return 1 of your other Digimon to its owner's hand to return 1 of your opponent's Digimon with no digivolution cards to its owner's hand. Trash all of the digivolution cards of your Digimon.",
            "【登場時】他の自分のデジモン1体を手札に戻すことで、進化元を持たない相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。",
            "【登場時】將我方1隻其他的數碼寶貝放回手牌，並將對方1隻未持有進化元的數碼寶貝放回手牌。廢除該數碼寶貝所持有的進化元。",
            "【登场时】可将我方的另1只数码宝贝放回到手牌中，并将对方1只没有进化源的数码宝贝放回到其手牌中。丢弃该数码宝贝的所有进化源。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &MINE, &OPP, &UNDER])
    }

    #[test]
    fn returns_self_cost_then_opponent_no_digivolution() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT4-031".into()];
        g.players[0].battle.push(stack_of(2, &["T-MINE"])); // the cost target (other Digimon)
        g.players[1].battle.push(stack_of(10, &["T-OPP"])); // no digivolution cards ⇒ benefit
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision); // the gate
        r = e.answer_choice(Answer::Iids(vec![2]));
        assert_eq!(r, StepResult::AwaitDecision); // cost pick (forced single)
        r = e.answer_choice(Answer::Iids(vec![2]));
        assert_eq!(r, StepResult::AwaitDecision); // target pick (forced single)
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MINE"),
            "cost returned"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-OPP"),
            "opponent returned"
        );
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
    }

    // §15-7-5 (ruling 99): the opponent's only Digimon HAS a digivolution card, so the bounce half
    // has no target — but the "by returning your other Digimon" cost is payable, so the gate is
    // still offered. The own Digimon really goes back to hand and no §15-7-2 line is emitted.
    #[test]
    fn the_return_gate_is_offered_with_no_eligible_opponent() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT4-031".into()];
        g.players[0].battle.push(stack_of(2, &["T-MINE"]));
        g.players[1]
            .battle
            .push(stack_of(10, &["T-UNDER", "T-OPP"])); // has a digivolution card
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the return cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);

        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::Idle,
            "the bounce half asks nothing — no eligible opponent"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MINE"),
            "the cost really was paid"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent with a digivolution card was never a target"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    #[test]
    fn no_other_digimon_means_no_cost_no_offer() {
        // MarineChimairamon is the controller's ONLY Digimon ⇒ can't pay the "by returning your
        // OTHER Digimon" cost ⇒ no offer.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT4-031".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    }
}
