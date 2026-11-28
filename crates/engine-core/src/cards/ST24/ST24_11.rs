//! ST24-11 Rosemon（ロゼモン） — Green/Red Digimon, Lv.6, DP 12000, play cost 11, Mega,
//! [Fairy]/[DATA SQUAD], Data, rarity SR.
//! Digivolve: Green Lv.5: Cost 4 / Red Lv.5: Cost 4
//!            [Special Digivolution Condition] [Digivolve] [Lilamon]/Lv.5 w/[DATA SQUAD]
//!            trait: Cost 3
//! Effect: [When Digivolving] [When Attacking] [Once Per Turn] You may suspend up to 2 of
//!         your opponent's Digimon or Tamers. Then, by trashing the bottom face-down card
//!         from under any of your Tamers, none of their Digimon can unsuspend until their
//!         turn ends.
//!         [All Turns] [Once Per Turn] When any of your opponent's Digimon or Tamers
//!         suspend, or effects trash cards from under your Tamers, trash your opponent's
//!         top security card.
//! Inherited / Security: (none)
//! (ja) [特殊進化] 〔進化〕「ライラモン」/特徴「セイバーズ」を持つLv.5:コスト3
//!      【進化時】【アタック時】[ターン1回]相手のデジモン/テイマー2体までをレストできる。
//!      その後、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、相手のターン
//!      終了まで、相手のデジモン全てはアクティブにならない。
//!      【お互いのターン】[ターン1回]相手のデジモン/テイマーがレストしたときか、自分のテイマーの
//!      下のカードが効果で破棄されたとき、相手のセキュリティを上から1枚破棄する。
//! References: §15-11-2-2/3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st24_11::LOCK_GATE;
use crate::decision::prompt::catalog::st24_11::SUSPEND_PICK;

// Box 1 — [When Digivolving] [When Attacking] [Once Per Turn]: up-to-2 suspend, then the
// single under-Tamer trash cost opening the mass unsuspend lock.
static SUSPEND_UP_TO_TWO_THEN_MASS_LOCK_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops = Vec::new();
        let cands = opponent_digimon_or_tamer(ctx);
        if !cands.is_empty() {
            let batch_targets = ctx.pick_from_iids_prompt(cands, 0, 2, &SUSPEND_PICK)?;
            ops.extend(
                Simultaneous::Suspend {
                    targets: batch_targets,
                }
                .into_ops(),
            );
        }
        Ok(ops)
    },
    next: &PAY_FOR_MASS_LOCK_STAGES,
};

static PAY_FOR_MASS_LOCK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&LOCK_GATE),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
            controller: ctx.controller,
            dp: 0,
            restriction: Some(Restriction::Unsuspend),
            max_digivolution_cards: None,
            max_level: None,
            suspended: None,
            side: AuraSide::Opponent,
            duration: until_their_turn_end(ctx),
        }]))
    }),
});

