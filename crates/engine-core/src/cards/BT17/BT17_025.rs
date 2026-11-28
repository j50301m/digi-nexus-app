//! BT17-025 Cerberusmon: Werewolf Mode（ケルベロモン：人狼モード） — Blue/Purple Digimon / Lv.5 / DP 7000 / play cost 7 /
//!   Ultimate / Vaccine / [Wizard].
//! Digivolve: Blue/Purple Lv.4: Cost 4.
//! Special Digivolution Condition: [Digivolve] [Cerberusmon]: Cost 1
//! Effect: [When Digivolving] You may play 1 level 3 blue or purple Digimon card from your trash or
//!           from one of your Digimon's digivolution cards without paying the cost. At the next end of
//!           your opponent's turn, return it to the hand.
//!         (Rule) Trait: Has [Dark Animal] type.
//! Inherited: [All Turns] [Once Per Turn] When an effect plays one of your Digimon, return 1 of your
//!            opponent's level 3 Digimon to the hand.
//! Security: (none)
//! Q&A:
//!   Q2770 — the played Digimon IS returned to the hand at the end of your opponent's turn even if it
//!     digivolved; in that case only the TOP card returns and the digivolution cards are trashed.
//!   Q2771 — if the played Digimon was already sent to trash, it is NOT returned from trash at the end
//!     of the opponent's turn.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_025::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt17_025::PLAY_GATE;
use crate::decision::prompt::catalog::bt17_025::PLAY_PICK;

