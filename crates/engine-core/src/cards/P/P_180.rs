//! P-180 Bind Red Trigger / バインドレッドトリッガー — option; red; play cost 6.
//! Level: None; DP: None; Form: None; Attribute: None; Traits: 三銃士.
//! Digivolve: [].
//! Effect (en): When effects trash this card from digivolution cards, delete 1 of your opponent's 7000 DP or lower Digimon.While you have a [Three Musketeers] trait Digimon, you can ignore this card's color requirements.[Main] Trash your opponent's top security card. Then, place this card as the bottom digivolution card of 1 of your [Three Musketeers] trait Digimon.
//! Effect (ja): このカードがデジモンの進化元から効果で破棄されたとき、DP7000以下の相手のデジモン1体を消滅させる。特徴に「三銃士」を持つ自分のデジモンがいる間、このカードは色条件を無視できる。【メイン】相手のセキュリティを上から1枚破棄する。その後、このカードを特徴に「三銃士」を持つ自分のデジモン1体の進化元の下に置く。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): [Security] Delete 1 of your opponent's Digimon with the highest DP.
//! Security (ja): 【セキュリティ】最もDPの高い相手のデジモン1体を消滅させる。

use crate::card_query::catalog::p_180 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_180::*;

fn waived(ctx: &PersistentCtx) -> bool {
    controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| {
        query::WAIVER.matches(&d)
    })
}
fn delete(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(7000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE,
        )?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}
