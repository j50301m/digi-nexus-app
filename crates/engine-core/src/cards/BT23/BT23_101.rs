//! BT23-101 Hudiemon（フーディエモン） — Digimon / Green·Yellow / Lv.4 / DP 7000 / play 7 / Champion / Free /
//!   [Insectoid]/[Hudie]/[CS].
//! Digivolve: Green·Yellow Lv.3: Cost 5. [Special Digivolution Condition] [Digivolve] Lv.3 w/[CS]
//!   trait: Cost 4. [Digivolve] While you have 4 or more [Hudie] trait Tamers, [Erika Mishima]:
//!   Cost 3.
//! [Effect]
//!   ＜Alliance＞
//!   [On Play] [When Digivolving] You may play 1 play cost 5 or lower [CS] trait card from your hand
//!     without paying the cost. Then, to 1 of your opponent's Digimon, give -3000 DP for the turn
//!     for each of your [Hudie] trait Digimon.
//!   [When Attacking] [Once Per Turn] By returning 1 of your [CS] trait Tamers to the hand, activate
//!     1 of this Digimon's [On Play] effects.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q5389 — digivolving from a Tamer played this turn still can't attack that turn (summoning
//!   sickness). Q5571 — the DP reduction targets EXACTLY 1 opponent Digimon. Q5572 — a card played
//!   by the [On Play]/[When Digivolving] resolves its own [On Play] only AFTER this whole effect
//!   (incl. the "then" debuff) resolves. Q5573 — 0-DP deletions from the debuff happen simultaneously
//!   at the end. Q6708-Q6712 — the Tamer-source digivolve family.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_101::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt23_101::PLAY_PICK;
use crate::decision::prompt::catalog::bt23_101::RETURN_GATE;
use crate::decision::prompt::catalog::bt23_101::RETURN_PICK;

/// "1 play cost 5 or lower [CS] trait card" — the free-play candidate (any card type).
fn cs_le5(d: LiveCard<'_>) -> bool {
    d.is_play_cost_at_most(5) && crate::card_query::catalog::bt23_101::TRAIT_EXACT_1.matches(&d)
}

/// "While you have 4 or more [Hudie] trait Tamers" — the conditional Erika line gate.
fn four_hudie_tamers(pctx: &PersistentCtx) -> bool {
    pctx.game
        .battle(pctx.controller)
        .filter(|i| {
            top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| {
                d.is_tamer() && crate::card_query::catalog::bt23_101::TRAIT_EXACT_2.matches(&d)
            })
        })
        .count()
        >= 4
}

/// `[On Play][When Digivolving]`: optionally play a play-cost-≤5 [CS] card free, then -3000 DP ×
/// your [Hudie] Digimon count to 1 opponent Digimon for the turn.
fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "You may play 1 play cost 5 or lower [CS] trait card from your hand without paying the cost."
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(cs_le5))
        .map(|(i, _)| i)
        .collect();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        if let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?
            .first()
            && let Some(&hand_index) = cands.get(pos)
        {
            ops.push(Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index: hand_index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    if ops.is_empty() {
        debuff_after_play(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| debuff_after_play(ctx)))
    }
}

