//! BT25-029 MirageGaogamon（ミラージュガオガモン） — Digimon / Blue·Black / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Beast Knight]/[DATA SQUAD].
//! Digivolve: Blue Lv.5: Cost 4 / Black Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Gaogamon] in name or w/[DATA SQUAD]
//!   trait: Cost 3.
//! [Effect]
//!   ＜Reboot＞ ＜Blocker＞ ＜Evade＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] You may return 1 of your opponent's
//!     level 5 or lower Digimon to the hand. Then, by trashing the bottom face-down card under
//!     any of your Tamers, return 1 of your opponent's lowest level Digimon to the hand.
//!   [All Turns] [Once Per Turn] When effects add cards to your opponent's hand or trash cards
//!     from under your Tamers, this Digimon may unsuspend.
//! Inherited / Security: (none)
//! (ja) ≪再起動≫≪ブロッカー≫≪回避≫【進化時】【アタック時】[ターン1回]Lv.5以下の相手のデジモン
//!   1体を手札に戻せる。その後、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、
//!   最もLv.の低い相手のデジモン1体を手札に戻す。【お互いのターン】[ターン1回]相手の手札が効果で
//!   増えたときか、自分のテイマーの下のカードが効果で破棄されたとき、このデジモンをアクティブにできる。
//!
//! References: §15-14-1, §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_029::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt25_029::COST_GATE;
use crate::decision::prompt::catalog::bt25_029::LOWEST_PICK;
use crate::decision::prompt::catalog::bt25_029::UNSUSPEND_GATE;

/// Box 1 `[When Digivolving][When Attacking][OPT]`: optional ≤Lv.5 bounce, then the under-Tamer
/// trash cost opening the mandatory lowest-level bounce.
static BOUNCE_THEN_COST_BOUNCE_LOWEST_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut bounce = Vec::new();
        let low = ctx.all_digimons(Filter::opponent_digimon().max_level(5));
        if !low.is_empty()
            && let Some(t) = ctx
                .pick_from_iids_prompt(low, 0, 1, &BOUNCE_PICK)?
                .first()
                .cloned()
        {
            bounce.push(Op::ReturnToHand { iid: t });
        }
        Ok(bounce)
    },
    next: &PAY_FOR_LOWEST_BOUNCE_STAGES,
};

static PAY_FOR_LOWEST_BOUNCE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Process(|ctx, _| bounce_lowest_level(ctx)),
});

/// "lowest level" reads the board once step 1 has returned its pick; printed level of the top
/// card (BT23-025 precedent).
fn bounce_lowest_level(ctx: &Ctx) -> RunResult {
    let remaining = ctx.all_digimons(Filter::opponent_digimon());
    let level_of = |iid: Iid| {
        top_card_def(ctx.game, ctx.registry, iid)
            .map_or(CardNumber::ABSENT, |d| d.effective_level())
    };
    let min_lv = CardNumber::lowest(remaining.iter().map(|iid| level_of(iid.clone())));
    if !min_lv.exists() {
        return Ok(Outcome::Nothing);
    }
    let lowest: Vec<Iid> = remaining
        .into_iter()
        .filter(|iid| level_of(iid.clone()) == min_lv)
        .collect();
    let Some(t) = ctx
        .pick_from_iids_prompt(lowest, 1, 1, &LOWEST_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: t }]))
}

