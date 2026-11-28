//! EX10-016 Mirrormon（ミラーモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / Stnd./Appmon / Tool / [Mirror].
//! Digivolve: Green Lv.2: Cost 0.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, you may suspend 1 of your
//!     opponent's Digimon.
//! [Link DP] +2000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 1
//! [Link Effect]
//!   [When Attacking] By trashing 1 of this Digimon's link cards, suspend 2 of your opponent's
//!     Digimon.
//!
//! References: Q5046, Q5047, §10-1, §15-7, §15-5-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_016::LINK_ATTACK_GATE;
use crate::decision::prompt::catalog::ex10_016::LINK_ATTACK_PICK;
use crate::decision::prompt::catalog::ex10_016::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex10_016::SUSPEND_PICK;

/// `[Your Turn][OPT]` When this Digimon gets linked, you may suspend 1 opponent Digimon.
fn when_linked_may_suspend(ctx: &ActivationCtx) -> RunResult {
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(host) = ctx
        .self_iid
        .clone()
        .filter(|host| members.iter().any(|m| m.host == *host))
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if host != me || ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "when THIS Digimon gets linked" / "[Your Turn]"
    }
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
            Some(iid) => Ok(Outcome::Sequence(vec![Op::Suspend { iid }])),
            None => Ok(Outcome::Nothing),
        }
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[When Attacking]` By trashing 1 of this Digimon's link cards, suspend 2 opponent Digimon.
static LINK_ATTACK_SUSPEND_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&LINK_ATTACK_GATE),
    payment: CostPlan::One(CostPart::TrashLinks {
        host: CostPlacementHost::This,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // §15-7-2: choose the targets only after the cost was actually paid.
        let targets =
            ctx.pick_digimons_prompt(Filter::opponent_digimon(), 2, 2, &LINK_ATTACK_PICK)?;
        Ok(Outcome::Sequence(
            Simultaneous::Suspend { targets }.into_ops(),
        ))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX10-016",
    name: "ミラーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0 (colourless).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["アプモン"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MIRROR],
    attribute: Attribute::Tool,
    form: Form::AppStandard,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 2000,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, you may suspend 1 of your opponent's Digimon.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、相手のデジモン1体をレストできる。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，可使對方1隻數碼寶貝休息。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，可以将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By trashing 1 of this Digimon's link cards, suspend 2 of your opponent's Digimon.",
                "【アタック時】このデジモンのリンクカード1枚を破棄することで、相手のデジモン2体をレストさせる。",
                "【攻擊時】廢除1張此數碼寶貝的連線卡片，並使對方2隻數碼寶貝休息。",
                "【攻击时】可丢弃此数码宝贝的1张链接卡牌，并将对方的2只数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_linked_may_suspend(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                stages: &LINK_ATTACK_SUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A plain Appmon link card that can plug into any host (unconditional ＜Link＞).
    static LINK2: CardDef = CardDef {
        number: "T-LINK2",
        name: "Link2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.link_dp, 2000);
        assert!(
            CARD.link
                .as_ref()
                .is_some_and(|l| l.traits == ["アプモン"] && l.cost == 1)
        );
        assert!(test_base_traits(&CARD).any(|t| t == "アプモン"));
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "printed Green line + SDC [Appmon] line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アプモン"] && r.colors.is_empty() && r.cost == 0)
        );
    }

    // [Your Turn][OPT] AnyLinked (host == self): when a link card is plugged into Mirrormon (the
    // host), Mirrormon may suspend an opponent Digimon.
    #[test]
    fn getting_linked_may_suspend_opponent() {
        let reg = Registry::new(vec![&CARD, &LINK2, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-016"], &[])); // Mirrormon is the HOST
        g.players[0].hand = vec!["T-LINK2".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle[0]
                .links()
                .contains(&"T-LINK2".to_string()),
            "the link card attached to Mirrormon"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended"
        );
    }

    #[test]
    fn link_attack_suspends_the_available_opponent_without_reducing_dp() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP]);
        let mut g = base();
        let mut host = inst(1, &["T-HOST"], &["EX10-016"]);
        host.suspended = false;
        g.players[0].battle.push(host);
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            7000,
            "the current effect does not reduce DP"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 && i.suspended)
        );
    }

    // §15-7-5: with no opponent Digimon to suspend the gate is still offered, and saying yes really
    // trashes the link card — the benefit simply finds nothing.
    #[test]
    fn the_link_gate_is_offered_with_no_opponent_digimon() {
        // A Tamer security card: a security check on a Tamer opens no battle, so the attacking
        // host survives and its link count stays readable.
        static SEC_TAMER: CardDef = CardDef {
            number: "T-SECT",
            name: "SecTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &SEC_TAMER, &OPP]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-HOST"], &["EX10-016"]));
        g.players[1].security = vec!["T-SECT".into(), "T-SECT".into()]; // no opposing Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&LINK_ATTACK_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&LINK_ATTACK_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().is_empty()),
            "the cost really was paid — the link card is gone"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    fn finish_link_scenario<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut result: StepResult,
    ) -> StepResult {
        for _ in 0..64 {
            if result != StepResult::AwaitDecision {
                return result;
            }
            let kind = engine
                .decision()
                .expect("actual pending choice")
                .kind
                .clone();
            let answer = next_link_scenario_answer(&kind);
            result = crate::card_deadline_test_support::answer(engine, registry, answer);
        }
        panic!("link scenario did not finish its concrete selections");
    }

    #[test]
    fn real_hand_and_battle_links_pay_one_memory_at_both_seats() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            for from_battle in [false, true] {
                let mut game = witness::game(owner);
                game.memory = if owner == 0 { 10 } else { -10 };
                game.players[owner].battle = vec![witness::instance(1, &["EX10-016"])];
                let source = if from_battle {
                    game.players[owner].battle.push(
                        witness::instance(2, &["ST4-01", "EX10-016"])
                            .with_links(vec!["EX10-014".into()]),
                    );
                    LinkSource::Battle { battle: 2 }
                } else {
                    game.players[owner].hand = vec!["EX10-016".into()];
                    LinkSource::Hand(0)
                };
                let mut engine = Engine::new(game, &registry);
                assert_eq!(
                    witness::act(
                        &mut engine,
                        &registry,
                        Action::Link {
                            player: owner,
                            source,
                            target: 1,
                        },
                    ),
                    StepResult::Idle
                );
                assert_eq!(
                    engine.game().memory,
                    if owner == 0 { 9 } else { -9 },
                    "the current printed Link1 cost is actually paid"
                );
                assert_eq!(engine.game().players[owner].battle.len(), 1);
                assert_eq!(
                    engine.game().players[owner].battle[0].links(),
                    &["EX10-016".to_string()]
                );
                if from_battle {
                    for card in ["ST4-01", "EX10-014"] {
                        assert!(
                            engine.game().players[owner]
                                .trash
                                .iter()
                                .any(|id| id == card)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_real_mirrormon_link_adds_two_thousand_live_dp() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.players[owner].battle = vec![witness::instance(1, &["EX10-016"])];
            game.players[owner].hand = vec!["EX10-016".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Link {
                        player: owner,
                        source: LinkSource::Hand(0),
                        target: 1,
                    },
                ),
                StepResult::Idle
            );
            assert_eq!(
                crate::effective_dp(engine.game(), &registry, 1),
                3000,
                "1000 host DP plus the current printed 2000 link DP"
            );
        }
    }

    #[test]
    fn paid_self_link_attack_suspends_two_and_never_reduces_dp() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.players[owner].battle = vec![witness::instance(1, &["BT21-101"])];
            game.players[owner].hand = vec!["EX10-016".into()];
            game.players[1 - owner].battle = vec![
                witness::instance(10, &["ST1-03"]),
                witness::instance(11, &["ST1-03"]),
            ];
            game.players[1 - owner].security = vec![
                SecCard::down("ST3-12".into()),
                SecCard::down("ST3-12".into()),
            ];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Link {
                        player: owner,
                        source: LinkSource::Hand(0),
                        target: 1,
                    },
                ),
                StepResult::Idle
            );
            let result = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            assert_eq!(
                finish_link_scenario(&mut engine, &registry, result),
                StepResult::Idle
            );
            assert_eq!(
                engine.game().players[1 - owner]
                    .battle
                    .iter()
                    .filter(|instance| instance.suspended)
                    .count(),
                2,
                "the paid current link effect suspends two actual opposing Digimon"
            );
            for target in [10, 11] {
                assert_eq!(crate::effective_dp(engine.game(), &registry, target), 2000);
            }
            assert!(engine.game().players[owner].battle[0].links().is_empty());
            assert!(
                engine.game().players[owner]
                    .trash
                    .iter()
                    .any(|id| id == "EX10-016")
            );
        }
    }

    fn next_link_scenario_answer(kind: &DecisionKind) -> Answer {
        match kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ => crate::card_test_choices::first_complete_selection(kind),
        }
    }

    fn mirror_attack_game(owner: Pid, opponents: usize, links: &[&str]) -> Game {
        use crate::card_deadline_test_support as witness;
        let mut game = witness::game(owner);
        game.players[owner].battle = vec![
            witness::instance(1, &["BT21-101"])
                .with_links(links.iter().map(|card| (*card).into()).collect()),
        ];
        game.players[1 - owner].battle = (0..opponents)
            .map(|index| witness::instance(10 + index as crate::Iid, &["ST1-03"]))
            .collect();
        game.players[1 - owner].security = vec![
            SecCard::down("ST3-12".into()),
            SecCard::down("ST3-12".into()),
        ];
        game
    }

    #[test]
    fn declined_or_absent_link_cost_never_suspends_targets() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            for present in [false, true] {
                let links: &[&str] = if present { &["EX10-016"] } else { &[] };
                let game = mirror_attack_game(owner, 2, links);
                let memory = game.memory;
                let mut engine = Engine::new(game, &registry);
                let mut result = witness::act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    },
                );
                let mut declined = false;
                for _ in 0..64 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let question = engine.decision().expect("pending decision").clone();
                    let kind = question.kind.clone();
                    let is_cost_offer = question
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(question.prompt.label.as_ref())
                        == Some(&LINK_ATTACK_GATE)
                        && question.prompt.intent == PickIntent::MayActivate;
                    let answer = if is_cost_offer {
                        assert!(!declined);
                        declined = true;
                        Answer::Bool(false)
                    } else {
                        next_link_scenario_answer(&kind)
                    };
                    result = witness::answer(&mut engine, &registry, answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(declined, present);
                assert_eq!(engine.game().memory, memory);
                assert_eq!(
                    engine.game().players[owner].battle[0].links().len(),
                    usize::from(present)
                );
                assert!(
                    !engine.game().players[owner]
                        .trash
                        .iter()
                        .any(|id| id == "EX10-016")
                );
                for target in [10, 11] {
                    assert!(
                        engine.game().players[1 - owner]
                            .battle
                            .iter()
                            .any(|i| i.iid == target && !i.suspended)
                    );
                    assert_eq!(crate::effective_dp(engine.game(), &registry, target), 2000);
                }
            }
        }
    }

    #[test]
    fn paid_targets_use_the_available_count_and_include_resting_digimon() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            for opponents in [0, 1, 2, 3] {
                let mut game = mirror_attack_game(owner, opponents, &["EX10-016"]);
                if opponents == 3 {
                    game.players[1 - owner].battle[0].suspended = true;
                }
                let mut engine = Engine::new(game, &registry);
                let mut result = witness::act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    },
                );
                let mut chose_resting = false;
                for _ in 0..64 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let kind = engine.decision().expect("pending decision").kind.clone();
                    let answer = match kind.selection_kind() {
                        DecisionKind::ChooseDigimon { options, max, .. } if opponents == 3 => {
                            assert!(
                                options.contains(&10),
                                "an already suspended Digimon remains selectable"
                            );
                            chose_resting = true;
                            Answer::Iids([10, 11].into_iter().take(usize::from(*max)).collect())
                        }
                        _ => next_link_scenario_answer(&kind),
                    };
                    result = witness::answer(&mut engine, &registry, answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(chose_resting, opponents == 3);
                assert_eq!(
                    engine.game().players[1 - owner]
                        .battle
                        .iter()
                        .filter(|i| i.suspended)
                        .count(),
                    opponents.min(2)
                );
                for target in 10..10 + opponents as crate::Iid {
                    assert_eq!(crate::effective_dp(engine.game(), &registry, target), 2000);
                }
                if opponents == 3 {
                    assert!(
                        engine.game().players[1 - owner]
                            .battle
                            .iter()
                            .any(|i| i.iid == 12 && !i.suspended)
                    );
                }
                assert!(engine.game().players[owner].battle[0].links().is_empty());
                assert!(
                    engine.game().players[owner]
                        .trash
                        .iter()
                        .any(|id| id == "EX10-016")
                );
            }
        }
    }

    #[test]
    fn q5047_pays_another_real_link_and_keeps_mirrormon() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = mirror_attack_game(owner, 2, &[]);
            game.players[owner].hand = vec!["EX10-016".into(), "ST22-09".into()];
            let mut engine = Engine::new(game, &registry);
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::LinkPlus(1)
            ));
            for _ in 0..2 {
                assert_eq!(
                    witness::act(
                        &mut engine,
                        &registry,
                        Action::Link {
                            player: owner,
                            source: LinkSource::Hand(0),
                            target: 1,
                        }
                    ),
                    StepResult::Idle
                );
            }
            assert_eq!(engine.game().players[owner].battle[0].links().len(), 2);
            let mut result = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            let mut paid_other = false;
            for _ in 0..64 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let kind = engine.decision().expect("pending decision").kind.clone();
                let answer = match kind.selection_kind() {
                    DecisionKind::ChooseCards { options, .. }
                        if options.iter().any(|id| id == "ST22-09") =>
                    {
                        paid_other = true;
                        Answer::Indices(vec![
                            options
                                .iter()
                                .position(|id| id == "ST22-09")
                                .expect("actual other link"),
                        ])
                    }
                    _ => next_link_scenario_answer(&kind),
                };
                result = witness::answer(&mut engine, &registry, answer);
            }
            assert_eq!(result, StepResult::Idle);
            assert!(paid_other);
            assert_eq!(
                engine.game().players[owner].battle[0].links(),
                &["EX10-016".to_string()]
            );
            assert!(
                engine.game().players[owner]
                    .trash
                    .iter()
                    .any(|id| id == "ST22-09")
            );
            assert!(
                !engine.game().players[owner]
                    .trash
                    .iter()
                    .any(|id| id == "EX10-016")
            );
            assert_eq!(crate::effective_dp(engine.game(), &registry, 1), 15000);
            for target in [10, 11] {
                assert!(
                    engine.game().players[1 - owner]
                        .battle
                        .iter()
                        .any(|i| i.iid == target && i.suspended)
                );
            }
        }
    }

    #[test]
    fn simultaneous_suspension_triggers_real_mienumon_once() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = mirror_attack_game(owner, 2, &["EX10-016"]);
            game.players[owner].battle.push(
                witness::instance(2, &["BT21-101"])
                    .with_links(vec!["EX10-017".into(), "ST22-09".into()]),
            );
            let memory = game.memory;
            let deck = game.players[owner].deck.len();
            let mut engine = Engine::new(game, &registry);
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                2,
                Property::LinkPlus(1)
            ));
            let mut result = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            let mut observer_activations = 0;
            for _ in 0..64 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let question = engine.decision().expect("pending decision").clone();
                let kind = question.kind.clone();
                let is_observer_offer = question
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(question.prompt.label.as_ref())
                    == Some(&crate::decision::prompt::catalog::ex10_017::LINK_TRASH_GATE)
                    && question.prompt.intent == PickIntent::MayActivate;
                if is_observer_offer {
                    observer_activations += 1;
                    for target in [10, 11] {
                        assert!(
                            engine.game().players[1 - owner]
                                .battle
                                .iter()
                                .any(|i| i.iid == target && i.suspended)
                        );
                    }
                }
                let answer = match kind.selection_kind() {
                    DecisionKind::ChooseCards { options, .. }
                        if options.iter().any(|id| id == "EX10-017") =>
                    {
                        Answer::Indices(vec![
                            options.iter().position(|id| id == "ST22-09").unwrap_or(0),
                        ])
                    }
                    _ => next_link_scenario_answer(&kind),
                };
                result = witness::answer(&mut engine, &registry, answer);
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(
                observer_activations, 1,
                "15-5-2: one trigger for simultaneous occurrences"
            );
            assert_eq!(engine.game().players[owner].hand.len(), 1);
            assert_eq!(engine.game().players[owner].deck.len(), deck - 1);
            assert_eq!(
                engine.game().memory,
                memory + if owner == 0 { 1 } else { -1 }
            );
            assert_eq!(
                engine.game().players[owner].battle[1].links(),
                &["EX10-017".to_string()]
            );
            assert!(
                engine.game().players[owner]
                    .trash
                    .iter()
                    .any(|id| id == "ST22-09")
            );
        }
    }

    #[test]
    fn a_selected_immune_control_stays_active_while_the_other_target_suspends() {
        use crate::card_deadline_test_support as witness;
        // Test-only immunity control; the acting card and the other target are real cards.
        static IMMUNE_CONTROL: CardDef = CardDef {
            number: "T-MIRROR-IMMUNE",
            name: "Immune control",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
                },
            }],
            ..CardDef::EMPTY
        };
        let mut cards = crate::cards::all_cards();
        cards.push(&IMMUNE_CONTROL);
        let registry = Registry::new(cards);
        for owner in [0, 1] {
            let mut game = mirror_attack_game(owner, 2, &["EX10-016"]);
            game.players[1 - owner].battle[0] = witness::instance(10, &[IMMUNE_CONTROL.number]);
            let mut engine = Engine::new(game, &registry);
            let mut result = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            let mut chose_immune = false;
            for _ in 0..64 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let kind = engine.decision().expect("pending decision").kind.clone();
                let answer = match kind.selection_kind() {
                    DecisionKind::ChooseDigimon { options, max, .. } => {
                        assert!(options.contains(&10) && options.contains(&11));
                        chose_immune = true;
                        Answer::Iids([10, 11].into_iter().take(usize::from(*max)).collect())
                    }
                    _ => next_link_scenario_answer(&kind),
                };
                result = witness::answer(&mut engine, &registry, answer);
            }
            assert_eq!(result, StepResult::Idle);
            assert!(chose_immune);
            assert!(
                engine.game().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10 && !i.suspended)
            );
            assert!(
                engine.game().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && i.suspended)
            );
            assert_eq!(crate::effective_dp(engine.game(), &registry, 10), 6000);
            assert_eq!(crate::effective_dp(engine.game(), &registry, 11), 2000);
            assert!(engine.game().players[owner].battle[0].links().is_empty());
        }
    }
}
