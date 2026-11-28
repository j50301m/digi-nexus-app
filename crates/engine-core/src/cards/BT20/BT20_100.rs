//! BT20-100 The Last Guardian（最後の守護者） — Option / White / play cost 4 / [Royal Knight].
//! [Effect]
//!   [Main] Reveal the top 3 cards of your deck. Add 1 [Cool Boy] and 1 card with the [Royal Knight] or
//!     [X Antibody] trait among them to the hand. Return the rest to the bottom of the deck. Then, place
//!     this card in the battle area.
//!   [All Turns] When any of your Digimon with [Omnimon] in their names would leave the battle area,
//!     ＜Delay＞.
//!   ・1 of those Digimon doesn't leave.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 [Omekamon] or [Cool Boy] from your hand or trash without paying
//!   the cost. Then, place this card in the battle area.

use crate::card_query::catalog::bt20_100 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt20_100::GROUP_COOL_BOY;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt20_100::GROUP_ROYAL_KNIGHT_OR_XANTIBODY;

use crate::decision::prompt::catalog::bt20_100::ADD_PICK;
use crate::decision::prompt::catalog::bt20_100::DELAY_GATE;

/// A [Cool Boy]-named card (a Tamer; reveal-add group (i)).
fn cool_boy(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1)
}

/// A card with the [Royal Knight] OR [X Antibody] trait (reveal-add group (ii)). The trait STRING for
/// [X Antibody] is the canonical HYPHEN form `"X-Antibody"`.
fn rk_or_xa(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt20_100::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt20_100::TRAIT_EXACT_2.matches(&d)
}

/// An [Omekamon] or [Cool Boy] card (the [Security] free-play predicate).
fn omekamon_or_cool_boy(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1) || cool_boy(d)
}

fn main_reveal_add_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let cool_eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, cool_boy);
            let rkxa_eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, rk_or_xa);
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_COOL_BOY.clone()),
                    eligible: cool_eligible,
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_ROYAL_KNIGHT_OR_XANTIBODY.clone()),
                    eligible: rkxa_eligible,
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &ADD_PICK)?;
            Ok(Outcome::then_sequence(
                vec![
                    Op::AddRevealedToHand {
                        batch: batch.clone(),
                        offsets,
                    },
                    Op::ReturnRevealed {
                        batch,
                        to_top_offsets: Vec::new(),
                    },
                ],
                |ctx, _| place_option(ctx),
            ))
        },
    ))
}

fn place_option(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
}

