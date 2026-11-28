//! EX10-044 Damemon（ダメモン） — Digimon / Purple / Lv.4 / DP 3000 / play 4 / Champion / Virus /
//!   [Mutant]/[Bagra Army].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   [On Play] By placing 1 [Bagra Army] trait Digimon card from your hand or trash under any of your
//!     Tamers, ＜Draw 1＞.
//!   [On Deletion] You may play 1 [Tuwarmon] with a play cost of 7 or less from under your Tamers
//!     without paying the cost. Then, ＜Save＞.
//! [Inherited]
//!   When effects trash this card from a [Bagra Army] trait Digimon's digivolution cards, ＜Draw 1＞.
//! [Security] (none)
//!
//! References: Q5126, §15-7, §4-4-2.

use crate::card_query::catalog::ex10_044 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_044::PLACE_GATE;
use crate::decision::prompt::catalog::ex10_044::PLAY_PICK;
use crate::decision::prompt::catalog::ex10_044::SOURCE_PICK;
use crate::decision::prompt::catalog::ex10_044::TAMER_PICK;

/// A card with the [Bagra Army] trait.
fn bagra_army(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex10_044::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`: by placing 1 [Bagra Army] Digimon card from hand/trash under a Tamer, ＜Draw 1＞.
static PLACE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: Some(|d| d.printed_card_type() == CardType::Digimon && bagra_army(d)),
        card_prompt: &SOURCE_PICK,
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.game
                    .battle(ctx.controller)
                    .filter(|i| {
                        ctx.game
                            .live_top(ctx.registry, &i.iid())
                            .is_some_and(|d| d.is_tamer())
                    })
                    .map(|i| i.iid())
                    .collect()
            },
            prompt: &TAMER_PICK,
            auto_single: false,
        },
        cards: CostTamerCards::FaceUp(CostCardSources::HandOrTrash),
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});

/// A [Tuwarmon] with a play cost of 7 or less.
fn tuwarmon_le7(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && query::NAME_EXACT_TUWARMON.matches(&d)
        && d.is_play_cost_at_most(7)
}

/// Finish the already-activated deletion box's optional ＜Save＞ step without reopening its gate.
fn save_after_deletion_step(ctx: &Ctx) -> RunResult {
    Ok(match save_on_deletion_step(ctx)? {
        Some(op) => Outcome::Sequence(vec![op]),
        None => Outcome::Nothing,
    })
}

/// `[On Deletion]`: OPTIONALLY free-play a ≤7 [Tuwarmon] from under a Tamer, THEN ＜Save＞.
fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Enumerate ≤7 [Tuwarmon] cards stored under the controller's face-up Tamers (below the top).
    let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for inst in ctx.game.battle(p) {
        let tamer_top =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
        if !tamer_top {
            continue;
        }
        for (idx, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if tuwarmon_le7(d) {
                cands.push((inst.iid(), idx, source_id.to_string()));
            }
        }
    }
    if !cands.is_empty()
        && let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::UnderTamer,
                ctx.choose_under_locations_prompt(
                    &cands
                        .iter()
                        .map(|&(ref host, position, _)| (host.clone(), position))
                        .collect::<Vec<_>>(),
                    (0, 1),
                    &PLAY_PICK,
                ),
            )?
            .first()
            .cloned()
    {
        return Ok(Outcome::then_sequence(
            vec![Op::PlayUnderTamerCardAsDigimon { card }],
            |ctx, _applied| save_after_deletion_step(ctx),
        ));
    }
    save_after_deletion_step(ctx)
}

/// inherited self-in-trash reactor: when an effect trashes this card from a digivolution stack,
/// ＜Draw 1＞.
fn inherited_trashed_draw(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-044",
    name: "ダメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MUTANT, crate::TypeTrait::BAGRA_ARMY],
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
                "[On Play] By placing 1 [Bagra Army] trait Digimon card from your hand or trash under any of your Tamers, ＜Draw 1＞.",
                "【登場時】自分の手札/トラッシュから、特徴に「バグラ軍」を持つデジモンカード1枚を自分のテイマーの下に置くことで、≪1ドロー≫。",
                "【登場時】從我方手牌/廢卡區中，將1張擁有「巴古拉軍」特徵的數碼寶貝卡放置在我方馴獸師下面，《1抽》。",
                "【登场时】可从我方的手牌/废弃区中，将1张拥有“巴格拉军”特征的数码宝贝卡牌置于我方驯兽师的下方，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Tuwarmon] with a play cost of 7 or less from under your Tamers without paying the cost. Then, ＜Save＞.",
                "【消滅時】自分のテイマーの下から、登場コスト7以下の「ツワーモン」1枚をコストを支払わずに登場できる。その後、≪セーブ≫。",
                "【消滅時】從我方馴獸師下面，1張登場消耗值7以下的「強者獸」不需耗費消耗值即可登場。之後，《儲存》。",
                "【消灭时】可以从我方驯兽师的下方，不支付费用登场1张登场费用不高于7的“强者兽”。此后，《保存》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from a [Bagra Army] trait Digimon's digivolution cards, ＜Draw 1＞.",
                "このカードが特徴に「バグラ軍」を持つデジモンの進化元から効果で破棄されたとき、≪1ドロー≫。",
                "這張卡片因效果而從擁有「巴古拉軍」特徵的數碼寶貝進化元中被廢除時，《1抽》。",
                "当此卡牌因效果从拥有“巴格拉军”特征的数码宝贝进化源中被丢弃时，《抽1张卡》。",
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
                stages: &PLACE_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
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
                        &[&crate::card_query::catalog::ex10_044::TRAIT_EXACT_1],
                    )
                })),
                run: |ctx| inherited_trashed_draw(ctx),
            },
        ),
    ],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BAGRA: CardDef = CardDef {
        number: "T-BAGRA",
        name: "BagraDigi",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A ≤7 [Tuwarmon] stored under a Tamer (the [On Deletion] free-play target).
    static TUWARMON: CardDef = CardDef {
        number: "T-TUWAR",
        name: "ツワーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    // A [Bagra Army] host over Damemon (for the inherited trash reactor).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.digivolve.len(), 1);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"バグラ軍")
        );
        assert_eq!(CARD.effects.len(), 3);
        assert_eq!(CARD.effects[2].when, When::ThisDigivolutionCardTrashed);
    }

    // [On Play]: place a hand [Bagra Army] Digimon under a Tamer, then ＜Draw 1＞.
    #[test]
    fn on_play_places_hand_under_tamer_and_draws() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &TAMER]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-TMR"])); // a Tamer host
        g.players[0].hand = vec!["T-BAGRA".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![
            0, 1,
        ]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(9),
            Some("EX10-044".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 9 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match CARD.effects[0].test_run(&ctx).expect("no pause") {
            crate::OutcomeData::PaidSequence(crate::PaidContinuationData {
                cost, then, ..
            }) => {
                assert!(
                    matches!(
                        cost.as_slice(),
                        [crate::OpData::PlaceUnderTamerFromHand { tamer: 2, .. }]
                    ),
                    "the placement is the whole cost batch, got {cost:?}"
                );
                let bought = then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
                )
                .expect("no pause");
                assert!(matches!(
                    bought,
                    crate::OutcomeData::Sequence(ref ops) if matches!(ops.as_slice(), [crate::OpData::Draw { player: 0, n: 1 }])
                ));
            }
            other => panic!("expected a paid cost, got {other:?}"),
        }
    }

    // box #0 [On Play] (real drive): place a hand [Bagra Army] Digimon under a Tamer, then ＜Draw 1＞.
    #[test]
    fn on_play_real_places_hand_under_tamer_and_draws() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &TAMER]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-TMR"])); // a Tamer host
        g.players[0].hand = vec!["EX10-044".into(), "T-BAGRA".into()];
        g.players[0].deck = vec!["T-BAGRA".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1,
            ]))))],
        );
        let c = e.committed();
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert!(
            tamer.stack().contains(&"T-BAGRA".to_string()),
            "the [Bagra Army] card landed under the Tamer"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-BAGRA".to_string()],
            "the hand [Bagra Army] card left, then ＜Draw 1＞ drew the deck's only card (also T-BAGRA)"
        );
    }

    // [On Play] REVERT-PROOF: no Tamer → the cost is unpayable → no draw.
    #[test]
    fn on_play_no_op_without_tamer() {
        let reg = Registry::new(vec![&CARD, &BAGRA]);
        let mut g = base();
        g.players[0].hand = vec!["T-BAGRA".into()];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(9),
            Some("EX10-044".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 9 },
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
            "no Tamer → the cost can't be paid → no-op"
        );
    }

    // [On Deletion]: free-play a ≤7 [Tuwarmon] from under a Tamer, then ＜Save＞ places Damemon under
    // the Tamer. Driven through the engine so the real deletion window resolves.
    #[test]
    fn on_deletion_plays_tuwarmon_and_saves() {
        // A p0 [Main] Option that deletes battle iid 1 (Damemon), opening the [On Deletion] window.
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletemon",
            card_type: CardType::Option,
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &TUWARMON, &DEL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-044"])); // Damemon to be deleted
        g.players[0].battle.push(inst(2, &["T-TUWAR", "T-TMR"])); // Tuwarmon stored under a Tamer
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_save = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                // The free-play "which [Tuwarmon] under a Tamer" pick.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Even one Tamer is an optional Save host choice.
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    saw_save = true;
                    assert!(
                        e.game().players[0].battle.iter().any(|i| i
                            .stack()
                            .last()
                            .map(String::as_str)
                            == Some("T-TUWAR")),
                        "Tuwarmon has entered before the Save decision"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_save, "Save asks after the free play");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TUWAR")),
            "Tuwarmon was free-played from under the Tamer"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().contains(&"EX10-044".to_string()),
            "Damemon was saved under the Tamer"
        );
    }

    // Inherited: an effect trashes Damemon from a digivolution stack → ＜Draw 1＞.
    #[test]
    fn effect_trash_draws_one() {
        let reg = Registry::new(vec![&CARD, &HOST, &TRASHER]);
        let mut g = base();
        g.turn = 1;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX10-044", "T-HOST"])); // Damemon at stack index 0
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into()];
        g.players[1].battle.push(inst(9, &["T-TRASH"]));
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack().iter().any(|x| x == "EX10-044")),
            "Damemon was trashed from the digivolution cards"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "the reactor drew 1 card"
        );
    }
}
