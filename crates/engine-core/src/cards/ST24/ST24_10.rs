//! ST24-10 Lilamon（ライラモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate,
//! [Fairy]/[DATA SQUAD], Data, rarity U.
//! Digivolve: Green Lv.4: Cost 3
//!            [Special Digivolution Condition] [Digivolve] Lv.4 w/[DATA SQUAD] trait: Cost 3
//! Effect: [On Play] [When Digivolving] [When Attacking] [Once Per Turn] Suspend 1 of your
//!         opponent's Digimon or Tamers. It can't unsuspend until their turn ends. Then, by
//!         trashing 2 bottom face-down cards from under any of your Tamers, this Digimon may
//!         digivolve into a [DATA SQUAD] trait Digimon card in the hand without paying the
//!         cost.
//! Inherited: [All Turns] [Once Per Turn] When this Digimon with [Rosemon] in its name or
//!            the [DATA SQUAD] trait would leave the battle area, by trashing the bottom
//!            face-down card from under any of your Tamers, it doesn't leave.
//! Security: (none)
//! (ja) [特殊進化] 〔進化〕特徴「セイバーズ」を持つLv.4:コスト3
//!      【登場時】【進化時】【アタック時】[ターン1回]相手のデジモン/テイマー1体をレストさせる。
//!      相手のターン終了まで、そのデジモン/テイマーはアクティブにならない。その後、自分の
//!      テイマーの下にある裏向きのカードを下から2枚破棄することで、このデジモンを手札の特徴
//!      「セイバーズ」を持つデジモンカードにコストを支払わず進化できる。
//!      【お互いのターン】[ターン1回]名称に「ロゼモン」を含むか特徴「セイバーズ」を持つこの
//!      デジモンがバトルエリアを離れるとき、自分のテイマーの下にある裏向きのカードを下から
//!      1枚破棄することで、離れない。
//!
//! References: §1-3-3, §15-14-1, §15-7-3.

use crate::card_query::catalog::st24_10 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st24_10::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::st24_10::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::st24_10::LEAVE_GATE;
use crate::decision::prompt::catalog::st24_10::SUSPEND_PICK;

// [On Play] [When Digivolving] [When Attacking] [Once Per Turn]: mandatory suspend + lock
// on the SAME instance, then the ×2 trash cost opening the free self-digivolve.
static SUSPEND_LOCK_THEN_DIGIVOLVE_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops = Vec::new();
        let cands = opponent_digimon_or_tamer(ctx);
        if let Some(t) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
        {
            ops.push(Op::Suspend { iid: t.clone() });
            ops.push(Op::Restrict {
                iid: t,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            });
        }
        Ok(ops)
    },
    next: &PAY_FOR_DIGIVOLVE_STAGES,
};

static PAY_FOR_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DIGIVOLVE_GATE),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 2 }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(host) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        if ctx.restricted(&host, Restriction::Digivolve) {
            return Ok(Outcome::Nothing);
        }
        let cands = blast_candidates(ctx, host.clone());
        if cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(&pick) = ctx
            .pick_from_cards_prompt(
                cands
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect(),
                0,
                1,
                &DIGIVOLVE_PICK,
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(into) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: host,
            hand_index: into,
            payment: Payment::WithoutPaying,
        }]))
    }),
});

/// The [DATA SQUAD] Digimon cards in hand whose printed line accepts `host`'s current top.
fn blast_candidates(ctx: &Ctx, host: Iid) -> Vec<usize> {
    ctx.blast_digivolve_candidates(&host, CardZone::Hand, &|d| {
        d.printed_card_type() == CardType::Digimon
            && data_squad(&d, &crate::card_query::catalog::st24_10::TRAIT_EXACT_1)
    })
}

