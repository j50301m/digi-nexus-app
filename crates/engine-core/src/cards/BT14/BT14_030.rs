//! BT14-030 MarineAngemon（マリンエンジェモン） — Digimon / Blue / Lv.6 / DP 11000 / play 11 /
//!   digivolve Blue,Yellow 3 from Lv.5
//! Traits: Fairy · Form Mega · Attribute Vaccine
//! [Effect]
//!   [On Play][When Digivolving] By returning 1 of your opponent's level 3 Digimon or 1 of your
//!     Digimon to the hand, return 1 of your opponent's Digimon whose level is less than or equal to
//!     the returned Digimon's level to the hand.
//!   [Your Turn][Once Per Turn] When another Digimon returns to the hand, ＜Recovery +1 (Deck)＞.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2400 — when you return YOUR OWN Digimon as the cost, it can be ANY level. Q2401 — the cost
//!   may return your own Digimon even when the opponent has no Digimon. Q2404 — a token returned as
//!   the cost meets "by returning 1 of your Digimon" (it leaves the game per §4-21); since no card is
//!   actually added to the hand, hand-increase effects do not trigger (Q2402/Q2404). This card's
//!   `[Your Turn]` box asks whether a Digimon returned, so it DOES trigger (§15-1-9/10).
//!
//! - `[On Play]`+`[When Digivolving]` (one body, two self-triggers): §15-7 cost — return 1 (an
//!   opponent Lv.3 Digimon OR any of YOUR Digimon, an OR pool) to the hand; capture the returned
//!   Digimon's LEVEL, then return 1 opponent Digimon with level ≤ that to the hand. §15-7-4: a
//!   triggered effect's By-cost is the player's to decline, so the pool pick sits behind an
//!   activation gate (Q2401 says you MAY return one of yours, not that you must).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_030::COST_GATE;
use crate::decision::prompt::catalog::bt14_030::COST_PICK;
use crate::decision::prompt::catalog::bt14_030::RETURN_PICK;

static ON_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::ReturnFieldToHand {
            candidates: |ctx| {
                let mut pool =
                    ctx.all_digimons(Filter::opponent_digimon().min_level(3).max_level(3));
                pool.extend(ctx.all_digimons(Filter::your_digimon()));
                pool
            },
            prompt: &COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(paid) = input.paid() else {
                return Ok(Outcome::Nothing);
            };
            let Some(target) = paid.field_target(0) else {
                return Ok(Outcome::Nothing);
            };
            let Some(facts) = paid.applied().departed_card(target) else {
                return Ok(Outcome::Nothing);
            };
            let cap = facts.level();
            // Benefit: return 1 opponent Digimon with level ≤ the returned Digimon's level, chosen
            // on the board the cost left — the card that paid is off the field and out of the pool.

            if !cap.exists() {
                return Ok(Outcome::Nothing);
            };
            let Some(victim) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(cap),
                false,
                &RETURN_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: victim }]))
        }),
    }),
};

