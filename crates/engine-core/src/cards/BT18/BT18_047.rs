//! BT18-047 Arbormon（アルボルモン） — Digimon / Green / Lv.4 / DP 5000 / play cost 5 / Hybrid / Variable / [Cyborg].
//! Digivolve: Green Lv.3: Cost 2. (Also onto a green Tamer, see spirit.)
//! Effect: [Special Digivolution Condition] [Digivolve] [Petaldramon]: Cost 0
//!         [On Play] [When Digivolving] By suspending 1 of your green Digimon, suspend 1 of your
//!           opponent's Digimon or Tamers.
//!         (Rule) Trait: Has [Vegetation] Type.
//! Inherited: [When Attacking] [Once Per Turn] Suspend 1 of your opponent's Digimon.
//! Security: (none)
//! Q&A: Q2973-2975/Q6614-6616 — digivolving from a Tamer (the colour spirit / the named line) does NOT
//!   treat the Tamer as a Digimon; the bonus draw still happens; can't attack the turn the Tamer was
//!   played; the Tamer placed under is a digivolution card conferring its INHERITED effects.
//!
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_047::INH_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt18_047::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt18_047::SUSPEND_GREEN_PICK;
use crate::decision::prompt::catalog::bt18_047::SUSPEND_OPP_PICK;

const ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SUSPEND_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            // §15-7 cost candidates: your green UNSUSPENDED Digimon. (A suspended one can't be suspended.)
            let cost_cands: Vec<Iid> =
                ctx.all_digimons(Filter::your_digimon().color(Color::Green).suspended(false));
            // §15-7-4: paying the cost is the player's choice, so the gate is the run's first question.
            // §15-7-5: an opponent with nothing to suspend is the benefit being empty — it does not
            // withhold the offer, and accepting suspends the green Digimon all the same.
            if cost_cands.is_empty() {
                return Vec::new();
            }
            cost_cands
        },
        prompt: &SUSPEND_GREEN_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        // §15-7-2 / §15-8-3-7: the targets are read, and chosen, on the post-cost board.
        let target_cands = opponent_digimon_or_tamer(ctx);
        if target_cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(target) = ctx
            .pick_from_iids_prompt(target_cands, 1, 1, &SUSPEND_OPP_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
    }),
});

