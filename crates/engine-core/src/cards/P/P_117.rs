//! P-117 Veemon（ブイモン） — digimon / blue / play 3.
//! Level: 3; DP: 1000; Form: Rookie; Attribute: Free; Traits: 小竜型.
//! Digivolve: [{"colors": ["blue", "green"], "cost": 0, "level": 2}].
//! Effect (en): [Your Turn][Once Per Turn] When this Digimon would digivolve into a card with the [Free] trait, if you have a Tamer, reduce the digivolution cost by 1.
//! Effect (ja): 【自分のターン】[ターンに1回]このデジモンが特徴に「フリー」を持つカードに進化するとき、自分のテイマーがいるなら、支払う進化コスト-1。
//! Inherited (en): [When Attacking] If this Digimon has 2 or more colors, ＜Draw 1＞.
//! Inherited (ja): 【アタック時】このデジモンが2色以上なら、≪1ドロー≫。
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_117 as query;
use crate::cards::prelude::*;
fn discount(ctx: &Ctx) -> RunResult {
    let Event::WouldDigivolve { iid, into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if Some(iid.clone()) != ctx.self_iid
        || !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| d.is_tamer())
        || !ctx
            .registry
            .get(into)
            .is_some_and(|d| d.matches_trait(&query::FREE))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}
