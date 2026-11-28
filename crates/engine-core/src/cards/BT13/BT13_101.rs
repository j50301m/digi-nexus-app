//! BT13-101 Miki Kurosaki & Megumi Shirakawa（黒崎美樹＆白川恵） — Tamer / Black,Yellow / play 4
//! Traits: (none)
//! [Effect]
//!   [On Play] You may play 1 Digimon card with [PawnChessmon] in its name from your hand without
//!     paying the cost.
//!   [All Turns] When you play a 2-color black and yellow Digimon, by suspending this Tamer,
//!     ＜Draw 1＞ and gain 1 memory.
//! [Inherited] (none)
//! [Security] Play this card without paying the cost.
//!
//! References: Q2348, Q2349.

use crate::card_query::catalog::bt13_101 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_101::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_101::SUSPEND_GATE;

/// "1 Digimon card with [PawnChessmon] in its name" — the [On Play] free-play candidate.
fn pawnchessmon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_1.matches(&d)
}

fn on_play_pawnchessmon(ctx: &ActivationCtx) -> RunResult {
    // Single optional "you may play 1 …" → labeled yes/no gate, then a mandatory free play.
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], pawnchessmon_digimon, &PLAY_GATE)
}

fn when_play_black_yellow_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "When YOU play …"
        }
        // "a 2-color black AND yellow Digimon" — the played card's effective colours contain BOTH
        // (Q2348: order-agnostic).
        let colors = ctx.game.effective_colors(ctx.registry, iid);
        if !(colors.contains(&Color::Black) && colors.contains(&Color::Yellow)) {
            return false;
        }
        true
    })
}

const WHEN_PLAY_BLACK_YELLOW_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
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
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT13-101",
    name: "黒崎美樹＆白川恵",
    card_type: CardType::Tamer,
    colors: &[Color::Black, Color::Yellow],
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
                "[On Play] You may play 1 Digimon card with [PawnChessmon] in its name from your hand without paying the cost.",
                "【登場時】自分の手札から、名称に「ポーンチェスモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】從我方手牌中，1張名稱包含「兵棋獸」的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】可以从我方的手牌中，不支付费用登场1张名称中包含“兵棋兽”的数码宝贝卡牌。",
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
                "[All Turns] When you play a 2-color black and yellow Digimon, by suspending this Tamer, ＜Draw 1＞ and gain 1 memory.",
                "【お互いのターン】黒と黄2色の自分のデジモンが登場したとき、このテイマーをレストさせることで、≪1ドロー≫し、メモリー+1。",
                "【雙方回合】我方黑色和黃色的2色數碼寶貝登場時，使此馴獸師休息，《1抽》、記憶體+1。",
                "【双方的回合】当我方的黑黄2色数码宝贝登场时，可将此驯兽师转换为休息状态，并《抽1张卡》，且内存值+1。",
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
                run: |ctx| on_play_pawnchessmon(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(when_play_black_yellow_trigger)),
                stages: &WHEN_PLAY_BLACK_YELLOW_STAGES,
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

    static PAWN: CardDef = CardDef {
        number: "T-PAWN",
        name: "ポーンチェスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 2-colour black+yellow Digimon (the [All Turns] trigger).
    static BY_DIG: CardDef = CardDef {
        number: "T-BY",
        name: "BlackYellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static MONO: CardDef = CardDef {
        number: "T-MONO",
        name: "Monomon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: play a [PawnChessmon] from hand for free.
    #[test]
    fn on_play_plays_pawnchessmon_free() {
        let reg = Registry::new(vec![&CARD, &PAWN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT13-101".into(), "T-PAWN".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PAWN")),
            "PawnChessmon played for free"
        );
    }

    // [All Turns]: playing a black+yellow Digimon → suspend the Tamer, draw 1, gain 1.
    #[test]
    fn play_black_yellow_suspends_draws_gains() {
        let reg = Registry::new(vec![&CARD, &BY_DIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT13-101"]));
        g.players[0].hand = vec!["T-BY".into()];
        g.players[0].deck = vec!["T-BY".into(), "T-BY".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended"
        );
        // played 1 (hand -1), drew 1 (hand +1) → net same hand size as before minus the played card +1 draw.
        assert_eq!(c.players[0].hand.len(), hand_before, "played 1, drew 1");
    }

    // [All Turns]: playing a MONO-colour Digimon → no trigger.
    #[test]
    fn play_mono_color_no_trigger() {
        let reg = Registry::new(vec![&CARD, &MONO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT13-101"]));
        g.players[0].hand = vec!["T-MONO".into()];
        g.players[0].deck = vec!["T-MONO".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no trigger on a mono-colour Digimon");
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer did not suspend"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &MONO]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-MONO"]));
        g.players[0].security = vec!["BT13-101".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-101")),
            "the Tamer played from security for free"
        );
    }
}
