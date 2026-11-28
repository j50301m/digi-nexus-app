//! LM-018 Gyuukimon（ギュウキモン） — Digimon / Purple / Lv.5 / DP 7000 / play cost 7.
//! Digivolve: Purple Lv.4 for 3. Ultimate / Virus / Dark Animal.
//! [On Play] Delete 1 level 4 or lower Digimon. If you did, you may play 1 [Gyuukimon]
//! Token without paying the cost. (Digimon/Cost 7/Lv. 5/Purple/Ultimate/Virus/Dark Animal/3000 DP)
//! Inherited: (none). Security: (none).

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_018::{DELETE, PLAY_TOKEN};

fn delete_then_play_token(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::any_digimon().max_level(4), false, &DELETE)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete {
            iid: target.clone(),
        }],
        move |ctx, applied| {
            if !applied.deleted(target) || !ctx.pick_yesno_prompt(&PLAY_TOKEN)? {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::CreateToken {
                player: ctx.controller,
                token: "LM-GyuukimonToken".into(),
                count: 1,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "LM-018",
    name: "ギュウキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::DARK_ANIMAL],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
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
            "[On Play] Delete 1 level 4 or lower Digimon. If you did, you may play 1 [Gyuukimon] Token without paying the cost. (Digimon/Cost 7/Lv. 5/Purple/Ultimate/Virus/Dark Animal/3000 DP)",
            "【登場時】Lv.4以下のデジモン1体を消滅させる。そうしたなら、「ギュウキモン」（デジモン・7コスト・Lv.5・紫・完全体・ウィルス種・魔獣型・DP3000）のトークン1体をコストを支払わずに登場できる。",
            "【登場時】消滅1隻Lv.4以下的數碼寶貝。若有進行此動作，使1隻「牛鬼獸」（數碼寶貝・7消耗值・Lv.5・紫・完全體・病毒種・魔獸型・DP3000）的指示物不需耗費消耗值即可登場。",
            "【登场时】消灭1只等级不高于Lv.4的数码宝贝。若那样做的话，则可以不支付费用登场1张“牛鬼兽”（数码宝贝·费用7·Lv.5·紫色·完全体·病毒种·魔兽型·DP3000）的替代卡。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_then_play_token(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_lm_gyuukimontoken::CARD as TOKEN;

    static LOW: CardDef = CardDef {
        number: "T-LM18-LOW",
        name: "Level four",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    static NO_LEVEL: CardDef = CardDef {
        number: "T-LM18-NO-LEVEL",
        name: "No level",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-LM18-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        ..CardDef::EMPTY
    };
    static IMMUNE: CardDef = CardDef {
        number: "T-LM18-IMMUNE",
        name: "Immune level four",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
            },
        }],
        ..CardDef::EMPTY
    };
    static WARD: CardDef = CardDef {
        number: "T-LM18-WARD",
        name: "Prevent deletion",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        effects: &[Effect::new(
            When::WouldBeDeleted,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Event::WouldBeDeleted { ref iid, .. } = ctx.event else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(if ctx.self_iid.as_ref() == Some(iid) {
                        Outcome::replace(Replace::PreventLeave)
                    } else {
                        Outcome::Nothing
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static CLEAR: CardDef = CardDef {
        number: "T-LM18-CLEAR",
        name: "Delete level five",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(
                    Simultaneous::Delete {
                        targets: ctx.all_digimons(Filter::any_digimon().min_level(5).max_level(5)),
                    }
                    .into_ops(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &TOKEN, &LOW, &NO_LEVEL, &TAMER, &IMMUNE, &WARD, &CLEAR,
        ])
    }

    fn game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 10;
        game.ensure_next_iid(100);
        game.players[0].hand = vec![CARD.number.into()];
        for player in &mut game.players {
            player.deck = vec![LOW.number.into(); 5];
            player.security = vec![LOW.number.into(); 5];
        }
        game
    }

    fn resume_saved<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        answer: Answer,
    ) -> Result<StepResult, String> {
        let saved = serde_json::to_vec(&engine.snapshot()).map_err(|e| e.to_string())?;
        *engine = Engine::restore(
            serde_json::from_slice(&saved).map_err(|e| e.to_string())?,
            registry,
        );
        Ok(engine.answer_choice(answer))
    }

    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        target: crate::Iid,
        accept_token: bool,
    ) -> Result<usize, String> {
        let mut token_questions = 0;
        for _ in 0..12 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return Ok(token_questions);
            }
            let decision = engine.decision().ok_or("missing decision")?;
            let answer = match decision.kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    assert!(options.contains(&target));
                    assert_eq!((*min, *max), (1, 1));
                    Answer::Iids(vec![target])
                }
                DecisionKind::YesNo => {
                    token_questions += 1;
                    Answer::Bool(accept_token)
                }
                other => return Err(format!("unexpected decision: {other:?}")),
            };
            step = resume_saved(engine, registry, answer)?;
        }
        Err("decision loop did not finish".into())
    }

    #[test]
    fn deletes_either_players_digimon_and_plays_one_free_token() -> Result<(), String> {
        let registry = registry();
        for owner in [0, 1] {
            let mut game = game();
            game.players[owner]
                .battle
                .push(Instance::new(1, vec![LOW.number.into()]));
            let mut engine = Engine::new(game, &registry);
            let step = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
            assert_eq!(finish(&mut engine, &registry, step, 1, true)?, 1);
            let game = engine.committed();
            assert!(!game.players[owner].battle.iter().any(|i| i.iid == 1));
            assert_eq!(game.players[owner].trash, [LOW.number]);
            assert_eq!(game.memory, 3);
            let tokens: Vec<_> = game.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().is_some_and(|card| card == TOKEN.number))
                .collect();
            assert_eq!(tokens.len(), 1);
            assert!(game.players[1].battle.is_empty());
            assert_eq!(game.players[0].battle.len(), 2);
            let token = tokens.first().ok_or("token absent")?;
            assert_eq!(crate::effective_dp(game, &registry, token.iid), 3000);
            assert!(!token.suspended);
            assert!(!crate::legal_actions(game, &registry).map_err(|e| format!("{e:?}"))?
                .iter().any(|action| matches!(action, Action::Attack { attacker, .. } if *attacker == token.iid)));
            let before = serde_json::to_value(game).map_err(|e| e.to_string())?;
            let token_iid = token.iid;
            assert_eq!(
                engine.act(Action::Attack {
                    attacker: token_iid,
                    target: crate::AttackTargetData::Player,
                }),
                StepResult::Idle
            );
            assert_eq!(
                serde_json::to_value(engine.committed()).map_err(|e| e.to_string())?,
                before
            );
        }
        Ok(())
    }

    #[test]
    fn mandatory_target_window_includes_both_sides_and_rejects_empty_selection()
    -> Result<(), String> {
        let registry = registry();
        let mut game = game();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![LOW.number.into()]));
        game.players[1]
            .battle
            .push(Instance::new(2, vec![LOW.number.into()]));
        game.players[1]
            .battle
            .push(Instance::new(3, vec![TOKEN.number.into()]));
        game.players[1]
            .battle
            .push(Instance::new(4, vec![NO_LEVEL.number.into()]));
        game.players[1]
            .battle
            .push(Instance::new(5, vec![TAMER.number.into()]));
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let decision = engine.decision().ok_or("missing target window")?;
        match decision.kind.selection_kind() {
            DecisionKind::ChooseDigimon {
                options, min, max, ..
            } => {
                assert_eq!(options, &[1, 2]);
                assert_eq!((*min, *max), (1, 1));
            }
            other => return Err(format!("unexpected target window: {other:?}")),
        }
        assert_eq!(
            resume_saved(&mut engine, &registry, Answer::Iids(vec![]))?,
            StepResult::AwaitDecision
        );
        assert_eq!(
            finish(&mut engine, &registry, StepResult::AwaitDecision, 2, false)?,
            1
        );
        assert_eq!(engine.committed().players[1].trash, [LOW.number]);
        Ok(())
    }

    #[test]
    fn no_eligible_target_does_not_offer_a_token() -> Result<(), String> {
        let registry = registry();
        let mut game = game();
        game.players[1]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        game.players[1]
            .battle
            .push(Instance::new(2, vec![NO_LEVEL.number.into()]));
        game.players[1]
            .battle
            .push(Instance::new(3, vec![TAMER.number.into()]));
        let mut engine = Engine::new(game, &registry);
        let step = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(finish(&mut engine, &registry, step, 1, true)?, 0);
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert_eq!(engine.committed().players[1].battle.len(), 3);
        Ok(())
    }

    fn protected_deletion_does_not_offer_a_token(card: &'static CardDef) -> Result<(), String> {
        let registry = registry();
        let mut game = game();
        game.players[1]
            .battle
            .push(Instance::new(1, vec![card.number.into()]));
        let mut engine = Engine::new(game, &registry);
        let action = Action::PlayFromHand { player: 0, idx: 0 };
        assert!(
            crate::legal_actions(engine.committed(), &registry)
                .map_err(|e| format!("{e:?}"))?
                .contains(&action)
        );
        let step = engine.act(action);
        assert_eq!(finish(&mut engine, &registry, step, 1, true)?, 0);
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert_eq!(engine.committed().players[1].battle.len(), 1);
        assert!(engine.committed().players[1].trash.is_empty());
        Ok(())
    }

    #[test]
    fn immune_deletion_does_not_offer_a_token() -> Result<(), String> {
        protected_deletion_does_not_offer_a_token(&IMMUNE)
    }

    #[test]
    fn prevented_deletion_does_not_offer_a_token() -> Result<(), String> {
        protected_deletion_does_not_offer_a_token(&WARD)
    }

    #[test]
    fn declining_token_keeps_the_successful_deletion() -> Result<(), String> {
        let registry = registry();
        let mut game = game();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![LOW.number.into()]));
        let mut engine = Engine::new(game, &registry);
        let step = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(finish(&mut engine, &registry, step, 1, false)?, 1);
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert_eq!(engine.committed().players[0].trash, [LOW.number]);
        assert_eq!(engine.committed().memory, 3);
        Ok(())
    }

    #[test]
    fn token_has_printed_stats_and_leaves_the_game_on_deletion() -> Result<(), String> {
        assert!(TOKEN.token);
        assert_eq!(TOKEN.name, CARD.name);
        assert_eq!(TOKEN.colors, [Color::Purple]);
        assert_eq!(TOKEN.level, 5);
        assert_eq!(TOKEN.play_cost, 7);
        assert_eq!(TOKEN.dp, 3000);
        assert_eq!(TOKEN.form.as_trait(), Form::Ultimate.as_trait());
        assert_eq!(TOKEN.attribute.as_trait(), Attribute::Virus.as_trait());
        assert_eq!(TOKEN.traits, [TypeTrait::DARK_ANIMAL]);
        assert!(TOKEN.effects.is_empty());
        assert!(TOKEN.digivolve.is_empty());
        let registry = registry();
        let mut game = game();
        game.players[1]
            .battle
            .push(Instance::new(1, vec![LOW.number.into()]));
        game.players[0].hand.push(CLEAR.number.into());
        let mut engine = Engine::new(game, &registry);
        let step = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(finish(&mut engine, &registry, step, 1, true)?, 1);
        let step = engine.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(finish(&mut engine, &registry, step, 1, true)?, 0);
        let game = engine.committed();
        assert!(game.players[0].battle.is_empty());
        assert!(game.players[0].trash.iter().any(|card| card == CARD.number));
        assert!(!game.players.iter().any(|player| {
            player
                .trash
                .iter()
                .chain(player.hand.iter())
                .chain(player.deck.iter())
                .chain(player.security.iter().map(|card| &card.card))
                .any(|card| card == TOKEN.number)
        }));
        Ok(())
    }

    #[test]
    fn normal_evolution_pays_three_draws_and_does_not_trigger_on_play() -> Result<(), String> {
        let registry = registry();
        let mut game = game();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![LOW.number.into()]));
        game.players[1]
            .battle
            .push(Instance::new(2, vec![LOW.number.into()]));
        let mut engine = Engine::new(game, &registry);
        let step = engine.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(finish(&mut engine, &registry, step, 2, true)?, 0);
        let game = engine.committed();
        assert_eq!(game.memory, 7);
        assert_eq!(game.players[0].hand, [LOW.number]);
        assert_eq!(game.players[0].deck.len(), 4);
        assert_eq!(game.players[0].battle.len(), 1);
        assert_eq!(game.players[1].battle.len(), 1);
        assert_eq!(
            game.players[0]
                .battle
                .first()
                .and_then(Instance::stack_top)
                .map(String::as_str),
            Some(CARD.number)
        );
        Ok(())
    }
}
