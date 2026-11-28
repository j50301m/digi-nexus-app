//! P-155 Pawn Device / ポーン・デヴァイス — option; colors: red.
//! Lv: None; DP: None; play/use: 2; form: None; attribute: None.
//! Traits: デヴァイス.
//! [効果] 自分の「ポーン・デヴァイス」がバトルエリアにない間、このカードは色条件を無視できる。
//! [効果] 【メイン】≪1ドロー≫。その後、このカードをバトルエリアに置く。
//! [効果] 【メイン】≪ディレイ≫（置いた次のターン以降にこのカードを破棄することで、効果を発揮する）
//! [効果] ・バトルエリアの赤以外の自分のオプションカード1枚を破棄することで、メモリー+1。
//! [セキュリティ効果] 【セキュリティ】DP11000以下の相手のデジモン1体を消滅させる。その後、このカードを手札に加える。
//! Q&A: Q4269.

use crate::card_query::catalog::p_155 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_155::*;

fn waiver(pctx: &PersistentCtx) -> bool {
    !controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        d.matches_name(&query::PAWN)
    })
}
fn main(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}
static DELAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY_PROMPT),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_PROMPT),
        payment: CostPlan::One(CostPart::TrashBattleOptions {
            count: 1,
            candidates: |ctx| {
                ctx.game
                    .battle(ctx.controller)
                    .filter(|i| {
                        ctx.game.is_battle_option(ctx.registry, &i.iid())
                            && top_card_def(ctx.game, ctx.registry, i.iid())
                                .is_some_and(|d| !d.has_color(Color::Red))
                    })
                    .map(|i| i.iid())
                    .collect()
            },
            prompt: &CARD_PROMPT,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
});
fn security(ctx: &Ctx) -> RunResult {
    let mut ops = ctx
        .pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(11000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PROMPT,
        )?
        .into_iter()
        .map(|iid| Op::Delete { iid })
        .collect::<Vec<_>>();
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}
pub static CARD: CardDef = CardDef {
    number: "P-155",
    name: "ポーン・デヴァイス",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    traits: &[TypeTrait::DEVICE],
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
                "[Main] ＜Draw 1＞. Then, place this card in the battle area.",
                "【メイン】≪1ドロー≫。その後、このカードをバトルエリアに置く。",
                "【主要】《1抽》。之後，將這張卡片放置在戰鬥區。",
                "【主要】《抽1张卡》。此后，将此卡牌置于战斗区。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-delay",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞ (By trashing this card after the placing turn, activate the effect.)・By trashing 1 of your non-red Option cards in the battle area, gain 1 memory.",
                "【メイン】≪ディレイ≫（置いた次のターン以降にこのカードを破棄することで、効果を発揮する）・バトルエリアの赤以外の自分のオプションカード1枚を破棄することで、メモリー+1。",
                "【主要】《延遲》（在放置後的下一個回合之後廢除此張卡片，即可發揮效果）・廢除我方1張戰鬥區紅色以外的行動卡，記憶體+1。",
                "【主要】《延迟》（在放置的下个回合或之后，可丢弃此卡牌，并发动效果）\n·可丢弃我方战斗区中1张红色以外的选项卡牌，并使内存值+1。",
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
                "[Security] Delete 1 of your opponent's Digimon with 11000 DP or less. Then, add this card to the hand.",
                "【セキュリティ】DP11000以下の相手のデジモン1体を消滅させる。その後、このカードを手札に加える。",
                "【安全區】消滅對方1隻DP值11000以下的數碼寶貝。之後，將這張卡片加入手牌。",
                "【安防】消灭对方1只DP不高于11000的数码宝贝。此后，将此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main(ctx),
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
                run: |ctx| security(ctx),
            },
        ),
    ],
    color_waiver: Some(waiver),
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
    fn no_pawn_waives_red_draws_then_places_and_duplicate_pawn_removes_the_waiver() {
        let registry = registry();
        let mut game = board();
        game.players[0].hand = vec!["P-155".into(), "P-155".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(engine.committed().memory, 8);
        assert_eq!(engine.committed().players[0].hand.len(), 2);
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("P-155")
        );
        assert!(
            !crate::legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&Action::ActivateMain { iid: 100 }),
            "Delay cannot activate in its placing turn"
        );
    }
    #[test]
    fn delay_pays_both_options_then_gains_memory_and_the_trashed_rook_triggers_its_own_box() {
        let registry = registry();
        let mut game = board();
        game.memory = 5;
        let mut pawn = instance(1, &["P-155"], false).with_effect_placement();
        pawn.entered_turn = 1;
        game.players[0].battle = vec![
            pawn,
            instance(2, &["P-159"], false).with_effect_placement(),
            instance(3, &["ST5-02"], false),
        ];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::ActivateMain { iid: 1 },
            &[
                Answer::Bool(true),
                Answer::Iids(vec![2]),
                Answer::Iids(vec![3]),
            ],
        );
        assert_eq!(engine.committed().memory, 6);
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == "P-155")
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == "P-159")
        );
        assert_eq!(crate::effective_dp(engine.committed(), &registry, 3), 6000);
        assert!(crate::has_keyword(
            engine.committed(),
            &registry,
            3,
            Property::Reboot
        ));
        assert!(crate::has_keyword(
            engine.committed(),
            &registry,
            3,
            Property::Blocker
        ));
    }
    #[test]
    fn security_deletes_then_returns_even_without_a_target_and_delay_cannot_pay_with_red() {
        let registry = registry();
        let mut game = board();
        game.turn = 1;
        game.memory = -10;
        game.players[0].security.push(SecCard::down("P-155".into()));
        game.players[1]
            .battle
            .push(instance(10, &["ST1-03"], false));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        assert!(engine.committed().players[1].battle.is_empty());
        assert_eq!(engine.committed().players[0].hand, vec!["P-155"]);
        let mut game = board();
        game.memory = 5;
        let mut pawn = instance(1, &["P-155"], false).with_effect_placement();
        pawn.entered_turn = 1;
        game.players[0].battle = vec![pawn, instance(2, &["P-103"], false).with_effect_placement()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::ActivateMain { iid: 1 },
            &[Answer::Bool(true)],
        );
        assert_eq!(engine.committed().memory, 5);
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("P-103")
        );
    }
    #[test]
    fn security_return_is_independent_when_a_twelve_thousand_dp_attacker_is_outside_the_limit() {
        let registry = registry();
        let mut game = board();
        game.turn = 1;
        game.memory = -10;
        game.players[0].security.push(SecCard::down("P-155".into()));
        game.players[1]
            .battle
            .push(instance(10, &["ST1-11"], false));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert_eq!(engine.committed().players[0].hand, vec!["P-155"]);
        assert_eq!(engine.committed().players[1].battle[0].iid, 10);
    }
}
