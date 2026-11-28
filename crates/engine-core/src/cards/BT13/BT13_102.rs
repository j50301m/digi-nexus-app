//! BT13-102 Keenan Crier（イクト） — Tamer / Purple / play 3
//! Traits: (none)
//! [Effect]
//!   [On Play] Your opponent may trash 1 Tamer card or Option card in their hand. If they don't,
//!     ＜Draw 1＞ and gain 1 memory.
//!   [Opponent's Turn] When an effect plays a Digimon, by suspending this Tamer, gain 1 memory.
//! [Inherited] (none)
//! [Security] Play this card without paying the cost.
//! Text override (Rule Changes ②, `docs/official-card-text-overrides.md`): the PRINT reads "gain 1
//! memory and ＜Draw 1＞"; official reordered the clause to fix the processing order (§15-1-2: a
//! single effect resolves in the ORDER WRITTEN, so the printed order IS the resolution order, not
//! typography), so the Effect above quotes the CURRENT text — `storage/cards.jsonl` still holds
//! the old print.
//!
//! References: Q2350, Q2351, Q2352.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_102::OPP_TRASH;
use crate::decision::prompt::catalog::bt13_102::SUSPEND_GATE;

fn on_play_opponent_choice(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = 1 - me;
    let chosen =
        ctx.optional_hand_trash_pick(opp, &[CardType::Tamer, CardType::Option], &OPP_TRASH)?;
    if let Some(idx) = chosen {
        Ok(Outcome::then_sequence(
            vec![Op::TrashFromHand {
                player: opp,
                indices: vec![idx],
            }],
            |ctx, applied| {
                if applied.count(0) > 0 {
                    Ok(Outcome::Nothing)
                } else {
                    draw_and_gain(ctx)
                }
            },
        ))
    } else {
        draw_and_gain(ctx)
    }
}

fn draw_and_gain(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        },
    ]))
}

