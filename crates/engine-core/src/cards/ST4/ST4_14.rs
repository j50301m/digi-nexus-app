//! ST4-14 Izzy Izumi（泉光子郎） — Green Tamer, play cost 2.
//! Effect: [Your Turn] When one of your opponent's Digimon becomes suspended, you may
//!         suspend this Tamer to gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: §1-3-3, §15-7, §15-9.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st4_14::SUSPEND_GATE;

const IZZY_REACT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // [Your Turn] When one of your OPPONENT's Digimon becomes suspended. The M-E
        // `Event::Suspended` broadcast fires for ANY instance, so re-apply the printed gate
        // here: the suspended instance must be an OPPONENT's (`owner != controller`) **Digimon**
        // (§4-3-1 a field Digi-Egg counts; a Tamer does NOT), on the controller's own turn.
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        if !members.iter().any(|m| {
            m.owner != ctx.controller && m.facts.is_digimon && ctx.game.turn() == ctx.controller
        }) {
            return false;
        }
        let tamer_suspended = (0..2usize)
            .flat_map(|__seat| ctx.game.battle(__seat))
            .any(|i| i.iid() == me && i.suspended());
        if tamer_suspended {
            return false;
        }
        // §15-9 "you may": optional.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST4-14",
    name: "泉光子郎",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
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
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your opponent's Digimon becomes suspended, you may suspend this Tamer to gain 1 memory.",
                "【自分のターン】相手のデジモンがレストしたとき、このテイマーをレストさせることで、メモリーを+1する。",
                "【我方回合】對方的數碼寶貝休息時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当对方的数码宝贝转换为休息状态时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &IZZY_REACT_STAGES,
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

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    // A Green [Main] Option that suspends 1 opponent Digimon (drives the M-E trigger). Its
    // §4-22 green requirement is met by Izzy itself (a Green Tamer in play).
    fn suspend_opp(ctx: &Ctx) -> RunResult {
        let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
        Ok(crate::OutcomeData::Sequence(
            t.into_iter()
                .map(|iid| crate::OpData::Suspend {
                    iid: ctx.game.test_reference(iid),
                })
                .collect(),
        ))
    }
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspmon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| suspend_opp(ctx),
        })],
        ..CardDef::EMPTY
    };

    // A Green [Main] Option that suspends 1 opponent field card of ANY type (Digimon OR
    // Tamer) — lets the Tamer-gate test drive a suspend on an opponent's Tamer.
    fn suspend_any(ctx: &Ctx) -> RunResult {
        let f = crate::FilterData::opponent_digimon().card_type(None);
        let t = ctx.pick_digimon(f, false)?;
        Ok(crate::OutcomeData::Sequence(
            t.into_iter()
                .map(|iid| crate::OpData::Suspend {
                    iid: ctx.game.test_reference(iid),
                })
                .collect(),
        ))
    }
    static SUSPEND_ANY: CardDef = CardDef {
        number: "T-SANY",
        name: "Sanymon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| suspend_any(ctx),
        })],
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTMR",
        name: "Otmrmon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn tamer(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // p0 has Izzy (iid 2) + plays SUSPENDER on p1's only Digimon (iid 10). Returns the engine
    // paused on Izzy's "you may" (or Idle if Izzy didn't trigger).
    fn play_suspender(izzy_suspended: bool, turn: Pid) -> (Registry, Game) {
        let reg = Registry::new(vec![&CARD, &OPP, &SECOPT, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = turn;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3; // p0 side; +1 from Izzy stays on p0's side
        g.players[0].battle.push(tamer(2, "ST4-14", izzy_suspended)); // Izzy
        g.players[0].hand = vec!["T-SUSP".into()];
        g.players[1].battle.push(tamer(10, "T-OPP", false)); // opponent Digimon (sole ⇒ forced)
        (reg, g)
    }

    #[test]
    fn gains_memory_when_opponent_suspended_on_your_turn() {
        let (reg, g) = play_suspender(false, 0);
        let mut e = Engine::new(g, &reg);
        // SUSPENDER prompts for its (forced) sole opponent target first, then Izzy's "you may".
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        ); // suspend target
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // pay: suspend Izzy
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        ); // Izzy suspended
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        ); // target suspended
        assert_eq!(c.memory, 4); // started 3, +1 from Izzy
    }

    #[test]
    fn a_prohibited_suspend_gains_no_memory_cannot_be_chosen() {
        let (reg, mut g) = play_suspender(false, 0);
        // §15-7-4: a prohibited suspension cannot be chosen as the cost.
        if let Some(izzy) = g.players[0].battle.iter_mut().find(|i| i.iid == 2) {
            izzy.buffs_mut().push(Buff::rule(
                BuffKind::Restrict(Restriction::Suspend),
                crate::DurationData::ThisTurn,
            ));
        }
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, before);
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended)
        );
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("ST4-14")
            )),
            "no failed-payment log without a payment attempt: {:?}",
            e.events()
        );
    }

    #[test]
    fn declining_gains_nothing() {
        let (reg, g) = play_suspender(false, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        ); // suspend target
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        ); // Izzy NOT suspended
        assert_eq!(c.memory, 3); // unchanged
    }

    #[test]
    fn already_suspended_tamer_cannot_pay_so_no_trigger() {
        // §15-7-2: Izzy already suspended ⇒ the "by suspending" cost is unpayable ⇒ no
        // memory and no "you may" prompt at all.
        let (reg, g) = play_suspender(true, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Sole opponent Digimon (iid 10) is the forced suspend target; Izzy can't pay ⇒ no
        // further "you may" decision.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(e.committed().memory, 3); // no memory gained
    }

    #[test]
    fn opponent_tamer_suspend_does_not_trigger() {
        // Oracle: "opponent's **Digimon** becomes suspended" — a suspended opponent TAMER
        // must NOT trigger Izzy (the broadcast Event::Suspended fires for any instance, so
        // the handler re-applies the Digimon gate). p0 suspends p1's sole field card, a Tamer.
        let reg = Registry::new(vec![&CARD, &OPP_TAMER, &SUSPEND_ANY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(tamer(2, "ST4-14", false)); // Izzy (§4-22 green source)
        g.players[0].hand = vec!["T-SANY".into()];
        g.players[1].battle.push(tamer(10, "T-OTMR", false)); // opponent TAMER (sole ⇒ forced)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Sole opponent field card (the Tamer iid 10) is the forced suspend target; the
        // suspended instance is a Tamer ⇒ no Izzy "you may".
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        ); // Tamer did suspend
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        ); // Izzy NOT suspended
        assert_eq!(c.memory, 3); // no memory gained
    }

    #[test]
    fn your_turn_gate_blocks_on_opponents_turn() {
        // [Your Turn]: the opponent's Digimon suspends on the OPPONENT's turn ⇒ Izzy does
        // not trigger. p1 (turn player) attacks with its Digimon → its attacker suspends
        // (owner = p1, an opponent of Izzy's controller), but it isn't p0's turn.
        let reg = Registry::new(vec![&CARD, &OPP, &SECOPT]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // p1 side
        g.players[0].battle.push(tamer(2, "ST4-14", false)); // p0 Izzy
        g.players[1].battle.push(tamer(1, "T-OPP", false)); // p1's attacker
        g.players[0].security = vec!["T-OPT".into()]; // p1 attacks p0's player → resolves cleanly
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle // no Izzy "you may" — the [Your Turn] gate stops it
        );
        assert_eq!(e.committed().memory, -3); // no memory gained by p0
    }

    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    #[test]
    fn security_plays_the_tamer_for_free() {
        // [Security]: checking Izzy plays it to the field for free (A4) — suppressing the trash.
        let reg = Registry::new(vec![&CARD, &ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(tamer(1, "T-ATK", false)); // p0 attacker (a Digimon)
        g.players[1].security = vec!["ST4-14".into()]; // Izzy as the defender's only security card
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // played as a Tamer onto the defender's field, consumed from security, not trashed.
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST4-14".to_string()])
        );
        assert!(c.players[1].security.is_empty());
        assert!(!c.players[1].trash.iter().any(|x| x == "ST4-14"));
    }
}
