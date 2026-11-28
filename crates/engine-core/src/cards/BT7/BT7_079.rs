//! BT7-079 Cherubimon（ケルビモン） — Purple Digimon, Lv.6, DP 12000, play cost 13, Mega, [Cherub], Vaccine.
//! Digivolve: Purple Lv.5: Cost 4.
//! Effect: [When Digivolving] You may play 1 purple Tamer card from your trash without paying its
//!         memory cost. Then, for each Tamer you have in play, delete 1 of your opponent's level 4 or
//!         lower Digimon.
//!         [On Deletion] For each Tamer you have in play, you may play 1 level 3 Digimon card from
//!         your trash without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]` (Q1643): the optional "you may play 1 purple Tamer from trash"
//!   (a labeled yes/no gate → pick) does NOT gate the "Then, …": the delete-for-each-Tamer runs
//!   REGARDLESS of whether a Tamer was played. The Tamer count for the delete is measured when "Then"
//!   resolves, after any actual play, with no assumed extra Tamer. Delete that many opponent
//!   Lv.≤4 Digimon (mandatory,
//!   count-driven `pick_digimons_prompt(min=max=count)`; auto-capped to the available targets).
//! - effect[1] `[On Deletion]` (Q1641-style multi-play): for each Tamer the controller has in play,
//!   ONE optional "you may play 1 Lv.3 Digimon from trash free" — a labeled yes/no gate then pick,
//!   repeated up to the Tamer count (and bounded by the Lv.3 Digimon left in the trash). Each play's
//!   candidate set is the live trash MINUS what earlier plays of this same resolution consumed
//!   (pure-run prediction — ops apply only after the run completes).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_079::DELETE_PICK;
use crate::decision::prompt::catalog::bt7_079::ON_DEL_PICK;
use crate::decision::prompt::catalog::bt7_079::PLAY_TAMER_PICK;

/// "1 purple Tamer card" in the trash.
fn purple_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Purple)
}

/// "1 level 3 Digimon card" in the trash.
fn level3_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(3)
}

