//! BT16-088 Cody Hida & T.K. Takaishi（火田伊織＆高石タケル） — Tamer / Black·Yellow / play cost 4.
//! [Effect]
//!   [Start of Your Main Phase] You may play 1 [Armadillomon] or [Patamon] from your hand without
//!     paying the cost. At the next end of your opponent's turn, return it to the hand.
//!   [Your Turn] When one of your Digimon digivolves into a black or yellow Digimon, by suspending this
//!     Tamer, gain 1 memory. If DNA digivolving, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q2681 — the Digimon played by [Start of Your Main Phase] IS returned at the end of the
//!   opponent's turn even if it digivolved (only the TOP card returns to hand; the digivolution cards
//!   are trashed). Q2682 — the "＜De-Digivolve 1＞ 1 of your opponent's Digimon" sub-clause does NOT
//!   activate unless you actually pay the "by suspending this Tamer" cost.
//!
//! References: §15-7, §16-12, §8-2.

use crate::card_query::catalog::bt16_088 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_088::DEDIGIV_PICK;
use crate::decision::prompt::catalog::bt16_088::PLAY_GATE;
use crate::decision::prompt::catalog::bt16_088::SUSPEND_GATE;

/// "[Armadillomon] or [Patamon]" in the played card's name — the StartMain play candidate.
fn armadillomon_or_patamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_ARMADILLOMON.matches(&d) || query::NAME_EXACT_PATAMON.matches(&d))
}

