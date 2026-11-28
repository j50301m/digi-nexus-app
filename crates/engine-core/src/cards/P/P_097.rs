//! P-097 Zubamon（ズバモン） — digimon / red / play 3.
//! Level: 3; DP: 1000; Form: Rookie; Attribute: Vaccine; Traits: 武器型/Legend-Arms.
//! Digivolve: [{"colors": ["red", "black"], "cost": 0, "level": 2}].
//! Effect (en): [On Play] By placing this Digimon as 1 of your other Digimon's bottom digivolution card, reveal the top 3 cards of your deck. Return the revealed cards in any order to the top or the bottom of the deck. Then, if you have a Digimon with the [Legend-Arms] trait, gain 2 memory.
//! Effect (ja): 【登場時】このデジモンを他の自分のデジモン1体の進化元の下に置くことで、自分のデッキの上から3枚オープンする。オープンしたカードを好きな順番でデッキの上か下だけに戻す。その後、特徴に「Legend-Arms」を持つ自分のデジモンがいるなら、メモリー+2。
//! Inherited (en): [Your Turn] While you have a black or [Legend-Arms] trait Digimon, this Digimon gains ＜Raid＞.
//! Inherited (ja): 【自分のターン】特徴に「Legend-Arms」を持つか黒の自分のデジモンがいる間、このデジモンは≪突進≫を得る。
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_097 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_097::*;
fn gain_memory(ctx: &Ctx) -> RunResult {
    Ok(
        if controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| {
            d.matches_trait(&query::LEGEND_ARMS)
        }) {
            Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }])
        } else {
            Outcome::Nothing
        },
    )
}
static ON_PLAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_UNDER_GATE_PROMPT),
    payment: CostPlan::One(CostPart::PlaceSelfUnderDigimon {
        accept: |_| true,
        prompt: &PLACE_UNDER_HOST_PROMPT,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::reveal(
            ctx.controller,
            3,
            RevealRemainder::DeckBottom,
            |ctx, batch| {
                let remainder = if ctx.revealed(&batch).is_empty() {
                    RevealRemainder::DeckBottom
                } else if ctx.pick_mode_prompt(&[&TOP, &BOTTOM], &RETURN_DESTINATION)? == 0 {
                    RevealRemainder::DeckTop
                } else {
                    RevealRemainder::DeckBottom
                };
                Ok(Outcome::then_sequence(
                    vec![Op::RouteRevealed {
                        batch,
                        routes: vec![],
                        rest: remainder,
                    }],
                    |ctx, _| gain_memory(ctx),
                ))
            },
        ))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "P-097",
    name: "ズバモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::WEAPON, TypeTrait::LEGEND_ARMS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By placing this Digimon as 1 of your other Digimon's bottom digivolution card, reveal the top 3 cards of your deck. Return the revealed cards in any order to the top or the bottom of the deck. Then, if you have a Digimon with the [Legend-Arms] trait, gain 2 memory.",
                "【登場時】このデジモンを他の自分のデジモン1体の進化元の下に置くことで、自分のデッキの上から3枚オープンする。オープンしたカードを好きな順番でデッキの上か下だけに戻す。その後、特徴に「Legend-Arms」を持つ自分のデジモンがいるなら、メモリー+2。",
                "【登場時】將此數碼寶貝放置在1隻我方其他的數碼寶貝的進化元下面，並從我方卡組最上面翻開3張卡片。翻開的卡片可依任意順序只放回卡組的上面或下面。之後，若場上存在我方擁有「Legend-Arms」特徵的數碼寶貝，記憶體+2。",
                "【登场时】可将此数码宝贝置于我方另1只数码宝贝的进化源最下方，并翻开我方卡组最上方的3张卡牌。翻开的卡牌可自选顺序仅放回到卡组最上方或最下方。此后，若我方场上存在拥有“Legend-Arms”特征的数码宝贝，则内存值+2。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] While you have a black or [Legend-Arms] trait Digimon, this Digimon gains ＜Raid＞.",
                "【自分のターン】特徴に「Legend-Arms」を持つか黒の自分のデジモンがいる間、このデジモンは≪突進≫を得る。",
                "【我方回合】場上存在我方擁有「Legend-Arms」特徵或黑色數碼寶貝時，此數碼寶貝獲得《突進》。",
                "【我方的回合】我方场上存在拥有“Legend-Arms”特征或黑色数码宝贝期间，此数码宝贝获得≪突进≫效果。",
            ),
        },
    ],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
                    d.has_color(Color::Black) || d.matches_trait(&query::INHERITED_LEGEND_ARMS)
                })
            },
            grants: &[Modifier::Keyword(Property::Raid)],
        },
    }],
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
    static HOST: CardDef = CardDef {
        number: "T535-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LEGEND: CardDef = CardDef {
        number: "T535-LEGEND",
        name: "Legend",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        traits: &[TypeTrait::LEGEND_ARMS],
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

    fn registry() -> Registry {
        Registry::new(vec![&PROTECTOR, &CARD, &FILL, &HOST, &LEGEND])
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
    fn actual_placement_keeps_resolution_alive_and_memory_checks_the_live_top() {
        let r = registry();
        for (host, gain) in [(HOST.number, 0), (LEGEND.number, 2)] {
            let mut g = base();
            g.players[0].battle = vec![inst(1, &[host])];
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![FILL.number.into(), HOST.number.into(), LEGEND.number.into()];
            let mut e = Engine::new(g, &r);
            let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, step);
            assert_eq!(e.committed().memory, 7 + gain);
            assert_eq!(e.committed().players[0].battle.len(), 1);
            assert_eq!(
                e.committed().players[0].battle[0].stack().first().unwrap(),
                CARD.number
            );
            assert_eq!(e.committed().players[0].deck.len(), 3);
            assert!(crate::has_keyword(e.committed(), &r, 1, Property::Raid));
        }
    }
    #[test]
    fn no_host_means_no_reveal_or_gain_and_rejecting_cost_keeps_zubamon_top() {
        let r = registry();
        for host in [false, true] {
            let mut g = base();
            if host {
                g.players[0].battle.push(inst(1, &[LEGEND.number]));
            }
            g.players[0].hand = vec![CARD.number.into()];
            let mut e = Engine::new(g, &r);
            let deck = e.committed().players[0].deck.clone();
            let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            let step = if step == StepResult::AwaitDecision {
                answer(&mut e, &r, Answer::Optional(None))
            } else {
                step
            };
            finish(&mut e, &r, step);
            assert_eq!(e.committed().memory, 7);
            assert!(present(e.committed(), CARD.number));
            assert_eq!(e.committed().players[0].deck, deck);
        }
    }
    #[test]
    fn inherited_raid_stops_outside_your_turn_and_without_black_or_legend_top() {
        let r = registry();
        for (top, turn, active) in [
            (HOST.number, 0, true),
            (LEGEND.number, 0, true),
            (FILL.number, 0, false),
            (HOST.number, 1, false),
        ] {
            let mut g = base();
            g.turn = turn;
            g.players[0].battle = vec![inst(1, &[CARD.number, top])];
            assert_eq!(crate::has_keyword(&g, &r, 1, Property::Raid), active);
        }
    }
    #[test]
    fn reveal_all_cards_return_together_to_the_selected_bottom() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[HOST.number])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![FILL.number.into(), HOST.number.into(), LEGEND.number.into()];
        let mut e = Engine::new(g, &r);
        let mut step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        for _ in 0..20 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let k = e.decision().unwrap().kind.clone();
            let raw = match k.selection_kind() {
                DecisionKind::ChooseMode { .. } => Answer::Number(1),
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                _ => crate::card_test_choices::first_complete_selection(&k),
            };
            step = answer(&mut e, &r, raw);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(e.committed().players[0].deck.len(), 3);
        assert_eq!(e.committed().memory, 7);
    }

    #[test]
    fn printed_fields_and_all_formal_boxes_match_current_authority() {
        assert_eq!(CARD.number, "P-097");
        assert_eq!(CARD.name, "ズバモン");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.colors, &[Color::Red]);
        assert_eq!(CARD.play_cost, CardNumber::new(3));
        assert_eq!(CARD.level, CardNumber::new(3));
        assert_eq!(CARD.dp, CardNumber::new(1000));
        assert_eq!(CARD.form.as_trait(), Form::Rookie.as_trait());
        assert_eq!(CARD.attribute.as_trait(), Attribute::Vaccine.as_trait());
        assert_eq!(CARD.traits, &[TypeTrait::WEAPON, TypeTrait::LEGEND_ARMS]);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(2) && r.cost == 0)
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
        assert!(b.registrations.is_empty());
        assert_eq!(b.passive, &[PassiveEffectRef::Persistent(0)]);
    }
    #[test]
    fn failed_actual_placement_never_reveals_or_grants_memory() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[LEGEND.number]), inst(2, &[PROTECTOR.number])];
        g.players[0].hand = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        let deck = e.committed().players[0].deck.clone();
        let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, step);
        assert!(present(e.committed(), CARD.number));
        assert_eq!(e.committed().players[0].deck, deck);
        assert_eq!(e.committed().memory, 7);
    }
}
