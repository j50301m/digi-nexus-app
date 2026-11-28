//! BT8-110 Armor Texture!（アーマーテクスチャー！！） — White Option, play cost 0.
//! Effect: While you have a Digimon with [Armor Form] in its traits in play, you may use this card
//!         without meeting its color requirements.
//!         [Main] Trash the top card of 1 of your Digimon with [Armor Form] in its traits. Then, you
//!         may digivolve 1 of your Digimon into a Digimon card in your hand with [Armor Form] in its
//!         traits for its digivolution cost. If you do, unsuspend that Digimon.
//! Inherited: (none)
//! Security: [Security] You may play 1 level 3 Digimon card with [Free] in its traits from your hand
//!           or trash without paying its memory cost.
//!
//! Whole-card ownership. Boxes:
//!
//! References: Q1789, Q1790, Q1791.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_110::SEC_PLAY_GATE;
use crate::decision::prompt::catalog::bt8_110::SOURCE_PICK;
use crate::decision::prompt::catalog::bt8_110::TARGET_PICK;
use crate::decision::prompt::catalog::bt8_110::TRASH_PICK;

/// "a Digimon with [Armor Form] in its traits" — the §A7 rule-trait view.
fn armor_form(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt8_110::TRAIT_EXACT_1.matches(&d)
}

/// "a level 3 Digimon card with [Free] in its traits" — PRINTED stats (the card is in hand/trash).
/// §2-3-2: [Free] is the attribute cell, which is a trait like the type cell — `base_traits` answers it.
fn level3_free_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && crate::card_query::catalog::bt8_110::TRAIT_EXACT_2.matches(&d)
}

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| armor_form(d))
}

fn main_armor_texture(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // 1. "Trash the top card of 1 of your [Armor Form] Digimon" — only those WITH a digivolution card
    //    (stack depth ≥ 2) can have their active top card trashed.
    let trash_cands: Vec<Iid> = ctx
        .all_digimons(
            Filter::your_digimon().with_trait(&crate::card_query::catalog::bt8_110::TRAIT_EXACT_1),
        )
        .into_iter()
        .filter(|iid| common::digivolution_card_count(ctx.game, iid) >= 1)
        .collect();
    if let Some(armor) = ctx
        .pick_from_iids_prompt(trash_cands, 1, 1, &TRASH_PICK)?
        .first()
        .cloned()
    {
        // JA「上から1枚破棄」trashes the ACTIVE TOP card (the form itself), de-forming the Digimon to
        // the card below — NOT a digivolution card (which `TrashTopDigivolution` would do).
        ops.push(Op::TrashTopOfStack { iid: armor });
    }
    if ops.is_empty() {
        digivolve_after_trashing(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            digivolve_after_trashing(ctx)
        }))
    }
}

fn digivolve_after_trashing(ctx: &Ctx) -> RunResult {
    // 2. "you may digivolve 1 of your Digimon into a hand [Armor Form] card FOR its digivolution cost"
    //    (Q1791 reqs HOLD). Prereq: at least one (source, hand [Armor Form] card) pair where the
    //    full-price preparation has a payable path. Gate, then pick source, then target.
    let sources = ctx.all_digimons(Filter::your_digimon());
    let armor_hand: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| armor_form(&d)))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // Offer the optional session only when a qualified payment path remains.
    let combo_available = !armor_hand.is_empty()
        && sources.iter().any(|s| {
            armor_hand
                .iter()
                .any(|(index, _)| ctx.hand_digivolution_payment_allows(s, *index, &Payment::FULL))
        });
    if combo_available {
        // Keep source and hand pools on the same payment contract.
        let valid_sources: Vec<Iid> = sources
            .into_iter()
            .filter(|s| {
                armor_hand.iter().any(|(index, _)| {
                    ctx.hand_digivolution_payment_allows(s, *index, &Payment::FULL)
                })
            })
            .collect();
        if let Some(source) = ctx
            .pick_from_iids_prompt(valid_sources, 0, 1, &SOURCE_PICK)?
            .first()
            .cloned()
        {
            // Requirements and actual payment must accept this source (Q1791).
            let targets: Vec<(usize, CardId)> = armor_hand
                .iter()
                .filter(|(index, _)| {
                    ctx.hand_digivolution_payment_allows(&source, *index, &Payment::FULL)
                })
                .cloned()
                .collect();
            let opts: Vec<CardId> = targets.iter().map(|(_, c)| c.clone()).collect();
            if let Some(&j) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &TARGET_PICK)?
                .first()
                && let Some(&(hand_index, _)) = targets.get(j)
            {
                return Ok(Outcome::then_sequence(
                    vec![Op::EffectDigivolveFromHand {
                        controller: ctx.controller,
                        target: source.clone(),
                        hand_index,
                        payment: Payment::FULL,
                        requirements: crate::effect_evolution::catalog::bt8_110::RESPECT.mode(),
                        lines: LineScope::StandardActionRoutes,
                        line_cost_cap: None,
                    }],
                    move |_ctx, applied| {
                        if applied.took_effect(0) {
                            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: source }]))
                        } else {
                            Ok(Outcome::Nothing)
                        }
                    },
                ));
            }
        }
    }
    Ok(Outcome::Nothing)
}

