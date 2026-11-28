//! BT25-041 Murasamemon.
//! digimon; yellow; play cost 7; level 5; DP 7000.
//! Traits: Beastkin, Glowing Dawn, BEATBREAK.
//! Form: Ultimate. Attribute: Virus.
//! Digivolve:
//! yellow Lv.4: Cost 3.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Glowing Dawn] trait: Cost 3
//! ＜Alliance＞[When Digivolving] [When Attacking] [Once Per Turn] If it's your turn, by adding your top security card to the hand or trashing the bottom face-down card under any of your Tamers, you may play or use 1 card with the [Glowing Dawn] trait from your hand with the cost reduced by 3.
//! Inherited:
//! [End of Attack] [Once Per Turn] By trashing the bottom face-down card under any of your Tamers, this Digimon with the [Glowing Dawn] trait unsuspends.
//! Security:
//! None.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_041::CARD_PICK;
use crate::decision::prompt::catalog::bt25_041::COST_MODE;
use crate::decision::prompt::catalog::bt25_041::EOA_GATE;
use crate::decision::prompt::catalog::bt25_041::MODE_ADD_SECURITY_TO_HAND;
use crate::decision::prompt::catalog::bt25_041::MODE_TRASH_UNDER_TAMER;
use crate::decision::prompt::catalog::bt25_041::PAY_GATE;

fn glowing_dawn(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt25_041::TRAIT_EXACT_1.matches(&d)
}

/// `[When Digivolving][When Attacking][OPT]`: pay one of the two costs, then play or use 1
/// [Glowing Dawn] hand card at cost minus 3.
static PAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PAY_GATE),
        payment: CostPlan::Either {
            first: (
                &MODE_ADD_SECURITY_TO_HAND,
                AlternativeCost::AddOwnSecurityTopToHand,
            ),
            second: (
                &MODE_TRASH_UNDER_TAMER,
                AlternativeCost::TrashOwnTamerStored {
                    count: StoredAlternativeCount::One,
                },
            ),
            prompt: &COST_MODE,
        },
        benefit: &EffectStage::Process(|ctx, _| then_play_or_use_glowing_dawn(ctx)),
    }),
};

/// The hand is read after the cost, including a security card just added to it.
fn then_play_or_use_glowing_dawn(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    play_or_use_discounted_step(
        ctx,
        &mut ops,
        PlayUsePermission::PlayOrUse,
        |d| glowing_dawn(&d),
        3,
        &CARD_PICK,
    )?;
    Ok(ops_or_nothing(ops))
}

