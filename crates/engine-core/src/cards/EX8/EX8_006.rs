//! EX8-006 DemiMeramon（プチメラモン） — Purple Digi-Egg, Lv.2, In-Training, [Flame]/[NSo].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [When Attacking] [Once Per Turn] If this Digimon has the [NSo] trait, by trashing 1
//!            card in your hand, delete 1 of your opponent's level 3 Digimon.
//! Security: (none)
//!
//! References: §15-7, §15-7-4, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_006::DELETE_GATE;
use crate::decision::prompt::catalog::ex8_006::DELETE_PICK;
use crate::decision::prompt::catalog::ex8_006::TRASH_HAND_PICK;

/// `[When Attacking][Once Per Turn]`: if the carrier has [NSo], by trashing 1 hand card, delete 1
/// opponent level-3 Digimon.
const WHEN_ATTACKING_DELETE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };

        if top_card_def(ctx.game, ctx.registry, me)
            .is_none_or(|d| !crate::card_query::catalog::ex8_006::TRAIT_EXACT_1.matches(&d))
        {
            return false;
        }

        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DELETE_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_HAND_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            if let Some(target) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().min_level(3).max_level(3),
                false,
                &DELETE_PICK,
            )? {
                ops.push(Op::Delete { iid: target });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX8-006",
    name: "プチメラモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::FLAME, crate::TypeTrait::NSO],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] If this Digimon has the [NSo] trait, by trashing 1 card in your hand, delete 1 of your opponent's level 3 Digimon.",
            "【アタック時】[ターンに1回]このデジモンが特徴に「NSo」を持つなら、自分の手札1枚を破棄することで、Lv.3の相手のデジモン1体を消滅させる。",
            "【攻擊時】［每回合1次］若此數碼寶貝擁有「NSo」特徵，廢除我方手牌1張，並消滅對方1隻Lv.3的數碼寶貝。",
            "【攻击时】[每回合1次]若此数码宝贝拥有“NSo”特征，则可丢弃我方的1张手牌，并消灭对方1只Lv.3的数码宝贝。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            stages: &WHEN_ATTACKING_DELETE_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier over DemiMeramon — an [NSo] Lv.3 Digimon (so "this Digimon has [NSo]" holds).
    static NSO_HOST: CardDef = CardDef {
        number: "T-NSOH",
        name: "NsoHostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // A carrier WITHOUT [NSo] (the gate fails).
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PLH",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent LEVEL-3 Digimon (the delete target).
    static FOE3: CardDef = CardDef {
        number: "T-FOE3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent level-4 Digimon (NOT a target — level gate).
    static FOE4: CardDef = CardDef {
        number: "T-FOE4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g
    }

    // [NSo] carrier + a hand card + a level-3 opponent → trash 1 hand card, delete the level-3 (the
    // level-4 survives). Revert-sensitive: without the body neither the trash nor the delete happens.
    #[test]
    fn nso_carrier_trashes_hand_and_deletes_level3() {
        let reg = Registry::new(vec![&CARD, &NSO_HOST, &FOE3, &FOE4, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-006", "T-NSOH"])); // DemiMeramon under the [NSo] attacker
        g.players[0].hand = vec!["T-FILL".into()]; // the cost card
        g.players[1].battle.push(inst(10, &["T-FOE3"])); // level 3 → the delete target
        g.players[1].battle.push(inst(11, &["T-FOE4"])); // level 4 → never a target
        g.players[1].security = vec!["T-FOE3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash the hand card
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "the hand card was trashed as the cost"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the cost card is in the trash"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the level-3 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-4 opponent survives"
        );
    }

    // §15-7-4: trashing a hand card is the player's choice — declining the labeled gate keeps the
    // card and deletes nothing. §15-7-5: with no level-3 opponent the gate is still offered and the
    // cost is really paid.
    #[test]
    fn the_gate_is_declinable_and_offered_without_a_level3_target() {
        let reg = Registry::new(vec![&CARD, &NSO_HOST, &FOE3, &FOE4, &FILLER]);
        // Decline: the hand card stays, the level-3 survives.
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-006", "T-NSOH"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE3"]));
        g.players[1].security = vec!["T-FOE3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&DELETE_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELETE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the hand-trash cost was offered as a gate");
        {
            let c = e.committed();
            assert!(
                c.players[0].hand.iter().any(|x| x == "T-FILL"),
                "declined → the hand card stays"
            );
            assert!(
                c.players[1].battle.iter().any(|i| i.iid == 10),
                "declined → the level-3 opponent survives"
            );
        }

        // §15-7-5: only a level-4 opponent — the gate is still offered and paying it really trashes.
        let mut g2 = base_game();
        g2.players[0].battle.push(inst(1, &["EX8-006", "T-NSOH"]));
        g2.players[0].hand = vec!["T-FILL".into()];
        g2.players[1].battle.push(inst(11, &["T-FOE4"])); // level 4 — never a delete target
        g2.players[1].security = vec!["T-FOE3".into()];
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate2 = false;
        let mut guard2 = 0;
        while r2 == StepResult::AwaitDecision && guard2 < 25 {
            guard2 += 1;
            let d = e2.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e2)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&DELETE_GATE)
            {
                saw_gate2 = true;
            }
            r2 = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELETE_GATE)
                    {
                        saw_gate2 = true;
                    }
                    e2.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e2.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e2.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e2.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate2, "the gate is offered with no level-3 target");
        let c2 = e2.committed();
        assert!(
            c2.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the cost really was paid"
        );
        assert!(
            c2.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-4 opponent was never a target"
        );
    }

    // No hand card → the mandatory cost cannot be paid → no delete (revert-proof cost gate). The
    // level-3 opponent survives.
    #[test]
    fn no_effect_when_hand_empty() {
        let reg = Registry::new(vec![&CARD, &NSO_HOST, &FOE3]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-006", "T-NSOH"]));
        g.players[0].hand = Vec::new(); // no hand card to pay
        g.players[1].battle.push(inst(10, &["T-FOE3"]));
        g.players[1].security = vec!["T-FOE3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "empty hand → the cost cannot be paid → no deletion"
        );
    }

    // Carrier WITHOUT [NSo] → the trait gate fails, no cost paid, no delete (revert-proof gate).
    #[test]
    fn no_effect_when_carrier_lacks_nso() {
        let reg = Registry::new(vec![&CARD, &PLAIN_HOST, &FOE3, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-006", "T-PLH"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE3"]));
        g.players[1].security = vec!["T-FOE3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0].hand.is_empty(),
            "no [NSo] → the cost card is NOT trashed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no [NSo] → no deletion"
        );
    }
}
