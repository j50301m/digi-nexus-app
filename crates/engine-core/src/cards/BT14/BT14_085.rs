//! BT14-085 Mimi Tachikawa（太刀川ミミ） — Tamer / Green / play 3.
//! [Effect] [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Vegetation],
//!   [Plant] or [Fairy] in one of its traits among them to the hand. Return the rest to the bottom of
//!   the deck.
//!   [Your Turn] When an effect suspends a Digimon, by suspending this Tamer, gain 1 memory.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q2458 — the [Your Turn] reactor fires even when an OPPONENT's effect suspends an OPPONENT's
//!   Digimon (the text says "a Digimon", any side).
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7.

use crate::card_query::catalog::bt14_085 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_085::ADD_PROMPT;
use crate::decision::prompt::catalog::bt14_085::SUSPEND_GATE;

/// 「特徴に「植物型」/「妖精型」を含む」デジモンカード
fn veg_plant_fairy_digimon(r: &RevealedCard) -> bool {
    r.is_digimon_card()
        && (r.matches_trait(&query::TRAIT_CONTAINS_VEGETATION)
            || r.matches_trait(&query::TRAIT_CONTAINS_FAIRY))
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let hand_offset =
                pick_one_revealed_where(ctx, &revealed, veg_plant_fairy_digimon, &ADD_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(hand_offset.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// `[Your Turn]` — when an effect suspends a Digimon, by suspending this Tamer gain 1.
const ON_EFFECT_SUSPENDS_DIGIMON_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        if !members.iter().any(|m| m.by_effect && m.facts.is_digimon) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT14-085",
    name: "太刀川ミミ",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Vegetation], [Plant] or [Fairy] in one of its traits among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「植物型」/「妖精型」を含むデジモンカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張含有「植物型」/「妖精型」特徵的數碼寶貝卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张特征中包含“植物型”/“妖精型”的数码宝贝卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When an effect suspends a Digimon, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】効果でデジモンがレストしたとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】數碼寶貝因效果休息時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当数码宝贝因效果而转换为休息状态时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
                stages: &ON_EFFECT_SUSPENDS_DIGIMON_STAGES,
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

    static VEG: CardDef = CardDef {
        number: "T-VEG",
        name: "パルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VEGETATION],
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: reveal 3, add the [Vegetation] Digimon to hand; rest to deck bottom.
    #[test]
    fn on_play_adds_vegetation_digimon() {
        let reg = Registry::new(vec![&CARD, &VEG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT14-085".into()];
        // tail = top: revealed 3 = VEG(o0), FILL, FILL.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-VEG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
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
                DecisionKind::ChooseCards { options, .. } => {
                    let i = options.iter().position(|c| c == "T-VEG").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-VEG".to_string()),
            "[Vegetation] Digimon added to hand"
        );
    }

    // [Your Turn] (Q2458): an effect suspending a Digimon → by suspending Mimi, gain 1 memory.
    #[test]
    fn effect_suspend_gains_memory() {
        // A [Main] Digimon that suspends a chosen Digimon by effect.
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUS",
            name: "Susmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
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
                    run: |ctx| {
                        let t = ctx.pick_digimon(crate::FilterData::any_digimon(), false)?;
                        Ok(match t {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT14-085"], false)); // Mimi
        g.players[0].battle.push(inst(2, &["T-SUS"], false)); // the effect-suspender
        g.players[1].battle.push(inst(3, &["T-FILL"], false)); // a Digimon to suspend
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend Mimi to gain 1
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 6, "+1 from Mimi's effect-suspend reactor");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Mimi suspended as the cost"
        );
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK85",
        name: "Attackmon85",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [Security]: play Mimi Tachikawa for free.
    #[test]
    fn security_plays_mimi_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 10;
        g.players[1].battle.push(inst(1, &["T-ATK85"], false));
        g.players[0].security = vec!["BT14-085".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT14-085")),
            "Mimi played from security for free"
        );
    }
}
