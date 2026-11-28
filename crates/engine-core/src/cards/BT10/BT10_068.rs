//! BT10-068 Gankoomon (X Antibody)（ガンクゥモンX抗体） — Black/Red Digimon, Lv.6, DP 12000, play cost 13, Mega, Data,
//! [Holy Warrior]/[Royal Knight]/[X-Antibody].
//! Digivolve: from a Black OR a Red Lv.5: cost 4.  [Special Digivolution Condition] [Digivolve] 1
//! from [Gankoomon].
//! Effect: ＜Blocker＞
//!         [When Digivolving] You may play 1 Digimon card with [Sistermon] in its name from your hand
//!         or trash without paying its play cost. Then, if [Gankoomon] is in this Digimon's
//!         digivolution cards or you have a Digimon with [Sistermon] in its name in play, until the
//!         end of your opponent's turn, all of your Digimon get +2000 DP and your opponent's effects
//!         can't return them to hands or decks or reduce their DP.
//! Inherited: (none)
//! Security: (none)
//!
//! Boxes:

use crate::card_query::catalog::bt10_068 as query;
use crate::cards::prelude::*;

fn sistermon_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && matches_sistermon_digimon(d)
}

fn field_sistermon_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && matches_sistermon_digimon(d)
}

fn matches_sistermon_digimon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_1)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let first = pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], |card| {
        sistermon_digimon(&card)
    })?;
    if let Some(op) = first {
        return Ok(Outcome::then_sequence(vec![op], move |ctx, _| {
            grant_after_play(ctx, me)
        }));
    }
    grant_after_play(ctx, me)
}

