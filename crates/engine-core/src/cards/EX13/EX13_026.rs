//! EX13-026 Kudamon / クダモン — digimon; yellow; Lv.3; DP 1000; play cost 3.
//! Form: Rookie; Attribute: Vaccine; Traits: 聖獣型 / セイバーズ.
//! Digivolve: [{"colors": ["yellow"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[DATA SQUAD] trait: Cost 0
//! [When Moving] [On Play] Reveal the top 3 cards of your deck. Among them, add 1 [Holy Beast], [Royal Knight] or [DATA SQUAD] trait card to the hand and place 1 such card face down under any of your [DATA SQUAD] trait Tamers. Return the rest to the bottom of the deck.
//! inherited_effect (en): [When Attacking] [Once Per Turn] Give 1 of your opponent's Digimon ＜Security A. -1＞ until their turn ends.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「セイバーズ」を持つLv.2:コスト0
//! 【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の特徴「聖獣型」/「ロイヤルナイツ」/「セイバーズ」を持つカード1枚を手札に加え、1枚を特徴「セイバーズ」を持つ自分のテイマーの下に裏向きで置く。残りはデッキの下に戻す。
//! inherited_effect (ja): 【アタック時】[ターン1回]相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「拯救隊」特徵Lv.2:消耗值0【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「聖獸型」/「皇家騎士」/「拯救隊」特徵的卡片1張加入手牌、1張背面朝上放置在我方擁有「拯救隊」特徵的馴獸師下面。其餘卡片放回卡組下面。
//! inherited_effect (zh-Hant): 【攻擊時】［每回合1次］在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“拯救队”特征的Lv.2：费用0
//! 【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“圣兽型”/“皇家骑士”/“拯救队”特征的卡牌加入手牌，1张拥有“圣兽型”/“皇家骑士”/“拯救队”特征的卡牌正面朝下置于我方拥有“拯救队”特征的驯兽师最下方。剩余的卡牌放回到卡组最下方。
//! inherited_effect (zh-Hans): 【攻击时】[每回合1次]直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果。
//! security_effect (zh-Hans): none
//! Q&A: Q7279, Q7280, Q7281, Q7282, Q7283, Q7284.
use crate::card_query::catalog::ex13_026 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_026::*;
fn eligible(card: &&RevealedCard) -> bool {
    query::HOLY.matches(*card) || query::KNIGHT.matches(*card) || query::SAVERS.matches(*card)
}
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let hand_cards: Vec<_> = reveal.iter().filter(eligible).collect();
            let hosts: Vec<_> = ctx
                .game
                .battle(ctx.controller)
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid())
                        .is_some_and(|c| c.is_tamer_card() && query::SAVERS_HOST.matches(&c))
                })
                .filter_map(|i| ctx.iid_top_card(&i.iid()).map(|card| (i.iid(), card)))
                .collect();
            let place_cards: Vec<_> = reveal
                .iter()
                .filter(|card| !hosts.is_empty() && eligible(card))
                .collect();
            if hand_cards.is_empty() && place_cards.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let place_start = hand_cards.len();
            let host_start = place_start + place_cards.len();
            let groups = vec![
                PromptGroup {
                    label: GroupLabel::Text(HAND_GROUP.clone()),
                    eligible: (0..place_start).collect(),
                    min: u8::from(!hand_cards.is_empty()),
                    max: 1,
                },
                PromptGroup {
                    label: GroupLabel::Text(STORE_GROUP.clone()),
                    eligible: (place_start..host_start).collect(),
                    min: 0,
                    max: 1,
                },
                PromptGroup::selection(
                    &HOST_GROUP,
                    (host_start..host_start + hosts.len()).collect(),
                    (0, 1),
                ),
            ];
            let hand_choices: Vec<_> = if hand_cards.is_empty() {
                vec![None]
            } else {
                (0..hand_cards.len()).map(Some).collect()
            };
            let mut combinations = Vec::new();
            for hand in hand_choices {
                let remaining: Vec<_> = place_cards
                    .iter()
                    .enumerate()
                    .filter(|(_, card)| {
                        hand.and_then(|index| hand_cards.get(index))
                            .is_none_or(|chosen| chosen.offset != card.offset)
                    })
                    .map(|(index, _)| index)
                    .collect();
                if remaining.is_empty() {
                    combinations.push(hand.into_iter().collect());
                } else {
                    for place in remaining {
                        for host in 0..hosts.len() {
                            let mut selected: Vec<_> = hand.into_iter().collect();
                            selected.extend([place_start + place, host_start + host]);
                            combinations.push(selected);
                        }
                    }
                }
            }
            let candidates: Vec<_> = hand_cards.iter().chain(&place_cards).copied().collect();
            let selected = ctx.with_revealed(
                &reveal,
                ctx.pick_revealed_and_hosts_prompt(
                    &candidates,
                    &hosts,
                    groups,
                    combinations,
                    &REVEAL_ROLES_WINDOW,
                ),
            )?;
            let to_hand = selected
                .iter()
                .filter_map(|&index| hand_cards.get(index).map(|card| card.offset))
                .collect();
            let placed = selected.iter().find_map(|&index| {
                index
                    .checked_sub(place_start)
                    .and_then(|index| place_cards.get(index))
                    .map(|card| card.offset)
            });
            let host = selected.iter().find_map(|&index| {
                index
                    .checked_sub(host_start)
                    .and_then(|index| hosts.get(index))
                    .map(|(iid, _)| iid.clone())
            });
            let to_facedown = host.zip(placed).map(|(host, offset)| (host, vec![offset]));
            Ok(Outcome::Sequence(vec![{
                let mut routes = vec![RevealRoute::Hand(to_hand)];
                if let Some((host, offsets)) = to_facedown {
                    routes.push(RevealRoute::Under {
                        host,
                        offsets,
                        face_down: true,
                        tamer_only: true,
                    });
                }
                Op::RouteRevealed {
                    batch,
                    routes,
                    rest: RevealRemainder::DeckBottom,
                }
            }]))
        },
    ))
}
static SEARCH: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| reveal(ctx),
};
pub static CARD: CardDef = CardDef {
    number: "EX13-026",
    name: "クダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::HOLY_BEAST, TypeTrait::DATA_SQUAD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            traits: &["セイバーズ"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [On Play]",
                "【移動時】【登場時】",
                "【移動時】【登場時】",
                "【移动时】【登场时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] Reveal the top 3 cards of your deck. Among them, add 1 [Holy Beast], [Royal Knight] or [DATA SQUAD] trait card to the hand and place 1 such card face down under any of your [DATA SQUAD] trait Tamers. Return the rest to the bottom of the deck.",
                "【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の特徴「聖獣型」/「ロイヤルナイツ」/「セイバーズ」を持つカード1枚を手札に加え、1枚を特徴「セイバーズ」を持つ自分のテイマーの下に裏向きで置く。残りはデッキの下に戻す。",
                "【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「聖獸型」/「皇家騎士」/「拯救隊」特徵的卡片1張加入手牌、1張背面朝上放置在我方擁有「拯救隊」特徵的馴獸師下面。其餘卡片放回卡組下面。",
                "【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“圣兽型”/“皇家骑士”/“拯救队”特征的卡牌加入手牌，1张拥有“圣兽型”/“皇家骑士”/“拯救队”特征的卡牌正面朝下置于我方拥有“拯救队”特征的驯兽师最下方。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Give 1 of your opponent's Digimon ＜Security A. -1＞ until their turn ends.",
                "【アタック時】[ターン1回]相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える。",
                "【攻擊時】［每回合1次］在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》。",
                "【攻击时】[每回合1次]直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果。",
            ),
        },
    ],
    effects: &[
        SEARCH.at(When::WhenMoving),
        SEARCH.at(When::OnPlay),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(ctx
                        .pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF)?
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::GrantKeyword {
                                targets: vec![iid],
                                keyword: Kw::SecurityAttack(-1),
                                duration: until_their_turn_end(ctx),
                            }])
                        }))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};
