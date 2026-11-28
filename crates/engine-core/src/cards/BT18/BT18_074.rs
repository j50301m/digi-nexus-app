//! BT18-074 AncientWisemon（エンシェントワイズモン） — Digimon / Black / Lv.6 / DP 12000 / play cost 12 / Mega / Virus /
//!   [Ancient Mutant]·[Ten Warriors].
//! Digivolve: Black Lv.5: Cost 4.
//! Effect: [On Play] [When Digivolving] You may reveal the top 3 cards of your deck. Play 1 black card
//!           with a play cost of 7 or less among them without paying the cost. Trash the rest.
//!         [All Turns] When this Digimon would leave the battle area, from this Digimon's digivolution
//!           cards, you may return to the hand or play without paying the cost 1 level 4 or lower black
//!           Digimon card.
//! Inherited: (none)
//! Security: (none)
//! Special Play Condition: DigiXros -2: [Mercurymon]×[Sephirothmon]
//! Q&A: Q3018 — the [On Play] play can play a BLACK card with play cost 7 or less — both Digimon AND
//!   Tamer cards qualify (so the candidate filter is "black + cost ≤ 7", any card type).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_074::LEAVE_GATE;
use crate::decision::prompt::catalog::bt18_074::LEAVE_MODE;
use crate::decision::prompt::catalog::bt18_074::MODE_PLAY_FREE;
use crate::decision::prompt::catalog::bt18_074::MODE_RETURN_TO_HAND;
use crate::decision::prompt::catalog::bt18_074::PLAY_PICK;
use crate::decision::prompt::catalog::bt18_074::REVEAL_GATE;

/// "a black card with a play cost of 7 or less" (Q3018: any card type — Digimon OR Tamer).
fn black_cost_le7(d: &impl CardFacts) -> bool {
    d.printed_colors().contains(&Color::Black) && d.is_play_cost_at_most(7)
}

/// "a level 4 or lower black Digimon card" (a digivolution-card def).
fn le4_black_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.printed_colors().contains(&Color::Black) && d.is_level_at_most(4)
}