fn grant_after_play(ctx: &Ctx, me: Iid) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    let gankoomon_under = ctx
        .game
        .instance(&me)
        .map(|inst| {
            inst.under_cards(ctx.registry)
                .map(|(_, d)| d)
                .any(|d| query::NAME_EXACT_GANKOOMON.matches(&d))
        })
        .unwrap_or(false);
    let has_sistermon_in_play = ctx.game.battle(p).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| field_sistermon_digimon(&d))
    });
    if gankoomon_under || has_sistermon_in_play {
        ops.push(Op::AddTimedAura {
            suspended: None,
            recipient: None,
            controller: ctx.controller,
            dp: 2000,
            keyword: None,
            requires_keyword: None,
            attack_unsuspended_scope: None,
            restriction: None,
            immunity: Some(Immunity::ReturnByOpponentEffects),
            max_digivolution_cards: None,
            min_level: None,
            max_level: None,
            required_trait: None,
            effect: None,
            side: AuraSide::Own,
            duration: until_their_turn_end(ctx),
        });
        ops.push(Op::AddTimedAura {
            suspended: None,
            recipient: None,
            controller: ctx.controller,
            dp: 0,
            keyword: None,
            requires_keyword: None,
            attack_unsuspended_scope: None,
            restriction: None,
            immunity: Some(Immunity::DpReductionByOpponentEffects),
            max_digivolution_cards: None,
            min_level: None,
            max_level: None,
            required_trait: None,
            effect: None,
            side: AuraSide::Own,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT10-068",
    name: "ガンクゥモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 from [Gankoomon] (bare name, any colour/level).
        DigivolveReq {
            cost: 1,
            name_exact: Some("ガンクゥモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::X_ANTIBODY,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may play 1 Digimon card with [Sistermon] in its name from your hand or trash without paying its play cost. Then, if [Gankoomon] is in this Digimon's digivolution cards or you have a Digimon with [Sistermon] in its name in play, until the end of your opponent's turn, all of your Digimon get +2000 DP and your opponent's effects can't return them to hands or decks or reduce their DP.",
            "【進化時】自分の手札かトラッシュから、名称に「シスタモン」を含むデジモンカード1枚をコストを支払わずに登場できる。その後、このデジモンの進化元に「ガンクゥモン」があるか、名称に「シスタモン」を含む自分のデジモンがいるとき、次の相手のターン終了まで、自分のデジモン全てをDP+2000し、相手の効果で手札、デッキに戻らず、DPをマイナスされない。",
            "【進化時】從我方的手牌或廢卡區中，1張名稱包含「修女獸」的數碼寶貝卡不需耗費消耗值即可登場。之後，此數碼寶貝的進化元中有「頑固獸」、或場上存在我方名稱包含「修女獸」的數碼寶貝時，在下一個對方回合結束前，我方全體數碼寶貝的DP值+2000，且不會因為對方的效果而放回手牌、卡組、減少DP值。",
            "【进化时】可以从我方的手牌或废弃区中，不支付费用登场1张名称中包含“修女兽”的数码宝贝卡牌。此后，当此数码宝贝的进化源中存在“顽固兽”或我方场上存在名称中包含“修女兽”的数码宝贝时，直到下个对方的回合结束为止，我方所有数码宝贝的DP+2000，且不会因对方的效果放回手牌、卡组，DP不会减少。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SISTERMON: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン ノワール",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GANKOOMON: CardDef = CardDef {
        number: "T-GANK",
        name: "ガンクゥモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: with [Gankoomon] under, the board buff lands (+2000 DP + the two
    // opponent-scoped immunities), and the SCOPED M13 restore (Q1990) undoes an already-applied
    // OPPONENT-attributed DP reduction while an OWN-attributed one stays (the printed scope:
    // "your opponent's effects can't … reduce their DP" prohibits only the opponent's reductions).
    #[test]
    fn when_digivolving_buffs_board_and_restores_opponent_reduction() {
        let reg = Registry::new(vec![&CARD, &GANKOOMON, &SISTERMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.next_iid = 30;
        // Digivolve source: a [Gankoomon] (so [Gankoomon] ends up in the digivolution cards).
        g.players[0].battle.push(inst(1, &["T-GANK"]));
        // Another friendly Digimon with an OPPONENT-attributed -3000 (restored) and an
        // OWN-attributed -1000 (kept: an own-side reduction is not prohibited).
        let mut victim = inst(2, &["T-GANK"]); // 9000 - 3000 - 1000 = 5000 before the grant
        victim.buffs_mut().push(Buff::from_effect(
            BuffKind::Dp(-3000),
            crate::DurationData::UntilNextTurn,
            Some(EffectProvenance {
                source_iid: None,
                granter: 1,
                source_types: EffectTypeSet::of(EffectType::Digimon),
            }),
        ));
        victim.buffs_mut().push(Buff::from_effect(
            BuffKind::Dp(-1000),
            crate::DurationData::UntilNextTurn,
            Some(EffectProvenance {
                source_iid: None,
                granter: 0,
                source_types: EffectTypeSet::of(EffectType::Digimon),
            }),
        ));
        g.players[0].battle.push(victim);
        g.players[0].hand = vec!["BT10-068".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the Sistermon play
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // Gankoomon (iid 1) gets +2000 over its base 12000, plus the scoped immunities.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            14000,
            "Gankoomon +2000 from the board buff"
        );
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)),
            "the opponent-scoped return immunity landed"
        );
        assert!(
            mods.contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects)),
            "the opponent-scoped DP immunity landed"
        );
        // Victim: opponent's -3000 restored, own -1000 stays, +2000 added → 9000-1000+2000.
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            10000,
            "only the OPPONENT-attributed reduction was restored (Q1990, scoped)"
        );
    }

    // The immunities are SCOPED to the opponent: after the real grant, your OWN effects can still
    // bounce/debuff the protected Digimon; on the opponent's turn THEIR bounce/debuff is blocked.
    #[test]
    fn own_effects_still_return_and_reduce_inside_window() {
        // p0 [Main]: bounce iid 2 + -3000 to iid 1 (OWN-side processing on protected targets).
        static OWN_DRIVER: CardDef = CardDef {
            number: "T-OWND",
            name: "Owndrivermon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(2),
                            },
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(1),
                                delta: -3000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GANKOOMON, &FILLER, &OWN_DRIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GANK"]));
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[0].battle.push(inst(3, &["T-OWND"]));
        g.players[0].hand = vec!["BT10-068".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        // The window is LIVE on both targets before the own-side attempt.
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 2)
                .contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)),
            "precondition: the protection is live on the bounce target"
        );
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "your OWN effect still returns the protected Digimon to hand"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000,
            "your OWN effect still reduces the DP (12000 + 2000 − 3000)"
        );
    }

    // Opponent side of the scope: with the scoped buffs live, THEIR bounce and THEIR reduction
    // are both blocked (seeded-buff drive of the real ops through the deletion.rs gates).
    #[test]
    fn opponent_effects_return_and_reduction_blocked() {
        // p1 [Main]: bounce iid 1 + -3000 to iid 1 (OPPONENT-side processing).
        static OPP_DRIVER: CardDef = CardDef {
            number: "T-OPPD",
            name: "Oppdrivermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(1),
                                delta: -3000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&FILLER, &OPP_DRIVER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -5;
        g.next_iid = 30;
        let mut me = inst(1, &["T-FILL"]);
        me.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::ReturnByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        me.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DpReductionByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(10, &["T-OPPD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the OPPONENT's effect can't return the protected Digimon"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            2000,
            "the OPPONENT's effect can't reduce the DP"
        );
    }

    // [When Digivolving]: with NO [Gankoomon] under and no [Sistermon] in play, the board buff does
    // NOT land (only the optional Sistermon play, declined here → nothing).
    #[test]
    fn when_digivolving_no_buff_without_condition() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // a non-Gankoomon Lv.5-ish source (use a 5)
        // Make the source a black Lv.5 so the digivolve line is satisfiable.
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Source5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &FILLER]);
        g.players[0].battle.clear();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT10-068".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // No buff: Gankoomon stays at base 12000 (no +2000).
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            12000,
            "no board buff without the condition"
        );
    }
    #[test]
    fn plain_source_sistermon_success_decline_and_blocked_play() {
        static SOURCE: CardDef = CardDef {
            number: "T-PLAIN-SOURCE",
            name: "Plain source",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SOURCE, &SISTERMON]);
        for (accept, blocked) in [(true, false), (false, false), (true, true)] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 6;
            game.next_iid = 20;
            game.players[0].battle.push(inst(1, &[SOURCE.number]));
            game.players[0].hand = vec![CARD.number.into(), SISTERMON.number.into()];
            if blocked {
                game.cant_play_digimon_by_effect = Some(0);
            }
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(
                crate::legal_actions(&game, &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut engine = Engine::new(game, &reg);
            assert_eq!(engine.act(action), StepResult::AwaitDecision);
            assert!(matches!(
                engine.decision().unwrap().kind,
                DecisionKind::ChooseCards { min: 0, max: 1, .. }
            ));
            let result =
                engine.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }));
            assert_eq!(result, StepResult::Idle);
            let played = accept && !blocked;
            assert_eq!(
                engine.committed().players[0].battle.len(),
                1 + usize::from(played)
            );
            assert_eq!(
                crate::effective_dp(engine.committed(), &reg, 1),
                12000 + if played { 2000 } else { 0 }
            );
            if played {
                let sister = engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid != 1)
                    .unwrap();
                assert_eq!(
                    crate::effective_dp(engine.committed(), &reg, sister.iid),
                    7000,
                    "the just-played recipient is included"
                );
            }
        }
    }
}
