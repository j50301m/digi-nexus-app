//! BT25-027 MachGaogamon（マッハガオガモン） — Digimon / Blue·Black / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Cyborg]/[DATA SQUAD].
//! Digivolve: Blue Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[DATA SQUAD] trait: Cost 3
//! [Effect]
//!   [When Digivolving] [When Attacking] [Once Per Turn] You may return 1 of your opponent's
//!     level 4 or lower Digimon to the hand. Then, by trashing the bottom face-down card from
//!     under any of your Tamers, this Digimon unsuspends.
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area, by trashing the
//!     bottom face-down card from under any of your Tamers, it doesn't leave.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon with [Gaogamon] in its name or the
//!     [DATA SQUAD] trait would leave the battle area, by trashing the bottom face-down card from
//!     under any of your Tamers, it doesn't leave.
//! [Security] (none)
//! Q&A: (official Q&A site down — none available)
//!
//! References: §15-14-1, §15-7, §15-7-5, §4-4.

use crate::card_query::catalog::bt25_027 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_027::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt25_027::PREVENT_LEAVE_GATE;
use crate::decision::prompt::catalog::bt25_027::UNSUSPEND_COST_GATE;

/// `[When Digivolving]`/`[When Attacking]` `[OPT]`: optional ≤Lv.4 bounce, then the under-Tamer
/// trash cost → this Digimon unsuspends.
static BOUNCE_THEN_PAID_UNSUSPEND_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return Ok(vec![]);
        };
        let mut bounce: Vec<Op> = Vec::new();
        let bounce_cands = ctx.all_digimons(Filter::opponent_digimon().max_level(4));
        if !bounce_cands.is_empty()
            && let Some(target) = ctx
                .pick_from_iids_prompt(bounce_cands, 0, 1, &BOUNCE_PICK)?
                .first()
                .cloned()
        {
            bounce.push(Op::ReturnToHand { iid: target });
        }
        Ok(bounce)
    },
    next: &PAY_TO_UNSUSPEND_STAGES,
};

static PAY_TO_UNSUSPEND_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&UNSUSPEND_COST_GATE),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    }),
});

/// The shared would-leave prevent tail: pay the under-Tamer trash → `PreventLeave`.
static PAID_PREVENT_LEAVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PREVENT_LEAVE_GATE),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
});

/// Printed `[All Turns][OPT]`: when THIS Digimon would leave, by the under-Tamer trash, it
/// doesn't leave.
static PRINTED_WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // another card's leave — don't prompt / burn the OPT
        }
        true
    },
    then: &PAID_PREVENT_LEAVE_STAGES,
};

/// Inherited `[All Turns][OPT]`: same prevent, gated on the HOST being "[Gaogamon] in its name
/// or the [DATA SQUAD] trait" (the host's CURRENT effective identity).
static INHERITED_WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false;
        }
        let host_ok = ctx.matches_name(&me, &query::NAME_CONTAINS_GAOGAMON)
            || top_card_def(ctx.game, ctx.registry, me).is_some_and(|d| {
                d.is_digimon() && crate::card_query::catalog::bt25_027::TRAIT_EXACT_1.matches(&d)
            });
        if !host_ok {
            return false;
        }
        true
    },
    then: &PAID_PREVENT_LEAVE_STAGES,
};

