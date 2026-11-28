//! BT25-060 Rebootmon（リブートモン） — Digimon / Green·White / Lv.6 / DP 12000 / play 12 / God/Appmon form /
//!   God attribute / [Reboot] type.
//! Digivolve: 緑 Lv.5から4; 全 極から4 (rainbow circle; no color restriction).
//! [Effect]
//!   ＜Security A. +1＞ ＜Reboot＞ ＜Link +1＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] By linking 1 [Appmon] trait Digimon card
//!     from your hand or this Digimon's digivolution cards to this Digimon without paying the
//!     cost, 1 of your Digimon may unsuspend.
//!   [All Turns] [Once Per Turn] When this Digimon gets linked or unsuspends, until your turn
//!     ends, this Digimon gains ＜Piercing＞ and ＜Blocker＞, and your opponent's Digimon effects
//!     don't affect it.
//! (ja) ≪Sアタック+1≫≪再起動≫≪リンク+1≫【進化時】【アタック時】[ターン1回]自分の手札かこの
//!   デジモンの進化元から、特徴「アプモン」を持つデジモンカード1枚をこのデジモンにコストを
//!   支払わずリンクさせることで、自分のデジモン1体をアクティブにできる。【お互いのターン】
//!   [ターン1回]このデジモンがリンクしたときかアクティブになったとき、自分のターン終了まで、
//!   このデジモンは≪貫通≫と≪ブロッカー≫を得て、相手のデジモンの効果を受けない。
//! Inherited / Security: (none)
//!
//! References: Q6357, Q6358-Q6363, §1-3-3, §1-3-9, §15-14-1, §15-7, §2-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_060::LINK_GATE;
use crate::decision::prompt::catalog::bt25_060::LINK_PICK;
use crate::decision::prompt::catalog::bt25_060::UNSUSPEND_PICK;

