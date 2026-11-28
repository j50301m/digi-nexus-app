//! P-189 Dimetromon / ディメトロモン — digimon; red.
//! Lv: 4; DP: 6000; play cost: 6; form: Champion; attribute: Virus.
//! Traits: 爬虫類型/リベレイター.
//! Digivolve: [{"colors": ["red"], "cost": 2, "level": 3}].
//! effect (en): [Security] You may play 1 card with the [LIBERATOR] trait and a play cost of 4 or less from your hand or trash without paying the cost.＜Progress＞ (While attacking, your opponent's effects don't affect this Digimon.)
//! inherited_effect (en): [Your Turn] [Once Per Turn] When your opponent's security stack is removed from, gain 1 memory.
//! security_effect (en): none
//! effect (ja): 【セキュリティ】自分の手札/トラッシュから、特徴に「リベレイター」を持つ登場コスト4以下のカード1枚をコストを支払わずに登場できる。≪プログレス≫（アタック中のこのデジモンは相手の効果を受けない）
//! inherited_effect (ja): 【自分のターン】[ターンに1回]相手のセキュリティが減ったとき、メモリー+1。
//! security_effect (ja): none
//! effect (zh-Hant): 《提升》（在攻擊中的此數碼寶貝不受對方的效果影響）
//! inherited_effect (zh-Hant): 【我方回合】［每回合1次］對方安全區卡片減少時，記憶體+1。
//! security_effect (zh-Hant): 【安全區】從我方手牌/廢卡區中，1張擁有「界放者」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。
//! effect (zh-Hans): 【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“界放者”特征且登场费用不高于4的卡牌。
//! effect (zh-Hans): 《进程》（攻击中的此数码宝贝不受到对方的效果影响）
//! inherited_effect (zh-Hans): 【我方的回合】[每回合1次]当对方的安防卡牌减少时，内存值+1。
//! security_effect (zh-Hans): none
//! Q&A: Q4979, Q6520.

use crate::card_query::catalog::p_189 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_189::*;

fn security(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |d| query::LIBERATOR.matches(&d) && d.printed_play_cost().at_most(4),
        &PLAY,
    )
}
fn eligible(ctx: &Ctx) -> bool {
    matches!(&ctx.event,Event::SecurityRemoved{players,..}if players.contains(&(1-ctx.controller)))
}
fn memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-189",
    name: "ディメトロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::REPTILE, TypeTrait::LIBERATOR],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    properties: &[Property::Progress],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 card with the [LIBERATOR] trait and a play cost of 4 or less from your hand or trash without paying the cost.",
                "【セキュリティ】自分の手札/トラッシュから、特徴に「リベレイター」を持つ登場コスト4以下のカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「界放者」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“界放者”特征且登场费用不高于4的卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Progress＞ (While attacking, your opponent's effects don't affect this Digimon.)",
                "≪プログレス≫（アタック中のこのデジモンは相手の効果を受けない）",
                "《提升》（在攻擊中的此數碼寶貝不受對方的效果影響）",
                "《进程》（攻击中的此数码宝贝不受到对方的效果影响）",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your opponent's security stack is removed from, gain 1 memory.",
                "【自分のターン】[ターンに1回]相手のセキュリティが減ったとき、メモリー+1。",
                "【我方回合】［每回合1次］對方安全區卡片減少時，記憶體+1。",
                "【我方的回合】[每回合1次]当对方的安防卡牌减少时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(eligible)),
                run: |ctx| memory(ctx),
            },
        ),
    ],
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
    fn security_free_play_accepts_tamers_and_progress_stays_top() {
        let (mut g, r) = setup();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.clear();
        g.players[0].hand = vec![TAMER.number.into()];
        g.players[0].security = vec![SecCard::down(CARD.number.into())];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            false,
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some(TAMER.number))
        );
        assert!(CARD.properties.contains(&Property::Progress));
    }
    #[test]
    fn inherited_security_removal_is_opponent_only_and_once_per_turn() {
        let (mut g, r) = setup();
        g.memory = 5;
        g.players[0].hand.clear();
        g.players[0].battle[0] = Instance::new(1, vec![CARD.number.into(), SOURCE.number.into()]);
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            true,
        );
        assert_eq!(e.game().memory, 6);
        assert_eq!(e.game().players[1].security.len(), 2);
    }
    #[test]
    fn own_security_removal_does_not_spend_opponent_removal_once_per_turn() {
        static REMOVE: CardDef = CardDef {
            number: "T537-OWN-SECURITY-REMOVE",
            name: "Remove",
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
                        Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let (mut game, _) = setup();
        game.memory = 5;
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &TARGET, &REMOVE]);
        let registry = Registry::new(cards);
        game.players[0].hand.clear();
        game.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into(), SOURCE.number.into()]),
            Instance::new(2, vec![REMOVE.number.into()]),
        ];
        let mut engine = Engine::new(game, &registry);
        act(
            &mut engine,
            &registry,
            Action::ActivateMain { iid: 2 },
            true,
        );
        assert_eq!(engine.game().memory, 5);
        act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            true,
        );
        assert_eq!(engine.game().memory, 6);
    }
    #[test]
    fn actual_progress_is_top_only_and_second_removal_gains_no_memory_at_both_seats() {
        for seat in [0, 1] {
            let (mut game, registry) = setup();
            game.memory = 5;
            game.players[0].hand.clear();
            game.players[0].battle = vec![
                Instance::new(1, vec![CARD.number.into(), SOURCE.number.into()]),
                Instance::new(2, vec![CARD.number.into()]),
            ];
            game.players[1].security = vec![SecCard::down(TAMER.number.into()); 3];
            if seat == 1 {
                game.players.swap(0, 1);
                game.turn = 1;
                game.memory = -5;
            }
            assert!(!crate::has_keyword(&game, &registry, 1, Property::Progress));
            assert!(crate::has_keyword(&game, &registry, 2, Property::Progress));
            assert!(!crate::has_keyword(
                &game,
                &registry,
                10,
                Property::Progress
            ));
            let mut engine = Engine::new(game, &registry);
            for attacker in [1, 2] {
                act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker,
                        target: crate::AttackTargetData::Player,
                    },
                    true,
                );
                assert_eq!(engine.game().memory, if seat == 0 { 6 } else { -6 });
            }
            assert_eq!(engine.game().players[1 - seat].security.len(), 1);
        }
    }
}
