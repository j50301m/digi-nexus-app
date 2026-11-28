//! BT15-048 Togemon (X Antibody)（トゲモンX抗体） — Digimon / Green / Lv.4 / DP 5000 / play 5 / digivolve Green 2
//!   from Lv.3 / Champion / Data
//! Traits: Vegetation / X-Antibody
//! [Special Digivolution Condition] [Digivolve] [Togemon]: Cost 0
//! [Effect]
//!   [When Digivolving] 1 of your opponent's Digimon can't unsuspend until the end of their turn. If
//!     [Togemon] or [X Antibody] is in this Digimon's digivolution cards, suspend 1 of your
//!     opponent's Digimon.
//! [Inherited Effect]
//!   [Your Turn] This Digimon gets +1000 DP for each of your opponent's suspended Digimon.
//! [Security] (none)
//!
//! Q&A references: Q1827, Q1834.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_048::RESTRICT_PICK;
use crate::decision::prompt::catalog::bt15_048::SUSPEND_PICK;

/// Whether a digivolution UNDER-card of `me` (below the active top, §4-3-2) is NAMED [Togemon] or
/// NAMED [X Antibody]. Both brackets are §2-3-1-2 exact name references: Q1827/Q1834 answer this
/// exact idiom with "having a card with [X Antibody] in its traits doesn't count", so the
/// [X-Antibody] TRAIT is NOT a match here — while BT9-109, the Option literally named [X Antibody]
/// (which carries no such trait), is.
fn x_antibody_or_togemon_under(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::bt15_048::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::bt15_048::NAME_EXACT_2)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PICK)? {
        return Ok(Outcome::then_sequence(
            vec![Op::Restrict {
                iid,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            }],
            |ctx, _| suspend_with_named_source(ctx),
        ));
    }
    suspend_with_named_source(ctx)
}

