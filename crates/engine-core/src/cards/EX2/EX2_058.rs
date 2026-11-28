//! EX2-058 Jeri Kato（加藤樹莉） — Tamer / Blue / play 4.
//! [Effect]
//!   [On Play] You may play 1 [Leomon] from your hand without paying its memory cost.
//!   [Opponent's Turn] When an opponent's Digimon attacks, you may suspend this Tamer to ＜Draw 1＞.
//!     (Draw 1 card from your deck.)
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying its memory cost.
//!
//! References: §15-7, §2-3-1-2.

use crate::card_query::catalog::ex2_058 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_058::PLAY_LEOMON_GATE;
use crate::decision::prompt::catalog::ex2_058::SUSPEND_GATE;

/// "1 [Leomon]" — a Digimon NAMED [Leomon] (§2-3-1-2, alias-aware).
fn is_leomon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_LEOMON.matches(&d)
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_leomon, &PLAY_LEOMON_GATE)
}

const WHEN_OPPONENT_ATTACKS_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Attacking { .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended.
        if is_suspended(ctx.game, me) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX2-058",
    name: "加藤樹莉",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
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
                "[Security] Play this card without paying its memory cost.",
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
                "[On Play] You may play 1 [Leomon] from your hand without paying its memory cost.",
                "【登場時】自分の手札から、「レオモン」1枚をコストを支払わずに登場できる。",
                "【登場時】從我方手牌中，1張「獅子獸」不需耗費消耗值即可登場。",
                "【登场时】可以从我方的手牌中，不支付费用登场1张“狮子兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an opponent's Digimon attacks, you may suspend this Tamer to ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【相手のターン】相手のデジモンがアタックしたとき、このテイマーをレストさせることで、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【對方回合】對方的數碼寶貝攻擊時，使此馴獸師休息，並《1抽》（從我方的卡組中抽取1張卡片）。",
                "【对方的回合】当对方的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_OPPONENT_ATTACKS_STAGES,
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

    static LEOMON: CardDef = CardDef {
        number: "T-LEO",
        name: "レオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &LEOMON, &FOE, &FILL])
    }

    // [On Play]: playing Jeri lets you play a [Leomon] from hand for free.
    #[test]
    fn on_play_plays_leomon_free() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6; // covers Jeri's cost 4 without hitting the turn-flip edge
        g.next_iid = 50;
        g.players[0].hand = vec!["EX2-058".into(), "T-LEO".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Only Jeri's cost 4 was paid (Leomon free).
        assert_eq!(before - c.memory, 4, "Leomon played for free");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LEO")),
            "Leomon on the board"
        );
    }

    // [Opponent's Turn]: when an opponent's Digimon attacks, suspend Jeri to draw 1.
    #[test]
    fn opponent_attack_suspends_to_draw() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (p1 attacks)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX2-058"])); // Jeri
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(is_suspended(c, 1), "Jeri suspended as the cost");
        assert_eq!(c.players[0].hand.len(), hand_before + 1, "drew 1");
    }

    #[test]
    fn security_plays_jeri_free() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FOE"]));
        g.players[0].security = vec!["EX2-058".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX2-058")),
            "Jeri played from security for free"
        );
    }
}
