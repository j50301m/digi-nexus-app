//! BT23-006 Huckmon（ハックモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / Rookie / Data /
//!   [Mini Dragon]/[CS].
//! Digivolve: Red Lv.2: Cost 0. [Special Digivolution Condition] [Digivolve] Lv.2 w/[CS] trait:
//!   Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Huckmon] or [Sistermon] in
//!     its name and 1 card with the [Royal Knight] trait among them to the hand. Return the rest
//!     to the bottom of the deck.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When any of your white Digimon are played, gain 1 memory.
//! Security: (none)
//!
//! - digivolve: the printed Red Lv.2 cost-0 line PLUS the special "Lv.2 w/[CS] trait: Cost 0" line.
//!
//! References: §2-3-1-3.

use crate::card_query::catalog::bt23_006 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt23_006::GROUP_NAMED;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt23_006::GROUP_ROYAL_KNIGHT;

use crate::decision::prompt::catalog::bt23_006::ADD_NAMED;
use crate::decision::prompt::catalog::bt23_006::ADD_ROYAL_KNIGHT;

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // ONE window: group A "1 card with [Huckmon] or [Sistermon] in its name"
            // (name-contains, any card type), group B "1 card with the [Royal Knight] trait" — "two
            // distinct cards" is the window's unconditional cross-role exclusion.
            let named_offsets = revealed_offsets_where(&reveal, |d| {
                d.matches_name(&query::NAME_CONTAINS_HUCKMON)
                    || d.matches_name(&query::NAME_CONTAINS_2)
            });
            let rk_offsets = revealed_offsets_where(&reveal, |d| {
                crate::card_query::catalog::bt23_006::TRAIT_EXACT_1.matches(&d)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_NAMED.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_NAMED.clone()),
                            eligible: named_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_ROYAL_KNIGHT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ROYAL_KNIGHT.clone()),
                            eligible: rk_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Inherited `[Your Turn][OPT]`: one of YOUR white Digimon was played → gain 1 memory.
fn when_white_played_gain_memory_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts {
            facts: Some(facts), ..
        } = play.receipt()
        else {
            return false;
        };
        ctx.game.turn() == ctx.controller
            && facts.owner == ctx.controller
            && facts.is_digimon
            && facts.colors.contains(&Color::White)
    })
}