// Box 2 — [All Turns] [Once Per Turn]: the M-A combined trigger; branch on the carried
// event to scope each half, then trash the opponent's top security card.
fn punish_suspend_or_storage_trash(ctx: &Ctx) -> RunResult {
    let fire = match ctx.event.clone() {
        // "when any of your opponent's Digimon or Tamers suspend" — owner-scoped, ANY cause.
        Event::Suspended { ref members } => members
            .iter()
            .any(|m| m.owner != ctx.controller && (m.facts.is_digimon || m.facts.is_tamer)),
        // "or effects trash cards from under your Tamers" — the trashed-from Tamer is OURS.
        _ => ctx
            .event
            .tamer_stored_trashes()
            .any(|(_, player)| player == ctx.controller),
    };
    if !fire {
        return Ok(Outcome::Nothing); // declined scope — the OPT is not burned
    }
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST24-11",
    name: "ロゼモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green, Color::Red],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // "[Lilamon]: Cost 3" — §2-3-1-2: a bare [X] is the EXACT name (alias-aware).
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("ライラモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // "Lv.5 w/[DATA SQUAD] trait: Cost 3" — the OR alternative as its own line.
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &["セイバーズ"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::FAIRY, crate::TypeTrait::DATA_SQUAD],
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
                "[When Digivolving] [When Attacking] [Once Per Turn] You may suspend up to 2 of your opponent's Digimon or Tamers. Then, by trashing the bottom face-down card from under any of your Tamers, none of their Digimon can unsuspend until their turn ends.",
                "【進化時】【アタック時】[ターン1回]相手のデジモン/テイマー2体までをレストできる。その後、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、相手のターン終了まで、相手のデジモン全てはアクティブにならない。",
                "【進化時】【攻擊時】［每回合1次］可使對方至多2隻數碼寶貝/馴獸師休息。之後，從最下面廢除1張我方馴獸師下面背面朝上的卡片，在對方回合結束前，對方全數數碼寶貝無法為活動狀態。",
                "【进化时】【攻击时】[每回合1次]可以将对方的最多2只数码宝贝/驯兽师转换为休息状态。此后，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，直到对方的回合结束为止，对方的所有数码宝贝无法转换为活跃状态。",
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
                "[All Turns] [Once Per Turn] When any of your opponent's Digimon or Tamers suspend, or effects trash cards from under your Tamers, trash your opponent's top security card.",
                "【お互いのターン】[ターン1回]相手のデジモン/テイマーがレストしたときか、自分のテイマーの下のカードが効果で破棄されたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］相對方數碼寶貝/馴獸師休息時，或我方馴獸師下面的卡片因效果被廢除時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当对方的数码宝贝/驯兽师转换为休息状态时，或当我方驯兽师下方的卡牌因效果被丢弃时，丢弃对方安防区最上方的1张卡牌。",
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
                stages: &SUSPEND_UP_TO_TWO_THEN_MASS_LOCK_STAGES,
            },
        ),
        Effect::new(
            When::WhenSuspendedOrUnderTamerTrashed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| punish_suspend_or_storage_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_target_public_attack_does_not_count_an_already_rested_tamer_again() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            game.players[owner].battle = vec![witness::instance(1, &["ST24-11"])];
            game.players[1 - owner].battle[0].suspended = false;
            game.players[1 - owner].battle[1].suspended = true;
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Player,
                },
            );
            assert_eq!(
                witness::default_pending_order(&mut engine, &registry, step),
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, SUSPEND_PICK.text(), &[10, 11]);
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![11])),
                StepResult::Idle
            );
            assert_eq!(engine.committed().players[1 - owner].security.len(), 3);
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10 && !i.suspended)
            );
            assert!(!engine.events().iter().any(|event| matches!(event, ClientEvent::SuspendChanged { card, suspended: true } if card.iid == Some(10) || card.iid == Some(11))));
        }
    }

    #[test]
    fn resting_target_public_attack_trashes_security_when_a_tamer_really_suspends() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.players[owner].battle = vec![witness::instance(1, &["ST24-11"])];
            game.players[1 - owner].battle = vec![witness::instance(11, &["ST1-12"])];
            game.players[1 - owner].security = vec![SecCard::down("ST5-02".into()); 4];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 1,
                        target: AttackTargetData::Player
                    }
                ),
                StepResult::AwaitDecision
            );
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = engine.decision()
            {
                let selected = options
                    .iter()
                    .position(|option| {
                        option
                            .effect_ref
                            .as_ref()
                            .is_some_and(|effect| effect.card == "ST24-11" && effect.id == "main-2")
                    })
                    .unwrap();
                assert_eq!(
                    witness::answer(&mut engine, &registry, Answer::Number(selected as i32)),
                    StepResult::AwaitDecision
                );
            }
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref(),
                Some(SUSPEND_PICK.text())
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![11])),
                StepResult::Idle
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && i.suspended)
            );
            assert_eq!(engine.events().iter().filter(|event| matches!(event, ClientEvent::SuspendChanged { card, suspended: true } if card.iid == Some(11))).count(), 1);
            assert_eq!(
                engine.committed().players[1 - owner].security.len(),
                2,
                "one card from the Tamer suspension trigger, one normal security check"
            );
        }
    }

    // The exact-name digivolve source: a GREEN Lv.5 named exactly "Lilamon" would also hit
    // the green standard line at 4 — make it YELLOW so ONLY the name_exact line matches.
    static LILA: CardDef = CardDef {
        number: "T-LILA",
        name: "ライラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static STORE: CardDef = CardDef {
        number: "T-STORE",
        name: "Storetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Main] Tamer that suspends the chosen opponent instance — the box-2 suspend probe.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspendtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(t),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A [Main] Tamer that trashes the bottom stored card of the first stocked own Tamer —
    // the box-2 trash-half probe.
    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trashertamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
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
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTAM",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TFILL: CardDef = CardDef {
        number: "T-TFL",
        name: "Tamerfill",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn store_inst(iid: crate::Iid, stored: usize) -> Instance {
        let mut t = inst(iid, &["T-STORE"]);
        t.set_stored_facedown(vec!["T-FILL".into(); stored]);
        t
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &LILA, &STORE, &SUSPENDER, &TRASHER, &OPP_TAMER, &FOE, &TFILL, &FILL,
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

    fn locked(g: &Game, reg: &Registry, iid: crate::Iid) -> bool {
        crate::collect_modifiers(g, reg, iid).contains(&Modifier::Restrict(Restriction::Unsuspend))
    }

    // The full box-1 flow off the [Lilamon] exact-name line (cost 3): suspend 2 (a Digimon
    // + a TAMER; the already-suspended Digimon is also eligible), pay the single trash → EVERY
    // opponent DIGIMON is locked (the suspended one and the untouched one; the Tamer is
    // not), and box 2 fires exactly once off the whole batch (suspends + own trash) —
    // one security card trashed. The lock then holds through their unsuspend phase and
    // expires after their turn.
    #[test]
    fn digivolve_box_suspends_locks_all_digimon_and_feeds_box_two() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-LILA"]));
        g.players[0].battle.push(store_inst(2, 1));
        g.players[0].hand = vec!["ST24-11".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let mut foe7 = inst(7, &["T-FOE"]);
        foe7.suspended = true; // §1-3-3: eligible without another state change
        g.players[1].battle = vec![inst(5, &["T-FOE"]), inst(6, &["T-OTAM"]), foe7];
        g.players[1].security = vec![SecCard::down("T-TFL".into()), SecCard::down("T-TFL".into())];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // The up-to-2 mass pick includes both orientations.
        let d = e.decision().expect("mass pick");
        assert_eq!(d.prompt.label.clone(), Some(SUSPEND_PICK.text().clone()));
        match d.kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => assert_eq!(options, &vec![5, 6, 7]),
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5, 6])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.processing_label.clone()),
            Some(LOCK_GATE.text().clone())
        );
        assert!(
            e.game().players[1]
                .battle
                .iter()
                .filter(|i| i.iid == 5 || i.iid == 6)
                .all(|i| i.suspended),
            "both suspends finish before the stored-card choice"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the [Lilamon] exact-name line costs 3");
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .expect("5")
                .suspended
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 6)
                .expect("6")
                .suspended
        );
        assert!(locked(c, &reg, 5), "Digimon locked");
        assert!(
            locked(c, &reg, 7),
            "the already-suspended Digimon is locked too"
        );
        assert!(
            !locked(c, &reg, 6),
            "a TAMER is never locked (\"their Digimon\")"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stored_facedown().is_empty()),
            "the stored card paid the cost"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "box 2 fired exactly ONCE for the whole batch (suspends + own trash share the OPT)"
        );
        // "Until their turn ends": their unsuspend phase can't wake 5/7; the lock expires
        // with their turn, so their NEXT unsuspend phase wakes them.
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.turn, 1);
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .expect("5")
                .suspended
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 7)
                .expect("7")
                .suspended
        );
        assert_eq!(e.act(Action::Pass), StepResult::Idle); // p1 → p0
        assert_eq!(e.act(Action::Pass), StepResult::Idle); // p0 → p1: their next unsuspend
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .expect("5")
                .suspended,
            "the lock expired at the end of their (previous) turn"
        );
    }

    // Box 2, suspend half by an ATTACK declaration: the opponent's attacker suspends itself
    // (§11-2, no effect involved) → Rosemon trashes their top security card.
    #[test]
    fn box_two_fires_when_the_opponents_attacker_suspends() {
        let reg = registry();
        let mut g = base_game();
        g.turn = 1; // the opponent's turn
        g.memory = -3; // on p1's side (memory is +toward-p0), so p1's turn doesn't auto-end
        g.players[0].battle.push(inst(1, &["ST24-11"]));
        g.players[0].security = vec![SecCard::down("T-TFL".into())];
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        g.players[1].security = vec![SecCard::down("T-TFL".into()), SecCard::down("T-TFL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 5,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .expect("a")
                .suspended
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "any suspend cause fires the box — the attacker's own declaration included"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the attack still checked p0's security"
        );
    }

    // Box 2, scoping negatives: an OWN instance suspending does not fire it; an OPPONENT's
    // under-Tamer trash does not fire it ("your Tamers").
    #[test]
    fn box_two_ignores_own_suspends_and_their_storage() {
        let reg = registry();
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["ST24-11"]));
        // p1 suspends p0's Rosemon (an OWN-side suspend from Rosemon's view).
        g.players[1].battle.push(inst(5, &["T-SUSP"]));
        g.players[1].security = vec![SecCard::down("T-TFL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 5 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("r")
                .suspended
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "an own-side suspend never fires the box"
        );
        // The opponent's OWN storage trash: subject Tamer belongs to p1, Rosemon is p0's.
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["ST24-11"]));
        let mut t = inst(5, &["T-STORE"]);
        t.set_stored_facedown(vec!["T-FILL".into()]);
        g.players[1].battle = vec![t, inst(6, &["T-TRSH"])];
        g.players[1].security = vec![SecCard::down("T-TFL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 6 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent trashing from under THEIR Tamers never fires the box"
        );
    }

    // Box 2 OPT spans both halves within one turn: an opponent suspend fires it (1 security
    // trashed); an own under-Tamer trash the SAME turn delivers but cannot activate again.
    #[test]
    fn box_two_opt_spans_both_halves() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![
            inst(1, &["ST24-11"]),
            inst(2, &["T-SUSP"]),
            store_inst(3, 1),
            inst(4, &["T-TRSH"]),
        ];
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        g.players[1].security = vec![SecCard::down("T-TFL".into()), SecCard::down("T-TFL".into())];
        let mut e = Engine::new(g, &reg);
        // Half 1: our effect suspends THEIR Digimon → box 2 fires.
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        assert_eq!(e.committed().players[1].security.len(), 1);
        // Half 2 the same turn: the trash delivers, but the OPT key is spent.
        assert_eq!(e.act(Action::ActivateMain { iid: 4 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-FILL".to_string()],
            "the trash happened"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "one OPT key across both halves — no second security trash this turn"
        );
    }

    // Box 1 with ZERO opponent Digimon: the up-to-2 pick is skipped (no candidate), but the
    // cost gate IS offered — paying it alone activates the box and feeds box 2's trash half
    // (the payment is never pointless).
    #[test]
    fn paying_the_lock_cost_alone_feeds_box_two() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-LILA"]));
        g.players[0].battle.push(store_inst(2, 1));
        g.players[0].hand = vec!["ST24-11".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].security = vec![SecCard::down("T-TFL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // No opponent instance at all → the mass pick is skipped; the first pause is the gate.
        assert_eq!(
            e.decision().and_then(|d| d.prompt.processing_label.clone()),
            Some(LOCK_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stored_facedown().is_empty()),
            "the cost was paid"
        );
        assert!(
            c.players[1].security.is_empty(),
            "box 2's trash half fired off box 1's own cost payment"
        );
    }
}
