//! BT24-034 Aegiomon（アイギオモン） — Digimon / Yellow / Lv.4 / DP 5000 / play 5 / Champion / Vaccine /
//!   [Shaman]/[Iliad]/[TS].
//! Digivolve: Yellow Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] [Elecmon]/Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   ＜Barrier＞
//!   [When Moving] [On Play] [When Digivolving] By adding your top security card to the hand, you
//!     may play 1 [TS] trait Tamer card from your hand without paying the cost. This effect can't
//!     play cards with the same name as any of your Tamers.
//! [Inherited]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!     card, it isn't deleted.)
//! Security: (none)
//! Q&A: Q5613 — the cost (add the top security card to hand) may be paid WITHOUT then playing a
//!   Tamer. Q6713 — a compound-name Tamer such as
//!   [BT24-085 Dan Yuki & Kanan Yuki] does not have the same name as [Dan Yuki].

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_034::COST_GATE;

use crate::decision::prompt::catalog::bt24_034::PLAY_PICK;

/// A [TS]-trait Tamer card.
fn ts_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && crate::card_query::catalog::bt24_034::TRAIT_EXACT_1.matches(&d)
}

/// Q6713 name-dedup: whether `def` shares a FULL name (printed or `also_named`, alias-aware on
/// both sides) with any of the controller's battle-area Tamers. Never a substring match — a
/// compound-name Tamer ("Dan Yuki & Kanan Yuki") does not block "Dan Yuki".
fn shares_name_with_own_tamer(ctx: &Ctx, def: LiveCard<'_>) -> bool {
    let tamers: Vec<Iid> = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    tamers
        .iter()
        .any(|t| ctx.game.shares_name_with_card(ctx.registry, t, def))
}

/// `[When Moving]`/`[On Play]`/`[When Digivolving]`: by adding the top security card to hand,
/// you may play 1 [TS] Tamer from hand free (no same-name-as-your-Tamers plays; Q5613 the cost
/// may be paid without playing).
/// The benefit half: play 1 [TS] Tamer out of the hand the paid cost produced (§15-1-6 — the
/// just-added security card is in the hand by now, no longer a card to predict).
fn play_ts_tamer_from_hand(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| ts_tamer(d) && !shares_name_with_own_tamer(ctx, d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // Q5613: the play half is independently optional — declining keeps the paid cost.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&pos) = ctx
        .for_play(
            p,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
        )?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&(index, _)) = cands.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: p,
        zone: Zone::Hand,
        index,
        payment: Payment::WithoutPaying, // "without paying the cost"
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

static ADD_SECURITY_THEN_PLAY_TAMER_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::AddOwnSecurityTopToHand),
    benefit: &EffectStage::Process(|ctx, _| play_ts_tamer_from_hand(ctx)),
});

