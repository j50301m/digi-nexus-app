//! BT20-098 Apparition Legion（アパリションレギオン） — Option / Purple / play cost 8 / [LIBERATOR].
//! [Effect]
//!   [Main] By returning 9 levels' total worth of Digimon cards from your opponent's trash to the
//!     bottom of the deck, you may play 1 [Ghost] trait Digimon card of each returned card's level from
//!     your trash without paying the costs. Then, the Digimon this effect played gain ＜Rush＞ and
//!     ＜Blocker＞ until the end of your opponent's turn.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 level 5 or lower Digimon card with the [Ghost] trait from your
//!   trash without paying the cost.
//! Q&A:
//!   Q4439 — a "by doing X" condition can't be met by a partial payment: you must return Digimon cards
//!     until the total is EXACTLY 9 levels (you can't stop short at ≤8).
//!   Q4440 — returning a Lv.3 + a Lv.6 lets you play a Lv.3 and a Lv.6 [Ghost] (one per returned level).
//!   Q4441 — returning three Lv.3 cards lets you play three Lv.3 [Ghost] cards (one per returned card).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_098::MAIN_GATE;
use crate::decision::prompt::catalog::bt20_098::MAIN_RETURN_PICK;
use crate::decision::prompt::catalog::bt20_098::PLAY_GHOST_PICK;
use crate::decision::prompt::catalog::bt20_098::SECURITY_GATE;

/// A Digimon card with the [Ghost] trait (§A7 rule-trait view).
fn ghost(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt20_098::TRAIT_EXACT_1.matches(&def)
}

/// A ≤Lv.5 [Ghost] Digimon — the [Security] free-play predicate.
fn ghost_le5(def: LiveCard<'_>) -> bool {
    ghost(def) && def.printed_level().matches(|l| l <= 5)
}

static RETURN_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::ReturnOpponentTrashByLevels {
        levels: CostTrashLevels::Total(9),
        prompt: &MAIN_RETURN_PICK,
        bottom: true,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let levels = paid
            .applied()
            .returned_cards(0)
            .iter()
            .map(|id| {
                ctx.registry
                    .get(id)
                    .map_or(CardNumber::ABSENT, |d| d.printed_level())
            })
            .collect();
        play_levels(ctx, levels, until_their_turn_end(ctx))
    }),
});