/// `[All Turns]` ＜Delay＞ board PREVENT: when one of your [Omnimon]-named Digimon would leave, by
/// trashing this placed Option, it doesn't leave.
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                (true)
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && (d.is_digimon && d.matches_name(&query::NAME_CONTAINS_OMNIMON))
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        if ctx
            .self_iid
            .clone()
            .and_then(|iid| ctx.game.instance(&iid))
            .is_none_or(|inst| inst.entered_turn() == ctx.game.turn_count())
        {
            return Ok(None);
        }
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, input| {
            common::prevent_one_leave(ctx, input.captured())
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

fn security_play_then_place(ctx: &Ctx) -> RunResult {
    let play = pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], |card| {
        omekamon_or_cool_boy(&card)
    })?;
    match play {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| place_option(ctx))),
        None => place_option(ctx),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT20-100",
    name: "最後の守護者",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::ROYAL_KNIGHT],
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 [Cool Boy] and 1 card with the [Royal Knight] or [X Antibody] trait among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の「クールボーイ」1枚と特徴に「ロイヤルナイツ」/「X抗体」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張「冷酷男孩」和1張擁有「皇家騎士」/「X抗體」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张“炫酷少年”和1张拥有“皇家骑士”/“X抗体”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Omekamon] or [Cool Boy] from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【セキュリティ】自分の手札/トラッシュから、「オメカモン」/「クールボーイ」1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方手牌/廢卡區中，1張「奧米卡獸」/「冷酷男孩」不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张“奥米卡兽”/“炫酷少年”。此后，将此卡牌置于战斗区。",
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
                "[All Turns] When any of your Digimon with [Omnimon] in their names would leave the battle area, ＜Delay＞.・1 of those Digimon doesn't leave.",
                "【お互いのターン】名称に「オメガモン」を含む自分のデジモンがバトルエリアを離れるとき、≪ディレイ≫。・そのデジモン1体は離れない。",
                "【雙方回合】我方名稱包含「奧米加獸」的數碼寶貝即將離開戰鬥區時，《延遲》。・其中1隻數碼寶貝不會離開。",
                "【双方的回合】当我方名称中包含“奥米加兽”的数码宝贝将要离开战斗区时，《延迟》。\n·使其中的1只数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_reveal_add_then_place(ctx),
        }),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_then_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static COOLBOY: CardDef = CardDef {
        number: "T-CB",
        name: "クールボーイ",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RK_DIGI: CardDef = CardDef {
        number: "T-RK",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(14),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static OMEKAMON: CardDef = CardDef {
        number: "T-OMEKA",
        name: "オメカモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000), // a printed DP: a DP-less battle-area Digimon is a §17-1-3-2-1 stray (trashed)
        ..CardDef::EMPTY
    };
    static WHITE3: CardDef = CardDef {
        number: "T-W3",
        name: "Whitemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn royal_knight_trait_white() {
        assert_eq!(CARD.colors, [Color::White]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"ロイヤルナイツ")
        );
    }

    // [Main]: reveal top 3 (a [Cool Boy], an [Omnimon]/[Royal Knight], a filler) → add the [Cool Boy] +
    // the [Royal Knight], rest to bottom, place in battle.
    #[test]
    fn main_adds_cool_boy_and_royal_knight_then_places() {
        let reg = Registry::new(vec![&CARD, &COOLBOY, &RK_DIGI, &FILLER, &WHITE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-W3"])); // white §4-22
        g.players[0].hand = vec!["BT20-100".into()];
        // deck top 3 (offsets 0,1,2 = last three): T-CB, T-RK, T-FILL.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-RK".into(),
            "T-CB".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
                // The grouped pick: add offset 0 ([Cool Boy]) and offset 1 ([Royal Knight]).
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CB"),
            "the [Cool Boy] was added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RK"),
            "the [Royal Knight] was added"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-100")),
            "the Option placed in the battle area"
        );
    }

    // [All Turns] ＜Delay＞ PREVENT: when your [Omnimon] would leave (an opponent bounce), trash this
    // Option so it doesn't leave. REVERT-PROOF: declining lets it leave.
    #[test]
    fn delay_prevents_omnimon_leaving() {
        // A p1 Option that returns p0's iid 5 (Omnimon) to hand — a non-your-effect leave.
        static BOUNCER: CardDef = CardDef {
            number: "T-BNC",
            name: "Bouncer",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(5),
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RK_DIGI, &BOUNCER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // [All Turns] — fires on the opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-100"]).with_effect_placement()); // the placed Option (entered a prior turn)
        g.players[0].battle.push(inst(5, &["T-RK"])); // p0's Omnimon
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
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
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ prevent gate was offered");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 5),
            "the Omnimon did NOT leave"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option was trashed (＜Delay＞ cost)"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-RK"),
            "the Omnimon was not bounced"
        );
    }

    // ＜Delay＞ declined → the Omnimon leaves, the Option survives.
    #[test]
    fn delay_decline_lets_it_leave() {
        static BOUNCER: CardDef = CardDef {
            number: "T-BNC",
            name: "Bouncer",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(5),
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RK_DIGI, &BOUNCER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-100"]).with_effect_placement());
        g.players[0].battle.push(inst(5, &["T-RK"]));
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "the Omnimon left (bounced)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RK"),
            "it returned to hand"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option survives (declined)"
        );
    }

    // §16-17 same-turn lock: the turn the Option was placed, the ＜Delay＞ can't activate.
    #[test]
    fn delay_locked_same_turn() {
        static BOUNCER: CardDef = CardDef {
            number: "T-BNC",
            name: "Bouncer",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(5),
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RK_DIGI, &BOUNCER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 30;
        let mut opt = inst(1, &["BT20-100"]).with_effect_placement();
        opt.entered_turn = 4; // placed THIS turn (== turn_count)
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(5, &["T-RK"]));
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut any_gate = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                any_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !any_gate,
            "no ＜Delay＞ offer the placing turn (§16-17 lock)"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "the Omnimon left (not prevented)"
        );
    }

    // [Security]: play an [Omekamon] from the trash for free, then place this card in the battle area.
    #[test]
    fn security_plays_omekamon_then_places() {
        for accept in [false, true] {
            let reg = Registry::new(vec![&CARD, &OMEKAMON, &FILLER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 3;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["T-FILL"])); // attacker
            g.players[1].security = vec!["BT20-100".into()];
            g.players[1].trash = vec!["T-OMEKA".into()];
            g.players[1].deck = vec!["T-FILL".into(); 2];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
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
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(accept))
                    }
                    // The post-gate "which [Omekamon]/[Cool Boy] to play" pick (only T-OMEKA) → index 0.
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    // Resolve pending effects in order.
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            let c = e.committed();
            assert_eq!(
                c.players[1]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-OMEKA")),
                accept,
                "the [Omekamon] was played from the trash for free"
            );
            assert!(
                c.players[1]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("BT20-100")),
                "the Option placed in the battle area"
            );
            assert_eq!(r, StepResult::Idle);
            assert_eq!(
                c.players[1]
                    .battle
                    .iter()
                    .filter(|i| i.stack_top().map(String::as_str) == Some("BT20-100"))
                    .count(),
                1
            );
            assert!(
                !c.players[1]
                    .trash
                    .iter()
                    .any(|card| card.number() == "BT20-100")
            );
        }
    }
    #[test]
    fn main_without_reveal_matches_still_places_once() {
        for count in [0, 2] {
            let reg = Registry::new(vec![&CARD, &WHITE3]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 10;
            g.turn_count = 3;
            g.next_iid = 50;
            g.players[0].hand = vec!["BT20-100".into()];
            g.players[0].battle.push(inst(1, &["T-W3"]));
            g.players[0].deck = vec!["T-W3".into(); count];
            let mut e = Engine::new(g, &reg);
            let mut result = act_with_reveal_order(
                &mut e,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
            );
            for _ in 0..8 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                assert!(matches!(
                    e.decision().expect("routing").kind,
                    DecisionKind::YesNo
                ));
                result = resume_with_reveal_order(&mut e, Answer::Bool(false));
            }
            assert_eq!(result, StepResult::Idle);
            let c = e.committed();
            assert!(c.players[0].hand.is_empty());
            assert_eq!(c.players[0].deck.len(), count);
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .filter(|i| i.stack_top().map(String::as_str) == Some("BT20-100"))
                    .count(),
                1
            );
            assert!(
                !c.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == "BT20-100")
            );
        }
    }
}
