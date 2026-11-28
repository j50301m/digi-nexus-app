//! P-183 Gaiomon / ガイオウモン — digimon; black,red.
//! Lv: 6; DP: 13000; play cost: 13; form: Mega; attribute: Virus.
//! Traits: 竜人型/X抗体.
//! Digivolve: [{"colors": ["black", "red"], "cost": 5, "level": 5}].
//! effect (en): ＜Reboot＞ ＜Blocker＞[When Digivolving] Until your opponent's turn ends, 1 of your opponent's Digimon gains "[Start of Your Main Phase] This Digimon attacks." Then, this Digimon may attack.[All Turns] [Once Per Turn] When attack targets change, trash your opponent's top security card.(Rule) Name: Also treated as having [Greymon].
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): ≪再起動≫≪ブロッカー≫【進化時】相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。その後、このデジモンでアタックできる。【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、相手のセキュリティを上から1枚破棄する。〈ルール〉名称:「グレイモン」を含むものとしても扱う。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 《再起動》《格擋》【進化時】在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。之後，可以使用此數碼寶貝進行攻擊。【雙方回合】［每回合1次］攻擊對象變更時，從對方安全區最上面廢除1張卡片。〈規則〉名稱：也可視為包含「暴龍獸」的卡片。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 《重启》《阻挡者》
//! effect (zh-Hans): 【进化时】直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。此后，可以用此数码宝贝进行攻击。
//! effect (zh-Hans): 【双方的回合】[每回合1次]当攻击对象被变更时，丢弃对方安防区最上方的1张卡牌。
//! effect (zh-Hans): <规则>名称：也视为包含“暴龙兽”。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q4627, Q4628.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_183::*;

fn evolve(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)?;
    let ops = target
        .into_iter()
        .map(|iid| Op::GrantEffect {
            targets: vec![iid],
            source: CARD.number.into(),
            effect_idx: 1,
            expires: until_their_turn_end(ctx),
        })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        return attack(ctx);
    };
    Ok(Outcome::then_sequence(ops, |ctx, _| attack(ctx)))
}
fn attack(ctx: &Ctx) -> RunResult {
    Ok(ctx.self_iid.clone().map_or(Outcome::Nothing, |attacker| {
        Outcome::Sequence(vec![Op::OptionalDigimonAttack {
            attacker,
            scope: OptionalAttackScope::Any,
            end_of_turn: false,
        }])
    }))
}
fn granted(ctx: &Ctx) -> RunResult {
    Ok(ctx.self_iid.clone().map_or(Outcome::Nothing, |attacker| {
        Outcome::Sequence(vec![Op::ForceAttack {
            attacker,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        }])
    }))
}
fn switched(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-183",
    name: "ガイオウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::DRAGONKIN, TypeTrait::X_ANTIBODY],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Reboot, Property::Blocker],
    also_having: &["グレイモン"],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Reboot＞ ＜Blocker＞",
                "≪再起動≫≪ブロッカー≫",
                "《再起動》《格擋》",
                "《重启》《阻挡者》",
            ),
        },
        EffectText {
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
                "[When Digivolving] Until your opponent's turn ends, 1 of your opponent's Digimon gains \"[Start of Your Main Phase] This Digimon attacks.\" Then, this Digimon may attack.",
                "【進化時】相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。その後、このデジモンでアタックできる。",
                "【進化時】在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。之後，可以使用此數碼寶貝進行攻擊。",
                "【进化时】直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。此后，可以用此数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When attack targets change, trash your opponent's top security card.",
                "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］攻擊對象變更時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击。",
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
                run: |ctx| evolve(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted(ctx),
            },
        ),
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| switched(ctx),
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
            DecisionKind::ChooseMode {
                labels,
                decline: no,
                ..
            } => {
                let picked = if decline {
                    no.unwrap_or(0)
                } else {
                    labels
                        .iter()
                        .enumerate()
                        .find(|(index, _)| Some(*index) != *no)
                        .map_or(0, |(index, _)| index)
                };
                Answer::Number(picked as i32)
            }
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
    fn granted_effect_is_installed_only_on_the_selected_opponent() {
        let (mut g, r) = setup();
        g.players[1]
            .battle
            .push(Instance::new(11, vec![SECOND.number.into()]));
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            true,
        );
        assert_eq!(
            e.game().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .installed()
                .len(),
            1
        );
        assert!(
            e.game().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .installed()
                .is_empty()
        );
        assert!(crate::has_keyword(e.game(), &r, 1, Property::Reboot));
        assert!(crate::has_keyword(e.game(), &r, 1, Property::Blocker));
        assert!(crate::name_matches_contains(e.game(), &r, 1, "グレイモン"));
        assert!(!crate::name_matches_contains(
            e.game(),
            &r,
            11,
            "グレイモン"
        ));
    }
    #[test]
    fn granted_attack_runs_at_opponents_start_of_main() {
        let (mut game, registry) = setup();
        game.players[0].security = vec![SecCard::down(TAMER.number.into()); 3];
        let mut engine = Engine::new(game, &registry);
        act(
            &mut engine,
            &registry,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            true,
        );
        act(&mut engine, &registry, Action::Pass, true);
        assert_eq!(engine.game().turn, 1);
        assert_eq!(engine.game().phase, Phase::Main);
        assert!(engine.game().players[1].battle[0].suspended);
        assert_eq!(engine.game().players[0].security.len(), 2);
    }
    #[test]
    fn genuine_block_target_switch_trashes_once_before_check() {
        let (mut game, registry) = setup();
        game.players[0].hand.clear();
        game.players[0].battle[0] = Instance::new(1, vec![CARD.number.into()]);
        game.players[1].battle[0] = Instance::new(10, vec!["ST1-06".into()]);
        let mut engine = Engine::new(game, &registry);
        act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            false,
        );
        assert_eq!(engine.game().players[1].security.len(), 2);
        assert!(engine.game().players[1].battle.is_empty());
    }
    #[test]
    fn accepted_evolution_attack_follows_grant_at_both_seats() {
        for seat in [0, 1] {
            let (mut game, registry) = setup();
            if seat == 1 {
                game.players.swap(0, 1);
                game.turn = 1;
                game.memory = -10;
            }
            let mut engine = Engine::new(game, &registry);
            act(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                },
                false,
            );
            assert_eq!(
                engine.game().players[1 - seat].battle[0].installed().len(),
                1
            );
            assert!(engine.game().players[seat].battle[0].suspended);
            assert_eq!(engine.game().players[1 - seat].security.len(), 2);
        }
    }
    #[test]
    fn second_real_block_switch_does_not_trash_again_at_both_seats() {
        for seat in [0, 1] {
            let (mut game, registry) = setup();
            game.players[0].hand.clear();
            game.players[0].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![SOURCE.number.into()]),
            ];
            game.players[1].battle = vec![
                Instance::new(10, vec!["ST1-06".into()]),
                Instance::new(11, vec!["ST1-06".into()]),
            ];
            if seat == 1 {
                game.players.swap(0, 1);
                game.turn = 1;
                game.memory = -10;
            }
            let mut engine = Engine::new(game, &registry);
            for attacker in [1, 2] {
                act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker,
                        target: crate::AttackTargetData::Player,
                    },
                    false,
                );
                assert_eq!(engine.game().players[1 - seat].security.len(), 2);
            }
            assert!(engine.game().players[1 - seat].battle.is_empty());
        }
    }
}
