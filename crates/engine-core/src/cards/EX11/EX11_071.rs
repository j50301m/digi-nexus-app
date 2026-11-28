//! EX11-071 Cool Boy（クールボーイ） — Tamer / White / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 [Omekamon] or [Omnimon (X Antibody)] and 1
//!     [Royal Knight] or [LIBERATOR] trait card among them to the hand. Return the rest to the bottom of
//!     the deck.
//!   [Main] By returning this Tamer to the bottom of the deck, you may play 1 play cost 4 or higher
//!     [Royal Knight] or [LIBERATOR] trait card from your hand with the play cost reduced by 2.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: Q1798, §15-7, §15-8-4, §4-1.

use crate::card_query::catalog::ex11_071 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex11_071::GROUP_ADD_OMEKAMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex11_071::GROUP_ADD_ROYAL_KNIGHT;

use crate::decision::prompt::catalog::ex11_071::ADD_TO_HAND;
use crate::decision::prompt::catalog::ex11_071::PLAY_GATE;
use crate::decision::prompt::catalog::ex11_071::PLAY_PICK;

/// [Omekamon] or [Omnimon (X Antibody)] by name (the group-A add).
fn omekamon_or_omnimon_x(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1) || d.matches_name(&query::NAME_EXACT_OMNIMON_X_ANTIBODY)
}

/// [Royal Knight] or [LIBERATOR] trait (the group-B add / the [Main] play pool).
fn royal_knight_or_liberator(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex11_071::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex11_071::TRAIT_EXACT_2.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last Vec element.
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // Group A: [Omekamon]/[Omnimon (X Antibody)] by name.
            let group_a: Vec<DeckOffset> = revealed_offsets_where(&reveal, omekamon_or_omnimon_x);
            // Group B: [Royal Knight]/[LIBERATOR]-trait cards — group-A members included (the
            // validator's per-card assignment keeps one card from filling both slots).
            let group_b: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, royal_knight_or_liberator);
            let a_n = group_a.len().min(1) as u8;
            let b_n = group_b.len().min(1) as u8;
            let to_hand = ctx.pick_grouped_from_revealed_prompt(
                &reveal,
                vec![
                    RevealGroup {
                        label: GroupLabel::Text(GROUP_ADD_OMEKAMON.clone()),
                        eligible: group_a,
                        min: a_n,
                        max: a_n,
                    },
                    RevealGroup {
                        label: GroupLabel::Text(GROUP_ADD_ROYAL_KNIGHT.clone()),
                        eligible: group_b,
                        min: b_n,
                        max: b_n,
                    },
                ],
                &ADD_TO_HAND,
            )?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Candidate hand cards: ≥4 play cost, [Royal Knight]/[LIBERATOR] trait, with their hand indices.
