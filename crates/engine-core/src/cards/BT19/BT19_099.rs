//! BT19-099 The Wicked God Descends!（邪・神・降・臨！！） — Option / Purple / use cost 4 / [Wicked God].
//! [Effect]
//!   [Main] You may play 1 [Composite] trait Digimon card from your trash with the play cost reduced
//!   by 4. Then, place this card in the battle area.
//!   [All Turns] When any of your Digimon with [Millenniummon] in their names would leave the battle
//!   area, ＜Delay＞.
//!   ・You may play 1 [Wicked God] trait Digimon card with a play cost 1 higher than that Digimon
//!   from your hand or trash without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] Place this card in the battle area.
//! Q&A: Q3175 — if multiple [Millenniummon]-named Digimon with different play costs would leave at the
//!   same time, choose 1 of them affected by the removal and play 1 [Wicked God] with a play cost 1
//!   higher than THAT chosen Digimon.

use crate::card_query::catalog::bt19_099 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_099::LEAVING_PICK;

use crate::decision::prompt::catalog::bt19_099::DELAY_GATE;
use crate::decision::prompt::catalog::bt19_099::DELAY_PICK;
use crate::decision::prompt::catalog::bt19_099::PLAY_COMPOSITE_PICK;

fn composite_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt19_099::TRAIT_EXACT_1.matches(&d)
}

/// `(zone, index, card)` for every [Wicked God] Digimon card of printed play cost `cost` in the
/// controller's hand or trash.
fn wicked_god_sources(ctx: &Ctx, cost: CardNumber<i32>) -> Vec<(Zone, usize, CardId)> {
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    for &zone in &[Zone::Hand, Zone::Trash] {
        let cards = match zone {
            Zone::Hand => ctx.game.own_hand().to_vec(),
            _ => ctx.game.trash(ctx.controller).to_vec(),
        };
        for (i, c) in cards.iter().enumerate() {
            let ok = ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.play_cost().equal_to(cost)
                    && crate::card_query::catalog::bt19_099::TRAIT_EXACT_2.matches(&d)
            });
            if ok {
                cands.push((zone, i, c.clone()));
            }
        }
    }
    cands
}

/// On-use `[Main]`: optionally play a [Composite] from the trash for cost −4, then keep this card in
/// the battle area.
fn main_play_composite_then_place(ctx: &Ctx) -> RunResult {
    let cands: Vec<usize> = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(composite_digimon))
        .map(|(i, _)| i)
        .collect();
    let mut ops: Vec<Op> = Vec::new();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(ctx.controller).get(i).cloned())
            .collect();
        if let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_COMPOSITE_PICK),
            )?
            .first()
            && let Some(&index) = cands.get(pos)
        {
            ops.push(Op::PlayCardFromZone {
                payment: Payment::PrintedCost { discount: 4 },
                player: ctx.controller,
                zone: Zone::Trash,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    // "Then, place this card in the battle area." — UNCONDITIONAL.
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// `[All Turns]` ＜Delay＞ board observer: a [Millenniummon] of the controller would leave.
static DELAY_WHEN_MILLENNIUMMON_LEAVES_CAPTURE: Capture<(), Vec<(Iid, CardNumber<i32>)>> =
    Capture::new(
        |ctx, _| {
            let Event::WouldLeaveBoard { members } = &ctx.event else {
                return Ok(None);
            };
            let leavers: Vec<Iid> = members
                .iter()
                .filter(|m| {
                    (true)
                        && m.facts.as_ref().is_some_and(|d| {
                            d.owner == ctx.controller
                                && (d.is_digimon
                                    && d.matches_name(&query::NAME_CONTAINS_MILLENNIUMMON))
                        })
                })
                .map(|m| m.iid.clone())
                .collect();
            if leavers.is_empty() {
                return Ok(None);
            }
            let Some(self_iid) = ctx.self_iid.clone() else {
                return Ok(None);
            };
            if ctx
                .game
                .instance(&self_iid)
                .is_none_or(|i| i.entered_turn() == ctx.game.turn_count())
            {
                return Ok(None);
            }
            let costs: Vec<(Iid, CardNumber<i32>)> = members
                .iter()
                .filter(|m| leavers.contains(&m.iid))
                .filter_map(|m| Some((m.iid.clone(), m.facts.as_ref()?.play_cost().plus(1))))
                .collect();
            Ok(Some(costs))
        },
        &EffectStage::By(CostClause {
            clause: CostClauseId::Delay,
            offer: CostOffer::Optional(&DELAY_GATE),
            payment: CostPlan::One(CostPart::TrashSelfOption),
            benefit: &EffectStage::Process(|ctx, input| {
                let costs = input.captured();
                // §15-7-2 / §15-8-3-7: which card to play is asked only once this Option was really
                // trashed, over the hand and trash as the cost left them.
                let eligible: Vec<Iid> = costs
                    .iter()
                    .filter(|(_, cost)| !wicked_god_sources(ctx, *cost).is_empty())
                    .map(|(iid, _)| iid.clone())
                    .collect();
                let Some(leaving) = (match eligible.as_slice() {
                    [only] => Some(only.clone()),
                    _ => ctx
                        .pick_from_iids_prompt(eligible, 1, 1, &LEAVING_PICK)?
                        .first()
                        .cloned(),
                }) else {
                    return Ok(Outcome::Nothing);
                };
                let Some((_, target_cost)) = costs.iter().find(|(iid, _)| *iid == leaving) else {
                    return Ok(Outcome::Nothing);
                };
                let cands = wicked_god_sources(ctx, *target_cost);
                if cands.is_empty() {
                    return Ok(Outcome::Nothing);
                }
                let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
                let zones: Vec<CardZone> = cands
                    .iter()
                    .map(|(z, _, _)| match z {
                        Zone::Hand => CardZone::Hand,
                        _ => CardZone::Trash,
                    })
                    .collect();
                let Some((zone, index, _)) = ctx
                    .for_play(
                        ctx.controller,
                        CardZone::Hand,
                        ctx.pick_from_cards_zoned_prompt(opts, zones, 0, 1, &DELAY_PICK),
                    )?
                    .first()
                    .and_then(|&j| cands.get(j).cloned())
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                    payment: Payment::WithoutPaying,
                    player: ctx.controller,
                    zone,
                    index,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                }]))
            }),
        }),
    );
