//! EX5-046 Targetmon（ターゲットモン） — Digimon / Black·Yellow / Lv.4 / DP 3000 / play 3 / Champion / Virus /
//!   [Puppet].
//! Digivolve: Black·Yellow Lv.3: Cost 3 (§4-24 dump row `["black","yellow"]` = TWO single-colour OR
//!   lines).
//! [Effect]
//!   ＜Blocker＞
//!   [On Deletion] By trashing 1 card with [Etemon] or [Sukamon] in its name in your hand, return
//!     this card to the hand.
//!   (Rule) Name: Also treated as having [Etemon] and [Sukamon].
//! [Inherited]
//!   [All Turns] When this Digimon would be deleted, by deleting 1 other Digimon with [Sukamon] in
//!     its name, prevent that deletion.
//! [Security] (none)
//!
//! References: §15-14-1, §15-7, §15-7-2.

use crate::card_query::catalog::ex5_046 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_046::COST_PICK;
use crate::decision::prompt::catalog::ex5_046::PREVENT_COST_PICK;
use crate::decision::prompt::catalog::ex5_046::PREVENT_GATE;

/// "[Etemon] or [Sukamon] in its name" (alias-aware).
fn etemon_or_sukamon_name(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_ETEMON.matches(&d) || query::PRINTED_1.matches(&d)
}
/// A field Digimon whose name contains [Sukamon] (alias-aware) — used by the inherited prevent cost.
fn sukamon_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.matches_name(&query::PRINTED_1)
}

/// `[On Deletion]`: by trashing 1 [Etemon]/[Sukamon]-name hand card, return this Targetmon to hand.
static ON_DELETION_RETURN_SELF_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_PICK),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| etemon_or_sukamon_name(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        {
            let Some(return_idx) = ctx.deleted_card_trash_index() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![return_idx],
            }]))
        }
    }),
});

