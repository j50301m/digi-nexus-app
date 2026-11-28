//! BT10-100 Impulse Memory Boost!（インパルス・メモリーブースト！！） — Yellow Option, play cost 3.
//! Effect: [Main] You may play 1 [Pulsemon] from your hand without paying its play cost. Then, place
//!         this card in your Battle Area.
//!         [Main] ＜Delay＞ (By trashing this card in your battle area, activate the effect below. You
//!         can't activate this effect the turn this card enters play.)
//!         ・Gain 2 memory.
//! Inherited: (none)
//! Security: [Security] Place this card in its owner's battle area.
//!
//! A8 ＜Delay＞ (ST12-15 shape). Boxes:
//!
//! References: Q2034, §16-17.

use crate::card_query::catalog::bt10_100 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_100::PLAY_PULSEMON_GATE;

use crate::decision::prompt::catalog::bt10_100::DELAY_GATE;

/// "1 [Pulsemon]" — a Digimon named [Pulsemon] (alias-aware).
fn pulsemon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_PULSEMON.matches(&d)
}

/// On-use `[Main]`: optional free play of 1 [Pulsemon] from hand, then place this Option in battle.
fn play_then_place(ctx: &ActivationCtx) -> RunResult {
    let mut ops =
        match play_one_card_from_zones_gated(ctx, &[Zone::Hand], pulsemon, &PLAY_PULSEMON_GATE)? {
            Outcome::Sequence(v) => v,
            // No candidate / declined → still place this card in the battle area (Q2034).
            _ => Vec::new(),
        };
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// `[Security]`: place this card in the battle area (no play clause).
fn security_place(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
}

/// In-battle ＜Delay＞ payload: trash this Option (the cost), then gain 2 memory.
const DELAY_PAYLOAD_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: "by trashing this card" is optional — the gate is the run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT10-100",
    name: "インパルス・メモリーブースト！！",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in its owner's battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將此卡片放置在戰鬥區。",
                "【安防】此卡牌置于战斗区。",
            ),
        },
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
                "[Main] You may play 1 [Pulsemon] from your hand without paying its play cost. Then, place this card in your Battle Area.",
                "【メイン】自分の手札から、「パルスモン」1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌中，1張「脈衝獸」不需耗費消耗值即可登場。之後，將此卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌中，不支付费用登场1张“脉冲兽”。此后，此卡牌置于战斗区。",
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
                "[Main] ＜Delay＞ (By trashing this card in your battle area, activate the effect below. You can't activate this effect the turn this card enters play.)・Gain 2 memory.",
                "【メイン】≪ディレイ≫（バトルエリアのこのカードを破棄することで、以下の効果を発揮する。この効果はこのカードを置いたターンには発揮できない）・メモリー+2。",
                "【主要】《延遲》（廢除戰鬥區的此張卡片，發揮以下的效果。此效果在放置的回合無法發揮）・記憶體+2。",
                "【主要】《延迟》（可从战斗区中丢弃此卡牌并发动以下效果。此效果无法在放置此卡牌的回合中发动）\n・内存值+2。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| play_then_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PAYLOAD_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PULSE: CardDef = CardDef {
        number: "T-PULSE",
        name: "パルスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: play [Pulsemon] free, then this Option lands in the battle area.
    #[test]
    fn main_plays_pulsemon_then_places_self() {
        let reg = Registry::new(vec![&CARD, &PULSE, &YEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-YEL")); // §4-22 colour source
        g.players[0].hand = vec!["BT10-100".into(), "T-PULSE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PULSE")),
            "[Pulsemon] played for free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT10-100")),
            "the Option is in the battle area (＜Delay＞ carrier)"
        );
    }

    // Q2034: with no [Pulsemon] in hand the Option still lands in the battle area.
    #[test]
    fn main_places_self_even_without_pulsemon() {
        let reg = Registry::new(vec![&CARD, &YEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-YEL"));
        g.players[0].hand = vec!["BT10-100".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT10-100")),
            "no [Pulsemon] → still placed (Q2034)"
        );
    }

    // ＜Delay＞ payload: a card placed on a PRIOR turn can be trashed to gain 2 memory.
    #[test]
    fn delay_gains_two_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        let mut opt = inst(1, "BT10-100").with_effect_placement();
        opt.entered_turn = 1; // entered a prior turn → ＜Delay＞ unlocked
        g.players[0].battle.push(opt);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // ＜Delay＞ gate
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Option trashed"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "BT10-100"));
        assert_eq!(crate::memory_from(c, 0), 2, "gained 2 memory");
    }

    // [Security]: places the Option in the owner's battle area.
    #[test]
    fn security_places_self() {
        let reg = Registry::new(vec![&CARD, &YEL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-YEL")); // p1 attacker
        g.players[0].security = vec!["BT10-100".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT10-100")),
            "[Security] placed the Option in p0's battle area"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT10-100"),
            "not trashed"
        );
    }

    // §15-7-4: declining the ＜Delay＞ gate trashes nothing and gains no memory.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        let mut opt = inst(1, "BT10-100").with_effect_placement();
        opt.entered_turn = 1;
        g.players[0].battle.push(opt);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option is still in the battle area"
        );
        assert_eq!(crate::memory_from(c, 0), 0, "no memory gained");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ is still declarable"
        );
    }
}
