//! BT17-099 Awakening of the Sun（日輪の覚醒） — Option / Yellow / play 3.
//! [Effect] [Main] You may play 1 [Marcus Damon] or [Rhythm] from your hand or trash without paying
//!   the cost. Then, place this card in the battle area.
//!   [All Turns] When one of your Tamers is deleted or returned to the hand, ＜Delay＞.
//!   ・1 of your Digimon may digivolve into a Digimon card with [ShineGreymon] in its name in the
//!     hand without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 card with [Marcus Damon] or [Rhythm] in its name from your
//!   hand or trash without paying the cost. Then, place this card in the battle area.
//! Q&A:
//!   Q2894 — the ＜Delay＞ digivolve does NOT ignore the digivolution requirements; you can only
//!     digivolve into a [ShineGreymon] whose printed line accepts the chosen source.
//!   Q2895 — the [ShineGreymon] target comes from the HAND.

use crate::card_query::catalog::bt17_099 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_099::DELAY_GATE;
use crate::decision::prompt::catalog::bt17_099::DELAY_SOURCE_PICK;
use crate::decision::prompt::catalog::bt17_099::DELAY_TARGET_PICK;
use crate::decision::prompt::catalog::bt17_099::MAIN_GATE;
use crate::decision::prompt::catalog::bt17_099::SEC_GATE;

/// §2-3-1-2 "[Marcus Damon]/[Rhythm]" — the `[Main]` box names the two cards themselves.
fn marcus_or_rhythm(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d) || query::PRINTED_2.matches(&d)
}

/// §2-3-1-3 "with [Marcus Damon] or [Rhythm] in its name" — the `[Security]` box.
fn marcus_or_rhythm_in_name(d: LiveCard<'_>) -> bool {
    query::PRINTED_3.matches(&d) || query::PRINTED_4.matches(&d)
}

/// A [ShineGreymon]-name Digimon card — the ＜Delay＞ digivolution target.
fn shinegreymon_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_SHINEGREYMON.matches(&d)
}

/// The hand slots `source` could digivolve into (Q2894: the requirements still apply).
fn shinegreymon_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt17_099::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| shinegreymon_card(d),
    )
}

/// Your Digimon with at least one such slot (Q2894).
fn shinegreymon_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|s| !shinegreymon_slots(ctx, s.clone()).is_empty())
        .collect()
}

fn main_play_then_place(ctx: &ActivationCtx) -> RunResult {
    let play = pick_free_play_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        marcus_or_rhythm,
        &MAIN_GATE,
    )?;
    let mut ops: Vec<Op> = play.into_iter().collect();
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