/// inherited `[When Attacking][OPT]`: suspend 1 opponent Digimon.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &INH_SUSPEND_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Suspend { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-047",
    name: "アルボルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Petaldramon]: Cost 0 (Digimon name_exact).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ペタルドラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    attribute: Attribute::Variable,
    rule_traits: &["植物型"],
    // Printed green Tamer line: cost 2 (Q2973).
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: Some(Color::Green),

        cost: SpiritCost::PrintedLine,
        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Suspend 1 of your opponent's Digimon.",
                "【アタック時】[ターンに1回]相手のデジモン1体をレストさせる。",
                "【攻擊時】［每回合1次］使對方1隻數碼寶貝休息。",
                "【攻击时】[每回合1次]将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By suspending 1 of your green Digimon, suspend 1 of your opponent's Digimon or Tamers.",
                "【登場時】【進化時】緑の自分のデジモン1体をレストさせることで、相手のデジモン/テイマー1体をレストさせる。",
                "【登場時】【進化時】使我方1隻綠色數碼寶貝休息，並使對方1隻數碼寶貝/馴獸師休息。",
                "【登场时】【进化时】可将我方的1只绿色数码宝贝转换为休息状态，并将对方的1只数码宝贝/驯兽师转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_target_public_play_pays_green_suspension_before_the_rested_target() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            game.players[owner].hand = vec!["BT18-047".into()];
            let mut engine = Engine::new(game, &registry);
            let mut step = witness::act(
                &mut engine,
                &registry,
                Action::PlayFromHand {
                    player: owner,
                    idx: 0,
                },
            );
            for _ in 0..4 {
                if step != StepResult::AwaitDecision
                    || engine.decision().unwrap().prompt.label.as_ref()
                        == Some(SUSPEND_OPP_PICK.text())
                {
                    break;
                }
                let question = engine.decision().unwrap();
                let answer = match question.kind.selection_kind() {
                    DecisionKind::ChooseDigimon { options, .. } => {
                        assert_eq!(options, &vec![100]);
                        Answer::Iids(vec![100])
                    }
                    DecisionKind::Confirm | DecisionKind::YesNo => Answer::Bool(true),
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    other => panic!("unexpected green suspension payment {other:?}"),
                };
                step = witness::answer(&mut engine, &registry, answer);
            }
            assert_eq!(step, StepResult::AwaitDecision);
            witness::assert_iid_pick(&engine, SUSPEND_OPP_PICK.text(), &[10, 11]);
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 100 && i.suspended)
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
            assert_eq!(engine.committed().memory.abs(), 5);
        }
    }

    #[test]
    fn resting_target_public_attack_keeps_tamers_out_of_the_inherited_pool() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            game.players[owner].battle = vec![witness::instance(1, &["BT18-047", "BT25-056"])];
            game.players[1 - owner].battle[1] = witness::instance(11, &["ST1-03"]);
            game.players[1 - owner]
                .battle
                .push(witness::instance(12, &["ST1-12"]));
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Player,
                },
            );
            assert_eq!(
                witness::default_pending_order(&mut engine, &registry, step),
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, INH_SUSPEND_PICK.text(), &[10, 11]);
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .filter(|i| i.iid == 11 || i.iid == 12)
                    .all(|i| !i.suspended)
            );
            assert_eq!(engine.committed().players[1 - owner].security.len(), 3);
        }
    }

    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: suspend a SECOND green Digimon (the cost) → suspend an opponent Digimon.
    #[test]
    fn when_digivolving_suspends_cost_and_opponent() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        // The digivolving source (becomes Arbormon, iid 1) is a green Lv.3.
        g.players[0].battle.push(inst(1, &["T-G3"], false));
        // A SECOND green Digimon (iid 2) to pay the suspend cost.
        g.players[0].battle.push(inst(2, &["T-G3"], false));
        g.players[0].hand = vec!["BT18-047".into()];
        g.players[0].deck = vec!["T-G3".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&2) && !options.contains(&20) =>
                {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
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
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the green cost Digimon was suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended"
        );
    }

    // effect[0] [On Play]: same body, driven via a direct play from hand.
    #[test]
    fn on_play_suspends_cost_and_opponent() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-047".into()];
        g.players[0].battle.push(inst(2, &["T-G3"], false)); // the cost source
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&2) && !options.contains(&20) =>
                {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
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
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the green cost Digimon was suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended from [On Play]"
        );
    }

    // §15-7-5: with nothing on the other side to suspend, the mandatory cost is STILL paid — the
    // green Digimon is suspended and no "processing condition unmet" is reported.
    #[test]
    fn the_cost_is_paid_with_no_opponent_to_suspend() {
        let reg = Registry::new(vec![&CARD, &GREEN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-047".into()];
        g.players[0].battle.push(inst(2, &["T-G3"], false)); // the cost source
        // p1 has nothing to suspend.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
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
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // §15-7-4: declining the gate suspends nothing — not the green cost, not the opponent.
    #[test]
    fn declining_the_suspend_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-047".into()];
        g.players[0].battle.push(inst(2, &["T-G3"], false)); // a payable cost
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the green cost Digimon was not suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .is_some_and(|i| !i.suspended),
            "the opponent Digimon was not suspended"
        );
    }

    // effect[2] inherited [When Attacking][OPT]: suspend 1 opponent Digimon.
    #[test]
    fn inherited_when_attacking_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // Arbormon buried under a top (ActiveAt::Inherited needs it NOT be its own top).
        g.players[0]
            .battle
            .push(inst(1, &["BT18-047", "T-G3"], false));
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended by the inherited box"
        );
    }

    // No OTHER green Digimon (the source becomes green only after the op applies; the run sees the
    // pre-op RED source) → the cost is unpayable → the box does nothing (opponent stays unsuspended).
    #[test]
    fn does_nothing_without_green_cost() {
        let reg = Registry::new(vec![&CARD, &RED3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R3"], false)); // a RED source, no green Digimon on board
        g.players[0].hand = vec!["BT18-047".into()];
        g.players[0].deck = vec!["T-R3".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .is_some_and(|i| !i.suspended),
            "no green cost available → opponent not suspended"
        );
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "Spirit Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SPIRIT_FILL: CardDef = CardDef {
            number: "T-SFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn tamer_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &SPIRIT_TAMER, &SPIRIT_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT18-047".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            // The gate, then the cost pick: §15-7-5 offers "by suspending 1 of your green Digimon"
            // even with nothing on the other side, and Arbormon itself is the only candidate.
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![1]))))],
        );
        let c = e.committed();
        assert_eq!(c.memory, 12 - 2, "the spirit line cost 2");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-047"),
            "the Hybrid stacked onto the Tamer"
        );
    }
}
