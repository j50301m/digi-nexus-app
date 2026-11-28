//! P-078 Espimon（エスピモン） — Black Digimon, Lv.3, DP 2000, play cost 3.
//! Rookie / Virus / サイボーグ型.
//! Digivolve: Black Lv.2, cost 0.
//! Effect: [On Play] Reveal the top card of your opponent's security stack. If that card is a Digimon card, ＜Draw 1＞. (Draw 1 card from your deck.) Place the revealed card on top of your opponent's security stack face down.
//! 【登場時】相手のセキュリティを上から1枚オープンする。そのカードがデジモンカードのとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。オープンしたカードは相手のセキュリティの上に裏向きで置く。
//! Inherited: none.
//! Security: none.
//! Rules: §15-15-3, §15-14-5, §1-2-3-2.

use crate::cards::prelude::*;

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginSecurityReveal {
            player: 1 - ctx.controller,
        }],
        |ctx, applied| {
            let Some(card) = applied.revealed_security_card(0) else {
                return Ok(Outcome::Nothing);
            };
            if ctx.revealed_security_card_type(&card) == Some(CardType::Digimon) {
                Ok(Outcome::then_sequence(
                    vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }],
                    move |_, _| {
                        Ok(Outcome::Sequence(vec![Op::ReturnRevealedSecurity {
                            card: card.clone(),
                        }]))
                    },
                ))
            } else {
                Ok(Outcome::Sequence(vec![Op::ReturnRevealedSecurity { card }]))
            }
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "P-078",
    name: "エスピモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Rookie,
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::CYBORG],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "on-play-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top card of your opponent's security stack. If that card is a Digimon card, ＜Draw 1＞. (Draw 1 card from your deck.) Place the revealed card on top of your opponent's security stack face down.",
            "【登場時】相手のセキュリティを上から1枚オープンする。そのカードがデジモンカードのとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。オープンしたカードは相手のセキュリティの上に裏向きで置く。",
            "【登場時】從對方安全區最上面翻開1張卡片。該張卡片為數碼寶貝卡時，《1抽》（從我方的卡組中抽取1張卡片）。將翻開的卡片背面朝上放置在對方安全區上。",
            "【登场时】翻开对方安防区最上方的1张卡牌。当该卡牌为数码宝贝卡牌时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。将翻开的卡牌正面朝下置于对方安防区最上方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 10;
        game.ensure_next_iid(100);
        game.players[0].hand = vec![CARD.number.into()];
        for side in &mut game.players {
            side.deck = vec!["ST1-03".into(); 8];
            side.security = vec!["ST1-03".into(); 3];
        }
        game
    }

    fn restored<'a>(engine: &Engine<'a>, registry: &'a Registry) -> Engine<'a> {
        Engine::restore(
            serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap()).unwrap(),
            registry,
        )
    }

    fn compare(left: &Engine<'_>, right: &Engine<'_>, registry: &Registry) {
        assert_eq!(
            serde_json::to_value(left.snapshot()).unwrap(),
            serde_json::to_value(right.snapshot()).unwrap()
        );
        assert_eq!(left.decision(), right.decision());
        assert_eq!(left.events(), right.events());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(left.committed(), seat, registry).unwrap())
                    .unwrap(),
                serde_json::to_value(
                    crate::player_view(right.committed(), seat, registry).unwrap()
                )
                .unwrap()
            );
            let left_logs: Vec<_> = left
                .completed_steps()
                .iter()
                .map(|step| step.events.project(crate::EventViewer::Seat(seat)))
                .collect();
            let right_logs: Vec<_> = right
                .completed_steps()
                .iter()
                .map(|step| step.events.project(crate::EventViewer::Seat(seat)))
                .collect();
            assert_eq!(left_logs, right_logs);
        }
    }

    fn act<'a>(engine: &mut Engine<'a>, registry: &'a Registry, action: Action) -> StepResult {
        assert!(
            crate::legal_actions(engine.committed(), registry)
                .unwrap()
                .contains(&action),
            "action must be legal: {action:?}"
        );
        let mut twin = restored(engine, registry);
        let step = engine.act(action.clone());
        assert_eq!(twin.act(action), step);
        compare(engine, &twin, registry);
        step
    }

    fn finish<'a>(engine: &mut Engine<'a>, registry: &'a Registry, mut step: StepResult) {
        for _ in 0..16 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return;
            }
            let mut twin = restored(engine, registry);
            assert_eq!(engine.decision(), twin.decision());
            assert_eq!(engine.events(), twin.events());
            for seat in 0..2 {
                assert_eq!(
                    serde_json::to_value(
                        crate::player_view(engine.committed(), seat, registry).unwrap()
                    )
                    .unwrap(),
                    serde_json::to_value(
                        crate::player_view(twin.committed(), seat, registry).unwrap()
                    )
                    .unwrap()
                );
            }
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected decision: {other:?}"),
            };
            let answer = engine.decision().unwrap().kind.selected_answer(answer);
            step = engine.resume(answer.clone());
            assert_eq!(twin.resume(answer), step);
            compare(engine, &twin, registry);
        }
        panic!("decision sequence did not finish");
    }

    fn play<'a>(engine: &mut Engine<'a>, registry: &'a Registry) {
        let step = act(engine, registry, Action::PlayFromHand { player: 0, idx: 0 });
        finish(engine, registry, step);
    }

    fn security_cids(engine: &Engine<'_>, player: usize) -> Vec<serde_json::Value> {
        let saved = serde_json::to_value(engine.snapshot()).unwrap();
        saved["committed"]["players"][player]["security"]
            .as_array()
            .unwrap()
            .iter()
            .map(|slot| slot["card"]["identity"]["cid"].clone())
            .collect()
    }

    fn assert_completed_restore(engine: &Engine<'_>, registry: &Registry) {
        let events = engine.events().to_vec();
        assert!(!engine.completed_steps().is_empty());
        let saved = restored(engine, registry);
        assert!(saved.events().is_empty());
        assert_eq!(
            serde_json::to_value(engine.snapshot()).unwrap(),
            serde_json::to_value(saved.snapshot()).unwrap()
        );
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(
                    crate::player_view(engine.committed(), seat, registry).unwrap()
                )
                .unwrap(),
                serde_json::to_value(
                    crate::player_view(saved.committed(), seat, registry).unwrap()
                )
                .unwrap()
            );
        }
        assert_eq!(engine.events(), events);
    }

    fn assert_public_route(engine: &Engine<'_>, target: &str, drew: bool) {
        let events = engine.events();
        let expected = EffectRef {
            card: CARD.number.into(),
            id: "on-play-1".into(),
        };
        let reveal = events
            .iter()
            .position(|event| matches!(event,
                ClientEvent::SecurityCardPubliclyRevealed { player: 1, card, source: Some(source), controller: 0, effect_ref: Some(effect_ref) }
                if card.card.as_deref() == Some(target)
                    && source.card.as_deref() == Some(CARD.number)
                    && source.iid.is_some()
                    && *effect_ref == expected));
        assert!(
            reveal.is_some(),
            "actual public top-card event must name the card and P-078 cause"
        );
        let reveal = reveal.unwrap();
        let returned = events
            .iter()
            .position(|event| matches!(event,
                ClientEvent::RevealedSecurityReturnedFaceDown { player: 1, card, source: Some(source), controller: 0, effect_ref: Some(effect_ref) }
                if card.card.as_deref() == Some(target)
                    && source.card.as_deref() == Some(CARD.number)
                    && source.iid.is_some()
                    && *effect_ref == expected));
        assert!(
            returned.is_some(),
            "actual same-card face-down return must name the card and P-078 cause"
        );
        let returned = returned.unwrap();
        assert!(reveal < returned);
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event, ClientEvent::SecurityCardPubliclyRevealed { .. }))
                .count(),
            1
        );
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(
                    event,
                    ClientEvent::RevealedSecurityReturnedFaceDown { .. }
                ))
                .count(),
            1
        );
        if drew {
            let draw = events
                .iter()
                .position(|event| matches!(event, ClientEvent::Drew { player: 0, n: 1 }))
                .unwrap();
            assert!(reveal < draw && draw < returned);
        } else {
            assert!(
                !events
                    .iter()
                    .any(|event| matches!(event, ClientEvent::Drew { .. }))
            );
        }
        assert!(!events.iter().any(|event| matches!(
            event,
            ClientEvent::SecurityChecked { .. }
                | ClientEvent::SecurityRevealedAll { .. }
                | ClientEvent::Revealed { .. }
                | ClientEvent::SecurityCardFlippedFaceUp { .. }
                | ClientEvent::SecurityCardFlippedFaceDown { .. }
                | ClientEvent::SecurityShuffled { .. }
        )));
        for seat in 0..2 {
            let projected: Vec<_> = engine
                .completed_steps()
                .iter()
                .flat_map(|step| step.events.project(crate::EventViewer::Seat(seat)))
                .collect();
            assert!(projected.iter().any(|event| matches!(event,
                ClientEvent::SecurityCardPubliclyRevealed { player: 1, card, controller: 0, effect_ref: Some(effect_ref), .. }
                if card.card.as_deref() == Some(target) && *effect_ref == expected)));
            assert!(projected.iter().any(|event| matches!(event,
                ClientEvent::RevealedSecurityReturnedFaceDown { player: 1, card, controller: 0, effect_ref: Some(effect_ref), .. }
                if card.card.as_deref() == Some(target) && *effect_ref == expected)));
        }
    }

    #[test]
    fn printed_card_is_complete_and_draw_is_not_a_keyword_or_save_text() {
        let registry = crate::card_registry();
        assert_eq!(registry.get(CARD.number).unwrap().number, CARD.number);
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.colors, &[Color::Black]);
        assert_eq!(CARD.level, CardNumber::new(3));
        assert_eq!(CARD.dp, CardNumber::new(2000));
        assert_eq!(CARD.play_cost, CardNumber::new(3));
        assert_eq!(CARD.form.as_trait(), Form::Rookie.as_trait());
        assert_eq!(CARD.attribute.as_trait(), Attribute::Virus.as_trait());
        assert_eq!(CARD.traits, &[TypeTrait::CYBORG]);
        assert!(!CARD.prints_save);
        assert!(CARD.properties.is_empty());
        assert!(CARD.persistent.is_empty());
        assert_eq!(CARD.effects.len(), 1);
        assert_eq!(CARD.effects[0].when, When::OnPlay);
        assert_eq!(CARD.effect_texts.len(), 1);
        assert_eq!(CARD.effect_texts[0].id, "on-play-1");
        assert_eq!(CARD.effect_texts[0].registrations, &[0]);
    }

    #[test]
    fn on_play_draws_only_for_the_actual_top_printed_digimon_card() {
        let registry = crate::card_registry();
        for (top, draw) in [
            ("ST1-03", true),
            ("BT1-087", false),
            ("ST1-14", false),
            ("BT25-104", true),
        ] {
            let mut game = game();
            game.players[1].security = vec!["BT1-085".into(), "ST1-03".into(), top.into()];
            let mut engine = Engine::new(game, &registry);
            let before = security_cids(&engine, 1);
            assert!(before.iter().all(|cid| !cid.is_null()));
            play(&mut engine, &registry);
            assert_eq!(engine.committed().memory, 7);
            assert_eq!(engine.committed().players[0].hand.len(), usize::from(draw));
            assert_eq!(
                engine.committed().players[0].deck.len(),
                8 - usize::from(draw)
            );
            assert_eq!(engine.committed().players[0].battle.len(), 1);
            assert_eq!(
                engine.committed().players[0].battle[0].stack(),
                &[CARD.number]
            );
            assert_eq!(security_cids(&engine, 1), before);
            assert_eq!(
                engine.committed().players[1]
                    .security
                    .iter()
                    .map(|slot| slot.card.number().as_str())
                    .collect::<Vec<_>>(),
                ["BT1-085", "ST1-03", top]
            );
            assert!(
                engine.committed().players[1]
                    .security
                    .iter()
                    .all(|slot| !slot.faceup)
            );
            assert_public_route(&engine, top, draw);
            for seat in 0..2 {
                let view = crate::player_view(engine.committed(), seat, &registry).unwrap();
                assert_eq!(view.players[1].security_count, 3);
                assert!(view.players[1].security_faceup.is_empty());
                assert!(view.players[1].security_full.is_none());
            }
            assert_completed_restore(&engine, &registry);
        }
    }

    #[test]
    fn empty_opponent_security_has_no_receipt_draw_or_flip() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[1].security.clear();
        let mut engine = Engine::new(game, &registry);
        play(&mut engine, &registry);
        assert_eq!(engine.committed().memory, 7);
        assert_eq!(engine.committed().players[0].hand.len(), 0);
        assert_eq!(engine.committed().players[0].deck.len(), 8);
        assert!(engine.committed().players[1].security.is_empty());
        assert!(!engine.events().iter().any(|event| matches!(
            event,
            ClientEvent::SecurityCardPubliclyRevealed { .. }
                | ClientEvent::RevealedSecurityReturnedFaceDown { .. }
                | ClientEvent::Drew { .. }
                | ClientEvent::SecurityChecked { .. }
                | ClientEvent::SecurityCardFlippedFaceDown { .. }
        )));
        assert_completed_restore(&engine, &registry);
    }

    #[test]
    fn empty_effect_draw_deck_still_returns_the_public_card_without_game_over() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].deck.clear();
        game.players[1].security = vec![SecCard::up("ST1-03".into())];
        let mut engine = Engine::new(game, &registry);
        let before = security_cids(&engine, 1);
        play(&mut engine, &registry);
        assert_eq!(engine.committed().result, None);
        assert!(engine.committed().players[0].deck.is_empty());
        assert!(engine.committed().players[0].hand.is_empty());
        assert_eq!(engine.committed().players[1].security.len(), 1);
        assert!(!engine.committed().players[1].security[0].faceup);
        assert_eq!(security_cids(&engine, 1), before);
        assert_public_route(&engine, "ST1-03", false);
        assert_completed_restore(&engine, &registry);
    }

    #[test]
    fn original_face_up_top_is_covered_and_another_face_up_card_below_stays_live() {
        let registry = crate::card_registry();
        for top_face_up in [false, true] {
            let mut game = game();
            game.players[1].security = vec![
                SecCard::up("BT23-042".into()),
                SecCard {
                    card: "BT23-038".into(),
                    faceup: top_face_up,
                },
            ];
            game.players[1].battle = vec![Instance::new(1, vec!["BT23-038".into()])];
            let mut engine = Engine::new(game, &registry);
            let before = security_cids(&engine, 1);
            assert_eq!(
                crate::effective_dp(engine.committed(), &registry, 1),
                2000 + i32::from(top_face_up) * 1000
            );
            play(&mut engine, &registry);
            assert_eq!(security_cids(&engine, 1), before);
            assert!(engine.committed().players[1].security[0].faceup);
            assert!(!engine.committed().players[1].security[1].faceup);
            assert_eq!(crate::effective_dp(engine.committed(), &registry, 1), 2000);
            assert_public_route(&engine, "BT23-038", true);
            for seat in 0..2 {
                let view = crate::player_view(engine.committed(), seat, &registry).unwrap();
                assert_eq!(view.players[1].security_count, 2);
                assert_eq!(
                    view.players[1].security_faceup,
                    [crate::SecurityFaceUp {
                        from_top: 1,
                        card: "BT23-042".into()
                    }]
                );
                assert!(view.players[1].security_full.is_none());
            }
            assert_completed_restore(&engine, &registry);
        }
    }

    #[test]
    fn identical_card_numbers_keep_distinct_physical_copies_and_original_order() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[1].security = vec![SecCard::up("ST1-03".into()), SecCard::up("ST1-03".into())];
        let mut engine = Engine::new(game, &registry);
        let before = security_cids(&engine, 1);
        assert_ne!(before[0], before[1]);
        play(&mut engine, &registry);
        assert_eq!(security_cids(&engine, 1), before);
        assert!(engine.committed().players[1].security[0].faceup);
        assert!(!engine.committed().players[1].security[1].faceup);
        assert_public_route(&engine, "ST1-03", true);
        assert_completed_restore(&engine, &registry);
    }

    #[test]
    fn normal_black_level_two_digivolution_costs_zero_and_does_not_fire_on_play() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].breeding = vec![Instance::new(1, vec!["ST5-01".into()])];
        let mut engine = Engine::new(game, &registry);
        let before = security_cids(&engine, 1);
        let step = act(
            &mut engine,
            &registry,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().memory, 10);
        assert_eq!(
            engine.committed().players[0].breeding[0].stack(),
            &["ST5-01", CARD.number]
        );
        assert_eq!(engine.committed().players[0].hand.len(), 1);
        assert_eq!(engine.committed().players[0].deck.len(), 7);
        assert_eq!(security_cids(&engine, 1), before);
        assert!(!engine.events().iter().any(|event| matches!(
            event,
            ClientEvent::SecurityCardPubliclyRevealed { .. }
                | ClientEvent::RevealedSecurityReturnedFaceDown { .. }
        )));
        assert_completed_restore(&engine, &registry);
    }
}
