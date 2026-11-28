//! BT16-085 Davis Motomiya & Ken Ichijoji（本宮大輔＆一乗寺賢） — Tamer / Blue·Green / play cost 4.
//! [Effect]
//!   [Start of Your Main Phase] You may play 1 [Veemon] or [Wormmon] from your hand without paying
//!     the cost. At the next end of your opponent's turn, return it to the hand.
//!   [Your Turn] When one of your Digimon digivolves into a blue or green Digimon, by suspending this
//!     Tamer, gain 1 memory. If DNA digivolving, trash any 3 digivolution cards under your opponent's
//!     Digimon.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q2677 — the Digimon played by [Start of Your Main Phase] IS returned at the end of the
//!   opponent's turn even if it digivolved (only the TOP card returns to hand; the digivolution cards
//!   are trashed). Q2678 — the "trash any 3 digivolution cards under your opponent's Digimon" sub-clause
//!   does NOT activate unless you actually pay the "by suspending this Tamer" cost.
//!
//! References: Q2394, §15-7, §8-2.

use crate::card_query::catalog::bt16_085 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_085::PLAY_GATE;
use crate::decision::prompt::catalog::bt16_085::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt16_085::TRASH_PICK;

/// "[Veemon] or [Wormmon]" in the played card's name — the StartMain play candidate.
fn veemon_or_wormmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_VEEMON.matches(&d) || query::NAME_EXACT_WORMMON.matches(&d))
}

fn start_of_main(ctx: &ActivationCtx) -> RunResult {
    let play = play_one_card_from_zones_gated(ctx, &[Zone::Hand], veemon_or_wormmon, &PLAY_GATE)?;
    let Outcome::Sequence(play_ops) = play else {
        return Ok(play); // no candidate / declined → nothing played, no rider
    };
    if play_ops.is_empty() {
        return Ok(Outcome::Nothing);
    }

    Ok(Outcome::then_sequence(play_ops, move |ctx, applied| {
        let Some(played_iid) = applied.played().first().cloned() else {
            return Ok(Outcome::Nothing); // the play was blocked — nothing entered, nothing returns
        };
        Ok(Outcome::Sequence(vec![Op::ScheduleFutureLeave {
            repeat: false,
            iid: played_iid,
            when_turn_count: ctx.game.turn_count(),
            kind: FutureLeaveKind::ReturnTopToHand,
            at: FutureLeaveAt::OpponentTurnEnd,
        }]))
    }))
}

/// "trash any 3 digivolution cards under your opponent's Digimon" — build the combined under-card
/// pool across the opponent's Digimon, pick up to 3 (fewer if the pool is smaller), group by iid →
/// one `Op::TrashDigivolutionAt` per Digimon (BT14-026 template; descending-within-iid is handled by
/// the op's own removal discipline). Returns the trash ops (possibly empty).
fn trash_three_under_opponent(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let mut pool: Vec<(Iid, usize, CardId)> = Vec::new();
    for iid in ctx.all_digimons(Filter::opponent_digimon()) {
        if let Some(inst) = ctx.game.instance(&iid) {
            for (pos, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
                pool.push((iid.clone(), pos, source_id.to_string()));
            }
        }
    }
    if pool.is_empty() {
        return Ok(Vec::new());
    }
    let want = u8::try_from(pool.len().min(3)).unwrap_or(3);
    let picks = ctx.choose_under_locations_prompt(
        &pool
            .iter()
            .map(|&(ref host, position, _)| (host.clone(), position))
            .collect::<Vec<_>>(),
        (want, want),
        &TRASH_PICK,
    )?;

    Ok(Simultaneous::TrashDigivolution(DigivolutionTrash::Chosen {
        cards: picks,
        count: None,
    })
    .into_ops())
}

