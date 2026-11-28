//! EX3-051 Tankdramon（タンクドラモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Machine]/[D-Brigade].
//! Digivolve: Black Lv.4: Cost 3.
//! [Effect]
//!   [When Digivolving] Reveal the top 3 cards of your deck. You may play 1 Digimon card with
//!     [D-Brigade] in its traits and a play cost of 5 or less among them without paying the cost.
//!     Trash the rest.
//! [Inherited]
//!   [Your Turn][Once Per Turn] When one of your Digimon with [D-Brigade] in its traits attacks,
//!     reveal the top 2 cards of your deck. You may play 1 [Commandramon] among them without paying
//!     the cost. Trash the rest.
//! [Security] (none)
//! Q&A: Q3419 — if you do not play the revealed [Commandramon], you must trash it (rest_to_trash).
//!
//! - effect[0] `[When Digivolving]`: own the public top 3 → optionally
//!   play 1 ≤cost-5 [D-Brigade] Digimon card without paying → "Trash the rest"
//!   directly from the reveal batch through the formal free-play route, then trash held cards.
//!
//! References: §11-2.

use crate::card_query::catalog::ex3_051 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_051::COMMAND_PLAY_GATE;
use crate::decision::prompt::catalog::ex3_051::DIGI_PLAY_GATE;

/// A play cost 5 or lower Digimon card with [D-Brigade] in its (effective) traits.
fn le_cost5_brigade_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && d.is_play_cost_at_most(5)
        && crate::card_query::catalog::ex3_051::TRAIT_EXACT_1.matches(&d)
}

/// A [Commandramon] Digimon card (name-exact, §A7 alias-aware).
fn is_commandramon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

/// Reveal the top `n`, optionally play 1 revealed card matching `accept` for free, trash the rest.
fn reveal_play_free_trash_rest(
    ctx: &Ctx,
    n: u8,
    accept: fn(&RevealedCard) -> bool,
    gate: &'static PromptRef,
) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        n,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let selected = ctx.for_play(
                ctx.controller,
                CardZone::Deck,
                pick_cards_from_revealed_where(ctx, &reveal, accept, 0, 1, gate),
            )?;
            let Some(offset) = selected.first().copied() else {
                return Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }]));
            };
            Ok(Outcome::then_sequence(
                vec![Op::PlayRevealedCard {
                    batch: batch.clone(),
                    offset,
                    trigger_on_play: true,
                    enters_suspended: false,
                }],
                move |_, _| Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }])),
            ))
        },
    ))
}

/// `[When Digivolving]`: reveal 3, may play 1 ≤5-cost [D-Brigade] Digimon free, trash the rest.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    reveal_play_free_trash_rest(ctx, 3, le_cost5_brigade_digimon, &DIGI_PLAY_GATE)
}

/// Inherited `[Your Turn][OPT]`: when one of your [D-Brigade] Digimon attacks, reveal 2, may play 1
/// [Commandramon] free, trash the rest.
fn attack_trigger(ctx: &Ctx) -> bool {
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    top_card_def(ctx.game, ctx.registry, attacker)
        .is_some_and(|d| crate::card_query::catalog::ex3_051::TRAIT_EXACT_1.matches(&d))
}

