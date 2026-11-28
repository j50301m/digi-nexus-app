//! P-148 Wanyamon / ワニャモン — digi-egg; colors: blue.
//! Lv: 2; DP: None; play/use: None; form: In-Training; attribute: None.
//! Traits: レッサー型/NSp.
//! [進化元効果] 【アタック時】[ターンに1回]このデジモンが特徴に「NSp」を持つなら、≪1ドロー≫。

use crate::card_query::catalog::p_148 as query;
use crate::cards::prelude::*;

fn draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}
fn nsp(ctx: &Ctx) -> bool {
    ctx.self_iid
        .as_ref()
        .and_then(|iid| top_card_def(ctx.game, ctx.registry, iid))
        .is_some_and(|d| d.matches_trait(&query::NSP))
}
pub static CARD: CardDef = CardDef {
    number: "P-148",
    name: "ワニャモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[TypeTrait::LESSER, TypeTrait::NSP],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] If this Digimon has the [NSp] trait, ＜Draw 1＞.",
            "【アタック時】[ターンに1回]このデジモンが特徴に「NSp」を持つなら、≪1ドロー≫。",
            "【攻擊時】［每回合1次］若此數碼寶貝擁有「NSp」特徵，《1抽》。",
            "【攻击时】[每回合1次]若此数码宝贝拥有“NSp”特征，则《抽1张卡》",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtActivation(nsp)),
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
    fn only_a_battle_area_nsp_carrier_draws_and_each_copy_has_one_use() {
        let registry = registry();
        for nsp in [false, true] {
            let mut game = board();
            game.players[0].battle.push(instance(
                1,
                if nsp {
                    &["P-148", "EX8-042"]
                } else {
                    &["P-148", "ST1-03"]
                },
                false,
            ));
            let mut engine = Engine::new(game, &registry);
            scripted(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
                &[],
            );
            assert_eq!(engine.committed().players[0].hand.len(), usize::from(nsp));
            assert_eq!(
                engine.committed().players[0].deck.len(),
                20 - usize::from(nsp)
            );
        }
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["P-148", "P-148", "EX8-042"], false));
        game.players[0]
            .battle
            .push(instance(2, &["BT1-085"], false));
        game.players[0].hand = vec!["BT1-095".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert_eq!(engine.committed().players[0].hand.len(), 3);
        scripted(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![1])],
        );
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert_eq!(
            engine.committed().players[0].deck.len(),
            18,
            "both physical inherited boxes have already activated"
        );
    }
    #[test]
    fn hatch_has_no_draw_and_an_egg_has_no_security_effect() {
        let registry = registry();
        let mut game = board();
        game.phase = Phase::Breeding;
        game.players[0].egg_deck = vec!["P-148".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::AdvancePhase,
            &[Answer::Number(1)],
        );
        assert!(engine.committed().players[0].hand.is_empty());
        assert_eq!(
            engine.committed().players[0].breeding[0].stack(),
            vec!["P-148"]
        );
    }
}
