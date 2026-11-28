//! BT16-093 The Sparkle of Fate!（運命の煌めき！！） — Option / Yellow / play cost 3
//! [Effect]
//!   While you have a green Digimon, you may ignore this card's color requirements.
//!   [Main] 1 of your Digimon with [Gargomon] or [Rapidmon] in its name may digivolve into a card with
//!     [Rapidmon] in its name in your hand, ignoring its digivolution requirements and without paying
//!     the cost. Until the end of your opponent's turn, their effects can't reduce the DP of the
//!     Digimon this effect digivolved.
//! [Inherited] (none)
//! [Security] You may play 1 level 3 Digimon card with [Terriermon] in its name from your hand or
//!   trash without paying the cost. Then, add this card to the hand.
//! Q&A: (no official Q&A).
//!
//! Whole-card ownership. Boxes:

use crate::card_query::catalog::bt16_093 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_093::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt16_093::HAND_PICK;
use crate::decision::prompt::catalog::bt16_093::SEC_PLAY_GATE;
use crate::decision::prompt::catalog::bt16_093::SOURCE_PICK;

/// color_waiver: a battle-area GREEN Digimon (effective colours — "treated as green" counts).
fn green_digimon_in_play(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
            && pctx.effective_colors(&inst.iid()).contains(&Color::Green)
    })
}

/// A Lv.3 Digimon with [Terriermon] in its name (the security free-play candidate).
fn lv3_terriermon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && query::NAME_CONTAINS_TERRIERMON.matches(&d)
}

