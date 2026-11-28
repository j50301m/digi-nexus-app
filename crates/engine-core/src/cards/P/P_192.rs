//! P-192 Bakemon / バケモン — digimon; purple.
//! Lv: 4; DP: 5000; play cost: 5; form: Champion; attribute: Virus.
//! Traits: ゴースト型/リベレイター.
//! Digivolve: [{"colors": ["purple"], "cost": 2, "level": 3}].
//! effect (en): [On Play] [When Digivolving] By trashing 1 card in your hand, delete 1 of your opponent's level 4 or lower Digimon.
//! inherited_effect (en): ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)
//! security_effect (en): none
//! effect (ja): 【登場時】【進化時】自分の手札1枚を破棄することで、Lv.4以下の相手のデジモン1体を消滅させる。
//! inherited_effect (ja): ≪道連れ≫（このデジモンだけがバトルで消滅したとき、バトルした相手のデジモンを消滅させる）
//! security_effect (ja): none
//! effect (zh-Hant): 【登場時】【進化時】廢除我方手牌1張，並消滅對方1隻Lv.4以下的數碼寶貝。
//! inherited_effect (zh-Hant): 《同行》（在戰鬥中只有此數碼寶貝消滅時，也消滅對方與其戰鬥的數碼寶貝）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 【登场时】【进化时】可丢弃我方的1张手牌，并消灭对方1只等级不高于Lv.4的数码宝贝。
//! inherited_effect (zh-Hans): 《同归于尽》（当在战斗中仅有此数码宝贝被消灭时，同时消灭参与战斗的对方数码宝贝）
//! security_effect (zh-Hans): none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_192::*;

