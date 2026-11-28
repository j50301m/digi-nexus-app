//! BT23-073 Eater Bit（イーター・ビット） — Digimon / White / (no level) / DP 1000 / play 3 / Eater / [Hudie]/[CS].
//! Digivolve: (none printed).
//! [Effect]
//!   [On Play] Delete 1 of your opponent's level 3 Digimon.
//!   [All Turns] [Once Per Turn] When any of your other Digimon with the [Eater] or [Hudie] trait
//!     would leave the battle area, by deleting this Digimon or placing it as the bottom
//!     digivolution card of your [Mother Eater] in the breeding area, 1 of those Digimon doesn't
//!     leave.
//! [Inherited]
//!   {Breeding} [Your Turn] [Once Per Turn] When any of your Digimon cards with the [Eater] trait
//!     would be played, you may reduce the play costs by 1.
//! [Security] (none)
//! Q&A: Q5349 — (unanswered: stacking this box with BT22-007's inherited rescue; both are separate
//!   `WouldLeaveBoard` responders polled §15-8-5-4 one at a time — the first acceptance prevents
//!   the leave, general principles). Q5350 — a {Breeding} effect works only in the breeding area.

use crate::card_query::catalog::bt23_073 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_073::DELETE_PICK;
use crate::decision::prompt::catalog::bt23_073::MODE_DELETE_SELF;
use crate::decision::prompt::catalog::bt23_073::MODE_PLACE_UNDER;
use crate::decision::prompt::catalog::bt23_073::MODE_PROMPT;
use crate::decision::prompt::catalog::bt23_073::PREVENT_GATE;
use crate::decision::prompt::catalog::bt23_073::REDUCE_GATE;

/// Your breeding-area [Mother Eater] (the place-under cost destination).
fn breeding_mother_eater(ctx: &Ctx) -> Option<Iid> {
    ctx.game
        .breeding(ctx.controller)
        .find(|i| {
            field_top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
        })
        .map(|i| i.iid())
}

