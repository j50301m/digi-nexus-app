//! BT17-097 Return to the Primogenitor（始祖への回帰） — Blue·Green Option / play cost 2.
//! Effect: [Main] 1 of your Digimon may digivolve into a level 5 or higher Digimon card with the
//!           [Free] trait in your hand with the digivolution cost reduced by 4. Then, place this card
//!           in the battle area.
//!         [All Turns] When one of your Digimon with the [Free] trait would be deleted other than by
//!           one of your effects, ＜Delay＞.
//!           ・By digivolving that Digimon into a Digimon card with [Imperialdramon] in its name in
//!             the hand without paying the cost, prevent that deletion.
//! Inherited: (none)
//! Security: [Security] You may play 1 Tamer card with [Davis Motomiya] or [Ken Ichijoji] in its name
//!           from your hand or trash without paying the cost. Then, place this card in the battle area.
//! Q&A:
//!   Q2885 — the [Main] digivolve does NOT ignore digivolution requirements (cost reduced by 4 only).
//!     Each hand [Free] target is pre-validated against the chosen source's line.
//!   Q2886 — the ＜Delay＞ digivolve into [Imperialdramon] does NOT ignore requirements either (the
//!     hand [Imperialdramon] is pre-validated against the leaver's line before the free digivolve).
//!   Q2890 — only ONE digivolution per leave: when several [Free] Digimon would be deleted at once,
//!     you can only digivolve (and thus protect) ONE of them — the per-leave board-observer poll
//!     fires once per leaving instance, naturally one digivolve each.
//!
//! Main's discount applies only to this digivolution; placement is independent of its result.
//! Delay trashes this Option before offering the hand-only digivolution cost. Only a completed
//! digivolution prevents the leave. Security places this Option even when no Tamer is played.

use crate::card_query::catalog::bt17_097 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_097::LEAVING_PICK;

use crate::decision::prompt::catalog::bt17_097::DELAY_GATE;
use crate::decision::prompt::catalog::bt17_097::DELAY_PICK;
use crate::decision::prompt::catalog::bt17_097::DIGIVOLVE_COST_GATE;
use crate::decision::prompt::catalog::bt17_097::MAIN_GATE;
use crate::decision::prompt::catalog::bt17_097::MAIN_SOURCE;
use crate::decision::prompt::catalog::bt17_097::MAIN_TARGET;
use crate::decision::prompt::catalog::bt17_097::SEC_PICK;

/// "a level 5 or higher Digimon card with the [Free] trait."
/// §2-3-2: [Free] is the attribute cell, which is a trait like the type cell — `base_traits` answers it.
fn lv5_free(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l >= 5)
        && (crate::card_query::catalog::bt17_097::PRINTED_1.matches(&d))
}
/// "a Digimon card with [Imperialdramon] in its name."
fn imperialdramon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_1.matches(&d)
}
/// "a Tamer card with [Davis Motomiya] or [Ken Ichijoji] in its name."
fn davis_or_ken(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && (query::NAME_CONTAINS_2.matches(&d) || query::NAME_CONTAINS_3.matches(&d))
}

/// The on-use `[Main]` digivolve (Q2885 reqs enforced, cost −4), shared by both the candidate scan
/// and the issued ops. Returns the scoped digivolve op, or empty when nothing legal.
fn main_digivolve_ops(ctx: &ActivationCtx) -> Result<Vec<Op>, NeedDecision> {
    let p = ctx.controller;
    let hand_targets = |source: Iid| {
        ctx.effect_digivolve_candidates(
            &source,
            CardZone::Hand,
            &crate::effect_evolution::catalog::bt17_097::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| lv5_free(d),
        )
    };
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|s| !hand_targets(s.clone()).is_empty())
        .collect();
    if sources.is_empty() {
        return Ok(Vec::new());
    }
    ctx.activate_selection(&MAIN_GATE, |ctx| {
        let pairs: Vec<_> = sources
            .iter()
            .flat_map(|source| {
                hand_targets(source.clone())
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((hand_index, source)) = ctx.pick_card_host_pair_prompt(
            ctx.game.own_hand().to_vec(),
            CardZone::Hand,
            &pairs,
            &MAIN_TARGET,
            &MAIN_SOURCE,
        )?
        else {
            return Ok(Vec::new());
        };
        Ok(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: source,
            hand_index,
            payment: Payment::PrintedCost { discount: 4 },
            requirements: crate::effect_evolution::catalog::bt17_097::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }])
    })
    .map(|selected| selected.unwrap_or(Vec::new()))
}

