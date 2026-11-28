//! P-111 Knightmon（ナイトモン） — digimon / yellow/black / play 7.
//! Level: 5; DP: 7000; Form: Ultimate; Attribute: Data; Traits: 戦士型.
//! Digivolve: [{"colors": ["yellow", "black"], "cost": 4, "level": 4}].
//! Effect (en): ＜Blocker＞[On Play][When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn for each of your Digimon.
//! Effect (ja): ≪ブロッカー≫【登場時】【進化時】ターン終了まで、相手のデジモン1体を自分のデジモン1体ごとにDP-3000。
//! Inherited (en): [All Turns][Once Per Turn] When another Digimon attacks, you may play 1 yellow or black level 3 Digimon card from your hand without paying the cost.
//! Inherited (ja): 【お互いのターン】[ターンに1回]他のデジモンがアタックしたとき、自分の手札から、黄/黒のLv.3のデジモンカード1枚をコストを支払わずに登場できる。
//! Security (en): none
//! Security (ja): none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_111::*;
fn weaken(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)? else {
        return Ok(Outcome::Nothing);
    };
    let count = i32::try_from(ctx.all_digimons(Filter::your_digimon()).len()).unwrap_or(i32::MAX);
    Ok(Outcome::modify_dp_amount(
        iid,
        CardNumber::new(count).times(-3000),
        Duration::ThisTurn,
    ))
}
fn other_attacks(ctx: &Ctx) -> bool {
    matches!(&ctx.event,Event::Attacking {iid,..} if Some(iid.clone())!=ctx.self_iid)
}
fn play_rookie(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |d| {
            d.is_digimon_card()
                && d.printed_level().equal_to(3)
                && (d.has_color(Color::Yellow) || d.has_color(Color::Black))
        },
        &PLAY,
    )
}
pub static CARD: CardDef = CardDef {
    number: "P-111",
    name: "ナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Data,
    traits: &[TypeTrait::WARRIOR],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "main-keyword",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Blocker＞", "≪ブロッカー≫", "《格擋》", "《阻挡者》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn for each of your Digimon.",
                "【登場時】【進化時】ターン終了まで、相手のデジモン1体を自分のデジモン1体ごとにDP-3000。",
                "【登場時】【進化時】在回合結束前，我方每有1隻數碼寶貝，對方1隻數碼寶貝的DP值-3000。",
                "【登场时】【进化时】直到回合结束为止，我方的场上每存在1只数码宝贝，对方1只数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When another Digimon attacks, you may play 1 yellow or black level 3 Digimon card from your hand without paying the cost.",
                "【お互いのターン】[ターンに1回]他のデジモンがアタックしたとき、自分の手札から、黄/黒のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］其他數碼寶貝攻擊時，從我方手牌中，1張黃色/黑色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当其它的数码宝贝进行攻击时，可以从我方的手牌中，不支付费用登场1张Lv.3的黄色/黑色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| weaken(ctx),
            },
        ),
        Effect::new(
            When::WhenAnyDigimonAttacks,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(other_attacks)),
                run: |ctx| play_rookie(ctx),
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
    static ROOKIE: CardDef = CardDef {
        number: "T535-ROOKIE",
        name: "Rookie",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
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

    fn registry() -> Registry {
        Registry::new(vec![&READY, &CARD, &FILL, &SOURCE, &TAMER, &ROOKIE])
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
    fn one_target_gets_three_thousand_per_own_digimon_including_self() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[FILL.number]), inst(2, &[TAMER.number])];
        g.players[0].breeding = vec![inst(3, &[FILL.number])];
        g.players[1].battle = vec![inst(10, &[SOURCE.number]), inst(11, &[SOURCE.number])];
        g.players[0].hand = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, step);
        let dps: Vec<_> = e.committed().players[1]
            .battle
            .iter()
            .map(|i| crate::effective_dp(e.committed(), &r, i.iid))
            .collect();
        assert!(dps.contains(&7000));
        assert!(dps.contains(&13000));
        assert_eq!(e.committed().memory, 3);
        let me = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|s| s == CARD.number))
            .unwrap()
            .iid;
        assert!(crate::has_keyword(e.committed(), &r, me, Property::Blocker));
    }
    #[test]
    fn inherited_reacts_to_opponent_attack_but_not_carriers_attack() {
        let r = registry();
        for own_attack in [true, false] {
            let mut g = base();
            g.players[0].battle = vec![inst(1, &[CARD.number, SOURCE.number])];
            g.players[1].battle = vec![inst(2, &[FILL.number])];
            g.players[0].hand = vec![ROOKIE.number.into()];
            if !own_attack {
                g.turn = 1;
                g.memory = -10;
            }
            let mut e = Engine::new(g, &r);
            let step = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: if own_attack { 1 } else { 2 },
                    target: crate::AttackTargetData::Player,
                },
            );
            finish(&mut e, &r, step);
            assert_eq!(present(e.committed(), ROOKIE.number), !own_attack);
            assert_eq!(
                e.committed().players[0].hand.len(),
                if own_attack { 1 } else { 0 }
            );
        }
    }
    #[test]
    fn inherited_rejects_wrong_color_and_top_card_does_not_grant_inheritance() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[CARD.number]), inst(2, &[SOURCE.number])];
        g.players[0].hand = vec![FILL.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[0].hand, vec![FILL.number]);
        assert!(!present(e.committed(), FILL.number));
    }

    #[test]
    fn printed_fields_and_all_formal_boxes_match_current_authority() {
        assert_eq!(CARD.number, "P-111");
        assert_eq!(CARD.name, "ナイトモン");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.colors, &[Color::Yellow, Color::Black]);
        assert_eq!(CARD.play_cost, CardNumber::new(7));
        assert_eq!(CARD.level, CardNumber::new(5));
        assert_eq!(CARD.dp, CardNumber::new(7000));
        assert_eq!(CARD.form.as_trait(), Form::Ultimate.as_trait());
        assert_eq!(CARD.attribute.as_trait(), Attribute::Data.as_trait());
        assert_eq!(CARD.traits, &[TypeTrait::WARRIOR]);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(4) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(4) && r.cost == 4)
        );
        assert_eq!(CARD.effect_texts.len(), 3);
        let b = CARD
            .effect_texts
            .iter()
            .find(|b| b.id == "main-keyword")
            .unwrap();
        assert!(b.registrations.is_empty());
        assert_eq!(b.passive, &[PassiveEffectRef::Property(0)]);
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
    fn inherited_once_per_turn_is_shared_across_two_other_attacks() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![
            inst(1, &[CARD.number, SOURCE.number]),
            inst(2, &[SOURCE.number]),
        ];
        g.players[0].hand = vec![
            ROOKIE.number.into(),
            ROOKIE.number.into(),
            READY.number.into(),
        ];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, step);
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
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[0].hand, vec![ROOKIE.number]);
        assert_eq!(e.committed().players[0].battle.len(), 3);
    }
    #[test]
    fn inherited_wrong_color_is_not_a_candidate_even_under_a_carrier() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![
            inst(1, &[CARD.number, SOURCE.number]),
            inst(2, &[SOURCE.number]),
        ];
        g.players[0].hand = vec![FILL.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[0].hand, vec![FILL.number]);
        assert_eq!(e.committed().players[0].battle.len(), 2);
    }
}
