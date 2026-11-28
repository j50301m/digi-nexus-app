//! P-188 DemiVeemon / チビモン — digi-egg; blue.
//! Lv: 2; DP: None; play cost: None; form: In-Training; attribute: None.
//! Traits: 幼竜型.
//! Digivolve: [].
//! effect (en): none
//! inherited_effect (en): [Your Turn] [Once Per Turn] When any of your blue Tamers are played, ＜Draw 1＞.
//! security_effect (en): none
//! effect (ja): none
//! inherited_effect (ja): 【自分のターン】[ターンに1回]青の自分のテイマーが登場したとき、≪1ドロー≫。
//! security_effect (ja): none
//! effect (zh-Hant): -
//! inherited_effect (zh-Hant): 【我方回合】［每回合1次］我方藍色馴獸師登場時，《1抽》。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): none
//! inherited_effect (zh-Hans): 【我方的回合】[每回合1次]当我方的蓝色驯兽师登场时，《抽1张卡》。
//! security_effect (zh-Hans): none

use crate::cards::prelude::*;

fn eligible(ctx: &Ctx) -> bool {
    matches!(&ctx.event,Event::CardsPlayed { members } if members.iter().any(|m|m.player==ctx.controller&&m.facts.as_ref().is_some_and(|d|d.is_tamer&&d.colors.contains(&Color::Blue))))
}
fn draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-188",
    name: "チビモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[TypeTrait::BABY_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When any of your blue Tamers are played, ＜Draw 1＞.",
            "【自分のターン】[ターンに1回]青の自分のテイマーが登場したとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］我方藍色馴獸師登場時，《1抽》。",
            "【我方的回合】[每回合1次]当我方的蓝色驯兽师登场时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(eligible)),
            run: |ctx| draw(ctx),
        },
    )],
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
    fn blue_tamer_play_draws_once_and_other_colour_does_not() {
        let (mut g, r) = setup();
        g.players[0].battle[0] = Instance::new(1, vec![CARD.number.into(), TARGET.number.into()]);
        g.players[0].hand = vec![TAMER.number.into(), TAMER.number.into()];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::PlayFromHand { player: 0, idx: 0 },
            false,
        );
        assert_eq!(e.game().players[0].deck.len(), 11);
        act(
            &mut e,
            &r,
            Action::PlayFromHand { player: 0, idx: 0 },
            false,
        );
        assert_eq!(e.game().players[0].deck.len(), 11);
    }
    #[test]
    fn red_tamer_does_not_trigger_blue_tamer_draw() {
        let (mut g, r) = setup();
        g.players[0].battle[0] = Instance::new(1, vec![CARD.number.into(), TARGET.number.into()]);
        g.players[0].hand = vec!["ST1-12".into()];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::PlayFromHand { player: 0, idx: 0 },
            false,
        );
        assert_eq!(e.game().players[0].deck.len(), 12);
    }
    #[test]
    fn unrelated_red_tamer_does_not_spend_blue_tamer_once_per_turn() {
        let (mut game, registry) = setup();
        game.players[0].battle[0] =
            Instance::new(1, vec![CARD.number.into(), TARGET.number.into()]);
        game.players[0].hand = vec!["ST1-12".into(), TAMER.number.into()];
        let mut engine = Engine::new(game, &registry);
        act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
            false,
        );
        assert_eq!(engine.game().players[0].deck.len(), 12);
        act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
            false,
        );
        assert_eq!(engine.game().players[0].deck.len(), 11);
    }
}