/// Inherited `[All Turns]` self-prevent: when this Digimon would be deleted, by deleting 1 OTHER
/// [Sukamon]-name Digimon (either side), prevent that deletion.
static INHERITED_WOULD_BE_DELETED_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBeDeleted { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // self-keyed
        }
        // §15-7-2: the cost is "delete 1 OTHER [Sukamon] Digimon" (excluding the leaver itself); an
        // opponent's [Sukamon] is a valid cost target (either side).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return vec![];
                };
                ctx.all_digimons(Filter::any_digimon())
                    .into_iter()
                    .filter(|i| {
                        *i != me
                            && top_card_def(ctx.game, ctx.registry, i)
                                .is_some_and(|d| sukamon_digimon(&d))
                    })
                    .collect()
            },
            read: None,
            prompt: &PREVENT_COST_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX5-046",
    name: "ターゲットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed "Black·Yellow Lv.3 cost 3" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    also_having: &["エテモン", "スカモン"],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] By trashing 1 card with [Etemon] or [Sukamon] in its name in your hand, return this card to the hand.",
                "【消滅時】自分の手札から、名称に「エテモン」/「スカモン」を含むカード1枚を破棄することで、このカードを手札に戻す。",
                "【消滅時】從我方手牌中，廢除1張名稱包含「悟空獸」/「大便獸」的卡片，並將這張卡片放回手牌。",
                "【消灭时】可从我方的手牌中，丢弃1张名称中包含“猿猴兽”/“大便兽”的卡牌，并将此卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would be deleted, by deleting 1 other Digimon with [Sukamon] in its name, prevent that deletion.",
                "【お互いのターン】このデジモンが消滅するとき、名称に「スカモン」を含む他のデジモン1体を消滅させることで、消滅しない。",
                "【雙方回合】此數碼寶貝將消滅時，消滅1隻其他名稱包含「大便獸」的數碼寶貝，即不會消滅。",
                "【双方的回合】当此数码宝贝将要被消灭时，可消灭另1只名称中包含“大便兽”的数码宝贝，并使此数码宝贝不会被消灭。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_DELETION_RETURN_SELF_STAGES,
            },
        ),
        // [Inherited] [All Turns] self-prevent (§15-14-1 OPT so a single Sukamon can't re-prevent
        // within one resolution).
        Effect::staged(
            When::WouldBeDeleted,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_WOULD_BE_DELETED_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ETEMON: CardDef = CardDef {
        number: "T-ETE",
        name: "エテモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static SUKAMON: CardDef = CardDef {
        number: "T-SUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static THIEF: CardDef = CardDef {
        number: "T-THIEF",
        name: "Thiefmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveToHand {
                            player: 0,
                            zone: CardZone::Trash,
                            indices: vec![0],
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn optional_on_deletion_cost_can_be_declined_after_restore() {
        let reg = Registry::new(vec![&CARD, &ETEMON, &DELETER]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 5;
        game.turn_count = 3;
        game.players[0].battle.push(inst(1, &["EX5-046"]));
        game.players[0].battle.push(inst(2, &["T-DEL"]));
        game.players[0].hand = vec!["T-ETE".into(); 2];
        game.ensure_next_iid(3);
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        assert_eq!(engine.resume(Answer::Optional(None)), StepResult::Idle);
        let game = engine.committed();
        assert_eq!(game.players[0].hand, vec!["T-ETE".to_string(); 2]);
        assert_eq!(game.players[0].trash, vec!["EX5-046".to_string()]);
        assert!(!game.players[0].battle.iter().any(|card| card.iid == 1));
    }

    #[test]
    fn printed_shape() {
        assert!(
            CARD.properties.contains(&Property::Blocker),
            "printed ＜Blocker＞"
        );
        // §2-3-4-4 (Ver.4.1): having-form counts for in-name reads only, never exact-name reads.
        assert!(
            test_name_contains(&CARD, "エテモン"),
            "treated as having [Etemon] in name"
        );
        assert!(
            test_name_contains(&CARD, "スカモン"),
            "treated as having [Sukamon] in name"
        );
        assert!(
            !test_name_is(&CARD, "スカモン"),
            "not a card WITH THE NAME [Sukamon]"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
    }

    // [On Deletion]: trash an [Etemon]-name hand card, return the deleted Targetmon to the hand.
    #[test]
    fn on_deletion_trashes_cost_and_returns_self() {
        let reg = Registry::new(vec![&CARD, &ETEMON, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // iid 1: Targetmon as its own top → its printed [On Deletion] is live.
        g.players[0].battle.push(inst(1, &["EX5-046"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-ETE".into()]; // the [Etemon]-name cost card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX5-046"),
            "Targetmon returned to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ETE"),
            "the [Etemon] cost card was trashed"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX5-046"),
            "Targetmon left the trash"
        );
    }

    #[test]
    fn on_deletion_returns_the_deleted_copy_after_a_same_number_copy() {
        let reg = Registry::new(vec![&CARD, &ETEMON, &CARRIER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // The pre-existing copy must stay before the deleted stack's under-card. Returning the
        // first same-number card would leave the deleted copy at this position instead.
        g.players[0].trash = vec!["EX5-046".into()];
        g.players[0].battle.push(inst(1, &["T-CAR", "EX5-046"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-ETE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        for _ in 0..15 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["EX5-046", "T-CAR", "T-ETE"],
            "the tracked deleted copy returned; the prior same-number copy stayed put"
        );
    }

    #[test]
    fn on_deletion_departed_source_does_not_pay_or_return_a_copy() {
        let reg = Registry::new(vec![&CARD, &ETEMON, &DELETER, &THIEF]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX5-046"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].battle.push(inst(3, &["T-THIEF"]));
        g.players[0].hand = vec!["T-ETE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => e.answer_choice(Answer::Number(
                    options
                        .iter()
                        .position(|o| o.card == "T-THIEF")
                        .unwrap_or(0) as i32,
                )),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|c| c == "EX5-046"));
        assert!(c.players[0].hand.iter().any(|c| c == "T-ETE"));
    }

    // [On Deletion]: no [Etemon]/[Sukamon]-name cost card in hand → the return does NOT happen.
    #[test]
    fn on_deletion_no_cost_card_is_noop() {
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX5-046"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec![]; // no cost card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX5-046"),
            "no cost → Targetmon stays trashed"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "EX5-046"),
            "not returned"
        );
    }

    // Inherited [All Turns]: a buried Targetmon's carrier is protected by deleting another [Sukamon].
    #[test]
    fn inherited_prevents_deletion_by_deleting_another_sukamon() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &SUKAMON, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // p0's Digimon with Targetmon buried (inherited box live), targeted by an effect delete.
        g.players[0].battle.push(inst(1, &["EX5-046", "T-CAR"]));
        g.players[0].battle.push(inst(2, &["T-SUKA"])); // another [Sukamon] = the prevent cost
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && !options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1])) // the deleter targets the protected carrier
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the prevent
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // delete the other Sukamon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier survived (prevented)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other [Sukamon] was deleted (cost)"
        );
    }

    // §15-7-2 (Q5599): the other [Sukamon] can't be deleted by effects, so the prevention's
    // cost goes unpaid and the carrier is deleted anyway.
    #[test]
    fn an_undeletable_sukamon_lets_the_carrier_be_deleted() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &SUKAMON, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX5-046", "T-CAR"]));
        let mut sac = inst(2, &["T-SUKA"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && !options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 20, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the immune [Sukamon] survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — the carrier was deleted"
        );
    }
}