/// Inherited `[End of Attack][OPT]`: by the under-Tamer trash, this [Glowing Dawn] Digimon
/// unsuspends.
static END_OF_ATTACK_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&EOA_GATE),
        payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let host_gd =
                top_card_def(ctx.game, ctx.registry, &me).is_some_and(|d| glowing_dawn(&d));
            Ok(Outcome::Sequence(if host_gd {
                vec![Op::Unsuspend { iid: me }]
            } else {
                Vec::new()
            }))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT25-041",
    name: "ムラサメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["グローイングドーン"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    properties: &[Property::Alliance],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] If it's your turn, by adding your top security card to the hand or trashing the bottom face-down card under any of your Tamers, you may play or use 1 card with the [Glowing Dawn] trait from your hand with the cost reduced by 3.",
                "【進化時】【アタック時】[ターン1回]自分のターンなら、自分のセキュリティを上から1枚手札に加えるか、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、自分の手札から、特徴「グローイングドーン」を持つカード1枚を支払うコスト-3で登場/使用できる。",
                "【進化時】【攻擊時】［每回合1次］若是我方回合，從我方安全區最上面將1張卡片加入手牌、或從最下面廢除1張我方馴獸師下面背面朝上的卡片，從我方手牌中，1張擁有「灼熱黎明」特徵的卡片耗費消耗值-3即可登場/使用。",
                "【进化时】【攻击时】[每回合1次]若在我方的回合中，则可将我方安防区最上方的1张卡牌加入手牌，或可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并可以从我方的手牌中，以需支付的费用-3登场/使用1张拥有“光辉黎明”特征的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターン1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] By trashing the bottom face-down card under any of your Tamers, this Digimon with the [Glowing Dawn] trait unsuspends.",
                "【アタック終了時】[ターン1回]自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、特徴「グローイングドーン」を持つこのデジモンをアクティブにする。",
                "【攻擊結束時】［每回合1次］從最下面廢除1張我方馴獸師下面背面朝上的卡片，並將擁有「灼熱黎明」特徵的此數碼寶貝置為活動狀態。",
                "【攻击结束时】[每回合1次]可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并将拥有“光辉黎明”特征的此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PAY_STAGES,
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &END_OF_ATTACK_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static Y4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Glowing Dawn] Tamer — a play candidate.
    static GD_TAMER: CardDef = CardDef {
        number: "T-GDTAMER",
        name: "Gdtamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // A yellow [Glowing Dawn] Option — a use candidate (no effects; the use itself is probed).
    static GD_OPT: CardDef = CardDef {
        number: "T-GDOPT",
        name: "Gdoptionmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // A [Glowing Dawn] Lv.5 top for the inherited box.
    static GD_TOP: CardDef = CardDef {
        number: "T-GDTOP",
        name: "Gdtopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // A trait-less Lv.5 top — the inherited gate must NOT open.
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLAINTOP",
        name: "Plaintopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].deck = vec!["T-FILL".into(); 5];
        g
    }

    // [When Digivolving]: pay the security-top→hand cost, play a [Glowing Dawn] Tamer at cost -3.
    #[test]
    fn when_digivolving_pays_security_and_plays_gd_tamer_discounted() {
        let reg = Registry::new(vec![&CARD, &Y4, &GD_TAMER, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(5, &["T-Y4"]));
        g.players[0].hand = vec!["BT25-041".into(), "T-GDTAMER".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 5,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, vec!["T-GDTAMER".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3 - 1, "digivolve 3 + Tamer (4 minus 3 = 1)");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GDTAMER")),
            "the [Glowing Dawn] Tamer was played"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the security cost was paid"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-FILL"),
            "the top security card is in the hand"
        );
    }

    // The under-Tamer cost mode + a [Glowing Dawn] Option used at cost -3.
    #[test]
    fn under_tamer_cost_then_uses_gd_option_discounted() {
        let reg = Registry::new(vec![&CARD, &Y4, &GD_OPT, &TAMER, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(5, &["T-Y4"]));
        let mut tamer = inst(2, &["T-TAMER"]);
        tamer.set_stored_facedown(vec!["T-FILL".into()]);
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT25-041".into(), "T-GDOPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 5,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, vec!["T-GDOPT".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory,
            10 - 3 - 2,
            "digivolve 3 + Option use (5 minus 3 = 2)"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-GDOPT"),
            "the used Option"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-FILL"),
            "the stored face-down card was trashed as the cost"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(tamer.stored_facedown().is_empty());
    }

    // E-3: nothing in hand qualifies, but the security cost ADDS a card the player cannot
    // see — so the gate IS offered (offering it only for a [Glowing Dawn] security top would leak
    // hidden information). Declining leaves the board untouched.
    #[test]
    fn hidden_security_cost_is_still_offered() {
        let reg = Registry::new(vec![&CARD, &Y4, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(5, &["T-Y4"]));
        g.players[0].hand = vec!["BT25-041".into(), "T-FILL".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 5,
        });
        assert_eq!(r, StepResult::AwaitDecision, "the gate is asked");
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Bool(false)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the cost
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "only the digivolve was paid");
        assert_eq!(c.players[0].security.len(), 1, "the cost was declined");
    }

    // …and paying it with a non-qualifying security card still pays (§15-7-5): the card lands in
    // the hand, the play step finds nothing, and nothing else happens.
    #[test]
    fn paying_for_a_non_qualifying_security_card_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &Y4, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(5, &["T-Y4"]));
        g.players[0].hand = vec!["BT25-041".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 5,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].security.is_empty(), "the cost was paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the security card is in the hand"
        );
        assert_eq!(c.memory, 10 - 3, "nothing was played");
    }

    // §15-7-4/-5: nothing in hand qualifies and the ONLY payable cost is the under-Tamer trash —
    // the gate is still offered, answering yes really trashes the stored card, and the play/use
    // step is simply skipped.
    #[test]
    fn the_pay_gate_is_offered_with_only_the_under_tamer_cost() {
        let reg = Registry::new(vec![&CARD, &Y4, &TAMER, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(5, &["T-Y4"]));
        let mut tamer = inst(2, &["T-TAMER"]);
        tamer.set_stored_facedown(vec!["T-FILL".into()]);
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT25-041".into()]; // no [Glowing Dawn] card
        // No security cards → the under-Tamer trash is the only payable mode.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 5,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to play or use");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("tamer")
                .stored_facedown()
                .is_empty(),
            "the cost was really paid — the stored face-down card was trashed"
        );
        assert_eq!(c.memory, 10 - 3, "only the digivolve was paid");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Inherited [End of Attack]: the [Glowing Dawn]-topped attacker pays the under-Tamer trash
    // and unsuspends.
    #[test]
    fn inherited_unsuspends_gd_host_after_attack() {
        let reg = Registry::new(vec![&CARD, &GD_TOP, &TAMER, &FILL]);
        let mut g = base_game();
        g.memory = 3;
        g.players[0].battle.push(inst(5, &["BT25-041", "T-GDTOP"]));
        let mut tamer = inst(2, &["T-TAMER"]);
        tamer.set_stored_facedown(vec!["T-FILL".into()]);
        g.players[0].battle.push(tamer);
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 5,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("attacker");
        assert!(
            !me.suspended,
            "unsuspended by the inherited [End of Attack] box"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("tamer")
                .stored_facedown()
                .is_empty(),
            "the stored card paid the cost"
        );
    }

    // 「登場/使用できる」: once the security card is added the play may still be declined.
    #[test]
    fn paying_then_declining_the_play_keeps_the_cost_paid() {
        let reg = Registry::new(vec![&CARD, &Y4, &GD_TAMER, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(5, &["T-Y4"]));
        g.players[0].hand = vec!["BT25-041".into(), "T-GDTAMER".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 5,
        });
        let mut declined = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, .. } => {
                    assert_eq!(min, 0, "the play is optional after the cost");
                    declined = true;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(declined);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "only the digivolution was paid");
        assert!(
            c.players[0].security.is_empty(),
            "the security cost was paid"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-GDTAMER"),
            "the Tamer stayed in the hand"
        );
    }

    // §15-7-5: the under-Tamer trash is offered even when the host lacks [Glowing Dawn]; paying
    // it then unsuspends nothing.
    #[test]
    fn inherited_cost_is_offered_without_the_trait_and_buys_no_unsuspend() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &TAMER, &FILL]);
        let mut g = base_game();
        g.memory = 3;
        g.players[0]
            .battle
            .push(inst(5, &["BT25-041", "T-PLAINTOP"]));
        let mut tamer = inst(2, &["T-TAMER"]);
        tamer.set_stored_facedown(vec!["T-FILL".into()]);
        g.players[0].battle.push(tamer);
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 5,
            target: crate::AttackTargetData::Player,
        });
        let mut offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                offered = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    offered = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        assert!(offered, "the cost is offered regardless of the benefit");
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stored_facedown().is_empty(),
            "the face-down card was trashed"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("attacker");
        assert!(me.suspended, "no [Glowing Dawn] on top: no unsuspend");
    }
    #[test]
    fn real_dual_uses_the_option_side_without_an_illegal_play_mode() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = base_game();
        g.players[0].deck = vec!["ST1-02".into(); 5];
        g.players[0].battle.push(inst(1, &["BT25-041"]));
        g.players[0].hand = vec!["BT25-043".into()];
        g.players[0].security = vec![SecCard::down("ST1-02".into())];
        g.players[1].security = vec![SecCard::down("ST1-02".into()); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChoosePendingEffect { .. }
        ));
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseCards { options, .. } = &e.decision().unwrap().kind else {
            panic!("card pick");
        };
        assert_eq!(options, &["BT25-043"]);
        let mut state = e.answer_choice(Answer::Indices(vec![0]));
        for _ in 0..12 {
            if state != StepResult::AwaitDecision {
                break;
            }
            state = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Bool(false)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                other => panic!("unexpected mode after choosing DUAL: {other:?}"),
            };
        }
        assert_eq!(state, StepResult::Idle);
        assert_eq!(e.committed().memory, 7, "use 6-3");
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|c| c == "BT25-043")
        );
        assert_eq!(e.committed().players[0].battle.len(), 1);
    }
}