/// "1 level 3 blue or purple Digimon card."
fn lv3_blue_or_purple(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && (d.printed_colors().contains(&Color::Blue)
            || d.printed_colors().contains(&Color::Purple))
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Candidate list: trash cards + under-cards (strictly below the top, §4-3-2) on the controller's
    // own Digimon, filtered to level-3 blue/purple Digimon.
    let mut cands: Vec<(SelectionSource, CardId)> = Vec::new();
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(lv3_blue_or_purple) {
            cands.push((SelectionSource::Trash(i), c.clone()));
        }
    }
    for inst in ctx.game.battle(p) {
        // "one of your Digimon's digivolution cards" — host must be a Digimon (top card).
        let host_is_digimon =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon());
        if !host_is_digimon {
            continue;
        }
        for (si, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if lv3_blue_or_purple(d) {
                cands.push((
                    SelectionSource::Under {
                        host: inst.iid(),
                        position: si,
                    },
                    source_id.to_string(),
                ));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.choose_card_sources_prompt(
                    &cands
                        .iter()
                        .map(|(source, _)| source.clone())
                        .collect::<Vec<_>>(),
                    (1, 1),
                    &PLAY_PICK,
                ),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let play_op = match selected {
            SelectedSource::Trash(index) => Op::PlayCardFromZone {
                player: p,
                zone: Zone::Trash,
                index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
            SelectedSource::Under(card) => Op::PlayUnderCardAsDigimon {
                card,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            },

            _ => return Ok(Outcome::Nothing),
        };

        Ok(Outcome::then_sequence(
            vec![play_op],
            move |ctx, applied| {
                let Some(played_iid) = applied.played().first().cloned() else {
                    return Ok(Outcome::Nothing); // the play was blocked — nothing entered, nothing returns
                };
                // "At the next end of your opponent's turn, return it to the hand." (Q2770: only the top.)
                Ok(Outcome::Sequence(vec![Op::ScheduleFutureLeave {
                    repeat: false,
                    iid: played_iid,
                    when_turn_count: ctx.game.turn_count(),
                    kind: FutureLeaveKind::ReturnTopToHand,
                    at: FutureLeaveAt::OpponentTurnEnd,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn inherited_played_by_effect_bounce(ctx: &Ctx) -> RunResult {
    if !ctx.event.effect_plays().any(|play| {
        let CardPlayFacts { player, .. } = play.receipt();
        // "[All Turns]" (no turn gate) + "one of YOUR Digimon" — the played Digimon must be the controller's.
        if *player != ctx.controller {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    // "return 1 of your opponent's level 3 Digimon to the hand" — mandatory when a target exists.
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().min_level(3).max_level(3),
            false,
            &BOUNCE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT17-025",
    name: "ケルベロモン：人狼モード",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Cerberusmon]: Cost 1
        DigivolveReq {
            cost: 1,
            name_exact: Some("ケルベロモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD],
    // (Rule) Trait: Has [Dark Animal] type — an always-on effective trait.
    rule_traits: &["魔獣型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When an effect plays one of your Digimon, return 1 of your opponent's level 3 Digimon to the hand.",
                "【お互いのターン】[ターンに1回]効果で自分のデジモンが登場したとき、Lv.3の相手のデジモン1体を手札に戻す。",
                "【雙方回合】［每回合1次］我方數碼寶貝因效果登場時，將對方1隻Lv.3的數碼寶貝放回手牌。",
                "【双方的回合】[每回合1次]当我方的数码宝贝通过效果登场时，将对方1只Lv.3的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 level 3 blue or purple Digimon card from your trash or from one of your Digimon's digivolution cards without paying the cost. At the next end of your opponent's turn, return it to the hand.",
                "【進化時】自分のトラッシュか自分のデジモンの進化元から、青/紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。次の相手のターン終了時、そのデジモンを手札に戻す。",
                "【進化時】從我方廢卡區中或我方數碼寶貝的進化元中，1張藍色/紫色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。在下一個對方回合結束時，將該數碼寶貝放回手牌。",
                "【进化时】可以从我方废弃区中或我方数码宝贝的进化源中，不支付费用登场1张Lv.3的蓝色/紫色数码宝贝卡牌。当下个对方的回合结束时，将该数码宝贝放回到手牌中。",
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
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| inherited_played_by_effect_bounce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE4: CardDef = CardDef {
        number: "T-S4",
        name: "BluePurple4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BP3: CardDef = CardDef {
        number: "T-BP3",
        name: "BluePurple3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A plain Lv.6 top to sit ON Cerberusmon so Cerberusmon is a digivolution card (its inherited
    // box is then live — an inherited box never fires while its card is the active top).
    static HOST6: CardDef = CardDef {
        number: "T-H6",
        name: "Host6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_dark_animal_rule_trait() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-025"]));
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "魔獣型"),
            "(Rule) [Dark Animal] type present"
        );
        let _ = (g, reg);
    }

    // [When Digivolving]: play a Lv.3 blue/purple from trash for free, schedule its return. A SEPARATE
    // buried Cerberusmon (a digivolution card under another Digimon — an inherited box never fires
    // while its card is the active top) observes that effect-play and bounces an opp Lv.3.
    #[test]
    fn digivolving_plays_from_trash_and_inherited_bounces_opp_lv3() {
        let reg = Registry::new(vec![&CARD, &SOURCE4, &BP3, &OPP3, &OPP5, &HOST6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"])); // the source → becomes Cerberusmon
        // A buried Cerberusmon under a Lv.6 top → its inherited [When Played By Effect] box is live.
        g.players[0].battle.push(inst(2, &["BT17-025", "T-H6"]));
        g.players[0].hand = vec!["BT17-025".into()];
        g.players[0].deck = vec!["T-S4".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-BP3".into()]; // a Lv.3 blue Digimon to play
        g.players[1].battle.push(inst(10, &["T-O3"])); // opp Lv.3 (bounce target)
        g.players[1].battle.push(inst(11, &["T-O5"])); // opp Lv.5 (not Lv.3)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the play
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the trash Lv.3
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // the inherited bounce → opp Lv.3
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The Lv.3 was played from trash to the field.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BP3")),
            "the Lv.3 blue Digimon was played from trash"
        );
        // Its return is scheduled for the next end of the opponent's turn.
        assert!(
            c.pending_future_leaves
                .iter()
                .any(|fl| fl.when_turn_count == 6),
            "the played Digimon's return waits for the next matching timing after turn_count 6"
        );
        // The inherited box bounced the opponent's Lv.3 (not the Lv.5).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Lv.3 was returned to hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the opponent Lv.5 stays (not Lv.3)"
        );
    }

    // [When Digivolving]: with no Lv.3 blue/purple source anywhere, no play gate is offered.
    #[test]
    fn no_candidate_no_gate() {
        let reg = Registry::new(vec![&CARD, &SOURCE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT17-025".into()];
        g.players[0].deck = vec!["T-S4".into()];
        let mut e = Engine::new(g, &reg);
        let mut yesno = 0;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                yesno += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(yesno, 0, "no Lv.3 blue/purple candidate → no play gate");
    }

    // The from-trash play is BLOCKED (BT23-014's from-trash lock), so nothing enters and no
    // return is scheduled — the forecast it replaces would have bound the return to the number the
    // blocked play left free.
    #[test]
    fn a_blocked_from_trash_play_schedules_no_return() {
        let reg = Registry::new(vec![&CARD, &SOURCE4, &BP3, &OPP3, &OPP5, &HOST6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.cant_play_from_trash_by_effect = Some(0);
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT17-025".into()];
        g.players[0].deck = vec!["T-S4".into()];
        g.players[0].trash = vec!["T-BP3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
            c.players[0].trash.iter().any(|x| x == "T-BP3"),
            "the from-trash lock blocked the play — the Lv.3 stayed in the trash"
        );
        assert!(
            c.pending_future_leaves.is_empty(),
            "nothing was played, so no return is scheduled: {:?}",
            c.pending_future_leaves
        );
    }

    // The play-from-under branch: the Lv.3 blue sits under one of your Digimon, the play reports
    // the instance it became, and the return is scheduled against that instance.
    #[test]
    fn digivolving_plays_from_under_and_schedules_that_instance_return() {
        let reg = Registry::new(vec![&CARD, &SOURCE4, &BP3, &HOST6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"])); // the source → becomes Cerberusmon
        g.players[0].battle.push(inst(3, &["T-BP3", "T-H6"])); // the Lv.3 blue, buried
        g.players[0].hand = vec!["BT17-025".into()];
        g.players[0].deck = vec!["T-S4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-BP3"))
            .expect("the Lv.3 blue Digimon was played from under the Lv.6");
        assert!(
            c.pending_future_leaves
                .iter()
                .any(|fl| fl.iid == played.iid && fl.when_turn_count == 6),
            "the return is scheduled against the instance the play reported: {:?}",
            c.pending_future_leaves
        );
    }
}