const OPPONENT_TURN_EFFECT_PLAYS_DIGIMON_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() == ctx.controller {
            return false; // [Opponent's Turn]
        }
        // "When an effect plays a Digimon" — EITHER side (Q2351); `PlayedByEffect` is effect-only (Q2352).
        if !ctx.event.effect_plays().any(|play| {
            let &CardPlayFacts { .. } = play.receipt();
            true
        }) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2: the suspend cost must be payable.
        if common::is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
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
    number: "BT13-102",
    name: "イクト",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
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
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Your opponent may trash 1 Tamer card or Option card in their hand. If they don't, gain 1 memory and ＜Draw 1＞.",
                "【登場時】相手は手札のテイマーカードかオプションカード1枚を破棄できる。破棄しなかったなら、メモリー+1し、≪1ドロー≫。",
                "【登場時】對方可以廢除手牌中1張馴獸師卡或行動卡。若沒有廢除，則記憶體+1、《1抽》。",
                "【登场时】对方可以丢弃其手牌中的1张驯兽师卡牌或选项卡牌。若对方没有丢弃，则我方内存值+1，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an effect plays a Digimon, by suspending this Tamer, gain 1 memory.",
                "【相手のターン】効果でデジモンが登場したとき、このテイマーをレストさせることで、メモリー+1。",
                "【對方回合】數碼寶貝因效果登場時，使此馴獸師休息，記憶體+1。",
                "【对方的回合】当数码宝贝通过效果登场时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
                run: |ctx| on_play_opponent_choice(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayedByEffect,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &OPPONENT_TURN_EFFECT_PLAYS_DIGIMON_STAGES,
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

    static SOME_TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PURP: CardDef = CardDef {
        number: "T-PURP",
        name: "Purpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A Digimon whose [On Play] plays another Digimon BY EFFECT (to fire the [Opponent's Turn] box).
    static EFFECT_PLAYER: CardDef = CardDef {
        number: "T-EFP",
        name: "Effplaymon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                // play the top of the deck (a T-PURP) by effect, free.
                run: |ctx| {
                    let p = ctx.controller;
                    if ctx.game.deck_len(p) == 0 {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: p,
                            zone: Zone::DeckTop,
                            index: ctx.game.deck_len(p).saturating_sub(1),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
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

    // [On Play]: opponent declines (no Tamer/Option) → the controller gains 1 memory and draws 1.
    #[test]
    fn on_play_opponent_declines_controller_benefits() {
        let reg = Registry::new(vec![&CARD, &PURP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT13-102".into()];
        g.players[0].deck = vec!["T-PURP".into(), "T-PURP".into()];
        g.players[1].hand = vec!["T-PURP".into()]; // only a Digimon → can't deny
        let mem_before = crate::memory_from(&g, 0);
        let hand0_before = 0; // after playing the tamer, hand empty
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![])); // opponent declines
        }
        let c = e.committed();
        // Net = start − the 3 play cost of this Tamer + the +1 benefit gain.
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 3 + 1,
            "controller gained 1 memory (after the 3 play cost)"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand0_before + 1,
            "controller drew 1"
        );
        // Rule Changes ② reordered the printed clause to "＜Draw 1＞ and gain N memory"
        // to fix the processing order. §15-1-2 ("a single effect resolves in the ORDER WRITTEN")
        // is why that is a rules change and not typography; the event stream is the one surface
        // that shows the order today, so that is where it is asserted.
        assert_eq!(
            common::draw_memory_order(&e),
            ["draw", "memory"],
            "＜Draw 1＞ resolves before the memory gain"
        );
    }

    // [On Play]: opponent trashes a Tamer → the controller gets NO benefit.
    #[test]
    fn on_play_opponent_trashes_tamer_no_benefit() {
        let reg = Registry::new(vec![&CARD, &SOME_TAMER, &PURP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT13-102".into()];
        g.players[0].deck = vec!["T-PURP".into()];
        g.players[1].hand = vec!["T-TAM".into(), "T-PURP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // opponent trashes index 0 (the Tamer).
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        // Start 2 − the 3 play cost of this Tamer, no benefit gain (opponent denied it).
        assert_eq!(
            crate::memory_from(c, 0),
            2 - 3,
            "no memory gained (only the 3 play cost paid)"
        );
        assert!(
            !c.players[1].hand.iter().any(|x| x == "T-TAM"),
            "the Tamer was trashed"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-TAM"),
            "the Tamer is in the trash"
        );
    }

    // [Opponent's Turn]: an effect plays a Digimon on the opponent's side → suspend the Tamer, gain 1.
    #[test]
    fn opponent_turn_effect_play_suspends_and_gains() {
        let reg = Registry::new(vec![&CARD, &EFFECT_PLAYER, &PURP]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT13-102"])); // the controller's Keenan
        g.players[1].hand = vec!["T-EFP".into()]; // p1 plays Effplaymon which effect-plays a Digimon
        g.players[1].deck = vec!["T-PURP".into()];
        let mem0_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // opt into the suspend cost
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem0_before + 1,
            "controller gained 1 memory"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PURP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-PURP"]));
        g.players[0].security = vec!["BT13-102".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // decline any opponent on-play decision; play this security free.
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-102")),
            "the Tamer played from security for free"
        );
    }

    // The discriminating branch: the opponent picks a card of the WRONG type out of a hand that
    // also holds a right one. The effect reads what they NAMED (§3-1-2-2-1 — their hand is not
    // readable), so nothing is trashed and the controller still benefits.
    #[test]
    fn a_wrong_type_pick_trashes_nothing_and_still_benefits() {
        let reg = Registry::new(vec![&CARD, &SOME_TAMER, &PURP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT13-102".into()];
        g.players[0].deck = vec!["T-PURP".into(), "T-PURP".into()];
        g.players[1].hand = vec!["T-PURP".into(), "T-TAM".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0])); // the Digimon, not the Tamer
        }
        let c = e.committed();
        assert!(c.players[1].trash.is_empty(), "nothing was trashed");
        assert_eq!(c.players[1].hand.len(), 2, "the opponent's hand is intact");
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 3 + 1,
            "the controller still gains 1 (after the 3 play cost)"
        );
        assert_eq!(c.players[0].hand.len(), 1, "and still draws 1");
    }
}
