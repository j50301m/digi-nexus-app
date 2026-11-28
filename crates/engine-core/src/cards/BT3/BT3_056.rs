//! BT3-056 Ceresmon（ケレスモン） — Green Digimon, Lv.6, DP 12000, play cost 12, [Shaman]/[Olympos XII], Data.
//! Digivolve: Green Lv.5: Cost 5.
//! Effect: ＜Digisorption -3＞ (When one of your Digimon digivolves into this card from your hand, you
//!         may suspend 1 of your Digimon to reduce the memory cost of the digivolution by 3.)
//!         [Your Turn][Once Per Turn] When suspending Digimon for a ＜Digisorption＞ skill, you may
//!         suspend your opponent's Digimon instead.
//! Inherited: (none)
//! Security: (none)
//!
//! Q4703: only a copy already in the battle area provides the permission.
//! §15-14-1: each copy has one permission use per turn, even if suspension fails.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_056::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt3_056::SUSPEND_PICK;

fn digisorption_3(ctx: &IncomingDigivolutionCtx) -> RunResult {
    digisorption(ctx, 3, &SUSPEND_GATE, &SUSPEND_PICK)
}

fn permit_opponent_suspend(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::PermitOpponentDigisorption))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-056",
    name: "ケレスモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 5,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::SHAMAN, crate::TypeTrait::OLYMPOS_XII],
    // M4: ＜Digisorption -3＞ detection icon (presence-only; behaviour = `WouldDigivolve`).
    properties: &[Property::Digisorption(-3)],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Digisorption -3＞ (When one of your Digimon digivolves into this card from your hand, you may suspend 1 of your Digimon to reduce the memory cost of the digivolution by 3.)",
                "≪吸収進化-3≫（自分のデジモンが手札のこのカードに進化するとき、自分のデジモン1体をレストさせることで、支払う進化コストを-3する）",
                "《吸收進化-3》（將我方的數碼寶貝進化為手牌中這張卡片時，使我方1隻數碼寶貝休息，並耗費進化消耗值-3）",
                "《吸收进化-3》（当我方数码宝贝将要进化成手牌中的此卡牌时，可将我方的1只数码宝贝转换为休息状态，并使需支付的进化费用-3）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】[每回合1次]",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When suspending Digimon for a ＜Digisorption＞ skill, you may suspend your opponent's Digimon instead.",
                "【自分のターン】[ターンに1回]自分の≪吸収進化≫でレストさせるデジモンを相手のデジモンにできる。",
                "【我方回合】[每回合1次]我方因《吸收進化》而休息的數碼寶貝可當成對方的數碼寶貝。",
                "【我方的回合】[每回合1次]我方发动《吸收进化》效果需转换为休息状态的数码宝贝可以是对方的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| digisorption_3(ctx),
        }),
        Effect::new(
            When::WouldSuspendForDigisorption,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| permit_opponent_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.5 source the player digivolves into Ceresmon (paying via the ＜Digisorption＞ window).
    static GREEN_LV5: CardDef = CardDef {
        number: "T-GLV5",
        name: "Greenlv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A live widener: a green Lv.6 carrying the NEW-7 flag but NO ＜Digisorption＞ of its own (so only
    // the in-hand BT3-056 ＜Digisorption＞ fires — one reduction, easy to assert). Mirrors Ceresmon's
    // permission without a second overlapping window.
    static WIDENER: CardDef = CardDef {
        effects: &[Effect::new(
            When::WouldSuspendForDigisorption,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| permit_opponent_suspend(ctx),
            },
        )],
        number: "T-WIDEN",
        name: "Widenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    // NEW-7: with a live `digisorption_may_suspend_opponent` source (Ceresmon's permission) in play,
    // a ＜Digisorption＞ suspend cost offers the OPPONENT's Digimon. The player suspends the opponent's
    // (iid 10) to reduce the digivolve cost by 3. Revert the NEW-7 widen and only your own are offered.
    #[test]
    fn digisorption_may_suspend_opponent_with_live_ceresmon() {
        let reg = Registry::new(vec![&CARD, &GREEN_LV5, &WIDENER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // Ceresmon digivolve cost 5; the −3 makes it 2
        g.next_iid = 20;
        // A live widener on p0 (offers the opponent-suspend permission on p0's turn).
        g.players[0].battle.push(inst(1, &["T-WIDEN"]));
        // A green Lv.5 to digivolve into Ceresmon (the single ＜Digisorption＞ target).
        g.players[0].battle.push(inst(2, &["T-GLV5"]));
        g.players[0].hand = vec!["BT3-056".into()];
        // An opponent Digimon to suspend as the cost.
        g.players[1].battle.push(inst(10, &["T-GLV5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        // Verify the suspend pool INCLUDES the opponent's iid 10 (the NEW-7 widen), then pick it.
        let mut picked_opponent = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10),
                        "the opponent's Digimon is an offered suspend target"
                    );
                    picked_opponent = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert!(picked_opponent, "the widened pool was presented");
        let c = e.committed();
        // The opponent's Digimon (iid 10) was suspended (the paid cost).
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        // Cost 5 − 3 = 2: memory 5 → 3.
        assert_eq!(crate::memory_from(c, 0), 3);
    }

    // Without a live Ceresmon, the ＜Digisorption＞ suspend pool is your own Digimon only. (Here the
    // ONLY Ceresmon is the in-hand digivolve target; the live board has no `digisorption_may_suspend_opponent`
    // source until the digivolution completes, and the pool is sampled BEFORE that, so the opponent
    // is NOT offered.)
    #[test]
    fn no_opponent_suspend_without_a_live_ceresmon() {
        let reg = Registry::new(vec![&CARD, &GREEN_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        // A green Lv.5 to digivolve into Ceresmon; NO Ceresmon yet on the field.
        g.players[0].battle.push(inst(2, &["T-GLV5"]));
        g.players[0].battle.push(inst(3, &["T-GLV5"])); // a second own Digimon to suspend
        g.players[0].hand = vec!["BT3-056".into()];
        g.players[1].battle.push(inst(10, &["T-GLV5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&10),
                        "the opponent is NOT offered without a live Ceresmon"
                    );
                    e.answer_choice(Answer::Iids(vec![3])) // suspend our own
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
    }

    // ── : the NEW-7 widened pick meets §15-15-5 ───────────────────────────────────────
    //
    // The board every test below runs on, built from REAL cards: a live BT3-056 on p0 (the NEW-7
    // permission), a green Lv.5 to digivolve into a SECOND BT3-056 in hand (the ＜Digisorption -3＞),
    // a spare own Digimon (iid 3), the opponent's EX5-074 Fanglongmon (iid 10, "[All Turns] This
    // Digimon isn't affected by the effects of your opponent's Digimon") and a plain opponent
    // Digimon (iid 11). Memory 9 so BOTH outcomes stay on p0's side (9−2 = 7 with the reduction,
    // 9−5 = 4 without) — a run that ends the turn would resolve entirely different processing.
    fn immunity_board() -> (Registry, Game) {
        let fanglongmon = crate::cards::card("EX5-074").expect("EX5-074 registered");
        let reg = Registry::new(vec![&CARD, &GREEN_LV5, fanglongmon]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 9;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT3-056"])); // the live NEW-7 permission
        g.players[0].battle.push(inst(2, &["T-GLV5"])); // the digivolve source
        g.players[0].battle.push(inst(3, &["T-GLV5"])); // a spare own suspend target
        g.players[0].hand = vec!["BT3-056".into()];
        g.players[0].deck = vec!["T-GLV5".into(); 3]; // §8-1-3 draws 1 — don't deck out
        g.players[1].battle.push(inst(10, &["EX5-074"])); // immune to p0's Digimon effects
        g.players[1].battle.push(inst(11, &["T-GLV5"])); // a plain opponent target
        (reg, g)
    }

    /// Digivolve iid 2 into the in-hand BT3-056, answering the ＜Digisorption＞ gate with yes and its
    /// suspend pick with `suspend`. Bounded (a stalled question would otherwise spin forever) and
    /// asserts the run reached `Idle`, so the returned `committed()` is the POST-action board
    /// rather than the pre-action one.
    fn run_digisorption(reg: &Registry, g: Game, suspend: crate::Iid) -> Game {
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        for _ in 0..8 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![suspend])),
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle, "the digivolution ran to completion");
        e.committed().clone()
    }

    /// The candidate set the ＜Digisorption＞ suspend pick OFFERS, read at the pause itself — the
    /// run is abandoned there, so no board is read while the engine is still `AwaitDecision`.
    fn offered_suspend_pool(reg: &Registry, g: Game) -> Vec<crate::Iid> {
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        for _ in 0..8 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    r = e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => return options,
                other => panic!("unexpected {other:?}"),
            }
        }
        panic!("the ＜Digisorption＞ suspend pick never came up")
    }

    fn suspended(g: &Game, p: Pid, iid: crate::Iid) -> bool {
        g.players[p]
            .battle
            .iter()
            .find(|i| i.iid == iid)
            .is_some_and(|i| i.suspended)
    }

    // §15-7-4: an optional cost must be executable before it can be chosen.
    #[test]
    fn immune_opponent_digimon_cannot_pay_a_suspend_cost() {
        let (reg, g) = immunity_board();
        let offered = offered_suspend_pool(&reg, g);
        assert!(!offered.contains(&10));
        assert!(offered.contains(&11));
    }

    #[test]
    fn an_unpayable_suspend_answer_keeps_the_payment_question() {
        let (reg, g) = immunity_board();
        let mut e = Engine::new(g, &reg);
        start_absorption(&mut e, 2, true);
        let before = serde_json::to_string(&e.snapshot()).unwrap();
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(serde_json::to_string(&e.snapshot()).unwrap(), before);
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        assert!(!suspended(e.committed(), 1, 10));
        assert!(suspended(e.committed(), 1, 11));
        assert_eq!(e.committed().memory, 7);
    }

    // The control: the SAME widened pick against a plain opponent Digimon still suspends it and
    // still takes the −3 (9 − 2 = 7). Guards against fixing the immunity case by breaking NEW-7.
    #[test]
    fn suspending_a_plain_opponent_digimon_still_reduces() {
        let (reg, g) = immunity_board();
        let c = run_digisorption(&reg, g, 11);
        assert!(suspended(&c, 1, 11), "a plain opponent Digimon suspends");
        assert_eq!(crate::memory_from(&c, 0), 7, "cost 5 − 3 = 2 was paid");
    }

    // The ordinary path is untouched: an OWN suspend pick pays and reduces exactly as before, even
    // with an immune Digimon on the board (§15-1-3 scopes these immunities to the holder's
    // opponent's effects, so the new gate cannot fire on your own Digimon).
    #[test]
    fn own_suspend_pick_is_unaffected_by_the_immunity_gate() {
        let (reg, g) = immunity_board();
        let c = run_digisorption(&reg, g, 3);
        assert!(suspended(&c, 0, 3), "your own Digimon suspends");
        assert_eq!(crate::memory_from(&c, 0), 7, "cost 5 − 3 = 2 was paid");
    }

    #[test]
    fn one_ceresmon_cannot_supply_two_opponent_suspends_in_one_turn() {
        let reg = Registry::new(vec![
            &CARD,
            crate::cards::card("ST4-08").unwrap(),
            crate::cards::card("BT2-047").unwrap(),
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 9;
        g.next_iid = 20;
        g.players[0].battle = vec![
            inst(1, &["BT3-056"]),
            inst(2, &["ST4-08"]),
            inst(3, &["ST4-08"]),
        ];
        g.players[0].hand = vec!["BT2-047".into(), "BT2-047".into()];
        g.players[0].deck = vec!["ST4-08".into(); 6];
        g.players[1].battle = vec![inst(10, &["ST4-08"]), inst(11, &["ST4-08"])];
        let mut e = Engine::new(g, &reg);
        for (target, opponent) in [(2, 10), (3, 11)] {
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target,
            });
            for _ in 0..12 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone()
                {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        if target == 3 {
                            assert!(
                                !options.contains(&11),
                                "one Ceresmon's permission was already used this turn"
                            );
                        }
                        let choice = if options.contains(&opponent) {
                            opponent
                        } else {
                            target
                        };
                        e.answer_choice(Answer::Iids(vec![choice]))
                    }
                    other => panic!("unexpected {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
        }
        assert!(suspended(e.committed(), 1, 10));
        assert!(!suspended(e.committed(), 1, 11));
    }
    fn repeated_board() -> (Registry, Game) {
        let reg = Registry::new(vec![
            &CARD,
            crate::cards::card("ST4-08").unwrap(),
            crate::cards::card("BT2-047").unwrap(),
            crate::cards::card("EX5-074").unwrap(),
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].battle = vec![
            inst(1, &["BT3-056"]),
            inst(2, &["ST4-08"]),
            inst(3, &["ST4-08"]),
            inst(4, &["ST4-08"]),
        ];
        g.players[0].hand = vec!["BT2-047".into(); 3];
        g.players[0].deck = vec!["ST4-08".into(); 8];
        g.players[1].deck = vec!["ST4-08".into(); 8];
        g.players[1].battle = vec![
            inst(10, &["ST4-08"]),
            inst(11, &["ST4-08"]),
            inst(12, &["ST4-08"]),
        ];
        (reg, g)
    }

    fn start_absorption(e: &mut Engine<'_>, target: crate::Iid, accept: bool) {
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(e.decision().unwrap().kind, DecisionKind::YesNo));
        let r = e.answer_choice(Answer::Bool(accept));
        assert_eq!(
            r,
            if accept {
                StepResult::AwaitDecision
            } else {
                StepResult::Idle
            }
        );
    }

    fn suspend_options<'a>(e: &'a Engine<'_>) -> &'a [crate::Iid] {
        let DecisionKind::ChooseDigimon { options, .. } = &e.decision().unwrap().kind else {
            panic!("expected target pick");
        };
        options
    }

    #[test]
    fn two_copies_choose_the_permission_and_resume_without_double_spending() {
        let (reg, mut g) = repeated_board();
        g.players[0].battle.push(inst(5, &["BT3-056"]));
        let mut e = Engine::new(g, &reg);
        start_absorption(&mut e, 2, true);
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(suspend_options(&e), &[1, 5]);
        let saved = serde_json::to_string(&e.snapshot()).unwrap();
        let mut e = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
        assert_eq!(suspend_options(&e), &[1, 5]);
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        assert_eq!(
            crate::Board::full(e.committed(), 0).top_use_count(&reg, 1, 1),
            0
        );
        assert_eq!(
            crate::Board::full(e.committed(), 0).top_use_count(&reg, 5, 1),
            1
        );
        assert!(e.events().iter().any(|event| matches!(event,
            crate::ClientEvent::EffectActivated { source, effect_ref: Some(reference), .. }
            if source.iid == Some(5) && reference.id == "main-1")));
        start_absorption(&mut e, 3, true);
        assert!(suspend_options(&e).contains(&11));
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        start_absorption(&mut e, 4, true);
        assert!(!suspend_options(&e).contains(&12));
        assert_eq!(e.answer_choice(Answer::Iids(vec![4])), StepResult::Idle);
        assert_eq!(e.committed().memory, 9);
        assert!(suspended(e.committed(), 1, 10));
        assert!(suspended(e.committed(), 1, 11));
        assert!(!suspended(e.committed(), 1, 12));
    }

    #[test]
    fn own_target_or_declining_preserves_the_opponent_permission() {
        for decline in [false, true] {
            let (reg, g) = repeated_board();
            let mut e = Engine::new(g, &reg);
            start_absorption(&mut e, 2, !decline);
            if !decline {
                assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
            }
            start_absorption(&mut e, 3, true);
            assert!(suspend_options(&e).contains(&11));
            assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
            assert!(suspended(e.committed(), 1, 11));
            assert_eq!(e.committed().memory, if decline { 6 } else { 9 });
        }
    }

    #[test]
    fn unpayable_suspension_does_not_spend_the_opponent_permission() {
        for immune in [false, true] {
            let (reg, mut g) = repeated_board();
            if immune {
                g.players[1].battle[0] = inst(10, &["EX5-074"]);
            } else {
                g.players[1].battle[0].suspended = true;
            }
            let mut e = Engine::new(g, &reg);
            start_absorption(&mut e, 2, true);
            assert!(!suspend_options(&e).contains(&10));
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![10])),
                StepResult::AwaitDecision
            );
            assert_eq!(e.answer_choice(Answer::Iids(vec![4])), StepResult::Idle);
            assert_eq!(e.committed().memory, 9);
            start_absorption(&mut e, 3, true);
            assert!(suspend_options(&e).contains(&11));
            assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
            assert!(suspended(e.committed(), 1, 11));
        }
    }

    #[test]
    fn permission_returns_on_the_next_turn() {
        let (reg, g) = repeated_board();
        let mut e = Engine::new(g, &reg);
        start_absorption(&mut e, 2, true);
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        assert_eq!(e.committed().turn, 1);
        if e.committed().phase == Phase::Breeding {
            assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        }
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        assert_eq!(e.committed().turn, 0);
        if e.committed().phase == Phase::Breeding {
            assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        }
        start_absorption(&mut e, 3, true);
        assert!(suspend_options(&e).contains(&11));
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        assert!(suspended(e.committed(), 1, 11));
    }
}
