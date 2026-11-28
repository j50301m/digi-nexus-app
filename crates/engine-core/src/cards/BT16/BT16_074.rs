//! BT16-074 Climbmon（クライモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / digivolve Purple·Yellow 3 from Lv.4
//!   / Ultimate / Virus / [Insectoid].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Pulsemon] in text: Cost 3
//!         [When Digivolving] If you have 3 or more security cards, ＜Draw 2＞ and trash 1 card in
//!           your hand. If you have 3 or fewer, you may play 1 Digimon card with [Pulsemon] in its
//!           text and 6000 DP or less from your trash without paying the cost. At the next end of
//!           your opponent's turn, delete it.
//! Inherited: [End of Attack] [Once Per Turn] If this Digimon has [Pulsemon] in its text, by trashing
//!           the top card of your security stack, unsuspend this Digimon.
//! Security: (none)
//! Q&A: Q2661 — with EXACTLY 3 security, BOTH branches fire.
//!      Q5532 — the played Digimon is deleted ONLY at the end of the opponent's FIRST turn after it
//!              is played (a later prevention stops it from being deleted on subsequent turns).
//!      Q5533 — that delete and any end-of-turn-triggered effect resolve simultaneously (turn player
//!              chooses the order).
//!
//! References: §3-1-2-2-1.

use crate::cards::card_bt16_023::PULSEMON_EOA_UNSUSPEND_STAGES;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_074::PLAY_GATE;
use crate::decision::prompt::catalog::bt16_074::TRASH_AFTER_DRAW;

/// A Digimon card with [Pulsemon] in its text and 6000 DP or less — the ≤3 branch's play candidate.
fn pulsemon_text_digimon_dp6000(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt16_074::TEXT_PULSEMON.matches(&d)
        && d.dp().matches(|dp| dp <= 6000)
}

/// Bind the future deletion only to the instance this play actually creates.
fn schedule_played_deletion(play: Option<Op>) -> RunResult {
    let Some(play) = play else {
        return Ok(Outcome::Nothing);
    };

    Ok(Outcome::then_sequence(vec![play], move |ctx, applied| {
        let Some(played_iid) = applied.played().first().cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ScheduleFutureLeave {
            repeat: false,
            iid: played_iid,
            when_turn_count: ctx.game.turn_count(),
            kind: FutureLeaveKind::Delete,
            at: FutureLeaveAt::OpponentTurnEnd,
        }]))
    }))
}

fn play_if_three_or_fewer(ctx: &Ctx, activation: Option<&ActivationCtx>) -> RunResult {
    if ctx.game.security_len(ctx.controller) > 3 {
        return Ok(Outcome::Nothing);
    }
    let play = if let Some(activation) = activation {
        pick_free_play_from_zones_gated(
            activation,
            &[Zone::Trash],
            pulsemon_text_digimon_dp6000,
            &PLAY_GATE,
        )?
    } else {
        pick_free_play_from_zones_step(ctx, &[Zone::Trash], pulsemon_text_digimon_dp6000)?
    };
    schedule_played_deletion(play)
}