fn start_of_main(ctx: &ActivationCtx) -> RunResult {
    let play =
        play_one_card_from_zones_gated(ctx, &[Zone::Hand], armadillomon_or_patamon, &PLAY_GATE)?;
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
        if crate::find_instance(ctx.game, &iid).is_none_or(|(owner, _)| owner != ctx.controller) {
            return false;
        }
        // "into a black OR yellow Digimon" — the NEW top's EFFECTIVE colours.
        let colours = ctx.game.effective_colors(ctx.registry, &iid);
        if !(colours.contains(&Color::Black) || colours.contains(&Color::Yellow)) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 cost = suspend THIS Tamer (Q2682: declining skips the whole rest).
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
                    // "If DNA digivolving, ＜De-Digivolve 1＞ 1 of your opponent's Digimon."
                    if dna
                        && let Some(target) = ctx.pick_digimon_prompt(
                            Filter::opponent_digimon(),
                            false,
                            &DEDIGIV_PICK,
                        )?
                    {
                        ops.push(Op::DeDigivolve {
                            iid: target,
                            max: 1,
                        });
                    }
                    Ok(ops_or_nothing(ops))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT16-088",
    name: "火田伊織＆高石タケル",
    card_type: CardType::Tamer,
    colors: &[Color::Black, Color::Yellow],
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
                "[Start of Your Main Phase] You may play 1 [Armadillomon] or [Patamon] from your hand without paying the cost. At the next end of your opponent’s turn, return it to the hand.",
                "【自分のメインフェイズ開始時】自分の手札から、「アルマジモン」/「パタモン」1枚をコストを支払わずに登場できる。次の相手のターン終了時、そのデジモンを手札に戻す。",
                "【我方主要階段開始時】從我方手牌中，1張「穿山獸」/「巴達獸」不需耗費消耗值即可登場。在下一個對方回合結束時，將該數碼寶貝放回手牌。",
                "【我方的主要阶段开始时】可以从我方的手牌中，不支付费用登场1张“犰狳兽”/“巴达兽”。当下个对方的回合结束时，将该数码宝贝放回到手牌中。",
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
                "[Your Turn] When one of your Digimon digivolves into a black or yellow Digimon, by suspending this Tamer, gain 1 memory. If DNA digivolving, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【自分のターン】自分のデジモンが黒/黄のデジモンに進化したとき、このテイマーをレストさせることで、メモリー+1。ジョグレス進化していたなら、相手のデジモン1体を≪退化1≫。",
                "【我方回合】我方數碼寶貝進化成黑色/黃色數碼寶貝時，使此馴獸師休息，記憶體+1。若進行合體進化，將對方1隻數碼寶貝《退化1》。",
                "【我方的回合】当我方的数码宝贝进化成黑色/黄色数码宝贝时，可将此驯兽师转换为休息状态，并使内存值+1。若进行了合步进化，则将对方的1只数码宝贝《退化1》。",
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

    static PATAMON: CardDef = CardDef {
        number: "T-PATA",
        name: "パタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC_LV4: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLACK5: CardDef = CardDef {
        number: "T-BLK5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A yellow DNA result (black Lv.4 + yellow Lv.4 → yellow Lv.5).
    static YELLOW_DNA: CardDef = CardDef {
        number: "T-YDNA",
        name: "YellowDnamon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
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
    // An opponent Lv.5 Digimon (Lv.4 under it) for the ＜De-Digivolve 1＞ target.
    static OPP_TOP: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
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

    // [Start of Your Main Phase]: yes → play a [Patamon] from hand for free.
    #[test]
    fn start_of_main_plays_patamon_free() {
        let reg = Registry::new(vec![&CARD, &PATAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-088"]));
        g.players[0].hand = vec!["T-PATA".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PATA")),
            "the [Patamon] was played from hand for free"
        );
    }

    // [Your Turn]: standard digivolve into a black Digimon → suspend + 1 memory; NOT DNA → no de-digivolve.
    #[test]
    fn digivolve_into_black_gains_memory_no_dedigivolve() {
        let reg = Registry::new(vec![&CARD, &SRC_LV4, &BLACK5, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT16-088"]));
        g.players[0].battle.push(inst(2, &["T-SRC"]));
        g.players[0].hand = vec!["T-BLK5".into()];
        g.players[0].deck = vec!["T-BLK5".into()];
        g.players[1].battle.push(inst(9, &["T-OPPU", "T-OPPT"])); // Lv.5 over a Lv.4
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
        // Net memory = −3 (the BLACK5 digivolve line cost) + 1 (the observer's "gain 1 memory").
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
            2,
            "no DNA → the opponent's Digimon was not de-digivolved"
        );
    }

    // [Your Turn] DNA: DNA-digivolving into a yellow Digimon → suspend, +1 memory, ＜De-Digivolve 1＞
    // the opponent's Lv.5 (trashes its top, leaving the Lv.4).
    #[test]
    fn dna_into_yellow_dedigivolves_opponent() {
        let reg = Registry::new(vec![
            &FILLER,
            &CARD,
            &YELLOW_DNA,
            &SRC_LV4,
            &YEL4,
            &OPP_TOP,
            &OPP_UNDER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT16-088"]));
        g.players[0].battle.push(inst(2, &["T-SRC"])); // black Lv.4
        g.players[0].battle.push(inst(3, &["T-YEL4"])); // yellow Lv.4
        g.players[0].hand = vec!["T-YDNA".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(9, &["T-OPPU", "T-OPPT"])); // opp Lv.5 over a Lv.4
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
            if d.prompt.label.as_ref() == Some(&DEDIGIV_PICK) {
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
        assert_eq!(c.memory - before, 1, "+1 memory");
        let opp = c.players[1].battle.iter().find(|i| i.iid == 9).unwrap();
        assert_eq!(opp.stack().len(), 1, "the Lv.5 top was de-digivolved away");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OPPU"),
            "the Lv.4 remains the top"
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
        g.players[0].security = vec!["BT16-088".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-088")),
            "the Tamer was played from security for free"
        );
    }

    // The step-1 play is BLOCKED (§15-1-3 effect-play lock), so nothing enters and no
    // return is scheduled against the number the blocked play would have taken.
    #[test]
    fn a_blocked_play_schedules_no_return() {
        let reg = Registry::new(vec![&CARD, &PATAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.cant_play_digimon_by_effect = Some(0);
        g.players[0].battle.push(inst(1, &["BT16-088"]));
        g.players[0].hand = vec!["T-PATA".into()];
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
            vec!["T-PATA".to_string()],
            "the lock blocked the play — the [Patamon] stayed in hand"
        );
        assert!(
            c.pending_future_leaves.is_empty(),
            "nothing was played, so no return is scheduled: {:?}",
            c.pending_future_leaves
        );
    }
}
