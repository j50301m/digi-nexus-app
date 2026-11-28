//! BT14-064 Cargodramon（カーゴドラモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / digivolve Black 3 from Lv.4
//! Traits: Machine / D-Brigade / DigiPolice · Form Ultimate · Attribute Virus
//! [Effect]
//!   [On Play][When Digivolving] Reveal the top 3 cards of your deck. You may play 1 card with the
//!     [D-Brigade] or [DigiPolice] trait and a play cost of 4 or less among them without paying the
//!     cost. Trash the rest.
//! [Inherited]
//!   [All Turns][Once Per Turn] When one of your other Digimon is deleted, reveal the top 3 cards of
//!     your deck. You may play 1 [Commandramon] among them without paying the cost. Trash the rest.
//! [Security] (none)
//! Q&A: Q2436 — a revealed [D-Brigade]/[DigiPolice] Tamer with play cost ≤4 CAN be played (the play
//!   accepts any card type with the trait).
//!
//! - effect[0]/[1] `[On Play]` + `[When Digivolving]` (same `run`): reveal 3, may play 1
//!   [D-Brigade]/[DigiPolice] cost-≤4 card directly from the public batch, then trash the rest.
//!   The optional play remains a labeled question after the actual reveal.

use crate::card_query::catalog::bt14_064 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_064::PLAY_COMMANDRAMON_GATE;
use crate::decision::prompt::catalog::bt14_064::PLAY_GATE;

/// "a card with the [D-Brigade] or [DigiPolice] trait and a play cost of 4 or less" (any card type).
fn d_brigade_or_digipolice_le4(d: &impl CardTraits) -> bool {
    (crate::card_query::catalog::bt14_064::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt14_064::TRAIT_EXACT_2.matches(&d))
        && d.is_play_cost_at_most(4)
}

/// "a [Commandramon]" — name CONTAINS [Commandramon] (alias-aware, so Hi-Commandramon's
/// `also_named` "コマンドラモン" qualifies too — Q2429).
fn is_commandramon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

/// Reveal top 3, offer the optional labeled play of 1 card matching `accept` free, the rest → trash.
fn reveal_play_one_trash_rest(
    ctx: &Ctx,
    accept: fn(&RevealedCard) -> bool,
    gate: &'static PromptRef,
) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        move |ctx, batch| route_play_one(ctx, batch, accept, gate),
    ))
}

fn route_play_one(
    ctx: &Ctx,
    batch: RevealBatch,
    accept: fn(&RevealedCard) -> bool,
    gate: &'static PromptRef,
) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let eligible = revealed_positions_where(&reveal, accept);
    // optional "you may play 1" — labeled yes/no gate first, then the mandatory pick on yes. The
    // GATE carries the reveal too: it is the answer that spends the effect, so asking
    // it before the player has seen what came up makes the whole decision blind.
    let play_offset = if eligible.is_empty() {
        None
    } else {
        ctx.for_play(
            ctx.controller,
            CardZone::Deck,
            pick_cards_from_revealed_where(ctx, &reveal, accept, 0, 1, gate),
        )?
        .first()
        .copied()
    };
    let mut ops = Vec::new();
    if let Some(offset) = play_offset {
        ops.push(Op::PlayRevealedCard {
            batch: batch.clone(),
            offset,
            trigger_on_play: true,
            enters_suspended: false,
        });
    }
    ops.push(Op::TrashRevealed { batch });
    Ok(Outcome::Sequence(ops))
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    reveal_play_one_trash_rest(ctx, d_brigade_or_digipolice_le4, &PLAY_GATE)
}

fn inherited_on_other_deleted(ctx: &Ctx) -> RunResult {
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    reveal_play_one_trash_rest(ctx, is_commandramon, &PLAY_COMMANDRAMON_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT14-064",
    name: "カーゴドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[
        crate::TypeTrait::MACHINE,
        crate::TypeTrait::D_BRIGADE,
        crate::TypeTrait::DIGIPOLICE,
    ],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Reveal the top 3 cards of your deck. You may play 1 card with the [D-Brigade] or [DigiPolice] trait and a play cost of 4 or less among them without paying the cost. Trash the rest.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「D-ブリガード」/「デジ対」を持つ登場コスト4以下のカード1枚をコストを支払わずに登場できる。残りは破棄する。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。其中1張擁有「D-旅團」/「數對」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。廢除其餘卡片。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“D-旅团”/“数码部队”特征且登场费用不高于4的卡牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When one of your other Digimon is deleted, reveal the top 3 cards of your deck. You may play 1 [Commandramon] among them without paying the cost. Trash the rest.",
                "【お互いのターン】［ターンに1回］他の自分のデジモンが消滅したとき、自分のデッキの上から3枚オープンする。その中の「コマンドラモン」1枚をコストを支払わずに登場できる。残りは破棄する。",
                "【雙方回合】［每回合1次］我方其他數碼寶貝消滅時，從我方卡組最上面翻開3張卡片。其中1張「突擊龍獸」不需耗費消耗值即可登場。廢除其餘卡片。",
                "【双方的回合】[每回合1次]当我方的其它数码宝贝被消灭时，翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中的1张“突击龙兽”。剩余的卡牌丢弃。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_other_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PLAYABLE4: CardDef = CardDef {
        number: "T-P4",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static COMMAND: CardDef = CardDef {
        number: "T-CMD",
        name: "コマンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::D_BRIGADE],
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
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(5),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3, play the cost-4 [D-Brigade] Digimon free, trash the rest.
    #[test]
    fn on_play_plays_brigade_and_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &PLAYABLE4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-064".into()];
        // top 3 = PLAYABLE4 (offset0), FILLER, FILLER.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-P4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play it
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P4")),
            "the [D-Brigade] Digimon was played free"
        );
        assert!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count() >= 2,
            "the rest was trashed"
        );
    }

    // Inherited [All Turns][OPT]: when another own Digimon is deleted, reveal 3, play a [Commandramon] free.
    #[test]
    fn inherited_plays_commandramon_on_other_deleted() {
        let reg = Registry::new(vec![&CARD, &COMMAND, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // Cargodramon buried (the inherited reactor carrier) under a top Digimon.
        g.players[0].battle.push(inst(1, &["BT14-064", "T-FILL"]));
        g.players[0].battle.push(inst(2, &["T-DEL"])); // p0's deleter (deletes iid 5)
        g.players[0].battle.push(inst(5, &["T-FILL"])); // another own Digimon — gets deleted
        // top 3 = COMMAND (offset0), FILLER, FILLER.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-CMD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CMD")),
            "the inherited box played a [Commandramon]"
        );
    }

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: reveal 3, play the cost-4 [D-Brigade] Digimon free, trash the rest.
    #[test]
    fn when_digivolving_plays_brigade_and_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &PLAYABLE4, &FILLER, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT14-064".into()];
        // §8-1-3 pops 1 card off the deck TAIL as the digivolve bonus draw first, so an extra
        // filler sits on top of the reveal-3 set to absorb it.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-P4".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play it
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P4")),
            "the [D-Brigade] Digimon was played free"
        );
        assert!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count() >= 2,
            "the rest was trashed"
        );
    }
}