fn trash_then_play(ctx: &Ctx) -> RunResult {
    let hand = ctx.game.own_hand().to_vec();
    if hand.is_empty() {
        return play_if_three_or_fewer(ctx, None);
    }
    let Some(index) = ctx
        .pick_from_cards_prompt(hand, 1, 1, &TRASH_AFTER_DRAW)?
        .first()
        .copied()
    else {
        return play_if_three_or_fewer(ctx, None);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: ctx.controller,
            indices: vec![index],
        }],
        |ctx, _applied| play_if_three_or_fewer(ctx, None),
    ))
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.security_len(ctx.controller) < 3 {
        return play_if_three_or_fewer(ctx, Some(ctx));
    }
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _applied| trash_then_play(ctx),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-074",
    name: "クライモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // Lv.4 w/[Pulsemon] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::Pulsemon),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] If this Digimon has [Pulsemon] in its text, by trashing the top card of your security stack, unsuspend this Digimon.",
                "【アタック終了時】[ターンに1回]このデジモンに「パルスモン」の記述があるなら、自分のセキュリティを上から1枚破棄することで、このデジモンをアクティブにする。",
                "【攻擊結束時】［每回合1次］若此數碼寶貝有記載「脈衝獸」，從我方安全區最上面廢除1張卡片，並將此數碼寶貝置為活動狀態。",
                "【攻击结束时】[每回合1次]若此数码宝贝记述有“脉冲兽”，则可丢弃我方安防区最上方的1张卡牌，并将此数码宝贝转换为活跃状态。",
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
                "[When Digivolving] If you have 3 or more security cards, ＜Draw 2＞ and trash 1 card in your hand. If you have 3 or fewer, you may play 1 Digimon card with [Pulsemon] in its text and 6000 DP or less from your trash without paying the cost. At the next end of your opponent’s turn, delete it.",
                "【進化時】自分のセキュリティが3枚以上なら、≪2ドロー≫し、自分の手札を1枚破棄する。自分のセキュリティが3枚以下なら、自分のトラッシュから、「パルスモン」の記述があるDP6000以下のデジモンカード1枚をコストを支払わずに登場できる。次の相手のターン終了時、そのデジモンを消滅させる。",
                "【進化時】若我方安全區卡片有3張以上，《2抽》，並廢除我方手牌1張。若我方安全區卡片在3張以下，從我方廢卡區中，1張有記載「脈衝獸」DP值6000以下的數碼寶貝卡不需耗費消耗值即可登場。在下一個對方回合結束時，消滅該數碼寶貝。",
                "【进化时】若我方持有3张或更多的安防卡牌，则《抽2张卡》，并丢弃我方的1张手牌。若我方持有的安防卡牌不多于3张，则可以从我方的废弃区中，不支付费用登场1张记述有“脉冲兽”且DP不高于6000的数码宝贝卡牌。当下个对方的回合结束时，消灭该数码宝贝。",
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
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &PULSEMON_EOA_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC_LV4: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    /// A top that HAS [Pulsemon] in its text — §4-23-2: a Digimon's text is its top card's, so
    /// this is what makes the buried inherited box's own condition true.
    static PULSE_TOP: CardDef = CardDef {
        number: "BT16-047", // Achillesmon — on the [Pulsemon] text list, not named for it
        name: "アキレウスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Pulsemon-in-text Digimon ≤6000 DP that lives in the trash (the ≤3 branch's play target).
    static PULSE_TRASH: CardDef = CardDef {
        number: "BT16-043", // Runnermon — has [Pulsemon] in text by number
        name: "ランナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] at EXACTLY 3 security → BOTH: Draw 2 + trash 1 AND play from trash.
    #[test]
    fn exactly_three_security_fires_both_branches() {
        let reg = Registry::new(vec![&CARD, &SRC_LV4, &FILLER, &PULSE_TRASH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-SRC"]));
        g.players[0].hand = vec!["BT16-074".into()];
        g.players[0].deck = vec!["T-FILL".into(), "BT16-043".into(), "T-FILL".into()];
        // The only eligible trash card must first be drawn and then actually trashed.
        g.players[0].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                // Draw-2 then trash the only eligible Pulsemon card for the independent play.
                DecisionKind::ChooseCards { options, .. }
                    if d.prompt.label.as_ref() == Some(&TRASH_AFTER_DRAW) =>
                {
                    let index = options
                        .iter()
                        .position(|c| c == PULSE_TRASH.number)
                        .unwrap();
                    e.answer_choice(Answer::Indices(vec![index]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(
                        e.game().players[0]
                            .trash
                            .iter()
                            .any(|c| c == PULSE_TRASH.number)
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // After the digivolution draw and Draw 2, the newly drawn Pulsemon card was
        // trashed and then played from that real trash entry.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("BT16-043")),
            "the [Pulsemon]-text Digimon was played from trash (≤3 branch)"
        );
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some(PULSE_TRASH.number))
            .unwrap();
        assert_eq!(c.pending_future_leaves.len(), 1);
        assert_eq!(c.pending_future_leaves[0].iid, played.iid);
    }

    // 5 security → only the Draw-2-then-trash branch (no play from trash).
    #[test]
    fn five_security_only_draw_branch() {
        let reg = Registry::new(vec![&CARD, &SRC_LV4, &FILLER, &PULSE_TRASH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-SRC"]));
        g.players[0].hand = vec!["BT16-074".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].trash = vec!["BT16-043".into()];
        g.players[0].security = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("BT16-043")),
            "no play from trash at 5 security"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT16-043"),
            "the trash card stayed in trash"
        );
    }

    // box1 [Inherited][End of Attack]: a suspended Pulsemon-carrier pays (trash sec) and unsuspends.
    #[test]
    fn inherited_eoa_unsuspends_by_trashing_security() {
        let reg = Registry::new(vec![&CARD, &SRC_LV4, &FILLER, &PULSE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-074", "BT16-047"]));
        let mut victim = inst(9, &["T-FILL"]);
        victim.suspended = true;
        g.players[1].battle.push(victim);
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("attacker")
                .suspended,
            "the attacker unsuspended itself via the inherited EoA box"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "paid: trashed 1 security top"
        );
    }

    /// §4-23-2: the [Pulsemon] text sits on the BURIED card, so it is that card's text and not
    /// the Digimon's — the inherited box's own condition is not met and the attack ends quietly.
    #[test]
    fn a_buried_pulsemon_text_card_does_not_open_the_inherited_box() {
        let reg = Registry::new(vec![&CARD, &SRC_LV4, &FILLER, &PULSE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-074", "T-SRC"]));
        let mut victim = inst(9, &["T-FILL"]);
        victim.suspended = true;
        g.players[1].battle.push(victim);
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(
            me.suspended,
            "the inherited box never opened, so nothing unsuspended it"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "and nothing was paid for it"
        );
    }

    // With 2 security only the ≤3 branch runs, and its from-trash play is BLOCKED by the
    // BT23-014 from-trash lock. Nothing enters, so the "delete it" (Q5532 — "the Digimon that was
    // played by this effect") schedules against nobody. The old forecast handed the number to the
    // next card that really entered.
    #[test]
    fn a_blocked_from_trash_play_schedules_no_delete() {
        let reg = Registry::new(vec![&CARD, &SRC_LV4, &FILLER, &PULSE_TRASH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.cant_play_from_trash_by_effect = Some(0);
        g.players[0].battle.push(inst(2, &["T-SRC"]));
        g.players[0].hand = vec!["BT16-074".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec!["BT16-043".into()];
        g.players[0].security = vec!["T-FILL".into(); 2]; // ≤3 only: no draw branch
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT16-043"),
            "the from-trash lock blocked the play — the card stayed in the trash"
        );
        assert!(
            c.pending_future_leaves.is_empty(),
            "nothing was played, so nothing is scheduled for deletion: {:?}",
            c.pending_future_leaves
        );
    }

    // §3-1-2-2-1 / §3-2-2 (A−): at 4 security only the draw branch runs, and its trash pick reads the
    // hand ＜Draw 2＞ produced — an empty hand has nothing to trash however full the deck is.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.players[0].security = vec!["T-FILL".into(); 4];
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let answers = [Answer::Indices(vec![0])];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT16-074".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::ThenSequence { ops, then } =
            when_digivolving(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-trash shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 2 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an empty hand has nothing to trash; the deck top is not a candidate"
        );
    }
}
