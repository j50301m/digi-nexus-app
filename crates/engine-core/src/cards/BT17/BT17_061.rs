//! BT17-061 Goblimon（ゴブリモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Demon].
//! Digivolve: Purple/Green Lv.2: Cost 0.
//! [Effect] [On Play] By deleting 1 of your other Digimon, delete 1 of your opponent's level 4 or
//!   lower Digimon.
//! [Inherited] ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!   battled.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_061::COST_GATE;
use crate::decision::prompt::catalog::bt17_061::SACRIFICE_PICK;
use crate::decision::prompt::catalog::bt17_061::TARGET_PICK;

const ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let me = ctx.self_iid.clone();
            // "your OTHER Digimon" — exclude self.
            let own: Vec<Iid> = ctx.all_digimons(Filter::your_digimon().exclude(me));
            // §15-7 optional cost: can't pay with no other Digimon → the gate isn't offered.
            if own.is_empty() {
                return Vec::new();
            }
            own
        },
        prompt: &SACRIFICE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(
            match ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(4),
                false,
                &TARGET_PICK,
            )? {
                Some(target) => Outcome::Sequence(vec![Op::Delete { iid: target }]),
                None => Outcome::Nothing,
            },
        )
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT17-061",
    name: "ゴブリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DEMON],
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
            "[On Play] By deleting 1 of your other Digimon, delete 1 of your opponent's level 4 or lower Digimon.",
            "【登場時】他の自分のデジモン1体を消滅させることで、Lv.4以下の相手のデジモン1体を消滅させる。",
            "【登場時】消滅我方1隻其他的數碼寶貝，並消滅對方1隻Lv.4以下的數碼寶貝。",
            "【登场时】可消灭我方的另1只数码宝贝，并消灭对方1只等级不高于Lv.4的数码宝贝。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OWN: CardDef = CardDef {
        number: "T-OWN",
        name: "Ownmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 50;
        g
    }

    // [On Play]: sacrifice an own Digimon → delete an opponent Lv4 Digimon (the Lv5 is not a target).
    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the sacrifice evades ⇒ the "by deleting 1 of your other Digimon" cost was
    // not executed ⇒ the opponent's Lv.4 Digimon is NOT deleted.
    #[test]
    fn an_evaded_sacrifice_withholds_the_opponent_deletion() {
        let reg = Registry::new(vec![&CARD, &EVADER, &OPP4, &OPP5]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-EVA"]));
        g.players[0].hand = vec!["BT17-061".into()];
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    panic!("no target may be asked when the cost went unpaid: {options:?}")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 30, "decision loop did not settle");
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
            "§15-7-2: the cost was not executed ⇒ the opponent's Lv.4 survives"
        );
    }

    #[test]
    fn on_play_sacrifices_own_and_deletes_opp_le4() {
        let reg = Registry::new(vec![&CARD, &OWN, &OPP4, &OPP5]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-OWN"])); // sacrifice fodder
        g.players[0].hand = vec!["BT17-061".into()];
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        g.players[1].battle.push(inst(11, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The sacrifice pick (own Digimon) and the target pick (opponent Lv≤4) are both
                // single-iid picks: answer with the first legal option's iid.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the own sacrifice was deleted (the cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv4 opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv5 opponent Digimon was NOT a legal target"
        );
    }

    // No other Digimon → the optional "by deleting" cost can't be paid → no effect.
    #[test]
    fn on_play_no_other_digimon_does_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP4]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT17-061".into()];
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no sacrifice available → the opponent Digimon survives"
        );
    }

    // Inherited ＜Retaliation＞ granted to the carrier while Goblimon is a digivolution card.
    #[test]
    fn inherited_grants_retaliation_to_carrier() {
        let reg = Registry::new(vec![&CARD, &OWN]);
        let mut g = base_game();
        // Goblimon buried under Ownmon → its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT17-061", "T-OWN"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