fn play_candidates(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.is_play_cost_at_least(4) && royal_knight_or_liberator(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[Main]`: by returning this Tamer to the bottom of the deck, you may play 1 ≥4-cost
/// [Royal Knight]/[LIBERATOR] hand card with the play cost reduced by 2.
const MAIN_RETURN_AND_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-8-4: an activation-type effect may be declared while its optional processing condition
        // (returning this Tamer) can be performed — §15-7-5 leaves the play's candidates to the
        // continuation. "may" → labeled gate first, then the mandatory pick.

        // Return THIS Tamer to the deck bottom (the cost), THEN play the chosen hand card (cost -2).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLAY_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the hand is read, and chosen from, on the post-cost board.
            let cands = play_candidates(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((hand_index, _)) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                )?
                .first()
                .and_then(|&pick| cands.get(pick).cloned())
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index: hand_index,
                payment: Payment::PrintedCost { discount: 2 },
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-071",
    name: "クールボーイ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 [Omekamon] or [Omnimon (X Antibody)] and 1 [Royal Knight] or [LIBERATOR] trait card among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「オメカモン」/「オメガモンX抗体」1枚と特徴に「ロイヤルナイツ」/「リベレイター」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張「奧米卡獸」/「奧米加獸X抗體」和1張擁有「皇家騎士」/「界放者」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张“奥米卡兽”/“奥米加兽X抗体”和1张拥有“皇家骑士”/“界放者”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By returning this Tamer to the bottom of the deck, you may play 1 play cost 4 or higher [Royal Knight] or [LIBERATOR] trait card from your hand with the play cost reduced by 2.",
                "【メイン】このテイマーをデッキの下に戻すことで、自分の手札から、特徴に「ロイヤルナイツ」/「リベレイター」を持つ登場コスト4以上のカード1枚を支払う登場コスト-2で登場できる。",
                "【主要】將此馴獸師放回卡組下面，從我方手牌中，1張擁有「皇家騎士」/「界放者」特徵登場消耗值4以上的卡片耗費登場消耗值-2即可登場。",
                "【主要】可将此驯兽师放回到卡组的最下方，并可以从我方的手牌中，以需支付的登场费用-2登场1张拥有“皇家骑士”/“界放者”特征且登场费用为4或更多的卡牌。",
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
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN_RETURN_AND_PLAY_STAGES,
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

    // An [Omekamon]-name card (group A).
    static OMEKAMON: CardDef = CardDef {
        number: "T-OME",
        name: "オメカモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Royal Knight]-trait card (group B / the [Main] play target, ≥4 cost).
    static RK: CardDef = CardDef {
        number: "T-RK",
        name: "Royalナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.card_type, CardType::Tamer);
        assert_eq!(CARD.colors, &[Color::White]);
        assert_eq!(CARD.play_cost, 3);
    }

    // [On Play]: add an [Omekamon] AND a [Royal Knight] card to hand; the vanilla returns to the deck.
    #[test]
    fn on_play_adds_omekamon_and_royal_knight() {
        let reg = Registry::new(vec![&CARD, &OMEKAMON, &RK, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX11-071".into()];
        // Deck top→down: OMEKAMON (offset 0), RK (offset 1), vanilla (offset 2 = deck front).
        g.players[0].deck = vec!["T-VAN".into(), "T-RK".into(), "T-OME".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let picks: Vec<usize> =
                        groups.iter().flat_map(|g| g.eligible.clone()).collect();
                    e.answer_choice(Answer::Indices(picks))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OME"),
            "[Omekamon] added to hand"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RK"),
            "[Royal Knight] card added to hand"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-VAN"),
            "the rest returned to the deck"
        );
    }

    // [Security] (effect index 2): the checked Tamer plays itself for free — and its own [On Play]
    // then reveals the top 3 of the deck.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &VANILLA, &OMEKAMON, &RK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-VAN"]));
        g.players[0].security = vec![SecCard::down("EX11-071".into())];
        g.players[0].deck = vec!["T-VAN".into(); 3]; // no add candidate among them
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Indices(vec![0, 1, 2])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-071")),
            "Cool Boy entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert!(
            c.players[0].hand.is_empty(),
            "nothing among the revealed 3 qualified to be added"
        );
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // [Main]: return Cool Boy to the deck bottom → play a ≥4-cost [Royal Knight] card (cost -2).
    #[test]
    fn main_returns_self_and_plays_royal_knight_discounted() {
        let reg = Registry::new(vec![&CARD, &RK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // enough for RK (cost 12) minus 2 = 10
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-071"])); // Cool Boy on the field
        g.players[0].hand = vec!["T-RK".into()]; // the ≥4-cost [Royal Knight] to play
        g.players[0].deck = vec!["T-RK".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // Cool Boy left the battle area (returned to deck bottom) …
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Cool Boy returned to the deck"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("EX11-071"),
            "Cool Boy at deck bottom"
        );
        // … and the [Royal Knight] entered the battle area.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RK")),
            "the [Royal Knight] card was played"
        );
        // memory: 10 - (12 - 2) = 0 (the -2 discount applied).
        assert_eq!(c.memory, 0, "the play cost was reduced by 2");
    }

    // §15-7-5 (裁決 99): with no ≥4-cost [Royal Knight]/[LIBERATOR] hand card the play has no
    // candidate, but that is the BENEFIT — the gate still opens, and declining costs nothing.
    #[test]
    fn declining_the_gate_keeps_cool_boy_on_the_field() {
        let reg = Registry::new(vec![&CARD, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-071"]));
        g.players[0].hand = vec!["T-VAN".into()]; // not a ≥4-cost RK/LIBERATOR card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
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
            let d = e.decision().expect("d").clone();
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&PLAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the return cost was offered as a labeled gate");
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "declined — Cool Boy stays on the field"
        );
    }

    // …and taking it pays the cost in full even though nothing can be played.
    #[test]
    fn accepting_the_gate_pays_the_cost_with_nothing_to_play() {
        let reg = Registry::new(vec![&CARD, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-071"]));
        g.players[0].hand = vec!["T-VAN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the return cost really was paid"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("EX11-071"),
            "Cool Boy is at the deck bottom"
        );
        assert_eq!(c.memory, 10, "nothing was played, so no memory moved");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid in full — only the benefit had no candidate"
        );
    }
    // "Add 1 [Omekamon]/[Omnimon (X Antibody)]-name and 1 [Royal Knight]/[LIBERATOR]" over one reveal where a card eligible for BOTH slots sits on
    // TOP of the deck — the position a greedy pick grabs first. With a [Omekamon]/[Omnimon (X Antibody)]-name-only card right
    // behind it the reveal supports a max matching of 2 ("add as many as possible", the
    // Q1798-family read), so the one-card answer is an under-add the engine must re-ask,
    // and the two-card answer must land both cards in hand.
    #[test]
    fn overlap_reveal_forces_max_matching_adds() {
        static OV_DUAL: CardDef = CardDef {
            number: "T-OVDUAL",
            name: "オメガモンX抗体",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            traits: &[crate::TypeTrait::ROYAL_KNIGHT],
            ..CardDef::EMPTY
        };
        static OV_SAFE: CardDef = CardDef {
            number: "T-OVSAFE",
            name: "オメカモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            ..CardDef::EMPTY
        };
        static OV_FILL: CardDef = CardDef {
            number: "T-OVFILL",
            name: "Fillermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OV_DUAL, &OV_SAFE, &OV_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX11-071".into()];
        // offset 0 = deck top = the LAST element: the dual first, the safe card second.
        g.players[0].deck = vec!["T-OVFILL".into(), "T-OVSAFE".into(), "T-OVDUAL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut grouped_asks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { .. } => {
                    grouped_asks += 1;
                    if grouped_asks == 1 {
                        // The dual alone: both groups "look" satisfied, but the reveal
                        // supports two adds — this must be rejected.
                        e.answer_choice(Answer::Indices(vec![0]))
                    } else {
                        e.answer_choice(Answer::Indices(vec![0, 1]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(
            grouped_asks >= 2,
            "the one-card under-add must be rejected and re-asked"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OVDUAL".to_string()),
            "the dual-eligible card was added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OVSAFE".to_string()),
            "the second slot's card was added too"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OVFILL".to_string()),
            "the filler went back to the deck"
        );
    }

    // §15-8-4: an activation-type effect may be declared while its optional processing condition
    // (returning this Tamer) can be performed — the play's candidates do not gate the declaration.
    #[test]
    fn main_is_declarable_without_a_play_target() {
        let reg = Registry::new(vec![&CARD, &RK, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-071"]));
        g.players[0].hand = vec!["T-VAN".into()];
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "declarable with nothing to play"
        );
        g.players[0].hand.push("T-RK".into());
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 }))
        );
    }
}