/// How many Tamers the controller has in the battle area (§4-3-1 a Tamer is its top card).
fn tamers_in_play(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "You may play 1 purple Tamer from your trash" — labeled gate, then pick (skip if none).
    let tamer_cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(purple_tamer))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !tamer_cands.is_empty() {
        let opts: Vec<CardId> = tamer_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&j) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_TAMER_PICK),
            )?
            .first()
            && let Some((idx, _)) = tamer_cands.get(j)
        {
            ops.push(Op::PlayCardFromZone {
                player: p,
                zone: Zone::Trash,
                index: *idx,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    if ops.is_empty() {
        delete_per_tamer(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| delete_per_tamer(ctx)))
    }
}

fn delete_per_tamer(ctx: &Ctx) -> RunResult {
    // Q1643: count includes the Tamer just played by the preceding instruction.
    let n = tamers_in_play(ctx).min(u8::MAX as usize) as u8;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let targets =
        ctx.pick_digimons_prompt(Filter::opponent_digimon().max_level(4), n, n, &DELETE_PICK)?;
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets }.into_ops(),
    ))
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // The Tamer count is measured at resolution; this card is already gone (it was a Digimon), so the
    // count is just the controller's current Tamers.
    let count = tamers_in_play(ctx);
    if count == 0 {
        return Ok(Outcome::Nothing);
    }
    // Up to `count` optional "you may play 1 Lv.3 Digimon from trash" plays. Each pick's candidate
    // set excludes the trash indices earlier picks of THIS resolution already consumed (pure-run
    // prediction — ops apply only after the run returns).
    let mut chosen: Vec<usize> = Vec::new();
    for _ in 0..count {
        let cands: Vec<(usize, CardId)> = ctx
            .game
            .trash(p)
            .iter()
            .enumerate()
            .filter(|(i, c)| !chosen.contains(i) && ctx.registry.get(c).is_some_and(level3_digimon))
            .map(|(i, c)| (i, c.clone()))
            .collect();
        if cands.is_empty() {
            break; // no candidate left, or the player declines this (and every later) play
        }
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 0, 1, &ON_DEL_PICK),
            )?
            .first()
        else {
            break;
        };
        let Some((idx, _)) = cands.get(j) else { break };
        chosen.push(*idx);
    }
    let ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
        sources: chosen
            .into_iter()
            .map(|idx| PlaySource::Zone {
                player: p,
                zone: Zone::Trash,
                index: idx,
            })
            .collect(),
        trigger_on_play: true,
        enters_suspended: false,
        then_grant: None,
    }
    .into_ops();
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-079",
    name: "ケルビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CHERUB],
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
                "[When Digivolving] You may play 1 purple Tamer card from your trash without paying its memory cost. Then, for each Tamer you have in play, delete 1 of your opponent's level 4 or lower Digimon.",
                "【進化時】自分のトラッシュから、紫のテイマーカード1枚をコストを支払わずに登場できる。その後、自分のテイマー1体ごとに、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【進化時】從我方廢卡區中，1張紫色馴獸師卡不需耗費消耗值即可登場。之後，我方每有1隻馴獸師，消滅對方1隻Lv.4以下的數碼寶貝。",
                "【进化时】可以从我方的废弃区中，不支付费用登场1张紫色驯兽师卡牌。此后，我方的场上每存在1张驯兽师，消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] For each Tamer you have in play, you may play 1 level 3 Digimon card from your trash without paying its memory cost.",
                "【消滅時】自分のテイマー1体ごとに、自分のトラッシュから、Lv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】我方每有1隻馴獸師，從我方廢卡區中，1張Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】我方的场上每存在1张驯兽师，可以从我方的废弃区中，不支付费用登场1张Lv.3的数码宝贝卡牌。",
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
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Basefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static PTAMER: CardDef = CardDef {
        number: "T-PTMR",
        name: "木村輝一",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Lowthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-F4",
        name: "Foefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Foefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g
    }

    // [When Digivolving]: play the purple Tamer from trash → Tamer count becomes 1 (the just-played
    // one) → delete 1 opponent Lv.≤4 Digimon (the Lv.4 foe; the Lv.5 is out of range).
    #[test]
    fn play_tamer_then_delete_one_per_tamer() {
        let reg = Registry::new(vec![&CARD, &BASE5, &PTAMER, &FOE4, &FOE5]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["T-B5"])); // Lv.5 purple source
        g.players[0].hand = vec!["BT7-079".into()];
        g.players[0].deck = vec!["T-B5".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-PTMR".into()]; // the purple Tamer to play
        g.players[1].battle.push(on_field(10, &["T-F4"])); // Lv.4 — deletable
        g.players[1].battle.push(on_field(11, &["T-F5"])); // Lv.5 — out of range
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut tamer_gate_done = false;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!tamer_gate_done) {
                tamer_gate_done = true;
            }
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo if !tamer_gate_done => {
                    tamer_gate_done = true;
                    e.answer_choice(Answer::Bool(true)) // opt into playing the Tamer
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Tamer
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        e.game().players[0].battle.iter().any(|i| i
                            .stack()
                            .last()
                            .map(String::as_str)
                            == Some(PTAMER.number)),
                        "Tamer is in play before deletion choice"
                    );
                    assert!(!options.contains(&11), "Lv.5 foe out of ≤Lv.4 scope");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top() == Some(&"T-PTMR".to_string())),
            "the Tamer entered the battle area"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.4 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.5 foe survives"
        );
    }

    // Q1643: decline to play the Tamer → with 1 pre-existing Tamer in play, the "Then" still deletes
    // 1 opponent Lv.≤4 Digimon.
    #[test]
    fn delete_runs_even_without_playing_tamer() {
        let reg = Registry::new(vec![&CARD, &BASE5, &PTAMER, &FOE4]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["T-B5"]));
        g.players[0].battle.push(on_field(2, &["T-PTMR"])); // a pre-existing Tamer in play
        g.players[0].hand = vec!["BT7-079".into()];
        g.players[0].deck = vec!["T-B5".into()];
        g.players[0].trash = vec!["T-PTMR".into()]; // a Tamer is available, but we decline
        g.players[1].battle.push(on_field(10, &["T-F4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut tamer_gate_done = false;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { min: 0, .. } if !tamer_gate_done => {
                    tamer_gate_done = true;
                    e.answer_choice(Answer::Indices(vec![])) // DECLINE playing the Tamer
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PTMR".to_string()),
            "the trash Tamer was NOT played (declined)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.4 foe still deleted (Q1643)"
        );
    }

    // [On Deletion]: with 1 Tamer in play, play 1 Lv.3 Digimon from the trash for free. Cherubimon
    // is deleted through the engine's real delete path (a friendly [Main] that deletes it) so its
    // [On Deletion] fires.
    #[test]
    fn on_deletion_plays_level3_per_tamer() {
        let reg = Registry::new(vec![&CARD, &PTAMER, &L3, &SELFDEL]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["BT7-079"]));
        g.players[0].battle.push(on_field(2, &["T-PTMR"])); // a Tamer in play
        g.players[0].battle.push(on_field(3, &["T-SDEL"])); // the [Main] that deletes Cherubimon
        g.players[0].trash = vec!["T-L3".into()]; // the Lv.3 Digimon to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut on_del_gate_done = false;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!on_del_gate_done) {
                on_del_gate_done = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // delete Cherubimon
                }
                DecisionKind::YesNo if !on_del_gate_done => {
                    on_del_gate_done = true;
                    e.answer_choice(Answer::Bool(true)) // opt into the [On Deletion] play
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Lv.3
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top() == Some(&"T-L3".to_string())),
            "the Lv.3 Digimon entered the battle area from the trash"
        );
    }

    // A [Main] Digimon whose effect deletes 1 of the controller's own Digimon (to fire Cherubimon's
    // [On Deletion] via the real delete path).
    static SELFDEL: CardDef = CardDef {
        number: "T-SDEL",
        name: "Selfdelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let cands = ctx.all_digimons(
                        crate::FilterData::your_digimon()
                            .matches_name(const { &crate::NameRef::test_contains("ケルビモン") }),
                    );
                    match cands.first() {
                        Some(iid) => {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                iid: iid.clone(),
                            }]))
                        }
                        None => Ok(crate::OutcomeData::Nothing),
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };
}