fn main_effect(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::TrashSecurityTop {
            player: 1 - ctx.controller,
            n: 1,
        }],
        |ctx, _| {
            let hosts = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i)
                        .is_some_and(|card| query::HOST.matches(&card))
                })
                .filter(|i| top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| !d.is_token()))
                .collect();
            Ok(ctx
                .pick_from_iids_prompt(hosts, 1, 1, &HOST)?
                .first()
                .cloned()
                .map_or(Outcome::Nothing, |host| {
                    Outcome::Sequence(vec![Op::PlaceThisOptionUnderDigimon { host }])
                }))
        },
    ))
}
fn security(ctx: &Ctx) -> RunResult {
    let opponents = ctx.all_digimons(Filter::opponent_digimon());
    let highest = CardNumber::highest(opponents.iter().map(|i| ctx.dp(i)));
    let choices = opponents
        .into_iter()
        .filter(|i| ctx.dp(i).equal_to(highest))
        .collect();
    Ok(ctx
        .pick_from_iids_prompt(choices, 1, 1, &SECURITY)?
        .first()
        .cloned()
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "P-180",
    name: "バインドレッドトリッガー",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(6),
    traits: &[TypeTrait::THREE_MUSKETEERS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from digivolution cards, delete 1 of your opponent's 7000 DP or lower Digimon.",
                "このカードがデジモンの進化元から効果で破棄されたとき、DP7000以下の相手のデジモン1体を消滅させる。",
                "這張卡片因效果而從數碼寶貝的進化元中被廢除時，消滅對方1隻DP值7000以下的數碼寶貝。",
                "当此卡牌因效果从数码宝贝的进化源中被丢弃时，消灭对方1只DP不高于7000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Trash your opponent's top security card. Then, place this card as the bottom digivolution card of 1 of your [Three Musketeers] trait Digimon.",
                "【メイン】相手のセキュリティを上から1枚破棄する。その後、このカードを特徴に「三銃士」を持つ自分のデジモン1体の進化元の下に置く。",
                "【主要】從對方安全區最上面廢除1張卡片。之後，將這張卡片放置在我方1隻擁有「三槍手」特徵的數碼寶貝的進化元下面。",
                "【主要】丢弃对方安防区最上方的1张卡牌。此后，将此卡牌置于我方1只拥有“三枪手”特征的数码宝贝进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's Digimon with the highest DP.",
                "【セキュリティ】最もDPの高い相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻DP值最高的數碼寶貝。",
                "【安防】消灭对方1只DP最高的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete(ctx),
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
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
    ],
    color_waiver: Some(waived),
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
        level: CardNumber::new(3),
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

    #[test]
    fn main_waives_color_trashes_security_then_places_itself_under_musketeer() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![Instance::new(1, vec!["BT6-112".into()])];
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
        );
        finish(&mut e, &r, false);
        assert_eq!(e.game().players[1].security.len(), 2);
        assert_eq!(
            e.game().players[0].battle[0].stack(),
            vec!["P-180".to_owned(), "BT6-112".to_owned()]
        );
        assert!(!e.game().players[0].trash.iter().any(|c| c == "P-180"));
    }
    #[test]
    fn security_deletes_only_highest_dp_and_ties_are_selected() {
        let (mut g, r) = setup();
        g.turn = 1;
        g.memory = -10;
        g.players[0].hand.clear();
        g.players[0].battle.clear();
        g.players[0].security = vec![SecCard::down("P-180".into())];
        g.players[1]
            .battle
            .push(Instance::new(11, vec!["BT1-023".into()]));
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 10,
                target: crate::AttackTarget::Player,
            }),
        );
        finish(&mut e, &r, true);
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 11));
    }
    #[test]
    fn numeric_seven_thousand_trash_reactor_uses_another_hosts_global_bonus() {
        for boosted in [false, true] {
            let (mut game, registry) = setup();
            game.players[0].hand.clear();
            game.players[0].battle = vec![
                Instance::new(1, vec!["P-180".into(), "EX7-059".into()]),
                Instance::new(
                    2,
                    if boosted {
                        vec!["BT9-009".into(), "ST1-03".into()]
                    } else {
                        vec!["ST1-03".into()]
                    },
                ),
            ];
            game.players[1].battle = vec![
                Instance::new(20, vec!["BT1-062".into()]),
                Instance::new(21, vec!["BT1-059".into()]),
            ];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTarget::Player
                    })
                ),
                StepResult::AwaitDecision
            );
            for _ in 0..8 {
                if engine.game().players[0].trash.iter().any(|c| c == "P-180") {
                    break;
                }
                let decision = engine
                    .decision()
                    .cloned()
                    .expect("the real Option-trash cost must be selected");
                assert_eq!(decision.chooser, 0);
                assert_eq!(decision.prompt.source.as_deref(), Some("EX7-059"));
                assert_eq!(decision.prompt.source_iid, Some(1));
                let response = match decision.kind.selection_kind() {
                    DecisionKind::YesNo => Answer::Bool(true),
                    DecisionKind::ChooseCards {
                        options,
                        piles,
                        positions,
                        ..
                    } => {
                        let index = options
                            .iter()
                            .position(|c| c == "P-180")
                            .expect("choose the actual under-card payment");
                        assert_eq!(piles.get(index), Some(&1));
                        assert_eq!(positions.get(index), Some(&0));
                        Answer::Indices(vec![index])
                    }
                    other => panic!("unexpected real Option-trash payment pause: {other:?}"),
                };
                answer(&mut engine, &registry, response);
            }
            assert!(
                engine.game().players[0].trash.iter().any(|c| c == "P-180"),
                "the producer completed the actual fee before the bonus assertion"
            );
            assert_eq!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .stack(),
                vec!["EX7-059".to_owned()]
            );
            if boosted {
                let decision = engine
                    .decision()
                    .expect("the paid P-180 reactor offers the raised 8000 boundary");
                assert_eq!(decision.chooser, 0);
                assert!(
                    decision
                        .prompt
                        .effect_ref
                        .as_ref()
                        .is_some_and(|r| r.card == "P-180")
                );
                assert!(
                    matches!(engine.decision().unwrap().kind.selection_kind(),DecisionKind::ChooseDigimon {options,..} if options==&vec![20])
                );
                answer(&mut engine, &registry, Answer::Iids(vec![20]));
            }
            finish(&mut engine, &registry, true);
            assert!(engine.game().players[0].trash.iter().any(|c| c == "P-180"));
            assert_eq!(
                engine.game().players[1].battle.iter().any(|i| i.iid == 20),
                !boosted
            );
            assert!(engine.game().players[1].battle.iter().any(|i| i.iid == 21));
        }
    }
}