fn debuff_after_play(ctx: &Ctx) -> RunResult {
    let count = ctx
        .all_digimons(
            Filter::your_digimon().with_trait(&crate::card_query::catalog::bt23_101::TRAIT_EXACT_2),
        )
        .len() as i32;
    if count == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -3000 * count,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[When Attacking][Once Per Turn]`: by returning 1 of your [CS] Tamers to the hand, activate 1 of
/// this Digimon's [On Play] effects.
const WHEN_ATTACKING_REACTIVATE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnFieldToHand {
        candidates: |ctx| {
            let Some(_me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // The "by returning 1 of your [CS] trait Tamers to the hand" cost candidates.
            let tamers: Vec<Iid> = ctx
                .game
                .battle(ctx.controller)
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                        d.is_tamer()
                            && crate::card_query::catalog::bt23_101::TRAIT_EXACT_1.matches(&d)
                    })
                })
                .map(|i| i.iid())
                .collect();
            // §15-7 "by" cost is optional; unpayable (no Tamer) = skipped entirely.
            if tamers.is_empty() {
                return Vec::new();
            }
            tamers
        },
        prompt: &RETURN_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
            target_iid: me,
            invocation: EffectInvocation {
                as_this_effect: None,

                all_boxes: false,
                under_card: None,
                optional: false,
            },
            when: When::OnPlay,
            include_under: false,
            only_bottom: false,
            only_top_under: false,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT23-101",
    name: "フーディエモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed "Green·Yellow Lv.3 cost 5" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[CS] trait: Cost 4.
        DigivolveReq {
            level: Some(3),
            cost: 4,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::INSECTOID,
        crate::TypeTrait::HUDIE,
        crate::TypeTrait::CS,
    ],
    // "While you have 4 or more [Hudie] trait Tamers, [Erika Mishima]: Cost 3" — a Tamer-source
    // conditional line (BT22-081 precedent; engine F2 suppresses only the board observers).
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: Some("御島エリカ"),
        from_name_contains: None,
        from_pred: None,
        cost: 3,
        condition: four_hudie_tamers,
    }],
    properties: &[Property::Alliance],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 play cost 5 or lower [CS] trait card from your hand without paying the cost. Then, to 1 of your opponent's Digimon, give -3000 DP for the turn for each of your [Hudie] trait Digimon.",
                "【登場時】【進化時】自分の手札から、特徴に「CS」を持つ登場コスト5以下のカード1枚をコストを支払わずに登場できる。その後、ターン終了まで、相手のデジモン1体を特徴に「フーディエ」を持つ自分のデジモン1体ごとに、DP-3000。",
                "【登場時】【進化時】從我方手牌中，1張擁有「CS」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。之後，在回合結束前，我方每有1隻擁有「蝴蝶」特徵的數碼寶貝，對方1隻數碼寶貝的DP值-3000。",
                "【登场时】【进化时】可以从我方的手牌中，不支付费用登场1张拥有“CS”特征且登场费用不高于5的卡牌。此后，直到回合结束为止，我方场上每存在1只拥有“Hudie”特征的数码宝贝，对方1只数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By returning 1 of your [CS] trait Tamers to the hand, activate 1 of this Digimon's [On Play] effects.",
                "【アタック時】[ターンに1回]特徴に「CS」を持つ自分のテイマー1体を手札に戻すことで、このデジモンの【登場時】効果1つを発揮する。",
                "【攻擊時】［每回合1次］將我方1隻擁有「CS」特徵的馴獸師放回手牌，並發揮此數碼寶貝1項【登場時】效果。",
                "【攻击时】[每回合1次]可将我方1张拥有“CS”特征的驯兽师放回到手牌中，并发动此数码宝贝的1个【登场时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WHEN_ATTACKING_REACTIVATE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HUDIE_CS4: CardDef = CardDef {
        number: "T-HC4",
        name: "HudieCsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::HUDIE, crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static CS_TAMER: CardDef = CardDef {
        number: "T-CST",
        name: "CSTamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static ERIKA: CardDef = CardDef {
        number: "T-ERI",
        name: "御島エリカ",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::HUDIE, crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static HUDIE_TAMER: CardDef = CardDef {
        number: "T-HT",
        name: "HudieTamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::HUDIE],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OPS",
        name: "OppSmallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: play a [Hudie]/[CS] cost-4 Digimon free, then -3000 × your [Hudie] Digimon count
    // (Hudiemon itself + the just-played one = 2 → -6000) to 1 opponent Digimon.
    #[test]
    fn on_play_plays_cs_then_debuffs_per_hudie() {
        let reg = Registry::new(vec![&CARD, &HUDIE_CS4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-101".into(), "T-HC4".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HC4")),
            "the [CS] cost-4 card was played for free"
        );
        // [Hudie] Digimon after the play: Hudiemon + HudieCsmon = 2 → -6000 (Q5571 single target).
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            20000 - 6000,
            "-3000 × 2 [Hudie] Digimon"
        );
    }

    // [When Digivolving]: the identical play+debuff body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_plays_cs_then_debuffs_per_hudie() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &HUDIE_CS4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC3"], false));
        g.players[0].hand = vec!["BT23-101".into(), "T-HC4".into()];
        g.players[0].deck = vec!["T-SRC3".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HC4")),
            "the [CS] cost-4 card was played for free"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            20000 - 6000,
            "-3000 × 2 [Hudie] Digimon"
        );
    }

    // [When Attacking][OPT]: return the [CS] Tamer to the hand → re-activate the [On Play] box
    // Decline replaying the returned Tamer, then debuff the other opponent Digimon.
    #[test]
    fn when_attacking_returns_tamer_and_reactivates_on_play() {
        let reg = Registry::new(vec![&CARD, &CS_TAMER, &OPP, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-101"], false)); // entered a prior turn — may attack
        g.players[0].battle.push(inst(3, &["T-CST"], false)); // the [CS] Tamer cost
        g.players[1].battle.push(inst(10, &["T-OPS"], true)); // suspended — the attack target
        g.players[1].battle.push(inst(11, &["T-OPP"], false)); // the debuff target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&RETURN_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&RETURN_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&3) {
                        e.answer_choice(Answer::Iids(vec![3])) // the Tamer cost pick
                    } else {
                        e.answer_choice(Answer::Iids(vec![11])) // the debuff target
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(saw_gate, "the [When Attacking] cost gate was offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-CST".to_string()),
            "the Tamer returned to the hand"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "…and left the field"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            20000 - 3000,
            "the re-activated [On Play] debuffed -3000 × 1 [Hudie] (Hudiemon itself)"
        );
    }

    // The conditional Erika line: with 4 [Hudie] Tamers the Tamer-source digivolve is legal at cost
    // 3; with only 3 it is not offered.
    #[test]
    fn erika_line_requires_four_hudie_tamers() {
        let reg = Registry::new(vec![&CARD, &ERIKA, &HUDIE_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(5, &["T-ERI"], false)); // Erika (a [Hudie] Tamer herself)
        g.players[0].battle.push(inst(6, &["T-HT"], false));
        g.players[0].battle.push(inst(7, &["T-HT"], false));
        g.players[0].hand = vec!["BT23-101".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        let digivolve = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 5,
        };
        {
            // Only 3 [Hudie] Tamers → the conditional line is dormant.
            let e = Engine::new(g.clone(), &reg);
            assert!(
                !legal_actions(e.committed(), &reg)
                    .expect("board query settles")
                    .contains(&digivolve),
                "3 [Hudie] Tamers: the Erika line is not available"
            );
        }
        g.players[0].battle.push(inst(8, &["T-HT"], false)); // the 4th [Hudie] Tamer
        let mut e = Engine::new(g, &reg);
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&digivolve),
            "4 [Hudie] Tamers: the Erika line is live"
        );
        let mut r = e.act(digivolve);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the [When Digivolving] play gate
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("on field");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT23-101"),
            "digivolved from Erika"
        );
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-ERI"),
            "the Tamer became a dv card"
        );
        assert_eq!(c.memory, 5 - 3, "the conditional line cost 3 was paid");
    }
}