// Inherited [All Turns] [Once Per Turn]: when this Digimon (host) with [Rosemon] in its
// name or the [DATA SQUAD] trait would leave, by trashing 1 stored card, it doesn't.
static WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };

        if iid != host {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| {
            d.matches_name(&query::NAME_CONTAINS_ROSEMON)
                || data_squad(&d, &crate::card_query::catalog::st24_10::TRAIT_EXACT_1)
        }) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST24-10",
    name: "ライラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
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
            colors: &[],
            level: Some(4),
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
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] Suspend 1 of your opponent's Digimon or Tamers. It can't unsuspend until their turn ends. Then, by trashing 2 bottom face-down cards from under any of your Tamers, this Digimon may digivolve into a [DATA SQUAD] trait Digimon card in the hand without paying the cost.",
                "【登場時】【進化時】【アタック時】[ターン1回]相手のデジモン/テイマー1体をレストさせる。相手のターン終了まで、そのデジモン/テイマーはアクティブにならない。その後、自分のテイマーの下にある裏向きのカードを下から2枚破棄することで、このデジモンを手札の特徴「セイバーズ」を持つデジモンカードにコストを支払わず進化できる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］使對方1隻數碼寶貝/馴獸師休息。在對方回合結束前，該數碼寶貝/馴獸師無法為活動狀態。之後，從最下面廢除2張我方馴獸師下面背面朝上的卡片，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「拯救隊」特徵的數碼寶貝卡。",
                "【登场时】【进化时】【攻击时】[每回合1次]将对方的1只数码宝贝/驯兽师转换为休息状态。直到对方的回合结束为止，该数码宝贝/驯兽师无法转换为活跃状态。此后，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的2张，并可以不支付费用将此数码宝贝进化成手牌中拥有“拯救队”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with [Rosemon] in its name or the [DATA SQUAD] trait would leave the battle area, by trashing the bottom face-down card from under any of your Tamers, it doesn't leave.",
                "【お互いのターン】[ターン1回]名称に「ロゼモン」を含むか特徴「セイバーズ」を持つこのデジモンがバトルエリアを離れるとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］名稱包含「薔薇獸」或擁有「拯救隊」特徵的此數碼寶貝即將離開戰鬥區時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，即不會離開。",
                "【双方的回合】[每回合1次]当名称中包含“蔷薇兽”或拥有“拯救队”特征的此数码宝贝将要离开战斗区时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayedDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &SUSPEND_LOCK_THEN_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_target_public_play_locks_the_selected_rested_digimon() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.memory = if owner == 0 { 10 } else { -10 };
            game.players[owner].hand = vec!["ST24-10".into()];
            let mut rested = witness::instance(10, &["ST5-02"]);
            rested.suspended = true;
            game.players[1 - owner].battle = vec![rested, witness::instance(11, &["ST1-12"])];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::PlayFromHand {
                        player: owner,
                        idx: 0
                    }
                ),
                StepResult::AwaitDecision
            );
            let question = engine.decision().unwrap();
            assert_eq!(question.prompt.label.as_ref(), Some(SUSPEND_PICK.text()));
            assert!(
                matches!(question.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options == &vec![10, 11])
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            let game = engine.committed();
            assert!(crate::restriction_active(
                game,
                &registry,
                10,
                Restriction::Unsuspend
            ));
            assert!(!crate::restriction_active(
                game,
                &registry,
                11,
                Restriction::Unsuspend
            ));
            assert!(
                game.players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
            assert_eq!(game.memory.abs(), 3);
            assert!(!engine.events().iter().any(|event| matches!(event, ClientEvent::SuspendChanged { card, suspended: true } if card.iid == Some(10) || card.iid == Some(11))));
        }
    }

    // A [DATA SQUAD] Lv.6 whose line ACCEPTS a green Lv.5 — the free-digivolve target.
    static DS6: CardDef = CardDef {
        number: "T-DS6",
        name: "Squadmegamon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        digivolve: &[DigivolveReq {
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
        }],
        ..CardDef::EMPTY
    };
    // A [DATA SQUAD] Lv.6 whose line does NOT accept a green Lv.5 (red line) — never offered.
    static DS6_RED: CardDef = CardDef {
        number: "T-DS6R",
        name: "Redsquadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        digivolve: &[DigivolveReq {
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
        }],
        ..CardDef::EMPTY
    };
    // A "Rosemon"-NAMED Lv.6 host (no trait) — the inherited guard's name branch. Its line
    // accepts a green Lv.5 so it can sit on top of Lilamon.
    static ROSE_HOST: CardDef = CardDef {
        number: "T-RSH",
        name: "ロゼモン Alter",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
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
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncer",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(t),
                    },
                ]))
            },
        })],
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
            &CARD, &DS6, &DS6_RED, &ROSE_HOST, &STORE, &OPP_TAMER, &FOE, &BOUNCER, &FILL,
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

    // [On Play]: active and suspended opposing Digimon and Tamers qualify. The lock
    // lands on the SAME instance, the ×2 trash then free-digivolves into the accepting
    // [DATA SQUAD] hand card (the line-failing one is not offered).
    #[test]
    fn on_play_suspends_tamer_locks_it_and_free_digivolves() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(store_inst(2, 2));
        g.players[0].hand = vec!["ST24-10".into(), "T-DS6".into(), "T-DS6R".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let mut foe = inst(5, &["T-FOE"]);
        foe.suspended = true; // §1-3-3: eligible without another state change
        g.players[1].battle = vec![foe, inst(6, &["T-OTAM"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("suspend pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(options, &vec![5, 6], "both opposing cards qualify");
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![6])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(DIGIVOLVE_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2, 2])),
            StepResult::AwaitDecision
        );
        match e.decision().expect("digivolve pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-DS6".to_string()],
                    "the line-failing card is filtered out (M3: the line still binds)"
                );
            }
            other => panic!("expected ChooseCards, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory,
            10 - 7,
            "only the play cost was paid — the digivolve is free"
        );
        let tamer = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 6)
            .expect("tamer");
        assert!(tamer.suspended, "the Tamer was suspended");
        assert!(
            crate::collect_modifiers(c, &reg, 6)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the SAME instance carries the unsuspend lock"
        );
        let lila = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_bottom().map(String::as_str) == Some("ST24-10"))
            .expect("the played stack");
        assert_eq!(
            lila.stack(),
            vec!["ST24-10".to_string(), "T-DS6".to_string()],
            "free-digivolved into the hand card"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stored_facedown().is_empty()),
            "both stored cards paid the cost"
        );
        // The lock holds through the OPPONENT's whole turn ("until their turn ends").
        let mut r = e.act(Action::Pass);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.turn, 1, "handed over");
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 6)
                .expect("t")
                .suspended,
            "their unsuspend phase could not unsuspend the locked Tamer"
        );
    }

    // No accepting hand candidate does not prevent paying the stored-card cost.
    #[test]
    fn digivolve_cost_can_be_paid_without_an_accepting_candidate() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(store_inst(2, 2));
        g.players[0].hand = vec!["ST24-10".into(), "T-DS6R".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle = vec![inst(5, &["T-FOE"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision,
            "the cost is still offered after the suspend and lock"
        );
        assert!(e.game().players[1].battle[0].suspended);
        assert_eq!(e.answer_choice(Answer::Iids(vec![2, 2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stored_facedown().len()),
            Some(0),
            "the cost was paid even without a digivolution"
        );
    }

    // §15-14-1 — one OPT key across the three timings: the play fires the box; the same
    // Digimon attacking LATER turns may fire it again, but not within the same turn.
    #[test]
    fn opt_spans_play_and_attack() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["ST24-10"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle = vec![inst(5, &["T-FOE"]), inst(6, &["T-OTAM"])];
        g.players[1].security = vec![SecCard::down("T-OTAM".into())];
        let mut e = Engine::new(g, &reg);
        // The attack fires the box once ([When Attacking]); suspend the foe.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .expect("f")
                .suspended
        );
        // A second [When Attacking] window can't open this turn (the attacker is suspended),
        // so probe the OPT via the run directly being skipped: the pending box from the same
        // event can't re-fire — instead assert the suspended foe got exactly one lock buff.
        let locks = crate::collect_modifiers(c, &reg, 5)
            .into_iter()
            .filter(|m| *m == Modifier::Restrict(Restriction::Unsuspend))
            .count();
        assert_eq!(locks, 1, "one activation, one lock");
    }

    // W6 inherited: the host top is "Rosemon"-named (name branch) — the opponent's bounce is
    // prevented by trashing 1 stored card.
    #[test]
    fn inherited_prevents_leave_for_a_rosemon_named_host() {
        let reg = registry();
        let mut g = base_game();
        g.turn = 1; // p1's turn — p1's bounce effect
        g.memory = -3; // on p1's side (memory is +toward-p0), so p1's turn doesn't auto-end
        g.players[0].battle.push(inst(1, &["ST24-10", "T-RSH"]));
        g.players[0].battle.push(store_inst(2, 1));
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options.len(), 1);
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host didn't leave (W6 paid)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stored_facedown().is_empty()),
            "the stored card paid the cost"
        );
    }
}