fn when_white_played_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-006",
    name: "ハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[CS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MINI_DRAGON, crate::TypeTrait::CS],
    effect_texts: &[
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
                "[Your Turn] [Once Per Turn] When any of your white Digimon are played, gain 1 memory.",
                "【自分のターン】[ターンに1回]白の自分のデジモンが登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方白色數碼寶貝登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的白色数码宝贝登场时，内存值+1。",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Huckmon] or [Sistermon] in its name and 1 card with the [Royal Knight] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「ハックモン」/「シスタモン」を含むカード1枚と特徴に「ロイヤルナイツ」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「哈克獸」/「修女獸」的卡片和1張擁有「皇家騎士」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“哈克兽”/“修女兽”的卡牌和1张拥有“皇家骑士”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| on_play_reveal(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    when_white_played_gain_memory_trigger,
                )),
                run: |ctx| when_white_played_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SISTER: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン ブラン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RK: CardDef = CardDef {
        number: "T-RK",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WHITE: CardDef = CardDef {
        number: "T-WHT",
        name: "Whitemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal top 3 — one [Sistermon]-named + one [Royal Knight] to hand, rest bottom.
    #[test]
    fn on_play_adds_named_and_royal_knight() {
        let reg = Registry::new(vec![&CARD, &SISTER, &RK, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT23-006".into()];
        // deck tail = top: reveal window (top→down) = SIS, RK, FILL.
        g.players[0].deck = vec!["T-FILL".into(), "T-RK".into(), "T-SIS".into()];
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SIS"),
            "added the [Sistermon]-named card"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RK"),
            "added the [Royal Knight]"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the rest went to the bottom"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the lone non-match at the bottom"
        );
    }

    // Inherited [Your Turn][OPT]: playing a WHITE Digimon gains 1 memory; a non-white play doesn't.
    #[test]
    fn inherited_gains_memory_on_white_play() {
        let run = |card: &'static str| -> i32 {
            let reg = Registry::new(vec![&CARD, &CARRIER, &WHITE, &FILL]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT23-006", "T-CAR"])); // Huckmon buried
            g.players[0].hand = vec![card.into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                if let Some(DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                }) = e.decision().map(|d| &d.kind)
                {
                    let order = constraints
                        .complete_order(selected, selected)
                        .expect("valid default order");
                    r = e.answer_choice(Answer::Indices(order));
                    continue;
                }

                guard += 1;
                r = e.answer_choice(Answer::Bool(true));
            }
            e.committed().memory
        };
        assert_eq!(run("T-WHT"), 6, "white Digimon played (cost 0) → +1 memory");
        // FILL costs 3: 5 − 3 = 2, and no memory gain.
        assert_eq!(run("T-FILL"), 2, "a non-white play does not gain memory");
    }

    // "white DIGIMON" — a white TAMER play must NOT trigger the inherited memory gain. The
    // handler needs no card-type gate because `Event::AnyPlayed` is Digimon-gated at the emit
    // sites (a Tamer broadcasts `TamerPlayed`); this test LOCKS that engine invariant for the
    // card (pass-2 triage: the reported P2 was a false positive, kept as a documentation test).
    #[test]
    fn inherited_ignores_a_white_tamer_play() {
        static WHITE_TAMER: CardDef = CardDef {
            number: "T-WTAM",
            name: "Whitetamermon",
            card_type: CardType::Tamer,
            colors: &[Color::White],
            play_cost: CardNumber::new(0),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &WHITE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-006", "T-CAR"])); // Huckmon buried
        g.players[0].hand = vec!["T-WTAM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().memory,
            5,
            "a white TAMER play gains no memory (cost 0)"
        );
    }
    fn resolve_after_restore(engine: &mut Engine<'_>, mut result: StepResult) {
        for _ in 0..60 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::ChooseDigimon { options, min, .. } => Answer::Iids(
                    options
                        .iter()
                        .take(usize::from((*min).max(1)))
                        .copied()
                        .collect(),
                ),
                DecisionKind::ChooseCards { min, .. } => {
                    Answer::Indices((0..usize::from((*min).max(1))).collect())
                }
                DecisionKind::ChooseNumber { max, .. } => Answer::Number(*max),
                kind => panic!("unexpected decision: {kind:?}"),
            };
            let wire = serde_json::to_string(&engine.snapshot()).unwrap();
            *engine = Engine::restore(serde_json::from_str(&wire).unwrap(), engine.registry());
            result = engine.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
    }

    #[test]
    fn zero_dp_white_sistermon_play_still_gains_inherited_memory() {
        let reg = card_registry();
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn = 1;
        game.turn_count = 2;
        game.memory = -1;
        game.next_iid = 100;
        game.players[1]
            .battle
            .push(Instance::new(9, vec!["BT2-111".into()]));
        game.players[1].hand = vec!["EX4-074".into()];
        game.players[1].deck = vec!["BT16-051".into(); 6];
        game.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into(), "BT6-015".into()]));
        game.players[0].hand = vec!["BT6-082".into()];
        game.players[0].deck = vec!["BT16-051".into(); 6];
        let mut engine = Engine::new(game, &reg);
        let step = engine.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 9,
        });
        resolve_after_restore(&mut engine, step);
        assert_eq!(engine.committed().turn, 0);
        assert_eq!(engine.committed().memory, 4);
        let cost = reg.get("BT6-082").unwrap().play_cost.test_value();
        let step = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
        resolve_after_restore(&mut engine, step);
        let played_iid = engine
            .events()
            .iter()
            .find_map(|event| match event {
                ClientEvent::Played { card, .. } if card.card.as_deref() == Some("BT6-082") => {
                    card.iid
                }
                _ => None,
            })
            .expect("the triggering Digimon was played");
        let deleted_at = engine.events().iter().position(|event| matches!(event,
            ClientEvent::Deleted { card, cause: Cause::DpZero, .. } if card.iid == Some(played_iid)
        )).expect("the triggering Digimon was deleted by the DP rule check");
        let activated_at = engine.events().iter().position(|event| matches!(event,
            ClientEvent::EffectActivated { source, inherited_from, .. } if source.iid == Some(1) && inherited_from.as_ref().is_some_and(|card| card.card.as_deref() == Some(CARD.number))
        )).expect("the observer's effect activated");
        assert!(
            deleted_at < activated_at,
            "the triggering Digimon must leave before the observer's effect activates"
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card == "BT6-082")
        );
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|card| card.iid == 1),
            "the inherited carrier survives the aura"
        );
        assert_eq!(engine.committed().memory, 4 - cost + 1);
    }
}