const DIGIVOLVE_OBSERVER_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid, .. } = ctx.event.clone() else {
            return false;
        };
        if crate::find_instance(ctx.game, &iid).is_none_or(|(owner, _)| owner != ctx.controller) {
            return false;
        }
        // "into a blue OR green Digimon" — the NEW top's EFFECTIVE colours.
        let colours = ctx.game.effective_colors(ctx.registry, &iid);
        if !(colours.contains(&Color::Blue) || colours.contains(&Color::Green)) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 cost = suspend THIS Tamer (Q2678: declining skips the whole rest).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Digivolved { iid: _, dna, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::then_sequence(
                vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }],
                move |ctx, _| {
                    let mut ops = Vec::new();
                    if dna {
                        ops.extend(trash_three_under_opponent(ctx)?);
                    }
                    Ok(ops_or_nothing(ops))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT16-085",
    name: "本宮大輔＆一乗寺賢",
    card_type: CardType::Tamer,
    colors: &[Color::Blue, Color::Green],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] You may play 1 [Veemon] or [Wormmon] from your hand without paying the cost. At the next end of your opponent’s turn, return it to the hand.",
                "【自分のメインフェイズ開始時】自分の手札から、「ブイモン」/「ワームモン」1枚をコストを支払わずに登場できる。次の相手のターン終了時、そのデジモンを手札に戻す。",
                "【我方主要階段開始時】從我方手牌中，1張「V仔獸」/「蟲蟲獸」不需耗費消耗值即可登場。在下一個對方回合結束時，將該數碼寶貝放回手牌。",
                "【我方的主要阶段开始时】可以从我方的手牌中，不支付费用登场1张“V仔兽”/“虫虫兽”。当下个对方的回合结束时，将该数码宝贝放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon digivolves into a blue or green Digimon, by suspending this Tamer, gain 1 memory. If DNA digivolving, trash any 3 digivolution cards under your opponent's Digimon.",
                "【自分のターン】自分のデジモンが青/緑のデジモンに進化したとき、このテイマーをレストさせることで、メモリー+1。ジョグレス進化していたなら、相手のデジモンの進化元を選んで3枚破棄する。",
                "【我方回合】我方數碼寶貝進化成藍色/綠色數碼寶貝時，使此馴獸師休息，記憶體+1。若進行合體進化，選擇並廢除3張對方數碼寶貝的進化元卡。",
                "【我方的回合】当我方的数码宝贝进化成蓝色/绿色数码宝贝时，可将此驯兽师转换为休息状态，并使内存值+1。若进行了合步进化，则选择并丢弃对方数码宝贝的3张进化源。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DIGIVOLVE_OBSERVER_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEEMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC_LV4: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE5: CardDef = CardDef {
        number: "T-BLUE5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A green DNA result (blue Lv.4 + green Lv.4 → green Lv.5).
    static GREEN_DNA: CardDef = CardDef {
        number: "T-GDNA",
        name: "GreenDnamon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OPPU",
        name: "OppUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: yes → play a [Veemon] from hand for free.
    #[test]
    fn start_of_main_plays_veemon_free() {
        let reg = Registry::new(vec![&CARD, &VEEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-085"]));
        g.players[0].hand = vec!["T-VEE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VEE")),
            "the [Veemon] was played from hand for free"
        );
    }

    // [Your Turn]: standard digivolve into a blue Digimon → suspend + 1 memory; NOT DNA → no trash.
    #[test]
    fn digivolve_into_blue_gains_memory_no_trash() {
        let reg = Registry::new(vec![&CARD, &SRC_LV4, &BLUE5, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT16-085"]));
        g.players[0].battle.push(inst(2, &["T-SRC"]));
        g.players[0].hand = vec!["T-BLUE5".into()];
        g.players[0].deck = vec!["T-BLUE5".into()];
        // opponent Digimon with 3 dv-cards — must NOT be touched (no DNA).
        g.players[1]
            .battle
            .push(inst(9, &["T-OPPU", "T-OPPU", "T-OPPU", "T-OPPT"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Net memory = −3 (the BLUE5 digivolve line cost) + 1 (the observer's "gain 1 memory").
        assert_eq!(
            c.memory - before,
            -3 + 1,
            "+1 memory from the suspend (atop the digivolve cost)"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .stack()
                .len(),
            4,
            "no DNA → the opponent's digivolution cards are untouched"
        );
    }

    // [Your Turn] DNA: DNA-digivolving into a green Digimon → suspend, +1 memory, trash 3 dv-cards
    // from the opponent's Digimon.
    #[test]
    fn dna_into_green_trashes_three_under_cards() {
        let reg = Registry::new(vec![
            &FILLER, &CARD, &GREEN_DNA, &SRC_LV4, &GREEN4, &OPP_TOP, &OPP_UNDER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT16-085"]));
        g.players[0].battle.push(inst(2, &["T-SRC"])); // blue Lv.4
        g.players[0].battle.push(inst(3, &["T-G4"])); // green Lv.4
        g.players[0].hand = vec!["T-GDNA".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        // opponent Digimon: top + 3 digivolution cards.
        g.players[1]
            .battle
            .push(inst(9, &["T-OPPU", "T-OPPU", "T-OPPU", "T-OPPT"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [2, 3],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&TRASH_PICK) {
                assert_eq!(
                    e.game().memory,
                    before + 1,
                    "Gain resolves before the DNA benefit question"
                );
                assert!(
                    e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap()
                        .suspended
                );
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // the 3 under-cards (pool indices 0,1,2).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory - before, 1, "+1 memory");
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .stack()
                .len(),
            1,
            "all 3 digivolution cards were trashed (top remains)"
        );
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-OPPU").count(),
            3,
            "the 3 trashed digivolution cards landed in the opponent's trash"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT16-085".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-085")),
            "the Tamer was played from security for free"
        );
    }

    // The step-1 play is BLOCKED (§15-1-3 effect-play lock), so nothing enters. The
    // return must not be scheduled — the old forecast handed the blocked play's number to whichever
    // card entered next.
    #[test]
    fn a_blocked_play_schedules_no_return() {
        let reg = Registry::new(vec![&CARD, &VEEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.cant_play_digimon_by_effect = Some(0);
        g.players[0].battle.push(inst(1, &["BT16-085"]));
        g.players[0].hand = vec!["T-VEE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        assert_eq!(
            c.players[0].hand,
            vec!["T-VEE".to_string()],
            "the lock blocked the play — the [Veemon] stayed in hand"
        );
        assert!(
            c.pending_future_leaves.is_empty(),
            "nothing was played, so no return is scheduled: {:?}",
            c.pending_future_leaves
        );
    }
}
