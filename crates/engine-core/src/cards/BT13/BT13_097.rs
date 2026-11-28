//! BT13-097 Thomas H. Norstein（トーマ・H・ノルシュタイン） — Tamer / Blue / play 4
//! [Effect]
//!   [Start of Your Turn] If you have 2 or fewer memory, set it to 3.
//!   [Your Turn] When one of your Digimon with [Gaomon] or [GaoGamon] in its name attacks, by
//!     suspending this Tamer, both players draw 1 card from their decks.
//! [Inherited] (none)
//! [Security] Play this card without paying the cost.
//!
//! References: Q2344, §15-7.

use crate::card_query::catalog::bt13_097 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_097::SUSPEND_GATE;

fn gaomon_or_gaogamon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_1) || d.matches_name(&query::NAME_CONTAINS_GAOGAMON)
}

fn start_turn_set_memory(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) <= 2 {
        Ok(Outcome::Sequence(vec![Op::SetMemory {
            player: ctx.controller,
            value: 3,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

// [Your Turn] when one of your [Gaomon]/[GaoGamon] attacks: by suspending this Tamer, both draw 1.
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = &ctx.event else {
        return false;
    };
    top_card_def(ctx.game, ctx.registry, attacker.clone()).is_some_and(|d| gaomon_or_gaogamon(&d))
}

const WHEN_GAOMON_ATTACKS_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "by suspending this Tamer" — fail-closed if it can't suspend (already suspended / restricted).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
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
                Op::Draw {
                    player: 1 - ctx.controller,
                    n: 1,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT13-097",
    name: "トーマ・H・ノルシュタイン",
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
                "[Start of Your Turn] If you have 2 or fewer memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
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
                "[Your Turn] When one of your Digimon with [Gaomon] or [GaoGamon] in its name attacks, by suspending this Tamer, both players draw 1 card from their decks.",
                "【自分のターン】名称に「ガオモン」か「ガオガモン」を含む自分のデジモンがアタックしたとき、このテイマーをレストさせることで、お互いは、デッキからカードを1枚引く。",
                "【我方回合】我方名稱包含「迦奧獸」或「迦奧迦獸」的數碼寶貝攻擊時，使此馴獸師休息，雙方從卡組抽1張卡片。",
                "【我方的回合】当我方名称中包含“加奥兽”或“加奥加兽”的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并使双方各从卡组上方抽取1张卡牌。",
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
                run: |ctx| start_turn_set_memory(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &WHEN_GAOMON_ATTACKS_STAGES,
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

    static GAOMON: CardDef = CardDef {
        number: "T-GAO",
        name: "ガオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    // [Your Turn] Gaomon attacks → suspend Thomas, both players draw 1.
    #[test]
    fn gaomon_attack_both_draw() {
        let reg = Registry::new(vec![&CARD, &GAOMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-097"])); // Thomas
        g.players[0].battle.push(inst(2, &["T-GAO"])); // the attacker
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let p0_hand = g.players[0].hand.len();
        let p1_hand = g.players[1].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), p0_hand + 1, "controller drew 1");
        assert_eq!(
            c.players[1].hand.len(),
            p1_hand + 1,
            "opponent also drew 1 (Q2344)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Thomas suspended"
        );
    }

    // [Start of Your Turn] sets memory to 3 when ≤ 2.
    #[test]
    fn start_turn_sets_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-097"]));
        // The turn draw needs a card: an empty deck is a §1-2-3-2 loss at the draw phase.
        g.players[0].deck = vec!["BT13-097".into(); 2];
        g.players[1].deck = vec!["BT13-097".into(); 2];
        // Advance into a fresh turn isn't trivial here; instead drive the StartOf(Unsuspend) directly
        // by checking the run gate via memory math: simpler to just assert the run effect's behaviour
        // through a turn pass. Pass to flip to p1, then p1 passes back to p0's Unsuspend.
        let mut e = Engine::new(g, &reg);
        // p0 passes → p1's turn; p1 passes → back to p0, firing p0's StartOf(Unsuspend).
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r != StepResult::Idle && guard < 5 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        // p1's turn now; pass it.
        let mut r = e.act(Action::Pass);
        guard = 0;
        while r == StepResult::AwaitDecision && guard < 5 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        // After p0's start of turn the memory should be at least 3 on p0's side.
        assert!(
            crate::memory_from(e.committed(), 0) >= 3,
            "memory set to 3 at start of p0's turn"
        );
    }

    // box0 [Start of Your Turn]: driven directly via Action::AdvancePhase (isolated from the Pass
    // choreography above, which may not exercise the box at all if memory already lands above 2).
    #[test]
    fn start_of_turn_sets_memory_to_3_via_advance_phase() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-097"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    static OPP_ATTACKER: CardDef = CardDef {
        number: "T-OPP2",
        name: "Oppattacker",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // box2 [Security]: revealed on security, played for free.
    #[test]
    fn security_plays_for_free() {
        let reg = Registry::new(vec![&CARD, &OPP_ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-OPP2"])); // attacker
        g.players[1].security = vec!["BT13-097".into()];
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
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT13-097".to_string()]),
            "the Tamer entered p1's battle area for free"
        );
        assert!(c.players[1].security.is_empty());
    }
}