/// Box 2 `[All Turns][OPT]` (A2 combined trigger): opponent hand grew by effect / a card was
/// trashed from under one of the controller's Tamers → this Digimon may unsuspend.
fn unsuspend_on_hand_add_or_store_trash(ctx: &ActivationCtx) -> RunResult {
    let fire = match ctx.event.clone() {
        // "When effects add cards to your opponent's hand" — the grower is the OPPONENT and the
        // batch actually added ≥1 card (the broadcast is effect-gated; normal draws never fire it).
        Event::CardAddedToHand { player, count } => player != ctx.controller && count > 0,
        // "or trash cards from under your Tamers" — the trashed-from Tamer is OURS.
        _ => ctx
            .event
            .tamer_stored_trashes()
            .any(|(_, player)| player == ctx.controller),
    };
    if !fire {
        return Ok(Outcome::Nothing); // out of scope — the OPT is not burned
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-029",
    name: "ミラージュガオガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] "Lv.5 w/[Gaogamon] in name" — §2-3-1-3 name-CONTAINS …
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("ガオガモン"),
            ..DigivolveReq::EMPTY
        },
        // … OR "Lv.5 w/[DATA SQUAD] trait", both cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["セイバーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST_KNIGHT, crate::TypeTrait::DATA_SQUAD],
    properties: &[Property::Reboot, Property::Blocker, Property::Evade],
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
                "[When Digivolving] [When Attacking] [Once Per Turn] You may return 1 of your opponent's level 5 or lower Digimon to the hand. Then, by trashing the bottom face-down card under any of your Tamers, return 1 of your opponent's lowest level Digimon to the hand.",
                "【進化時】【アタック時】[ターン1回]Lv.5以下の相手のデジモン1体を手札に戻せる。その後、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、最もLv.の低い相手のデジモン1体を手札に戻す。",
                "【進化時】【攻擊時】［每回合1次］可將對方1隻Lv.5以下的數碼寶貝放回手牌。之後，從最下面廢除1張我方馴獸師下面背面朝上的卡片，並將對方1隻Lv.最低的數碼寶貝放回手牌。",
                "【进化时】【攻击时】[每回合1次]可以将对方1只等级不高于Lv.5的数码宝贝放回到其手牌中。此后，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并将对方1只Lv.数值最低的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When effects add cards to your opponent's hand or trash cards from under your Tamers, this Digimon may unsuspend.",
                "【お互いのターン】[ターン1回]相手の手札が効果で増えたときか、自分のテイマーの下のカードが効果で破棄されたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］對方的手牌因效果增加時、或我方馴獸師下面的卡片因效果被廢除時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当对方的手牌因效果而增加时，或当我方驯兽师下方的卡牌因效果被丢弃时，可以将此数码宝贝转换为活跃状态。",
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
                stages: &BOUNCE_THEN_COST_BOUNCE_LOWEST_STAGES,
            },
        ),
        Effect::new(
            When::OpponentHandAddedOrUnderTamerTrashed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| unsuspend_on_hand_add_or_store_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static STORE: CardDef = CardDef {
        number: "T-STORE",
        name: "Storetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // [Main]: the controller's effect adds 1 card to the OPPONENT's hand (the hand-add probe).
    static OPPDRAW: CardDef = CardDef {
        number: "T-OPPDRAW",
        name: "Oppdrawtamer",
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller ^ 1,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // [Main]: trash the bottom stored face-down card of the controller's first stocked Tamer.
    static TRASHER: CardDef = CardDef {
        number: "T-TRASHER",
        name: "Trashertamer",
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
                    let ops = ctx
                        .game
                        .battle(ctx.controller)
                        .find(|i| i.face_down_under_count() > 0)
                        .map(|i| {
                            vec![crate::OpData::TrashUnderTamerFacedownBottom { tamer: i.iid() }]
                        })
                        .unwrap_or_default();
                    Ok(crate::OutcomeData::Sequence(ops))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // [Main]: suspend the controller's iid-1 Digimon (re-arms the unsuspend box for the OPT test).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Susptamer",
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &FILL, &OPP3, &OPP6, &STORE, &OPPDRAW, &TRASHER, &SUSPENDER,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    #[test]
    fn digivolve_lines_data() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(5) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(5) && r.cost == 4)
        );
        // The special condition: name-CONTAINS "Gaogamon" (never name_exact) OR [DATA SQUAD].
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ガオガモン") && r.level == Some(5) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["セイバーズ"] && r.level == Some(5) && r.cost == 3)
        );
    }

    // The full box-1 flow off an attack: optional ≤Lv.5 bounce (only the Lv.3 qualifies), pay the
    // under-Tamer trash → the MANDATORY lowest-level bounce reads the POST-bounce board (the Lv.3
    // is gone, so the Lv.6 is the lowest) — AND the cost payment fires this card's own [All Turns]
    // box (UnderTamerTrashed half), unsuspending the mid-attack attacker.
    #[test]
    fn when_attacking_bounces_then_cost_bounces_lowest_and_unsuspends_self() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT25-029"]));
        let mut store = inst(2, &["T-STORE"]);
        store.set_stored_facedown(vec!["T-FILL".into()]);
        g.players[0].battle.push(store);
        g.players[1].battle = vec![inst(10, &["T-OPP3"]), inst(11, &["T-OPP6"])];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // Step-1 gate.
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(BOUNCE_PICK.text().clone())
        );
        // Step-1 pick: only the Lv.3 (10) is level 5 or lower.
        let d = e.decision().expect("bounce pick");
        match d.kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => assert_eq!(options, &vec![10]),
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.game().players[1].hand,
            vec!["T-OPP3".to_owned()],
            "the first return has completed before the cost choice"
        );
        // Step-2 cost gate (the single stocked Tamer pick is skipped).
        assert_eq!(
            e.decision().and_then(|d| d.prompt.processing_label.clone()),
            Some(COST_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        // The lowest-level pick over the POST-bounce board: 10 is excluded, so the Lv.6 is lowest.
        let d = e.decision().expect("lowest pick");
        assert_eq!(d.prompt.label.clone(), Some(LOWEST_PICK.text().clone()));
        match d.kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => assert_eq!(options, &vec![11]),
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![11])),
            StepResult::AwaitDecision
        );
        // Box 2 fires off the own cost payment (UnderTamerTrashed half): unsuspend mid-attack.
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(UNSUSPEND_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[1].battle.is_empty(), "both Digimon were bounced");
        assert_eq!(
            c.players[1].hand.len(),
            2,
            "both bounced cards reached the hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stored_facedown().is_empty()),
            "the stored card paid the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the attacker unsuspended via its own [All Turns] box"
        );
    }

    // Step-1 declined + no stocked Tamer → the step-2 gate is never offered (nothing to pay
    // with), the box resolves to nothing.
    #[test]
    fn when_attacking_decline_and_unpayable_cost_do_nothing() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT25-029"]));
        g.players[1].battle = vec![inst(10, &["T-OPP3"])];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(BOUNCE_PICK.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].battle.len(), 1, "nothing was bounced");
        assert!(c.players[1].hand.is_empty());
    }

    // Box 2, one OPT key across BOTH halves: the under-Tamer half fires (unsuspend), the Digimon
    // is re-suspended, then the hand-add half the SAME turn is swallowed by the shared key.
    #[test]
    fn all_turns_box_shares_one_opt_key_across_both_halves() {
        let reg = registry();
        let mut g = base_game();
        let mut me = inst(1, &["BT25-029"]);
        me.suspended = true;
        g.players[0].battle.push(me);
        let mut store = inst(2, &["T-STORE"]);
        store.set_stored_facedown(vec!["T-FILL".into(), "T-FILL".into()]);
        g.players[0].battle.push(store);
        g.players[0].battle.push(inst(3, &["T-TRASHER"]));
        g.players[0].battle.push(inst(4, &["T-SUSP"]));
        g.players[0].battle.push(inst(5, &["T-OPPDRAW"]));
        g.players[1].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        // Under-Tamer half: trash from the store → unsuspend offered → yes.
        assert_eq!(
            e.act(Action::ActivateMain { iid: 3 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(UNSUSPEND_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended)
        );
        // Re-suspend (an own effect — box 2 does not react to suspends).
        assert_eq!(e.act(Action::ActivateMain { iid: 4 }), StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended)
        );
        // Hand-add half the SAME turn: the ONE §15-14-1 key is spent — no prompt, still suspended.
        assert_eq!(e.act(Action::ActivateMain { iid: 5 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "the opponent's hand did grow by effect"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "[Once Per Turn] is ONE key across both halves — no second unsuspend"
        );
    }

    // Box 2 declined: the OPT is NOT burned (Outcome::Nothing) — a later trigger re-asks.
    #[test]
    fn all_turns_box_decline_keeps_the_opt() {
        let reg = registry();
        let mut g = base_game();
        let mut me = inst(1, &["BT25-029"]);
        me.suspended = true;
        g.players[0].battle.push(me);
        g.players[0].battle.push(inst(5, &["T-OPPDRAW"]));
        g.players[1].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 5 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "declined — still suspended"
        );
        // The decline did not burn the OPT: the next trigger asks again.
        assert_eq!(
            e.act(Action::ActivateMain { iid: 5 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(UNSUSPEND_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended)
        );
    }
    #[test]
    fn self_gate_active_choice_spends_only_when_accepted() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(
            crate::cards::card_bt1_097::CARD.play_cost,
            CardNumber::new(1)
        );
        assert!(
            crate::cards::card_st2_03::CARD
                .colors
                .contains(&Color::Blue)
        );
        for (suspended, accept_first) in
            [(false, true), (false, false), (true, true), (true, false)]
        {
            let mut game = Game::new();
            game.turn = 1;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = -10;
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(self_gate_instance(1, &["BT25-029"], suspended));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST1-03"], false));
            game.players[1]
                .battle
                .push(self_gate_instance(9, &["ST2-03"], false));
            game.players[1].hand = vec!["BT1-097".into(); 2];
            game.players[1].deck = vec!["ST2-03".into(); 2];
            let mut engine = Engine::new(game, &registry);
            for index in 0..2 {
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::UseOption {
                        player: 1,
                        hand_idx: 0,
                    }),
                );
                let mut gates = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real card pause").clone();
                    let answer = if decision.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        gates += 1;
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(decision.prompt.source.as_deref(), Some("BT25-029"));
                        assert!(decision.prompt.inherited_from.is_none());
                        assert!(matches!(
                            decision.kind.selection_kind(),
                            DecisionKind::YesNo | DecisionKind::Confirm
                        ));
                        Answer::Bool(index != 0 || accept_first)
                    } else {
                        match decision.kind.selection_kind() {
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }

                            other => panic!("unexpected formal card choice: {other:?}"),
                        }
                    };
                    result = self_gate_answer(&mut engine, &registry, answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(
                    gates,
                    if index == 0 || !accept_first { 1 } else { 0 },
                    "declining preserves the OPT; accepting spends it even when already active"
                );
                assert_eq!(engine.game().turn, 1);
                assert_eq!(engine.game().memory, -9 + index as i32);
                assert_eq!(engine.game().players[1].deck.len(), 1 - index);
                assert_eq!(engine.game().players[1].hand.len(), 2);
                assert!(
                    engine.game().players[1]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 9 && !instance.suspended)
                );
                let carrier = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("original carrier remains");
                assert_eq!(carrier.suspended, index == 0 && suspended && !accept_first);
                assert_eq!(carrier.stack_top().map(String::as_str), Some("BT25-029"));

                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 2 && !instance.suspended)
                );
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed action before idle restore");
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_first || index == 1 && suspended && !accept_first));
            }
        }
    }
}
