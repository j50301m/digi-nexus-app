//! BT9-098 Awakening of the Golden Knight（黄金騎士の覚醒） — Yellow Option, play cost 3.
//! Effect: While you have a Digimon with [Armor Form] in its traits in play, you may use this card
//!         without meeting its color requirements.
//!         [Main] You may digivolve 1 of your Digimon with [Armor Form] in its traits into a Digimon
//!         card with [Magnamon] in its name in your hand, ignoring its digivolution requirements and
//!         without paying its memory cost. The Digimon that digivolved with this effect can't have
//!         its DP reduced by your opponent's effects until the end of your opponent's turn.
//! Inherited: (none)
//! Security: [Security] Return 1 card with [Magnamon] in its name from your trash to your hand, and
//!         add this card to your hand.
//!
//! Whole-card ownership. Boxes:

use crate::card_query::catalog::bt9_098 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_098::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt9_098::SEC_TRASH_PICK;
use crate::decision::prompt::catalog::bt9_098::SOURCE_PICK;
use crate::decision::prompt::catalog::bt9_098::TARGET_PICK;

/// "a Digimon with [Armor Form] in its traits" — the §A7 TRAIT STRING.
fn armor_form(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt9_098::TRAIT_EXACT_1.matches(&d)
}

/// `color_waiver`: while you control an [Armor Form]-trait Digimon, the yellow requirement is waived.
fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| armor_form(d))
}

