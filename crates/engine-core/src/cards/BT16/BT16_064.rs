//! BT16-064 Dorugoramon（ドルゴラモン） — Digimon / Black,Purple / Lv.6 / DP 12000 / play 12 / Mega / Data
//! Traits: Beast Dragon · X-Antibody · SoC
//! Digivolve: Black,Purple Lv.5: Cost 4.
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[DoruGreymon] in name or w/[SoC] trait: Cost 3.
//! [Effect]
//!   ＜Collision＞ (During this Digimon's attack, all of your opponent's Digimon gain ＜Blocker＞,
//!     and the opponent blocks if able.)
//!   [When Digivolving] If a Tamer card with the [SoC] trait is in this Digimon's digivolution cards,
//!     delete 1 of your opponent's unsuspended Digimon or Tamers.
//!   [All Turns] [Once Per Turn] When another Digimon is deleted, you may unsuspend this Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! (no official Q&A)
//!
//! References: §16-30.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_064::DELETE_PICK;
use crate::decision::prompt::catalog::bt16_064::UNSUSPEND_GATE;

/// Whether THIS Digimon's digivolution cards contain a Tamer with the [SoC] trait.
fn soc_tamer_in_stack(ctx: &Ctx, me: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&me) else {
        return false;
    };
    inst.under_cards(ctx.registry).any(|(_, d)| {
        d.printed_card_type() == CardType::Tamer
            && crate::card_query::catalog::bt16_064::TRAIT_EXACT_1.matches(&d)
    })
}

/// Opponent unsuspended Digimon OR Tamer field instances.
fn opp_unsuspended_digimon_or_tamer() -> Filter {
    Filter::opponent_digimon()
        .suspended(false)
        .digimon_or_tamer()
}