fn your_turn_recovery(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::CardReturnedToHand { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| {
        ctx.self_iid.clone() != Some(member.iid.clone())
            && member.facts.as_ref().is_some_and(|d| d.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-030",
    name: "マリンエンジェモン",
    card_type: CardType::Digimon,
    // One colour, off the printed card. The two-colour digivolve requirement below is a
    // CHOICE of source colour, not part of this card's own identity; folding it in here made
    // the card answer yes to the wrong colour reads.
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FAIRY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] By returning 1 of your opponent's level 3 Digimon or 1 of your Digimon to the hand, return 1 of your opponent's Digimon whose level is less than or equal to the returned Digimon's level to the hand.",
                "【登場時】【進化時】Lv.3の相手のデジモン1体か自分のデジモン1体を手札に戻すことで、戻したデジモンのLv.以下の相手のデジモン1体を手札に戻す。",
                "【登場時】【進化時】將對方1隻Lv.3的數碼寶貝或我方1隻數碼寶貝放回手牌，並將對方1隻Lv.低於等於放回的數碼寶貝的數碼寶貝放回手牌。",
                "【登场时】【进化时】可将对方1只Lv.3的数码宝贝或我方的1只数码宝贝放回到手牌中，并将对方1只等级不高于放回的数码宝贝Lv.的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When another Digimon returns to the hand, ＜Recovery +1 (Deck)＞.",
                "【自分のターン】［ターンに1回］他のデジモンが手札に戻ったとき、≪リカバリー+1《デッキ》≫。",
                "【我方回合】［每回合1次］其他的數碼寶貝放回手牌時，《復活+1《卡組》》。",
                "【我方的回合】[每回合1次]当其它数码宝贝放回到手牌中时，《恢复+1〈卡组〉》。",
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
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::WhenCardReturnedToHand,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| your_turn_recovery(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_L3: CardDef = CardDef {
        number: "T-OL3",
        name: "OppL3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_L4: CardDef = CardDef {
        number: "T-OL4",
        name: "OppL4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_L5: CardDef = CardDef {
        number: "T-OL5",
        name: "OppL5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn egg_and_token_return_costs_trigger_recovery_without_hand_increase() {
        static ADDED_WATCHER: CardDef = CardDef {
            number: "T-RETURN-HAND-ADD-WATCHER",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::CardAddedToHand,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for returned in ["EX2-007", "BT19-TaomonToken"] {
            let subject = crate::cards::card(returned).unwrap();
            let reg = Registry::new(vec![&CARD, &SRC5, &ADDED_WATCHER, subject]);
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 4;
            game.memory = 10;
            game.next_iid = 50;
            game.players[0].hand = vec![CARD.number.into()];
            game.players[0].battle.push(inst(1, &[SRC5.number]));
            game.players[0].battle.push(inst(2, &[returned]));
            game.players[0]
                .battle
                .push(inst(3, &[ADDED_WATCHER.number]));
            game.players[0].deck = vec![SRC5.number.into(); 3];
            let mut engine = Engine::new(game, &reg);
            let mut result = engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            for _ in 0..20 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                result = match engine.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        engine.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { .. } => {
                        engine.answer_choice(Answer::Iids(vec![2]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        engine.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(result, StepResult::Idle);
            let game = engine.committed();
            assert_eq!(
                game.players[0].security.len(),
                1,
                "requested hand return triggers MarineAngemon"
            );
            assert_eq!(
                game.players[0].hand.len(),
                1,
                "only the rule digivolution draw enters hand"
            );
            assert_eq!(
                game.memory, 7,
                "no CardAddedToHand trigger from the redirected return"
            );
            assert_eq!(
                game.players[0].egg_deck.len(),
                usize::from(returned == "EX2-007")
            );
            assert!(!game.players[0].battle.iter().any(|i| i.iid == 2));
        }
    }

    // [On Play]: return your own Lv.5 Digimon (cap 5), then return an opponent Lv.5 (≤ 5); the
    // Lv.5 return triggers the [Your Turn] Recovery (a card was added to the hand).
    #[test]
    fn on_play_returns_own_then_le_level_opponent_and_recovers() {
        let reg = Registry::new(vec![&CARD, &OPP_L3, &OPP_L4, &OPP_L5, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-030".into()];
        g.players[0].battle.push(inst(2, &["T-MINE"])); // own Lv.5 → returnable cost (cap 5)
        g.players[0].deck = vec!["T-OPP-FILL".into()]; // for ＜Recovery +1＞
        g.players[1].battle.push(inst(20, &["T-OL5"])); // opp Lv.5 → eligible (≤ 5)
        let before_sec = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut digimon_picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    digimon_picks += 1;
                    // 1st = cost (own Lv.5 = iid 2); 2nd = benefit (opp Lv.5 = iid 20).
                    let t = if digimon_picks == 1 { 2 } else { 20 };
                    e.answer_choice(Answer::Iids(vec![t]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "own Lv.5 returned (cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opp Lv.5 returned (≤ 5)"
        );
        assert_eq!(
            c.players[0].security.len(),
            before_sec + 1,
            "[Your Turn] ＜Recovery +1＞ fired off the hand-add"
        );
    }

    // 「自分のデジモン1体」 has no 「他の」: this Digimon itself can be the cost (cap = its own level).
    #[test]
    fn this_digimon_itself_can_be_the_cost() {
        let reg = Registry::new(vec![&CARD, &OPP_L3, &OPP_L4, &OPP_L5, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-030".into()];
        g.players[0].deck = vec!["T-OPP-FILL".into()];
        g.players[1].battle.push(inst(20, &["T-OL5"])); // opp Lv.5 ≤ MarineAngemon's own level
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut digimon_picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    digimon_picks += 1;
                    if digimon_picks == 1 {
                        assert!(
                            options.contains(&50),
                            "this Digimon itself is in the cost pool"
                        );
                        e.answer_choice(Answer::Iids(vec![50]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![20]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 50),
            "MarineAngemon returned itself as the cost"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opponent's Lv.5 was returned"
        );
    }

    // The level cap binds: returning an opponent Lv.3 (cap 3) can't then return an opponent Lv.4/5.
    #[test]
    fn level_cap_binds_the_benefit_target() {
        let reg = Registry::new(vec![&CARD, &OPP_L3, &OPP_L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-030".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(20, &["T-OL3"])); // opp Lv.3 (the only Lv.3 cost candidate)
        g.players[1].battle.push(inst(21, &["T-OL4"])); // opp Lv.4 (must NOT be returnable, > 3)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut benefit_options: Option<Vec<crate::Iid>> = None;
        let mut digimon_picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    digimon_picks += 1;
                    if digimon_picks == 1 {
                        e.answer_choice(Answer::Iids(vec![20])) // cost: return opp Lv.3 (cap 3)
                    } else {
                        benefit_options = Some(options.clone());
                        e.answer_choice(Answer::Iids(if options.is_empty() {
                            vec![]
                        } else {
                            vec![options[0]]
                        }))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // After returning the only Lv.3 (the cost), the remaining opponent is Lv.4 > cap 3 → no
        // legal benefit target (the pick auto-skips with an empty option set).
        assert!(
            benefit_options.is_none_or(|o| o.is_empty()),
            "the Lv.4 opponent is above the cap (3) and not offered"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the Lv.4 opponent stays"
        );
    }

    // 「他のデジモンが手札に戻ったとき」 does not care whose hand. This card's own [On Play] sends
    // the opponent's Digimon back to the OPPONENT's hand — the ＜Recovery +1＞ has to see it even
    // though the controller's own hand never grew. [Once Per Turn] still caps it at one, though
    // two Digimon went back.
    #[test]
    fn an_opponent_bounce_recovers_even_though_your_own_hand_never_grew() {
        let reg = Registry::new(vec![&CARD, &OPP_L3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-030".into()];
        g.players[0].deck = vec!["T-OL3".into(), "T-OL3".into()]; // for ＜Recovery +1＞
        g.players[1].battle.push(inst(20, &["T-OL3"])); // the cost (cap 3)
        g.players[1].battle.push(inst(21, &["T-OL3"])); // the benefit (level ≤ 3)
        let before_sec = g.players[0].security.len();
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut digimon_picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    digimon_picks += 1;
                    let t = if digimon_picks == 1 { 20 } else { 21 };
                    e.answer_choice(Answer::Iids(vec![t]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(c.players[1].battle.is_empty(), "both went back to hand");
        assert_eq!(
            c.players[0].hand.len(),
            before_hand - 1,
            "the controller's own hand only LOST the played card"
        );
        assert_eq!(
            c.players[0].security.len(),
            before_sec + 1,
            "one ＜Recovery +1＞ off the opponent-side bounce, capped by [Once Per Turn]"
        );
    }

    // The mirror: a plain effect hand-add is not a Digimon returning to the hand.
    #[test]
    fn an_effect_draw_is_not_a_digimon_returning_to_the_hand() {
        static DRAWER: CardDef = CardDef {
            number: "T-DRAW",
            name: "Drawmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DRAWER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-030"])); // the listener, already in play
        g.players[0].battle.push(inst(2, &["T-DRAW"]));
        g.players[0].deck = vec!["T-DRAW".into(); 3];
        let before_sec = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            before_sec,
            "growing your hand is not a Digimon returning to it — no ＜Recovery +1＞"
        );
    }

    // §15-7-4: the By-cost is declinable. With no opponent Lv.3 on the board the only candidates
    // are your own Digimon; answering No leaves the board untouched (Q2401: you MAY return one of
    // yours, it is not compulsory).
    #[test]
    fn declining_the_cost_keeps_your_own_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP_L5, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-030".into()];
        g.players[0].battle.push(inst(2, &["T-MINE"])); // the only cost candidate
        g.players[0].deck = vec!["T-MINE".into()];
        g.players[1].battle.push(inst(20, &["T-OL5"]));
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
                saw_gate |= d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&COST_GATE);
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate |= d.prompt.label.as_ref() == Some(&COST_GATE);
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert!(saw_gate, "the By-cost was offered as a gate, not forced");
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "your own Lv.5 was not forced back to hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "and the opponent keeps theirs — the whole effect stopped at the gate"
        );
    }

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    // effects[1] [When Digivolving]: digivolving into MarineAngemon shares the same body.
    #[test]
    fn when_digivolving_returns_own_then_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC5, &MINE, &OPP_L5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].battle.push(inst(2, &["T-MINE"]));
        g.players[0].hand = vec!["BT14-030".into()];
        g.players[0].deck = vec!["T-S5".into()];
        g.players[1].battle.push(inst(20, &["T-OL5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut digimon_picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    digimon_picks += 1;
                    let t = if digimon_picks == 1 { 2 } else { 20 };
                    e.answer_choice(Answer::Iids(vec![t]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opponent returned via the [When Digivolving] box"
        );
    }
}
