//! P-157 Monimon / モニモン — digi-egg; colors: black.
//! Lv: 2; DP: None; play/use: None; form: In-Training; attribute: None.
//! Traits: ブラウン型/トワイライト/クロスハート.
//! [進化元効果] 【消滅時】黒の自分のテイマーがいるなら、≪1ドロー≫。

use crate::cards::prelude::*;

fn black_tamer(ctx: &Ctx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.is_tamer() && d.has_color(Color::Black)
    })
}
fn draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-157",
    name: "モニモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[TypeTrait::CRT, TypeTrait::TWILIGHT, TypeTrait::XROS_HEART],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If you have a black Tamer, ＜Draw 1＞.",
            "【消滅時】黒の自分のテイマーがいるなら、≪1ドロー≫。",
            "【消滅時】若場上存在我方黑色馴獸師，《1抽》。",
            "【消灭时】若我方的场上存在黑色驯兽师，则《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(black_tamer)),
            run: |ctx| draw(ctx),
        },
    )],

    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input, instance};
    fn registry() -> Registry {
        Registry::new(crate::cards::all_cards())
    }
    fn board() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec!["ST1-03".into(); 20];
            player.security = vec![SecCard::down("ST1-03".into()); 6];
        }
        game
    }
    fn scripted<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        action: Action,
        answers: &[Answer],
    ) {
        let mut step = input(engine, registry, Ok(action));
        let mut cursor = 0;
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine
                .decision()
                .expect("real public pause")
                .kind
                .selection_kind()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                _ => {
                    let result = answers
                        .get(cursor)
                        .unwrap_or_else(|| {
                            panic!("missing scenario answer at {:?}", engine.decision())
                        })
                        .clone();
                    cursor += 1;
                    result
                }
            };
            step = answer(engine, registry, raw);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(
            cursor,
            answers.len(),
            "every declared answer reached a public pause"
        );
    }
    #[test]
    fn deletion_draw_uses_the_controllers_black_tamer_and_not_an_opposing_tamer() {
        let registry = registry();
        for owner in [0, 1] {
            let mut game = board();
            game.players[0]
                .battle
                .push(instance(1, &["P-157", "ST1-03"], false));
            game.players[owner]
                .battle
                .push(instance(2, &["BT2-089"], false));
            game.players[1].battle.push(instance(10, &["ST1-11"], true));
            let mut engine = Engine::new(game, &registry);
            scripted(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(10),
                },
                &[],
            );
            assert!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .all(|i| i.iid != 1)
            );
            assert_eq!(
                engine.committed().players[0].hand.len(),
                usize::from(owner == 0)
            );
            assert_eq!(
                engine.committed().players[0].deck.len(),
                20 - usize::from(owner == 0)
            );
        }
    }
    #[test]
    fn a_red_tamer_does_not_meet_the_black_condition() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["P-157", "ST1-03"], false));
        game.players[0]
            .battle
            .push(instance(2, &["BT1-085"], false));
        game.players[1].battle.push(instance(10, &["ST1-11"], true));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        assert_eq!(engine.committed().players[0].deck.len(), 20);
        assert!(engine.committed().players[0].hand.is_empty());
    }
}