fn main_sparkle_of_fate(ctx: &ActivationCtx) -> RunResult {
    // "1 of your Digimon with [Gargomon] or [Rapidmon] in its name" — effective-name read (A7-aware).
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            ctx.matches_name(iid, &query::NAME_CONTAINS_GARGOMON)
                || ctx.matches_name(iid, &query::NAME_CONTAINS_RAPIDMON)
        })
        .collect();
    let pairs: Vec<_> = sources
        .iter()
        .flat_map(|source| {
            ctx.effect_digivolve_candidates(
                source,
                CardZone::Hand,
                &crate::effect_evolution::catalog::bt16_093::IGNORE_ALL.mode(),
                LineScope::PrintedRequirements,
                None,
                &|d| query::NAME_CONTAINS_RAPIDMON.matches(&d),
            )
            .into_iter()
            .map(move |index| (index, source.clone()))
        })
        .collect();
    if pairs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some((hand_index, source)) =
            ctx.pick_zone_card_host_pair_prompt(CardZone::Hand, &pairs, &HAND_PICK, &SOURCE_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: source.clone(),
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt16_093::IGNORE_ALL.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }],
            move |ctx, applied| {
                Ok(if applied.took_effect(0) {
                    Outcome::Sequence(vec![Op::GrantImmunity {
                        targets: vec![source],
                        immunity: Immunity::DpReductionByOpponentEffects,
                        duration: until_their_turn_end(ctx),
                    }])
                } else {
                    Outcome::Nothing
                })
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn security_play_terriermon_add_self(ctx: &ActivationCtx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "You may play 1 level 3 [Terriermon] Digimon from your hand or trash without paying the cost."
    if let Outcome::Sequence(play) = play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        lv3_terriermon,
        &SEC_PLAY_GATE,
    )? {
        ops.extend(play);
    }
    // "Then, add this card to the hand."
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-093",
    name: "運命の煌めき！！",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    color_waiver: Some(green_digimon_in_play),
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
                "[Main] 1 of your Digimon with [Gargomon] or [Rapidmon] in its name may digivolve into a card with [Rapidmon] in its name in your hand, ignoring its digivolution requirements and without paying the cost. Until the end of your opponent's turn, their effects can't reduce the DP of the Digimon this effect digivolved.",
                "【メイン】名称に「ガルゴモン」/「ラピッドモン」を含む自分のデジモン1体を手札の名称に「ラピッドモン」を含むカードに進化条件を無視してコストを支払わずに進化できる。相手のターン終了まで、この効果で進化したデジモンは相手の効果でDPをマイナスされない。",
                "【主要】我方1隻名稱包含「加魯哥獸」/「拉比獸」的數碼寶貝可無視進化條件，不需耗費消耗值即可進化成手牌中名稱包含「拉比獸」的卡片。在對方回合結束前，以此效果進化的數碼寶貝不會因對方的效果減少DP值。",
                "【主要】可以不支付费用将我方1只名称中包含“加鲁哥兽”/“拉比兽”的数码宝贝无视进化条件进化成手牌中的名称中包含“拉比兽”的卡牌。直到对方的回合结束为止，通过此效果进化的数码宝贝的DP不会因对方的效果而减少。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 level 3 Digimon card with [Terriermon] in its name from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、名称に「テリアモン」を含むLv.3のデジモンカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張名稱包含「大耳獸」Lv.3的數碼寶貝卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张名称中包含“梗犬兽”的Lv.3数码宝贝卡牌。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_sparkle_of_fate(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_terriermon_add_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GARGOMON: CardDef = CardDef {
        number: "T-GARG",
        name: "ガルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RAPIDMON: CardDef = CardDef {
        number: "T-RAPID",
        name: "ラピッドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        // a printed line that does NOT accept Gargomon (Lv.4 green) — proves "ignoring reqs".
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static TERRIERMON: CardDef = CardDef {
        number: "T-TERR",
        name: "テリアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &GARGOMON, &RAPIDMON, &TERRIERMON])
    }

    // [Main]: digivolve Gargomon into Rapidmon (ignore reqs, free) + DP-reduction immunity.
    #[test]
    fn main_digivolves_gargomon_into_rapidmon_and_grants_immunity() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-GARG")); // green Gargomon (also §4-22 colour: green)
        g.players[0].hand = vec!["BT16-093".into(), "T-RAPID".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let evolved = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the source stack");
        assert_eq!(
            evolved.stack_top().map(String::as_str),
            Some("T-RAPID"),
            "digivolved into Rapidmon"
        );
        assert!(
            evolved.stack().contains(&"T-GARG".to_string()),
            "Gargomon now a digivolution card"
        );
        // The DP-reduction immunity is live: a -3000 ModifyDp by an effect is short-circuited.
        let before = crate::effective_dp(c, &reg, 1);
        // Apply a board read via a fresh op is out of scope here; assert the immunity buff is present.
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects)),
            "the opponent-scoped DP-reduction immunity was granted"
        );
        assert_eq!(
            before, 9000,
            "Rapidmon base DP unchanged by the grant itself"
        );
    }

    // [Main]: decline the digivolve gate → nothing happens.
    #[test]
    fn main_decline_does_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-GARG"));
        g.players[0].hand = vec!["BT16-093".into(), "T-RAPID".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-GARG"),
            "stayed Gargomon (declined)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RAPID".to_string()),
            "Rapidmon stayed in hand"
        );
    }

    // color_waiver: with a green Digimon in play, the Option is usable despite a non-yellow board.
    #[test]
    fn color_waiver_with_green_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-GARG")); // green (the waiver source); no yellow board
        g.players[0].hand = vec!["BT16-093".into()];
        let e = Engine::new(g, &reg);
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "the yellow Option is usable via the green-Digimon colour waiver"
        );
    }

    // [Security]: play a Lv.3 Terriermon for free, then add this card to hand.
    #[test]
    fn security_plays_terriermon_and_adds_self() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-GARG")); // p1 attacker
        g.players[0].hand = vec!["T-TERR".into()];
        g.players[0].security = vec!["BT16-093".into()];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TERR")),
            "a Lv.3 Terriermon played for free"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT16-093".to_string()),
            "The Sparkle of Fate! added to hand"
        );
    }
    // The immunity is SCOPED: after the real [Main] grant, your OWN effect still reduces the
    // digivolved Digimon's DP; with the buff live, the OPPONENT's reduction is blocked. Revert
    // the grant to unscoped `DpReduction` → the own-side half fails; disable the scoped arm in
    // `Sim::immune_to_dp_reduction` → the opponent half fails.
    #[test]
    fn dp_immunity_scoped_to_opponent_effects_only() {
        // p0 [Main]: -3000 to iid 1 (p0's OWN digivolved Rapidmon).
        static OWN_DEBUFF: CardDef = CardDef {
            number: "T-OWND",
            name: "Owndebuffmon",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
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
        // p1 [Main]: -3000 to iid 1 from the OPPONENT's side.
        static OPP_DEBUFF: CardDef = CardDef {
            number: "T-OPPD",
            name: "Oppdebuffmon",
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
        let reg = Registry::new(vec![&CARD, &GARGOMON, &RAPIDMON, &OWN_DEBUFF, &OPP_DEBUFF]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-GARG"));
        g.players[0].battle.push(inst(2, "T-OWND"));
        g.players[0].hand = vec!["BT16-093".into(), "T-RAPID".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects)),
            "precondition: the protection is live"
        );
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            6000,
            "your OWN effect still reduces the DP (Rapidmon 9000 − 3000)"
        );
        // Opponent side: fresh board with the scoped buff live; THEIR reduction is blocked.
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.turn_count = 6;
        g2.memory = -5;
        g2.next_iid = 50;
        let mut mine = inst(1, "T-RAPID");
        mine.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DpReductionByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g2.players[0].battle.push(mine);
        g2.players[1].battle.push(inst(10, "T-OPPD"));
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r2 = e2.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e2.committed(), &reg, 1),
            9000,
            "the OPPONENT's effect can't reduce the DP"
        );
    }
    #[test]
    fn prohibited_source_is_not_offered_and_does_not_gain_immunity() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        let mut source = inst(1, GARGOMON.number);
        source.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Digivolve),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(source);
        g.players[0].hand = vec![CARD.number.into(), RAPIDMON.number.into()];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut accepted = false;
        for _ in 0..12 {
            if result != StepResult::AwaitDecision {
                break;
            }
            if crate::card_test_choices::has_offered_selection(&e) {
                accepted = true;
            }
            result = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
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

                DecisionKind::YesNo | DecisionKind::Confirm => {
                    accepted = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert!(!accepted, "a prohibited source must not be offered");
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some(GARGOMON.number)
        );
        assert_eq!(
            e.committed().players[0].hand,
            vec![RAPIDMON.number.to_string()]
        );
        assert_eq!(e.committed().memory, 7);
        assert!(
            !crate::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects))
        );
    }
}
