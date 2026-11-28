//! P-112 Morphomon（モルフォモン） — digimon / green / play 3.
//! Level: 3; DP: 1000; Form: Rookie; Attribute: Vaccine; Traits: 昆虫型.
//! Digivolve: [{"colors": ["green"], "cost": 0, "level": 2}].
//! Effect (en): [On Play] Reveal the top 3 cards of your deck. Add 1 [Eosmon] and 1 [Menoa Bellucci] among them to the hand. Return the rest to the bottom of the deck. Then, by placing this Digimon as 1 of your [Eosmon]'s bottom digivolution card, you may play 1 [Menoa Bellucci] from your hand without paying the cost.
//! Effect (ja): 【登場時】自分のデッキの上から3枚オープンする。その中の「エオスモン」と「メノア・ベルッチ」1枚ずつを手札に加える。残りはデッキの下に戻す。その後、このデジモンを自分の「エオスモン」1体の進化元の下に置くことで、自分の手札から、「メノア・ベルッチ」1枚をコストを支払わずに登場できる。
//! Inherited (en): [Your Turn][Once Per Turn] When another [Eosmon] is played, this Digimon may digivolve into 1 [Eosmon] in your hand with the digivolution cost reduced by 3.
//! Inherited (ja): 【自分のターン】[ターンに1回]他の「エオスモン」が登場したとき、このデジモンを自分の手札の「エオスモン」1枚に進化コスト-3で進化できる。
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_112 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_112::*;
static BATCH: Capture<(), RevealBatch> = Capture::new(
    |_, input| Ok(input.previous().and_then(|a| a.reveal_batch(0))),
    &EffectStage::Then {
        run: |ctx, input| {
            let batch = input.captured().clone();
            let revealed = ctx.revealed(&batch);
            let a = revealed_offsets_where(&revealed, |r| r.matches_name(&query::EOSMON));
            let b = revealed_offsets_where(&revealed, |r| r.matches_name(&query::MENOA));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: EOS_PICK.clone(),
                        groups: vec![RevealGroup::selection(
                            &GROUP_EOS,
                            joint_first_role_cands(&a, &b),
                            (1, 1),
                        )],
                    },
                    RevealRoleSpec {
                        label: MENOA_PICK.clone(),
                        groups: vec![RevealGroup::selection(&GROUP_MENOA, b, (1, 1))],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let chosen = sets.into_iter().flatten().collect();
            Ok(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen)],
                rest: RevealRemainder::DeckBottom,
            }])
        },
        next: &EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Optional(&PLACE),
            payment: CostPlan::One(CostPart::PlaceSelfUnderDigimon {
                accept: |d| d.matches_name(&query::EOSMON),
                prompt: &HOST,
            }),
            benefit: &EffectStage::Process(|ctx, _| {
                play_one_card_from_zones_step(ctx, &[Zone::Hand], |d| d.matches_name(&query::MENOA))
            }),
        }),
    },
);
static ON_PLAY: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }])
    },
    next: &BATCH.stage(),
};
fn other_eos_played(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|p| {
        let p = p.receipt();
        p.player == ctx.controller
            && Some(p.iid.clone()) != ctx.self_iid
            && p.facts
                .as_ref()
                .is_some_and(|f| f.matches_name(&query::INHERITED_EOSMON))
    })
}
fn evolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let indices = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::p_112::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.is_digimon_card() && d.matches_name(&query::INHERITED_EOSMON),
    );
    if indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EVOLVE, |ctx| {
        let cards = indices
            .iter()
            .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
            .collect();
        let Some(hand_index) = ctx
            .pick_from_cards_prompt(cards, 1, 1, &EVOLVE_CARD)?
            .first()
            .and_then(|j| indices.get(*j))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 3 },
            requirements: crate::effect_evolution::catalog::p_112::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|x| x.unwrap_or(Outcome::Nothing))
}
pub static CARD: CardDef = CardDef {
    number: "P-112",
    name: "モルフォモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::INSECTOID],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 [Eosmon] and 1 [Menoa Bellucci] among them to the hand. Return the rest to the bottom of the deck. Then, by placing this Digimon as 1 of your [Eosmon]'s bottom digivolution card, you may play 1 [Menoa Bellucci] from your hand without paying the cost.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「エオスモン」と「メノア・ベルッチ」1枚ずつを手札に加える。残りはデッキの下に戻す。その後、このデジモンを自分の「エオスモン」1体の進化元の下に置くことで、自分の手札から、「メノア・ベルッチ」1枚をコストを支払わずに登場できる。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中「厄俄斯獸」和「梅諾雅・貝魯奇」各1張加入手牌。其餘卡片放回卡組下面。之後，將此數碼寶貝放置到我方1隻「厄俄斯獸」的進化元下面，從我方手牌中，1張「梅諾雅・貝魯奇」不需耗費消耗值即可登場。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中的1张“厄俄斯兽”和1张“梅诺瓦·贝卢奇”加入手牌。剩余的卡牌放回到卡组最下方。此后，可将此数码宝贝置于我方1只“厄俄斯兽”的进化源最下方，并可以从我方的手牌中不支付费用登场1张“梅诺瓦·贝卢奇”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When another [Eosmon] is played, this Digimon may digivolve into 1 [Eosmon] in your hand with the digivolution cost reduced by 3.",
                "【自分のターン】[ターンに1回]他の「エオスモン」が登場したとき、このデジモンを自分の手札の「エオスモン」1枚に進化コスト-3で進化できる。",
                "【我方回合】［每回合1次］其他「厄俄斯獸」登場時，此數碼寶貝可以進化消耗值-3進化成我方手牌中1張「厄俄斯獸」。",
                "【我方的回合】[每回合1次]当其它的“厄俄斯兽”登场时，可以将此数码宝贝以进化费用-3进化成我方手牌中的1张“厄俄斯兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY,
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(other_eos_played)),
                run: |ctx| evolve(ctx),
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
    static EOS4: CardDef = CardDef {
        number: "T535-EOS4",
        name: "エオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EOS5: CardDef = CardDef {
        number: "T535-EOS5",
        name: "エオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static MENOA: CardDef = CardDef {
        number: "T535-MENOA",
        name: "メノア・ベルッチ",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PROTECTOR: CardDef = CardDef {
        number: "T535-PROTECTOR",
        name: "Protector",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(1),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::NonDeletionLeave)],
            },
        }],
        ..CardDef::EMPTY
    };
    static SHARED: CardDef = CardDef {
        number: "T535-SHARED",
        name: "エオスモン",
        also_named: &["メノア・ベルッチ"],
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &PROTECTOR, &SHARED, &CARD, &FILL, &SOURCE, &TAMER, &EOS4, &EOS5, &MENOA,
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
    fn reveal_adds_both_or_the_only_available_name_without_payment_host() {
        let r = registry();
        for revealed in [
            vec![EOS4.number],
            vec![MENOA.number],
            vec![EOS4.number, MENOA.number],
            vec![],
        ] {
            let mut g = base();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = revealed.iter().map(|n| (*n).into()).collect();
            let mut e = Engine::new(g, &r);
            let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, step);
            assert_eq!(e.committed().players[0].hand.len(), revealed.len());
            assert_eq!(e.committed().memory, 7);
            assert!(present(e.committed(), CARD.number));
            assert!(e.committed().players[0].deck.is_empty());
        }
    }
    #[test]
    fn search_finishes_before_actual_self_placement_and_free_play_from_new_hand() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[EOS4.number])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![FILL.number.into(), MENOA.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, step);
        assert!(present(e.committed(), MENOA.number));
        assert!(!present(e.committed(), CARD.number));
        assert_eq!(
            e.committed().players[0].battle[0].stack().first().unwrap(),
            CARD.number
        );
        assert_eq!(e.committed().memory, 7);
        assert_eq!(e.committed().players[0].deck, vec![FILL.number]);
    }
    #[test]
    fn inherited_other_eos_play_respects_lines_and_discounts_by_three() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[CARD.number, EOS4.number])];
        g.players[0].hand = vec![EOS4.number.into(), EOS5.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, step);
        assert_eq!(e.committed().memory, 5);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().is_some_and(|s| s == EOS5.number))
        );
    }
    #[test]
    fn inherited_does_not_evolve_from_ineligible_level_or_opponent_play() {
        let r = registry();
        for opponent in [false, true] {
            let mut g = base();
            g.players[0].battle = vec![inst(1, &[CARD.number, SOURCE.number])];
            g.players[0].hand = vec![EOS5.number.into()];
            let p = usize::from(opponent);
            g.turn = p;
            g.memory = if opponent { -10 } else { 10 };
            g.players[p].hand.insert(0, EOS4.number.into());
            let mut e = Engine::new(g, &r);
            let step = act(&mut e, &r, Action::PlayFromHand { player: p, idx: 0 });
            finish(&mut e, &r, step);
            assert!(present(e.committed(), SOURCE.number));
            assert!(
                e.committed().players[0]
                    .hand
                    .iter()
                    .any(|n| n == EOS5.number)
            );
        }
    }

    #[test]
    fn printed_fields_and_all_formal_boxes_match_current_authority() {
        assert_eq!(CARD.number, "P-112");
        assert_eq!(CARD.name, "モルフォモン");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.colors, &[Color::Green]);
        assert_eq!(CARD.play_cost, CardNumber::new(3));
        assert_eq!(CARD.level, CardNumber::new(3));
        assert_eq!(CARD.dp, CardNumber::new(1000));
        assert_eq!(CARD.form.as_trait(), Form::Rookie.as_trait());
        assert_eq!(CARD.attribute.as_trait(), Attribute::Vaccine.as_trait());
        assert_eq!(CARD.traits, &[TypeTrait::INSECTOID]);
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
    fn maximum_roles_preserve_shared_cards_and_do_not_double_take_one() {
        let r = registry();
        for deck in [
            vec![EOS4.number, SHARED.number],
            vec![SHARED.number, EOS4.number],
            vec![SHARED.number, SHARED.number],
            vec![SHARED.number],
        ] {
            let expected = deck.len();
            let mut g = base();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = deck.iter().map(|n| (*n).into()).collect();
            let mut e = Engine::new(g, &r);
            let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, step);
            assert_eq!(e.committed().players[0].hand.len(), expected);
            assert!(e.committed().players[0].deck.is_empty());
        }
    }
    #[test]
    fn failed_actual_placement_keeps_prior_search_and_suppresses_free_play() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[EOS4.number]), inst(2, &[PROTECTOR.number])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![MENOA.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, step);
        assert!(present(e.committed(), CARD.number));
        assert!(!present(e.committed(), MENOA.number));
        assert_eq!(e.committed().players[0].hand, vec![MENOA.number]);
        assert_eq!(e.committed().memory, 7);
    }
}
