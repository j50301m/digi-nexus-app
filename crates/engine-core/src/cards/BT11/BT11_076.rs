//! BT11-076 Ignitemon（イグニートモン）.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_076::COST_GATE;

use crate::decision::prompt::catalog::bt11_076::COST_PICK;
use crate::decision::prompt::catalog::bt11_076::VICTIM_PICK;

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.self_iid.clone().is_none() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon().exclude(ctx.self_iid.clone()))
            },
            prompt: &COST_PICK,
            read: Some(DeletedFactKind::Level),
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(paid) = input.paid() else {
                return Ok(Outcome::Nothing);
            };
            let applied = paid.applied();
            let Some(sacrifice) = applied.deleted_iids().next() else {
                return Ok(Outcome::Nothing);
            };

            let cap = applied.deleted_level(sacrifice);
            if !cap.exists() {
                return Ok(Outcome::Nothing);
            }
            let victims =
                ctx.all_digimons(Filter::opponent_digimon().suspended(false).max_level(cap));
            if victims.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(
                match ctx
                    .pick_from_iids_prompt(victims, 1, 1, &VICTIM_PICK)?
                    .into_iter()
                    .next()
                {
                    Some(victim) => Outcome::Sequence(vec![Op::Delete { iid: victim }]),
                    None => Outcome::Nothing,
                },
            )
        }),
    }),
};

fn inherited_play_by_effect(ctx: &Ctx) -> RunResult {
    if !ctx.event.effect_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        // "When YOU play a Digimon by an effect" — own side. [All Turns] (no turn gate).
        if player != ctx.controller {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-076",
    name: "イグニートモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from Lv.2 w/[Xros Heart] in traits.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE_MAN, crate::TypeTrait::XROS_HEART],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When you play a Digimon by an effect, gain 1 memory.",
                "【お互いのターン】[ターンに1回]効果で自分のデジモンが登場したとき、メモリー+1。",
                "【雙方回合】［每回合1次］我方數碼寶貝因效果登場時，記憶體+1。",
                "【双方的回合】[每回合1次]当我方的数码宝贝通过效果登场时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By deleting 1 of your other Digimon, delete 1 of your opponent's unsuspended Digimon with a level less than or equal to the deleted Digimon's level.",
                "【アタック時】他の自分のデジモン1体を消滅させることで、消滅したデジモンのLv.以下のアクティブ状態の相手のデジモン1体を消滅させる。",
                "【攻擊時】消滅我方1隻其他的數碼寶貝，並消滅對方1隻低於已消滅數碼寶貝Lv.活動狀態的數碼寶貝。",
                "【攻击时】可消灭我方的另1只数码宝贝，并消灭对方1只等级不高于被消灭数码宝贝且处于活跃状态的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_play_by_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5), // a high-level sacrifice → wide cap
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-OL",
        name: "OppLowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OH",
        name: "OppHighmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Attacking]: delete a Lv.5 ally (cost) → delete a Lv.4 unsuspended opponent (≤5); a Lv.6
    // or a suspended opponent is NOT eligible.
    #[test]
    fn attack_deletes_ally_then_low_level_unsuspended_opponent() {
        static CHANGING: CardDef = CardDef {
            number: "T-CHANGING",
            name: "Changing",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::WouldBeDeletedSelf,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::DeDigivolve {
                                iid: ctx.self_iid.clone().expect("subject"),
                                max: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ALLY, &OPP_LOW, &OPP_HIGH, &CHANGING]);
        for changes_before_deletion in [false, true] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT11-076"], false)); // Ignitemon (attacker)
            g.players[0].battle.push(inst(
                2,
                if changes_before_deletion {
                    &["T-ALLY", "T-CHANGING"]
                } else {
                    &["T-ALLY"]
                },
                false,
            ));
            g.players[1].battle.push(inst(10, &["T-OL"], false)); // Lv.4 unsuspended → eligible
            g.players[1].battle.push(inst(11, &["T-OH"], false)); // Lv.6 → NOT eligible (level > 5)
            g.players[1].battle.push(inst(12, &["T-OL"], true)); // Lv.4 SUSPENDED → NOT eligible
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                        e.answer_choice(Answer::Iids(vec![2])) // sacrifice the ally
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        // victim pick: only iid 10 should be eligible (Lv.4 unsuspended).
                        assert_eq!(
                            options,
                            vec![10],
                            "only the Lv.4 unsuspended opponent is a victim"
                        );
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(1)),
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert!(
                c.players[0].battle.iter().all(|i| i.iid != 2),
                "the ally was deleted (cost paid)"
            );
            assert!(
                c.players[1].battle.iter().all(|i| i.iid != 10),
                "the Lv.4 unsuspended opponent deleted"
            );
            assert!(
                c.players[1].battle.iter().any(|i| i.iid == 11),
                "the Lv.6 opponent survives"
            );
            assert!(
                c.players[1].battle.iter().any(|i| i.iid == 12),
                "the suspended opponent survives"
            );
        }
    }

    // A Lv.5 ＜Evade＞ ally: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADE_ALLY: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the sacrifice evades ⇒ the "by deleting 1 of your other Digimon" cost was
    // not executed ⇒ NO opponent Digimon is deleted (the victim pick is never even asked).
    #[test]
    fn evaded_sacrifice_withholds_the_victim_deletion() {
        let reg = Registry::new(vec![&CARD, &EVADE_ALLY, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-076"], false));
        g.players[0].battle.push(inst(2, &["T-EVA"], false));
        g.players[1].battle.push(inst(10, &["T-OL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    panic!("no victim pick may be asked when the cost went unpaid: {options:?}")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // the ＜Evade＞ offer
            };
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "§15-7-2: the cost was not executed ⇒ the opponent's Digimon is not deleted"
        );
    }

    // No OTHER Digimon to sacrifice → the [When Attacking] box does nothing (can't pay the cost).
    #[test]
    fn no_other_digimon_no_effect() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-076"], false)); // only Ignitemon (no other ally)
        g.players[1].battle.push(inst(10, &["T-OL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no sacrifice ⇒ no opponent delete"
        );
    }

    static HOST76: CardDef = CardDef {
        number: "T-HOST76",
        name: "Hostmon76",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Main] Digimon whose effect plays a free Digimon from the deck top (an effect-driven play).
    static PLAYER76: CardDef = CardDef {
        number: "T-PLY76",
        name: "Playmon76",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::DeckTop,
                            index: ctx.game.deck_len(ctx.controller).saturating_sub(1),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // inherited [All Turns][OPT] `When::WhenPlayedByEffect`: Ignitemon must be BURIED for
    // ActiveAt::Inherited to be live. An effect-driven Digimon play gains 1 memory.
    #[test]
    fn inherited_gains_memory_on_effect_driven_play() {
        let reg = Registry::new(vec![&CARD, &HOST76, &PLAYER76, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["BT11-076", "T-HOST76"], false));
        g.players[0].battle.push(inst(2, &["T-PLY76"], false));
        g.players[0].deck = vec!["T-OL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "inherited box gained 1 memory when a Digimon was played by an effect"
        );
    }

    #[test]
    fn declining_the_delete_cost_preserves_ally_and_continues_attack() {
        let reg = Registry::new(vec![&CARD, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["BT11-076"], false), inst(2, &["T-ALLY"], false)];
        g.players[1].security = vec!["BT11-076".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 2));
        assert_eq!(e.committed().players[1].security.len(), 1);
        assert_eq!(
            e.events()
                .iter()
                .filter(|ev| matches!(ev, ClientEvent::AttackDeclared { .. }))
                .count(),
            1
        );
    }
}
