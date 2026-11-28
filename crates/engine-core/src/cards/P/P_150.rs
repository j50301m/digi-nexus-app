//! P-150 Exermon / エキサモン — digimon; colors: green.
//! Lv: 4; DP: 4000; play/use: 4; form: Champion; attribute: Data.
//! Traits: 昆虫型.
//! 進化条件1: 緑 Lv.3から2.
//! [特殊進化] 〔進化〕「パルスモン」:コスト2
//! [効果] 【進化時】自分のセキュリティが3枚以上なら、相手のデジモン/テイマー1体をレストさせる。自分のセキュリティが3枚以下なら、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。
//! [進化元効果] 【お互いのターン】[ターンに1回]このデジモンがレストしたとき、このデジモンのDP以下の相手のデジモン1体をレストさせる。
//! Q&A: Q4265.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_150::*;

fn opposing(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}
fn lock(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) > 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(ops_or_nothing(
        ctx.pick_from_iids_prompt(opposing(ctx), 1, 1, &LOCK_PROMPT)?
            .into_iter()
            .map(|iid| Op::Restrict {
                iid,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            })
            .collect(),
    ))
}
fn evolve(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) >= 3 {
        let ops = ctx
            .pick_from_iids_prompt(opposing(ctx), 1, 1, &SUSPEND_PROMPT)?
            .into_iter()
            .map(|iid| Op::Suspend { iid })
            .collect::<Vec<_>>();
        if !ops.is_empty() {
            return Ok(Outcome::then_sequence(ops, |ctx, _| lock(ctx)));
        }
    }
    lock(ctx)
}
fn self_suspended(ctx: &Ctx) -> bool {
    matches!(&ctx.event,Event::Suspended {members} if members.iter().any(|m|Some(&m.iid)==ctx.self_iid.as_ref()))
}
fn suspend_lower(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.as_ref() else {
        return Ok(Outcome::Nothing);
    };
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_dp(ctx.dp(me)),
            false,
            &LOWER_PROMPT,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
            None => Outcome::Nothing,
        },
    )
}
pub static CARD: CardDef = CardDef {
    number: "P-150",
    name: "エキサモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Champion,
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::INSECTOID],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("パルスモン"),
            cost: 2,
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
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you have 3 or more security cards, suspend 1 of your opponent's Digimon or Tamers. If you have 3 or fewer security cards, 1 of your opponent's Digimon or Tamers can't unsuspend until the end of your opponent's turn.",
                "【進化時】自分のセキュリティが3枚以上なら、相手のデジモン/テイマー1体をレストさせる。自分のセキュリティが3枚以下なら、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【進化時】若我方安全區卡片有3張以上，使對方1隻數碼寶貝/馴獸師休息。若我方安全區卡片在3張以下，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【进化时】若我方持有3张或更多的安防卡牌，则将对方的1只数码宝贝/驯兽师转换为休息状态。若我方持有的安防卡牌不多于3张，则直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon is suspended, suspend 1 of your opponent's Digimon with DP less than or equal to this Digimon's DP.",
                "【お互いのターン】[ターンに1回]このデジモンがレストしたとき、このデジモンのDP以下の相手のデジモン1体をレストさせる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，使對方1隻DP值低於等於此數碼寶貝的數碼寶貝休息。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，将对方1只DP不高于此数码宝贝DP的数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| evolve(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(self_suspended)),
                run: |ctx| suspend_lower(ctx),
            },
        ),
    ],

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
    fn exactly_three_security_runs_both_branches_with_independently_chosen_tamer_and_digimon() {
        let registry = registry();
        for cards in [2, 3, 4] {
            let mut game = board();
            game.players[0].security = vec![SecCard::down("ST1-03".into()); cards];
            game.players[0]
                .battle
                .push(instance(1, &["BT6-033"], false));
            game.players[0].hand = vec!["P-150".into()];
            game.players[1].battle = vec![
                instance(10, &["BT1-085"], false),
                instance(11, &["ST1-03"], false),
            ];
            let mut engine = Engine::new(game, &registry);
            let mut answers = vec![];
            if cards >= 3 {
                answers.push(Answer::Iids(vec![10]));
            }
            if cards <= 3 {
                answers.push(Answer::Iids(vec![11]));
            }
            scripted(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                &answers,
            );
            assert_eq!(
                engine.committed().players[1].battle[0].suspended,
                cards >= 3
            );
            assert_eq!(
                crate::restriction_active(
                    engine.committed(),
                    &registry,
                    11,
                    Restriction::Unsuspend
                ),
                cards <= 3
            );
            assert_eq!(engine.committed().memory, 8);
        }
    }
    #[test]
    fn inherited_self_suspend_uses_current_host_dp_and_ignores_higher_dp_opponents() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["P-150", "ST4-11"], false));
        game.players[1].battle = vec![
            instance(10, &["ST1-03"], false),
            instance(11, &["ST1-11"], false),
        ];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        assert!(engine.committed().players[1].battle[0].suspended);
        assert!(!engine.committed().players[1].battle[1].suspended);
        let mut game = board();
        game.players[0].battle.push(instance(1, &["P-150"], false));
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
            &[],
        );
        assert!(
            !engine.committed().players[1].battle[0].suspended,
            "this is an inherited box, not a printed top trigger"
        );
    }
    #[test]
    fn inherited_once_per_turn_is_retained_after_a_real_unsuspend_and_second_attack() {
        let registry = registry();
        let mut game = board();
        game.players[0].battle = vec![
            instance(1, &["P-150", "ST4-11"], false),
            instance(2, &["BT1-085"], false),
        ];
        game.players[0].hand = vec!["BT1-095".into()];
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
            &[Answer::Iids(vec![10])],
        );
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
        assert_eq!(engine.committed().players[1].security.len(), 4);
        assert!(engine.committed().players[1].battle[0].suspended);
    }
}
