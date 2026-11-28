//! BT18-086 Lucemon: Larva（ルーチェモン：ラルバ） — Digimon / White / Lv.6 / DP 0 / play cost 6 / Mega / Virus / [Demon God].
//! Digivolve: (none printed).
//! Effect: [Security] You may play 1 [Lucemon] from your trash without paying the cost.
//!         [Breeding] [All Turns] When any of your [Lucemon: Satan Mode] would leave the battle area, by
//!           moving this Digimon to the battle area, they don't leave.
//!         [All Turns] While you have a non-white Digimon with [Lucemon] in its name, none of your 0 DP
//!           Digimon can be deleted.
//! Inherited: (none)
//! Security: (the [Security] box above)
//! Q&A: Q3044 — the [All Turns] effect prevents ALL of your 0-DP Digimon from being deleted, from
//!      EFFECTS and from the RULES (incl. the §17 0-DP rule check and a battle loss). Q6242 — a checked
//!      [Security] effect activates, then the card battles.
//!
//! The breeding rescue covers every qualifying simultaneous leaver (Q7203).

use crate::card_query::catalog::bt18_086 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_086::RESCUE_GATE;

static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                true && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller
                        && d.is_digimon
                        && d.matches_name(&query::NAME_EXACT_1)
                })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RESCUE_GATE),
        payment: CostPlan::One(CostPart::MoveThisBreedingToBattle),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

use crate::decision::prompt::catalog::bt18_086::SEC_PLAY_GATE;

