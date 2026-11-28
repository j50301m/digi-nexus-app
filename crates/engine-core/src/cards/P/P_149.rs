//! P-149 Minomon / ミノモン — digi-egg; colors: purple.
//! Lv: 2; DP: None; play/use: None; form: In-Training; attribute: None.
//! Traits: 幼虫型.
//! [進化元効果] 【アタック時】[ターンに1回]このデジモンが多色なら、自分の手札1枚を破棄することで、Lv.3の相手のデジモン1体を消滅させる。

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_149::*;

fn multicolored(ctx: &Ctx) -> bool {
    ctx.self_iid
        .as_ref()
        .is_some_and(|iid| ctx.game.effective_colors(ctx.registry, iid).len() > 1)
}
static ATTACK: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_PROMPT),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &HAND_PROMPT,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(
            match ctx.pick_digimon_prompt(
                Filter::opponent_digimon().min_level(3).max_level(3),
                false,
                &DELETE_PROMPT,
            )? {
                Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
                None => Outcome::Nothing,
            },
        )
    }),
});
pub static CARD: CardDef = CardDef {
    number: "P-149",
    name: "ミノモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[TypeTrait::LARVA],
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
            "[When Attacking] [Once Per Turn] If this Digimon is multicolored, by trashing 1 card in your hand, delete 1 of your opponent's level 3 Digimon.",
            "【アタック時】[ターンに1回]このデジモンが多色なら、自分の手札1枚を破棄することで、Lv.3の相手のデジモン1体を消滅させる。",
            "【攻擊時】［每回合1次］若此數碼寶貝有多種顏色，廢除我方手牌1張，並消滅對方1隻Lv.3的數碼寶貝。",
            "【攻击时】[每回合1次]若此数码宝贝为多色，则可丢弃我方的1张手牌，并消灭对方1只Lv.3的数码宝贝。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtActivation(multicolored)),
            stages: &ATTACK,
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
    fn multicolored_attack_pays_one_real_hand_card_then_deletes_only_level_three() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["P-149", "ST10-04"], false));
        game.players[0].hand = vec!["ST2-03".into()];
        game.players[1]
            .battle
            .push(instance(10, &["ST1-03"], false));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Indices(vec![0]), Answer::Iids(vec![10])],
        );
        assert!(engine.committed().players[1].battle.is_empty());
        assert_eq!(engine.committed().players[0].trash, vec!["ST2-03"]);
        assert_eq!(engine.committed().players[0].hand.len(), 0);
        assert_eq!(engine.committed().memory, 10);
    }
    #[test]
    fn mono_color_empty_hand_and_decline_do_not_delete() {
        let registry = registry();
        for mode in 0..3 {
            let mut game = board();
            game.players[0].battle.push(instance(
                1,
                if mode == 0 {
                    &["P-149", "ST1-03"]
                } else {
                    &["P-149", "ST10-04"]
                },
                false,
            ));
            if mode != 1 {
                game.players[0].hand = vec!["ST2-03".into()];
            }
            game.players[1]
                .battle
                .push(instance(10, &["ST1-03"], false));
            let mut engine = Engine::new(game, &registry);
            let answers = if mode == 2 {
                vec![Answer::Optional(None)]
            } else {
                vec![]
            };
            scripted(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
                &answers,
            );
            assert_eq!(engine.committed().players[1].battle.len(), 1);
            assert!(
                !engine.committed().players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == "ST2-03")
            );
        }
    }
}
