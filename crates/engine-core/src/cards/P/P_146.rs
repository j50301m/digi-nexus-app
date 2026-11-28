//! P-146 Reload Plug-In Q / 充填プラグインQ — option; colors: yellow.
//! Lv: None; DP: None; play/use: 3; form: None; attribute: None.
//! Traits: .
//! [効果] 自分のテイマーがいる間、このカードは色条件を無視できる。
//! [効果] 【セキュリティ】ターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える。
//! [効果] 【メイン】このカードを白以外の自分のデジモン1体の進化元の下に置く。
//! [進化元効果] 【お互いのターン】このデジモンがバトルで消滅するとき、このデジモンの進化元から、「充填プラグインQ」1枚をセキュリティの下に置くことで、消滅しない。
//! Q&A: Q4261, Q4262.

use crate::card_query::catalog::p_146 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_146::*;

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| d.is_tamer())
}
fn main(ctx: &Ctx) -> RunResult {
    let candidates = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| !d.has_color(Color::White))
        })
        .collect();
    Ok(ops_or_nothing(
        ctx.pick_from_iids_prompt(candidates, 1, 1, &HOST_PROMPT)?
            .into_iter()
            .map(|host| Op::PlaceThisOptionUnderDigimon { host })
            .collect(),
    ))
}
fn security(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PROMPT)? {
            Some(iid) => Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::SecurityAttack(-1),
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}
static KEEP: EffectStage = EffectStage::If {
    condition: |ctx, _| matches!(&ctx.event,Event::WouldBeDeleted {iid,cause:Cause::Battle,..} if Some(iid)==ctx.self_iid.as_ref()),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP_PROMPT),
        payment: CostPlan::One(CostPart::PlaceDigivolutionOnSecurity {
            count: CostCardCount::Exact(1),
            host: CostPlacementHost::This,
            accept: |d| d.matches_name(&query::RELOAD),
            prompt: &SOURCE_PROMPT,
            bottom: true,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};
pub static CARD: CardDef = CardDef {
    number: "P-146",
    name: "充填プラグインQ",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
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
                "[Main] Place this card as the bottom digivolution card of 1 of your non-white Digimon.",
                "【メイン】このカードを白以外の自分のデジモン1体の進化元の下に置く。",
                "【主要】將這張卡片放置在我方1隻白色以外的數碼寶貝的進化元下面。",
                "【主要】将此卡牌置于我方1只白色以外的数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] 1 of your opponent's Digimon gains ＜S Attack -1＞ for the turn.",
                "【セキュリティ】ターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える。",
                "【安全區】在回合結束前，造成對方1隻數碼寶貝《S攻擊-1》。",
                "【安防】直到回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would be deleted by battle, by placing 1 [Reload Plug-In Q] from its digivolution cards at the bottom of the security stack, prevent that deletion.",
                "【お互いのターン】このデジモンがバトルで消滅するとき、このデジモンの進化元から、「充填プラグインQ」1枚をセキュリティの下に置くことで、消滅しない。",
                "【雙方回合】此數碼寶貝在對戰中即將消滅時，從此數碼寶貝的進化元中，將1張「充填外掛程式Q」放置在安全區下面，即不會消滅。",
                "【双方的回合】当此数码宝贝在战斗中将要被消灭时，可从此数码宝贝进化源中，将1张“补充插件Q”置于安防区最下方，并使此数码宝贝不会被消灭。",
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
        Effect::staged(
            When::WouldBeDeleted,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &KEEP,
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
    fn a_tamer_waives_yellow_and_main_places_this_card_only_under_a_non_white_digimon() {
        let registry = registry();
        let mut game = board();
        game.players[0].battle = vec![
            instance(1, &["ST1-03"], false),
            instance(2, &["BT5-111"], false),
            instance(3, &["BT1-085"], false),
        ];
        game.players[0].hand = vec!["P-146".into()];
        let mut engine = Engine::new(game, &registry);
        let step = input(
            &mut engine,
            &registry,
            Ok(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
        );
        assert_eq!(step, StepResult::AwaitDecision);
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(),DecisionKind::ChooseDigimon {options,..} if options==&vec![1])
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![1])),
            StepResult::Idle
        );
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["P-146", "ST1-03"]
        );
        assert_eq!(engine.committed().memory, 7);
        assert!(engine.committed().players[0].trash.is_empty());
    }
    #[test]
    fn real_digivolution_security_payment_prevents_battle_deletion_and_effect_deletion_does_not() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["P-146", "ST5-02"], false));
        game.players[1].battle.push(instance(10, &["ST1-11"], true));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Indices(vec![0])],
        );
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["ST5-02"]
        );
        assert_eq!(
            engine.committed().players[0].security.first().unwrap().card,
            "P-146"
        );
        assert_eq!(engine.committed().players[0].security.len(), 7);
        let mut game = board();
        game.turn = 1;
        game.memory = -10;
        game.players[0]
            .battle
            .push(instance(1, &["P-146", "ST5-02"], false));
        game.players[1]
            .battle
            .push(instance(10, &["ST1-11"], false));
        game.players[1].hand = vec!["ST1-16".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![1])],
        );
        assert!(engine.committed().players[0].battle.is_empty());
        assert_eq!(engine.committed().players[0].security.len(), 6);
    }
    #[test]
    fn security_minus_one_reduces_the_real_multi_check_attack() {
        let registry = registry();
        let mut game = board();
        game.turn = 1;
        game.memory = -10;
        game.players[0].security.push(SecCard::down("P-146".into()));
        game.players[1]
            .battle
            .push(instance(10, &["ST1-03", "ST1-05", "ST1-11"], false));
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
        assert_eq!(
            engine.committed().players[0].security.len(),
            6,
            "the 2-check Digimon checks only the Plug-In after its Security Attack -1"
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == "P-146")
        );
    }
    #[test]
    fn two_inherited_reload_copies_can_both_pay_in_the_same_battle_deletion_window() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["P-146", "P-146", "ST5-02"], false));
        game.players[1].battle.push(instance(10, &["ST1-11"], true));
        let mut engine = Engine::new(game, &registry);
        let mut step = input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
        );
        let mut payments = 0;
        for _ in 0..16 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let selected = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } | DecisionKind::ChooseMode { .. } => {
                    Answer::Number(0)
                }
                DecisionKind::ChooseReaction { options } => {
                    assert!(
                        options
                            .iter()
                            .all(|option| option.inherited_from.as_deref() == Some("P-146"))
                    );
                    Answer::Number(0)
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(options.iter().all(|id| id == "P-146"));
                    payments += 1;
                    Answer::Indices(vec![0])
                }
                other => panic!("unexpected Reload replacement selection: {other:?}"),
            };
            step = answer(&mut engine, &registry, selected);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(payments, 2);
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["ST5-02"]
        );
        assert_eq!(
            engine.committed().players[0]
                .security
                .iter()
                .filter(|card| card.card == "P-146")
                .count(),
            2
        );
    }
    #[test]
    fn battle_deletion_offers_the_real_reload_payment_before_choosing_a_card() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["P-146", "ST5-02"], false));
        game.players[1].battle.push(instance(10, &["ST1-11"], true));
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(10),
                })
            ),
            StepResult::AwaitDecision,
            "the actual battle deletion offers its printed payment"
        );
        assert_eq!(engine.decision().unwrap().chooser, 0);
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(), DecisionKind::ChooseCards { options, .. } if options == &["P-146"])
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        assert_eq!(
            engine.committed().players[0].battle.len(),
            1,
            "the paid battle-deletion replacement retains the carrier"
        );
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["ST5-02"]
        );
        assert_eq!(
            engine.committed().players[0].security.first().unwrap().card,
            "P-146"
        );
    }
}
