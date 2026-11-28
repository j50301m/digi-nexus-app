//! BT23-076 Sistermon Blanc（シスタモン ブラン） — Digimon / White / Lv.3 / DP 3000 / play 3 / Rookie / Vaccine /
//!   [Puppet]/[CS].
//! Digivolve: (none printed).
//! [Effect]
//!   [On Play] Add your top security card to the hand. Then, ＜Recovery +1 ≪Deck≫＞.
//!   [Your Turn] When this Digimon suspends, 1 of your other Digimon may digivolve into a Digimon
//!     card with [Huckmon] in its name or the [Royal Knight] or [CS] trait in the hand or trash
//!     with the digivolution cost reduced by 1.
//! [Inherited] (none) / [Security] (none)
//! Q&A: (no official Q&A)

use crate::card_query::catalog::bt23_076 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_076::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt23_076::DIGIVOLVER_PICK;
use crate::decision::prompt::catalog::bt23_076::INTO_PICK;

/// The digivolve-into pool: a Digimon card with [Huckmon] in its name OR the [Royal Knight]/[CS]
/// trait.
fn huckmon_rk_or_cs(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_CONTAINS_HUCKMON.matches(&d)
            || (crate::card_query::catalog::bt23_076::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::bt23_076::TRAIT_EXACT_2.matches(&d)))
}

/// `[On Play]`: add the top security card to the hand (if any), then ＜Recovery +1＞.
fn on_play_add_then_recover(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let sec = ctx.game.security_len(p);
    let mut ops: Vec<Op> = Vec::new();
    if sec > 0 {
        // The TOP security card = the Vec tail (the §13 check side).
        ops.push(Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![sec - 1],
        });
    }
    // "Then, ＜Recovery +1 ≪Deck≫＞" — unconditional (0 security: the add is skipped, do-what-you-can).
    ops.push(Op::ToSecurityFromDeck { player: p, n: 1 });
    Ok(Outcome::Sequence(ops))
}

/// `(zone, index, card)` for each [Huckmon]/[Royal Knight]/[CS] card `digivolver` may digivolve
/// into. The reduction reduces a REAL printed line, it never waives requirements (Q1740): the trash
/// slots come from the engine's own enumeration on the axes the op declares, the hand ones from the
/// query named for `Op::BlastDigivolve`, which runs the axes that op validates with.
fn targets_for(ctx: &Ctx, digivolver: Iid) -> Vec<(Zone, usize, CardId)> {
    let mut out: Vec<(Zone, usize, CardId)> = Vec::new();
    for i in ctx.blast_digivolve_candidates(&digivolver, CardZone::Hand, &huckmon_rk_or_cs) {
        if let Some(c) = ctx.game.own_hand().get(i) {
            out.push((Zone::Hand, i, c.clone()));
        }
    }
    for i in ctx.effect_digivolve_candidates(
        &digivolver,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt23_076::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &huckmon_rk_or_cs,
    ) {
        if let Some(c) = ctx.game.trash(ctx.controller).get(i) {
            out.push((Zone::Trash, i, c.clone()));
        }
    }
    out
}

