//! BT24-094 Central Town: Throne Room（セントラルタウン 玉座の間） — Option / Green·Yellow / play cost 3 / [Iliad]·[TS].
//! [Effect]
//!   While you have no face-up security cards, you can ignore this card's color requirements.
//!   {Security} [All Turns] All of your green or yellow [TS] trait Digimon get +2000 DP. While
//!     you have [Merukimon] or [Minervamon], all of your green or yellow [TS] trait Digimon gain
//!     ＜Alliance＞.
//!   [Main] Add your bottom security card to the hand and place this card face up as the bottom
//!     security card. Then, you may play 1 green or yellow [TS] trait Digimon card from your hand
//!     with the play cost reduced by 3.
//! [Security] [Security] You may play 1 level 4 or lower green or yellow [TS] trait Digimon card
//!   from your hand or trash without paying the cost.
//! Q&A: Q5696 — a face-up security placement stays revealed; otherwise normal security rules.

use crate::card_query::catalog::bt24_094 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_094::PLAY_PICK;
use crate::decision::prompt::catalog::bt24_094::SEC_GATE;

/// "While you have no face-up security cards" (own stack only) — the colour waiver.
fn no_faceup_security(pctx: &PersistentCtx) -> bool {
    pctx.game.security_face_up(pctx.controller).next().is_none()
}

/// "all of your green or yellow [TS] trait Digimon" — an EFFECTIVE-colour OR + a [TS] trait,
///  taught the `Scope` predicate to ask the recipient instance rather than its print.
fn green_or_yellow_ts_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (d.has_color(Color::Green) || d.has_color(Color::Yellow))
        && crate::card_query::catalog::bt24_094::TRAIT_EXACT_1.matches(&d)
}

/// "While you have [Merukimon] or [Minervamon]" — a battle card named either (alias-aware).
fn has_merukimon_or_minervamon(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid())
            .is_some_and(|d| d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2))
    })
}

/// The gated ＜Alliance＞ half of the `{Security}` box.
fn alliance_while_named_condition(pctx: &PersistentCtx) -> bool {
    has_merukimon_or_minervamon(pctx)
}

/// The hand-play target: a green/yellow [TS] Digimon card (any level — the [Main] play).
fn green_or_yellow_ts_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Green)
            || d.printed_colors().contains(&Color::Yellow))
        && crate::card_query::catalog::bt24_094::TRAIT_EXACT_1.matches(&d)
}

/// The `[Security]` play target: Lv≤4 green/yellow [TS] Digimon.
fn green_or_yellow_ts_le4(d: LiveCard<'_>) -> bool {
    green_or_yellow_ts_card(d) && d.is_level_at_most(4)
}

/// Place this used Option before reading the independent optional play's candidates.
fn place_self_then_play(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::PlaceThisCardFaceUpOnSecurityBottom],
        |ctx, _| play_discounted(ctx),
    ))
}

fn play_discounted(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(green_or_yellow_ts_card))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((index, _)) = ctx
        .for_play(
            p,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
        )?
        .first()
        .and_then(|&j| cands.get(j))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::PrintedCost { discount: 3 },
        player: p,
        zone: Zone::Hand,
        index: *index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

fn main_cycle(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.security_len(p) == 0 {
        return place_self_then_play(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![0],
        }],
        |ctx, _applied| place_self_then_play(ctx),
    ))
}

