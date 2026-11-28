//! EX1-022 Imperialdramon: Dragon Mode（インペリアルドラモン：ドラゴンモード） — Blue Digimon, Lv.6, DP 11000, play cost 12, Mega,
//!   [Ancient Dragon], Free.
//! Digivolve: Blue OR Green Lv.5: Cost 3 (a single two-colour line → two OR alternatives).
//! Effect: [When Digivolving] If a Digimon card with [Free] in its traits is in this Digimon's
//!         digivolution cards, unsuspend this Digimon and suspend 1 of your opponent's Digimon.
//!         [Your Turn] For each color in this Digimon's digivolution cards, it gets +1000 DP.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q3209 — "for each color" counts UNIQUE colours (4 blue cards under = a single blue = +1000).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_022::SUSPEND_PICK;

/// Whether instance `iid` has a Digimon card with the `Free` attribute among its digivolution cards.
fn has_free_digivolution_card(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry).any(|(_, d)| {
        d.is_digimon_card() && crate::card_query::catalog::ex1_022::TRAIT_EXACT_1.matches(&d)
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_free_digivolution_card(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid: me }],
        |ctx, _| {
            // §1-3-3: already-suspended Digimon remain legal targets.
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
        },
    ))
}
pub static CARD: CardDef = CardDef {
    number: "EX1-022",
    name: "インペリアルドラモン：ドラゴンモード",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If a Digimon card with [Free] in its traits is in this Digimon's digivolution cards, unsuspend this Digimon and suspend 1 of your opponent's Digimon.",
            "【進化時】このデジモンの進化元に、特徴に「フリー」を持つデジモンカードがあるとき、このデジモンをアクティブにし、相手のデジモン1体をレストさせる。",
            "【進化時】此數碼寶貝的進化元中，有擁有「自由種」特徵的數碼寶貝卡時，此數碼寶貝置為活動狀態，並使對方1隻數碼寶貝休息。",
            "【进化时】当此数码宝贝进化源中存在拥有“自由”特征的数码宝贝卡牌时，将此数码宝贝转换为活跃状态，并将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_colors(&colors_under(
                    pctx.game,
                    pctx.registry,
                    pctx.self_iid.as_ref()?,
                ))
                .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 Free-attribute Blue/Green source (2 distinct colours; carries the Free attribute).
    static FREE_L5_BG: CardDef = CardDef {
        number: "T-FREE5BG",
        name: "Free5BGmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        attribute: Attribute::Free,
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Lv.5 Data (non-Free) Blue source.
    static DATA_L5: CardDef = CardDef {
        number: "T-DATA5",
        name: "Data5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Data,
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: digivolve onto a SUSPENDED Free source → unsuspend self AND suspend 1
    // opponent Digimon.
    #[test]
    fn when_digivolving_unsuspends_self_and_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &FREE_L5_BG, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-FREE5BG"], true)); // suspended Free Lv.5 source
        g.players[0].hand = vec!["EX1-022".into()];
        g.players[0].deck = vec!["T-FOE".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // an unsuspended opponent to suspend
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_suspend_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(d.prompt.label.as_ref(), Some(SUSPEND_PICK.text()));
                    saw_suspend_pick = true;
                    assert!(
                        !e.game().players[0].battle[0].suspended,
                        "self unsuspended before the opponent pick"
                    );
                    assert!(
                        !e.game().players[1].battle[0].suspended,
                        "opponent not suspended before selection"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "decision loop finished");
        assert!(saw_suspend_pick);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Imperialdramon unsuspended itself"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "1 opponent Digimon was suspended"
        );
    }

    // Negative: a non-Free source ⇒ the whole [When Digivolving] box does nothing.
    #[test]
    fn when_digivolving_no_free_under_does_nothing() {
        let reg = Registry::new(vec![&CARD, &DATA_L5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-DATA5"], true)); // suspended but NOT Free
        g.players[0].hand = vec!["EX1-022".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "no Free ⇒ self stays suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "no Free ⇒ opponent NOT suspended"
        );
    }

    #[test]
    fn when_digivolving_without_an_unsuspended_opponent_still_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &FREE_L5_BG, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-FREE5BG"], true));
        g.players[0].hand = vec!["EX1-022".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "decision loop finished");
        assert!(!e.committed().players[0].battle[0].suspended);
        assert!(e.committed().players[1].battle[0].suspended);
    }

    // persistent Q3209: +1000 DP per DISTINCT colour under. A Blue+Green under-card = 2 colours =
    // +2000; two blue under-cards would still be +1000. Verify on the controller's own turn.
    #[test]
    fn dp_counts_distinct_colors() {
        let reg = Registry::new(vec![&CARD, &FREE_L5_BG, &DATA_L5]);
        // Blue+Green under (2 distinct colours) → +2000.
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(inst(1, &["T-FREE5BG", "EX1-022"], false));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            13000,
            "11000 + 2000 (blue, green) = 13000"
        );
        // Two blue-only under-cards → a single distinct colour → +1000.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 5;
        g2.next_iid = 20;
        g2.players[0]
            .battle
            .push(inst(1, &["T-DATA5", "T-DATA5", "EX1-022"], false));
        assert_eq!(
            crate::effective_dp(&g2, &reg, 1),
            12000,
            "two blue under-cards = one distinct colour = +1000 (Q3209)"
        );
        // Opponent's turn ⇒ [Your Turn] persistent off (base DP).
        let mut g3 = g.clone();
        g3.turn = 1;
        assert_eq!(
            crate::effective_dp(&g3, &reg, 1),
            11000,
            "[Your Turn] gate: off on opponent's turn"
        );
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    #[test]
    fn selection_b_rested_opponent_and_barred_suspend_remain_selectable() {
        let plain = &crate::cards::card_st1_03::CARD;
        // FREE_L5_BG is an explicit legal source fixture; no printed source effect is invented.
        let registry = Registry::new(vec![&CARD, &FREE_L5_BG, plain]);
        for (chosen, barred) in [(10, false), (11, false), (11, true)] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![selection_b_instance(1, &[FREE_L5_BG.number], true)];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[0].deck = vec![plain.number.into(); 3];
            let mut eleven = selection_b_instance(11, &[plain.number], false);
            if barred {
                eleven.buffs_mut().push(Buff::rule(
                    BuffKind::Restrict(Restriction::Suspend),
                    crate::DurationData::ThisTurn,
                ));
            }
            game.players[1].battle = vec![selection_b_instance(10, &[plain.number], true), eleven];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            let records = selection_b_drive(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                |d, g| {
                    if d.prompt.label.as_ref() == Some(SUSPEND_PICK.text()) {
                        saw = true;
                        selection_b_options(d, &[10, 11]);
                        assert!(
                            g.players[0]
                                .battle
                                .iter()
                                .any(|i| i.iid == 1 && !i.suspended)
                        );
                        Answer::Iids(vec![chosen])
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(saw);
            assert!(
                engine.game().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && i.suspended == (chosen == 11 && !barred))
            );
            assert_eq!(
                records
                    .iter()
                    .any(|step| step.refusals.iter().any(|refusal| refusal.iid == Some(11))),
                barred
            );
        }
    }
}
