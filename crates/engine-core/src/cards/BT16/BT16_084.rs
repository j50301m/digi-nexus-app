//! BT16-084 Yolei Inoue & Kari Kamiya（井ノ上京＆八神ヒカリ） — Tamer / Red·Yellow / play cost 4.
//! [Effect]
//!   [Start of Your Main Phase] You may play 1 [Hawkmon] or [Salamon] from your hand without paying
//!     the cost. At the next end of your opponent's turn, return it to the hand.
//!   [Your Turn] When one of your Digimon digivolves into a red or yellow Digimon, by suspending this
//!     Tamer, gain 1 memory. If DNA digivolving, 1 of your opponent's Digimon gets -3000 DP for the turn.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q2675 — the Digimon played by [Start of Your Main Phase] IS returned at the end of the
//!   opponent's turn even if it digivolved (only the TOP card returns to hand; the digivolution cards
//!   are trashed). Q2676 — the "1 of your opponent's Digimon gets -3000 DP" sub-clause does NOT
//!   activate unless you actually pay the "by suspending this Tamer" cost ("by X" gates the WHOLE rest).
//!
//! References: §15-7, §8-2.

use crate::card_query::catalog::bt16_084 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_084::DP_PICK;
use crate::decision::prompt::catalog::bt16_084::PLAY_GATE;
use crate::decision::prompt::catalog::bt16_084::SUSPEND_GATE;

/// "[Hawkmon] or [Salamon]" in the played card's name — the StartMain play candidate.
fn hawkmon_or_salamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_HAWKMON.matches(&d) || query::NAME_EXACT_SALAMON.matches(&d))
}

