//! EX5-045 Chuumon（チューモン） — Digimon / Black·Yellow / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Beast].
//! Digivolve: Black·Yellow Lv.2: Cost 1 (§4-24 dump row `["black","yellow"]` = TWO single-colour OR
//!   lines).
//! [Effect]
//!   [On Play] If it's your opponent's turn, reveal the top 3 cards of your deck. You may play 1
//!     Digimon card with [Sukamon] in its name among them without paying the cost. Trash the rest.
//! [Inherited]
//!   [On Deletion] If this Digimon had [Sukamon] or [Etemon] in its name, you may play 1 [Chuumon]
//!     from your trash suspended without paying the cost.
//! [Security] (none)
//!
//! - effect[0] `[On Play]`: gated on "it's your opponent's turn" (`game.turn() != controller`; a
//!   Digimon can be played on the opponent's turn by an effect). Once gated, the reveal of the top 3
//!   is MANDATORY (not "you may reveal"); "You may play 1 [Sukamon]-name Digimon among them" is the
//!   optional play is a 0-or-1 labeled pick; all held cards then go directly to trash.

use crate::card_query::catalog::ex5_045 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_045::ONDEL_PLAY_GATE;
use crate::decision::prompt::catalog::ex5_045::ONDEL_PLAY_PICK;
use crate::decision::prompt::catalog::ex5_045::PLAY_SUKAMON;

/// "a Digimon card with [Sukamon] in its name" (alias-aware).
fn sukamon_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.matches_name(&query::PRINTED_1)
}
/// `[On Play]`: if it's the opponent's turn, reveal the top 3, optionally play 1 revealed
/// [Sukamon]-name Digimon for free, and trash the rest.
fn on_play(ctx: &Ctx) -> RunResult {
    // "If it's your opponent's turn" — a Digimon can be played on the opponent's turn by an effect.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let selected = ctx.for_play(
                ctx.controller,
                CardZone::Deck,
                pick_cards_from_revealed_where(
                    ctx,
                    &ctx.revealed(&batch.clone()),
                    sukamon_digimon,
                    0,
                    1,
                    &PLAY_SUKAMON,
                ),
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

/// Inherited `[On Deletion]`: if the deleted carrier's name had [Sukamon]/[Etemon], optionally play
/// 1 [Chuumon] from the owner's trash suspended for free.
fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    if !ctx.acting_card_facts().is_some_and(|facts| {
        facts.matches_name(&query::PRINTED_1) || facts.matches_name(&query::NAME_CONTAINS_ETEMON)
    }) {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_2.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&ONDEL_PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((index, _)) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &ONDEL_PLAY_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: true,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-045",
    name: "チューモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed "Black·Yellow Lv.2 cost 1" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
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
                "[On Play] If it's your opponent's turn, reveal the top 3 cards of your deck. You may play 1 Digimon card with [Sukamon] in its name among them without paying the cost. Trash the rest.",
                "【登場時】相手のターンなら、自分のデッキの上から3枚オープンする。その中の名称に「スカモン」を含むデジモンカード1枚をコストを支払わずに登場できる。残りは破棄する。",
                "【登場時】若是對方回合，從我方卡組最上面翻開3張卡片。其中1張名稱包含「大便獸」的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。",
                "【登场时】若是对方的回合，则翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张名称中包含“大便兽”的数码宝贝卡牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If this Digimon had [Sukamon] or [Etemon] in its name, you may play 1 [Chuumon] from your trash suspended without paying the cost.",
                "【消滅時】このデジモンが名称に「スカモン」/「エテモン」を含んでいたなら、自分のトラッシュから、「チューモン」1枚をコストを支払わずにレスト状態で登場できる。",
                "【消滅時】若此數碼寶貝名稱包含「大便獸」/「悟空獸」，從我方廢卡區中，1張「老鼠獸」不需耗費消耗值即可以休息狀態登場。",
                "【消灭时】若此数码宝贝的名称中包含“大便兽”/“猿猴兽”，则可以从我方的废弃区中，不支付费用以休息状态登场1张“吱吱兽”。",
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
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SUKAMON: CardDef = CardDef {
        number: "T-SUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p0 helper that, at the start of the OPPONENT's main phase (i.e. on p1's turn), plays Chuumon
    // from p0's hand by an effect — the realistic way Chuumon's [On Play] fires on the opponent's
    // turn (a hand play is turn-gated by the engine, so it can't be forced off-turn directly).
    fn helper_play_chuumon(ctx: &Ctx) -> RunResult {
        let p = ctx.controller;
        let Some(idx) = ctx.game.own_hand().iter().position(|c| c == "EX5-045") else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index: idx,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
        ]))
    }
    static HELPER: CardDef = CardDef {
        number: "T-HELP",
        name: "Helpermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::StartOfOpponentMainPhase,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| helper_play_chuumon(ctx),
            },
        )],
        ..CardDef::EMPTY
    };
    // A carrier top whose name had [Sukamon] (for the inherited [On Deletion] gate).
    static SUKA_TOP: CardDef = CardDef {
        number: "T-KINGSUKA",
        name: "スカモン大王",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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

    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "just the two §4-24 lines, no special line"
        );
    }

    // [On Play] on the OPPONENT's turn: Chuumon played by an effect at the start of p1's main phase
    // reveals 3, plays the [Sukamon] free, trashes the rest.
    #[test]
    fn on_play_opp_turn_plays_sukamon_and_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &HELPER, &SUKAMON, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn (p0 is the Chuumon controller — the opponent's turn from p0's POV)
        g.phase = Phase::Breeding; // advancing lands on Main → emits StartOfOpponentMainPhase for p0
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HELP"])); // the p0 helper
        g.players[0].hand = vec!["EX5-045".into()];
        // top 3 = SUKAMON(o0), FILL(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-SUKA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play the Sukamon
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SUKA")),
            "the [Sukamon] was played free"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count(),
            2,
            "the 2 fillers trashed"
        );
    }

    // [On Play] on YOUR OWN turn: the "if it's your opponent's turn" gate fails → no reveal.
    #[test]
    fn on_play_own_turn_does_nothing() {
        let reg = Registry::new(vec![&CARD, &SUKAMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0; // controller's OWN turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-045".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-SUKA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
        let c = e.committed();
        assert!(
            c.players[0].trash.is_empty(),
            "own turn → gate fails → no reveal/trash"
        );
        assert_eq!(c.players[0].deck.len(), 3, "deck untouched");
    }

    // Inherited [On Deletion]: a deleted KingSukamon carrying Chuumon plays a [Chuumon] from trash
    // suspended for free.
    #[test]
    fn inherited_plays_chuumon_suspended_when_had_sukamon_name() {
        let reg = Registry::new(vec![&CARD, &SUKA_TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        // iid 1: KingSukamon top over a buried Chuumon (inherited box live), name had "Sukamon".
        g.players[0]
            .battle
            .push(inst(1, &["EX5-045", "T-KINGSUKA"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].trash = vec!["EX5-045".into()]; // a Chuumon in trash to replay
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid != 2 && i.stack() == vec!["EX5-045".to_string()])
            .expect("a Chuumon was played from trash");
        assert!(played.suspended, "the [Chuumon] entered suspended");
    }
}
