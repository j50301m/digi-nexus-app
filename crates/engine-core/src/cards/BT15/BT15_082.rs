//! BT15-082 Sora Takenouchi（武之内空） — Tamer / Red / play 4.
//! [Effect] [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [All Turns] When a red Digimon card returns from your trash to the hand, by returning this Tamer
//!   to the hand, you may play 1 13000 DP or lower red Digimon card with [Avian], [Bird], [Beast],
//!   [Animal] or [Sovereign], other than [Sea Animal], in one of its traits from your hand without
//!   paying the cost. For each of your opponent's security cards, remove 2000 from this effect's
//!   playable card's DP maximum.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q2581 — "for each of your opponent's security cards, remove 2000 from this effect's playable
//!   card's DP maximum" means you must choose a Digimon whose DP is at most (13000 − 2000 × opponent's
//!   security count). e.g. 3 opponent security cards → 13000 − 6000 = a 7000-DP-or-less Digimon.
//!
//! - the red requirement reads printed colours of a HAND card (no live instance).
//!
//! References: §15-7, §6-2-1-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_082::PLAY_PICK;
use crate::decision::prompt::catalog::bt15_082::RETURN_GATE;

/// 「特徴に「鳥」/「獣」を含む赤のデジモンカード」 — Q3377: 「鳥」 covers 鳥型/ヒナ鳥型/巨鳥型/
/// 鳥竜型…, 「獣」 covers 獣型/獣人型/海獣型/聖獣型/四聖獣…
fn qualifies(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Red)
        && (crate::card_query::catalog::bt15_082::TRAIT_CONTAINS_1.matches(&d)
            || crate::card_query::catalog::bt15_082::TRAIT_CONTAINS_2.matches(&d))
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// The hand Digimon this Tamer may play, capped at `cap` DP, as (hand index, card).
fn play_cands(ctx: &Ctx, cap: i32) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| qualifies(d) && d.is_dp_at_most(cap))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

