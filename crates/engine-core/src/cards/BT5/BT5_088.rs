//! BT5-088 Sora Takenouchi & Joe Kido（武之内空＆城戸丈） — Blue Tamer, play cost 4.
//! Effect: [Start of Your Turn] If your opponent has a Digimon with no digivolution cards in play,
//!           gain 2 memory.
//!         [Your Turn] When you attack with a blue Digimon, you may suspend this Tamer to trash up
//!           to 2 digivolution cards from the bottom of 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_088::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt5_088::TARGET_PICK;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::opponent_digimon().max_digivolution_cards(0))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid, .. } = ctx.event.clone() else {
        return false;
    };
    top_card_def(ctx.game, ctx.registry, iid)
        .is_some_and(|d| d.is_digimon() && d.has_color(Color::Blue))
}

const WHEN_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended. §15-7-5: an opponent with
        // no Digimon just leaves the trash half with nothing to do.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            // ja「下から2枚まで破棄する」 — an "up to", so one card leaving is a complete trash
            // (ruling 82).
            Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
                iid: target,
                count: Declared::UpTo(2),
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT5-088",
    name: "武之内空＆城戸丈",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If your opponent has a Digimon with no digivolution cards in play, gain 2 memory.",
                "【自分のターン開始時】進化元を持たない相手のデジモンがいるとき、メモリーを+2する。",
                "【我方回合開始時】場上存在對方未持有進化元的數碼寶貝時，記憶體+2。",
                "【我方的回合开始时】当对方场上存在没有进化源的数码宝贝时，内存值+2。",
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
                "[Your Turn] When you attack with a blue Digimon, you may suspend this Tamer to trash up to 2 digivolution cards from the bottom of 1 of your opponent's Digimon.",
                "【自分のターン】青の自分のデジモンがアタックしたとき、このテイマーをレストさせることで、相手のデジモン1体の進化元を、下から2枚まで破棄する。",
                "【我方回合】我方的藍色數碼寶貝攻擊時，使此馴獸師休息，並將對方1隻數碼寶貝的進化元卡，從最下面廢除至多2張。",
                "【我方的回合】当我方的蓝色数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并丢弃对方1只数码宝贝最下方的最多2张进化源。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &WHEN_YOU_ATTACK_STAGES,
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

    static BLUE: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }
    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // box2: attacking with a blue Digimon suspends the Tamer and trashes 2 bottom digivolution cards.
    #[test]
    fn attack_blue_trashes_two_bottom_digivolution() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "BT5-088")); // the Tamer (unsuspended)
        let mut atk = on_field(2, "T-BLU");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // Opponent Digimon over 2 digivolution cards (EGG, FOE-dv) + top.
        g.players[1]
            .battle
            .push(stack_of(10, &["T-EGG", "T-FOE", "T-BLU"]));
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer suspended"
        );
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            foe.stack(),
            vec!["T-BLU".to_string()],
            "2 bottom digivolution cards trashed"
        );
    }

    // Regression: "attack with a blue Digimon" is the attacker's CURRENT colour. A
    // printed-red attacker an effect made blue (§2-2 gained colour, Q1728) IS a blue Digimon —
    // the gate is offered. (The printed read answered "red" and stayed silent.)
    #[test]
    fn attack_with_a_digimon_that_is_blue_only_by_effect_offers_the_cost() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "BT5-088"));
        let mut atk = on_field(2, "T-FOE"); // printed RED
        atk.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(atk);
        g.players[1]
            .battle
            .push(stack_of(10, &["T-EGG", "T-FOE", "T-BLU"]));
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true), Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("tamer")
                .suspended,
            "the attacker is blue NOW, so the Tamer's cost was offered and paid"
        );
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe");
        assert_eq!(foe.stack(), vec!["T-BLU".to_string()]);
    }

    // §15-7-5 (ruling 99): the suspend is offered with an empty opponent board — the trash half
    // then finds nothing. The Tamer really suspends and no §15-7-2 line is emitted.
    #[test]
    fn the_suspend_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "BT5-088")); // the Tamer, unsuspended
        let mut atk = on_field(2, "T-BLU");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // The opponent fields nothing.
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision,
            "the suspend cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(Answer::Bool(true));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // box #2 [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-FOE")); // attacker
        g.players[0].security = vec!["BT5-088".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT5-088".to_string()]),
            "the Tamer entered the field for free from security"
        );
    }

    // box1: start of turn gains 2 memory when the opponent has a no-digivolution Digimon.
    #[test]
    fn start_of_turn_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT5-088"));
        g.players[1].battle.push(on_field(10, "T-FOE")); // no digivolution cards
        g.players[0].deck = vec!["D".into()];
        let mut e = Engine::new(g, &reg);
        // §6-2-1-1: advancing the Unsuspend phase fires [Start of Your Turn] FIRST (BT4-096 idiom).
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            crate::memory_from(e.committed(), 0) >= 2,
            "gained 2 memory at start of turn"
        );
    }

    // §15-7-2: the suspend is the whole cost and the digivolution-card trash is what it buys.
    // That split is what makes an unpaid suspend buy nothing, so it is asserted on the outcome.
    #[test]
    fn the_suspend_is_the_gate_and_the_trash_is_what_it_buys() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "BT5-088"));
        g.players[0].battle.push(on_field(2, "T-BLU"));
        g.players[1]
            .battle
            .push(stack_of(10, &["T-EGG", "T-FOE", "T-BLU"]));
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Iids(vec![10]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT5-088".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 2,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenYouAttack,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) =
            CARD.effects[1].test_run(&ctx).expect("no pause")
        else {
            panic!("the by-suspending box pays before it trashes");
        };
        assert!(
            matches!(cost.as_slice(), [crate::OpData::Suspend { iid: 1 }]),
            "the suspend is the whole cost: {cost:?}"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-7-4/-5: an unpayable suspend is never offered, so the box asks nothing and the
    // digivolution cards stay.
    #[test]
    fn a_suspend_locked_tamer_trashes_nothing_and_says_so() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(suspend_locked(on_field(1, "BT5-088")));
        let mut atk = on_field(2, "T-BLU");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1]
            .battle
            .push(stack_of(10, &["T-EGG", "T-FOE", "T-BLU"]));
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut asked = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("d");
            asked |= d.prompt.label.as_ref() == Some(&SUSPEND_GATE);
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(!asked, "an unpayable suspend cost is never offered");
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("the Tamer")
                .suspended
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("the foe")
                .stack()
                .len(),
            3,
            "no digivolution card left for a cost that was not paid"
        );
    }
}
