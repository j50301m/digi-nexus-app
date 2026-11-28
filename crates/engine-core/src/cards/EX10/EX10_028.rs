//! EX10-028 Landramon（ランドラモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Mineral]/[LIBERATOR].
//! Digivolve: Black Lv.3: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] By trashing any 1 card with the [Mineral] or [Rock] trait from your
//!     Digimon's digivolution cards, 1 of your Digimon with the [Mineral] or [Rock] trait gains
//!     ＜Reboot＞, ＜Blocker＞ and +3000 DP until your opponent's turn ends.
//! [Inherited]
//!   When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, delete
//!     1 of your opponent's Digimon with a play cost of 4 or less.
//! [Security] (none)
//! Q&A:
//!   Q5083 — the [On Play][When Digivolving] cost may trash a digivolution card from ANOTHER of your
//!     Digimon (a cross-stack / multi-host trash, not just this Digimon's own stack).
//!
//! - digivolve: only the printed Black Lv.3 cost-2 line (mono-black).
//!
//! - The inherited trigger checks the original host traits captured before trashing.
//!
//! References: §15-7, §15-7-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_028::COST_GATE;
use crate::decision::prompt::catalog::ex10_028::COST_PICK;
use crate::decision::prompt::catalog::ex10_028::DELETE_PICK;
use crate::decision::prompt::catalog::ex10_028::GRANT_PICK;

/// A card with the [Mineral] or [Rock] trait.
fn mineral_or_rock(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex10_028::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex10_028::TRAIT_EXACT_2.matches(&d)
}

/// Grantee = your field Digimon with the [Mineral]/[Rock] trait (effective).
fn grantees(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| mineral_or_rock(&d)))
        .collect()
}

/// `[On Play][When Digivolving]`: by trashing 1 [Mineral]/[Rock] dv card from your Digimon (cross-stack),
/// a [Mineral]/[Rock] Digimon gains ＜Reboot＞ + ＜Blocker＞ + +3000 DP until the opponent's turn ends.
static ON_PLAY_OR_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| ctx.all_digimons(Filter::your_digimon()),
        accept: Some(|d| mineral_or_rock(&d)),
        count: CostCardCount::Exact(1),
        prompt: &COST_PICK,
        auto_all: false,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let dur = until_their_turn_end(ctx);
        // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board (the
        // cost strips a digivolution card, which can change what an effective trait reads).
        let hosts = grantees(ctx);
        if hosts.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(grantee) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &GRANT_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![grantee.clone()],
                keyword: Kw::Reboot,
                duration: dur.clone(),
            },
            Op::GrantKeyword {
                targets: vec![grantee.clone()],
                keyword: Kw::Blocker,
                duration: dur.clone(),
            },
            Op::ModifyDp {
                iid: grantee,
                delta: 3000,
                duration: dur,
            },
        ]))
    }),
});

