//! BT24-021 SnowGoblimon（スノーゴブリモン） — Digimon / Blue·Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Demon]/[Titan]/[TS].
//! Digivolve: Blue·Purple Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] [Tsunomon]/Lv.2 w/[TS] trait: Cost 0
//!   ("[Tsunomon]" = a bare-bracket EXACT name line; the "/" OR = two lines).
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with the [Demon] or
//!     [Shaman] trait and 1 card with the [Titan] trait among them to the hand. Return the rest to
//!     the bottom of the deck. If this effect added, trash 1 card in your hand.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When your hand is trashed from, this [Demon] or [Titan] trait
//!     Digimon may digivolve into [Titamon] or a [Titan] trait Digimon card in the trash with the
//!     digivolution cost reduced by 1.
//! [Security] (none)
//!
//! References: Q5602.

use crate::cards::card_bt24_009::titan_hand_trashed_digivolve;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_021::GROUP_DEMON_SHAMAN;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_021::GROUP_TITAN;

use crate::decision::prompt::catalog::bt24_021::REVEAL_PROMPT;

/// "[On Play] Reveal top 3, add 1 [Demon]/[Shaman] Digimon + 1 [Titan] card, rest to the deck
/// bottom. If this effect added, trash 1 card in your hand."
fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_DEMON_SHAMAN.clone()),
                    eligible: eligible_where(&|d| {
                        d.card_type() == CardType::Digimon
                            && (crate::card_query::catalog::bt24_021::TRAIT_EXACT_1.matches(&d)
                                || crate::card_query::catalog::bt24_021::TRAIT_EXACT_2.matches(&d))
                    }),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_TITAN.clone()),
                    // "1 card with the [Titan] trait" — ANY card type.
                    eligible: eligible_where(&|d| {
                        crate::card_query::catalog::bt24_021::TRAIT_EXACT_3.matches(&d)
                    }),
                    min: 1,
                    max: 1,
                },
            ];
            let mut to_hand =
                ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            to_hand.sort_unstable();
            if to_hand.is_empty() {
                return Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
                    batch,
                    to_top_offsets: vec![],
                }]));
            }
            Ok(Outcome::then_sequence(
                vec![Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(to_hand)],
                    rest: RevealRemainder::DeckBottom,
                }],
                |ctx, applied| {
                    if applied.revealed_to_hand(0) == 0 {
                        return Ok(Outcome::Nothing);
                    }
                    Ok(Outcome::Sequence(trash_one_in_hand(ctx)?))
                },
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-021",
    name: "スノーゴブリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] "[Tsunomon]" = a bare-bracket EXACT name line …
        DigivolveReq {
            cost: 0,
            name_exact: Some("ツノモン"),
            ..DigivolveReq::EMPTY
        },
        // … OR Lv.2 w/[TS] trait, both cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with the [Demon] or [Shaman] trait and 1 card with the [Titan] trait among them to the hand. Return the rest to the bottom of the deck. If this effect added, trash 1 card in your hand.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「鬼人型」/「神人型」を持つデジモンカード1枚と特徴に「タイタン族」を持つカード1枚を手札に加える。残りはデッキの下に戻す。この効果で加えたなら、自分の手札1枚を破棄する。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「鬼人型」/「神人型」特徵的數碼寶貝卡和1張擁有「泰坦族」特徵的卡片加入手牌。其餘卡片放回卡組下面。若以此效果有加入手牌，廢除我方手牌1張。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“鬼人型”/“神人型”特征的数码宝贝卡牌和1张拥有“泰坦族”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。若通过此效果加入手牌，则丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your hand is trashed from, this [Demon] or [Titan] trait Digimon may digivolve into [Titamon] or a [Titan] trait Digimon card in the trash with the digivolution cost reduced by 1.",
                "【自分のターン】[ターンに1回]自分の手札が破棄されたとき、特徴に「鬼人型」/「タイタン族」を持つこのデジモンをトラッシュの「タイタモン」か特徴に「タイタン族」を持つデジモンカードに支払う進化コスト-1で進化できる。",
                "【我方回合】［每回合1次］我方手牌被廢除時，擁有「鬼人型」/「泰坦族」特徵的此數碼寶貝可以耗費進化消耗值-1進化成廢卡區的「泰坦獸」或擁有「泰坦族」特徵的數碼寶貝卡。",
                "【我方的回合】[每回合1次]当我方的手牌被丢弃时，可以将拥有“鬼人型”/“泰坦族”特征的此数码宝贝以需支付的进化费用-1进化成废弃区中的“泰坦兽”或拥有“泰坦族”特征的数码宝贝卡牌。",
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
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| titan_hand_trashed_digivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DEMON_DGM: CardDef = CardDef {
        number: "T-DEMON",
        name: "Demonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DEMON],
        ..CardDef::EMPTY
    };
    // A [Titan] OPTION card (any card type qualifies for group B).
    static TITAN_OPT: CardDef = CardDef {
        number: "T-TITANOPT",
        name: "TitanOption",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TITAN],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Titan] Lv.5 target for the inherited trash-digivolve; accepts a blue Lv.4 host for cost 3
    // (BT24-009 idiom — the inherited box shares `titan_hand_trashed_digivolve` verbatim).
    static TITAN5: CardDef = CardDef {
        number: "T-TITAN5",
        name: "Titan5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TITAN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DEMON4: CardDef = CardDef {
        number: "T-DEMON4",
        name: "Demon4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DEMON],
        ..CardDef::EMPTY
    };
    // A [Main] driver: trash 1 chosen card from your own hand (fires HandTrashedByEffect).
    fn trash_one(ctx: &Ctx) -> RunResult {
        let p = ctx.controller;
        let indices = ctx.pick_cards(p, CardZone::Hand, 1, 1)?;
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashFromHand { player: p, indices },
        ]))
    }
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trasher",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| trash_one(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ツノモン") && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(2) && r.cost == 0)
        );
    }

    // [On Play]: reveal 3 (a [Demon] Digimon, a [Titan] Option, a filler), add both matches, filler
    // to the deck bottom, then trash 1 hand card (the pre-effect filler stays; trash the added
    // [Titan] Option to prove the added cards are trash candidates).
    #[test]
    fn on_play_adds_two_and_trashes_one_hand_card() {
        let reg = Registry::new(vec![&CARD, &DEMON_DGM, &TITAN_OPT, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-021".into(), "T-FILL".into()];
        // Revealed top 3 (tail = top): DEMON(o0), TITAN_OPT(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-TITANOPT".into(), "T-DEMON".into()];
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
                // The grouped add: take offset 0 (Demon) for group A, offset 1 (Titan) for group B.
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                // The final hand trash: candidates = [pre-effect filler, added Demon, added Titan].
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(e.game().players[0].hand, options);
                    assert_eq!(e.game().players[0].deck, vec!["T-FILL"]);
                    e = Engine::restore(e.snapshot(), &reg);
                    // Trash the card that actually reached the hand.
                    let idx = options
                        .iter()
                        .position(|o| o == "T-TITANOPT")
                        .expect("titan option is a trash candidate");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-DEMON"),
            "the [Demon] card is in hand"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-TITANOPT"),
            "1 hand card was trashed"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "the rest went to the deck bottom"
        );
    }

    // [On Play]: nothing to add (no [Demon]/[Shaman]/[Titan] among the top 3) → the conditional
    // hand-trash is skipped ("If this effect added, …").
    #[test]
    fn on_play_no_add_no_hand_trash() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-021".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                DecisionKind::ChooseCards { .. } => {
                    panic!("nothing was added → the conditional hand-trash must not fire")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "only the filler remains — no trash"
        );
        assert!(c.players[0].trash.is_empty(), "nothing trashed");
    }
    // "Add 1 [Demon]/[Shaman] Digimon and 1 [Titan]" over one reveal where a card eligible for BOTH slots sits on
    // TOP of the deck — the position a greedy pick grabs first. With a [Demon]/[Shaman] Digimon-only card right
    // behind it the reveal supports a max matching of 2 ("add as many as possible", the
    // Q1798-family read), so the one-card answer is an under-add the engine must re-ask,
    // and the two-card answer must land both cards in hand.
    #[test]
    fn overlap_reveal_forces_max_matching_adds() {
        static OV_DUAL: CardDef = CardDef {
            number: "T-OVDUAL",
            name: "Dualmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            traits: &[crate::TypeTrait::DEMON, crate::TypeTrait::TITAN],
            ..CardDef::EMPTY
        };
        static OV_SAFE: CardDef = CardDef {
            number: "T-OVSAFE",
            name: "Safemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            traits: &[crate::TypeTrait::DEMON],
            ..CardDef::EMPTY
        };
        static OV_FILL: CardDef = CardDef {
            number: "T-OVFILL",
            name: "Fillermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OV_DUAL, &OV_SAFE, &OV_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT24-021".into()];
        // offset 0 = deck top = the LAST element: the dual first, the safe card second.
        g.players[0].deck = vec!["T-OVFILL".into(), "T-OVSAFE".into(), "T-OVDUAL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut grouped_asks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { .. } => {
                    grouped_asks += 1;
                    if grouped_asks == 1 {
                        // The dual alone: both groups "look" satisfied, but the reveal
                        // supports two adds — this must be rejected.
                        e.answer_choice(Answer::Indices(vec![0]))
                    } else {
                        e.answer_choice(Answer::Indices(vec![0, 1]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // "If this effect added, trash 1 card in your hand" — trash the Safemon
                // (post-add hand order: dual at 0, safe at 1), so the trash itself becomes
                // the proof that the second add happened.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![1])),
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(
            grouped_asks >= 2,
            "the one-card under-add must be rejected and re-asked"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OVDUAL".to_string()),
            "the dual-eligible card was added"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-OVSAFE".to_string()),
            "the second slot's card was added too (then trashed by the rider)"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OVFILL".to_string()),
            "the filler went back to the deck"
        );
    }

    // Box coverage: the inherited M3 box (effect[1], shared verbatim with BT24-009) —
    // an own effect trashes a hand card → the [Demon]-trait host may digivolve into the trash
    // [Titan] card at line cost 3 − 1 = 2.
    #[test]
    fn inherited_m3_hand_trash_digivolves_host_from_trash() {
        let reg = Registry::new(vec![&CARD, &DEMON4, &TITAN5, &TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        // Host: Demon4mon (a [Demon] Digimon) with SnowGoblimon as its digivolution card.
        g.players[0].battle.push(inst(1, &["BT24-021", "T-DEMON4"]));
        g.players[0].hand = vec!["T-TRASH".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-TITAN5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // the §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-TITAN5"),
            "the host digivolved into the trash [Titan] card"
        );
        assert_eq!(
            c.memory,
            6 - 2,
            "line cost 3 reduced by 1 → 2 paid (M3 discount)"
        );
        assert!(
            !c.players[0].trash.iter().any(|t| t == "T-TITAN5"),
            "the target left the trash"
        );
    }
}