fn inherited_when_brigade_attacks(ctx: &Ctx) -> RunResult {
    reveal_play_free_trash_rest(ctx, 2, is_commandramon, &COMMAND_PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX3-051",
    name: "タンクドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::D_BRIGADE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Reveal the top 3 cards of your deck. You may play 1 Digimon card with [D-Brigade] in its traits and a play cost of 5 or less among them without paying the cost. Trash the rest.",
                "【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「D-ブリガード」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場できる。残りは破棄する。",
                "【進化時】從我方卡組最上面翻開3張卡片。其中1張擁有「D-旅團」特徵登場消耗值5以下的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。",
                "【进化时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“D-旅团”特征且登场费用不高于5的数码宝贝卡牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your Digimon with [D-Brigade] in its traits attacks, reveal the top 2 cards of your deck. You may play 1 [Commandramon] among them without paying the cost. Trash the rest.",
                "【自分のターン】［ターンに1回］特徴に「D-ブリガード」を持つ自分のデジモンがアタックしたとき、自分のデッキの上から2枚オープンする。その中の「コマンドラモン」1枚をコストを支払わずに登場できる。残りは破棄する。",
                "【我方回合】［每回合1次］我方擁有「D-旅團」特徵的數碼寶貝攻擊時，從我方卡組最上面翻開2張卡片。其中1張「突擊龍獸」不需耗費消耗值即可登場。廢除其餘卡片。",
                "【我方的回合】[每回合1次]当我方拥有“D-旅团”特征的数码宝贝进行攻击时，翻开我方卡组最上方的2张卡牌。可以不支付费用登场其中的1张“突击龙兽”。剩余的卡牌丢弃。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenYouAttack,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                run: |ctx| inherited_when_brigade_attacks(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    // A ≤5-cost [D-Brigade] Digimon (the reveal-and-play target).
    static BRIG5: CardDef = CardDef {
        number: "T-BRIG5",
        name: "Brig5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static COMMAND: CardDef = CardDef {
        number: "T-CMD",
        name: "コマンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: reveal 3, play the ≤5-cost [D-Brigade] card free, trash the other 2.
    #[test]
    fn when_digivolving_plays_brigade_free_rest_to_trash() {
        let reg = Registry::new(vec![&CARD, &BASE4, &BRIG5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B4"], false)); // digivolve base
        g.players[0].hand = vec!["EX3-051".into()];
        // §8-1-3 digivolve draw pops the top (tail) FIRST, then the box reveals T-BRIG5, T-FILL, T-FILL.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-BRIG5".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "the public cards no longer occupy Deck"
                    );
                    assert!(
                        e.game().players[0].trash.is_empty(),
                        "rest waits for the play choice"
                    );
                    assert_eq!(
                        options,
                        vec!["T-BRIG5".to_string()],
                        "only the ≤5 [D-Brigade] Digimon is offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let played = e
            .events()
            .iter()
            .position(|event| {
                matches!(event,
                    ClientEvent::Played { card, .. }
                        if card.card.as_deref().is_some_and(|c| c == "T-BRIG5" || c == "T-CMD")
                )
            })
            .expect("revealed card played");
        let rest = e
            .events()
            .iter()
            .position(|event| {
                matches!(
                    event,
                    ClientEvent::Moved {
                        from: Zone::DeckTop,
                        to: Zone::Trash,
                        ..
                    }
                )
            })
            .expect("held remainder trashed");
        assert!(
            played < rest,
            "play completes before the remaining cards are trashed"
        );
        let c = e.committed();
        // Cost 3 digivolve only (the play is free): memory 8 → 5.
        assert_eq!(
            crate::memory_from(c, 0),
            5,
            "digivolve cost 3, the played card was free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-BRIG5")),
            "the revealed [D-Brigade] card was played"
        );
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|t| t.as_str() == "T-FILL")
                .count(),
            2,
            "the 2 unplayed reveals were trashed"
        );
    }

    // Inherited [Your Turn][OPT]: when a [D-Brigade] Digimon attacks, reveal 2, play the revealed
    // [Commandramon] free, trash the rest (Q3419: unplayed Commandramon is trashed).
    #[test]
    fn inherited_plays_commandramon_on_brigade_attack() {
        let reg = Registry::new(vec![&CARD, &BASE4, &COMMAND, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        // Attacker: BASE4 (a [D-Brigade] Digimon) over EX3-051's inherited box, unsuspended.
        g.players[0]
            .battle
            .push(inst(1, &["EX3-051", "T-B4"], false));
        // A suspended opponent Digimon as a legal §11-2-7-1 target.
        g.players[1].battle.push(inst(9, &["T-FILL"], true));
        // Reveal top 2 = T-CMD(o0), T-FILL(o1).
        g.players[0].deck = vec!["T-FILL".into(), "T-CMD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "the public cards no longer occupy Deck"
                    );
                    assert!(
                        e.game().players[0].trash.is_empty(),
                        "rest waits for the play choice"
                    );
                    assert_eq!(
                        options,
                        vec!["T-CMD".to_string()],
                        "only [Commandramon] is offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let played = e
            .events()
            .iter()
            .position(|event| {
                matches!(event,
                    ClientEvent::Played { card, .. }
                        if card.card.as_deref().is_some_and(|c| c == "T-BRIG5" || c == "T-CMD")
                )
            })
            .expect("revealed card played");
        let rest = e
            .events()
            .iter()
            .position(|event| {
                matches!(
                    event,
                    ClientEvent::Moved {
                        from: Zone::DeckTop,
                        to: Zone::Trash,
                        ..
                    }
                )
            })
            .expect("held remainder trashed");
        assert!(
            played < rest,
            "play completes before the remaining cards are trashed"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-CMD")),
            "the revealed [Commandramon] was played for free"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the unplayed reveal was trashed"
        );
    }
    #[test]
    fn inherited_decline_trashes_commandramon_and_rest() {
        let reg = Registry::new(vec![&CARD, &BASE4, &COMMAND, &FILL]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &[CARD.number, BASE4.number], false));
        g.players[1].battle.push(inst(9, &[FILL.number], true));
        g.players[0].deck = vec![FILL.number.into(), COMMAND.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(9)
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseCards { min: 0, max: 1, .. }
        ));
        assert!(e.game().players[0].deck.is_empty());
        let mut e = Engine::restore(e.snapshot(), &reg);
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].trash,
            [COMMAND.number, FILL.number]
        );
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert_eq!(e.committed().memory, 3);
    }

    #[test]
    fn owned_play_holds_remainder_through_would_and_parks_on_play() {
        static DRAWING_COMMAND: CardDef = CardDef {
            number: "T-DRAW-CMD",
            name: "コマンドラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::D_BRIGADE],
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !ctx.activation_gate(&COMMAND_PLAY_GATE)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static WATCHER: CardDef = CardDef {
            number: "T-WOULD-WATCH",
            name: "Would observer",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !matches!(ctx.event.single_play(), Some((_, card)) if card == "T-DRAW-CMD")
                        {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        if !ctx.activation_gate(&DIGI_PLAY_GATE)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::Draw {
                                player: ctx.controller,
                                n: 1,
                            }],
                            |ctx, _| {
                                Ok(crate::OutcomeData::Sequence(vec![
                                    crate::OpData::GainMemory {
                                        player: ctx.controller,
                                        delta: 1,
                                    },
                                ]))
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE4, &DRAWING_COMMAND, &FILL, &WATCHER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &[CARD.number, BASE4.number], false));
        g.players[0].battle.push(inst(2, &[WATCHER.number], false));
        g.players[1].battle.push(inst(9, &[FILL.number], true));
        g.players[0].deck = vec![
            FILL.number.into(),
            FILL.number.into(),
            FILL.number.into(),
            DRAWING_COMMAND.number.into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut saw_would = false;
        let mut saw_on_play = false;
        for _ in 0..25 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap().clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, [DRAWING_COMMAND.number]);
                    assert_eq!(e.game().players[0].deck.len(), 2);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::YesNo if d.prompt.source.as_deref() == Some(WATCHER.number) => {
                    saw_would = true;
                    assert_eq!(e.game().players[0].deck.len(), 2);
                    assert!(e.game().players[0].hand.is_empty());
                    assert!(e.game().players[0].trash.is_empty());
                    assert_eq!(e.game().players[0].battle.len(), 2);
                    let before = e.game().clone();
                    assert_eq!(
                        e.answer_choice(Answer::Iids(vec![999])),
                        StepResult::AwaitDecision
                    );
                    assert!(e.game().board_equals(&before));
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::YesNo
                    if d.prompt.source.as_deref() == Some(DRAWING_COMMAND.number) =>
                {
                    saw_on_play = true;
                    assert!(saw_would);
                    assert_eq!(
                        e.game().players[0].trash,
                        [FILL.number],
                        "the parent routed its rest before OnPlay activated"
                    );
                    assert_eq!(e.game().players[0].hand, [FILL.number]);
                    assert_eq!(e.game().players[0].deck.len(), 1);
                    assert_eq!(e.game().memory, 4, "the complete Would outcome ran");
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => panic!("unexpected decision: {d:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_would && saw_on_play);
        assert_eq!(e.committed().players[0].hand, [FILL.number, FILL.number]);
        assert_eq!(e.committed().players[0].trash, [FILL.number]);
        assert_eq!(e.committed().players[0].battle.len(), 3);
        assert_eq!(e.committed().memory, 4);
    }

    #[test]
    fn refused_revealed_play_still_trashes_the_selected_card() {
        let reg = Registry::new(vec![&CARD, &BASE4, &COMMAND, &FILL]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.cant_play_digimon_by_effect = Some(0);
        g.players[0]
            .battle
            .push(inst(1, &[CARD.number, BASE4.number], false));
        g.players[1].battle.push(inst(9, &[FILL.number], true));
        g.players[0].deck = vec![FILL.number.into(), COMMAND.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(9)
            }),
            StepResult::AwaitDecision
        );
        assert!(e.game().players[0].deck.is_empty());
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].trash,
            [COMMAND.number, FILL.number]
        );
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert!(e.committed().players[0].hand.is_empty());
    }
}
