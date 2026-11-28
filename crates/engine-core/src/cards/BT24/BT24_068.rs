//! BT24-068 DemiDevimon（ピコデビモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Evil].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Evil] or [Fallen Angel]
//!     trait and 1 card with the [Seven Great Demon Lords] trait among them to the hand. Return the
//!     rest to the bottom of the deck. Then, trash 1 card in your hand.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Trash the top card of both players' decks.
//! [Security] (none)
//! (no official Q&A)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_068::GROUP_EVIL;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_068::GROUP_SGDL;

use crate::decision::prompt::catalog::bt24_068::REVEAL_EVIL;
use crate::decision::prompt::catalog::bt24_068::REVEAL_SGDL;

/// "a card with the [Evil] or [Fallen Angel] trait".
fn evil_or_fallen_angel(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt24_068::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt24_068::TRAIT_EXACT_2.matches(&d)
}
/// "a card with the [Seven Great Demon Lords] trait".
fn seven_great_demon_lords(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt24_068::TRAIT_EXACT_3.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let offsets_where = |pred: fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // The two add roles cannot consume the same revealed slot.
            let evil_offsets = offsets_where(evil_or_fallen_angel);
            let sgdl_offsets = offsets_where(seven_great_demon_lords);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_EVIL.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_EVIL.clone()),
                            eligible: evil_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_SGDL.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_SGDL.clone()),
                            eligible: sgdl_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand.extend(sets.get(1).cloned().unwrap_or_default());
            to_hand.sort_unstable();
            let mut ops = Vec::new();
            if !to_hand.is_empty() {
                ops.push(Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: to_hand,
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

/// Inherited `[When Attacking][OPT]`: trash the top card of BOTH players' decks.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::Sequence(vec![
        Op::TrashTopDeck { player: p, n: 1 },
        Op::TrashTopDeck {
            player: 1 - p,
            n: 1,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-068",
    name: "ピコデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::EVIL],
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
                "[When Attacking] [Once Per Turn] Trash the top card of both players' decks.",
                "【アタック時】[ターンに1回]お互いのデッキの上から1枚破棄する。",
                "【攻擊時】［每回合1次］從雙方卡組最上面廢除1張卡片。",
                "【攻击时】[每回合1次]丢弃双方卡组最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Evil] or [Fallen Angel] trait and 1 card with the [Seven Great Demon Lords] trait among them to the hand. Return the rest to the bottom of the deck. Then, trash 1 card in your hand.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「小悪魔型」/「堕天使型」を持つカード1枚と特徴に「七大魔王」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、自分の手札1枚を破棄する。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「小惡魔型」/「墮天使型」特徵的卡片和1張擁有「七大魔王」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，廢除我方手牌1張。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“小恶魔型”/“堕天使型”特征的卡牌和1张拥有“七大魔王”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，丢弃我方的1张手牌。",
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
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    static SGDL: CardDef = CardDef {
        number: "T-SGDL",
        name: "Demonlordmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::DEMON_LORD,
            crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
        ],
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
    static SMALL: CardDef = CardDef {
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

    // [On Play]: add the [Fallen Angel] card AND the [Seven Great Demon Lords] card, the filler to
    // the deck bottom, then trash 1 card in hand (the junk — the adds stay).
    #[test]
    fn on_play_adds_both_then_hand_trashes() {
        let reg = Registry::new(vec![&CARD, &EVILC, &SGDL, &JUNK, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-068".into(), "T-JNK".into()];
        // Revealed top 3 (tail = top): EVILC(o0), SGDL(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-SGDL".into(), "T-EVL".into()];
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
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                // The final hand trash: [the junk, both adds] → trash the junk.
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(e.game().players[0].hand, options);
                    assert_eq!(e.game().players[0].deck, vec!["T-FILL"]);
                    assert_eq!(
                        options,
                        vec![
                            "T-JNK".to_string(),
                            "T-EVL".to_string(),
                            "T-SGDL".to_string()
                        ]
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-EVL".to_string()),
            "the [Fallen Angel] added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SGDL".to_string()),
            "the [SGDL] added"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-JNK".to_string()),
            "then 1 hand card trashed"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "the rest went to the deck bottom"
        );
    }

    // Inherited [When Attacking][OPT]: the top card of BOTH decks is trashed.
    #[test]
    fn inherited_attack_mills_both_decks() {
        let reg = Registry::new(vec![&CARD, &TOP12K, &SMALL, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // DemiDevimon buried under a 12000 top — the inherited box carrier.
        g.players[0]
            .battle
            .push(inst(1, &["BT24-068", "T-T12"], false));
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-SM"], true)); // suspended 3000 target
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 1, "your deck lost its top card");
        assert_eq!(
            c.players[1].deck.len(),
            1,
            "the opponent's deck lost its top card"
        );
        assert_eq!(c.players[0].trash.len(), 1);
        assert!(c.players[1].trash.iter().any(|x| x == "T-FILL"));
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
            g.players[0].hand = vec!["BT24-068".into(), "T-JNK".into()];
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