/// `[On Play]`: delete 1 opponent Digimon with level EXACTLY 3 (mandatory when a target exists).
fn on_play_delete_level3(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &DELETE_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[All Turns][OPT]`: your OTHER [Eater]/[Hudie] Digimon would leave — by deleting this Digimon OR
/// placing it under your breeding [Mother Eater], it doesn't leave.
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                (Some(m.iid.clone()) != ctx.self_iid.clone())
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && (d.is_digimon
                                && (d.matches_trait(&query::PRINTED_1)
                                    || d.matches_trait(&query::TRAIT_EXACT_2)))
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::Either {
            first: (&MODE_DELETE_SELF, AlternativeCost::DeleteSelf),
            second: (
                &MODE_PLACE_UNDER,
                AlternativeCost::PlaceSelfUnder {
                    destinations: |ctx| breeding_mother_eater(ctx).into_iter().collect(),
                },
            ),
            prompt: &MODE_PROMPT,
        },
        benefit: &EffectStage::Process(|ctx, input| {
            common::prevent_one_leave(ctx, input.captured())
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

/// Inherited `{Breeding}[Your Turn][OPT]`: your [Eater]-trait Digimon card would be played → you
/// may reduce the play cost by 1 (the BT22-079 body).
fn eater_play_reduce(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller
        || !own_play_matches(ctx, None, |d| {
            d.is_digimon_card() && crate::card_query::catalog::bt23_073::PRINTED_1.matches(&d)
        })
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&REDUCE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-073",
    name: "イーター・ビット",
    card_type: CardType::Digimon,
    form: Form::Eater,
    colors: &[Color::White],
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::HUDIE, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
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
                "[On Play] Delete 1 of your opponent's level 3 Digimon.",
                "【登場時】Lv.3の相手のデジモン1体を消滅させる。",
                "【登場時】消滅對方1隻Lv.3的數碼寶貝。",
                "【登场时】消灭对方1只Lv.3的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your other Digimon with the [Eater] or [Hudie] trait would leave the battle area, by deleting this Digimon or placing it as the bottom digivolution card of your [Mother Eater] in the breeding area, 1 of those Digimon doesn't leave.",
                "【お互いのターン】[ターンに1回]特徴に「イーター」/「フーディエ」を持つ他の自分のデジモンがバトルエリアを離れるとき、このデジモンを消滅させるか育成エリアの自分の「マザー・イーター」の進化元の下に置くことで、そのデジモン1体は離れない。",
                "【雙方回合】［每回合1次］我方其他擁有「侵蝕者」/「蝴蝶」特徵的數碼寶貝即將離開戰鬥區時，消滅此數碼寶貝或將此數碼寶貝放置在我方育成區「母體・侵蝕者」的進化元下面，其中1隻數碼寶貝即不會離開。",
                "【双方的回合】[每回合1次]当我方其它拥有“侵食者”/“Hudie”特征的数码宝贝将要离开战斗区时，可消灭此数码宝贝或将此数码宝贝置于我方养成区中的“侵食者母体”的进化源最下方，并使其中的1只数码宝贝不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "{Breeding} [Your Turn] [Once Per Turn]",
                "{育成}【自分のターン】[ターンに1回]",
                "{育成}【我方回合】［每回合1次］",
                "{养成}【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "{Breeding} [Your Turn] [Once Per Turn] When any of your Digimon cards with the [Eater] trait would be played, you may reduce the play costs by 1.",
                "{育成}【自分のターン】[ターンに1回]特徴に「イーター」を持つデジモンカードが登場するとき、支払う登場コスト-1できる。",
                "{育成}【我方回合】［每回合1次］擁有「侵蝕者」特徵的數碼寶貝卡登場時，可以耗費登場消耗值-1。",
                "{养成}【我方的回合】[每回合1次]当拥有“侵食者”特征的数码宝贝卡牌将要登场时，可以使需支付的登场费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_delete_level3(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
        Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Breeding,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| eater_play_reduce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ME_EGG: CardDef = CardDef {
        number: "T-ME",
        name: "マザー・イーター",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        play_cost: CardNumber::new(20),
        traits: &[crate::TypeTrait::CS],
        form: Form::Eater,
        ..CardDef::EMPTY
    };
    static EATER: CardDef = CardDef {
        number: "T-EAT",
        name: "Eatermon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::Eater,
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Oppthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p1 Main driver deleting the fixed iid 2 (drives the WouldLeaveBoard poll).
    static DEL2: CardDef = CardDef {
        number: "T-DEL2",
        name: "Del2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn opp_turn_game() -> Game {
        let mut g = Game::new();
        g.turn = 1; // p1 acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // p0-view axis: keep the turn on p1's side
        g.next_iid = 40;
        g
    }

    // [On Play]: only the level-3 opponent Digimon is offered and deleted.
    #[test]
    fn on_play_deletes_exactly_level_3() {
        let reg = Registry::new(vec![&CARD, &OPP3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-073".into()];
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].battle.push(inst(11, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the level-3 Digimon is a target");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.4 stayed"
        );
    }

    // [All Turns][OPT] place-mode: an opponent effect deletes your [Eater] Digimon → pay by placing
    // Eater Bit under the breeding [Mother Eater]; the leaver stays.
    #[test]
    fn prevent_by_placing_under_breeding_mother_eater() {
        let reg = Registry::new(vec![&CARD, &ME_EGG, &EATER, &DEL2]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-073"]));
        g.players[0].battle.push(inst(2, &["T-EAT"]));
        g.players[0].breeding.push(inst(3, &["T-ME"]));
        g.players[1].battle.push(inst(9, &["T-DEL2"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Mode 1 = place under the breeding [Mother Eater].
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let index = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 3)
                        })
                        .expect("Mother Eater route");
                    e.answer_choice(Answer::Indices(vec![index]))
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the leaving [Eater] Digimon stayed (the leave was prevented)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Eater Bit left the battle area as the cost"
        );
        assert_eq!(
            c.players[0].breeding.first().map(|i| i.stack().to_vec()),
            Some(vec!["BT23-073".to_string(), "T-ME".to_string()]),
            "Eater Bit became the egg's BOTTOM digivolution card"
        );
        assert!(
            c.players[0].trash.iter().all(|x| x != "BT23-073"),
            "placed under — not trashed"
        );
    }

    // No breeding [Mother Eater]: the only payable mode is delete-self (no mode decision raised).
    #[test]
    fn prevent_by_deleting_self_without_breeding_egg() {
        let reg = Registry::new(vec![&CARD, &EATER, &DEL2]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-073"]));
        g.players[0].battle.push(inst(2, &["T-EAT"]));
        g.players[1].battle.push(inst(9, &["T-DEL2"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => {
                    panic!("single payable cost — no mode choice should be raised")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the leaver stayed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT23-073"),
            "Eater Bit was deleted as the cost"
        );
    }

    // Inherited {Breeding}[Your Turn][OPT]: an [Eater] Digimon you play costs 1 less.
    #[test]
    fn breeding_inherited_reduces_eater_play_cost() {
        let reg = Registry::new(vec![&CARD, &ME_EGG, &EATER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        // BT23-073 as a digivolution card of the breeding egg — the only place an inherited box
        // is live (§4-3-3).
        g.players[0].breeding.push(inst(1, &["BT23-073", "T-ME"]));
        g.players[0].hand = vec!["T-EAT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-EAT".to_string()]),
            "the [Eater] entered play"
        );
        assert_eq!(c.memory, 3, "cost 3 reduced by 1 → paid 2 (5 − 2 = 3)");
    }

    // §15-7-2 (Q5599): the delete-self cost cannot be paid by a Digimon that can't be deleted
    // by effects, so the [Eater] it was meant to save leaves after all.
    #[test]
    fn an_undeletable_eater_bit_cannot_pay_the_prevent() {
        let reg = Registry::new(vec![&CARD, &EATER, &DEL2]);
        let mut g = opp_turn_game();
        let mut payer = inst(1, &["BT23-073"]);
        payer.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(payer);
        g.players[0].battle.push(inst(2, &["T-EAT"]));
        g.players[1].battle.push(inst(9, &["T-DEL2"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 10, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the immune Eater Bit survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "§15-7-2: an unpaid cost buys no prevention — the [Eater] left"
        );
    }
}