/// effect[0]: by linking an [Appmon] Digimon card (hand / own digivolution cards) to this
/// Digimon for free, 1 of your Digimon may unsuspend.
static LINK_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| !matches!(ctx.event.clone(), Event::Attacking { iid, .. } if ctx.self_iid.clone() != Some(iid.clone())),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LINK_GATE),
        payment: CostPlan::One(CostPart::LinkHandOrSelfDigivolutionFree {
            accept: |d| crate::card_query::catalog::bt25_060::TRAIT_EXACT_1.matches(&d),
            prompt: &LINK_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            // §1-3-3: an already-active Digimon remains a legal choice.
            let suspended = ctx.all_digimons(Filter::your_digimon());
            if !suspended.is_empty()
                && let Some(target) = ctx
                    .pick_from_iids_prompt(suspended, 0, 1, &UNSUSPEND_PICK)?
                    .first()
                    .cloned()
            {
                ops.push(Op::Unsuspend { iid: target });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// effect[1] `[All Turns][OPT]`: this Digimon got linked or unsuspended → until your turn ends
/// it gains ＜Piercing＞ + ＜Blocker＞ and the opponent's Digimon effects don't affect it.
fn linked_or_unsuspended_power_up(ctx: &Ctx) -> RunResult {
    let is_self = match ctx.event.clone() {
        Event::Linked { ref members } => members
            .iter()
            .any(|m| Some(m.host.clone()) == ctx.self_iid.clone()),
        Event::Unsuspended { ref members } => members
            .iter()
            .any(|m| Some(m.iid.clone()) == ctx.self_iid.clone()),
        _ => false,
    };
    if !is_self {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "until your turn ends": on your own turn that is THIS turn; on the opponent's turn the
    // grant must survive the coming transition and expire at the end of YOUR next turn.
    let dur = if ctx.game.turn() == ctx.controller {
        Duration::ThisTurn
    } else {
        Duration::UntilNextTurn
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::Piercing,
            duration: dur.clone(),
        },
        Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::Blocker,
            duration: dur.clone(),
        },
        Op::GrantImmunity {
            targets: vec![me],
            immunity: Immunity::OpponentDigimonEffects,
            duration: dur,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-060",
    name: "リブートモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::White],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 極, cost 4. Form is a trait.
        DigivolveReq {
            traits: &["極"],
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REBOOT],
    attribute: Attribute::God,
    form: Form::AppGod,
    app_fusion: &[
        AppFusionReq {
            link_card: "シャットモン",
            from_name: "ブートモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ブートモン",
            from_name: "シャットモン",
            cost: 0,
        },
    ],
    properties: &[
        Property::SecurityAttack(1),
        Property::Reboot,
        Property::LinkPlus(1),
    ],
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
                "[When Digivolving] [When Attacking] [Once Per Turn] By linking 1 [Appmon] trait Digimon card from your hand or this Digimon's digivolution cards to this Digimon without paying the cost, 1 of your Digimon may unsuspend.",
                "【進化時】【アタック時】[ターン1回]自分の手札かこのデジモンの進化元から、特徴「アプモン」を持つデジモンカード1枚をこのデジモンにコストを支払わずリンクさせることで、自分のデジモン1体をアクティブにできる。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌中或從此數碼寶貝的進化元中，使1張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值與此數碼寶貝連線，我方1隻數碼寶貝可置為活動狀態。",
                "【进化时】【攻击时】[每回合1次]可从我方手牌中或此数码宝贝的进化源中，不支付费用将1张拥有“应用兽”特征的数码宝贝卡牌与此数码宝贝链接，并可以将我方的1只数码宝贝转换为活跃状态。",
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
                "[All Turns] [Once Per Turn] When this Digimon gets linked or unsuspends, until your turn ends, this Digimon gains ＜Piercing＞ and ＜Blocker＞, and your opponent's Digimon effects don't affect it.",
                "【お互いのターン】[ターン1回]このデジモンがリンクしたときかアクティブになったとき、自分のターン終了まで、このデジモンは≪貫通≫と≪ブロッカー≫を得て、相手のデジモンの効果を受けない。",
                "【雙方回合】［每回合1次］此數碼寶貝連線時或為活動狀態時，在我方回合結束前，此數碼寶貝獲得《貫通》和《格擋》、不受對方數碼寶貝的效果影響。",
                "【双方的回合】[每回合1次]当此数码宝贝进行链接时或转换为活跃状态时，直到我方的回合结束为止，此数码宝贝获得《贯通》和《阻挡者》效果，且不受到对方数码宝贝的效果影响。",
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
                stages: &LINK_UNSUSPEND_STAGES,
            },
        ),
        Effect::new(
            When::AnyLinkedOrUnsuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| linked_or_unsuspended_power_up(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.5 digivolve source.
    static GRN5: CardDef = CardDef {
        number: "T-GRN5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An [Appmon] Digimon card WITH ＜Link＞ (condition: [Appmon] trait host) — a legal link.
    static APP_LINK: CardDef = CardDef {
        number: "T-APPL",
        name: "Applinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 2000,
        ..CardDef::EMPTY
    };
    // An [Appmon] Digimon card WITHOUT ＜Link＞ — NOT a candidate (Q6357).
    static APP_NOLINK: CardDef = CardDef {
        number: "T-APPN",
        name: "Appnolinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // A p0 driver Tamer: [Main] suspends then unsuspends iid 1 (a real transition pair).
    static CYCLER: CardDef = CardDef {
        number: "T-CYC",
        name: "Cyclemon",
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
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Suspend {
                            iid: ctx.game.test_reference(1),
                        },
                        crate::OpData::Unsuspend {
                            iid: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &GRN5, &APP_LINK, &APP_NOLINK, &CYCLER, &FILL])
    }

    fn has_kw(g: &Game, reg: &Registry, iid: crate::Iid, p: Property) -> bool {
        crate::collect_modifiers(g, reg, iid).contains(&Modifier::Keyword(p))
    }

    // [When Digivolving]: the free link fires, the suspended ally unsuspends, and the link half
    // of the [All Turns] box grants ＜Piercing＞/＜Blocker＞/immunity — one activation total.
    #[test]
    fn when_digivolving_links_free_unsuspends_and_powers_up() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-GRN5"], false));
        g.players[0].battle.push(inst(2, &["T-FILL"], true)); // the unsuspend target
        g.players[0].hand = vec!["BT25-060".into(), "T-APPL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-APPL".to_string()],
                        "only the ＜Link＞ card"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![1, 2],
                        "active and suspended allies are candidates"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory,
            10 - 4,
            "only the digivolve line cost 4 — the link was free"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(
            host.links().contains(&"T-APPL".to_string()),
            "the link attached"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the ally unsuspended"
        );
        assert!(
            has_kw(c, &reg, 1, Property::Piercing),
            "＜Piercing＞ granted by the link half"
        );
        assert!(has_kw(c, &reg, 1, Property::Blocker), "＜Blocker＞ granted");
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "the immunity granted"
        );
    }

    // Q6357: an [Appmon] Digimon card WITHOUT ＜Link＞ is not a candidate — with only that in
    // hand the whole by-cost clause is silently skipped.
    #[test]
    fn no_link_keyword_card_is_not_offered() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-GRN5"], false));
        g.players[0].hand = vec!["BT25-060".into(), "T-APPN".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle,
            "no ＜Link＞-having candidate → no gate, no pause (Q6357)"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().is_empty()),
            "nothing linked"
        );
    }

    // The unsuspend half fires alone (the [All Turns] box, no link involved), and the shared
    // OPT key blocks a second fire in the same turn.
    #[test]
    fn unsuspend_half_fires_alone_with_one_opt_key() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-060"], true));
        g.players[0].battle.push(inst(2, &["T-CYC"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            has_kw(c, &reg, 1, Property::Piercing),
            "the unsuspend half fired"
        );
        let piercing_count = crate::collect_modifiers(c, &reg, 1)
            .iter()
            .filter(|m| **m == Modifier::Keyword(Property::Piercing))
            .count();
        // Cycle again the same turn: the OPT key is spent — no second grant.
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        let piercing_after = crate::collect_modifiers(c, &reg, 1)
            .iter()
            .filter(|m| **m == Modifier::Keyword(Property::Piercing))
            .count();
        assert_eq!(
            piercing_after, piercing_count,
            "[Once Per Turn] — the second unsuspend did not stack another grant"
        );
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    fn selection_b_pick(chosen: Option<crate::Iid>) -> Answer {
        Answer::Iids(chosen.into_iter().collect())
    }

    #[test]
    fn selection_b_paid_link_allows_active_unsuspend_and_decline() {
        let plain = &crate::cards::card_st1_03::CARD;
        // GRN5 and APP_LINK are explicit source/payment fixtures; the handler and ally are formal cards.
        let registry = Registry::new(vec![&CARD, plain, &GRN5, &APP_LINK, &APP_NOLINK]);
        for chosen in [Some(2), Some(3), None] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[GRN5.number], false),
                selection_b_instance(2, &[plain.number], false),
                selection_b_instance(3, &[plain.number], true),
            ];
            game.players[0].hand = vec![CARD.number.into(), APP_LINK.number.into()];
            game.players[0].deck = vec![plain.number.into(); 3];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(LINK_PICK.text()) {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    } else if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        saw = true;
                        selection_b_options(d, &[1, 2, 3]);
                        selection_b_pick(chosen)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(saw);
            assert_eq!(engine.game().memory, 6);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1 && i.links().iter().any(|c| c == APP_LINK.number))
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != Some(3)))
            );
        }
    }
}
