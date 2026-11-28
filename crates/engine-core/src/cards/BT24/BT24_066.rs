//! BT24-066 Guilmon（ギルモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Reptile].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Special Digivolution Condition] [Digivolve] [Gigimon]: Cost 0
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Among them, add 1 [Evil], [Dark Dragon],
//!     [Evil Dragon] or [Dark Knight] trait card or purple Tamer card to the hand and trash 1 such
//!     card. Return the rest to the bottom of the deck. Then, trash 1 card in your hand.
//!   (Rule) Trait: Has [Evil] Type.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Delete 1 of your opponent's level 3 Digimon.
//! [Security] (none)
//! (no official Q&A)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_066::GROUP_ADD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_066::GROUP_TRASH;

use crate::decision::prompt::catalog::bt24_066::ADD_PICK;
use crate::decision::prompt::catalog::bt24_066::TRASH_PICK;

use crate::decision::prompt::catalog::bt24_066::DELETE_LV3_PICK;

/// "[Evil], [Dark Dragon], [Evil Dragon] or [Dark Knight] trait card or purple Tamer card".
fn evil_family_or_purple_tamer(d: &impl CardTraits) -> bool {
    (crate::card_query::catalog::bt24_066::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt24_066::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt24_066::TRAIT_EXACT_3.matches(&d)
        || crate::card_query::catalog::bt24_066::TRAIT_EXACT_4.matches(&d))
        || (d.is_tamer_card() && d.printed_colors().contains(&Color::Purple))
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let match_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, evil_family_or_purple_tamer);
            // Distinct roles share one reveal; a lone candidate fills the add role.
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ADD.clone()),
                            eligible: match_offsets.clone(),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: TRASH_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_TRASH.clone()),
                            eligible: match_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let add_off: Option<DeckOffset> = sets.first().and_then(|s| s.first().copied());
            let trash_off: Option<DeckOffset> = sets.get(1).and_then(|s| s.first().copied());
            let mut ops = Vec::new();
            if let Some(offset) = add_off {
                ops.push(Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: vec![offset],
                });
            }
            if let Some(offset) = trash_off {
                ops.push(Op::TrashSelectedRevealed {
                    batch: batch.clone(),
                    offsets: vec![offset],
                });
            }
            ops.push(Op::ReturnRevealed {
                batch,
                to_top_offsets: vec![],
            });
            Ok(Outcome::then_sequence(ops, |ctx, _| {
                Ok(Outcome::Sequence(trash_one_in_hand(ctx)?))
            }))
        },
    ))
}