fn security_play_free_digimon(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        level3_free_digimon,
        &SEC_PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT8-110",
    name: "アーマーテクスチャー！！",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(0),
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
                "[Main] Trash the top card of 1 of your Digimon with [Armor Form] in its traits. Then, you may digivolve 1 of your Digimon into a Digimon card in your hand with [Armor Form] in its traits for its digivolution cost. If you do, unsuspend that Digimon.",
                "【メイン】特徴に「アーマー体」を持つ自分のデジモン1体に重ねられているカードを上から1枚破棄する。その後、自分のデジモン1体は手札の特徴に「アーマー体」を持つデジモンカードにコストを支払って進化できる。そうしたとき、そのデジモンをアクティブにする。",
                "【主要】從上面廢除1張疊放在我方1隻擁有「裝甲體」特徵的數碼寶貝的卡片。之後，我方1隻數碼寶貝可以耗費消耗值進化為手牌中擁有「裝甲體」特徵的數碼寶貝卡。同時，該數碼寶貝置為活動狀態。",
                "【主要】丢弃重叠在我方1只拥有“装甲体”特征的数码宝贝最上方的1张卡牌。此后，我方1只数码宝贝可以支付费用进化成手牌中拥有“装甲体”特征的数码宝贝卡牌。那样做时，将该数码宝贝转换为活跃状态。",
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
                "[Security] You may play 1 level 3 Digimon card with [Free] in its traits from your hand or trash without paying its memory cost.",
                "【セキュリティ】自分の手札かトラッシュから、特徴に「フリー」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方的手牌或廢卡區中，1張擁有「自由種」特徵的Lv.3數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌或废弃区中，不支付费用登场1张拥有“自由”特征的Lv.3的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_armor_texture(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_free_digimon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Veemon] base (the digivolve source for an armor line + lives under an Armor Digimon).
    static VEEMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        // the attribute cell, as on the real Veemon — §2-3-2 makes it a trait, so `base_traits` sees it.
        attribute: Attribute::Free,
        ..CardDef::EMPTY
    };
    // An [Armor Form] Digimon (Flamedramon-ish) — its top card is trashable down to Veemon.
    static FLAME: CardDef = CardDef {
        number: "T-FLM",
        name: "フレイドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Armor,
        digivolve: &[DigivolveReq {
            colors: &[],
            level: None,
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("ブイモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A hand [Armor Form] card whose line is "[Digivolve] 2 from [Veemon]" — accepts a Veemon source.
    static LIGHDRAMON: CardDef = CardDef {
        number: "T-LIG",
        name: "ライドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Armor,
        digivolve: &[DigivolveReq {
            colors: &[],
            level: None,
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("ブイモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A level 3 [Free] Digimon (the [Security] play target).
    static FREE3: CardDef = CardDef {
        number: "T-F3",
        name: "Free3mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        // the attribute cell, as on every real [Free] card — §2-3-2 makes it a trait, so `base_traits` sees it.
        attribute: Attribute::Free,
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main]: trash the active Flamedramon top, leaving Veemon; then digivolve a suspended
    // Veemon source into a hand [Armor Form] card for its
    // line cost (2), and unsuspend it. (Q1789: the trashed Digimon and the digivolve source differ.)
    #[test]
    fn main_trashes_top_then_digivolves_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &FLAME, &LIGHDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 100;
        // iid 1 = the Armor Digimon (Veemon under Flamedramon) — the trash target.
        g.players[0]
            .battle
            .push(inst(1, &["T-VEE", "T-FLM"], false));
        // iid 2 = a SUSPENDED Veemon — the digivolve source (different from iid 1).
        g.players[0].battle.push(inst(2, &["T-VEE"], true));
        g.players[0].hand = vec!["BT8-110".into(), "T-LIG".into()]; // the hand [Armor Form] card
        g.players[0].deck = vec!["T-VEE".into(); 3]; // §8-1-3 bonus-draw filler
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // trash pick: only iid 1 (Armor Digimon with a dig card).
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && !options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the digivolve
                // Both Veemon sources are visible after the actual trash; retain the different
                // source choice (Q1789), while explicitly checking the newly exposed source.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    assert!(
                        options.contains(&1),
                        "the freshly revealed Veemon is also a legal source"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Armor card
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // iid 1 was de-formed to Veemon (Flamedramon top trashed).
        let d1 = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            d1.stack_top().map(String::as_str),
            Some("T-VEE"),
            "Flamedramon's top trashed → Veemon"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FLM"),
            "the trashed top card is in the trash"
        );
        // iid 2 digivolved into Lighdramon and was unsuspended.
        let d2 = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("on field");
        assert_eq!(
            d2.stack_top().map(String::as_str),
            Some("T-LIG"),
            "Veemon digivolved into the Armor card"
        );
        assert!(!d2.suspended, "the digivolved source was unsuspended");
    }

    // [Main] Q1790/Q1791: declining the digivolve gate still trashes the top card (only step 1).
    // §4-7-9: an Armor Digimon whose only digivolution card is face-down is not a trash target —
    // trashing its top would delete it.
    // "Trash the top card of 1 of your [Armor Form] Digimon" needs a card underneath, and a
    // face-down one is a card (§4-3-2). The peel leaves a face-down top, which the next rule
    // check trashes with the pile (§17-1-3-2-4).
    #[test]
    fn an_armor_digimon_over_a_face_down_card_is_offered_and_then_leaves_by_rule() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &FLAME, &LIGHDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(inst(1, &["T-FLM"], false).with_facedown_digivolution(vec!["T-VEE".into()]));
        g.players[0].battle.push(inst(2, &["T-VEE"], true));
        g.players[0].hand = vec!["BT8-110".into(), "T-LIG".into()];
        g.players[0].deck = vec!["T-VEE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if !offered => {
                    assert!(
                        options.contains(&1),
                        "the Armor Digimon over a face-down card is offered"
                    );
                    offered = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(offered);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the pile left by the face-down top went to the trash by rule"
        );
        for card in ["T-FLM", "T-VEE"] {
            assert!(
                c.players[0].trash.iter().any(|x| x == card),
                "{card} is in the trash: {:?}",
                c.players[0].trash
            );
        }
    }

    #[test]
    fn main_decline_digivolve_only_trashes() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &FLAME, &LIGHDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(inst(1, &["T-VEE", "T-FLM"], false));
        g.players[0].battle.push(inst(2, &["T-VEE"], true));
        g.players[0].hand = vec!["BT8-110".into(), "T-LIG".into()];
        g.players[0].deck = vec!["T-VEE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the digivolve
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FLM"),
            "still trashed the top card"
        );
        let d2 = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("on field");
        assert_eq!(
            d2.stack_top().map(String::as_str),
            Some("T-VEE"),
            "Veemon NOT digivolved (declined)"
        );
        assert!(d2.suspended, "the source stays suspended (no digivolve)");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LIG"),
            "the Armor card stayed in hand"
        );
    }

    // color_waiver: an [Armor Form] Digimon in play waives the white requirement (it's a 0-cost white
    // Option — but still needs a white card or the waiver to be USED).
    #[test]
    fn color_waiver_allows_use_without_white() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &FLAME, &VEEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0]
            .battle
            .push(inst(1, &["T-VEE", "T-FLM"], false)); // [Armor Form], no white card
        g.players[0].hand = vec!["BT8-110".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "the [Armor Form] Digimon waives the white colour requirement"
        );
    }

    // [Security]: play 1 level 3 [Free] Digimon from hand or trash, free.
    #[test]
    fn security_plays_level3_free_digimon() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &FREE3]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-VEE"], false)); // p1 attacker
        g.players[0].security = vec!["BT8-110".into()];
        g.players[0].trash = vec!["T-F3".into()]; // a level 3 [Free] Digimon in p0's trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the free play
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-F3")),
            "[Security] played the level 3 [Free] Digimon for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-F3"),
            "left the trash"
        );
    }
}