static DELAY_WHEN_MILLENNIUMMON_LEAVES_STAGES: EffectStage =
    DELAY_WHEN_MILLENNIUMMON_LEAVES_CAPTURE.stage();

pub static CARD: CardDef = CardDef {
    number: "BT19-099",
    name: "邪・神・降・臨！！",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::WICKED_GOD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將這張卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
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
                "[Main] You may play 1 [Composite] trait Digimon card from your trash with the play cost reduced by 4. Then, place this card in the battle area.",
                "【メイン】自分のトラッシュから、特徴に「合成型」を持つデジモンカード1枚を支払う登場コスト-4で登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方廢卡區中，1張擁有「合成型」特徵的數碼寶貝卡耗費登場消耗值-4即可登場。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的废弃区中，以需支付的登场费用-4登场1张拥有“合成型”特征的数码宝贝卡牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your Digimon with [Millenniummon] in their names would leave the battle area, ＜Delay＞.・You may play 1 [Wicked God] trait Digimon card with a play cost 1 higher than that Digimon from your hand or trash without paying the cost.",
                "【お互いのターン】名称に「ミレニアモン」を含む自分のデジモンがバトルエリアを離れるとき、≪ディレイ≫。・自分の手札/トラッシュから、そのデジモンより登場コストが1高い特徴に「邪神型」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】我方名稱包含「千年獸」的數碼寶貝即將離開戰鬥區時，《延遲》。・從我方手牌/廢卡區中，1張比該數碼寶貝的登場消耗值多1、擁有「邪神型」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当我方名称中包含“千年兽”的数码宝贝将要离开战斗区时，《延迟》。\n·可以从我方的手牌/废弃区中，不支付费用登场1张登场费用比该数码宝贝高1且拥有“邪神型”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_play_composite_then_place(ctx),
        }),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_WHEN_MILLENNIUMMON_LEAVES_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Composite] Digimon in the trash (the [Main] play target).
    static COMPOSITE: CardDef = CardDef {
        number: "T-COMP",
        name: "ムゲンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::COMPOSITE],
        ..CardDef::EMPTY
    };
    // A [Millenniummon]-named Digimon (the leaver) — play cost 7.
    static MILLEN: CardDef = CardDef {
        number: "T-MIL",
        name: "ムーンミレニアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::WICKED_GOD],
        ..CardDef::EMPTY
    };
    // A [Wicked God] with play cost 8 (= leaver 7 + 1) for the ＜Delay＞.
    static WICKED8: CardDef = CardDef {
        number: "T-WG8",
        name: "ズィードミレニアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(16000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::WICKED_GOD],
        ..CardDef::EMPTY
    };
    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_plays_composite_discounted_then_places_self() {
        let reg = Registry::new(vec![&CARD, &COMPOSITE, &PURPLE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-PUR"])); // purple field for the colour req
        g.players[0].hand = vec!["BT19-099".into()];
        g.players[0].trash = vec!["T-COMP".into()]; // cost-12 Composite
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // memory: 10 − 4 (use cost) − (12 − 4 discount) = 10 − 4 − 8 = −2 → the Composite was played.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-COMP")),
            "the [Composite] was played from the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-099")),
            "the Option is placed in the battle area"
        );
    }

    // effect[2] [Security]: places this card in the battle area.
    #[test]
    fn security_places_option_in_battle() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Attackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-ATK"]));
        g.players[0].security = vec!["BT19-099".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-099")),
            "the Option was placed in the battle area from security"
        );
    }

    #[test]
    fn delay_plays_wicked_god_when_millenniummon_leaves() {
        for accept in [true, false] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 5;
            // The Option sits in the battle area from a PRIOR turn (entered_turn 1 < 4).
            let mut opt = stack_of(1, &["BT19-099"]).with_effect_placement();
            opt.entered_turn = 1;
            g.players[0].battle.push(opt);
            // A [Millenniummon] (cost 7) the controller will delete via an effect → it "would leave".
            g.players[0].battle.push(stack_of(2, &["T-MIL"]));
            g.players[0].hand = vec!["T-WG8".into()]; // a cost-8 Wicked God (= 7 + 1)
            g.next_iid = 100;
            // A self-delete trigger to make the Millenniummon leave.
            static SELFDEL: CardDef = CardDef {
                number: "T-SD",
                name: "SelfDel",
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
                                iid: ctx.game.test_reference(2),
                            }]))
                        },
                    },
                )],
                ..CardDef::EMPTY
            };
            let reg = Registry::new(vec![&CARD, &MILLEN, &WICKED8, &SELFDEL]);
            g.players[0].battle.push(stack_of(3, &["T-SD"]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 3 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { min, .. } => {
                        assert_eq!(min, 0, "the paid benefit remains optional");
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    // Default picker: default queue order (ask each gate).
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            let c = e.committed();
            // The Millenniummon left, the Option was trashed (＜Delay＞), and the cost-8 Wicked God entered.
            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 2),
                "the [Millenniummon] left"
            );
            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 1),
                "the Option was trashed (＜Delay＞)"
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-WG8")),
                accept,
                "the cost-8 [Wicked God] was played for free"
            );

            assert_eq!(c.players[0].hand.iter().any(|c| c == "T-WG8"), !accept);
        }
    }

    // Regression: "a play cost 1 higher than that Digimon" reads the leaver's CURRENT
    // play cost (N2, Q2647 — a `Modifier::PlayCost` on the instance folds in). The printed-7
    // leaver under a −1 buff costs 6 NOW ⇒ the target is 7 ⇒ a cost-7 [Wicked God] in hand is
    // playable. (The printed read targeted 8 and found nothing.)
    #[test]
    fn delay_target_cost_follows_the_leavers_current_play_cost() {
        static SELFDEL: CardDef = CardDef {
            number: "T-SD",
            name: "SelfDel",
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
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MILLEN, &SELFDEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        let mut opt = stack_of(1, &["BT19-099"]).with_effect_placement();
        opt.entered_turn = 1;
        g.players[0].battle.push(opt);
        let mut leaver = stack_of(2, &["T-MIL"]); // printed 7
        leaver.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-1),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(leaver);
        g.players[0].hand = vec!["T-MIL".into()]; // a cost-7 [Wicked God] (= 6 + 1)
        g.players[0].battle.push(stack_of(3, &["T-SD"]));
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 3 },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Millenniummon] left"
        );
        assert!(
            c.players[0].hand.is_empty()
                && c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid != 2 && i.stack_top().map(String::as_str) == Some("T-MIL")),
            "the leaver costs 7 − 1 = 6 NOW ⇒ the cost-7 [Wicked God] was played"
        );
    }

    // §15-7-5: no [Wicked God] at the required cost is the benefit being empty — the ＜Delay＞ gate is
    // still offered, this Option is really trashed, and no "processing condition unmet" is reported.
    // The play-cost gate still holds: a [Wicked God] of the WRONG cost is never a candidate.
    #[test]
    fn the_delay_gate_is_offered_with_no_matching_cost_wicked_god() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        let mut opt = stack_of(1, &["BT19-099"]).with_effect_placement();
        opt.entered_turn = 1;
        g.players[0].battle.push(opt);
        g.players[0].battle.push(stack_of(2, &["T-MIL"])); // the leaver, play cost 7 → target 8
        g.players[0].hand = vec!["T-MIL".into()]; // a [Wicked God] of cost 7 — the WRONG cost
        g.next_iid = 100;
        static SELFDEL: CardDef = CardDef {
            number: "T-SD",
            name: "SelfDel",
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
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MILLEN, &WICKED8, &SELFDEL]);
        g.players[0].battle.push(stack_of(3, &["T-SD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&DELAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ gate was still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid (the Option was trashed)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MIL"),
            "the wrong-cost [Wicked God] was never a candidate"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }
}
