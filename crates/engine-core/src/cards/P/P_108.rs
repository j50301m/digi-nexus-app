//! P-108 Wisdom Training（ウィズダム・トレーニング） — option / purple / play 2.
//! Level: None; DP: None; Form: None; Attribute: None; Traits: none.
//! Digivolve: [].
//! Effect (en): [Main] Reveal the top 2 cards of your deck. Add 1 purple card among them to the hand. Return the rest to the bottom of the deck in any order. Then, place this card in the battle area.[Main] ＜Delay＞ ・1 of your Digimon may digivolve into a purple Digimon card in your hand for its digivolution cost. When it would digivolve by this effect, reduce the cost by 2.
//! Effect (ja): 【メイン】自分のデッキの上から2枚オープンする。その中の紫のカード1枚を手札に加える。残りは好きな順番でデッキの下に戻す。その後、このカードをバトルエリアに置く。【メイン】≪ディレイ≫（置いた次のターン以降にこのカードを破棄することで、効果を発揮する）・自分のデジモン1体を手札の紫のデジモンカードに進化コストを支払って進化できる。この効果で進化するとき、支払う進化コスト-2。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): [Security] Place this card in the battle area.
//! Security (ja): 【セキュリティ】このカードをバトルエリアに置く。

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_108::*;

const EVOLUTION_LINES: LineScope = LineScope::StandardActionRoutes;

fn reveal_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        2,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &revealed,
                |d| d.has_color(Color::Purple),
                &REVEAL_PICK,
            )?;
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}

fn evolution_cards(ctx: &Ctx, target: &Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        target,
        CardZone::Hand,
        &crate::effect_evolution::catalog::p_108::RESPECT.mode(),
        EVOLUTION_LINES,
        None,
        &|d| d.is_digimon_card() && (d.has_color(Color::Purple)),
    )
}

fn evolution(ctx: &Ctx) -> Result<Option<Op>, NeedDecision> {
    let targets = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| !evolution_cards(ctx, iid).is_empty())
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(targets, 0, 1, &EVOLVE_TARGET)?
        .into_iter()
        .next()
    else {
        return Ok(None);
    };
    let indexes = evolution_cards(ctx, &target);
    let cards = indexes
        .iter()
        .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
        .collect();
    let Some(pick) = ctx
        .pick_from_cards_prompt(cards, 1, 1, &EVOLVE_CARD)?
        .first()
        .copied()
    else {
        return Ok(None);
    };
    let Some(hand_index) = indexes.get(pick).copied() else {
        return Ok(None);
    };
    Ok(Some(Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target,
        hand_index,
        payment: Payment::PrintedCost { discount: 2 },
        requirements: crate::effect_evolution::catalog::p_108::RESPECT.mode(),
        lines: EVOLUTION_LINES,
        line_cost_cap: None,
    }))
}

const DELAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY_GATE),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ops_or_nothing(evolution(ctx)?.into_iter().collect()))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-108",
    name: "ウィズダム・トレーニング",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Reveal the top 2 cards of your deck. Add 1 purple card among them to the hand. Return the rest to the bottom of the deck in any order. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から2枚オープンする。その中の紫のカード1枚を手札に加える。残りは好きな順番でデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開2張卡片。將其中1張紫色卡片加入手牌。其餘卡片依任意順序放回卡組下面。之後，將此卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的2张卡牌。将其中的1张紫色卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞ ・1 of your Digimon may digivolve into a purple Digimon card in your hand for its digivolution cost. When it would digivolve by this effect, reduce the cost by 2.",
                "【メイン】≪ディレイ≫（置いた次のターン以降にこのカードを破棄することで、効果を発揮する）・自分のデジモン1体を手札の紫のデジモンカードに進化コストを支払って進化できる。この効果で進化するとき、支払う進化コスト-2。",
                "【主要】《延遲》（在放置後的下一個回合之後廢除此張卡片，即可發揮效果）・我方1隻數碼寶貝可以耗費進化消耗值進化成手牌中的紫色數碼寶貝卡。以此效果進化時，耗費進化消耗值-2。",
                "【主要】《延迟》（在放置的下个回合或之后，可丢弃此卡牌，并发动效果）\n・可以支付费用将我方1只数码宝贝进化成手牌中的紫色数码宝贝卡牌。当通过此效果将要进化时，需支付的进化费用-2。",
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
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將此卡片放置在戰鬥區。",
                "【安防】此卡牌置于战斗区。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_then_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    static SOURCE: CardDef = CardDef {
        number: "T535-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T535-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T535-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TARGET: CardDef = CardDef {
        number: "T535-TARGET",
        name: "Target",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static INVALID: CardDef = CardDef {
        number: "T535-INVALID",
        name: "Invalid",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    static EFFECT_BOX_TARGET: CardDef = CardDef {
        number: "T535-EFFECT-BOX-TARGET",
        name: "EffectBoxTarget",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        conditional_digivolve_from: &[ConditionalDigivolveFrom {
            from_name: Some("Source"),
            cost: 4,
            condition: |ctx| ctx.game.trash_len(ctx.controller) >= 10,
            ..ConditionalDigivolveFrom::EFFECT_BOX
        }],
        ..CardDef::EMPTY
    };
    static DNA_ONLY: CardDef = CardDef {
        number: "T535-DNA-ONLY",
        name: "DnaOnly",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(3),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(3),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static BURST_ONLY: CardDef = CardDef {
        number: "T535-BURST-ONLY",
        name: "BurstOnly",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        burst: Some(BurstReq {
            return_tamer: "Tamer",
            from_name: "Source",
            cost: 0,
        }),
        ..CardDef::EMPTY
    };
    static SPIRIT_ONLY: CardDef = CardDef {
        number: "T535-SPIRIT-ONLY",
        name: "SpiritOnly",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve_onto_tamer: &[SpiritEvolution {
            method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
            names: &["Tamer"],
            cost: SpiritCost::Memory(4),
            ..SpiritEvolution::EMPTY
        }],
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        Registry::new(vec![
            &crate::cards::card_bt2_068::CARD,
            &crate::cards::card_bt2_111::CARD,
            &EFFECT_BOX_TARGET,
            &DNA_ONLY,
            &BURST_ONLY,
            &SPIRIT_ONLY,
            &CARD,
            &SOURCE,
            &FILL,
            &TAMER,
            &TARGET,
            &INVALID,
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
    fn main_searches_any_colored_card_then_places_and_pays_two() {
        let r = registry();
        for picked in [SOURCE.number, TAMER.number] {
            let mut g = base();
            g.players[0].battle = vec![inst(1, &[SOURCE.number])];
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![FILL.number.into(), picked.into()];
            let mut e = Engine::new(g, &r);
            let step = act(
                &mut e,
                &r,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
            );
            finish(&mut e, &r, step);
            assert_eq!(e.committed().memory, 8);
            assert_eq!(e.committed().players[0].hand, vec![picked]);
            assert_eq!(e.committed().players[0].deck, vec![FILL.number]);
            assert!(present(e.committed(), CARD.number));
        }
    }
    #[test]
    fn no_match_and_short_deck_still_place() {
        let r = registry();
        for deck in [
            vec![],
            vec![FILL.number.into()],
            vec![FILL.number.into(); 2],
        ] {
            let count = deck.len();
            let mut g = base();
            g.players[0].battle = vec![inst(1, &[SOURCE.number])];
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = deck;
            let mut e = Engine::new(g, &r);
            let step = act(
                &mut e,
                &r,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
            );
            finish(&mut e, &r, step);
            assert!(e.committed().players[0].hand.is_empty());
            assert_eq!(e.committed().players[0].deck.len(), count);
            assert!(present(e.committed(), CARD.number));
        }
    }
    #[test]
    fn option_needs_its_color_and_delay_cannot_fire_on_placement_turn() {
        let r = registry();
        let mut g = base();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle = vec![inst(1, &[FILL.number])];
        assert!(
            !crate::legal_actions(&g, &r)
                .unwrap()
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
        g.players[0].battle = vec![inst(1, &[SOURCE.number])];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        finish(&mut e, &r, step);
        let option = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|s| s == CARD.number))
            .unwrap()
            .iid;
        assert!(
            !crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&Action::ActivateMain { iid: option })
        );
    }
    #[test]
    fn security_places_without_reveal_or_payment() {
        let r = registry();
        let mut g = base();
        g.turn = 1;
        g.memory = -8;
        g.players[1].battle = vec![inst(2, &[TARGET.number])];
        g.players[0].security = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        let before = e.committed().players[0].deck.clone();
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
        assert_eq!(e.committed().players[0].deck, before);
        assert!(e.committed().players[0].hand.is_empty());
        assert_eq!(e.committed().memory, -8);
    }
    #[test]
    fn delay_pays_trash_then_discounts_a_legal_evolution_by_two() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![
            inst(1, &[CARD.number]).with_effect_placement(),
            inst(2, &[SOURCE.number]),
        ];
        g.players[0].hand = vec![INVALID.number.into(), TARGET.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(&mut e, &r, Action::ActivateMain { iid: 1 });
        finish(&mut e, &r, step);
        assert_eq!(e.committed().memory, 9);
        assert!(present(e.committed(), TARGET.number));
        assert!(!present(e.committed(), CARD.number));
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|n| n == CARD.number)
        );
        assert_eq!(e.committed().players[0].hand.len(), 2);
        assert!(
            e.events()
                .iter()
                .any(|x| matches!(x, ClientEvent::EffectActivated { .. }))
        );
    }
    #[test]
    fn delay_may_be_paid_without_a_legal_evolution() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![
            inst(1, &[CARD.number]).with_effect_placement(),
            inst(2, &[TAMER.number]),
        ];
        g.players[0].hand = vec![TARGET.number.into(), INVALID.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(&mut e, &r, Action::ActivateMain { iid: 1 });
        finish(&mut e, &r, step);
        assert_eq!(e.committed().memory, 10);
        assert!(!present(e.committed(), CARD.number));
        assert!(present(e.committed(), TAMER.number));
        assert_eq!(e.committed().players[0].hand.len(), 2);
    }
    #[test]
    fn rejecting_delay_keeps_its_source_and_pays_nothing() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![
            inst(1, &[CARD.number]).with_effect_placement(),
            inst(2, &[SOURCE.number]),
        ];
        g.players[0].hand = vec![TARGET.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(&mut e, &r, Action::ActivateMain { iid: 1 });
        assert_eq!(step, StepResult::AwaitDecision);
        let step = answer(&mut e, &r, Answer::Optional(None));
        finish(&mut e, &r, step);
        assert!(present(e.committed(), CARD.number));
        assert_eq!(e.committed().memory, 10);
    }

    #[test]
    fn printed_fields_and_all_formal_boxes_match_current_authority() {
        assert_eq!(CARD.number, "P-108");
        assert_eq!(CARD.name, "ウィズダム・トレーニング");
        assert_eq!(CARD.card_type, CardType::Option);
        assert_eq!(CARD.colors, &[Color::Purple]);
        assert_eq!(CARD.play_cost, CardNumber::new(2));
        assert!(!CARD.level.exists());
        assert!(!CARD.dp.exists());
        assert_eq!(CARD.form.as_trait(), Form::Absent.as_trait());
        assert_eq!(CARD.attribute.as_trait(), Attribute::Absent.as_trait());
        assert!(CARD.traits.is_empty());
        assert!(CARD.digivolve.is_empty());
        assert_eq!(CARD.effect_texts.len(), 3);
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-1").unwrap();
        assert_eq!(b.registrations, &[0]);
        assert!(b.passive.is_empty());
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-2").unwrap();
        assert_eq!(b.registrations, &[1]);
        assert!(b.passive.is_empty());
        let b = CARD
            .effect_texts
            .iter()
            .find(|b| b.id == "security-1")
            .unwrap();
        assert_eq!(b.registrations, &[2]);
        assert!(b.passive.is_empty());
    }
    #[test]
    fn accepting_delay_then_declining_evolution_keeps_the_fee_paid() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![
            inst(1, &[CARD.number]).with_effect_placement(),
            inst(2, &[SOURCE.number]),
        ];
        g.players[0].hand = vec![TARGET.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(&mut e, &r, Action::ActivateMain { iid: 1 });
        assert_eq!(step, StepResult::AwaitDecision);
        let step = answer(&mut e, &r, Answer::Bool(true));
        assert_eq!(step, StepResult::AwaitDecision);
        assert!(matches!(
            e.decision().unwrap().kind.selection_kind(),
            DecisionKind::ChooseDigimon { min: 0, max: 1, .. }
        ));
        let step = answer(&mut e, &r, Answer::Iids(vec![]));
        assert_eq!(step, StepResult::Idle);
        finish(&mut e, &r, step);
        assert!(!present(e.committed(), CARD.number));
        assert!(present(e.committed(), SOURCE.number));
        assert_eq!(e.committed().players[0].hand, vec![TARGET.number]);
        assert_eq!(e.committed().memory, 10);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|n| n == CARD.number)
        );
    }
    #[test]
    fn conditional_effect_box_route_is_queried_and_executed_with_discount() {
        let r = registry();
        for (initial_trash, allowed) in [(8, false), (9, true)] {
            let mut g = base();
            g.players[0].battle = vec![
                inst(1, &[CARD.number]).with_effect_placement(),
                inst(2, &[SOURCE.number]),
            ];
            g.players[0].hand = vec![EFFECT_BOX_TARGET.number.into()];
            g.players[0].trash = vec![FILL.number.into(); initial_trash];
            let native = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            };
            let mut e = Engine::new(g, &r);
            assert!(
                !crate::legal_actions(e.committed(), &r)
                    .unwrap()
                    .contains(&native)
            );
            let step = act(&mut e, &r, Action::ActivateMain { iid: 1 });
            finish(&mut e, &r, step);
            assert_eq!(
                e.committed().players[0].trash.len(),
                initial_trash + 1,
                "Delay pays before the line condition is checked"
            );
            assert_eq!(present(e.committed(), EFFECT_BOX_TARGET.number), allowed);
            assert_eq!(present(e.committed(), SOURCE.number), !allowed);
            assert_eq!(e.committed().memory, if allowed { 8 } else { 10 });
            assert!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|c| c == CARD.number)
            );
        }
    }
    #[test]
    fn standard_routes_do_not_bypass_dna_burst_or_tamer_source_limits() {
        let r = registry();
        for kind in 0..3 {
            let mut g = base();
            g.players[0].battle = vec![
                inst(1, &[CARD.number]).with_effect_placement(),
                inst(2, &[SOURCE.number]),
                inst(3, &[SOURCE.number]),
                inst(4, &[TAMER.number]),
            ];
            let (target, native) = match kind {
                0 => (
                    DNA_ONLY.number,
                    Action::DnaDigivolve {
                        player: 0,
                        hand_idx: 0,
                        sources: [2, 3],
                    },
                ),
                1 => (
                    BURST_ONLY.number,
                    Action::BurstDigivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 2,
                        tamer: 4,
                    },
                ),
                _ => (
                    SPIRIT_ONLY.number,
                    Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 4,
                    },
                ),
            };
            g.players[0].hand = vec![target.into()];
            let mut e = Engine::new(g, &r);
            assert!(
                crate::legal_actions(e.committed(), &r)
                    .unwrap()
                    .contains(&native),
                "the fixture route is otherwise legal: {native:?}"
            );
            let step = act(&mut e, &r, Action::ActivateMain { iid: 1 });
            finish(&mut e, &r, step);
            assert!(!present(e.committed(), target));
            assert!(present(e.committed(), SOURCE.number));
            assert!(present(e.committed(), TAMER.number));
            assert_eq!(e.committed().players[0].hand, vec![target]);
            assert_eq!(e.committed().memory, 10);
            assert!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|c| c == CARD.number)
            );
        }
    }
    #[test]
    fn q4212_impmon_to_beelzemon_uses_the_formal_effect_box_route() {
        let r = registry();
        for initial_trash in [8, 9, 10] {
            let mut g = base();
            g.players[0].battle = vec![
                inst(1, &[CARD.number]).with_effect_placement(),
                inst(2, &["BT2-068"]),
            ];
            g.players[0].hand = vec!["BT2-111".into()];
            g.players[0].trash = vec![FILL.number.into(); initial_trash];
            let mut e = Engine::new(g, &r);
            assert_eq!(
                crate::legal_actions(e.committed(), &r)
                    .unwrap()
                    .contains(&Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 2
                    }),
                initial_trash >= 10
            );
            let step = act(&mut e, &r, Action::ActivateMain { iid: 1 });
            finish(&mut e, &r, step);
            let post_fee = initial_trash + 1;
            assert_eq!(e.committed().players[0].trash.len(), post_fee);
            assert_eq!(present(e.committed(), "BT2-111"), post_fee >= 10);
            assert_eq!(present(e.committed(), "BT2-068"), post_fee < 10);
            assert_eq!(
                e.committed().memory,
                if post_fee >= 10 { 8 } else { 10 },
                "the alternate cost4 receives this effect's discount2"
            );
            assert!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|c| c == CARD.number)
            );
        }
    }
}
