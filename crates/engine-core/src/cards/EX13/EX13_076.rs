//! EX13-076 Imperialdramon: Paladin Mode.
//! digimon; white, blue, green; play cost 16; level 7; DP 16000.
//! Traits: Ancient Holy Warrior.
//! Form: Mega. Attribute: Vaccine.
//! Digivolve:
//! blue/green Lv.6: Cost 6.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.6 w/[Free]/[Royal Knight] trait: Cost 5
//! ＜Piercing＞ ＜Vortex＞ ＜Blocker＞ ＜Evade＞[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may suspend 1 of your opponent's Digimon. Then, you may return all digivolution cards of 1 of their Digimon to the bottom of the deck and have this Digimon battle it. Compare the number of digivolution cards instead of DP in this battle.[All Turns] [Once Per Turn] When this Digimon wins a battle, you may return 1 of your opponent's Digimon to the bottom of the deck. Then, this Digimon may unsuspend.(Rule) Trait: Has [Free] Attribute.
//! [Special Play Condition] Assembly -8: 6 [Free]/[Royal Knight] trait Digimon cards w/different names
//! Inherited:
//! None.
//! Security:
//! None.

use crate::card_query::catalog::ex13_076::{ASSEMBLY_FREE, ASSEMBLY_ROYAL};
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_076::{RETURN, STRIP_BATTLE, SUSPEND, UNSUSPEND};