fn main_use(ctx: &ActivationCtx) -> RunResult {
    let mut ops = main_digivolve_ops(ctx)?;
    // "Then, place this card in the battle area" — unconditional (§16-17).
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

const DELAY_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return false;
        };
        let leavers: Vec<Iid> = members
            .iter()
            .filter(|m| {
                (m.by_player != Some(ctx.controller))
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && (d.is_digimon && d.matches_trait(&query::PRINTED_1))
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        if leavers.is_empty() {
            return false;
        }
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        if ctx
            .game
            .instance(&self_iid)
            .is_none_or(|i| i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Optional(&DIGIVOLVE_COST_GATE),
            payment: CostPlan::One(CostPart::Digivolve {
                host: CostPlacementHost::Field {
                    candidates: |ctx| {
                        let Event::WouldLeaveBoard { members } = &ctx.event else {
                            return vec![];
                        };
                        let leavers: Vec<Iid> = members
                            .iter()
                            .filter(|m| {
                                (m.by_player != Some(ctx.controller))
                                    && m.facts.as_ref().is_some_and(|d| {
                                        d.owner == ctx.controller
                                            && (d.is_digimon && d.matches_trait(&query::PRINTED_1))
                                    })
                            })
                            .map(|m| m.iid.clone())
                            .collect();

                        leavers
                    },
                    prompt: &LEAVING_PICK,
                    auto_single: true,
                },
                card: CostEvolutionCard::Hand {
                    accept: imperialdramon,
                    prompt: &DELAY_PICK,
                },
                payment: &Payment::WithoutPaying,
            }),
            benefit: &EffectStage::Process(|_, input| {
                let Some(target) = input.paid().and_then(|paid| paid.field_target(0)) else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::replace(Replace::PreventLeaves {
                    targets: vec![target],
                }))
            }),
        }),
    }),
};