const DELAY_DIGIVOLVE_INTO_SHINEGREYMON_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let matches = match &ctx.event {
            Event::Deleted { members } => members.iter().any(|m| {
                m.facts
                    .as_ref()
                    .is_some_and(|d| d.owner == ctx.controller && d.is_tamer)
            }),
            Event::CardReturnedToHand { members } => members.iter().any(|m| {
                m.facts
                    .as_ref()
                    .is_some_and(|d| d.owner == ctx.controller && d.is_tamer)
            }),
            _ => false,
        };
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        if !matches
            || ctx
                .game
                .instance(&self_iid)
                .is_none_or(|i| i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // §15-7-5: the §16-17 cost (trash this Option) is the whole offer test — whether any source can
        // accept a hand [ShineGreymon] (Q2894) is the BENEFIT's candidate set, rebuilt post-cost below.

        // Ordinary effect Hand preparation supports the opponent's turn and waives only payment.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the candidates, the source and the line are read on the board
            // the cost left behind.
            let sources = shinegreymon_sources(ctx);
            if sources.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(source) = ctx
                .pick_from_iids_prompt(sources, 0, 1, &DELAY_SOURCE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let valid_targets: Vec<usize> = shinegreymon_slots(ctx, source.clone());
            let opts: Vec<CardId> = valid_targets
                .iter()
                .filter_map(|&hi| ctx.game.own_hand().get(hi).cloned())
                .collect();
            let Some(&tpos) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &DELAY_TARGET_PICK)?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(&hand_index) = valid_targets.get(tpos) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: source,
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt17_099::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

fn security(ctx: &ActivationCtx) -> RunResult {
    let play = pick_free_play_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        marcus_or_rhythm_in_name,
        &SEC_GATE,
    )?;
    let mut ops: Vec<Op> = play.into_iter().collect();
    ops.push(Op::PlaceThisOptionInBattle); // "Then, place this card in the battle area."
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-099",
    name: "日輪の覚醒",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    effect_texts: &[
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
                "[Main] You may play 1 [Marcus Damon] or [Rhythm] from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【メイン】自分の手札/トラッシュから、「大門大」/「リズム」1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌/廢卡區中，1張「大門大」/「莉茲姆」不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌/废弃区中，不支付费用登场1张“大门大”/“莉兹姆”。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 card with [Marcus Damon] or [Rhythm] in its name from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【セキュリティ】自分の手札/トラッシュから、名称に「大門大」/「リズム」を含むカード1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方手牌/廢卡區中，1張名稱包含「大門大」/「莉茲姆」的卡片不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张名称中包含“大门大”/“莉兹姆”的卡牌。此后，此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When one of your Tamers is deleted or returned to the hand, ＜Delay＞.・1 of your Digimon may digivolve into a Digimon card with [ShineGreymon] in its name in the hand without paying the cost.",
                "【お互いのターン】自分のテイマーが消滅したときか、手札に戻ったとき、≪ディレイ≫。・自分のデジモン1体を名称に「シャイングレイモン」を含むデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】我方馴獸師消滅時、或放回手牌時，《延遲》。・我方1隻數碼寶貝不需耗費消耗值即可進化成名稱包含「閃光暴龍獸」的數碼寶貝卡。",
                "【双方的回合】当我方的驯兽师被消灭时，或放回到手牌中时，《延迟》。\n·可以不支付费用将我方1只数码宝贝进化成手牌中的名称中包含“闪光暴龙兽”的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_play_then_place(ctx),
        }),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_DIGIVOLVE_INTO_SHINEGREYMON_STAGES,
            },
        ),
        Effect::staged(
            When::WhenCardReturnedToHand,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_DIGIVOLVE_INTO_SHINEGREYMON_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MARCUS: CardDef = CardDef {
        number: "T-MARCUS",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.5 yellow source the [ShineGreymon] line accepts.
    static GEOGREYMON: CardDef = CardDef {
        number: "T-GEO",
        name: "ジオグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SHINEGREYMON: CardDef = CardDef {
        number: "T-SHINE",
        name: "シャイングレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // An opponent Option that deletes 1 of the controller's Digimon/Tamer.
    static OPP_KILL: CardDef = CardDef {
        number: "T-KILL",
        name: "Killoption",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                static P: PromptRef = PromptRef::new("delete", "", "", "");
                // delete a chosen opponent (the controller of this option) field card by iid
                let opp = 1 - ctx.controller;
                let cands: Vec<crate::InstanceRef> =
                    ctx.game.battle(opp).map(|i| i.iid()).collect();
                Ok(match ctx.pick_from_iids_prompt(cands, 1, 1, &P)?.first() {
                    Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: iid.clone(),
                    }]),
                    None => crate::OutcomeData::Nothing,
                })
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // [Main]: play a [Marcus Damon] from hand for free, then place the Option in the battle area.
    #[test]
    fn main_plays_marcus_then_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &MARCUS, &GEOGREYMON]);
        for accept in [false, true] {
            let mut g = game();
            g.players[0].battle.push(inst(1, &["T-GEO"])); // a yellow Digimon (colour req)
            g.players[0].hand = vec!["BT17-099".into(), "T-MARCUS".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                if !accept && matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) {
                    r = e.answer_choice(Answer::Bool(false));
                    continue;
                }
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(accept))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-MARCUS")),
                accept
            );
            assert_eq!(c.players[0].hand.iter().any(|c| c == "T-MARCUS"), !accept);
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("BT17-099")),
                "the Option landed in the battle area"
            );
        }
    }

    // ＜Delay＞ observer: a turn AFTER placement, the opponent deletes one of your Tamers → digivolve
    // a friendly source into [ShineGreymon] in hand for free (reqs enforced).
    #[test]
    fn delay_digivolves_into_shinegreymon_when_your_tamer_leaves() {
        // A Black Digimon p1 controls so the Black Option meets its §4-22 colour requirement.
        static BLACKMON: CardDef = CardDef {
            number: "T-BLK",
            name: "Blackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static BOUNCE: CardDef = CardDef {
            number: "T-BOUNCE",
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(2),
                        },
                    ]))
                },
            })],
            name: "Bounce option",
            card_type: CardType::Option,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &MARCUS,
            &GEOGREYMON,
            &SHINEGREYMON,
            &OPP_KILL,
            &BLACKMON,
            &BOUNCE,
        ]);
        for bounce in [false, true] {
            for accept in [false, true] {
                let mut g = game();
                g.turn = 1; // opponent's turn; [All Turns] observer
                g.memory = -5;
                let mut opt = inst(1, &["BT17-099"]).with_effect_placement();
                opt.entered_turn = 1; // placed a previous turn (lock cleared)
                g.players[0].battle.push(opt);
                g.players[0].battle.push(inst(2, &["T-MARCUS"])); // your Tamer (the leaver)
                g.players[0].battle.push(inst(3, &["T-GEO"])); // the Lv.5 digivolve source
                g.players[0].hand = vec!["T-SHINE".into()];
                g.players[0].deck = vec!["T-GEO".into(); 3]; // §8-1-3 digivolve draw
                g.players[1].battle.push(inst(9, &["T-BLK"])); // p1's Black Digimon (Option colour requirement)
                g.players[1].hand = vec![if bounce {
                    "T-BOUNCE".into()
                } else {
                    "T-KILL".into()
                }];
                let mut e = Engine::new(g, &reg);
                let mut r = e.act(Action::UseOption {
                    player: 1,
                    hand_idx: 0,
                });
                let mut saw_source = false;
                let mut guard = 0;
                while r == StepResult::AwaitDecision && guard < 40 {
                    guard += 1;
                    let kind = e.decision().expect("d").kind.selection_kind().clone();
                    r = match kind {
                        DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                            e.answer_choice(Answer::Iids(vec![2])) // opponent deletes your Tamer iid 2
                        }
                        DecisionKind::YesNo | DecisionKind::Confirm => {
                            e.answer_choice(Answer::Bool(true))
                        }
                        DecisionKind::ChooseDigimon { min, .. } => {
                            saw_source = true;
                            assert_eq!(min, 0, "paying Delay does not choose the benefit");
                            assert!(e.game().players[0].trash.iter().any(|c| c == "BT17-099"));
                            assert_eq!(
                                e.game().players[0].hand,
                                if bounce {
                                    vec!["T-SHINE", "T-MARCUS"]
                                } else {
                                    vec!["T-SHINE"]
                                }
                            );
                            assert_eq!(e.game().players[0].deck.len(), 3);
                            e.answer_choice(Answer::Iids(if accept { vec![3] } else { vec![] }))
                        }
                        DecisionKind::ChooseCards { .. } => {
                            e.answer_choice(Answer::Indices(vec![0]))
                        } // the ShineGreymon
                        DecisionKind::ChoosePendingEffect { options } => {
                            e.answer_choice(Answer::Number(options.len() as i32))
                        }
                        _ => e.answer_choice(Answer::Bool(true)),
                    };
                }
                assert!(saw_source);
                assert_eq!(r, StepResult::Idle);
                let c = e.committed();
                assert_eq!(c.memory, -3, "only the opponent's original Option was paid");
                assert_eq!(
                    c.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 3)
                        .unwrap()
                        .stack()
                        .last()
                        .map(String::as_str),
                    Some(if accept { "T-SHINE" } else { "T-GEO" })
                );
                let expected = match (bounce, accept) {
                    (true, true) => vec!["T-MARCUS", "T-GEO"],
                    (true, false) => vec!["T-SHINE", "T-MARCUS"],
                    (false, true) => vec!["T-GEO"],
                    (false, false) => vec!["T-SHINE"],
                };
                assert_eq!(c.players[0].hand, expected);
                assert_eq!(c.players[0].deck.len(), if accept { 2 } else { 3 });
                assert!(
                    c.players[0].trash.iter().any(|x| x == "BT17-099"),
                    "the ＜Delay＞ activation trashed the Option"
                );
            }
        }
    }

    // §15-7-5: the §16-17 trash cost is payable, so the gate is offered with no [ShineGreymon] in
    // hand — the Option really goes to the trash and the digivolve half finds nothing.
    #[test]
    fn the_delay_gate_is_offered_with_no_shinegreymon_in_hand() {
        static BLACKMON: CardDef = CardDef {
            number: "T-BLK",
            name: "Blackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &MARCUS,
            &GEOGREYMON,
            &SHINEGREYMON,
            &OPP_KILL,
            &BLACKMON,
        ]);
        let mut g = game();
        g.turn = 1;
        g.memory = -5;
        let mut opt = inst(1, &["BT17-099"]).with_effect_placement();
        opt.entered_turn = 1;
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, &["T-MARCUS"])); // your Tamer (the leaver)
        g.players[0].battle.push(inst(3, &["T-GEO"]));
        g.players[0].hand = vec![]; // no [ShineGreymon] to digivolve into
        g.players[1].battle.push(inst(9, &["T-BLK"]));
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { ref options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is offered — the trash cost is payable");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT17-099"),
            "the cost really was paid — the Option is in the trash"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .expect("source")
                .stack()
                .last()
                .map(String::as_str),
            Some("T-GEO"),
            "nothing digivolved"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // box2 [Security]: play a [Marcus Damon]/[Rhythm] card from hand free, then place this card in
    // the battle area.
    #[test]
    fn security_plays_marcus_then_places_self() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MARCUS, &ATTACKER]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.memory = 0;
            g.next_iid = 50;
            g.players[1].battle.push(inst(1, &["T-ATK"]));
            g.players[0].hand = vec!["T-MARCUS".into()];
            g.players[0].security = vec!["BT17-099".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                if !accept && matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) {
                    r = e.answer_choice(Answer::Bool(false));
                    continue;
                }
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(accept))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-MARCUS")),
                accept
            );
            assert_eq!(c.players[0].hand.iter().any(|c| c == "T-MARCUS"), !accept);
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("BT17-099")),
                "the security reveal placed this Option in the battle area"
            );
        }
    }
}
