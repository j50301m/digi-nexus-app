//! EX6-064 Shu-Chong Wong（李小春） — Tamer / Yellow·Green / play cost 4.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Beast], [Beastkin],
//!     [Holy Beast] or [Cherub] trait among them to the hand. Return the rest to the bottom of the deck.
//!   [Your Turn] When an effect suspends one of your Digimon, by suspending this Tamer, 1 of your
//!     Digimon may digivolve into a Digimon card with the [Beastkin], [Holy Beast] or [Cherub] trait in
//!     the hand with the digivolution cost reduced by 2.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q3809 — the [Your Turn] digivolve does NOT ignore digivolution requirements (only the cost is
//!   reduced). Q3810 — the digivolving Digimon may be ANY of your Digimon (not only the one that was
//!   effect-suspended).

use crate::card_query::catalog::ex6_064 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_064::SOURCE_PICK;
use crate::decision::prompt::catalog::ex6_064::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex6_064::TARGET_PICK;

/// `[On Play]` reveal category: ANY card with [Beast]/[Beastkin]/[Holy Beast]/[Cherub].
fn beast_family(r: &RevealedCard) -> bool {
    r.matches_trait(&query::PRINTED_1)
        || r.matches_trait(&query::PRINTED_2)
        || r.matches_trait(&query::PRINTED_3)
        || r.matches_trait(&query::PRINTED_4)
}

/// The [Your Turn] digivolve-INTO target trait: a Digimon card with [Beastkin]/[Holy Beast]/[Cherub].
fn beastkin_holybeast_cherub(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && (crate::card_query::catalog::ex6_064::PRINTED_2.matches(&d)
            || crate::card_query::catalog::ex6_064::PRINTED_3.matches(&d)
            || crate::card_query::catalog::ex6_064::PRINTED_4.matches(&d))
}

/// `[On Play]`: reveal top 3, add 1 [Beast]/[Beastkin]/[Holy Beast]/[Cherub] card (mandatory when a
/// candidate exists), rest to the deck bottom.
fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            if revealed.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let chosen = pick_one_revealed(ctx, &revealed, beast_family)?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// The matching hand Digimon cards `src` can digivolve into, with their hand indices.
fn hand_targets_for(ctx: &Ctx, src: Iid) -> Vec<(usize, CardId)> {
    ctx.effect_digivolve_candidates(
        &src,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex6_064::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| beastkin_holybeast_cherub(&d),
    )
    .into_iter()
    .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
    .collect()
}