/// inherited M1 reactor (identical to EX10-025): delete 1 opponent Digimon with play cost ≤ 4.
fn inherited_trashed_delete(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_play_cost(4));
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
        {
            Some(t) => Outcome::Sequence(vec![Op::Delete { iid: t.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX10-028",
    name: "ランドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing any 1 card with the [Mineral] or [Rock] trait from your Digimon's digivolution cards, 1 of your Digimon with the [Mineral] or [Rock] trait gains ＜Reboot＞, ＜Blocker＞ and +3000 DP until your opponent's turn ends.",
                "【登場時】【進化時】自分のデジモンの進化元から、特徴に「鉱物型」/「鉱石型」を持つカード1枚を破棄することで、相手のターン終了まで、特徴に「鉱物型」/「鉱石型」を持つ自分のデジモン1体は≪再起動≫と≪ブロッカー≫を得て、DP+3000。",
                "【登場時】【進化時】從我方數碼寶貝的進化元中，廢除1張擁有「礦物型」/「礦石型」特徵的卡片，在對方回合結束前，我方1隻擁有「礦物型」/「礦石型」特徵的數碼寶貝獲得《再起動》和《格擋》、DP值+3000。",
                "【登场时】【进化时】可从我方数码宝贝的进化源中，丢弃1张拥有“矿物型”/“矿石型”特征的卡牌，直到对方的回合结束为止，我方1只拥有“矿物型”/“矿石型”特征的数码宝贝获得《重启》和《阻挡者》效果，且DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, delete 1 of your opponent's Digimon with a play cost of 4 or less.",
                "このカードが特徴に「鉱物型」/「鉱石型」を持つデジモンの進化元から効果で破棄されたとき、登場コスト4以下の相手のデジモン1体を消滅させる。",
                "這張卡片因效果而從擁有「礦物型」/「礦石型」特徵的數碼寶貝進化元中被廢除時，消滅對方1隻登場消耗值4以下的數碼寶貝。",
                "当此卡牌因效果从拥有“矿物型”/“矿石型”特征的数码宝贝进化源中被丢弃时，消灭对方1只登场费用不高于4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    trashed_from_host_with_traits(
                        ctx,
                        &[
                            &crate::card_query::catalog::ex10_028::TRAIT_EXACT_1,
                            &crate::card_query::catalog::ex10_028::TRAIT_EXACT_2,
                        ],
                    )
                })),
                run: |ctx| inherited_trashed_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MIN3: CardDef = CardDef {
        number: "T-MIN3",
        name: "Mineralmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ROCK_HOST: CardDef = CardDef {
        number: "T-ROCK",
        name: "RockHost",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashmon",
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
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashDigivolutionAt {
                            iid: ctx.game.test_reference(1),
                            stack_indices: vec![0]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(1),
                                        position,
                                    )
                                })
                                .collect(),
                            count: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash a [Mineral] dv card (from a DIFFERENT host, Q5083) → grant a [Mineral] Digimon
    // ＜Reboot＞ + ＜Blocker＞ + +3000 DP. Pure `run`, revert-proof via the op set.
    #[test]
    fn on_play_trashes_cross_stack_to_grant() {
        let reg = Registry::new(vec![&CARD, &MIN3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        // Grantee/self = Landramon ([Mineral]) at iid 1 (no under-cards).
        g.players[0].battle.push(inst(1, &["EX10-028"]));
        // Another host (iid 2) carrying a [Mineral] under-card at index 0 — the cross-stack cost source.
        g.players[0].battle.push(inst(2, &["T-MIN3", "T-PLN"]));
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![1]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-028".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let (_, resolved) = crate::sim::Sim::test_cost_body(&CARD.effects[0], &ctx, &answers)
            .expect("resolves payment and benefit");
        assert_eq!(
            resolved.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack()
                .len(),
            1,
            "the other host lost its chosen under-card"
        );
        assert!(crate::has_keyword(&resolved, &reg, 1, Property::Reboot));
        assert!(crate::has_keyword(&resolved, &reg, 1, Property::Blocker));
        assert_eq!(
            crate::effective_dp(&resolved, &reg, 1),
            crate::effective_dp(&g, &reg, 1) + 3000
        );
    }

    // box #0 [On Play] (real drive): playing Landramon, by trashing a [Mineral] dv card from another
    // host, grants a [Mineral] Digimon ＜Reboot＞ + ＜Blocker＞ + +3000 DP.
    #[test]
    fn on_play_real_trashes_cross_stack_to_grant() {
        let reg = Registry::new(vec![&CARD, &MIN3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX10-028".into()];
        g.players[0].battle.push(inst(2, &["T-MIN3", "T-PLN"])); // the cross-stack cost source
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0]),
                Answer::Iids(vec![40]),
            ],
        );
        let c = e.committed();
        let host2 = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(
            host2.stack(),
            vec!["T-PLN".to_string()],
            "the [Mineral] under-card was trashed as the cost"
        );
        assert!(
            crate::has_keyword(c, &reg, 40, Property::Reboot),
            "grantee (the played Landramon) gained ＜Reboot＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 40, Property::Blocker),
            "grantee gained ＜Blocker＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 40),
            4000 + 3000,
            "grantee gained +3000 DP"
        );
    }

    // box #1 [When Digivolving] (real drive): digivolving into Landramon grants the same riders.
    #[test]
    fn when_digivolving_real_trashes_cross_stack_to_grant() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &MIN3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC3"])); // the digivolve source
        g.players[0].hand = vec!["EX10-028".into()];
        g.players[0].deck = vec!["T-SRC3".into()]; // §8-1-3 draw
        g.players[0].battle.push(inst(2, &["T-MIN3", "T-PLN"])); // the cross-stack cost source
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![1])),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Reboot),
            "the digivolved Landramon gained ＜Reboot＞ from [When Digivolving]"
        );
    }

    // §15-7-4: the "by trashing" cost is offered as a labeled gate, and declining it trashes
    // nothing and grants nothing.
    #[test]
    fn declining_the_cost_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &MIN3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX10-028".into()];
        g.players[0].battle.push(inst(2, &["T-MIN3", "T-PLN"])); // the cross-stack cost source
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&COST_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the cost was offered as a labeled gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(2),
            "declined — the [Mineral] under-card stayed"
        );
        assert!(
            !crate::has_keyword(c, &reg, 40, Property::Reboot),
            "declined — no ＜Reboot＞ granted"
        );
    }

    // [On Play] REVERT-PROOF: no [Mineral]/[Rock] under-card anywhere → the cost is unpayable → no-op.
    #[test]
    fn on_play_no_op_without_cost_source() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX10-028"])); // [Mineral] grantee but no under-card
        g.players[0].battle.push(inst(2, &["T-PLN", "T-PLN"])); // under-card is NOT [Mineral]/[Rock]
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-028".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[0].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no [Mineral]/[Rock] under-card → the cost can't be paid → no-op"
        );
    }

    // Inherited: an effect trashes Landramon from a digivolution stack → delete 1 opp Digimon ≤4-cost.
    #[test]
    fn effect_trash_deletes_opponent_le4() {
        let reg = Registry::new(vec![&CARD, &ROCK_HOST, &TRASHER, &OPP4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-028", "T-ROCK"])); // Landramon at stack index 0
        g.players[1].battle.push(inst(9, &["T-TRASH"]));
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack().iter().any(|x| x == "EX10-028")),
            "Landramon was trashed from the digivolution cards"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤4 opponent Digimon was deleted"
        );
    }

    // BT9-109's shape reduced to what a digivolution-card trash reads: while buried it bars ANY
    // effect — including its own side's cost (Q1923) — from trashing a card of its own name.
    static GUARDED_MIN: CardDef = CardDef {
        number: "T-GMIN",
        name: "Guardmineralmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MINERAL],
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                    &const { crate::NameRef::test_exact("Guardmineralmon") },
                ))]
            }),
        }],
        ..CardDef::EMPTY
    };

    // §15-7-2: the only [Mineral] under-card is guarded, so the trash cost cannot be paid — the
    // grantee is never asked for and nothing is granted.
    #[test]
    fn a_guarded_under_card_never_asks_for_a_grantee() {
        let reg = Registry::new(vec![&CARD, &GUARDED_MIN, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX10-028".into()];
        g.players[0].battle.push(inst(2, &["T-GMIN", "T-PLN"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut labels: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.as_ref().map(|l| l.en.to_string());
            let kind = d.kind.selection_kind().clone();
            if let Some(l) = label {
                labels.push(l);
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![40])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !labels.iter().any(|l| l == GRANT_PICK.en.as_ref()),
            "no grantee pick when the trash cost cannot be paid: {labels:?}"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack()
                .iter()
                .any(|x| x == "T-GMIN"),
            "the guarded under-card stayed"
        );
        let played = c.players[0].battle.iter().find(|i| i.iid == 40);
        assert!(played.is_some(), "Landramon is on the field");
        assert!(
            !crate::has_keyword(c, &reg, 40, Property::Blocker),
            "nothing was granted"
        );
    }
}
