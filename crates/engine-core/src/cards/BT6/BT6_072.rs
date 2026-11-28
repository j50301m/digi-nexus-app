//! BT6-072 Ogremon（オーガモン） — Purple Digimon, Lv.4, DP 4000, play cost 5, Champion, [Demon], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: [On Play] You may trash 1 card in your hand to delete 1 of your opponent's level 4 or
//!         lower Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! effect[0] `[On Play]` (`When::OnPlay`): "you may trash 1 hand card to delete 1 opponent Lv.≤4
//! Digimon" — a §15-7 optional cost (Q1463: an empty hand can't pay → no activation). §15-7-5:
//! offered whenever a hand card exists to trash; whether a Lv.≤4 target exists is not part of that.
//! A labeled yes/no gate, then the mandatory hand pick + mandatory target pick.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_072::DELETE_PICK;
use crate::decision::prompt::catalog::bt6_072::PLAY_GATE;
use crate::decision::prompt::catalog::bt6_072::TRASH_PICK;

const ON_PLAY_TRASH_TO_DELETE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        if false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLAY_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(victim) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(4),
                false,
                &DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT6-072",
    name: "オーガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
            "[On Play] You may trash 1 card in your hand to delete 1 of your opponent's level 4 or lower Digimon.",
            "【登場時】自分の手札を1枚破棄することで、Lv.4以下の相手のデジモン1体を消滅させる。",
            "【登場時】廢除我方手牌1張，並消滅對方1隻Lv.4以下的數碼寶貝。",
            "【登场时】可丢弃我方的1张手牌，并消灭对方1只Lv.3的数码宝贝。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_TRASH_TO_DELETE_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: opt in, trash 1 hand card → delete 1 opponent Lv.≤4 (the Lv.5 is not targetable).
    #[test]
    fn on_play_trash_to_delete_le4() {
        let reg = Registry::new(vec![&CARD, &OPP_LV4, &OPP_LV5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.players[0].hand = vec!["BT6-072".into(), "T-F".into()];
        g.players[1].battle.push(stack_of(10, &["T-LV4"]));
        g.players[1].battle.push(stack_of(11, &["T-LV5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.4 opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.5 untouched"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-F"),
            "hand card trashed"
        );
    }

    // Q1463: empty hand → cannot activate (no gate, no delete).
    #[test]
    fn empty_hand_no_activation() {
        let reg = Registry::new(vec![&CARD, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.players[0].hand = vec!["BT6-072".into()]; // only Ogremon — empties after the play
        g.players[1].battle.push(stack_of(10, &["T-LV4"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no hand card to pay the cost → no decision"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent untouched"
        );
    }

    // §15-7-5 (ruling 99): with a hand card to trash the gate is offered even when every opponent
    // Digimon is out of range. Opting in really trashes the hand card, the delete half finds
    // nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_trash_gate_is_offered_with_only_out_of_range_targets() {
        let reg = Registry::new(vec![&CARD, &OPP_LV4, &OPP_LV5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.players[0].hand = vec!["BT6-072".into(), "T-F".into()];
        g.players[1].battle.push(stack_of(11, &["T-LV5"])); // only a Lv.5 — never a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision, "the gate is still offered");
        let d = e.decision().expect("decision").clone();
        assert!(
            matches!(d.kind, DecisionKind::YesNo | DecisionKind::Optional { .. })
                && d.prompt.intent == PickIntent::MayActivate,
            "it is the activation gate"
        );
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-F"),
            "the cost really was paid — the hand card is in the trash"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 is untouched"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