fn suspend_with_named_source(ctx: &Ctx) -> RunResult {
    if !ctx
        .self_iid
        .clone()
        .clone()
        .is_some_and(|iid| x_antibody_or_togemon_under(ctx, iid))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
            None => Outcome::Nothing,
        },
    )
}
pub static CARD: CardDef = CardDef {
    number: "BT15-048",
    name: "トゲモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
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
        DigivolveReq {
            name_exact: Some("トゲモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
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
            "[When Digivolving] 1 of your opponent's Digimon can't unsuspend until the end of their turn. If [Togemon] or [X Antibody] is in this Digimon's digivolution cards, suspend 1 of your opponent's Digimon.",
            "【進化時】相手のターン終了まで、相手のデジモン1体はアクティブにならない。このデジモンの進化元に「トゲモン」/「X抗体」があるなら、相手のデジモン1体をレストさせる。",
            "【進化時】在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。若此數碼寶貝的進化元中有「仙人掌獸」/「X抗體」，使對方1隻數碼寶貝休息。",
            "【进化时】直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。若此数码宝贝的进化源中存在“仙人掌兽”/“X抗体”，则将对方的1只数码宝贝转换为休息状态。",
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
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_battle(Side::Opponent, |inst| {
                    inst.suspended()
                        && top_card_def(pctx.game, pctx.registry, inst.iid())
                            .is_some_and(|d| d.is_digimon())
                })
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

    static TOGEMON: CardDef = CardDef {
        number: "T-TOGE",
        name: "トゲモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PLAIN3: CardDef = CardDef {
        number: "T-P3",
        name: "Plain3",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // BT9-109's shape: an Option NAMED [X Antibody] that does NOT carry the [X-Antibody] trait —
    // the only thing the bracket actually matches (Q1827).
    static XAB_OPTION: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // The inverse fixture: the [X-Antibody] TRAIT with a name that matches NEITHER bracket, so the
    // trait reading and the name reading disagree about it.
    static XTRAIT3: CardDef = CardDef {
        number: "T-XT3",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving] over a [Togemon] source: restrict 1 opp from unsuspending, AND (Togemon in
    // stack) suspend a second opponent Digimon.
    #[test]
    fn digivolving_over_togemon_restricts_and_suspends() {
        let reg = Registry::new(vec![&CARD, &TOGEMON, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TOGE"], false)); // a [Togemon] source
        g.players[0].hand = vec!["BT15-048".into()];
        g.players[0].deck = vec!["T-FOE".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // restrict target
        g.players[1].battle.push(inst(11, &["T-FOE"], false)); // suspend target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            // The Togemon source matches BOTH digivolve lines (printed Green cost 2 + special cost 0),
            // so the digivolve first asks which cost line to use (a ChooseMode).
            if let DecisionKind::ChooseMode { .. } = &d.kind {
                r = e.answer_choice(Answer::Number(0));
                continue;
            }
            if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                r = e.answer_choice(Answer::Number(options.len() as i32));
                continue;
            }
            r = match label {
                l if l.as_ref() == Some(&RESTRICT_PICK) => e.answer_choice(Answer::Iids(vec![10])),
                l if l.as_ref() == Some(&SUSPEND_PICK) => {
                    assert!(
                        crate::collect_modifiers(e.game(), &reg, 10)
                            .contains(&Modifier::Restrict(Restriction::Unsuspend))
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "iid 10 can't unsuspend"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended,
            "iid 11 suspended (Togemon in stack)"
        );
    }

    // [When Digivolving] over a NON-Togemon, non-X source: only the restrict half fires (no suspend).
    #[test]
    fn digivolving_over_plain_source_no_suspend() {
        let reg = Registry::new(vec![&CARD, &PLAIN3, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P3"], false)); // a plain Lv.3 source
        g.players[0].hand = vec!["BT15-048".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_suspend = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let label = e.decision().expect("d").prompt.label.clone();
            if label.as_ref() == Some(&SUSPEND_PICK) {
                saw_suspend = true;
            }
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert!(
            !saw_suspend,
            "no [Togemon]/[X Antibody] in stack → no suspend half"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.suspended),
            "no opponent suspended"
        );
    }

    // §2-3-1-2 / Q1827: a card NAMED [X Antibody] among the digivolution cards satisfies the bracket.
    #[test]
    fn digivolving_over_named_x_antibody_suspends() {
        let reg = Registry::new(vec![&CARD, &PLAIN3, &XAB_OPTION, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        // bottom→top: the [X Antibody] Option, then a plain Lv.3 as the active top.
        g.players[0].battle.push(inst(1, &["T-XAB", "T-P3"], false));
        g.players[0].hand = vec!["BT15-048".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                r = e.answer_choice(Answer::Number(options.len() as i32));
                continue;
            }
            r = match label {
                l if l.as_ref() == Some(&RESTRICT_PICK) => e.answer_choice(Answer::Iids(vec![10])),
                l if l.as_ref() == Some(&SUSPEND_PICK) => e.answer_choice(Answer::Iids(vec![11])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended,
            "a card NAMED [X Antibody] under the top satisfies the bracket"
        );
    }

    // Q1827/Q1834: the [X-Antibody] TRAIT does NOT satisfy "[X Antibody] is in this Digimon's
    // digivolution cards" — the source below carries the trait but is named neither bracket.
    #[test]
    fn digivolving_over_x_antibody_trait_only_source_no_suspend() {
        let reg = Registry::new(vec![&CARD, &XTRAIT3, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-XT3"], false)); // [X-Antibody] TRAIT, name "Traitmon"
        g.players[0].hand = vec!["BT15-048".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_suspend = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            if label.as_ref() == Some(&SUSPEND_PICK) {
                saw_suspend = true;
            }
            if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                r = e.answer_choice(Answer::Number(options.len() as i32));
                continue;
            }
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert!(
            !saw_suspend,
            "the [X-Antibody] TRAIT is not the NAME [X Antibody] → no suspend half"
        );
        let c = e.committed();
        // The restrict half proves the [When Digivolving] effect really ran — without it the absence
        // of a suspend would be vacuous (a digivolve that never happened looks the same).
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the unconditional restrict half still fired"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.suspended),
            "no opponent suspended"
        );
    }

    // Inherited [Your Turn]: +1000 DP per opponent suspended Digimon.
    #[test]
    fn inherited_dp_per_opponent_suspended() {
        let reg = Registry::new(vec![&CARD, &PLAIN3, &FOE]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0]
            .battle
            .push(inst(1, &["BT15-048", "T-P3"], false)); // Togemon X under a Lv.3
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // suspended → +1000
        g.players[1].battle.push(inst(11, &["T-FOE"], true)); // suspended → +1000
        g.players[1].battle.push(inst(12, &["T-FOE"], false)); // unsuspended → +0
        // carrier top is the Lv.3 (3000) + 2×1000 = 5000.
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000);
    }

    #[test]
    fn resting_selection_does_not_force_suspending_an_active_alternative() {
        use crate::card_deadline_test_support::{act, answer, mixed_suspension_game};
        let registry = crate::card_registry();
        for owner in 0..2 {
            let mut game = mixed_suspension_game(owner);
            game.players[1 - owner].battle[1] =
                crate::card_deadline_test_support::instance(11, &["ST1-03"]);
            game.players[owner].hand = vec![CARD.number.into()];
            game.players[owner]
                .battle
                .push(crate::card_deadline_test_support::instance(1, &["ST4-06"]));
            let mut engine = Engine::new(game, &registry);
            let mut result = act(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: owner,
                    hand_idx: 0,
                    target: 1,
                },
            );
            assert_eq!(result, StepResult::AwaitDecision);
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref(),
                Some(&*RESTRICT_PICK)
            );
            result = answer(&mut engine, &registry, Answer::Iids(vec![11]));
            assert_eq!(result, StepResult::AwaitDecision);
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref(),
                Some(&*SUSPEND_PICK)
            );
            result = answer(&mut engine, &registry, Answer::Iids(vec![10]));

            assert_eq!(
                result,
                StepResult::Idle,
                "unexpected remaining decision: {:?}",
                engine.decision()
            );
            let active = engine.committed().players[1 - owner]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap();
            assert!(
                !active.suspended,
                "a legal resting target must not force a different active target"
            );
            assert!(
                engine.events().iter().all(|event| !matches!(
                    event,
                    crate::ClientEvent::SuspendChanged {
                        suspended: true,
                        ..
                    }
                )),
                "choosing an already-resting target creates no new suspension"
            );
            assert!(
                crate::collect_modifiers(engine.committed(), &registry, 11)
                    .contains(&Modifier::Restrict(Restriction::Unsuspend)),
                "the independent restriction keeps its separately chosen recipient"
            );
        }
    }
}
