//! P-173 RustTyrannomon / ラストティラノモン — digimon; green/black; play cost 13.
//! Level: 6; DP: 13000; Form: Mega; Attribute: Virus; Traits: サイボーグ型.
//! Digivolve: [{"colors": ["green", "black"], "cost": 5, "level": 5}].
//! Effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[Tyrannomon] in name: Cost 4
//! Effect (en): ＜Collision＞ ＜Piercing＞ ＜Blocker＞[When Digivolving] ＜De-Digivolve 4＞ 1 of your opponent's Digimon.[All Turns] [Once Per Turn] When any of your opponent's Digimon are deleted in battle, this Digimon may unsuspend.
//! Effect (ja): [特殊進化] 〔進化〕名称に「ティラノモン」を含むLv.5:コスト4
//! Effect (ja): ≪衝突≫≪貫通≫≪ブロッカー≫【進化時】相手のデジモン1体を≪退化4≫。【お互いのターン】[ターンに1回]相手のデジモンがバトルで消滅したとき、このデジモンをアクティブにできる。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): none
//! Security (ja): none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_173::*;

fn de_digivolve(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &DE_DIGIVOLVE)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 4 }])
        }))
}
fn ready(ctx: &ActivationCtx) -> RunResult {
    if !ctx.event.deletions().iter().any(|d| {
        d.owner != ctx.controller
            && d.cause == Cause::Battle
            && d.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&READY)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-173",
    name: "ラストティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::CYBORG],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            cost: 5,
            level: Some(5),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            cost: 5,
            level: Some(5),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            name: Some("ティラノモン"),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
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
                "[When Digivolving] ＜De-Digivolve 4＞ 1 of your opponent's Digimon.",
                "【進化時】相手のデジモン1体を≪退化4≫。",
                "【進化時】將對方1隻數碼寶貝《退化4》。",
                "【进化时】将对方的1只数码宝贝《退化4》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your opponent's Digimon are deleted in battle, this Digimon may unsuspend.",
                "【お互いのターン】[ターンに1回]相手のデジモンがバトルで消滅したとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］對方的數碼寶貝在對戰中消滅時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当对方的数码宝贝因战斗被消灭时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Property(1),
                PassiveEffectRef::Property(2),
            ],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Collision＞ ＜Piercing＞ ＜Blocker＞",
                "≪衝突≫≪貫通≫≪ブロッカー≫",
                "《衝突》《貫通》《格擋》",
                "《冲突》《贯通》《阻挡者》",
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
                run: |ctx| de_digivolve(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: ready,
            },
        ),
    ],
    properties: &[Property::Collision, Property::Piercing, Property::Blocker],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T536-SOURCE",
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
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::MINERAL,
            TypeTrait::ROCK_DRAGON,
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
        ],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T536-MATCH",
        name: "Match",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Black, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        traits: &[
            TypeTrait::MINERAL,
            TypeTrait::ROCK,
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
            TypeTrait::THREE_MUSKETEERS,
        ],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T536-EVOLUTION",
        name: "Evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Black, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(9),
        traits: &[
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
            TypeTrait::EARTH_DRAGON,
        ],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T536-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup() -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &EVOLUTION, &DRIVER]);
        let registry = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 20;
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
        game.players[1].battle = vec![Instance::new(10, vec!["BT1-010".into()])];
        for p in &mut game.players {
            p.deck = vec!["BT1-010".into(); 12];
            p.security = vec![SecCard::down("BT1-010".into()); 3];
        }
        (game, registry)
    }
    fn pick(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(pick(selection, false))))
                }
            }
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseRevealedRoles { roles, .. } => {
                let mut used = std::collections::BTreeSet::new();
                let sets = roles
                    .iter()
                    .map(|role| {
                        role.groups
                            .iter()
                            .flat_map(|group| {
                                let picks = group
                                    .eligible
                                    .iter()
                                    .filter(|i| !used.contains(*i))
                                    .take(usize::from(group.min))
                                    .copied()
                                    .collect::<Vec<_>>();
                                used.extend(picks.iter().copied());
                                picks
                            })
                            .collect()
                    })
                    .collect();
                Answer::RoleIndices(sets)
            }
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } => Answer::Iids(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                options
                    .iter()
                    .take(usize::from((*min).max(1)))
                    .copied()
                    .collect()
            }),
            DecisionKind::ChooseCards {
                options,
                min,
                allow_none,
                ..
            } => Answer::Indices(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                (0..options.len().min(usize::from((*min).max(1)))).collect()
            }),
            DecisionKind::ChooseMode { decline: d, .. } => {
                Answer::Number(if decline { d.unwrap_or(0) as i32 } else { 0 })
            }
            DecisionKind::ChooseNumber { min, .. } => Answer::Number(*min),
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseGrouped { groups, combos, .. } => {
                Answer::Indices(if let Some(first) = combos.first() {
                    first.clone()
                } else {
                    groups
                        .iter()
                        .flat_map(|g| g.eligible.iter().take(usize::from(g.min)))
                        .copied()
                        .collect()
                })
            }
            other => panic!("unexpected actual pause: {other:?}"),
        }
    }
    fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, decline: bool) {
        for _ in 0..40 {
            let Some(decision) = engine.decision().cloned() else {
                return;
            };
            let a = pick(&decision.kind, decline);
            let result = answer(engine, registry, a);
            assert!(!matches!(result, StepResult::Failed(_)));
        }
        panic!("did not finish actual choices");
    }

    fn evolve<'r>(engine: &mut Engine<'r>, registry: &'r Registry) {
        input(
            engine,
            registry,
            Ok(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
        );
        finish(engine, registry, false);
    }
    #[test]
    fn real_evolution_de_digivolves_up_to_four_and_stops_at_level_three() {
        let (mut g, r) = setup();
        g.players[1].battle[0] = Instance::new(10, vec!["BT1-010".into(), "BT1-023".into()]);
        let mut e = Engine::new(g, &r);
        evolve(&mut e, &r);
        assert_eq!(
            e.game().players[1].battle[0].stack_top().unwrap(),
            "BT1-010"
        );
        assert!(crate::has_keyword(e.game(), &r, 1, Property::Collision));
    }
    #[test]
    fn battle_deletion_ready_gate_works_for_active_and_resting_source() {
        for suspended in [false, true] {
            let (mut g, r) = setup();
            g.players[0].hand.clear();
            g.players[0].battle = vec![
                Instance::new(1, vec!["P-173".into()]).with_suspended(suspended),
                Instance::new(2, vec![SOURCE.number.into()]),
            ];
            g.players[1].battle[0].suspended = true;
            let mut e = Engine::new(g, &r);
            input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 2,
                    target: crate::AttackTarget::Digimon(10),
                }),
            );
            finish(&mut e, &r, false);
            assert!(!e.game().players[0].battle[0].suspended);
        }
    }
    #[test]
    fn own_battle_loss_does_not_open_the_ready_effect() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec!["P-173".into()]).with_suspended(true),
            Instance::new(2, vec!["BT1-010".into()]),
        ];
        g.players[1].battle[0] = Instance::new(10, vec![SOURCE.number.into()]).with_suspended(true);
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 2,
                target: crate::AttackTarget::Digimon(10),
            }),
        );
        finish(&mut e, &r, false);
        assert!(e.game().players[0].battle[0].suspended);
    }
}
