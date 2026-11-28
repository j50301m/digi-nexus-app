//! BT16-065 Darkdramon（ダークドラモン） — Digimon / Black / Lv.6 / DP 13000 / play 13 / digivolve Black 5 from Lv.5 /
//!   Mega / Virus / [Cyborg]·[D-Brigade].
//! [Effect]
//!   When this card would be played, if there is a Digimon with the [Boss] trait, reduce the play cost
//!     by 6. By returning 6 cards with the [D-Brigade] trait from your trash to the top of the deck,
//!     reduce the play cost by 6.
//!   [On Play] [When Digivolving] Reveal the top 3 cards of your deck. Delete 1 of your opponent's
//!     Digimon with as high or lower a play cost as 1 Digimon card among them. Trash the revealed cards.
//!   [End of Your Turn] 2 of your Digimon may DNA digivolve into [Chaosmon] in the hand.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2654 — the "if there is a [Boss] Digimon" reduction also fires when the OPPONENT has the
//!   [Boss] Digimon (any side counts). Q2655 — if both a [Boss] Digimon exists AND you return 6
//!   [D-Brigade] from trash, BOTH reductions apply (−12 total).

use crate::card_query::catalog::bt16_065 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_065::DELETE_PICK;
use crate::decision::prompt::catalog::bt16_065::DNA_GATE;
use crate::decision::prompt::catalog::bt16_065::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::bt16_065::RETURN_GATE;
use crate::decision::prompt::catalog::bt16_065::RETURN_PICK;

/// "[D-Brigade]" in its (effective) traits.
fn d_brigade(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt16_065::TRAIT_EXACT_1.matches(&d)
}

/// Any field Digimon (either side) with the [Boss] trait (Q2654: opponent's counts too).
fn any_boss_digimon(ctx: &Ctx) -> bool {
    (0..2usize).any(|__seat| {
        ctx.game.battle(__seat).any(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_digimon() && crate::card_query::catalog::bt16_065::TRAIT_EXACT_2.matches(&d)
            })
        })
    })
}

/// "if there is a [Boss] Digimon, reduce the play cost by 6" — no cost attached (Q2654: any side).
fn boss_reduction(ctx: &Ctx) -> RunResult {
    if !any_boss_digimon(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(6)))
}

/// "By returning 6 [D-Brigade] cards from your trash to the top of the deck, reduce the play cost by
/// 6" — its own §15-7 cost, separate from the Boss line so a short return never costs the Boss −6
/// (Q2655: both apply when both happen).
static RETURN_SIX_REDUCTION_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        opponent: false,
        accept: d_brigade,
        count: CostCardCount::Exact(6),
        position: CostPlacementPosition::Top,
        prompt: &RETURN_PICK,
        auto_all: false,
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(6)),
});

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let cap = CardNumber::highest(
                reveal
                    .iter()
                    .filter(|card| card.is_digimon_card())
                    .map(|card| card.play_cost()),
            );
            if cap.exists()
                && let Some(iid) = ctx.with_revealed(
                    &reveal,
                    ctx.pick_digimon_prompt(
                        Filter::opponent_digimon().max_play_cost(cap),
                        false,
                        &DELETE_PICK,
                    ),
                )?
            {
                return Ok(Outcome::then_sequence(
                    vec![Op::Delete { iid }],
                    move |_, _| Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }])),
                ));
            }
            Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }]))
        },
    ))
}