/// `[Your Turn]` `When::WhenSuspended`: an effect suspended one of your Digimon → by suspending this
/// Tamer, 1 of your Digimon may digivolve into a hand [Beastkin]/[Holy Beast]/[Cherub] Digimon, cost -2.
const ON_EFFECT_SUSPEND_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        if !members
            .iter()
            .any(|m| m.owner == ctx.controller && m.facts.is_digimon && m.by_effect)
        {
            return false;
        }
        // "by suspending this Tamer" — payable only while unsuspended.
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: the offer stands whenever the suspend cost is payable — whether a matching hand target
        // some Digimon accepts exists is read after the cost.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: sources and hand are read on the post-cost board.
            // 1) the digivolve source (Q3810: any of your Digimon that accepts SOME hand target).
            let source_cands: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|src| !hand_targets_for(ctx, src.clone()).is_empty())
                .collect();
            if source_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(source) = ctx
                .pick_from_iids_prompt(source_cands, 0, 1, &SOURCE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            // 2) the hand target that the chosen source accepts.
            let hand_cands = hand_targets_for(ctx, source.clone());
            let opts: Vec<CardId> = hand_cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((hand_index, _)) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &TARGET_PICK)?
                .first()
                .and_then(|&j| hand_cands.get(j))
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: source,
                hand_index,
                payment: Payment::PrintedCost { discount: 2 },
                requirements: crate::effect_evolution::catalog::ex6_064::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX6-064",
    name: "李小春",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow, Color::Green],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Beast], [Beastkin], [Holy Beast] or [Cherub] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「獣型」/「獣人型」/「聖獣型」/「智天使型」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「獸型」/「獸人型」/「聖獸型」/「智天使型」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“兽型”/“兽人型”/“圣兽型”/“智天使型”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When an effect suspends one of your Digimon, by suspending this Tamer, 1 of your Digimon may digivolve into a Digimon card with the [Beastkin], [Holy Beast] or [Cherub] trait in the hand with the digivolution cost reduced by 2.",
                "【自分のターン】効果で自分のデジモンがレストしたとき、このテイマーをレストさせることで、自分のデジモン1体を手札の特徴に「獣人型」/「聖獣型」/「智天使型」を持つデジモンカードに支払う進化コスト-2で進化できる。",
                "【我方回合】我方數碼寶貝因效果而休息時，使此馴獸師休息，我方1隻數碼寶貝可以耗費進化消耗值-2進化成手牌中擁有「獸人型」/「聖獸型」/「智天使型」特徵的數碼寶貝卡。",
                "【我方的回合】当我方的数码宝贝因效果转换为休息状态时，可将此驯兽师转换为休息状态，并可以将我方1只数码宝贝以需支付的进化费用-2进化成手牌中拥有“兽人型”/“圣兽型”/“智天使型”特征的数码宝贝卡牌。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_EFFECT_SUSPEND_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Holy Beast] Digimon — the [On Play] add candidate + the box1 hand target.
    static HOLYBEAST5: CardDef = CardDef {
        number: "T-HB5",
        name: "HolyBeast5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::HOLY_BEAST],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The Lv.4 green source top that HOLYBEAST5's line accepts (cost 3).
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Digimon whose [On Play] effect-suspends the controller's OTHER Digimon.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let target = ctx
                        .all_digimons(crate::FilterData::your_digimon())
                        .into_iter()
                        .find(|iid| ctx.self_iid.clone() != Some(iid.clone()));
                    match target {
                        Some(iid) => {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                                iid,
                            }]))
                        }
                        None => Ok(crate::OutcomeData::Nothing),
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: reveal 3, add the [Holy Beast] card, rest to the deck bottom.
    #[test]
    fn on_play_reveals_adds_beast_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &HOLYBEAST5, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX6-064".into()];
        // Deck top→down: HOLYBEAST5 (offset 0), PLAIN (1), PLAIN (2), then bottom filler.
        g.players[0].deck = vec![
            "T-PLN".into(), // deck bottom filler
            "T-PLN".into(), // revealed offset 2
            "T-PLN".into(), // revealed offset 1
            "T-HB5".into(), // revealed offset 0 (top)
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0])); // the single forced add
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HB5".to_string()),
            "added the [Holy Beast] card"
        );
        // The unadded revealed cards went to the deck BOTTOM (index 0 side).
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-PLN")
        );
    }

    // [Your Turn] box1: an effect suspends your Digimon → suspend the Tamer, digivolve GREEN4 (iid 2)
    // into the hand [Holy Beast] at line cost 3 − 2 = 1.
    #[test]
    fn box1_effect_suspend_digivolves_for_reduced_cost() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &HOLYBEAST5, &PLAIN, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-064"], false)); // the Tamer (unsuspended)
        g.players[0].battle.push(inst(2, &["T-G4"], false)); // the digivolve source (green Lv.4)
        g.players[0].hand = vec!["T-SUS".into(), "T-HB5".into()]; // suspender driver + digivolve target
        g.players[0].deck = vec!["T-PLN".into(); 3]; // §8-1-3 draw
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        // Play the suspender (cost 0) → its [On Play] effect-suspends GREEN4 (iid 2), firing box1.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The source pick: choose GREEN4 (iid 2) if offered, else the first option.
                    let pick = if options.contains(&2) {
                        2
                    } else {
                        options.first().copied().unwrap_or(0)
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The Tamer is suspended (the cost).
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer was suspended (the box1 cost)"
        );
        // GREEN4 digivolved into the hand [Holy Beast].
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-HB5"),
            "digivolved into [Holy Beast]"
        );
        // cost 3 − 2 = 1 paid (memory: before − 1).
        assert_eq!(c.memory, before - 1, "line cost 3 reduced by 2 → 1 paid");
    }

    #[test]
    fn declining_the_post_cost_digivolve_keeps_the_tamer_suspended_without_a_discount() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &HOLYBEAST5, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-064"], false));
        g.players[0].battle.push(inst(2, &["T-G4"], false));
        g.players[0].hand = vec!["T-SUS".into(), "T-HB5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { min: 0, .. }
                    if d.prompt.label.as_ref() == Some(&SOURCE_PICK) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate && guard < 20, "the post-cost choice was reached");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended)
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(1)
        );
        assert_eq!(
            c.next_digivolve_discount, 0,
            "a declined choice cannot discount a later digivolve"
        );
    }

    // §15-7-5: no [Beastkin]/[Holy Beast]/[Cherub] card in hand does not hide the gate — the suspend
    // cost is payable, so the offer stands, and accepting really suspends the Tamer for nothing.
    #[test]
    fn the_gate_is_offered_with_no_digivolve_target_in_hand() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &PLAIN, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-064"], false)); // the Tamer (unsuspended)
        g.players[0].battle.push(inst(2, &["T-G4"], false));
        // Only the suspender driver in hand — no [Beastkin]/[Holy Beast]/[Cherub] to digivolve into.
        g.players[0].hand = vec!["T-SUS".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SUSPEND_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate is offered with no digivolve target");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid (the Tamer suspended)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid in full — only the digivolve had no target"
        );
    }

    // [Security]: a checked Shu-Chong enters the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-ATK"], false));
        g.players[0].security = vec![SecCard::down("EX6-064".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["EX6-064".to_string()]),
            "Shu-Chong entered the field as a Tamer from security"
        );
    }
}