// Q4440/Q4441: one slot per returned card, including repeated levels.
fn play_levels(ctx: &Ctx, levels: Vec<CardNumber<u8>>, dur: Duration) -> RunResult {
    let player = ctx.controller;
    let mut selected = Vec::new();
    for level in levels {
        let candidates: Vec<_> = ctx
            .game
            .trash(player)
            .iter()
            .enumerate()
            .filter(|(index, card)| {
                !selected.contains(index)
                    && ctx
                        .registry
                        .get(card)
                        .is_some_and(|d| ghost(d) && d.printed_level().equal_to(level))
            })
            .collect();
        if candidates.is_empty() {
            continue;
        }
        let cards = candidates.iter().map(|(_, card)| (*card).clone()).collect();
        if let Some(&(index, _)) = ctx
            .for_play(
                player,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(cards, 0, 1, &PLAY_GHOST_PICK),
            )?
            .first()
            .and_then(|&index| candidates.get(index))
        {
            selected.push(index);
        }
    }
    Ok(Outcome::then_sequence(
        Simultaneous::PlayWithoutPaying {
            sources: selected
                .into_iter()
                .map(|index| PlaySource::Zone {
                    player,
                    zone: Zone::Trash,
                    index,
                })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops(),
        move |_, applied| {
            let played = applied.played();
            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: played.clone(),
                    keyword: Kw::Rush,
                    duration: dur.clone(),
                },
                Op::GrantKeyword {
                    targets: played,
                    keyword: Kw::Blocker,
                    duration: dur,
                },
            ]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-098",
    name: "アパリションレギオン",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(8),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 level 5 or lower Digimon card with the [Ghost] trait from your trash without paying the cost.",
                "【セキュリティ】自分のトラッシュから、特徴に「ゴースト型」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方廢卡區中，1張擁有「幽靈型」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的废弃区中，不支付费用登场1张拥有“幽灵型”特征且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By returning 9 levels' total worth of Digimon cards from your opponent's trash to the bottom of the deck, you may play 1 [Ghost] trait Digimon card of each returned card's level from your trash without paying the costs. Then, the Digimon this effect played gain ＜Rush＞ and ＜Blocker＞ until the end of your opponent's turn.",
                "【メイン】相手のトラッシュから、デジモンカードをLv.合計9になるようにデッキの下に戻すことで、自分のトラッシュから、特徴に「ゴースト型」を持ち、戻したカードと同じLv.のデジモンカード1枚ずつをコストを支払わずに登場できる。その後、この効果で登場したデジモンは相手のターン終了まで、≪速攻≫と≪ブロッカー≫を得る。",
                "【主要】從對方廢卡區中，將Lv.合計9的數碼寶貝卡放回卡組下面，從我方廢卡區中，擁有「幽靈型」特徵、和放回卡組的卡片相同Lv.的數碼寶貝卡各1張不需耗費消耗值即可登場。之後，以此效果登場的數碼寶貝在對方回合結束前，獲得《速攻》和《格擋》。",
                "【主要】可从对方的废弃区中，将Lv.数值合计为9的数码宝贝卡牌放回到其卡组最下方，并可以从我方的废弃区中，不支付费用登场拥有“幽灵型”特征且与被放回的卡牌相同Lv.的数码宝贝卡牌各1张。此后，直到对方的回合结束为止，通过此效果登场的数码宝贝获得《速攻》和《阻挡者》效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &RETURN_PLAY_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    play_one_card_from_zones_gated(ctx, &[Zone::Trash], ghost_le5, &SECURITY_GATE)
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GHOST3: CardDef = CardDef {
        number: "T-GH3",
        name: "ゴースモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    // A plain purple field Digimon used only as the §4-22 colour anchor — a DISTINCT name from the
    // played [Ghost]s so the post-play `find` locates the played instance, not the anchor.
    static PURPLE_ANCHOR: CardDef = CardDef {
        number: "T-PUR",
        name: "Anchormon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GHOST6: CardDef = CardDef {
        number: "T-GH6",
        name: "ファントモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    // Opponent-trash Digimon (no [Ghost] needed — only their LEVELS matter for the return).
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000), // a printed DP: a DP-less battle-area Digimon is a §17-1-3-2-1 stray (trashed)
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: return an opp-trash Lv.3 + Lv.6 (sum 9), then play a Lv.3 + a Lv.6 [Ghost] from your
    // trash for free, each with ＜Rush＞. REVERT-PROOF on the subset-sum gate.
    #[test]
    fn returns_nine_levels_then_plays_one_ghost_per_level() {
        for accept_second in [false, true] {
            let reg = Registry::new(vec![
                &CARD,
                &GHOST3,
                &GHOST6,
                &OPP3,
                &OPP6,
                &FILLER,
                &PURPLE_ANCHOR,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 8;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, "T-PUR")); // a purple field Digimon = the §4-22 colour anchor
            g.players[0].hand = vec!["BT20-098".into()];
            g.players[0].trash = vec!["T-GH3".into(), "T-GH6".into()]; // [Ghost] Lv.3 + Lv.6 to play
            // Opponent's trash: a Lv.3 + a Lv.6 (sum 9), plus a Lv.2 distractor.
            g.players[1].trash = vec!["T-O3".into(), "T-O6".into(), "T-FILL".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
            );
            let mut guard = 0;
            let mut saw_second_play = false;
            while r == StepResult::AwaitDecision && guard < 40 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Bool(true),
                        )
                    }
                    // Each forced single pick (return cards, then play [Ghost] of each level) → index 0.
                    DecisionKind::ChooseCardsSumCapped {
                        min_total,
                        cap,
                        axis,
                        ..
                    } => {
                        assert_eq!((min_total, cap), (9, 9));
                        assert_eq!(axis, crate::SumAxis::Level);
                        e.answer_choice(Answer::Indices(vec![0, 1]))
                    }
                    DecisionKind::ChooseCards { options, .. } => {
                        if options.iter().any(|c| c == "T-GH6") {
                            saw_second_play = true;
                            assert_eq!(
                                e.game().players[0].battle.len(),
                                1,
                                "all play choices precede the first entry"
                            );
                            e = Engine::restore(e.snapshot(), &reg);
                        }
                        if options.iter().any(|c| c == "T-GH6") && !accept_second {
                            crate::cards::common::resume_with_placement_order(
                                &mut e,
                                Answer::Indices(vec![]),
                            )
                        } else {
                            crate::cards::common::resume_with_placement_order(
                                &mut e,
                                Answer::Indices(vec![0]),
                            )
                        }
                    }
                    // Resolve pending effects in order.
                    DecisionKind::ChoosePendingEffect { options } => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Number(options.len() as i32),
                        )
                    }
                    _ => crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![]),
                    ),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(saw_second_play);
            let c = e.committed();
            // The opp Lv.3 + Lv.6 left the opp trash (returned to their deck bottom).
            assert!(
                !c.players[1].trash.iter().any(|x| x == "T-O3"),
                "opp Lv.3 returned"
            );
            assert!(
                !c.players[1].trash.iter().any(|x| x == "T-O6"),
                "opp Lv.6 returned"
            );
            assert!(
                c.players[1].trash.iter().any(|x| x == "T-FILL"),
                "the Lv.2 stayed (not part of the 9)"
            );
            assert!(
                c.players[1]
                    .deck
                    .iter()
                    .filter(|x| *x == "T-O3" || *x == "T-O6")
                    .count()
                    == 2
            );
            // Both [Ghost] cards were played from your trash, one per returned level.
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-GH3")),
                "a Lv.3 [Ghost] was played"
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-GH6")),
                accept_second
            );
            assert_eq!(
                c.players[0].trash.iter().any(|c| c == "T-GH6"),
                !accept_second
            );
            // The played Digimon gained ＜Rush＞.
            let g3 = c.players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some("T-GH3"))
                .unwrap();
            assert!(
                crate::has_keyword(c, &reg, g3.iid, Property::Rush),
                "played [Ghost] gained ＜Rush＞"
            );
            assert!(
                crate::has_keyword(c, &reg, g3.iid, Property::Blocker),
                "played [Ghost] gained ＜Blocker＞"
            );
            if accept_second {
                let g6 = c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.stack_top().map(String::as_str) == Some("T-GH6"))
                    .unwrap();
                assert!(crate::has_keyword(c, &reg, g6.iid, Property::Rush));
                assert!(crate::has_keyword(c, &reg, g6.iid, Property::Blocker));
            }
        }
    }

    // [Main] revert-proof: an opp trash with no subset summing to 9 (Lv.3 + Lv.4 = 7) → no gate, no
    // returns, no plays.
    #[test]
    fn no_subset_to_nine_does_nothing() {
        static OPP4: CardDef = CardDef {
            number: "T-O4",
            name: "Opp4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GHOST3, &OPP3, &OPP4, &FILLER, &PURPLE_ANCHOR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-PUR")); // a purple field Digimon = the §4-22 colour anchor
        g.players[0].hand = vec!["BT20-098".into()];
        g.players[0].trash = vec!["T-GH3".into()];
        g.players[1].trash = vec!["T-O3".into(), "T-O4".into()]; // 7 only — no subset = 9
        let mut e = Engine::new(g, &reg);
        let mut offered = false;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                offered = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !offered,
            "no subset sums to 9 → the [Main] clause is never offered"
        );
        let c = e.committed();
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-O3"),
            "opp trash untouched"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-O4"),
            "opp trash untouched"
        );
        assert_eq!(c.memory, 0, "only the use cost 8 paid (8 → 0)");
    }

    // [Security]: play a ≤Lv.5 [Ghost] from your trash for free.
    #[test]
    fn security_plays_ghost_from_trash() {
        let reg = Registry::new(vec![&CARD, &GHOST3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-FILL")); // attacker
        g.players[1].security = vec!["BT20-098".into()];
        g.players[1].trash = vec!["T-GH3".into()];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The post-gate "which [Ghost] to play" pick (only T-GH3) → index 0.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GH3")),
            "the ≤Lv.5 [Ghost] was played from the trash for free"
        );
    }

    // Blocked step 1, with the block landing on ONE play out of two: an EX3-012-style
    // ≤5000 DP play lock stops the Lv.3 [Ghost] (DP 3000) but not the Lv.6 (DP 11000). The Lv.6's
    // trash index is read after the blocked play, so it still names the card the player chose, and
    // ＜Blocker＞ goes to the instance that really entered. The old batch predicted both: it shifted
    // the Lv.6's index down by the play that never happened (so it re-picked the blocked Lv.3 and
    // played nothing at all) and aimed ＜Blocker＞ at `next_iid + k`.
    #[test]
    fn a_blocked_play_shifts_neither_the_next_index_nor_the_grant() {
        let reg = Registry::new(vec![
            &CARD,
            &GHOST3,
            &GHOST6,
            &OPP3,
            &OPP6,
            &FILLER,
            &PURPLE_ANCHOR,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.cant_play_digimon_under_dp_by_effect = Some((0, 5000)); // stops the Lv.3 [Ghost] only
        g.players[0].battle.push(inst(1, "T-PUR"));
        g.players[0].hand = vec!["BT20-098".into()];
        g.players[0].trash = vec!["T-GH3".into(), "T-GH6".into()];
        g.players[1].trash = vec!["T-O3".into(), "T-O6".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCardsSumCapped {
                    min_total,
                    cap,
                    axis,
                    ..
                } => {
                    assert_eq!((min_total, cap), (9, 9));
                    assert_eq!(axis, crate::SumAxis::Level);
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-GH3"),
            "the ≤5000 DP lock held: the Lv.3 [Ghost] stayed in the trash"
        );
        let g6 = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-GH6"))
            .expect("the Lv.6 [Ghost] was played — its index was read after the blocked play");
        assert!(
            crate::has_keyword(c, &reg, g6.iid, Property::Blocker),
            "＜Blocker＞ landed on the Digimon this effect really played"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Blocker),
            "the field anchor, which this effect never played, gained nothing"
        );
    }
}
