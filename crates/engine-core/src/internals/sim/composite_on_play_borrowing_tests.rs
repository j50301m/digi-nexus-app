//! Composite printed headings retain their individual timing when borrowed.
use crate::cards::prelude::{Op, Outcome};
use crate::state_selection_test_support::{answer, input};
use crate::*;
const DRAW: EffectBox = EffectBox {
    turn: TurnScope::Always,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: u8::from(matches!(
                &ctx.event,
                crate::cards::prelude::Event::InvokedOnPlay { .. }
            )),
        }]))
    },
};
static UNION: CardDef = CardDef {
    number: "T589-UNION",
    name: "Composite printed donor",
    traits: &[TypeTrait::ZAXON],
    card_type: CardType::Digimon,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    effects: &[Effect::new(When::OnPlayOrDigivolving, DRAW)],
    ..CardDef::EMPTY
};
static TRIPLE: CardDef = CardDef {
    number: "T589-TRIPLE",
    name: "Triple printed donor",
    card_type: CardType::Digimon,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    effects: &[Effect::new(When::WhenPlayedDigivolvingOrAttacking, DRAW)],
    ..CardDef::EMPTY
};
static SINGLE: CardDef = CardDef {
    number: "T589-SINGLE",
    card_type: CardType::Digimon,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    effects: &[Effect::new(When::OnPlay, DRAW)],
    ..CardDef::EMPTY
};
static WRONG: CardDef = CardDef {
    number: "T589-WRONG",
    card_type: CardType::Digimon,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    effects: &[Effect::new(When::WhenDigivolving, DRAW)],
    ..CardDef::EMPTY
};
static FILL: CardDef = CardDef {
    number: "T589-FILL",
    card_type: CardType::Tamer,
    ..CardDef::EMPTY
};
fn borrow(ctx: &Ctx, security: bool, top_under: bool) -> RunResult {
    let host = ctx.game.test_reference(1);
    let invocation = EffectInvocationData {
        as_this_effect: Some(host.clone()),
        ..EffectInvocationData::default()
    };
    Ok(Outcome::Sequence(vec![if security {
        Op::ActivateSecurityEffectBox {
            invocation,
            player: ctx.controller,
            sec_index: 0,
            when: When::OnPlay,
        }
    } else {
        Op::ActivateEffectBox {
            target_iid: host,
            invocation,
            when: When::OnPlay,
            include_under: false,
            only_bottom: !top_under,
            only_top_under: top_under,
        }
    }]))
}
static BOTTOM: CardDef = CardDef {
    number: "T589-BOTTOM",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            uses_per_turn: 0,
            run: |ctx| borrow(ctx, false, false),
            ..DRAW
        },
    )],
    ..CardDef::EMPTY
};
static TOP_UNDER: CardDef = CardDef {
    number: "T589-TOP-UNDER",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            uses_per_turn: 0,
            run: |ctx| borrow(ctx, false, true),
            ..DRAW
        },
    )],
    ..CardDef::EMPTY
};
static SECURITY: CardDef = CardDef {
    number: "T589-SECURITY",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            uses_per_turn: 0,
            run: |ctx| borrow(ctx, true, false),
            ..DRAW
        },
    )],
    ..CardDef::EMPTY
};
fn game(owner: Pid) -> Game {
    let mut g = Game::new();
    g.turn = owner;
    g.phase = Phase::Main;
    g.turn_count = 5;
    g.memory = if owner == 0 { 5 } else { -5 };
    g.next_iid = 100;
    for p in &mut g.players {
        p.deck = vec![FILL.number.into(); 12];
        p.security = vec![SecCard::down(FILL.number.into()); 5];
    }
    g
}
fn settle<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult) {
    for _ in 0..24 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let d = e.decision().expect("real invoked box question");
        let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
            Answer::Number(0)
        } else {
            crate::card_test_choices::first_complete_selection(&d.kind)
        };
        step = answer(e, r, a);
    }
    assert_eq!(step, StepResult::Idle);
}
#[test]
fn borrowed_bottom_and_top_under_include_on_play_branch_of_the_same_printed_box() {
    let r = Registry::new(vec![
        &UNION, &TRIPLE, &SINGLE, &WRONG, &FILL, &BOTTOM, &TOP_UNDER, &SECURITY,
    ]);
    for owner in 0..2 {
        for host in [&BOTTOM, &TOP_UNDER] {
            for donor in [&UNION, &TRIPLE, &SINGLE, &WRONG] {
                let mut g = game(owner);
                let stack = if host.number == BOTTOM.number {
                    vec![donor.number.into(), FILL.number.into(), host.number.into()]
                } else {
                    vec![FILL.number.into(), donor.number.into(), host.number.into()]
                };
                g.players[owner].battle = vec![Instance::new(1, stack)];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
                settle(&mut e, &r, step);
                assert_eq!(
                    e.committed().players[owner].hand.len(),
                    usize::from(donor.number != WRONG.number),
                    "{} via {}",
                    donor.number,
                    host.number
                );
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
                settle(&mut e, &r, step);
                assert_eq!(
                    e.committed().players[owner].hand.len(),
                    usize::from(donor.number != WRONG.number),
                    "same printed box uses once"
                );
            }
        }
    }
}
#[test]
fn borrowed_security_on_play_includes_composite_only_when_face_up() {
    let r = Registry::new(vec![&UNION, &TRIPLE, &SINGLE, &WRONG, &FILL, &SECURITY]);
    for owner in 0..2 {
        for donor in [&UNION, &TRIPLE, &SINGLE, &WRONG] {
            for faceup in [false, true] {
                let mut g = game(owner);
                g.players[owner].battle = vec![Instance::new(1, vec![SECURITY.number.into()])];
                g.players[owner].security = vec![SecCard {
                    card: donor.number.into(),
                    faceup,
                }];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
                settle(&mut e, &r, step);
                assert_eq!(
                    e.committed().players[owner].hand.len(),
                    usize::from(faceup && donor.number != WRONG.number),
                    "{} faceup={faceup}",
                    donor.number
                );
                assert_eq!(e.committed().players[owner].security.len(), 1);
            }
        }
    }
}

