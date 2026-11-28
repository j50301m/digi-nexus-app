//! BT6-071 Kinkakumon（キンカクモン） — Purple Digimon, Lv.4, DP 5000, play cost 4, Champion, [Demon], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [When Attacking] You may trash 1 card in your hand to delete 1 of your opponent's
//!            level 3 Digimon.
//! Security: (none)
//!
//! inherited `[When Attacking]` (`When::WhenAttacking`): "you may trash 1 hand card to delete 1
//! opponent level-3 Digimon" — a §15-7 optional cost. §15-7-5: offered whenever a hand card exists to
//! trash; whether a level-3 target exists is not part of that. A labeled yes/no gate, then
//! the mandatory hand pick + the mandatory level-3 target pick. Op order `[TrashFromHand, Delete]`
//! keeps the cost first.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_071::ATTACK_GATE;
use crate::decision::prompt::catalog::bt6_071::DELETE_PICK;
use crate::decision::prompt::catalog::bt6_071::TRASH_PICK;

const WHEN_ATTACKING_TRASH_TO_DELETE_STAGES: EffectStage = EffectStage::If {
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
        offer: CostOffer::Optional(&ATTACK_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(victim) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().min_level(3).max_level(3),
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
    number: "BT6-071",
    name: "キンカクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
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
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] You may trash 1 card in your hand to delete 1 of your opponent's level 3 Digimon.",
            "【アタック時】自分の手札を1枚破棄することで、Lv.3の相手のデジモン1体を消滅させる。",
            "【攻擊時】廢除我方手牌1張，並消滅對方1隻Lv.3的數碼寶貝。",
            "【攻击时】可丢弃我方的1张手牌，并消灭对方1只Lv.3的数码宝贝。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_ATTACKING_TRASH_TO_DELETE_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP_LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    // Inherited [When Attacking]: the host (with Kinkakumon buried) attacks → opt in, trash 1 hand
    // card → delete the opponent's level-3 Digimon.
    #[test]
    fn inherited_when_attacking_trash_to_delete_lv3() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP_LV3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        // Host (iid 1) with Kinkakumon as a digivolution card; it attacks the player.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-071", "T-HOST"]));
        g.players[0].hand = vec!["T-F".into()];
        g.players[1].battle.push(stack_of(10, &["T-LV3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
            "the Lv.3 opponent was deleted"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-F"),
            "the hand card was trashed"
        );
    }

    // §15-7-5 (ruling 99): with a hand card to trash the gate is offered even when the opponent has
    // no level-3 Digimon to delete. Opting in really trashes the hand card, the delete half finds
    // nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_trash_gate_is_offered_with_no_level_three_target() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP_LV3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-071", "T-HOST"]));
        g.players[0].hand = vec!["T-F".into()];
        g.players[1].security = vec!["T-F".into()]; // nothing on the opponent's board at all
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-F"),
            "the cost really was paid — the hand card is in the trash"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