fn main_awakening(ctx: &ActivationCtx) -> RunResult {
    // Source pool: your [Armor Form]-trait Digimon. Target pool: [Magnamon]-name Digimon hand cards.
    let sources = ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt9_098::TRAIT_EXACT_1),
    );
    let pairs: Vec<_> = sources
        .into_iter()
        .flat_map(|source| {
            ctx.effect_digivolve_candidates(
                &source,
                CardZone::Hand,
                &crate::effect_evolution::catalog::bt9_098::IGNORE_ALL.mode(),
                LineScope::PrintedRequirements,
                None,
                &|d| query::PRINTED_1.matches(&d),
            )
            .into_iter()
            .map(move |index| (index, source.clone()))
        })
        .collect();
    if pairs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some((hand_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &pairs,
            &TARGET_PICK,
            &SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: source.clone(),
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt9_098::IGNORE_ALL.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }],
            move |_ctx, applied| {
                Ok(if applied.took_effect(0) {
                    Outcome::Sequence(vec![Op::GrantImmunity {
                        targets: vec![source],
                        immunity: Immunity::DpReductionByOpponentEffects,
                        duration: Duration::UntilNextTurn,
                    }])
                } else {
                    Outcome::Nothing
                })
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn security_return_magnamon(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "Return 1 [Magnamon]-name card from your trash to your hand" carries no "may" — §15-1-5 makes
    // it a forced pick; an empty trash simply leaves nothing to ask. Then "add this card to your
    // hand" always fires.
    let mut ops: Vec<Op> = Vec::new();
    let picks = ctx.pick_zone_cards_prompt(
        p,
        CardZone::Trash,
        CardFilter::any().matches_name(&query::PRINTED_1),
        1,
        1,
        &SEC_TRASH_PICK,
    )?;
    if !picks.is_empty() {
        ops.push(Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: picks,
        });
    }
    // "and add this card to your hand" — the revealed option itself goes to hand (suppress trash).
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-098",
    name: "黄金騎士の覚醒",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    color_waiver: Some(waiver),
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
                "[Main] You may digivolve 1 of your Digimon with [Armor Form] in its traits into a Digimon card with [Magnamon] in its name in your hand, ignoring its digivolution requirements and without paying its memory cost. The Digimon that digivolved with this effect can't have its DP reduced by your opponent's effects until the end of your opponent's turn.",
                "【メイン】特徴に「アーマー体」を持つ自分のデジモン1体を、手札の名称に「マグナモン」を含むデジモンカードに進化条件を無視してコストを支払わずに進化できる。次の相手のターン終了まで、この効果で進化したデジモンは相手の効果でDPをマイナスされない。",
                "【主要】我方1隻擁有「裝甲體」特徵的數碼寶貝，可無視進化條件，不需耗費消耗值即可進化成手牌中名稱包含「金甲龍獸」的數碼寶貝卡。在下一個對方回合結束前，以此效果進化的數碼寶貝不會因對方的效果減少DP值。",
                "【主要】可以不支付费用将我方1只拥有“装甲体”特征的数码宝贝无视进化条件进化成手牌中的名称中包含“金甲龙兽”的数码宝贝卡牌。直到下个对方的回合结束为止，通过此效果进化的数码宝贝的DP不会因对方的效果而减少。",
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
                "[Security] Return 1 card with [Magnamon] in its name from your trash to your hand, and add this card to your hand.",
                "【セキュリティ】自分のトラッシュの名称に「マグナモン」を含むカード1枚を手札に戻し、このカードを手札に加える。",
                "【安全區】將1張我方廢卡區中名稱包含「金甲龍獸」的卡片放回手牌，並將這張卡片加入手牌。",
                "【安防】将我方废弃区中1张名称中包含“金甲龙兽”的卡牌放回到手牌中，且此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_awakening(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_return_magnamon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Armor Form]-trait Lv.4 Digimon — the source + the color-waiver board condition.
    static ARMOR: CardDef = CardDef {
        number: "T-ARM",
        name: "マグナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        form: Form::Armor,
        ..CardDef::EMPTY
    };
    // A [Magnamon]-name Lv.6 hand target with a printed line the source does NOT meet (to prove the
    // reqs-ignore path): purple Lv.5 — so a yellow Lv.4 [Armor Form] source can ONLY digivolve in
    // via the ignore-requirements effect.
    static MAGNA6: CardDef = CardDef {
        number: "T-MG6",
        name: "マグナモン X",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // color_waiver: an [Armor Form] Digimon lets the yellow option be used with NO yellow card.
    #[test]
    fn color_waiver_with_armor_form() {
        use crate::legal_actions;
        // A purely RED [Armor Form] Digimon (no yellow anywhere) — the waiver must still apply.
        static REDARM: CardDef = CardDef {
            number: "T-RA",
            name: "フレイドラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[],
            form: Form::Armor,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &REDARM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-098".into()];
        g.players[0].battle.push(inst(1, &["T-RA"]));
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "[Armor Form] Digimon waives the yellow colour requirement"
        );
    }

    // [Main]: a yellow [Armor Form] Lv.4 digivolves into a [Magnamon] Lv.6 hand card free + ignoring
    // requirements (its printed line is purple Lv.5, which the source does NOT meet). The digivolved
    // Digimon gains DP-reduction immunity.
    #[test]
    fn main_digivolves_ignoring_reqs_free_and_grants_immunity() {
        let reg = Registry::new(vec![&CARD, &ARMOR, &MAGNA6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-098".into(), "T-MG6".into()];
        g.players[0].battle.push(inst(1, &["T-ARM"])); // yellow Lv.4 [Armor Form] source
        g.players[0].deck = vec!["T-ARM".into(); 3]; // §8-1-3 draw filler
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-MG6"),
            "digivolved into [Magnamon] (reqs ignored)"
        );
        // Free: the only memory change is the option's own −3 use cost (no dv cost paid).
        assert_eq!(
            start - crate::memory_from(c, 0),
            3,
            "only the option use cost was paid (free digivolve)"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects)),
            "the opponent-scoped DP-reduction immunity was granted"
        );
    }

    // The immunity is SCOPED: after the real [Main] grant, your OWN effect still reduces the
    // digivolved Magnamon's DP; with the buff live, the OPPONENT's reduction is blocked. Revert
    // the grant to unscoped `DpReduction` → the own-side half fails; disable the scoped arm in
    // `Sim::immune_to_dp_reduction` → the opponent half fails.
    #[test]
    fn dp_immunity_scoped_to_opponent_effects_only() {
        // p0 [Main]: -3000 to iid 1 (p0's OWN digivolved Magnamon).
        static OWN_DEBUFF: CardDef = CardDef {
            number: "T-OWND",
            name: "Owndebuffmon",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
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
        let reg = Registry::new(vec![&CARD, &ARMOR, &MAGNA6, &OWN_DEBUFF, &OPP_DEBUFF]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-098".into(), "T-MG6".into()];
        g.players[0].battle.push(inst(1, &["T-ARM"]));
        g.players[0].battle.push(inst(2, &["T-OWND"]));
        g.players[0].deck = vec!["T-ARM".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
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
            9000,
            "your OWN effect still reduces the DP (Magnamon 12000 − 3000)"
        );
        // Opponent side: fresh board with the scoped buff live; THEIR reduction is blocked.
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.turn_count = 4;
        g2.memory = -5;
        g2.next_iid = 100;
        let mut mine = inst(1, &["T-ARM", "T-MG6"]);
        mine.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DpReductionByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g2.players[0].battle.push(mine);
        g2.players[1].battle.push(inst(10, &["T-OPPD"]));
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r2 = e2.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e2.committed(), &reg, 1),
            12000,
            "the OPPONENT's effect can't reduce the DP"
        );
    }

    // [Security]: returns a [Magnamon] card from trash to hand AND adds the option itself to hand.
    #[test]
    fn security_returns_magnamon_and_adds_self() {
        let reg = Registry::new(vec![&CARD, &ARMOR, &MAGNA6]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-ARM"])); // p1 attacker
        g.players[0].trash = vec!["T-MG6".into()]; // a [Magnamon] card in p0's trash
        g.players[0].security = vec!["BT9-098".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. }
                    if options.iter().any(|c| c == "T-MG6") =>
                {
                    let idx = options.iter().position(|c| c == "T-MG6").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MG6"),
            "the [Magnamon] returned from trash to hand"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT9-098"),
            "the option card was added to hand"
        );
    }

    // Synthetic source restriction: selection is not a successful digivolution.
    #[test]
    fn failed_digivolution_does_not_grant_protection() {
        let reg = Registry::new(vec![&CARD, &ARMOR, &MAGNA6]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        let mut source = inst(1, &[ARMOR.number]);
        source.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Digivolve),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(source);
        g.players[0].hand = vec![CARD.number.into(), MAGNA6.number.into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        for _ in 0..12 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec![ARMOR.number.to_string()]
        );
        assert_eq!(
            e.committed().players[0].hand,
            vec![MAGNA6.number.to_string()]
        );
        assert!(
            !crate::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects))
        );
    }
}