fn end_of_your_turn_dna(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    // Need 2 of your Digimon + a [Chaosmon]-name DNA-capable hand card to offer anything.
    let own = ctx.all_digimons(Filter::your_digimon());
    if own.len() < 2 {
        return Ok(Outcome::Nothing);
    }
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && !d.dna().is_empty()
                    && query::NAME_EXACT_1.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE, |ctx| {
        let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: hand_cands,
            },
            DnaSourceSlots::pool(own),
            None,
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DnaDigivolve {
            hand_idx,
            sources,
            then: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-065",
    name: "ダークドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::D_BRIGADE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. Delete 1 of your opponent's Digimon with as high or lower a play cost as 1 Digimon card among them. Trash the revealed cards.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中のデジモンカード1枚の登場コスト以下の相手のデジモン1体を消滅させる。オープンしたカードは破棄する。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。消滅對方1隻登場消耗值小於等於其中1張數碼寶貝卡的數碼寶貝。廢除翻開的卡片。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。消灭对方1只登场费用不高于其中1张数码宝贝卡牌登场费用的数码宝贝。丢弃翻开的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[4],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] 2 of your Digimon may DNA digivolve into [Chaosmon] in the hand.",
                "【自分のターン終了時】自分のデジモン2体で手札の「カオスモン」にジョグレス進化できる。",
                "【我方回合結束時】可以將我方2隻數碼寶貝合體進化成手牌中的「混沌獸」。",
                "【我方的回合结束时】可以将我方2只数码宝贝合步进化成手牌中的“混沌兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if there is a Digimon with the [Boss] trait, reduce the play cost by 6. By returning 6 cards with the [D-Brigade] trait from your trash to the top of the deck, reduce the play cost by 6.",
                "このカードが登場するとき、特徴に「バンチョー」を持つデジモンがいるなら、支払う登場コスト-6。自分のトラッシュから、特徴に「D-ブリガード」を持つカード6枚をデッキの上に戻すことで、支払う登場コスト-6。",
                "這張卡片登場時，若場上存在擁有「番長」特徵的數碼寶貝，耗費登場消耗值-6。從我方廢卡區中，將6張擁有「D-旅團」特徵的卡片放回卡組上面，耗費登場消耗值-6。",
                "当此卡牌将要登场时，若场上存在拥有“番长”特征的数码宝贝，则需支付的登场费用-6。可从我方的废弃区中，将6张拥有“D-旅团”特征的卡牌放回到卡组最上方，并使需支付的登场费用-6。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| boss_reduction(ctx),
            },
        ),
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &RETURN_SIX_REDUCTION_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_your_turn_dna(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BRIG: CardDef = CardDef {
        number: "T-BRIG",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static BOSS: CardDef = CardDef {
        number: "T-BOSS",
        name: "Bossmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::BOSS],
        ..CardDef::EMPTY
    };
    static BLACK5: CardDef = CardDef {
        number: "T-BLK5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // Revealed Digimon (cost 7) → opp ≤7 deletable.
    static REVEAL_DIGI: CardDef = CardDef {
        number: "T-RVD",
        name: "Revealmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-OLO",
        name: "OppLow",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5), // ≤ 7 → deletable
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OHI",
        name: "OppHigh",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15), // > 7 → not deletable
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // WouldBePlayed Q2655: a [Boss] Digimon AND returning 6 [D-Brigade] → −12 cost (13 → 1).
    #[test]
    fn would_be_played_stacks_both_reductions() {
        let reg = Registry::new(vec![&CARD, &BRIG, &BOSS, &REVEAL_DIGI, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT16-065".into()];
        g.players[0].battle.push(inst(1, &["T-BOSS"])); // a [Boss] Digimon → −6
        g.players[0].trash = vec!["T-BRIG".into(); 6]; // 6 [D-Brigade] → −6
        g.players[0].deck = vec!["T-RVD".into(), "T-RVD".into(), "T-RVD".into()]; // reveal fodder
        g.players[1].battle.push(inst(10, &["T-OLO"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the return-6 cost
                DecisionKind::ChooseCards { min: 6, .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1, 2, 3, 4, 5]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // delete opp
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-065")),
            "Darkdramon entered the field"
        );
        // memory 10 − (13 − 12) = 9 left.
        assert_eq!(
            crate::memory_from(c, 0),
            9,
            "10 − (13 − 12) = 9 (both reductions, −1 paid)"
        );
        // The 6 [D-Brigade] are returned to the deck TOP as the §15-7 cost, THEN the [On Play] reveals
        // the top 3 (3 of those very cards) and trashes them — only 3 remain in the deck.
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-BRIG").count(),
            3,
            "3 of the 6 returned [D-Brigade] survive (3 revealed+trashed by On Play)"
        );
    }

    // [On Play]: reveal top 3 (one is a cost-7 Digimon) → delete an opp with cost ≤7; the cost-15 opp
    // survives; revealed cards go to the trash.
    #[test]
    fn on_play_reveals_and_deletes_le_revealed_cost() {
        let reg = Registry::new(vec![&CARD, &BLACK5, &REVEAL_DIGI, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT16-065".into()];
        // No [Boss], no trash → WouldBePlayed gives no reduction (pays full 13).
        g.players[0].deck = vec!["T-RVD".into(), "T-RVD".into(), "T-RVD".into()]; // cost-7 revealed
        g.players[1].battle.push(inst(10, &["T-OLO"])); // cost 5 (≤7) → deletable
        g.players[1].battle.push(inst(11, &["T-OHI"])); // cost 15 (>7) → survives
        let trash_before = g.players[0].trash.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "public cards are held before deletion"
                    );
                    assert!(
                        e.game().players[0].trash.is_empty(),
                        "rest waits for the complete deletion"
                    );
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤7 opponent is offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤7 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-15 opponent survives"
        );
        assert_eq!(
            c.players[0].trash.len(),
            trash_before + 3,
            "the 3 revealed cards went to the trash"
        );
    }

    #[test]
    fn digivolve_line_is_black_lv5_cost5() {
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].cost, 5);
    }

    // box2 [When Digivolving]: digivolving into Darkdramon also reveals top 3 and deletes a
    // ≤revealed-cost opponent.
    #[test]
    fn when_digivolving_reveals_and_deletes_le_revealed_cost() {
        let reg = Registry::new(vec![&CARD, &BLACK5, &REVEAL_DIGI, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BLK5"])); // digivolve target
        g.players[0].hand = vec!["BT16-065".into()];
        g.players[0].deck = vec![
            "T-RVD".into(),
            "T-RVD".into(),
            "T-RVD".into(),
            "T-RVD".into(),
        ]; // draw + reveal fodder
        g.players[1].battle.push(inst(10, &["T-OLO"])); // cost 5 (≤7) → deletable
        g.players[1].battle.push(inst(11, &["T-OHI"])); // cost 15 (>7) → survives
        let trash_before = g.players[0].trash.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤7 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-15 opponent survives"
        );
        assert_eq!(
            c.players[0].trash.len(),
            trash_before + 3,
            "the 3 revealed cards went to the trash"
        );
    }

    // box3 [End of Your Turn]: 2 of your Digimon may DNA digivolve into a [Chaosmon] in hand.
    #[test]
    fn end_of_your_turn_dna_into_chaosmon() {
        static CHAOSMON_HAND: CardDef = CardDef {
            number: "T-CHAOS",
            name: "カオスモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow, Color::Black],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(15),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Yellow),
                    level: Some(6),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Black),
                    level: Some(6),
                },
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        static YELLOW6: CardDef = CardDef {
            number: "T-Y6",
            name: "Yellow6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YELLOW6, &CHAOSMON_HAND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        // Darkdramon itself must be on the field for its printed [End of Your Turn] box to be active
        // (it is black Lv.6, satisfying the [Chaosmon] DNA line's "black Lv.6" slot); a yellow Lv.6
        // ally fills the other slot — exactly 2 own Digimon total form the DNA source pool.
        g.players[0].battle.push(inst(1, &["BT16-065"]));
        g.players[0].battle.push(inst(2, &["T-Y6"]));
        g.players[0].hand = vec!["T-CHAOS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // ends p0's turn → [End of Your Turn] fires
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let pick: Vec<usize> = groups.iter().flat_map(|g| g.eligible.clone()).collect();
                    e.answer_choice(Answer::Indices(pick))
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CHAOS")),
            "2 Digimon DNA digivolved into the hand [Chaosmon]"
        );
    }
    #[test]
    fn owned_rest_waits_through_would_answer_and_restore_before_deletion_reactor() {
        static WATCHER: CardDef = CardDef {
            number: "T-WOULD88",
            name: "Would observer",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[
                Effect::new(
                    When::WouldBeDeletedSelf,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |ctx| {
                            if ctx.pick_yesno_prompt(&PromptRef::fixture(PromptText::uniform(
                                "Draw a non-public card?",
                            )))? {
                                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                                    player: 0,
                                    n: 1,
                                }]))
                            } else {
                                Ok(crate::OutcomeData::Nothing)
                            }
                        },
                    },
                ),
                Effect::new(
                    When::OnDeletion,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |_| {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                                player: 0,
                                n: 1,
                            }]))
                        },
                    },
                ),
            ],
            ..CardDef::EMPTY
        };
        for accept in [false, true] {
            let reg = Registry::new(vec![&CARD, &REVEAL_DIGI, &BLACK5, &OPP_HIGH, &WATCHER]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 10;
            g.turn_count = 4;
            g.next_iid = 30;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![
                BLACK5.number.into(),
                OPP_HIGH.number.into(),
                REVEAL_DIGI.number.into(),
                REVEAL_DIGI.number.into(),
                REVEAL_DIGI.number.into(),
            ];
            g.players[1].battle.push(inst(2, &[WATCHER.number]));
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseDigimon { .. }
            ));
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![2])),
                StepResult::AwaitDecision
            );
            let question = e.decision().unwrap().clone();
            assert!(matches!(question.kind, DecisionKind::YesNo));
            assert_eq!(question.prompt.source.as_deref(), Some(WATCHER.number));
            assert_eq!(e.game().players[0].deck, [BLACK5.number, OPP_HIGH.number]);
            assert!(e.game().players[0].trash.is_empty());
            assert!(e.events().iter().any(|event| matches!(event,
                ClientEvent::Revealed { player: 0, cards } if cards == &[REVEAL_DIGI.number; 3])));
            let before = e.game().clone();
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![999])),
                StepResult::AwaitDecision
            );
            assert_eq!(e.decision().unwrap(), &question);
            assert!(e.game().board_equals(&before));
            let snapshot = serde_json::to_string(&e.snapshot()).unwrap();
            e = Engine::restore(serde_json::from_str(&snapshot).unwrap(), &reg);
            assert!(e.game().board_equals(&before));
            assert_eq!(e.answer_choice(Answer::Bool(accept)), StepResult::Idle);
            assert_eq!(e.game().players[0].trash, [REVEAL_DIGI.number; 3]);
            assert_eq!(e.game().players[1].trash, [WATCHER.number]);
            if accept {
                assert_eq!(e.game().players[0].hand, [OPP_HIGH.number, BLACK5.number]);
                assert!(e.game().players[0].deck.is_empty());
            } else {
                assert_eq!(e.game().players[0].hand, [OPP_HIGH.number]);
                assert_eq!(e.game().players[0].deck, [BLACK5.number]);
            }
        }
    }
}