#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, name: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T540-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T540-EGG-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut game = Game::new();
        game.turn = actor;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if actor == 0 { 10 } else { -10 };
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec![FILL.number.into(); 24];
            player.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let selection = if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if !accept
                && matches!(
                    decision.kind,
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        | DecisionKind::ChooseDigimon {
                            allow_none: true,
                            ..
                        }
                )
            {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = decision.kind.selection_kind()
            {
                Answer::Number(if !accept {
                    decline.unwrap_or(0)
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &decision.kind {
                greedy_role_answer(roles)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &decision.kind
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(
                    constraints
                        .complete_order(&order, &order)
                        .expect("complete return order"),
                )
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    static HOLY: CardDef = CardDef {
        traits: &[TypeTrait::HOLY_BEAST],
        ..body("T540-026-HOLY", "Holy", 3)
    };
    static KNIGHT: CardDef = CardDef {
        traits: &[TypeTrait::ROYAL_KNIGHT],
        ..body("T540-026-KNIGHT", "Knight", 3)
    };
    static SAVERS: CardDef = CardDef {
        traits: &[TypeTrait::DATA_SQUAD],
        ..body("T540-026-SAVERS", "Savers", 3)
    };
    static TAMER: CardDef = CardDef {
        number: "T540-026-TAMER",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    static WRONG_TAMER: CardDef = CardDef {
        number: "T540-026-WRONG-TAMER",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        dp: CardNumber::new(5000),
        ..body("T540-026-HOST", "Host", 4)
    };
    static ENEMY: CardDef = CardDef {
        colors: &[Color::Red],
        dp: CardNumber::new(6000),
        ..body("T540-026-ENEMY", "Enemy", 4)
    };
    #[test]
    fn real_play_or_move_takes_the_hand_card_first_and_stores_only_another_matching_card_below_a_savers_tamer()
     {
        let registry = Registry::new(vec![
            &CARD,
            &HOLY,
            &KNIGHT,
            &SAVERS,
            &TAMER,
            &WRONG_TAMER,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for moving in [false, true] {
                for matching_host in [false, true] {
                    for matches in 0..4 {
                        let mut game = setup(seat);
                        game.players[seat].battle = vec![
                            Instance::new(
                                9,
                                vec![
                                    FILL.number.into(),
                                    if matching_host {
                                        TAMER.number
                                    } else {
                                        WRONG_TAMER.number
                                    }
                                    .into(),
                                ],
                            )
                            .with_facedown_digivolution(vec![FILL.number.into()]),
                        ];
                        game.players[seat].deck = vec![FILL.number.into(); 8];
                        for n in 0..3 {
                            game.players[seat].deck.push(
                                if n < matches {
                                    [HOLY.number, KNIGHT.number, SAVERS.number][n]
                                } else {
                                    FILL.number
                                }
                                .into(),
                            );
                        }
                        let action = if moving {
                            game.phase = Phase::Breeding;
                            game.players[seat].breeding =
                                vec![Instance::new(1, vec![CARD.number.into()])];
                            Action::AdvancePhase
                        } else {
                            game.players[seat].hand = vec![CARD.number.into()];
                            Action::PlayFromHand {
                                player: seat,
                                idx: 0,
                            }
                        };
                        let mut engine = Engine::new(game, &registry);
                        let mut step = input(&mut engine, &registry, Ok(action));
                        if moving {
                            step = answer(&mut engine, &registry, Answer::Number(1));
                        }
                        finish(&mut engine, &registry, step, true);
                        let stored = matching_host && matches >= 2;
                        assert_eq!(
                            engine.committed().players[seat].hand.len(),
                            usize::from(matches > 0)
                        );
                        let tamer = engine.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 9)
                            .unwrap();
                        assert_eq!(tamer.facedown_digivolution().len(), 1 + usize::from(stored));
                        if stored {
                            assert_eq!(tamer.facedown_digivolution()[0].as_str(), FILL.number);
                            assert_ne!(tamer.facedown_digivolution()[1].as_str(), FILL.number);
                            assert_ne!(tamer.stack().first().unwrap().as_str(), FILL.number);
                        }
                        assert_eq!(
                            engine.committed().players[seat].deck.len(),
                            11 - usize::from(matches > 0) - usize::from(stored)
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn actual_inherited_attack_reduces_the_next_opponent_security_attack_until_its_turn_ends() {
        let registry = Registry::new(vec![&CARD, &HOST, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            for inherited in [false, true] {
                let mut game = setup(seat);
                game.players[seat].battle = vec![Instance::new(
                    1,
                    if inherited {
                        vec![CARD.number.into(), HOST.number.into()]
                    } else {
                        vec![HOST.number.into()]
                    },
                )];
                game.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut engine, &registry, step, true);
                let step = input(&mut engine, &registry, Ok(Action::Pass));
                finish(&mut engine, &registry, step, false);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut engine, &registry, step, true);
                assert_eq!(
                    engine.committed().players[seat].security.len(),
                    if inherited { 5 } else { 4 }
                );
            }
        }
    }
}