static DELETE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &HAND,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &TARGET)?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::Delete { iid }])
            }))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-192",
    name: "バケモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::GHOST, TypeTrait::LIBERATOR],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing 1 card in your hand, delete 1 of your opponent's level 4 or lower Digimon.",
                "【登場時】【進化時】自分の手札1枚を破棄することで、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】廢除我方手牌1張，並消滅對方1隻Lv.4以下的數碼寶貝。",
                "【登场时】【进化时】可丢弃我方的1张手牌，并消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)",
                "≪道連れ≫（このデジモンだけがバトルで消滅したとき、バトルした相手のデジモンを消滅させる）",
                "《同行》（在戰鬥中只有此數碼寶貝消滅時，也消滅對方與其戰鬥的數碼寶貝）",
                "《同归于尽》（当在战斗中仅有此数码宝贝被消灭时，同时消灭参与战斗的对方数码宝贝）",
            ),
        },
    ],
    effects: &[Effect::staged(
        When::OnPlayOrDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &DELETE,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T537-EARLY-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::TS,
            TypeTrait::ROYAL_BASE,
            TypeTrait::SOC,
            TypeTrait::OLYMPOS_XII,
            TypeTrait::APPMON,
        ],
        ..CardDef::EMPTY
    };
    static TARGET: CardDef = CardDef {
        number: "T537-EARLY-TARGET",
        name: "Target",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECOND: CardDef = CardDef {
        number: "T537-EARLY-SECOND",
        name: "Second",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T537-EARLY-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T537-EARLY-MATCH",
        name: "Match",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[
            TypeTrait::TS,
            TypeTrait::LIBERATOR,
            TypeTrait::ROYAL_BASE,
            TypeTrait::WICKED_GOD,
        ],
        digivolve: &[DigivolveReq {
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T537-EARLY-EVOLUTION",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[TypeTrait::TS, TypeTrait::ROYAL_BASE, TypeTrait::DINOSAUR],
        digivolve: &[DigivolveReq {
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-EARLY-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup() -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE, &TARGET, &SECOND, &TAMER, &MATCH, &EVOLUTION, &DRIVER,
        ]);
        let registry = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 100;
        game.manual_breeding_skip = true;
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
        game.players[1].battle = vec![Instance::new(10, vec![TARGET.number.into()])];
        for p in &mut game.players {
            p.deck = vec![TARGET.number.into(); 12];
            p.security = vec![SecCard::down(TARGET.number.into()); 3];
        }
        (game, registry)
    }
    fn choose(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(choose(selection, false))))
                }
            }
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } if decline && (*min == 0 || *allow_none) => Answer::Iids(vec![]),
            DecisionKind::ChooseCards {
                min, allow_none, ..
            } if decline && (*min == 0 || *allow_none) => Answer::Indices(vec![]),
            DecisionKind::ChooseRevealedRoles { roles, .. } => {
                let mut used = std::collections::BTreeSet::new();
                Answer::RoleIndices(
                    roles
                        .iter()
                        .map(|r| {
                            r.groups
                                .iter()
                                .flat_map(|g| {
                                    let chosen = g
                                        .eligible
                                        .iter()
                                        .filter(|i| !used.contains(*i))
                                        .take(usize::from(g.min))
                                        .copied()
                                        .collect::<Vec<_>>();
                                    used.extend(chosen.iter().copied());
                                    chosen
                                })
                                .collect()
                        })
                        .collect(),
                )
            }
            other => crate::card_test_choices::first_complete_selection(other),
        }
    }
    fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, decline: bool) {
        for _ in 0..64 {
            let Some(d) = engine.decision().cloned() else {
                return;
            };
            let a = choose(&d.kind, decline);
            assert!(!matches!(
                answer(engine, registry, a),
                StepResult::Failed(_)
            ));
        }
        panic!("real public choices did not complete")
    }
    fn act<'r>(engine: &mut Engine<'r>, registry: &'r Registry, action: Action, decline: bool) {
        assert!(!matches!(
            input(engine, registry, Ok(action)),
            StepResult::Failed(_)
        ));
        finish(engine, registry, decline);
    }
    #[test]
    fn discard_cost_can_be_declined_and_paid_before_deletion() {
        for decline in [true, false] {
            let (mut g, r) = setup();
            g.players[0].hand.push(TARGET.number.into());
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::PlayFromHand { player: 0, idx: 0 },
                decline,
            );
            assert_eq!(e.game().players[1].battle.len(), usize::from(decline));
            assert_eq!(e.game().players[0].trash.len(), usize::from(!decline));
        }
    }
    #[test]
    fn inherited_retaliation_is_on_carrier() {
        let (mut g, r) = setup();
        g.players[0].battle[0] = Instance::new(1, vec![CARD.number.into(), TARGET.number.into()]);
        assert!(crate::has_keyword(&g, &r, 1, Property::Retaliation));
    }

    #[test]
    fn inherited_retaliation_resolves_real_attack_and_defense_at_both_seats() {
        for seat in 0..2 {
            for attacking in [false, true] {
                for inherited in [false, true] {
                    let (mut game, registry) = setup();
                    game.turn = if attacking { seat } else { 1 - seat };
                    game.memory = if game.turn == 0 { 10 } else { -10 };
                    let stack = if inherited {
                        vec![CARD.number.into(), TARGET.number.into()]
                    } else {
                        vec![TARGET.number.into(), CARD.number.into()]
                    };
                    game.players[seat].battle = vec![
                        Instance::new(1, stack).with_suspended(!attacking),
                        Instance::new(2, vec![CARD.number.into(), SECOND.number.into()]),
                    ];
                    game.players[1 - seat].battle = vec![
                        Instance::new(10, vec![SOURCE.number.into()]).with_suspended(attacking),
                    ];
                    for player in &mut game.players {
                        player.hand.clear();
                        player.trash.clear();
                    }
                    let mut engine = Engine::new(game, &registry);
                    act(
                        &mut engine,
                        &registry,
                        Action::Attack {
                            attacker: if attacking { 1 } else { 10 },
                            target: crate::AttackTargetData::Digimon(if attacking {
                                10
                            } else {
                                1
                            }),
                        },
                        false,
                    );
                    assert!(engine.decision().is_none());
                    assert_eq!(engine.game().players[seat].battle.len(), 1);
                    assert_eq!(engine.game().players[seat].battle[0].iid, 2);
                    assert_eq!(engine.game().players[1 - seat].battle.is_empty(), inherited);
                    assert!(
                        engine.game().players[seat]
                            .trash
                            .iter()
                            .any(|c| c == CARD.number)
                    );
                    assert!(
                        engine.game().players[seat]
                            .trash
                            .iter()
                            .any(|c| c == TARGET.number)
                    );
                    assert_eq!(
                        engine.game().players[1 - seat]
                            .trash
                            .iter()
                            .any(|c| c == SOURCE.number),
                        inherited
                    );
                    assert_eq!(
                        engine
                            .completed_steps()
                            .iter()
                            .flat_map(|step| step.events.iter())
                            .filter(|event| matches!(
                                event,
                                crate::ClientEvent::KeywordActivated {
                                    keyword: Kw::Retaliation,
                                    ..
                                }
                            ))
                            .count(),
                        usize::from(inherited)
                    );
                }
            }
        }
    }

    #[test]
    fn inherited_retaliation_does_not_activate_for_a_real_double_ko_at_both_seats() {
        for seat in 0..2 {
            let (mut game, registry) = setup();
            game.turn = seat;
            game.memory = if seat == 0 { 10 } else { -10 };
            game.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), TARGET.number.into()],
            )];
            game.players[1 - seat].battle =
                vec![Instance::new(10, vec![TARGET.number.into()]).with_suspended(true)];
            for player in &mut game.players {
                player.hand.clear();
                player.trash.clear();
            }
            let mut engine = Engine::new(game, &registry);
            act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(10),
                },
                false,
            );
            assert!(
                engine
                    .game()
                    .players
                    .iter()
                    .all(|player| player.battle.is_empty())
            );
            assert_eq!(engine.game().players[seat].trash.len(), 2);
            assert_eq!(
                engine.game().players[1 - seat].trash,
                vec![TARGET.number.to_string()]
            );
            assert!(
                !engine
                    .completed_steps()
                    .iter()
                    .flat_map(|step| step.events.iter())
                    .any(|event| matches!(
                        event,
                        crate::ClientEvent::KeywordActivated {
                            keyword: Kw::Retaliation,
                            ..
                        }
                    ))
            );
        }
    }
}