fn strip_then_battle(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(attacker) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(target) = ctx
        .optional_selection(&STRIP_BATTLE, |ctx| {
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &STRIP_BATTLE)
        })?
        .flatten()
    else {
        return Ok(Outcome::Nothing);
    };
    // Q7466: choosing the return also commits to the possible battle, even with no under-cards.
    Ok(Outcome::Sequence(vec![
        Op::ReturnDigivolutionCardsToDeckBottom {
            order: PlacementOrder::Choose,
            host: target.clone(),
            cards: UnderCardSet::All,
        },
        Op::BattleByEffect {
            attacker,
            target,
            comparison: BattleComparison::DigivolutionCards,
        },
    ]))
}
fn suspend_then_battle(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .optional_selection(&SUSPEND, |ctx| {
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND)
        })?
        .flatten()
    else {
        return strip_then_battle(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid }],
        |ctx, _| strip_then_battle(ctx),
    ))
}
fn may_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.pick_yesno_prompt(&UNSUSPEND)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
}
fn win(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return may_unsuspend(ctx);
    }
    let Some(iid) = ctx
        .optional_selection(&RETURN, |ctx| {
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RETURN)
        })?
        .flatten()
    else {
        return may_unsuspend(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ReturnToDeckBottom { iid, top: false }],
        |ctx, _| may_unsuspend(ctx),
    ))
}
static BATTLE_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| suspend_then_battle(ctx),
};
pub static CARD: CardDef = CardDef {
    number: "EX13-076",
    name: "インペリアルドラモン：パラディンモード",
    card_type: CardType::Digimon,
    colors: &[Color::White, Color::Blue, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    traits: &[TypeTrait::ANCIENT_HOLY_WARRIOR],
    rule_traits: &["フリー"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["フリー"],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["ロイヤルナイツ"],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[
        Property::Piercing,
        Property::Vortex,
        Property::Blocker,
        Property::Evade,
    ],
    assembly: Some(AssemblyReq {
        discount: 8,
        distinct_names: true,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            count: 6,
            level: None,
            is: |card| {
                card.is_digimon_card()
                    && (ASSEMBLY_FREE.matches(&card) || ASSEMBLY_ROYAL.matches(&card))
            },
        }]),
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may suspend 1 of your opponent's Digimon. Then, you may return all digivolution cards of 1 of their Digimon to the bottom of the deck and have this Digimon battle it. Compare the number of digivolution cards instead of DP in this battle.",
                "【登場時】【進化時】【アタック時】[ターン1回]相手のデジモン1体をレストできる。その後、相手のデジモン1体の進化元を全てデッキの下に戻し、このデジモンとそのデジモンでバトルできる。このバトルではDPではなく進化元枚数を比べる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］對方1隻數碼寶貝可以休息。之後，將對方1隻數碼寶貝的進化元卡全數放回卡組下面、此數碼寶貝可以與該數碼寶貝對戰。這場對戰將比較進化元卡張數而不是DP值。",
                "【登场时】【进化时】【攻击时】[每回合1次]可以将对方的1只数码宝贝转换为休息状态。此后，可以将对方1只数码宝贝的所有进化源放回到其卡组最下方，并用此数码宝贝和该数码宝贝进行战斗。在此次战斗中，不是比较DP而是比较进化源张数。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon wins a battle, you may return 1 of your opponent's Digimon to the bottom of the deck. Then, this Digimon may unsuspend.",
                "【お互いのターン】[ターン1回]このデジモンがバトルに勝ったとき、相手のデジモン1体をデッキの下に戻せる。その後、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中獲勝時，可將對方1隻數碼寶貝放回卡組下面。之後，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当此数码宝贝在战斗中胜利时，可以将对方的1只数码宝贝放回到其卡组最下方。此后，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        BATTLE_BOX.at(When::OnPlay),
        BATTLE_BOX.at(When::WhenDigivolving),
        BATTLE_BOX.at(When::WhenAttacking),
        Effect::new(
            When::WhenBattleWinDetermined,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| win(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    const PARTS: [&str; 6] = [
        "BT1-027", "BT3-009", "BT2-021", "BT3-047", "BT3-025", "BT3-050",
    ];
    fn setup(under: usize) -> (Game, Registry) {
        let mut players = [Player::default(), Player::default()];
        for p in &mut players {
            p.deck = vec!["BT1-051".into(); 8];
            p.security = vec![SecCard::down("BT1-084".into()); 3];
        }
        let mut stack = vec!["BT1-051".into(); under];
        stack.push(CARD.number.into());
        players[0].battle.push(Instance::new(1, stack));
        players[1].battle = vec![
            Instance::new(
                2,
                vec!["BT1-001".into(), "BT1-051".into(), "BT1-084".into()],
            ),
            Instance::new(3, vec!["BT12-112".into()]),
        ];
        let mut game = Game::from_players(players);
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.ensure_next_iid(100);
        (game, Registry::new(crate::cards::all_cards()))
    }
    fn settle<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        suspend: Option<crate::Iid>,
        battle: Option<crate::Iid>,
        bounce: Option<crate::Iid>,
        unsuspend: bool,
    ) -> Vec<ClientEvent> {
        let mut committed = Vec::new();
        for _ in 0..32 {
            committed.extend(
                e.completed_steps()
                    .iter()
                    .flat_map(|step| step.events.project(EventViewer::Public)),
            );
            let Some(d) = e.decision() else {
                if e.completed_steps().is_empty() {
                    committed.extend(log(e));
                }
                return committed;
            };
            let label = d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                .map(|p| &*p.en)
                .unwrap_or("");
            let a = match d.kind.selection_kind() {
                DecisionKind::ChooseDigimon { .. } => {
                    let chosen = if label.contains("return all") {
                        battle
                    } else if label.contains("return 1") {
                        bounce
                    } else {
                        suspend
                    };
                    chosen
                        .map(|iid| Answer::Iids(vec![iid]))
                        .unwrap_or(Answer::Bool(false))
                }
                DecisionKind::OrderCards { options, .. } => {
                    Answer::Indices((0..options.len()).rev().collect())
                }
                DecisionKind::ChooseMode { .. } => Answer::Number(0),
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo => Answer::Bool(unsuspend),
                other => panic!("unexpected question: {other:?}"),
            };
            let saved =
                serde_json::from_value(serde_json::to_value(e.snapshot()).unwrap()).unwrap();
            let restored = Engine::restore(saved, r);
            assert_eq!(restored.decision(), e.decision());
            *e = restored;
            let before = e.decision().cloned();
            assert!(!matches!(e.answer_choice(a), StepResult::Failed(_)));
            assert_ne!(e.decision(), before.as_ref(), "answer rejected");
        }
        panic!("did not settle");
    }
    fn protected_board(mut game: Game, registry: &Registry) -> Game {
        game.turn = 1;
        game.memory = 5;
        game.players[1].battle[0] = Instance::new(2, vec!["BT3-025".into()]);
        game.players[1].hand = vec!["AD1-011".into()];
        let mut engine = Engine::new(game, registry);
        engine.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 2,
        });
        for _ in 0..20 {
            let Some(decision) = engine.decision().cloned() else {
                break;
            };
            assert!(
                matches!(decision.kind.selection_kind(), DecisionKind::ChooseMode { labels, .. } if !labels.is_empty())
            );
            assert!(!matches!(
                engine.answer_choice(Answer::Number(0)),
                StepResult::Failed(_)
            ));
            assert_ne!(
                engine.decision(),
                Some(&decision),
                "answer must advance the real pause"
            );
        }
        assert!(
            engine.decision().is_none(),
            "the protection fixture settled within its decision bound"
        );
        // Start the fixture in the following opponent Main Phase; the native grant remains.
        let mut game = engine.game().clone();
        game.turn = 0;
        game.turn_count += 1;
        game.memory = 10;
        game.phase = Phase::Main;
        game.players[1].battle[0].suspended = true;
        game
    }
    fn log(e: &Engine<'_>) -> Vec<ClientEvent> {
        e.event_log().project(EventViewer::Public)
    }
    #[test]
    fn on_play_zero_under_ties_after_return_and_does_not_offer_a_second_decline() {
        let (mut g, r) = setup(0);
        g.players[0].battle.clear();
        g.players[0].hand = vec![CARD.number.into()];
        g.memory = 10;
        let mut e = Engine::new(g, &r);
        e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let trace = settle(&mut e, &r, None, Some(2), None, false);
        assert!(e.game().players[0].battle.is_empty());
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 2));
        assert_eq!(
            trace
                .iter()
                .filter(|ev| matches!(ev, ClientEvent::BattleByEffect { .. }))
                .count(),
            1
        );
        assert!(
            e.game().players[1]
                .egg_deck
                .iter()
                .any(|card| card.as_str() == "BT1-001")
                || e.game().players[1]
                    .breeding
                    .iter()
                    .any(|instance| instance.stack().iter().any(|card| card == "BT1-001"))
        );
        assert!(
            e.game().players[1]
                .deck
                .iter()
                .any(|card| card.as_str() == "BT1-051")
        );
    }
    #[test]
    fn suspend_and_battle_can_choose_different_targets_and_later_attack_uses_dp() {
        let (mut g, r) = setup(1);
        g.players[1].battle[1].suspended = true;
        let mut e = Engine::new(g, &r);
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(3),
        });
        settle(&mut e, &r, Some(3), Some(2), None, false);
        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 2));
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 3));
        assert_eq!(e.game().players[1].security.len(), 3);
    }
    #[test]
    fn declining_suspend_still_offers_battle_and_the_attack_pierces_once() {
        let (mut g, r) = setup(1);
        g.players[1].battle[0].suspended = true;
        let mut e = Engine::new(g, &r);
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        settle(&mut e, &r, None, Some(2), None, true);
        assert_eq!(e.game().players[1].security.len(), 2);
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && !i.suspended)
        );
        assert_eq!(
            log(&e)
                .iter()
                .filter(|ev| matches!(ev, ClientEvent::SecurityChecked { .. }))
                .count(),
            1
        );
    }
    #[test]
    fn security_win_and_prevented_battle_deletion_both_trigger_the_win_box() {
        for protected in [false, true] {
            let (mut g, r) = setup(1);
            let target = if protected {
                g = protected_board(g, &r);
                crate::AttackTargetData::Digimon(2)
            } else {
                crate::AttackTargetData::Player
            };
            let mut e = Engine::new(g, &r);
            e.act(Action::Attack {
                attacker: 1,
                target,
            });
            settle(
                &mut e,
                &r,
                None,
                if protected { Some(2) } else { None },
                Some(3),
                true,
            );
            assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 3));
            assert!(
                e.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1 && !i.suspended)
            );
            if protected {
                assert!(e.game().players[1].battle.iter().any(|i| i.iid == 2));
                assert_eq!(e.game().players[1].security.len(), 3);
            }
        }
    }
    #[test]
    fn digivolution_or_lines_and_one_shared_trigger_use() {
        for original in ["BT2-032", "BT3-031"] {
            let (mut g, r) = setup(1);
            g.players[0].battle[0] = Instance::new(1, vec![original.into()]);
            g.players[0].hand = vec![CARD.number.into()];
            let mut e = Engine::new(g, &r);
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            settle(&mut e, &r, None, Some(2), None, false);
            assert_eq!(e.game().memory, 5);
            assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 2));
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            settle(&mut e, &r, None, Some(3), None, false);
            assert!(
                !log(&e)
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::BattleByEffect { .. }))
            );
        }
        assert!(CARD.attribute.as_trait().contains(&"ワクチン種"));
        assert_eq!(CARD.rule_traits, &["フリー"]);
        assert_eq!(CARD.digivolve.len(), 4);
    }
    #[test]
    fn assembly_requires_six_different_names_and_accepts_both_free_and_royal_knight() {
        for royal in [false, true] {
            let (mut g, r) = setup(0);
            g.players[0].battle.clear();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].trash = PARTS.iter().map(|n| (*n).into()).collect();
            if royal {
                g.players[0].trash[5] = "BT2-020".into();
            }
            let mut e = Engine::new(g, &r);
            assert_eq!(
                e.act(Action::Assembly {
                    player: 0,
                    hand_idx: 0,
                    trash_indices: vec![]
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.selection_order,
                (0..6).collect::<Vec<_>>()
            );
            assert!(!matches!(
                e.answer_choice(Answer::Indices((0..6).collect())),
                StepResult::Failed(_)
            ));
            assert!(!matches!(
                e.decision().map(|d| d.kind.selection_kind()),
                Some(DecisionKind::OrderCards { .. })
            ));
            settle(&mut e, &r, None, Some(2), Some(3), false);
            assert_eq!(e.game().memory, if royal { 2 } else { 3 });
            assert_eq!(e.game().players[0].battle[0].stack().len(), 7);
            assert!(e.game().players[0].trash.is_empty());
        }
        let (mut g, r) = setup(0);
        g.players[0].battle.clear();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = PARTS.iter().map(|n| (*n).into()).collect();
        g.players[0].trash[5] = g.players[0].trash[0].clone();
        assert!(
            !legal_actions(&g, &r)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::Assembly { .. }))
        );
    }
    #[test]
    fn no_opponent_does_not_offer_an_impossible_optional_selection() {
        let (mut g, r) = setup(0);
        g.players[0].battle[0] = Instance::new(1, vec!["BT2-032".into()]);
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle.clear();
        let mut e = Engine::new(g, &r);
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        if e.decision().is_some() {
            assert!(matches!(
                e.decision().unwrap().kind.selection_kind(),
                DecisionKind::ChooseMode { .. }
            ));
            e.answer_choice(Answer::Number(0));
        }
        assert!(e.decision().is_none());
        assert_eq!(e.game().memory, 5);
    }
    #[test]
    fn self_gate_same_state_secondary_choice_preserves_frame_use() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(crate::cards::card_bt11_010::CARD.dp, CardNumber::new(5000));
        assert!(
            crate::cards::card_bt11_010::CARD
                .properties
                .contains(&Property::Raid)
        );
        assert_eq!(CARD.dp, CardNumber::new(16000));
        for suspended in [false, true] {
            for (return_first, accept_secondary) in
                [(true, true), (true, false), (false, true), (false, false)]
            {
                let mut game = Game::new();
                game.turn = 1;
                game.phase = Phase::Main;
                game.turn_count = 5;
                game.memory = -3;
                game.next_iid = 100;
                game.players[0]
                    .battle
                    .push(self_gate_instance(1, &["EX13-076"], suspended));
                game.players[0]
                    .battle
                    .push(self_gate_instance(2, &["ST1-03"], false));
                game.players[0].security = vec![SecCard::down("ST1-11".into())];
                game.players[1]
                    .battle
                    .push(self_gate_instance(9, &["BT11-010"], false));
                game.players[1]
                    .battle
                    .push(self_gate_instance(10, &["BT11-010"], false));
                game.players[1]
                    .battle
                    .push(self_gate_instance(11, &["ST1-03"], false));
                let mut engine = Engine::new(game, &registry);
                for (index, attacker) in [9, 10].into_iter().enumerate() {
                    if index == 1 && !(return_first || accept_secondary) {
                        break;
                    }
                    let defending_suspended = engine.game().players[0]
                        .battle
                        .iter()
                        .find(|instance| instance.iid == 1)
                        .expect("carrier before battle")
                        .suspended;
                    let target = if defending_suspended {
                        crate::AttackTargetData::Digimon(1)
                    } else {
                        crate::AttackTargetData::Player
                    };
                    let mut result = self_gate_input(
                        &mut engine,
                        &registry,
                        Ok(Action::Attack { attacker, target }),
                    );
                    let mut gates = 0;
                    let mut returns = 0;
                    for _ in 0..20 {
                        if result != StepResult::AwaitDecision {
                            break;
                        }
                        let decision = engine.decision().expect("real battle pause").clone();
                        let answer = if decision.prompt.label.as_ref() == Some(RETURN.text()) {
                            returns += 1;
                            assert_eq!(
                                index, 0,
                                "an accepted first-frame process consumed the win OPT"
                            );
                            assert!(
                                matches!(decision.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options == &[10, 11])
                            );
                            if return_first {
                                Answer::Iids(vec![11])
                            } else {
                                Answer::Bool(false)
                            }
                        } else if decision.prompt.label.as_ref() == Some(UNSUSPEND.text()) {
                            gates += 1;
                            assert_eq!(
                                index, 0,
                                "a secondary decline cannot refund an already activated return frame"
                            );
                            assert_eq!(decision.chooser, 0);
                            assert_eq!(decision.prompt.source.as_deref(), Some("EX13-076"));
                            assert!(
                                !engine.game().players[1]
                                    .battle
                                    .iter()
                                    .any(|instance| instance.iid == 9),
                                "the real battle loser has been deleted"
                            );
                            assert_eq!(
                                engine.game().players[1]
                                    .battle
                                    .iter()
                                    .any(|instance| instance.iid == 11),
                                !return_first,
                                "Then reads the actual return"
                            );
                            assert!(
                                engine.game().players[1]
                                    .battle
                                    .iter()
                                    .any(|instance| instance.iid == 10 && !instance.suspended)
                            );
                            let carrier = engine.game().players[0]
                                .battle
                                .iter()
                                .find(|instance| instance.iid == 1)
                                .expect("original continuation carrier");
                            assert_eq!(carrier.suspended, suspended);
                            assert_eq!(carrier.stack_top().map(String::as_str), Some("EX13-076"));
                            Answer::Bool(accept_secondary)
                        } else {
                            match decision.kind.selection_kind() {
                                DecisionKind::ChoosePendingEffect { options } => {
                                    Answer::Number(options.len() as i32)
                                }
                                DecisionKind::ChooseDigimon { options, .. }
                                    if decision.chooser == 1 =>
                                {
                                    if defending_suspended {
                                        assert!(options.contains(&2));
                                        Answer::Iids(vec![])
                                    } else {
                                        assert_eq!(options, &[1]);
                                        Answer::Iids(vec![1])
                                    }
                                }
                                DecisionKind::ChooseMode {
                                    decline: Some(decline),
                                    ..
                                } => Answer::Number(*decline as i32),
                                DecisionKind::ChooseDigimon { min: 0, .. }
                                    if decision.chooser == 0 =>
                                {
                                    Answer::Iids(vec![])
                                }
                                other => panic!("unexpected formal battle choice: {other:?}"),
                            }
                        };
                        result = self_gate_answer(&mut engine, &registry, answer);
                    }
                    assert_eq!(
                        result,
                        StepResult::Idle,
                        "real pending decision: {:?}",
                        engine.decision()
                    );
                    assert_eq!((returns, gates), if index == 0 { (1, 1) } else { (0, 0) });
                    assert!(
                        !engine.game().players[1]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == attacker)
                    );
                    assert_eq!(
                        engine.game().players[1]
                            .deck
                            .iter()
                            .filter(|card| card.as_str() == "ST1-03")
                            .count(),
                        usize::from(return_first)
                    );
                    assert!(
                        engine.game().players[0]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == 1
                                && instance.suspended == (suspended && !accept_secondary))
                    );
                    assert!(
                        engine.game().players[0]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == 2 && !instance.suspended)
                    );
                    assert_eq!(engine.game().players[0].security.len(), 1);
                    let step = engine
                        .completed_steps()
                        .first()
                        .expect("completed battle before idle restore");
                    assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_secondary));
                }
            }
        }
    }
}