/// `[Security]`: optional gated free play of 1 Lv≤4 green/yellow [TS] Digimon (hand or trash).
fn security_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        green_or_yellow_ts_le4,
        &SEC_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT24-094",
    name: "セントラルタウン 玉座の間",
    card_type: CardType::Option,
    colors: &[Color::Green, Color::Yellow],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::ILIAD, crate::TypeTrait::TS],
    color_waiver: Some(no_faceup_security),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Add your bottom security card to the hand and place this card face up as the bottom security card. Then, you may play 1 green or yellow [TS] trait Digimon card from your hand with the play cost reduced by 3.",
                "【メイン】自分のセキュリティを下から1枚手札に加え、このカードをセキュリティの下に表向きで置く。その後、自分の手札から、特徴に「TS」を持つ緑/黄のデジモンカード1枚を支払う登場コスト-3で登場できる。",
                "【主要】從我方安全區最下面將1張卡片加入手牌、將這張卡片正面朝上放置在安全區下面。之後，從我方手牌中，1張擁有「TS」特徵綠色/黃色的數碼寶貝卡耗費登場消耗值-3即可登場。",
                "【主要】将我方安防区最下方的1张卡牌加入手牌，并将此卡牌正面朝上置于安防区的最下方。此后，可以从我方的手牌中，以需支付的登场费用-3登场1张拥有“TS”特征的绿色/黄色数码宝贝卡牌。",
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
                "[Security] You may play 1 level 4 or lower green or yellow [TS] trait Digimon card from your hand or trash without paying the cost.",
                "【セキュリティ】自分の手札/トラッシュから、特徴に「TS」を持つ緑/黄のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「TS」特徵綠色/黃色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“TS”特征且等级不高于Lv.4的绿色/黄色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_cycle(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
    ],
    persistent: &[
        // {Security}: all your green/yellow [TS] Digimon get +2000 DP.
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(green_or_yellow_ts_digimon),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(2000)],
            },
        },
        // {Security}: while you have [Merukimon]/[Minervamon], they also gain <Alliance>.
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(green_or_yellow_ts_digimon),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: alliance_while_named_condition,
                grants: &[Modifier::Keyword(Property::Alliance)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_TS: CardDef = CardDef {
        number: "T-GTS",
        name: "Greentsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static MERUKI: CardDef = CardDef {
        number: "T-MRK",
        name: "メルクリモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::OLYMPOS_XII],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // {Security} while FACE UP: +2000 DP to the green [TS] Digimon; <Alliance> only while a
    // [Merukimon] is in play; dormant while face down (§15-14-5).
    #[test]
    fn security_persistents_dp_and_gated_alliance() {
        let reg = Registry::new(vec![&CARD, &GREEN_TS, &MERUKI]);
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-GTS"]));
        g.players[0].security = vec![SecCard::up(("BT24-094".to_string()).into())];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "4000 + 2000 while face up"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "no [Merukimon] yet"
        );
        g.players[0].battle.push(inst(3, &["T-MRK"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Alliance,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "＜Alliance＞ with [Merukimon]"
        );
        g.players[0].security = vec![SecCard::down(("BT24-094".to_string()).into())];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "face-down = dormant"
        );
    }

    // [Main]: bottom security → hand, self face-up to the bottom, discounted play (4 - 3 = 1).
    #[test]
    fn main_cycles_bottom_security_and_plays_discounted() {
        let reg = Registry::new(vec![&CARD, &GREEN_TS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-GTS"])); // green §4-22 field card
        g.players[0].hand = vec!["BT24-094".into()];
        g.players[0].security = vec![
            SecCard::down(("T-GTS".to_string()).into()),
            SecCard::down(("T-FILL".to_string()).into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(e.game().players[0].security[0].card, CARD.number);
                    assert!(e.game().players[0].security[0].faceup);
                    assert_eq!(crate::effective_dp(e.game(), &reg, 1), 6000);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, vec!["T-GTS".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security[0].card, "BT24-094",
            "this card is the new bottom"
        );
        assert!(c.players[0].security[0].faceup, "placed face up (Q5696)");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GTS")),
            "the added green [TS] Digimon was then played"
        );
        // Memory: 5 − 3 (use cost) − 1 (play cost 4 − 3) = 1.
        assert_eq!(c.memory, 1, "use cost 3 + discounted play cost 1 paid");
    }

    // [Security]: the revealed card's box plays a Lv≤4 green/yellow [TS] Digimon from hand free.
    #[test]
    fn security_box_plays_le4_ts_free() {
        let reg = Registry::new(vec![&CARD, &GREEN_TS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[1].hand = vec!["T-GTS".into()];
        g.players[1].security = vec![SecCard::down(("BT24-094".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GTS")),
            "the defender played the Lv≤4 [TS] Digimon from hand for free"
        );
    }

    // Real Move/marker/Then boundary: the just-added card is in hand before the play gate.
    // Empty security still permits placement; failed placement still permits the independent play.
    #[test]
    fn placement_precedes_optional_play_even_with_empty_or_locked_security() {
        let registry = Registry::new(vec![&CARD, &GREEN_TS]);
        for (empty, locked, accept_play) in [
            (false, false, false),
            (true, false, false),
            (false, true, true),
        ] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 5;
            game.next_iid = 20;
            game.players[0].battle.push(inst(1, &[GREEN_TS.number]));
            game.players[0].hand = vec![CARD.number.into()];
            if empty {
                game.players[0].hand.push(GREEN_TS.number.into());
            } else {
                game.players[0].security = vec![GREEN_TS.number.into()];
            }
            if locked {
                game.no_effect_security_adds_for = Some(0);
            }
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                engine.decision().unwrap().kind,
                DecisionKind::ChooseCards { min: 0, .. }
            ));
            assert_eq!(engine.game().players[0].hand, [GREEN_TS.number]);
            assert_eq!(
                (engine.game().players[0].security)
                    .iter()
                    .map(|s| (s.card.number().clone(), s.faceup))
                    .collect::<Vec<_>>(),
                (if locked {
                    vec![]
                } else {
                    vec![SecCard::up(CARD.number.into())]
                })
                .iter()
                .map(|s| (s.card.number().clone(), s.faceup))
                .collect::<Vec<_>>()
            );
            assert_eq!(
                crate::effective_dp(engine.game(), &registry, 1),
                if locked { 4000 } else { 6000 }
            );
            let before = serde_json::to_value(engine.game()).unwrap();
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            assert_eq!(
                engine.answer_choice(Answer::Number(99)),
                StepResult::AwaitDecision
            );
            assert_eq!(serde_json::to_value(engine.game()).unwrap(), before);
            let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
            for run in [&mut engine, &mut restored] {
                let mut result =
                    run.answer_choice(Answer::Indices(if accept_play { vec![0] } else { vec![] }));
                if result == StepResult::AwaitDecision {
                    assert!(accept_play);
                    assert!(matches!(&run.decision().unwrap().kind,
                        DecisionKind::ChooseCards { options, .. } if options == &[GREEN_TS.number]));
                    result = run.answer_choice(Answer::Indices(vec![0]));
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(
                    run.committed().players[0].battle.len(),
                    if accept_play { 2 } else { 1 }
                );
                assert_eq!(run.committed().memory, if accept_play { 1 } else { 2 });
                assert_eq!(
                    run.committed().players[0].trash,
                    if locked {
                        vec![CARD.number.to_string()]
                    } else {
                        vec![]
                    }
                );
            }
            assert_eq!(
                serde_json::to_value(engine.committed()).unwrap(),
                serde_json::to_value(restored.committed()).unwrap()
            );
            assert_eq!(engine.events(), restored.events());
        }
    }
}