/// §2-3-1-2: the card named exactly [Lucemon].
fn is_lucemon(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

/// `[Security]`: you may play 1 [Lucemon] from your trash for free.
fn security_play_lucemon(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], is_lucemon, &SEC_PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT18-086",
    name: "ルーチェモン：ラルバ",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(0),
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::DEMON_GOD],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(|card| card.is_digimon() && card.dp().equal_to(0)),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.game.battle(pctx.controller).any(|inst| {
                    top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|card| {
                        card.is_digimon()
                            && card.matches_name(&query::PRINTED_2)
                            && !card.has_color(Color::White)
                    })
                })
            },
            grants: &[Modifier::Immune(Immunity::Deletion)],
        },
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Lucemon] from your trash without paying the cost.",
                "【セキュリティ】自分のトラッシュから、「ルーチェモン」1枚をコストを支払わずに登場できる。",
                "【安全區】從我方廢卡區中，1張「光明獸」不需耗費消耗值即可登場。",
                "【安防】可以从我方的废弃区中，不支付费用登场1张“光明兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Breeding] [All Turns]",
                "[育成]【お互いのターン】",
                "[育成]【雙方回合】",
                "[养成]【双方的回合】",
            )),
            text: PromptText::new(
                "[Breeding] [All Turns] When any of your [Lucemon: Satan Mode] would leave the battle area, by moving this Digimon to the battle area, they don't leave.",
                "[育成]【お互いのターン】自分の「ルーチェモン：サタンモード」がバトルエリアを離れるとき、このデジモンをバトルエリアに移動させることで、離れない。",
                "[育成]【雙方回合】我方的「光明獸：撒旦型態」即將離開戰鬥區時，將此數碼寶貝移動到戰鬥區，即不會離開。",
                "[养成]【双方的回合】当我方的“光明兽：撒旦形态”将要离开战斗区时，可将此数码宝贝移动到战斗区，并使该数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_lucemon(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::BreedingTop,
                uses_per_turn: 0,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LUCEMON: CardDef = CardDef {
        number: "T-LUC",
        name: "ルーチェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static SATAN: CardDef = CardDef {
        number: "T-SATAN",
        name: "ルーチェモン：サタンモード",
        card_type: CardType::Digimon,
        dp: CardNumber::new(15000),
        level: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static DELETE_PAIR: CardDef = CardDef {
        number: "T-DELETE-PAIR",
        name: "Delete pair",
        card_type: CardType::Digimon,
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(
                        crate::SimultaneousData::Delete {
                            targets: vec![ctx.game.test_reference(1), ctx.game.test_reference(2)],
                        }
                        .into_ops(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn rescue_moves_the_carrier_once_and_protects_the_whole_batch() {
        let reg = Registry::new(vec![&CARD, &SATAN, &DELETE_PAIR]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle = vec![inst(1, &["T-SATAN"]), inst(2, &["T-SATAN"])];
        g.players[0].breeding = vec![inst(3, &["T-SATAN"]), inst(4, &["BT18-086"])];
        g.players[0].hand = vec!["T-DELETE-PAIR".into()];
        let mut engine = Engine::new(g, &reg);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let g = engine.committed();
        assert!(g.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(g.players[0].battle.iter().any(|i| i.iid == 2));
        assert_eq!(
            g.players[0]
                .breeding
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![3]
        );
        assert!(
            g.players[0].battle.iter().any(|i| i.iid == 4),
            "Larva's ordinary passive protects itself once it reaches battle"
        );
    }

    #[test]
    fn an_unsuccessful_move_cannot_pay_for_a_rescue() {
        let reg = Registry::new(vec![&CARD, &SATAN, &DELETE_PAIR]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle = vec![inst(1, &["T-SATAN"]), inst(2, &["T-SATAN"])];
        g.players[0].breeding = vec![inst(4, &["BT18-086"])];
        g.players[0].hand = vec!["T-DELETE-PAIR".into()];
        g.cant_move_digimon_under_dp_by_effect = Some((0, 6000));
        let mut engine = Engine::new(g, &reg);
        let mut result = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
        for _ in 0..4 {
            if result != StepResult::AwaitDecision {
                break;
            }
            result = engine.answer_choice(Answer::Bool(true));
        }
        assert_eq!(result, StepResult::Idle);
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .all(|i| i.iid != 1 && i.iid != 2)
        );
        assert_eq!(engine.committed().players[0].breeding[0].iid, 4);
    }

    #[test]
    fn zero_dp_protection_blocks_effect_rule_and_battle_deletion() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &ATTACKER, &DELETE_PAIR]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle = vec![
            inst(1, &["BT18-086"]),
            inst(2, &["BT18-086"]),
            inst(3, &["T-LUC"]),
        ];
        g.players[0].hand.push("T-DELETE-PAIR".into());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 1));
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 2));
        assert!(e.committed().players[0].trash.is_empty());

        let mut g = e.committed().clone();
        g.turn = 1;
        g.memory = -5;
        g.players[0].battle[0].suspended = true;
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        for _ in 0..20 {
            if result != StepResult::AwaitDecision {
                break;
            }
            result = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(result, StepResult::Idle);
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 1));
    }

    #[test]
    fn protection_reads_current_dp_color_and_zone_for_each_recipient() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &ATTACKER]);
        let mut g = Game::new();
        g.players[0].battle = vec![
            inst(1, &["BT18-086"]),
            inst(2, &["T-LUC"]),
            inst(3, &["T-ATK"]),
        ];
        g.players[1].battle.push(inst(10, &["BT18-086"]));
        let protected = |g: &Game, iid| {
            crate::collect_modifiers(g, &reg, iid).contains(&Modifier::Immune(Immunity::Deletion))
        };
        assert!(protected(&g, 1));
        assert!(!protected(&g, 3));
        assert!(!protected(&g, 10));
        g.players[0].battle[2].buffs_mut().push(Buff::rule(
            BuffKind::Dp(-6000),
            crate::DurationData::Permanent,
        ));
        assert!(protected(&g, 3), "effective zero, not printed DP");
        g.players[0].battle[2].buffs_mut().push(Buff::rule(
            BuffKind::Dp(1000),
            crate::DurationData::Permanent,
        ));
        assert!(
            !protected(&g, 3),
            "protection lapses immediately above zero"
        );
        g.players[0].battle[1].buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::White),
            crate::DurationData::Permanent,
        ));
        assert!(
            !protected(&g, 1),
            "a currently white Lucemon does not enable the gate"
        );
        g.players[0].battle[1].buffs_mut().clear();
        let source = g.players[0].battle.remove(0);
        g.players[0].breeding.push(source);
        g.players[0].battle[1].buffs_mut().clear();
        g.players[0].battle[1].buffs_mut().push(Buff::rule(
            BuffKind::Dp(-6000),
            crate::DurationData::Permanent,
        ));
        assert!(
            !protected(&g, 3),
            "ordinary persistent text is inactive in breeding"
        );
    }

    // [Security]: when checked, you may play 1 [Lucemon] from your trash for free.
    #[test]
    fn security_plays_lucemon_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent (p1) attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK"])); // the attacker
        g.players[0].security = vec![SecCard {
            card: "BT18-086".into(),
            faceup: false,
        }];
        g.players[0].trash = vec!["T-LUC".into()]; // a [Lucemon] in p0's trash to play for free
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut offered = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                offered = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    offered = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            offered,
            "the [Security] play offer fired when Larva was checked"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LUC")),
            "a [Lucemon] was played from the trash for free"
        );
    }
}