#[test]
fn printed_timing_membership_includes_self_headings_but_not_broadcast_aliases() {
    for (union, members) in [
        (
            When::OnPlayOrDigivolving,
            vec![When::OnPlay, When::WhenDigivolving],
        ),
        (
            When::WhenPlayedDigivolvingOrAttacking,
            vec![When::OnPlay, When::WhenDigivolving, When::WhenAttacking],
        ),
        (
            When::WhenDigivolvingOrAttacking,
            vec![When::WhenDigivolving, When::WhenAttacking],
        ),
        (
            When::WhenPlayedOrAttacking,
            vec![When::OnPlay, When::WhenAttacking],
        ),
        (
            When::EndOfAttackOrEndOfOpponentTurn,
            vec![When::EndOfAttack, When::EndOfOpponentTurn],
        ),
        (
            When::WhenDigivolvingOrEndOfAttack,
            vec![When::WhenDigivolving, When::EndOfAttack],
        ),
    ] {
        for when in [
            When::OnPlay,
            When::WhenDigivolving,
            When::WhenAttacking,
            When::EndOfAttack,
            When::EndOfOpponentTurn,
            When::Main,
            When::Counter,
            When::Security,
        ] {
            assert_eq!(
                union.includes_timing(when),
                members.contains(&when),
                "{union:?} / {when:?}"
            );
        }
        assert!(union.includes_timing(union));
    }
    for (observer, broadcast) in [
        (When::BeforeDeckTrash, When::WouldTrashDeck),
        (When::WhenYourTamerDigivolves, When::WhenYouDigivolve),
        (When::WhenPlayedOrYouDigivolve, When::WhenPlayed),
    ] {
        assert!(observer.responds_to(broadcast));
        assert!(!observer.includes_timing(broadcast));
        assert!(observer.includes_timing(observer));
    }
}
#[test]
fn actual_apocalymon_borrows_a_composite_on_play_box_from_the_card_it_places() {
    let apocalymon = cards::card("BT15-102").expect("formal card");
    let r = Registry::new(vec![apocalymon, &UNION, &FILL]);
    for owner in 0..2 {
        let mut g = game(owner);
        g.players[owner].battle = vec![Instance::new(1, vec![apocalymon.number.into()])];
        g.players[owner].trash = vec![UNION.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::Pass));
        settle(&mut e, &r, step);
        assert_eq!(e.committed().players[owner].hand.len(), 1);
        assert_eq!(
            e.committed().players[owner].battle[0].stack(),
            &[UNION.number, apocalymon.number]
        );
    }
}
#[test]
fn actual_machinedramon_prefilter_accepts_a_face_up_zaxon_composite_on_play() {
    let machinedramon = cards::card("BT23-060").expect("formal card");
    let r = Registry::new(vec![machinedramon, &UNION, &FILL]);
    for owner in 0..2 {
        for faceup in [false, true] {
            let mut g = game(owner);
            g.players[owner].battle = vec![Instance::new(1, vec![machinedramon.number.into()])];
            g.players[owner].security = vec![SecCard {
                card: UNION.number.into(),
                faceup,
            }];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Player,
                }),
            );
            settle(&mut e, &r, step);
            assert_eq!(e.committed().players[owner].hand.len(), usize::from(faceup));
            assert_eq!(e.committed().players[1 - owner].security.len(), 3);
        }
    }
}
#[test]
fn formal_ex3_inherited_effects_read_composite_on_play_headings_in_real_attacks() {
    static ENEMY: CardDef = CardDef {
        number: "T589-ENEMY",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };
    let inherited = ["EX3-005", "EX3-007", "EX3-047", "EX3-048", "EX3-052"]
        .map(|n| cards::card(n).expect("formal card"));
    let mut all = vec![&UNION, &WRONG, &FILL, &ENEMY];
    all.extend(inherited);
    let r = Registry::new(all);
    for owner in 0..2 {
        for base in inherited {
            for donor in [&UNION, &WRONG] {
                let has_on_play = donor.number == UNION.number;
                let mut g = game(owner);
                g.players[owner].battle = vec![Instance::new(
                    1,
                    vec![base.number.into(), donor.number.into()],
                )];
                g.players[1 - owner].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: AttackTargetData::Player,
                    }),
                );
                settle(&mut e, &r, step);
                let extra_dp =
                    i32::from(has_on_play && ["EX3-047", "EX3-048"].contains(&base.number)) * 1000;
                assert_eq!(
                    effective_dp(e.game(), &r, 1),
                    7000 + extra_dp,
                    "{} on {}",
                    base.number,
                    donor.number
                );
                let deletes = has_on_play && ["EX3-005", "EX3-007"].contains(&base.number);
                assert_eq!(
                    e.committed().players[1 - owner].battle.len(),
                    usize::from(!deletes)
                );
                let extra_check = usize::from(has_on_play && base.number == "EX3-052");
                assert_eq!(
                    e.committed().players[1 - owner].security.len(),
                    4 - extra_check
                );
            }
        }
    }
}

#[test]
fn formal_lavogaritamon_inherited_memory_sees_a_composite_on_play_host() {
    static DELETER: CardDef = CardDef {
        number: "T589-DELETE",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                uses_per_turn: 0,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(20),
                    }]))
                },
                ..DRAW
            },
        )],
        ..CardDef::EMPTY
    };
    let base = cards::card("EX3-011").expect("formal card");
    let r = Registry::new(vec![base, &UNION, &WRONG, &FILL, &DELETER]);
    for owner in 0..2 {
        for donor in [&UNION, &WRONG] {
            let mut g = game(owner);
            g.players[owner].battle = vec![
                Instance::new(1, vec![base.number.into(), donor.number.into()]),
                Instance::new(2, vec![DELETER.number.into()]),
            ];
            g.players[1 - owner].battle = vec![Instance::new(20, vec![UNION.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
            settle(&mut e, &r, step);
            let expected = 5 + i32::from(donor.number == UNION.number);
            assert_eq!(
                e.committed().memory,
                if owner == 0 { expected } else { -expected }
            );
        }
    }
}