/// `[Your Turn]` (`When::WhenSuspended`, self): 1 of your OTHER Digimon may digivolve into a
/// hand/trash [Huckmon]/[Royal Knight]/[CS] Digimon card with the cost reduced by 1.
fn on_self_suspend_digivolve_other(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Digimon suspends"
    }
    // "a Digimon card with [Huckmon] in its name or the [Royal Knight] or [CS] trait in the hand or
    // trash" — only the Digimon that can actually reach one may be picked.
    let digivolvers: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me)))
        .into_iter()
        .filter(|d| !targets_for(ctx, d.clone()).is_empty())
        .collect();
    if digivolvers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let mut cands = Vec::new();
        let mut pairs = Vec::new();
        for source in digivolvers {
            for candidate in targets_for(ctx, source.clone()) {
                let position = cands
                    .iter()
                    .position(|other: &(Zone, usize, CardId)| {
                        other.0 == candidate.0 && other.1 == candidate.1
                    })
                    .unwrap_or_else(|| {
                        cands.push(candidate);
                        cands.len() - 1
                    });
                pairs.push((position, source.clone()));
            }
        }
        let Some((pos, target)) = ctx.pick_card_host_pair_from_zones_prompt(
            cands
                .iter()
                .map(|(zone, _, card)| {
                    (
                        card.clone(),
                        if *zone == Zone::Hand {
                            CardZone::Hand
                        } else {
                            CardZone::Trash
                        },
                    )
                })
                .collect(),
            &pairs,
            &INTO_PICK,
            &DIGIVOLVER_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((zone, index, _)) = cands.get(pos).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![match zone {
            Zone::Hand => Op::BlastDigivolve {
                target,
                hand_index: index,
                payment: Payment::PrintedCost { discount: 1 },
            },
            _ => Op::EffectDigivolveFromTrash {
                controller: ctx.controller,
                target,
                trash_index: index,
                payment: Payment::PrintedCost { discount: 1 },
                requirements: crate::effect_evolution::catalog::bt23_076::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-076",
    name: "シスタモン ブラン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::CS],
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
                "[On Play] Add your top security card to the hand. Then, ＜Recovery +1 ≪Deck≫＞.",
                "【登場時】自分のセキュリティを上から1枚手札に加える。その後、≪リカバリー+1《デッキ》≫。",
                "【登場時】從我方安全區最上面將1張卡片加入手牌。之後，《復活+1《卡組》》。",
                "【登场时】将我方安防区最上方的1张卡牌加入手牌。此后，《恢复+1〈卡组〉》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon suspends, 1 of your other Digimon may digivolve into a Digimon card with [Huckmon] in its name or the [Royal Knight] or [CS] trait in the hand or trash with the digivolution cost reduced by 1.",
                "【自分のターン】このデジモンがレストしたとき、他の自分のデジモン1体を手札/トラッシュの名称に「ハックモン」を含むか特徴に「ロイヤルナイツ」/「CS」を持つデジモンカードに支払う進化コスト-1で進化できる。",
                "【我方回合】此數碼寶貝休息時，我方1隻其他的數碼寶貝可以耗費進化消耗值-1進化成手牌/廢卡區中名稱包含「哈克獸」或擁有「皇家騎士」/「CS」特徵的數碼寶貝卡。",
                "【我方的回合】当此数码宝贝转换为休息状态时，可以将我方另1只数码宝贝以需支付的进化费用-1进化成手牌/废弃区中的名称中包含“哈克兽”或拥有“皇家骑士”/“CS”特征的数码宝贝卡牌。",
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
                run: |ctx| on_play_add_then_recover(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_self_suspend_digivolve_other(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A white Lv.3 digivolver on the field.
    static WHT3: CardDef = CardDef {
        number: "T-W3",
        name: "Whitemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Huckmon]-named Lv.4 whose printed line accepts a white Lv.3 for cost 3 (hand pool).
    static HUCK4: CardDef = CardDef {
        number: "T-HUCK",
        name: "バオハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A [Royal Knight] Lv.4 whose printed line accepts a white Lv.3 for cost 4 (trash pool).
    static RK4: CardDef = CardDef {
        number: "T-RK4",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    // An own Main driver suspending the fixed iid 1 (RED so no white digivolve line accepts it).
    static SUS1: CardDef = CardDef {
        number: "T-SUS1",
        name: "Susonemon",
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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
        g.next_iid = 40;
        g
    }

    // [On Play]: the top security card goes to the hand, then ＜Recovery +1＞ restores the count.
    #[test]
    fn on_play_adds_top_security_then_recovers() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT23-076".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into()), SecCard::down("T-W3".into())];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-W3"),
            "the TOP security card (the Vec tail) went to the hand"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "＜Recovery +1＞ restored the stack"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the recovery card came from the deck"
        );
    }

    // [Your Turn] on suspend: another of your Digimon digivolves into the TRASH [Royal Knight]
    // with the line cost reduced by 1 (4 − 1 = 3); both the hand and trash candidates are offered.
    #[test]
    fn on_suspend_other_digivolves_from_trash_with_discount() {
        let reg = Registry::new(vec![&CARD, &WHT3, &HUCK4, &RK4, &SUS1, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-076"]));
        g.players[0].battle.push(inst(2, &["T-W3"]));
        g.players[0].battle.push(inst(9, &["T-SUS1"]));
        g.players[0].hand = vec!["T-HUCK".into()];
        g.players[0].trash = vec!["T-RK4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    options,
                    locations,
                    combos,
                    ..
                } => {
                    let wanted: Vec<crate::Iid> = {
                        let options: Vec<crate::Iid> = locations
                            .iter()
                            .filter_map(|location| location.as_ref().map(|location| location.iid))
                            .collect();
                        {
                            assert_eq!(
                                options,
                                vec![2],
                                "the suspended Digimon is excluded and the red Lv.3 reaches no line"
                            );
                            vec![2]
                        }
                    };
                    let host = locations
                        .iter()
                        .position(|location| {
                            location
                                .as_ref()
                                .is_some_and(|location| Some(&location.iid) == wanted.first())
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let wanted: Vec<usize> = {
                        let options: Vec<CardId> = card_indices
                            .iter()
                            .map(|&index| options[index].clone())
                            .collect();
                        {
                            assert_eq!(
                                options.len(),
                                2,
                                "the hand [Huckmon] AND the trash [RK] offered"
                            );
                            // Index 1 = the trash [Royal Knight] (hand candidates enumerate first).
                            vec![1]
                        }
                    };
                    let card = card_indices[wanted[0]];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![2],
                        "the suspended Digimon is excluded and the red Lv.3 reaches no line"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options.len(),
                        2,
                        "the hand [Huckmon] AND the trash [RK] offered"
                    );
                    // Index 1 = the trash [Royal Knight] (hand candidates enumerate first).
                    e.answer_choice(Answer::Indices(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let d = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("digivolver");
        assert_eq!(
            d.stack_top().map(String::as_str),
            Some("T-RK4"),
            "digivolved into the trash [Royal Knight]"
        );
        assert!(
            c.players[0].trash.iter().all(|x| x != "T-RK4"),
            "it left the trash"
        );
        assert_eq!(c.memory, 2, "line cost 4 − 1 = 3 paid (5 → 2)");
    }

    // A cost reduction is not a requirement waiver — the trash [Royal Knight]'s white Lv.3 line
    // refuses the RED Lv.3, so that Digimon is not offered as a digivolver at all.
    #[test]
    fn a_digivolver_no_printed_line_accepts_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &WHT3, &RK4, &SUS1, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-076"]));
        g.players[0].battle.push(inst(2, &["T-W3"]));
        g.players[0].battle.push(inst(9, &["T-SUS1"]));
        g.players[0].trash = vec!["T-RK4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut offered: Vec<Vec<crate::Iid>> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let wanted: Vec<crate::Iid> = {
                        let options: Vec<crate::Iid> = locations
                            .iter()
                            .filter_map(|location| location.as_ref().map(|location| location.iid))
                            .collect();
                        {
                            offered.push(options);
                            vec![2]
                        }
                    };
                    let host = locations
                        .iter()
                        .position(|location| {
                            location
                                .as_ref()
                                .is_some_and(|location| Some(&location.iid) == wanted.first())
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    offered.push(options);
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(offered, vec![vec![2]], "the red Lv.3 is not a digivolver");
        let c = e.committed();
        let red = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .expect("the red Lv.3");
        assert_eq!(red.stack(), ["T-SUS1"], "its stack is untouched");
        let white = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the white Lv.3");
        assert_eq!(white.stack_top().map(String::as_str), Some("T-RK4"));
    }

    // With only the red Lv.3 beside the suspending Digimon nothing can digivolve, so the gate is
    // never asked.
    #[test]
    fn no_reachable_digivolver_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &RK4, &SUS1, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-076"]));
        g.players[0].battle.push(inst(9, &["T-SUS1"]));
        g.players[0].trash = vec!["T-RK4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(!gate, "no digivolver can reach a line → no gate");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-RK4"),
            "the card stayed in the trash"
        );
        assert_eq!(c.memory, 5, "nothing was paid");
    }

    // [Your Turn] gate: an opponent-turn suspend never offers the digivolve.
    #[test]
    fn opponent_turn_suspend_is_silent() {
        // An OPPONENT Main driver suspending iid 1 during p1's turn.
        static OPP_SUS1: CardDef = CardDef {
            number: "T-OSUS",
            name: "Oppsusmon",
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &WHT3, &HUCK4, &OPP_SUS1]);
        let mut g = base();
        g.turn = 1;
        g.memory = -5;
        g.players[0].battle.push(inst(1, &["BT23-076"]));
        g.players[0].battle.push(inst(2, &["T-W3"]));
        g.players[0].hand = vec!["T-HUCK".into()];
        g.players[1].battle.push(inst(9, &["T-OSUS"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 9 }),
            StepResult::Idle,
            "[Your Turn] — no offer on the opponent's turn"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the suspend itself still happened"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(1),
            "no digivolve"
        );
    }
}