fn draw(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(
        if ctx.game.effective_colors(ctx.registry, &iid).len() >= 2 {
            Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }])
        } else {
            Outcome::Nothing
        },
    )
}
pub static CARD: CardDef = CardDef {
    number: "P-117",
    name: "ブイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Free,
    traits: &[TypeTrait::MINI_DRAGON],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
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
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon would digivolve into a card with the [Free] trait, if you have a Tamer, reduce the digivolution cost by 1.",
                "【自分のターン】[ターンに1回]このデジモンが特徴に「フリー」を持つカードに進化するとき、自分のテイマーがいるなら、支払う進化コスト-1。",
                "【我方回合】［每回合1次］此數碼寶貝進化成擁有「自由種」特徵的卡片時，若場上存在我方馴獸師，耗費進化消耗值-1。",
                "【我方的回合】[每回合1次]当此数码宝贝将要进化成拥有“自由”特征的卡牌时，若我方的场上存在驯兽师，则需支付的进化费用-1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If this Digimon has 2 or more colors, ＜Draw 1＞.",
                "【アタック時】このデジモンが2色以上なら、≪1ドロー≫。",
                "【攻擊時】若此數碼寶貝2色以上，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【攻击时】若此数码宝贝的颜色为2种或更多，则《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| discount(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};
#[cfg(test)]
mod tests {
    use super::*;
    static FILL: CardDef = CardDef {
        number: "T535-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SOURCE: CardDef = CardDef {
        number: "T535-SOURCE",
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
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T535-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FREE: CardDef = CardDef {
        number: "T535-FREE",
        name: "Free",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Purple],
        attribute: Attribute::Free,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static NOT_FREE: CardDef = CardDef {
        number: "T535-NOTFREE",
        name: "NotFree",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Data,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static READY: CardDef = CardDef {
        number: "T535-READY",
        name: "Ready",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        color_waiver: Some(|_| true),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ops_or_nothing(
                    ctx.all_digimons(Filter::your_digimon())
                        .into_iter()
                        .map(|iid| Op::Unsuspend { iid })
                        .collect(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };
    static COLOR: CardDef = CardDef {
        number: "T535-COLOR",
        name: "Color",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::AddColor(Color::Green)],
            },
        }],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &READY, &COLOR, &CARD, &FILL, &SOURCE, &TAMER, &FREE, &NOT_FREE,
        ])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|s| s.to_string()).collect())
    }
    fn base() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 20];
            p.security = vec![FILL.number.into(); 5];
        }
        g
    }
    fn compare_run(left: &Engine<'_>, right: &Engine<'_>, r: &Registry) {
        assert_eq!(
            serde_json::to_value(left.snapshot()).unwrap(),
            serde_json::to_value(right.snapshot()).unwrap()
        );
        assert_eq!(left.decision(), right.decision());
        assert_eq!(left.events(), right.events());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(left.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(right.game(), seat, r).unwrap()).unwrap()
            );
            assert_eq!(
                left.event_log().project(EventViewer::Seat(seat)),
                right.event_log().project(EventViewer::Seat(seat))
            );
            let l: Vec<_> = left
                .completed_steps()
                .iter()
                .map(|step| {
                    (
                        &step.action,
                        step.actor,
                        step.turn_count,
                        step.events.project(EventViewer::Seat(seat)),
                    )
                })
                .collect();
            let r: Vec<_> = right
                .completed_steps()
                .iter()
                .map(|step| {
                    (
                        &step.action,
                        step.actor,
                        step.turn_count,
                        step.events.project(EventViewer::Seat(seat)),
                    )
                })
                .collect();
            assert_eq!(l, r);
        }
    }
    fn assert_projection(e: &Engine<'_>, r: &Registry) {
        let save = serde_json::to_vec(&e.snapshot()).unwrap();
        let restored = Engine::restore(serde_json::from_slice(&save).unwrap(), r);
        assert_eq!(e.decision(), restored.decision());
        if e.decision().is_some() {
            assert_eq!(
                serde_json::to_value(e.events()).unwrap(),
                serde_json::to_value(restored.events()).unwrap()
            );
        } else {
            assert!(restored.events().is_empty());
        }
        for seat in 0..2 {
            if e.decision().is_some() {
                assert_eq!(
                    e.event_log().project(EventViewer::Seat(seat)),
                    restored.event_log().project(EventViewer::Seat(seat))
                );
            }
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(restored.game(), seat, r).unwrap())
                    .unwrap()
            );
        }
    }
    fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        assert_projection(e, r);
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let save = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&save).unwrap(), r);
        let result = e.resume(a.clone());
        assert_eq!(restored.resume(a), result);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(restored.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(restored.events()).unwrap()
        );
        compare_run(e, &restored, r);
        assert_projection(e, r);
        result
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut step: StepResult) {
        for _ in 0..80 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let k = e.decision().unwrap().kind.clone();
            let raw = match k.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    common::greedy_role_answer(roles)
                }
                _ => crate::card_test_choices::first_complete_selection(&k),
            };
            step = answer(e, r, raw);
        }
        assert_eq!(step, StepResult::Idle);
        // Compare the completed action before checking an idle restore's intentionally empty feed.
        assert_projection(e, r);
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action) -> StepResult {
        assert!(
            crate::legal_actions(e.committed(), r).unwrap().contains(&a),
            "{a:?}"
        );
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut twin = Engine::restore(serde_json::from_slice(&saved).unwrap(), r);
        let result = e.act(a.clone());
        assert_eq!(twin.act(a), result);
        compare_run(e, &twin, r);
        result
    }
    fn present(g: &Game, n: &str) -> bool {
        g.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|s| s == n))
    }

    #[test]
    fn actual_evolution_discount_requires_free_target_and_own_field_tamer() {
        let r = registry();
        for (tamer, into, expected) in [
            (true, FREE.number, 9),
            (false, FREE.number, 8),
            (true, NOT_FREE.number, 8),
        ] {
            let mut g = base();
            g.players[0].battle = vec![inst(1, &[CARD.number])];
            if tamer {
                g.players[0].battle.push(inst(2, &[TAMER.number]));
            }
            g.players[0].hand = vec![into.into()];
            let mut e = Engine::new(g, &r);
            let step = act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
            );
            finish(&mut e, &r, step);
            assert_eq!(e.committed().memory, expected);
            assert!(present(e.committed(), into));
        }
    }
    #[test]
    fn inherited_multicolor_draws_on_every_attack_and_single_color_does_not() {
        let r = registry();
        for (top, draws) in [(FREE.number, 1), (NOT_FREE.number, 0)] {
            let mut g = base();
            g.players[0].battle = vec![inst(1, &[CARD.number, top])];
            let mut e = Engine::new(g, &r);
            let step = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish(&mut e, &r, step);
            assert_eq!(e.committed().players[0].hand.len(), draws);
        }
    }
    #[test]
    fn other_veemon_does_not_discount_a_different_digimons_evolution() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![
            inst(1, &[CARD.number]),
            inst(2, &[CARD.number]),
            inst(3, &[TAMER.number]),
        ];
        g.players[0].hand = vec![FREE.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(
            e.committed().memory,
            9,
            "only the actual source discounts once"
        );
    }

    #[test]
    fn printed_fields_and_all_formal_boxes_match_current_authority() {
        assert_eq!(CARD.number, "P-117");
        assert_eq!(CARD.name, "ブイモン");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.colors, &[Color::Blue]);
        assert_eq!(CARD.play_cost, CardNumber::new(3));
        assert_eq!(CARD.level, CardNumber::new(3));
        assert_eq!(CARD.dp, CardNumber::new(1000));
        assert_eq!(CARD.form.as_trait(), Form::Rookie.as_trait());
        assert_eq!(CARD.attribute.as_trait(), Attribute::Free.as_trait());
        assert_eq!(CARD.traits, &[TypeTrait::MINI_DRAGON]);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(2) && r.cost == 0)
        );
        assert_eq!(CARD.effect_texts.len(), 2);
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-1").unwrap();
        assert_eq!(b.registrations, &[0]);
        assert!(b.passive.is_empty());
        let b = CARD
            .effect_texts
            .iter()
            .find(|b| b.id == "inherited-1")
            .unwrap();
        assert_eq!(b.registrations, &[1]);
        assert!(b.passive.is_empty());
    }
    #[test]
    fn inherited_uses_granted_colors_and_has_no_once_per_turn_limit() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![
            inst(1, &[CARD.number, NOT_FREE.number]),
            inst(2, &[COLOR.number]),
        ];
        g.players[0].hand = vec![READY.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[0].hand.len(), 2);
        let idx = e.committed().players[0]
            .hand
            .iter()
            .position(|n| n == READY.number)
            .unwrap();
        let step = act(
            &mut e,
            &r,
            Action::UseOption {
                player: 0,
                hand_idx: idx,
            },
        );
        finish(&mut e, &r, step);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(
            e.committed().players[0].hand.len(),
            2,
            "both attacks drew one"
        );
    }
    #[test]
    fn opponent_or_breeding_tamer_does_not_reduce_the_evolution_cost() {
        let r = registry();
        for breeding in [false, true] {
            let mut g = base();
            g.players[0].battle = vec![inst(1, &[CARD.number])];
            if breeding {
                g.players[0].breeding.push(inst(2, &[TAMER.number]));
            } else {
                g.players[1].battle.push(inst(2, &[TAMER.number]));
            }
            g.players[0].hand = vec![FREE.number.into()];
            let mut e = Engine::new(g, &r);
            let step = act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
            );
            finish(&mut e, &r, step);
            assert_eq!(e.committed().memory, 8);
        }
    }
}