fn start_of_main(ctx: &ActivationCtx) -> RunResult {
    let play = play_one_card_from_zones_gated(ctx, &[Zone::Hand], hawkmon_or_salamon, &PLAY_GATE)?;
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

const DIGIVOLVE_OBSERVER_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid, .. } = ctx.event.clone() else {
            return false;
        };
        // "one of YOUR Digimon" digivolving.
        if crate::find_instance(ctx.game, &iid).is_none_or(|(owner, _)| owner != ctx.controller) {
            return false;
        }
        // "into a red OR yellow Digimon" — read the NEW top's EFFECTIVE colours.
        let colours = ctx.game.effective_colors(ctx.registry, &iid);
        if !(colours.contains(&Color::Red) || colours.contains(&Color::Yellow)) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 cost = suspend THIS Tamer: unavailable if already suspended / can't suspend / declined.
        // Q2676: declining the cost skips the WHOLE rest (gain + DNA -3000 DP).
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
                    // "If DNA digivolving, 1 of your opponent's Digimon gets -3000 DP for the turn."
                    if dna
                        && let Some(target) =
                            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)?
                    {
                        ops.push(Op::ModifyDp {
                            iid: target,
                            delta: -3000,
                            duration: Duration::ThisTurn,
                        });
                    }
                    Ok(ops_or_nothing(ops))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT16-084",
    name: "井ノ上京＆八神ヒカリ",
    card_type: CardType::Tamer,
    colors: &[Color::Red, Color::Yellow],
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
                "[Start of Your Main Phase] You may play 1 [Hawkmon] or [Salamon] from your hand without paying the cost. At the next end of your opponent’s turn, return it to the hand.",
                "【自分のメインフェイズ開始時】自分の手札から、「ホークモン」/「プロットモン」1枚をコストを支払わずに登場できる。次の相手のターン終了時、そのデジモンを手札に戻す。",
                "【我方主要階段開始時】從我方手牌中，1張「麻鷹獸」/「小狗獸」不需耗費消耗值即可登場。在下一個對方回合結束時，將該數碼寶貝放回手牌。",
                "【我方的主要阶段开始时】可以从我方的手牌中，不支付费用登场1张“麻鹰兽”/“小狗兽”。当下个对方的回合结束时，将该数码宝贝放回到手牌中。",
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
                "[Your Turn] When one of your Digimon digivolves into a red or yellow Digimon, by suspending this Tamer, gain 1 memory. If DNA digivolving, 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【自分のターン】自分のデジモンが赤/黄のデジモンに進化したとき、このテイマーをレストさせることで、メモリー+1。ジョグレス進化していたなら、ターン終了まで、相手のデジモン1体をDP-3000。",
                "【我方回合】我方數碼寶貝進化成紅色/黃色數碼寶貝時，使此馴獸師休息，記憶體+1。若進行合體進化，在回合結束前，對方1隻數碼寶貝的DP值-3000。",
                "【我方的回合】当我方的数码宝贝进化成红色/黄色数码宝贝时，可将此驯兽师转换为休息状态，并使内存值+1。若进行了合步进化，则直到回合结束为止，对方1只数码宝贝的DP-3000。",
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

    static HAWKMON: CardDef = CardDef {
        number: "T-HAWK",
        name: "ホークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC_LV4: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A red Lv.5 standard digivolve target (from a Lv.4 red, cost 3).
    static RED5: CardDef = CardDef {
        number: "T-RED5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A blue (non-red/yellow) Lv.5 → no window.
    static BLUE5: CardDef = CardDef {
        number: "T-BLUE5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A red DNA result (Lv.4 red + Lv.4 yellow → Lv.5 red).
    static RED_DNA: CardDef = CardDef {
        number: "T-RDNA",
        name: "RedDnamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static YEL4: CardDef = CardDef {
        number: "T-YEL4",
        name: "Yel4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Main Phase]: yes → play a [Hawkmon] from hand for free.
    #[test]
    fn start_of_main_plays_hawkmon_free() {
        let reg = Registry::new(vec![&CARD, &HAWKMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing lands on Main → fires the trigger
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "BT16-084"));
        g.players[0].hand = vec!["T-HAWK".into()];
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
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HAWK")),
            "the [Hawkmon] was played from hand for free"
        );
        assert_eq!(c.memory, 5, "free play paid no memory");
    }

    // [Your Turn]: a standard digivolve into a red Digimon → suspend the Tamer, +1 memory. NOT DNA → no -DP.
    #[test]
    fn digivolve_into_red_gains_memory_no_dp() {
        let reg = Registry::new(vec![&CARD, &SRC_LV4, &RED5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT16-084")); // the reactor (unsuspended)
        g.players[0].battle.push(inst(2, "T-SRC")); // the Lv.4 source
        g.players[0].hand = vec!["T-RED5".into()];
        g.players[0].deck = vec!["T-RED5".into()]; // §8-1-3 draw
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
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the Tamer suspended (the cost)"
        );
        // Net memory = −3 (the RED5 digivolve line cost) + 1 (the observer's "gain 1 memory").
        assert_eq!(
            c.memory - before,
            -3 + 1,
            "+1 memory from the suspend (atop the digivolve cost)"
        );
    }

    // [Your Turn] negative: a digivolve into a BLUE Digimon does not open the window.
    #[test]
    fn digivolve_into_blue_no_window() {
        let reg = Registry::new(vec![&CARD, &SRC_LV4, &BLUE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT16-084"));
        g.players[0].battle.push(inst(2, "T-SRC"));
        g.players[0].hand = vec!["T-BLUE5".into()];
        g.players[0].deck = vec!["T-BLUE5".into()];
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
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "no window for a blue result"
        );
    }

    // [Your Turn] DNA: DNA-digivolving into a red Digimon → suspend, +1 memory, and an opponent
    // Digimon gets -3000 DP for the turn.
    #[test]
    fn dna_into_red_gains_memory_and_minus_dp() {
        let reg = Registry::new(vec![&FILLER, &CARD, &RED_DNA, &SRC_LV4, &YEL4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT16-084")); // reactor
        g.players[0].battle.push(inst(2, "T-SRC")); // red Lv.4 source
        g.players[0].battle.push(inst(3, "T-YEL4")); // yellow Lv.4 source
        g.players[0].hand = vec!["T-RDNA".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-2-3 draw
        g.players[1].battle.push(inst(9, "T-OPP")); // the -3000 DP victim (base 5000)
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [2, 3],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&DP_PICK) {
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory - before, 1, "+1 memory from the suspend");
        assert_eq!(
            crate::effective_dp(c, &reg, 9),
            5000 - 3000,
            "the opponent Digimon got -3000 DP"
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
        g.players[1].battle.push(inst(1, "T-FILL"));
        g.players[0].security = vec!["BT16-084".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-084")),
            "the Tamer was played from security for free"
        );
    }

    // The step-1 play is BLOCKED (§15-1-3 effect-play lock on this player), so nothing
    // enters. The return must NOT be scheduled at all — the pre-op forecast used to hand the number
    // the blocked play would have taken to the next card that really enters.
    #[test]
    fn a_blocked_play_schedules_no_return() {
        let reg = Registry::new(vec![&CARD, &HAWKMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing lands on Main → fires the trigger
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.cant_play_digimon_by_effect = Some(0);
        g.players[0].battle.push(inst(1, "BT16-084"));
        g.players[0].hand = vec!["T-HAWK".into()];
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
            vec!["T-HAWK".to_string()],
            "the lock blocked the play — the [Hawkmon] stayed in hand"
        );
        assert!(
            c.pending_future_leaves.is_empty(),
            "nothing was played, so no return is scheduled: {:?}",
            c.pending_future_leaves
        );
    }
    #[test]
    fn real_dna_paid_tamer_debuff_ends_with_current_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.players[owner].battle = vec![
                witness::instance(1, &["BT16-084"]),
                witness::instance(2, &["ST1-07"]),
                witness::instance(3, &["ST3-07"]),
            ];
            game.players[owner].hand = vec!["BT8-015".into()];
            game.players[1 - owner].battle = vec![witness::instance(10, &["BT1-084"])];
            let before = game.memory;
            let mut engine = Engine::new(game, &registry);
            let mut result = witness::act(
                &mut engine,
                &registry,
                Action::DnaDigivolve {
                    player: owner,
                    hand_idx: 0,
                    sources: [2, 3],
                },
            );
            for _ in 0..8 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let answer = match engine.decision().unwrap().kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                    DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![10]),
                    other => panic!("unexpected real DNA decision {other:?}"),
                };
                result = witness::answer(&mut engine, &registry, answer);
            }
            assert_eq!(result, StepResult::Idle);
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .suspended,
                "Q2676: the actual Tamer suspension is paid"
            );
            assert_eq!(
                engine.game().memory,
                before + if owner == 0 { 1 } else { -1 }
            );
            assert_eq!(crate::effective_dp(engine.game(), &registry, 10), 7000);
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert_eq!(
                crate::effective_dp(engine.game(), &registry, 10),
                15000,
                "both Silphymon and the paid Tamer say for this turn"
            );
        }
    }
}