const ON_HAND_ADD_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::CardAddedToHand { player, .. } = ctx.event.clone() else {
            return false;
        };
        if player != ctx.controller {
            return false; // "returns from YOUR trash to YOUR hand"
        }
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7 cost = "by returning this Tamer to the hand", and §15-7-5 makes that the only test for
        // whether to ask: a hand with nothing under the DP cap does not withhold the gate. The play pick
        // then reads the post-bounce hand and finds nothing.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToHand),
        benefit: &EffectStage::Process(|ctx, _input| {
            let Event::CardAddedToHand { .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };
            let p = ctx.controller;
            let opp = 1 - p;

            // §15-8-3-7: the hand is read after this Tamer went back to it.
            // Q2581: DP maximum = 13000 − 2000 × opponent's LIVE security count (floored at 0).
            let opp_security = ctx.game.security_len(opp);
            let cap = 13000i32
                .saturating_sub(2000i32.saturating_mul(opp_security as i32))
                .max(0);
            let cands = play_cands(ctx, cap);
            // "you may play 1" — optional pick (0-or-1); §15-7-2: offered only once the bounce was
            // actually paid.
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let pick = ctx.for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?;
            let mut ops: Vec<Op> = Vec::new();
            if let Some(&pos) = pick.first()
                && let Some(&(hand_idx, _)) = cands.get(pos)
            {
                ops.push(Op::PlayCardFromZone {
                    player: p,
                    zone: Zone::Hand,
                    index: hand_idx,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT15-082",
    name: "武之内空",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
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
                "[All Turns] When a red Digimon card returns from your trash to the hand, by returning this Tamer to the hand, you may play 1 13000 DP or lower red Digimon card with [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in one of its traits from your hand without paying the cost. For each of your opponent's security cards, remove 2000 from this effect's playable card's DP maximum.",
                "【お互いのターン】自分のトラッシュから、赤のデジモンカードが手札に戻ったとき、このテイマーを手札に戻すことで、自分の手札から、特徴に「鳥」/「獣」を含む赤のDP13000以下のデジモンカード1枚をコストを支払わずに登場できる。相手のセキュリティ1枚ごとに、この効果で登場させるカードのDP上限-2000。",
                "【雙方回合】從我方廢卡區中，將紅色數碼寶貝卡放回手牌時，將此馴獸師放回手牌，並從我方手牌中，1張含有「鳥」/「獸」特徵紅色DP值13000以下的數碼寶貝卡不需耗費消耗值即可登場。對方安全區每有1張卡片，以此效果可登場的卡片DP值上限-2000。",
                "【双方的回合】当从我方的废弃区中，将红色数码宝贝卡牌放回到手牌中时，可将此驯兽师放回到手牌中，并可以从我方的手牌中，不支付费用登场1张特征中包含“鸟”/“兽”且DP不高于13000的红色数码宝贝卡牌。对方每持有1张安防卡牌，通过此效果登场卡牌的DP上限-2000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::CardAddedToHand,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_HAND_ADD_STAGES,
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

    // A red [Avian] Digimon with DP 5000 (the play candidate).
    static RED_AVIAN: CardDef = CardDef {
        number: "T-RAV",
        name: "RedAvianmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::AVIAN],
        ..CardDef::EMPTY
    };
    // A red [Bird] Digimon with DP 12000 (above a low cap, below 13000).
    static BIG_RED_BIRD: CardDef = CardDef {
        number: "T-BRB",
        name: "BigRedBirdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::BIRD],
        ..CardDef::EMPTY
    };
    // A Digimon whose [Main] effect moves a card from p0's trash to hand (the trigger driver).
    static RETURNER: CardDef = CardDef {
        number: "T-RET",
        name: "Returnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |c| {
                    // Return the first trash card to p0's hand → fires CardAddedToHand.
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveToHand {
                            player: c.controller,
                            zone: CardZone::Trash,
                            indices: vec![0],
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three_when_low() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2; // p0's POV: 2 (≤2) → 3
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-082"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3 from ≤2");
    }

    // [All Turns]: returning a card from trash → bounce Sora and play a red [Avian] from hand free.
    #[test]
    fn hand_add_bounces_sora_and_plays_red_avian_free() {
        let reg = Registry::new(vec![&CARD, &RED_AVIAN, &RETURNER, &FILLER]);
        let mut g = game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["BT15-082"])); // Sora
        g.players[0].battle.push(inst(2, &["T-RET"])); // the returner
        g.players[0].trash = vec!["T-FILL".into()]; // a card to pull to hand
        g.players[0].hand = vec!["T-RAV".into()]; // the red [Avian] to play
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()]; // 2 sec → cap 9000 (≥5000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay: return Sora
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Sora was bounced (the cost)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT15-082"),
            "Sora returned to hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RAV")),
            "the red [Avian] was played from hand for free"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-RAV"),
            "the played card left the hand"
        );
    }

    // Q2581: opponent's security count caps the playable card's DP — with 3 opp security the cap is
    // 13000 − 6000 = 7000, so a 12000-DP red Bird is not playable. §15-7-5: that is the BENEFIT's
    // problem, so the bounce gate is still offered; answering yes really bounces Sora and plays nothing.
    #[test]
    fn the_bounce_gate_is_offered_when_the_dp_cap_excludes_every_hand_card() {
        let reg = Registry::new(vec![&CARD, &BIG_RED_BIRD, &RETURNER, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT15-082"]));
        g.players[0].battle.push(inst(2, &["T-RET"]));
        g.players[0].trash = vec!["T-FILL".into()];
        g.players[0].hand = vec!["T-BRB".into()]; // 12000 DP — above the 7000 cap
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()]; // 3 sec → cap 7000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&RETURN_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&RETURN_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the bounce gate was offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Sora really was bounced (the cost was paid)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BRB"),
            "the 12000 Bird stayed in hand (over cap)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // With FEWER opponent security the same big Bird becomes playable: 0 opp security → cap 13000.
    #[test]
    fn lower_security_raises_the_cap() {
        let reg = Registry::new(vec![&CARD, &BIG_RED_BIRD, &RETURNER, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT15-082"]));
        g.players[0].battle.push(inst(2, &["T-RET"]));
        g.players[0].trash = vec!["T-FILL".into()];
        g.players[0].hand = vec!["T-BRB".into()];
        g.players[1].security = vec![]; // 0 sec → cap 13000 (≥12000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BRB")),
            "with 0 opp security the 12000 Bird is playable"
        );
    }

    // [Security]: play Sora for free.
    #[test]
    fn security_plays_sora_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT15-082".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT15-082")),
            "Sora played from security for free"
        );
    }

    // §15-7-2: "can't be returned to hand or deck by effects" (§15-1-3) leaves the bounce cost
    // unpaid — the play pick is never raised and the hand card stays put.
    #[test]
    fn a_blocked_bounce_never_offers_the_play() {
        let reg = Registry::new(vec![&CARD, &RED_AVIAN, &RETURNER, &FILLER]);
        let mut g = game();
        g.memory = 5;
        let mut sora = inst(1, &["BT15-082"]);
        sora.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::ReturnByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(sora);
        g.players[0].battle.push(inst(2, &["T-RET"]));
        g.players[0].trash = vec!["T-FILL".into()];
        g.players[0].hand = vec!["T-RAV".into()];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut labels: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                .cloned()
                .as_ref()
                .map(|l| l.en.to_string());
            let kind = d.kind.selection_kind().clone();
            if let Some(l) = label {
                labels.push(l);
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !labels.iter().any(|l| l == PLAY_PICK.en.as_ref()),
            "no play pick when the bounce cost cannot be paid: {labels:?}"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Sora stayed on the field"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RAV"),
            "the red [Avian] stayed in hand"
        );
    }
}