/// Inherited `[When Attacking][OPT]`: delete 1 opponent level-3 Digimon.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &DELETE_LV3_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-066",
    name: "ギルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // [Special Digivolution Condition] "[Gigimon]" = a bare-bracket exact-name line.
        DigivolveReq {
            cost: 0,
            name_exact: Some("ギギモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE],
    rule_traits: &["小悪魔型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Delete 1 of your opponent's level 3 Digimon.",
                "【アタック時】[ターンに1回]Lv.3の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］消滅對方1隻Lv.3的數碼寶貝。",
                "【攻击时】[每回合1次]消灭对方1只Lv.3的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Among them, add 1 [Evil], [Dark Dragon], [Evil Dragon] or [Dark Knight] trait card or purple Tamer card to the hand and trash 1 such card. Return the rest to the bottom of the deck. Then, trash 1 card in your hand.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「小悪魔型」/「魔竜型」/「邪竜型」/「暗黒騎士型」を持つカードか紫のテイマーカード1枚を手札に加え、1枚を破棄する。残りはデッキの下に戻す。その後、自分の手札1枚を破棄する。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「小惡魔型」/「魔龍型」/「邪龍型」/「黑暗騎士型」特徵的卡片或紫色的馴獸師卡1張加入手牌、1張廢除。其餘卡片放回卡組下面。之後，廢除我方手牌1張。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“小恶魔型”/“魔龙型”/“邪龙型”/“黑暗骑士型”特征的卡牌或紫色驯兽师卡牌加入手牌，1张拥有“小恶魔型”/“魔龙型”/“邪龙型”/“黑暗骑士型”特征的卡牌或紫色驯兽师卡牌丢弃。剩余的卡牌放回到卡组最下方。此后，丢弃我方的1张手牌。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EVILC: CardDef = CardDef {
        number: "T-EVL",
        name: "Evilmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::EVIL],
        ..CardDef::EMPTY
    };
    static PURPTAMER: CardDef = CardDef {
        number: "T-PTAM",
        name: "Purpletamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TOP12K: CardDef = CardDef {
        number: "T-T12",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static BIG6: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static SMALL3: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn static_shape() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ギギモン") && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(2) && r.cost == 0)
        );
        // (Rule) Has [Evil] Type — the rule-trait grant feeds `base_traits`.
        assert!(test_base_traits(&CARD).any(|t| t == "小悪魔型"));
        assert!(
            evil_family_or_purple_tamer(&crate::LiveCard::loose(&CARD)),
            "Guilmon itself matches via the rule trait"
        );
        assert!(
            evil_family_or_purple_tamer(&crate::LiveCard::loose(&PURPTAMER)),
            "a purple Tamer matches"
        );
        assert!(!evil_family_or_purple_tamer(&crate::LiveCard::loose(&JUNK)));
    }

    // [On Play]: add the [Evil] card, trash the purple Tamer directly from the reveal, the filler to
    // the deck bottom, then trash 1 card in hand (the junk — the kept card stays).
    #[test]
    fn on_play_adds_trashes_and_hand_trashes() {
        static HAND_COUNTER: CardDef = CardDef {
            number: "T-COUNTER",
            name: "HandCounter",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            effects: &[Effect::new(
                When::HandTrashedByEffect,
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
        let reg = Registry::new(vec![&CARD, &EVILC, &PURPTAMER, &JUNK, &FILL, &HAND_COUNTER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-COUNTER"], false));
        g.players[0].hand = vec!["BT24-066".into(), "T-JNK".into()];
        // Revealed top 3 (tail = top): EVILC(o0), PURPTAMER(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-PTAM".into(), "T-EVL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // ONE window: the ADD role takes option 0 (the Evil card), the TRASH role the
                // next remaining candidate (the purple Tamer).
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                // The final hand trash: candidates = [the junk, the kept Evil] → trash the junk.
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(e.game().players[0].hand, options);
                    assert_eq!(e.game().players[0].trash, vec!["T-PTAM"]);
                    assert_eq!(e.game().players[0].deck, vec!["T-FILL"]);
                    assert!(!e.events().iter().any(|event| matches!(event, ClientEvent::Moved { to: Zone::Hand, cards, .. } if cards.iter().any(|c| c.as_deref() == Some("T-PTAM")))));
                    e = Engine::restore(e.snapshot(), &reg);
                    assert_eq!(options, vec!["T-JNK".to_string(), "T-EVL".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory, 6,
            "only the final hand trash triggers the counter"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-EVL".to_string()],
            "the added card stayed in hand"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PTAM".to_string()),
            "the 2nd pick was trashed"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-JNK".to_string()),
            "then 1 hand card was trashed"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "the rest went to the deck bottom"
        );
    }

    // Inherited [When Attacking][OPT]: delete 1 opponent LEVEL-3 Digimon (the Lv.6 attack target
    // is never offered).
    #[test]
    fn inherited_attack_deletes_level3() {
        let reg = Registry::new(vec![&CARD, &TOP12K, &BIG6, &SMALL3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // Guilmon buried under a 12000 top — the inherited box carrier.
        g.players[0]
            .battle
            .push(inst(1, &["BT24-066", "T-T12"], false));
        g.players[1].battle.push(inst(10, &["T-BIG"], true)); // the suspended Lv.6 attack target
        g.players[1].battle.push(inst(11, &["T-SM"], false)); // the Lv.3 delete victim
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![11], "only the LEVEL-3 Digimon is offered");
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.3 was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 5000 lost the battle"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker survived"
        );
    }
    #[test]
    fn no_reveal_add_still_trashes_the_existing_hand() {
        for reveal_count in [0, 3] {
            let reg = Registry::new(vec![&CARD, &JUNK, &FILL]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 8;
            g.next_iid = 40;
            g.players[0].hand = vec!["BT24-066".into(), "T-JNK".into()];
            g.players[0].deck = vec!["T-FILL".into(); reveal_count];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut saw_trash = false;
            for _ in 0..10 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                result = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::OrderCards {
                        constraints,
                        selected,
                        ..
                    } => e.answer_choice(Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    )),
                    DecisionKind::ChooseCards { options, .. } => {
                        assert_eq!(options, vec!["T-JNK"]);
                        assert_eq!(e.game().players[0].deck.len(), reveal_count);
                        saw_trash = true;
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChoosePendingEffect { .. } => e.answer_choice(Answer::Number(0)),
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(result, StepResult::Idle);
            assert!(saw_trash);
            assert!(e.committed().players[0].hand.is_empty());
            assert_eq!(e.committed().players[0].trash, vec!["T-JNK"]);
        }
    }
}
