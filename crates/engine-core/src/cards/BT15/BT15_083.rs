//! BT15-083 Matt Ishida（石田ヤマト） — Tamer / Blue / play 3.
//! [Effect] [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Gabumon] or [Garurumon]
//!   in its name among them to the hand. Return the rest to the bottom of the deck.
//!   [Your Turn] When one of your Digimon's effects adds cards to your hand, by suspending this
//!   Tamer, gain 1 memory.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q2582 — even when an effect gives you AND trashes 1 card (net-zero hand size), the [Your Turn]
//!   effect STILL activates (it fires per effect-driven hand-add op, not on a net change).
//!
//! References: §15-7.

use crate::card_query::catalog::bt15_083 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt15_083::GROUP_NAMED_CARD;

use crate::decision::prompt::catalog::bt15_083::ADD_NAME_PICK;
use crate::decision::prompt::catalog::bt15_083::SUSPEND_GATE;

/// "[Gabumon] or [Garurumon] in its name" — a NAME match (alias-aware contains), never a trait.
fn gabumon_or_garurumon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_GABUMON) || d.matches_name(&query::NAME_CONTAINS_GARURUMON)
}

fn on_play_reveal_add(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let name_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, gabumon_or_garurumon);
            let to_hand_offsets = if name_offsets.is_empty() {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_NAMED_CARD.clone()),
                        eligible: name_offsets,
                        min: 1,
                        max: 1,
                    }],
                    &ADD_NAME_PICK,
                )?
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

const ON_HAND_ADD_SUSPEND_GAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::CardAddedToHand { player, .. } = ctx.event.clone() else {
            return false;
        };
        if player != ctx.controller {
            return false; // "adds cards to YOUR hand"
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7: suspend-self cost — unavailable if already suspended / can't suspend / declined.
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
            let Event::CardAddedToHand { .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT15-083",
    name: "石田ヤマト",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Gabumon] or [Garurumon] in its name among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「ガブモン」/「ガルルモン」を含むカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「加布獸」/「加魯魯獸」的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“加布兽”/“加鲁鲁兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                "[Your Turn] When one of your Digimon's effects adds cards to your hand, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】自分のデジモンの効果で自分の手札が増えたとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】因為我方數碼寶貝的效果增加我方手牌時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当我方手牌因我方数码宝贝的效果而增加时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
                run: |ctx| on_play_reveal_add(ctx),
            },
        ),
        Effect::staged(
            When::CardAddedToHand,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_HAND_ADD_SUSPEND_GAIN_STAGES,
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

    static GARURU: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Digimon whose [Main] effect draws 1 (an effect-driven hand-add → fires the [Your Turn] box).
    static DRAWER: CardDef = CardDef {
        number: "T-DRW",
        name: "Drawmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: c.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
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

    // [On Play]: reveal top 3, add the [Garurumon]-named card to hand, the rest to the deck bottom.
    #[test]
    fn on_play_reveals_and_adds_named_card() {
        let reg = Registry::new(vec![&CARD, &GARURU, &OTHER]);
        let mut g = game();
        g.players[0].hand = vec!["BT15-083".into()];
        // deck top 3 (tail = top): GARURU(o0), OTHER(o1), OTHER(o2).
        g.players[0].deck = vec!["T-OTH".into(), "T-OTH".into(), "T-GARU".into()];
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
                DecisionKind::ChooseGrouped { .. } | DecisionKind::ChooseCards { .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GARU"),
            "[Garurumon] added to hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-OTH"),
            "the rest not added to hand"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-OTH"),
            "the rest went to the deck bottom"
        );
    }

    // [On Play]: no [Gabumon]/[Garurumon] among the top 3 → nothing is added; all 3 return to bottom.
    #[test]
    fn on_play_no_match_adds_nothing() {
        let reg = Registry::new(vec![&CARD, &OTHER]);
        let mut g = game();
        g.players[0].hand = vec!["BT15-083".into()];
        g.players[0].deck = vec!["T-OTH".into(), "T-OTH".into(), "T-OTH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = resume_with_reveal_order(&mut e, Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-OTH"),
            "nothing added to hand"
        );
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-OTH").count(),
            3,
            "all 3 returned"
        );
    }

    // [Security]: play this Tamer without paying the cost.
    #[test]
    fn security_plays_matt_free() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK83",
            name: "Attackmon83",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 10;
        g.players[1].battle.push(inst(1, &["T-ATK83"], false));
        g.players[0].security = vec!["BT15-083".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT15-083")),
            "Matt Ishida played from security for free"
        );
    }

    // [Your Turn]: an effect-driven hand-add → by suspending Matt, gain 1 memory.
    #[test]
    fn hand_add_offers_suspend_for_memory() {
        let reg = Registry::new(vec![&CARD, &DRAWER, &OTHER]);
        let mut g = game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["BT15-083"], false)); // Matt (unsuspended)
        g.players[0].battle.push(inst(2, &["T-DRW"], false)); // a drawer to add to hand
        g.players[0].deck = vec!["T-OTH".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
            r = e.answer_choice(Answer::Bool(true)); // pay the suspend gate
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Matt suspended (paid)"
        );
        assert!(crate::memory_from(c, 0) > before, "gained 1 memory");
    }

    // [Your Turn]: declining the suspend gate → no memory, Matt not suspended.
    #[test]
    fn declining_suspend_gains_nothing() {
        let reg = Registry::new(vec![&CARD, &DRAWER, &OTHER]);
        let mut g = game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["BT15-083"], false));
        g.players[0].battle.push(inst(2, &["T-DRW"], false));
        g.players[0].deck = vec!["T-OTH".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the suspend cost
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Matt not suspended"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before,
            "no memory gained (the suspend cost was declined)"
        );
    }
}
