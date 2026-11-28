//! BT2-077 Kimeramon（キメラモン） — Purple Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Composite], Data.
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: [On Play] You may delete one of your other Digimon to delete 1 of your opponent's
//!         level 5 or lower Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-7, §15-7-2, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_077::DELETE_PICK;
use crate::decision::prompt::catalog::bt2_077::SACRIFICE_GATE;
use crate::decision::prompt::catalog::bt2_077::SACRIFICE_PICK;

const ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SACRIFICE_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            let has_own_other = !ctx
                .all_digimons(Filter::your_digimon().exclude(Some(me.clone())))
                .is_empty();
            // §15-7-5: the clause is offered whenever the sacrifice is payable — no eligible opponent
            // Digimon just leaves the half after the cost with nothing to do.
            if !has_own_other {
                return Vec::new();
            }
            ctx.all_digimons(Filter::your_digimon().exclude(Some(me)))
        },
        prompt: &SACRIFICE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(
            match ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(5),
                false,
                &DELETE_PICK,
            )? {
                Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
                None => Outcome::Nothing,
            },
        )
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT2-077",
    name: "キメラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
            "[On Play] You may delete one of your other Digimon to delete 1 of your opponent's level 5 or lower Digimon.",
            "【登場時】他の自分のデジモン1体を消滅させることで、Lv.5以下の相手のデジモン1体を消滅させる。",
            "【登場時】消滅1隻我方其他的數碼寶貝，並消滅對方1隻Lv.5以下的數碼寶貝。",
            "【登场时】可消灭我方的另1只数码宝贝，并消灭对方1只等级不高于Lv.5的数码宝贝。",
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

    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-LV6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn on_play_sacrifices_other_to_delete_opp_lv5_or_lower() {
        let reg = Registry::new(vec![&CARD, &OTHER, &LV5, &LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT2-077".into()];
        g.players[0].battle.push(on_field(1, "T-OTH")); // a friendly OTHER to sacrifice
        g.players[1].battle.push(on_field(10, "T-LV5")); // deletable (Lv5)
        g.players[1].battle.push(on_field(11, "T-LV6")); // NOT deletable (Lv6)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // gate
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        ); // sacrifice (sole other)
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle); // opp Lv5 target
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "sacrificed other"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv5 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv6 survives"
        );
    }

    #[test]
    fn on_play_may_decline() {
        let reg = Registry::new(vec![&CARD, &OTHER, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT2-077".into()];
        g.players[0].battle.push(on_field(1, "T-OTH"));
        g.players[1].battle.push(on_field(10, "T-LV5"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1), "other kept");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp untouched"
        );
    }

    // A ＜Evade＞ Digimon: its owner may suspend it to survive any deletion (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the sacrifice is a ＜Evade＞ Digimon and its owner evades ⇒ the "by
    // deleting" cost was not executed ⇒ the opponent's Digimon is NOT deleted (no target pick
    // is even asked). Declining the evade pays the cost ⇒ the benefit follows.
    #[test]
    fn evaded_sacrifice_withholds_the_opponent_deletion() {
        let reg = Registry::new(vec![&CARD, &EVADER, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT2-077".into()];
        g.players[0].battle.push(on_field(1, "T-EVA"));
        g.players[1].battle.push(on_field(10, "T-LV5"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // gate
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        ); // sacrifice
        // The ＜Evade＞ offer: yes ⇒ the sacrifice survives suspended ⇒ cost unpaid ⇒ done.
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "§15-7-2: the cost was not executed ⇒ the opponent's Digimon is not deleted"
        );
        // Declining the evade: the sacrifice dies ⇒ the target pick follows ⇒ the Lv.5 dies.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT2-077".into()];
        g.players[0].battle.push(on_field(1, "T-EVA"));
        g.players[1].battle.push(on_field(10, "T-LV5"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // gate
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        ); // sacrifice
        assert_eq!(
            e.answer_choice(Answer::Bool(false)),
            StepResult::AwaitDecision
        ); // no evade
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle); // the benefit's target
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the sacrifice was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost paid ⇒ the opponent's Lv.5 was deleted"
        );
    }

    // §15-7-5 (ruling 99): the sacrifice is offered when the opponent fields nothing at Lv.5 or
    // lower — the delete half then finds nothing. The own Digimon really dies (a player may want it
    // in the trash), the Lv.6 survives, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_sacrifice_gate_is_offered_with_no_eligible_opponent() {
        let reg = Registry::new(vec![&CARD, &OTHER, &LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT2-077".into()];
        g.players[0].battle.push(on_field(1, "T-OTH")); // the payable sacrifice
        g.players[1].battle.push(on_field(11, "T-LV6")); // Lv.6 — never a target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the sacrifice is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);

        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::Idle,
            "the delete half asks nothing — no Lv.5-or-lower opponent"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost really was paid"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 survives"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // No own OTHER Digimon (only Kimeramon itself) → the clause is skipped with no prompt.
    #[test]
    fn no_other_digimon_skips_clause() {
        let reg = Registry::new(vec![&CARD, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT2-077".into()];
        g.players[1].battle.push(on_field(10, "T-LV5"));
        let mut e = Engine::new(g, &reg);
        // No friendly OTHER Digimon → the [On Play] resolves straight to Idle (Kimeramon entered).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "opp untouched"
        );
    }
}
