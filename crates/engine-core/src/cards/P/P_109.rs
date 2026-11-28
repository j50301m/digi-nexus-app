//! P-109 Imperialdramon: Dragon Mode ACE（インペリアルドラモン：ドラゴンモードACE） — digimon / blue/green / play 7.
//! Level: 6; DP: 12000; Form: Mega; Attribute: Free; Traits: 古代竜型.
//! Digivolve: [{"colors": ["blue", "green"], "cost": 4, "level": 5}].
//! Effect (en): [Special Digivolution Condition] [Digivolve] [Paildramon]/[Dinobeemon]: Cost 3
//! Effect (en): {Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)[On Play][When Digivolving] Suspend 1 Digimon. Then, unsuspend 1 Digimon.[All Turns][Once Per Turn] When this Digimon becomes suspended, you may play 1 Tamer card or 1 Digimon card with 4000 DP or less from your hand without paying the cost.
//! Effect (en): [Special Rule] ＜Overflow (-4)＞ (As this card moves from the battle area or under a card to another area, lose 4 memory.)
//! Effect (ja): [特殊進化] 〔進化〕「パイルドラモン」/「ディノビーモン」:コスト3
//! Effect (ja): {手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）【登場時】【進化時】デジモン1体をレストさせる。その後、デジモン1体をアクティブにする。【お互いのターン】[ターンに1回]このデジモンがレストしたとき、自分の手札から、テイマーカードかDP4000以下のデジモンカード1枚をコストを支払わずに登場できる。
//! Effect (ja): [特別ルール] ≪オーバーフロー《-4》≫（バトルエリアかカードの下から、それ以外の場所に送られる場合、メモリー-4）
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): none
//! Security (ja): none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_109::*;
fn blast(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx
        .pick_from_iids_prompt(
            ctx.blast_digivolve_sources(CARD.number),
            0,
            1,
            &BLAST_DIGIVOLVE_PROMPT,
        )?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(hand_index) = ctx.activating_hand_idx() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index,
        payment: Payment::WithoutPaying,
    }]))
}
fn unsuspend(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::any_digimon(), false, &UNSUSPEND)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
}
fn orient(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::any_digimon(), false, &SUSPEND)? else {
        return unsuspend(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid }],
        |ctx, _| unsuspend(ctx),
    ))
}
fn self_suspended(ctx: &Ctx) -> bool {
    let Event::Suspended { members } = &ctx.event else {
        return false;
    };
    members.iter().any(|m| Some(m.iid.clone()) == ctx.self_iid)
}
fn play_small(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |d| d.is_tamer_card() || (d.is_digimon_card() && d.is_dp_at_most(4000)),
        &PLAY,
    )
}
pub static CARD: CardDef = CardDef {
    number: "P-109",
    name: "インペリアルドラモン：ドラゴンモードACE",
    also_named: &["インペリアルドラモン：ドラゴンモード"],
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    form: Form::Mega,
    attribute: Attribute::Free,
    traits: &[TypeTrait::ANCIENT_DRAGON],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("パイルドラモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ディノビーモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand}[Counter]",
                "{手札}【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Suspend 1 Digimon. Then, unsuspend 1 Digimon.",
                "【登場時】【進化時】デジモン1体をレストさせる。その後、デジモン1体をアクティブにする。",
                "【登場時】【進化時】使1隻數碼寶貝休息。之後，將1隻數碼寶貝置為活動狀態。",
                "【登场时】【进化时】将1只数码宝贝转换为休息状态，此后，将1只数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When this Digimon becomes suspended, you may play 1 Tamer card or 1 Digimon card with 4000 DP or less from your hand without paying the cost.",
                "【お互いのターン】[ターンに1回]このデジモンがレストしたとき、自分の手札から、テイマーカードかDP4000以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，從我方手牌中，1張馴獸師卡或DP值4000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，可以从我方的手牌中，不支付费用登场1张驯兽师卡牌或DP不高于4000的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| orient(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(self_suspended)),
                run: |ctx| play_small(ctx),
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
    static BIG: CardDef = CardDef {
        number: "T535-BIG",
        name: "Big",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4001),
        play_cost: CardNumber::new(4),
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
                        .take(1)
                        .map(|iid| Op::Unsuspend { iid })
                        .collect(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };
    static PAIL: CardDef = CardDef {
        number: "T535-PAIL",
        name: "パイルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T535-LOW",
        name: "Low",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &READY, &PAIL, &LOW, &CARD, &FILL, &SOURCE, &TAMER, &BIG,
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
    fn self_suspend_then_unsuspend_still_triggers_one_free_play() {
        let r = registry();
        let mut g = base();
        g.players[0].hand = vec![CARD.number.into(), TAMER.number.into(), BIG.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, step);
        assert_eq!(e.committed().memory, 3);
        assert!(present(e.committed(), TAMER.number));
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().is_some_and(|s| s == CARD.number))
                .unwrap()
                .suspended
        );
        assert_eq!(e.committed().players[0].hand, vec![BIG.number]);
    }
    #[test]
    fn only_self_suspension_triggers_and_4000_dp_card_is_eligible() {
        let r = registry();
        for suspended in [false, true] {
            let mut g = base();
            g.players[0].battle = vec![
                inst(1, &[CARD.number]),
                inst(2, &[SOURCE.number]).with_suspended(suspended),
            ];
            g.players[0].hand = vec![FILL.number.into()];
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
            assert!(present(e.committed(), FILL.number));
            assert_eq!(e.committed().memory, 10);
        }
    }
    #[test]
    fn named_three_cost_line_and_regular_four_cost_line_are_both_real_evolutions() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[SOURCE.number])];
        g.players[0].hand = vec![CARD.number.into()];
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
        assert_eq!(e.committed().memory, 6);
        assert!(present(e.committed(), CARD.number));
    }
    #[test]
    fn overflow_is_paid_when_the_ace_really_leaves_battle() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[1].battle = vec![inst(2, &[SOURCE.number]).with_suspended(true)];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
        );
        finish(&mut e, &r, step);
        assert!(!present(e.committed(), CARD.number));
        assert_eq!(e.committed().memory, 6);
    }

    #[test]
    fn printed_fields_and_all_formal_boxes_match_current_authority() {
        assert_eq!(CARD.number, "P-109");
        assert_eq!(CARD.name, "インペリアルドラモン：ドラゴンモードACE");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.colors, &[Color::Blue, Color::Green]);
        assert_eq!(CARD.play_cost, CardNumber::new(7));
        assert_eq!(CARD.level, CardNumber::new(6));
        assert_eq!(CARD.dp, CardNumber::new(12000));
        assert_eq!(CARD.form.as_trait(), Form::Mega.as_trait());
        assert_eq!(CARD.attribute.as_trait(), Attribute::Free.as_trait());
        assert_eq!(CARD.traits, &[TypeTrait::ANCIENT_DRAGON]);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(5) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(5) && r.cost == 4)
        );
        assert_eq!(CARD.effect_texts.len(), 3);
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-1").unwrap();
        assert_eq!(b.registrations, &[0]);
        assert_eq!(b.passive, &[PassiveEffectRef::Property(0)]);
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-2").unwrap();
        assert_eq!(b.registrations, &[1]);
        assert!(b.passive.is_empty());
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-3").unwrap();
        assert_eq!(b.registrations, &[2]);
        assert!(b.passive.is_empty());
    }
    #[test]
    fn named_white_paildramon_route_costs_three_and_counter_blast_costs_zero() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[PAIL.number])];
        g.players[0].hand = vec![CARD.number.into()];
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
        assert_eq!(e.committed().memory, 7);
        assert!(present(e.committed(), CARD.number));
        let mut g = base();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![inst(1, &[PAIL.number])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![inst(2, &[FILL.number])];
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
        assert!(present(e.committed(), CARD.number));
        assert_eq!(e.committed().memory, -10);
    }
    #[test]
    fn self_suspend_opt_allows_exact_four_thousand_but_only_one_play_per_turn() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[0].hand = vec![LOW.number.into(), TAMER.number.into(), READY.number.into()];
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
        assert!(present(e.committed(), LOW.number));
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
        assert!(!present(e.committed(), TAMER.number));
        assert_eq!(e.committed().players[0].hand, vec![TAMER.number]);
    }
    #[test]
    fn other_instance_suspension_and_4001_dp_hand_card_never_play() {
        let r = registry();
        for other in [true, false] {
            let mut g = base();
            g.players[0].battle = vec![inst(1, &[CARD.number]), inst(2, &[SOURCE.number])];
            g.players[0].hand = vec![if other { LOW.number } else { BIG.number }.into()];
            let mut e = Engine::new(g, &r);
            let step = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: if other { 2 } else { 1 },
                    target: crate::AttackTargetData::Player,
                },
            );
            finish(&mut e, &r, step);
            assert_eq!(e.committed().players[0].hand.len(), 1);
            assert_eq!(e.committed().players[0].battle.len(), 2);
        }
    }
    #[test]
    fn ace_suffix_is_not_part_of_the_rules_name() {
        let r = registry();
        let base = NameRef::test_exact("インペリアルドラモン：ドラゴンモード");
        let printed = r.read_registry().get(CARD.number).unwrap();
        assert!(base.matches(&printed));
        assert_eq!(CARD.name, "インペリアルドラモン：ドラゴンモードACE");
    }
}