pub static CARD: CardDef = CardDef {
    number: "BT24-034",
    name: "アイギオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Elecmon]/Lv.3 w/[TS] trait: Cost 2 (two lines).
        DigivolveReq {
            name_exact: Some("エレキモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Barrier],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1, 2],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Moving] [On Play] [When Digivolving]",
            "【移動時】【登場時】【進化時】",
            "【移動時】【登場時】【進化時】",
            "【移动时】【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[When Moving] [On Play] [When Digivolving] By adding your top security card to the hand, you may play 1 [TS] trait Tamer card from your hand without paying the cost. This effect can't play cards with the same name as any of your Tamers.",
            "【移動時】【登場時】【進化時】自分のセキュリティを上から1枚手札に加えることで、自分の手札から、特徴に「TS」を持つテイマーカード1枚をコストを支払わずに登場できる。この効果では、自分のテイマーと同じ名称のカードは登場できない。",
            "【移動時】【登場時】【進化時】從我方安全區最上面將1張卡片加入手牌，從我方手牌中，1張擁有「TS」特徵的馴獸師卡不需耗費消耗值即可登場。以此效果，和我方馴獸師相同名稱的卡片無法登場。",
            "【移动时】【登场时】【进化时】可将我方安防区最上方的1张卡牌加入手牌，并可以从我方的手牌中，不支付费用登场1张拥有“TS”特征的驯兽师卡牌。通过此效果无法登场与我方场上的驯兽师名称相同的卡牌。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::WhenMoving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ADD_SECURITY_THEN_PLAY_TAMER_STAGES,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ADD_SECURITY_THEN_PLAY_TAMER_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ADD_SECURITY_THEN_PLAY_TAMER_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TSTAM: CardDef = CardDef {
        number: "T-TST",
        name: "結城ダン",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // The Q6713 compound-name Tamer — NOT `also_named: ["結城ダン"]`.
    static COMPOUND: CardDef = CardDef {
        number: "T-CMP",
        name: "結城ダン＆結城カナン",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Yellow Lv.3 digivolve target for the printed line (cost 2).
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A helper whose [Main] moves a breeding Digimon to battle (the BT8-092 idiom) — drives
    // `Event::MovedToBattle` (`[When Moving]`) without a full unsuspend-phase turn cycle.
    static MOVE_TRIGGER: CardDef = CardDef {
        number: "T-TRIG",
        name: "Trigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveBreedingToBattle {
                            player: ctx.controller,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g
    }

    // [On Play]: pay the cost (top security → hand) and play the hand [TS] Tamer free.
    #[test]
    fn on_play_adds_security_and_plays_ts_tamer_free() {
        let reg = Registry::new(vec![&CARD, &TSTAM, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT24-034".into(), "T-TST".into()];
        g.players[0].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TST")),
            "the [TS] Tamer entered the field"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the top security card left the stack"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the former security card is in hand"
        );
        assert_eq!(
            c.memory, 3,
            "only Aegiomon's own play cost 5 was paid (the Tamer was free)"
        );
    }

    // Q5613: the cost may be paid while DECLINING the play.
    #[test]
    fn q5613_cost_without_play() {
        let reg = Registry::new(vec![&CARD, &TSTAM, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT24-034".into(), "T-TST".into()];
        g.players[0].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                // Yes to the COST gate, no to the PLAY gate.
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e.answer_choice(Answer::Bool(label.as_ref() == Some(&COST_GATE)))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(c.players[0].security.is_empty(), "the cost was still paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TST"),
            "the Tamer stayed in hand (Q5613: play declined)"
        );
    }

    // Name-dedup: a [Dan Yuki] already in play blocks playing another [Dan Yuki] — the pool is
    // empty, so no play gate is even offered.
    #[test]
    fn dedup_blocks_same_named_tamer() {
        let reg = Registry::new(vec![&CARD, &TSTAM, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-TST"])); // Dan Yuki on the field
        g.players[0].hand = vec!["BT24-034".into(), "T-TST".into()];
        g.players[0].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            assert_ne!(
                d.prompt.label.as_ref(),
                Some(GATED_PLAY_PICK_PROMPT.text()),
                "no play offer"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-TST"))
                .count(),
            1,
            "no second [Dan Yuki] was played"
        );
    }

    // Q6713: a compound-name [Dan Yuki & Kanan Yuki] on the field does NOT block [Dan Yuki] —
    // full-name comparison, never substring.
    #[test]
    fn q6713_compound_name_does_not_block() {
        let reg = Registry::new(vec![&CARD, &TSTAM, &COMPOUND, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-CMP"])); // Dan Yuki & Kanan Yuki
        g.players[0].hand = vec!["BT24-034".into(), "T-TST".into()];
        g.players[0].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TST")),
            "Q6713: [Dan Yuki] plays despite the compound-name Tamer"
        );
    }

    // The just-added security card itself is a legal play target — it is in the hand by the time
    // the play half runs.
    #[test]
    fn plays_the_just_added_security_card() {
        let reg = Registry::new(vec![&CARD, &TSTAM, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT24-034".into()];
        g.players[0].security = vec!["T-TST".into()]; // the top security card IS a [TS] Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TST")),
            "the security-added [TS] Tamer was played free"
        );
        assert!(c.players[0].security.is_empty());
    }

    // Static shape: three timing boxes + the special lines + printed/inherited ＜Barrier＞.
    #[test]
    fn static_shape() {
        let whens: Vec<When> = CARD.effects.iter().map(|e| e.when).collect();
        assert!(whens.contains(&When::WhenMoving));
        assert!(whens.contains(&When::OnPlay));
        assert!(whens.contains(&When::WhenDigivolving));
        assert!(CARD.properties.contains(&Property::Barrier));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("エレキモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 2)
        );
        // Inherited ＜Barrier＞ while buried.
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT24-034", "T-FILL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier));
    }

    // Box coverage: [When Moving] (effect[0], same body) — Aegiomon moving from the
    // breeding area to the battle area pays the security-add cost and plays the hand [TS] Tamer.
    #[test]
    fn when_moving_adds_security_and_plays_ts_tamer_free() {
        let reg = Registry::new(vec![&CARD, &TSTAM, &MOVE_TRIGGER, &FILL]);
        let mut g = base();
        g.players[0].breeding.push(inst(1, &["BT24-034"]));
        g.players[0].battle.push(inst(2, &["T-TRIG"]));
        g.players[0].hand = vec!["T-TST".into()];
        g.players[0].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TST")),
            "the [TS] Tamer entered the field"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the top security card left the stack"
        );
    }

    // Box coverage: [When Digivolving] (effect[2], same body) — digivolving into
    // Aegiomon pays the security-add cost and plays the hand [TS] Tamer.
    #[test]
    fn when_digivolving_adds_security_and_plays_ts_tamer_free() {
        let reg = Registry::new(vec![&CARD, &HOST3, &TSTAM, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-HOST3"]));
        g.players[0].hand = vec!["BT24-034".into(), "T-TST".into()];
        g.players[0].security = vec!["T-FILL".into()];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TST")),
            "the [TS] Tamer entered the field"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the top security card left the stack"
        );
    }

    // §15-1-6 / §3-1-2-2-1 (A−): the play list is read off the hand the paid cost PRODUCED — a
    // [TS] Tamer face down in security is not a candidate before it moves.
    #[test]
    fn the_play_list_never_reads_the_face_down_security_card() {
        let reg = Registry::new(vec![&CARD, &TSTAM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].hand = vec![];
        g.players[0].security = vec![SecCard::down("T-TST".into())];
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT24-034".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData {
            cost: ops, then, ..
        }) = CARD.effects[0].test_run(&ctx).expect("no pause")
        else {
            panic!("expected the two-step cost-then-play shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::MoveToHand {
                player: 0,
                zone: CardZone::Security,
                ..
            }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "on the pre-move board the hand is empty — the face-down security card is no candidate"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