fn play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "You may reveal the top 3 cards of your deck." — a top-level optional gate.
    if ctx.game.deck_len(p) == 0 {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&REVEAL_GATE, |_ctx| {
        Ok(Outcome::reveal(
            p,
            3,
            RevealRemainder::Trash,
            |ctx, batch| {
                let reveal = ctx.revealed(&batch.clone());
                let chosen = ctx.for_play(
                    ctx.controller,
                    CardZone::Deck,
                    pick_cards_from_revealed_where(ctx, &reveal, black_cost_le7, 1, 1, &PLAY_PICK),
                )?;
                let mut ops = Vec::new();
                if let Some(&offset) = chosen.first() {
                    ops.push(Op::PlayRevealedCard {
                        batch: batch.clone(),
                        offset,
                        trigger_on_play: true,
                        enters_suspended: false,
                    });
                }
                ops.push(Op::TrashRevealed { batch });
                Ok(Outcome::Sequence(ops))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn would_leave_self(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let mut idxs: Vec<usize> = Vec::new();

    for (pos, d) in inst.under_cards(ctx.registry) {
        if le4_black_digimon(&d) {
            idxs.push(pos);
        }
    }
    if idxs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LEAVE_GATE, |ctx| {
        let locations: Vec<_> = idxs
            .iter()
            .map(|&position| (me.clone(), position))
            .collect();
        let Some((selected, mode)) = ctx.for_play_role(
            ctx.controller,
            CardZone::Under,
            1,
            ctx.choose_under_action_prompt(
                &locations,
                &[&MODE_RETURN_TO_HAND, &MODE_PLAY_FREE],
                &LEAVE_MODE,
            ),
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        if mode == 0 {
            Ok(Outcome::Sequence(vec![Op::ReturnDigivolutionCardToHand {
                card: selected,
                to_deck_bottom: false,
            }]))
        } else {
            Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
                card: selected,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            }]))
        }
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-074",
    name: "エンシェントワイズモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::ANCIENT_MUTANT,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["メルキューレモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["セフィロトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may reveal the top 3 cards of your deck. Play 1 black card with a play cost of 7 or less among them without paying the cost. Trash the rest.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンできる。その中の黒の登場コスト7以下のカード1枚をコストを支払わずに登場させる。残りは破棄する。",
                "【登場時】【進化時】可以從我方卡組最上面翻開3張卡片。其中1張黑色登場消耗值7以下的卡片不需耗費消耗值即可登場。廢除其餘卡片。",
                "【登场时】【进化时】可以翻开我方卡组最上方的3张卡牌。不支付费用登场其中1张登场费用不高于7的黑色卡牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, from this Digimon's digivolution cards, you may return to the hand or play without paying the cost 1 level 4 or lower black Digimon card.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、黒のLv.4以下のデジモンカード1枚を手札に戻すか、コストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，將1張黑色Lv.4以下的數碼寶貝卡放回手牌，或該張數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张等级不高于Lv.4的黑色数码宝贝卡牌。",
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
                run: |ctx| play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A black ≤7-cost card to play from the revealed top.
    static BLACK_PLAY: CardDef = CardDef {
        number: "T-BP",
        name: "BlackPlaymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static NONBLACK: CardDef = CardDef {
        number: "T-NB",
        name: "NonBlackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A ≤Lv4 black Digimon under-card for the WouldLeave return/play test.
    static BLACK4: CardDef = CardDef {
        number: "T-B4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: reveal top 3, play the black ≤7-cost card free, trash the rest.
    #[test]
    fn digivolving_reveals_plays_black_and_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &SRC5, &BLACK_PLAY, &NONBLACK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"])); // Lv.5 black source
        g.players[0].hand = vec!["BT18-074".into()];
        // deck top→bottom (offset 0 = tail): the §8-1-3 draw takes the very top first, so place a spare
        // on top, then the 3 revealed (NONBLACK, BLACK_PLAY, NONBLACK).
        g.players[0].deck = vec![
            "T-NB".into(), // bottom
            "T-NB".into(), // revealed offset 2
            "T-BP".into(), // revealed offset 1 (the black ≤7 card)
            "T-NB".into(), // revealed offset 0
            "T-NB".into(), // §8-1-3 digivolve draw takes this (the very top)
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the only black candidate
                // Use the default pending order, retaining each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BP")),
            "the black ≤7-cost card was played for free"
        );
        // the other 2 revealed (NONBLACK) were trashed.
        assert!(
            c.players[0].trash.iter().filter(|x| *x == "T-NB").count() >= 2,
            "the rest were trashed"
        );
    }

    // effect[0] [On Play]: same body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_reveals_plays_black_and_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &BLACK_PLAY, &NONBLACK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-074".into()];
        // deck top→bottom (offset 0 = tail, no digivolve draw this time — a direct hand play).
        g.players[0].deck = vec![
            "T-NB".into(), // bottom / revealed offset 2
            "T-BP".into(), // revealed offset 1 (the black ≤7 card)
            "T-NB".into(), // revealed offset 0 (the very top)
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, .. } => {
                    assert_eq!(min, 1, "accepting reveal requires the available play");
                    assert!(
                        e.events()
                            .iter()
                            .any(|event| matches!(event, ClientEvent::Revealed { .. }))
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                // Use the default pending order, retaining each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BP")),
            "the black ≤7-cost card was played for free by [On Play]"
        );
        assert!(
            c.players[0].trash.iter().filter(|x| *x == "T-NB").count() >= 2,
            "the rest were trashed"
        );
    }

    // [All Turns] WouldLeaveSelf: on deletion, PLAY a ≤Lv4 black dv-card free.
    #[test]
    fn would_leave_plays_black_under_card() {
        let reg = Registry::new(vec![&CARD, &BLACK4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B4", "BT18-074"])); // a black ≤Lv4 dv-card under it
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } => {
                    let index = groups[1].eligible[0];
                    assert_eq!(locations[index].as_ref().unwrap().iid, 1);
                    assert_eq!(locations[index].as_ref().unwrap().position, Some(0));
                    e.answer_choice(Answer::Indices(vec![index]))
                }
                // Use the default pending order, retaining each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "AncientWisemon left (deleted)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B4")),
            "the black dv-card was played as a new Digimon on leave"
        );
    }

    // [All Turns] WouldLeaveSelf: RETURN the ≤Lv4 black dv-card to the hand instead.
    #[test]
    fn would_leave_returns_black_under_card_to_hand() {
        let reg = Registry::new(vec![&CARD, &BLACK4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B4", "BT18-074"]));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } => {
                    let index = groups[0].eligible[0];
                    assert_eq!(locations[index].as_ref().unwrap().iid, 1);
                    assert_eq!(locations[index].as_ref().unwrap().position, Some(0));
                    e.answer_choice(Answer::Indices(vec![index]))
                }
                // Use the default pending order, retaining each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-B4"),
            "the black dv-card was returned to the hand"
        );
    }
    #[test]
    fn decline_reveal_keeps_deck_private_and_unmoved() {
        let reg = Registry::new(vec![&CARD, &BLACK_PLAY, &NONBLACK]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 10;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![
            NONBLACK.number.into(),
            BLACK_PLAY.number.into(),
            NONBLACK.number.into(),
        ];
        g.ensure_card_ids();
        let before = g.players[0].deck.clone();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.game().players[0].deck, before);
        assert!(e.game().players[0].trash.is_empty());
        assert!(
            !e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::Revealed { .. }))
        );
    }
}