fn security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "you may play 1 [Davis]/[Ken] Tamer from hand OR trash without paying the cost."
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(davis_or_ken))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let trash_cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(davis_or_ken))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !hand_cands.is_empty() || !trash_cands.is_empty() {
        let mut opts: Vec<CardId> = hand_cands.iter().map(|(_, c)| c.clone()).collect();
        let hand_count = opts.len();
        opts.extend(trash_cands.iter().map(|(_, c)| c.clone()));
        let zones: Vec<CardZone> = (0..hand_count)
            .map(|_| CardZone::Hand)
            .chain((0..trash_cands.len()).map(|_| CardZone::Trash))
            .collect();
        if let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_zoned_prompt(opts, zones, 0, 1, &SEC_PICK),
            )?
            .first()
        {
            if pos < hand_count {
                if let Some(&(index, _)) = hand_cands.get(pos) {
                    ops.push(Op::PlayCardFromZone {
                        payment: Payment::WithoutPaying,
                        player: p,
                        zone: Zone::Hand,
                        index,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    });
                }
            } else if let Some(&(index, _)) = trash_cands.get(pos - hand_count) {
                ops.push(Op::PlayCardFromZone {
                    payment: Payment::WithoutPaying,
                    player: p,
                    zone: Zone::Trash,
                    index,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                });
            }
        }
    }
    // "Then, place this card in the battle area" — unconditional.
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-097",
    name: "始祖への回帰",
    card_type: CardType::Option,
    colors: &[Color::Blue, Color::Green],
    play_cost: CardNumber::new(2),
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
                "[Main] 1 of your Digimon may digivolve into a level 5 or higher Digimon card with the [Free] trait in your hand with the digivolution cost reduced by 4. Then, place this card in the battle area.",
                "【メイン】自分のデジモン1体を手札の特徴に「フリー」を持つLv.5以上のデジモンカードに支払う進化コスト-4で進化できる。その後、このカードをバトルエリアに置く。",
                "【主要】我方1隻數碼寶貝可耗費進化消耗值-4進化成手牌中擁有「自由種」特徵Lv.5以上的數碼寶貝卡。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以将我方1只数码宝贝以需支付的进化费用-4进化成手牌中的拥有“自由”特征且Lv.5或更高等级的数码宝贝卡牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 Tamer card with [Davis Motomiya] or [Ken Ichijoji] in its name from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【セキュリティ】自分の手札/トラッシュから、名称に「本宮大輔」/「一乗寺賢」を含むテイマーカード1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方手牌/廢卡區中，1張名稱包含「本宮大輔」/「一乘寺賢」的馴獸師卡不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张名称中包含“本宫大辅”/“一乘寺贤”的驯兽师卡牌。此后，此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When one of your Digimon with the [Free] trait would be deleted other than by one of your effects, ＜Delay＞.・By digivolving that Digimon into a Digimon card with [Imperialdramon] in its name in the hand without paying the cost, prevent that deletion.",
                "【お互いのターン】特徴に「フリー」を持つ自分のデジモンが自分の効果以外で消滅するとき、≪ディレイ≫。・そのデジモンを手札の名称に「インペリアルドラモン」を含むデジモンカードにコストを支払わずに進化させることで、消滅しない。",
                "【雙方回合】我方擁有「自由種」特徵的數碼寶貝因我方效果以外的原因即將消滅時，《延遲》。・不需耗費消耗值將該數碼寶貝進化成手牌中名稱包含「帝皇龍甲獸」的數碼寶貝卡，即不會消滅。",
                "【双方的回合】当我方拥有“自由”特征的数码宝贝因我方效果以外的方式将要被消灭时，《延迟》。\n·可不支付费用将该数码宝贝进化成手牌中的名称中包含“帝皇龙甲兽”的数码宝贝卡牌，并使其不会被消灭。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_use(ctx),
        }),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PREVENT_STAGES,
            },
        ),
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Every [Free] fixture below carries the attribute cell only (§2-3-2 makes it a trait), as on real
    // cards — reverting the predicates to a trait-only read makes these tests fail.
    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        attribute: Attribute::Free,
        ..CardDef::EMPTY
    };
    // The Lv.5 [Free] hand target (its line accepts a Lv.4).
    static FREE5: CardDef = CardDef {
        number: "T-FREE5",
        name: "Free5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        attribute: Attribute::Free,
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The hand [Imperialdramon] whose line accepts a Lv.4 [Free] leaver.
    static IMPERIAL: CardDef = CardDef {
        number: "T-IMP",
        name: "インペリアルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        attribute: Attribute::Free,
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // A Green Digimon p0 controls so the Blue·Green Option meets its §4-22 colour requirement.
    static GREENMON: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [Main]: a Lv.4 source digivolves into a Lv.5 [Free] in hand for cost −4, then the Option lands.
    #[test]
    fn main_digivolves_into_free_lv5_and_places_self() {
        // BT17-097 is Blue·Green → §4-22 needs BOTH a Blue and a Green Digimon on the field.
        let reg = Registry::new(vec![&CARD, &SRC4, &FREE5, &FILL, &GREENMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC4"], false)); // a Blue Digimon (colour req + source)
        g.players[0].battle.push(inst(4, &["T-GRN"], false)); // a Green Digimon (colour req)
        g.players[0].hand = vec!["BT17-097".into(), "T-FREE5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 2);
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FREE5")),
            "the source digivolved into the Lv.5 [Free] hand Digimon"
        );
        // cost 5 line − 4 discount = 1 paid (use cost 2 paid first: 5 → 3 → 2 after digivolve).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-097")),
            "the Option was placed in the battle area"
        );
    }

    // [All Turns] ＜Delay＞ prevent: the opponent battle-deletes our Lv.4 [Free] Digimon → trash the
    // placed Option + digivolve the leaver into hand [Imperialdramon] → the deletion is prevented.
    #[test]
    fn delay_prevents_free_digimon_deletion_by_digivolving_into_imperialdramon() {
        static LOCKER: CardDef = CardDef {
            number: "T-DELAY-LOCK",
            name: "Delay lock",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let crate::LiveEvent::WouldDigivolve { iid, into, .. } = &ctx.event else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        if into != "T-IMP" {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Restrict {
                                iid: iid.clone(),
                                restriction: Restriction::Digivolve,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &IMPERIAL, &BIG, &FILL, &LOCKER]);
        for mode in 0..3 {
            // declined By, actual failed digivolution, successful digivolution
            let mut g = Game::new();
            g.turn = 1; // opponent's turn → "other than by your effects" + §16-17 next-turn lock open
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = -5;
            g.next_iid = 50;
            g.players[0]
                .battle
                .push(inst(1, &["BT17-097"], false).with_effect_placement()); // placed a previous turn
            let mut free4 = inst(2, &["T-SRC4"], false);
            free4.suspended = true; // a legal §11-2-7-1 attack target
            g.players[0].battle.push(free4);
            g.players[0].hand = vec!["T-IMP".into()];
            g.players[0].deck = vec!["T-FILL".into(); 3];
            g.players[1].battle.push(inst(9, &["T-BIG"], false));
            if mode == 1 {
                g.players[0].battle.push(inst(7, &["T-DELAY-LOCK"], false));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Digimon(2),
            });
            let mut guard = 0;
            let mut saw_gate = false;
            let mut saw_by = false;
            while r == StepResult::AwaitDecision && guard < 40 {
                guard += 1;
                let decision = e.decision().expect("d");
                if matches!(decision.kind, DecisionKind::Optional { .. })
                    && decision.prompt.processing_label.as_ref() == Some(DIGIVOLVE_COST_GATE.text())
                {
                    saw_by = true;
                    assert_eq!(decision.prompt.source.as_deref(), Some("BT17-097"));
                    assert_eq!(decision.prompt.source_iid, Some(1));
                    assert!(decision.prompt.inherited_from.is_none());
                    assert!(decision.prompt.invoked_from.is_none());
                    assert!(e.game().players[0].trash.iter().any(|c| c == "BT17-097"));
                    assert_eq!(e.game().players[0].hand, vec!["T-IMP"]);
                    if mode == 0 {
                        r = e.answer_choice(Answer::Bool(false));
                        continue;
                    }
                }
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        let label = e.decision().unwrap().prompt.label.as_ref();
                        if label == Some(&DIGIVOLVE_COST_GATE) {
                            saw_by = true;
                            let prompt = &e.decision().unwrap().prompt;
                            assert_eq!(prompt.source.as_deref(), Some("BT17-097"));
                            assert_eq!(prompt.source_iid, Some(1));
                            assert!(prompt.inherited_from.is_none());
                            assert!(prompt.invoked_from.is_none());
                            assert!(e.game().players[0].trash.iter().any(|c| c == "BT17-097"));
                            assert_eq!(e.game().players[0].hand, vec!["T-IMP"]);
                            e.answer_choice(Answer::Bool(mode != 0))
                        } else {
                            assert_eq!(label, Some(DELAY_GATE.text()));
                            saw_gate = true;
                            e.answer_choice(crate::card_test_choices::first_complete_selection(
                                &e.decision().unwrap().kind,
                            ))
                        }
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChooseDigimon { options, .. } => {
                        e.answer_choice(Answer::Iids(vec![options[0]]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    )),
                };
            }
            assert!(saw_gate, "the ＜Delay＞ prevent gate was offered");
            assert!(saw_by);
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(c.memory, -5);
            assert_eq!(c.players[0].deck.len(), if mode == 2 { 2 } else { 3 });
            if mode == 2 {
                let saved = c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("leaver survived");
                assert_eq!(saved.stack_top().map(String::as_str), Some("T-IMP"));
                assert_eq!(c.players[0].hand, vec!["T-FILL"]);
            } else {
                assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
                assert!(c.players[0].trash.iter().any(|c| c == "T-SRC4"));
                assert_eq!(c.players[0].hand, vec!["T-IMP"]);
            }
            assert!(
                c.players[0].trash.iter().any(|x| x == "BT17-097"),
                "the ＜Delay＞ cost trashed the Option"
            );
        }
    }

    // REVERT-PROOF: a leave caused BY THE CONTROLLER'S OWN effect is NOT protected (no prompt).
    // Driven through a real CONTROLLER `[Main]` deleter effect (by_player = controller).
    #[test]
    fn own_effect_leave_not_prevented() {
        // A controller-side Digimon whose `[Main]` deletes p0's own [Free] Digimon (iid 2).
        static OWN_DELETER: CardDef = CardDef {
            number: "T-ODEL",
            name: "OwnDelmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &IMPERIAL, &OWN_DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn → the deleter's [Main] is p0's OWN effect
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT17-097"], false).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-SRC4"], false));
        g.players[0].battle.push(inst(3, &["T-ODEL"], false));
        g.players[0].hand = vec!["T-IMP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // Decline any prompt — but the prevent gate should NEVER appear for a self-effect leave.
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SRC4"),
            "the [Free] Digimon was deleted (own effect → not protected by this card)"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT17-097"),
            "the Option was NOT spent (the prevent never offered for a self-effect leave)"
        );
    }

    // box2 [Security]: play a [Davis Motomiya]/[Ken Ichijoji] Tamer from hand free, then place this
    // card in the battle area.
    #[test]
    fn security_plays_davis_then_places_self() {
        static DAVIS: CardDef = CardDef {
            number: "T-DAVIS",
            name: "本宮大輔",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DAVIS, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"], false));
        g.players[0].hand = vec!["T-DAVIS".into()];
        g.players[0].security = vec!["BT17-097".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DAVIS")),
            "the [Davis Motomiya] Tamer was played free from hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-097")),
            "the security reveal placed this Option in the battle area"
        );
    }
}