/// `[When Digivolving]`: if an [SoC] Tamer is in the digivolution cards, delete 1 opp unsuspended
/// Digimon or Tamer.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !soc_tamer_in_stack(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(opp_unsuspended_digimon_or_tamer(), false, &DELETE_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[All Turns][Once Per Turn]` `When::OnAnyDeletion`: when ANOTHER Digimon is deleted, you may
/// unsuspend this Digimon.
fn on_another_deleted(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-064",
    name: "ドルゴラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[DoruGreymon] in name: Cost 3 (name-contains).
        DigivolveReq {
            level: Some(5),
            name: Some("ドルグレモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[SoC] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            traits: &["SoC"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST_DRAGON,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    properties: &[Property::Collision],
    effect_texts: &[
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
                "[When Digivolving] If a Tamer card with the [SoC] trait is in this Digimon's digivolution cards, delete 1 of your opponent's unsuspended Digimon or Tamers.",
                "【進化時】このデジモンの進化元に特徴に「SoC」を持つテイマーカードがあるなら、アクティブ状態の相手のデジモン/テイマー1体を消滅させる。",
                "【進化時】若此數碼寶貝的進化元中有擁有「SoC」特徵的馴獸師卡，消滅對方1隻活動狀態的數碼寶貝/馴獸師。",
                "【进化时】若此数码宝贝的进化源中存在拥有“SoC”特征的驯兽师卡牌，则消灭对方1只活跃状态的数码宝贝/驯兽师。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When another Digimon is deleted, you may unsuspend this Digimon.",
                "【お互いのターン】[ターンに1回]他のデジモンが消滅したとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］其他數碼寶貝消滅時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当其它的数码宝贝被消灭时，可以将此数码宝贝转换为活跃状态。",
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
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_another_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOC_TAMER: CardDef = CardDef {
        number: "T-SOC",
        name: "SoCTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "ドルグレモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::BEAST_DRAGON],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p0 [Main] deleter that deletes a chosen opponent Digimon by effect (drives OnAnyDeletion).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn has_printed_collision() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT16-064"], false));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Collision,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "printed ＜Collision＞"
        );
    }

    // [When Digivolving] with an [SoC] Tamer under it: delete 1 opp UNSUSPENDED Digimon (a suspended
    // opp is NOT a legal target).
    #[test]
    fn digivolve_deletes_unsuspended_opponent() {
        let reg = Registry::new(vec![&CARD, &SOC_TAMER, &SRC5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 40;
        // Source DoruGreymon (Lv.5 black) with an [SoC] Tamer under it.
        g.players[0]
            .battle
            .push(inst(1, &["T-SOC", "T-SRC5"], false));
        g.players[0].hand = vec!["BT16-064".into()];
        g.players[0].deck = vec!["T-OPP".into(), "T-OPP".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // unsuspended → deletable
        g.players[1].battle.push(inst(11, &["T-OPP"], true)); // suspended → NOT a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut offered = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    offered = options.clone();
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // SRC5 (Black Lv.5, "DoruGreymon") now satisfies both the split Black
                // colour line (cost 4) and the named [DoruGreymon] line (cost 3) — pick either
                // (index 0); this test only checks which opponent gets offered as a target.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            offered.contains(&10) && !offered.contains(&11),
            "only the unsuspended opp is offered"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the unsuspended opp was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the suspended opp is untouched"
        );
    }

    // No [SoC] Tamer in the digivolution cards → the [When Digivolving] delete does not happen.
    #[test]
    fn digivolve_without_soc_tamer_no_delete() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false)); // no Tamer under it
        g.players[0].hand = vec!["BT16-064".into()];
        g.players[0].deck = vec!["T-OPP".into(), "T-OPP".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no delete without an [SoC] Tamer"
        );
    }

    // [All Turns][OPT] OnAnyDeletion: when another Digimon is deleted, unsuspend this (suspended) one.
    #[test]
    fn another_deletion_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 40;
        // Dorugoramon SUSPENDED (so unsuspend is meaningful).
        g.players[0].battle.push(inst(1, &["BT16-064"], true));
        g.players[0].battle.push(inst(2, &["T-DEL"], false)); // the effect-deleter
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the deleted "another Digimon"
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut unsuspend_gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                unsuspend_gate_seen = true;
            }
            r = match d.kind.selection_kind() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // the deleter deletes iid 10
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    unsuspend_gate_seen = true;
                    e.answer_choice(Answer::Bool(true)) // unsuspend self
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            unsuspend_gate_seen,
            "the OnAnyDeletion unsuspend gate was offered"
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Dorugoramon unsuspended itself"
        );
    }
    #[test]
    fn collision_forces_an_opponent_without_printed_blocker_to_block() {
        crate::persistent_test_support::assert_collision_grants_blocker(&CARD);
    }
    #[test]
    fn self_gate_active_choice_spends_only_when_accepted() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(crate::cards::card_st1_11::CARD.dp, CardNumber::new(12000));
        assert_eq!(crate::cards::card_st1_03::CARD.dp, CardNumber::new(2000));
        // The real attacker suspends, then deletes its real opponent in battle; the source is a bystander.
        for (suspended, accept_first) in
            [(false, true), (false, false), (true, true), (true, false)]
        {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = 3;
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(self_gate_instance(1, &["BT16-064"], suspended));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST1-11"], false));
            game.players[0]
                .battle
                .push(self_gate_instance(3, &["ST1-11"], false));
            game.players[1]
                .battle
                .push(self_gate_instance(9, &["ST1-03"], true));
            game.players[1]
                .battle
                .push(self_gate_instance(10, &["ST1-03"], true));
            let mut engine = Engine::new(game, &registry);
            for (index, (attacker, target)) in [(2, 9), (3, 10)].into_iter().enumerate() {
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker,
                        target: crate::AttackTargetData::Digimon(target),
                    }),
                );
                let mut gates = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real attack pause").clone();
                    let answer = if decision.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        gates += 1;
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(decision.prompt.source.as_deref(), Some("BT16-064"));
                        assert!(decision.prompt.inherited_from.is_none());
                        assert!(matches!(
                            decision.kind.selection_kind(),
                            DecisionKind::YesNo | DecisionKind::Confirm
                        ));
                        Answer::Bool(index != 0 || accept_first)
                    } else {
                        match decision.kind.selection_kind() {
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }
                            other => panic!("unexpected formal attack choice: {other:?}"),
                        }
                    };
                    result = self_gate_answer(&mut engine, &registry, answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(
                    gates,
                    if index == 0 || !accept_first { 1 } else { 0 },
                    "declining preserves the OPT; accepting spends it even when already active"
                );
                assert_eq!(engine.game().turn, 0, "both attacks are in the same turn");
                assert!(
                    !engine.game().players[1]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == target)
                );
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == attacker && instance.suspended)
                );
                let carrier = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("original carrier remains");
                assert_eq!(carrier.suspended, index == 0 && suspended && !accept_first);
                assert_eq!(carrier.stack_top().map(String::as_str), Some("BT16-064"));
                if index == 0 {
                    assert!(
                        engine.game().players[0]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == 3 && !instance.suspended)
                    );
                    assert!(
                        engine.game().players[1]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == 10 && instance.suspended)
                    );
                }
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed attack before any idle restore");
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_first || index == 1 && suspended && !accept_first));
            }
        }
    }

    #[test]
    fn self_gate_formal_soc_tamer_and_printed_active_target_are_retained() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(crate::cards::card_bt16_061::CARD.level, CardNumber::new(5));
        assert!(
            crate::cards::card_bt16_061::CARD
                .traits
                .contains(&crate::TypeTrait::SOC)
        );
        assert_eq!(crate::cards::card_bt14_087::CARD.card_type, CardType::Tamer);
        assert!(
            crate::cards::card_bt14_087::CARD
                .traits
                .contains(&crate::TypeTrait::SOC)
        );
        for with_tamer in [true, false] {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = 10;
            game.next_iid = 100;
            let stack: &[&str] = if with_tamer {
                &["BT14-087", "BT16-061"]
            } else {
                &["BT16-061"]
            };
            game.players[0]
                .battle
                .push(self_gate_instance(1, stack, false));
            game.players[0].hand = vec!["BT16-064".into()];
            game.players[0].deck = vec!["ST1-03".into(); 2];
            game.players[1]
                .battle
                .push(self_gate_instance(9, &["ST1-03"], false));
            game.players[1]
                .battle
                .push(self_gate_instance(10, &["ST1-03"], true));
            let mut engine = Engine::new(game, &registry);
            let mut result = self_gate_input(
                &mut engine,
                &registry,
                Ok(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            let mut delete_choices = 0;
            for _ in 0..20 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let decision = engine
                    .decision()
                    .expect("formal digivolution pause")
                    .clone();
                let answer = if decision.prompt.label.as_ref() == Some(DELETE_PICK.text()) {
                    delete_choices += 1;
                    assert!(with_tamer);
                    assert!(
                        matches!(decision.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options == &[9]),
                        "the printed active target excludes the rested twin"
                    );
                    Answer::Iids(vec![9])
                } else if decision.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                    assert!(with_tamer);
                    Answer::Bool(false)
                } else {
                    match decision.kind.selection_kind() {
                        DecisionKind::ChooseMode { labels, .. } => {
                            assert!(!labels.is_empty());
                            Answer::Number(0)
                        }
                        DecisionKind::ChoosePendingEffect { options } => {
                            Answer::Number(options.len() as i32)
                        }
                        other => panic!("unexpected formal digivolution choice: {other:?}"),
                    }
                };
                result = self_gate_answer(&mut engine, &registry, answer);
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(delete_choices, usize::from(with_tamer));
            assert_eq!(
                engine.game().players[1]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == 9),
                !with_tamer
            );
            assert!(
                engine.game().players[1]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == 10 && instance.suspended)
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == 1
                        && !instance.suspended
                        && instance.stack_top().map(String::as_str) == Some("BT16-064"))
            );
        }
    }
}