pub static CARD: CardDef = CardDef {
    number: "BT25-027",
    name: "マッハガオガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[DATA SQUAD] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["セイバーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::DATA_SQUAD],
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
                "[When Digivolving] [When Attacking] [Once Per Turn] You may return 1 of your opponent's level 4 or lower Digimon to the hand. Then, by trashing the bottom face-down card from under any of your Tamers, this Digimon unsuspends.",
                "【進化時】【アタック時】[ターン1回]Lv.4以下の相手のデジモン1体を手札に戻せる。その後、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、このデジモンをアクティブにする。",
                "【進化時】【攻擊時】［每回合1次］可將對方1隻Lv.4以下的數碼寶貝放回手牌。之後，從最下面廢除1張我方馴獸師下面背面朝上的卡片，並將此數碼寶貝置為活動狀態。",
                "【进化时】【攻击时】[每回合1次]可以将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。此后，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area, by trashing the bottom face-down card from under any of your Tamers, it doesn't leave.",
                "【お互いのターン】[ターン1回]このデジモンがバトルエリアを離れるとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并使此数码宝贝不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with [Gaogamon] in its name or the [DATA SQUAD] trait would leave the battle area, by trashing the bottom face-down card from under any of your Tamers, it doesn't leave.",
                "【お互いのターン】[ターン1回]名称に「ガオガモン」を含むか特徴「セイバーズ」を持つこのデジモンがバトルエリアを離れるとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］名稱包含「迦奧迦獸」或擁有「拯救隊」特徵的此數碼寶貝即將離開戰鬥區時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，即不會離開。",
                "【双方的回合】[每回合1次]当名称中包含“加奥加兽”或拥有“拯救队”特征的此数码宝贝将要离开战斗区时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并使其不会离开。",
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
                stages: &BOUNCE_THEN_PAID_UNSUSPEND_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PRINTED_WOULD_LEAVE_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_WOULD_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Storemon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A p0 Tamer whose [Main] deletes a fixed own Digimon (iid 1) — drives the would-leave window.
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletemon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn tamer_with_store(iid: crate::Iid, stored: usize) -> Instance {
        let mut i = inst(iid, &["T-TAMER"]);
        i.set_stored_facedown(vec!["T-FILL".into(); stored]);
        i
    }

    // [When Digivolving]: bounce the opponent's Lv.4, then pay the under-Tamer trash → the (still
    // suspended, digivolved-in-place) MachGaogamon unsuspends.
    #[test]
    fn digivolving_bounces_and_paid_unsuspend() {
        let reg = Registry::new(vec![&CARD, &TAMER, &LV4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        // Digivolve onto a SUSPENDED Lv.4 (suspension carries over, §8-1) so the unsuspend shows.
        let mut src = inst(1, &["T-LV4"]);
        src.suspended = true;
        g.players[0].battle.push(src);
        g.players[0].battle.push(tamer_with_store(2, 1));
        g.players[0].hand = vec!["BT25-027".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-LV4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options == vec![10] || options == vec![2]);
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].hand.iter().any(|h| h == "T-LV4"),
            "the opponent's Lv.4 was returned to the hand"
        );
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).expect("me");
        assert!(!me.suspended, "the paid unsuspend fired");
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stored_facedown().is_empty(),
            "the stored card paid the cost"
        );
        assert!(c.players[0].trash.iter().any(|t| t == "T-FILL"));
    }

    // Printed would-leave: pay the under-Tamer trash → MachGaogamon survives the effect deletion.
    // Decline → it leaves.
    #[test]
    fn printed_would_leave_prevents_when_paid() {
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-027"]));
        g.players[0].battle.push(tamer_with_store(2, 1));
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![2]);
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the leave was prevented"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(tamer.stored_facedown().is_empty(), "the cost was paid");

        // Decline variant: MachGaogamon is deleted.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-027"]));
        g.players[0].battle.push(tamer_with_store(2, 1));
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Bool(false)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "declined → the deletion went through"
        );
    }

    // No Tamer store → the prevent cost is unpayable: no prompt, the leave happens.
    #[test]
    fn would_leave_without_store_never_prompts() {
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-027"]));
        g.players[0].battle.push(tamer_with_store(2, 0));
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                panic!("an unpayable cost must not be offered");
            }
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1), "it left");
    }

    // Inherited would-leave while buried under a [DATA SQUAD] host: the host's leave can be
    // prevented; a host with neither the name nor the trait gets no prompt.
    #[test]
    fn inherited_would_leave_gates_on_host_identity() {
        // Qualifying host (T-LV4 carries [DATA SQUAD]).
        let reg = Registry::new(vec![&CARD, &TAMER, &LV4, &DELETER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-027", "T-LV4"]));
        g.players[0].battle.push(tamer_with_store(2, 1));
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![2]);
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stored_facedown()
                .is_empty(),
            "the inherited prevention must actually pay its cost"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the buried copy saved its [DATA SQUAD] host"
        );

        // Non-qualifying host (plain filler: no Gaogamon name, no DATA SQUAD trait).
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-027", "T-FILL"]));
        g.players[0].battle.push(tamer_with_store(2, 1));
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                panic!("a non-qualifying host must not be offered the prevent");
            }
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "no gate → the host left"
        );
    }
}
