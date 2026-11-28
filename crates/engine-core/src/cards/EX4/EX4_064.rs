//! EX4-064 Keenan Crier（イクト） — Tamer / Purple / play cost 4.
//! [Effect]
//!   [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//!   [All Turns] When one of your purple Digimon with [Ravemon] in its name or [Bird] or [Avian] in
//!     one of its traits is deleted, by suspending this Tamer, ＜Draw 1＞. If that Digimon was deleted
//!     by an effect, gain 1 memory.
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q3505 — when the deletion is by an effect, you perform BOTH the ＜Draw 1＞ AND gain 1 memory.
//!
//! - effect[2] `[Security]`: play this Tamer for free.

use crate::card_query::catalog::ex4_064 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_064::SUSPEND_GATE;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

const ON_BIRD_DELETED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let matched: Vec<_> = ctx
            .event
            .deletions()
            .iter()
            .filter(|m| {
                m.owner == ctx.controller
                    && m.facts.as_ref().is_some_and(|f| {
                        f.is_digimon
                            && f.colors.contains(&Color::Purple)
                            && (f.matches_name(&query::NAME_CONTAINS_1)
                                || f.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD))
                    })
            })
            .collect();
        if matched.is_empty() {
            return false;
        }

        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: an already-suspended / suspend-locked Tamer can't pay.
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
            let matched: Vec<_> = ctx
                .event
                .deletions()
                .iter()
                .filter(|m| {
                    m.owner == ctx.controller
                        && m.facts.as_ref().is_some_and(|f| {
                            f.is_digimon
                                && f.colors.contains(&Color::Purple)
                                && (f.matches_name(&query::NAME_CONTAINS_1)
                                    || f.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD))
                        })
                })
                .collect();
            let by_effect = matched.iter().any(|m| m.cause.is_effect());

            let mut ops = vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }];
            // "If that Digimon was deleted by an effect" — excludes DP-0 rule deletion.
            if by_effect {
                ops.push(Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX4-064",
    name: "イクト",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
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
                "[Start of Your Turn] If you have 2 memory or less, set your memory to 3.",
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
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When one of your purple Digimon with [Ravemon] in its name or [Bird] or [Avian] in one of its traits is deleted, by suspending this Tamer, ＜Draw 1＞ (Draw 1 card from your deck). If that Digimon was deleted by an effect, gain 1 memory.",
                "【お互いのターン】名称に「レイヴモン」を含むか特徴に「鳥」を含む紫の自分のデジモンが消滅したとき、このテイマーをレストさせることで、≪1ドロー≫（自分のデッキからカードを1枚引く）。そのデジモンが効果で消滅していたなら、メモリー+1。",
                "【雙方回合】我方名稱包含「鴉神獸」或含有「鳥」特徵的紫色數碼寶貝消滅時，使此馴獸師休息，並《1抽》（從我方的卡組中抽取1張卡片）。若該數碼寶貝因效果而消滅，記憶體+1。",
                "【双方的回合】当我方名称中包含“渡鸦兽”或特征中包含“鸟”的紫色数码宝贝被消灭时，可将此驯兽师转换为休息状态，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。若该数码宝贝是因效果被消灭，则内存值+1。",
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
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_BIRD_DELETED_STAGES,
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

    static FALCOMON: CardDef = CardDef {
        number: "T-FALCO",
        name: "ファルコモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AVIAN],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter of iid 2 by effect.
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Turn]: 2 memory ≤ 2 → set to 3.
    // A plain attacker whose security check reveals the Tamer below.
    static SEC_ATK: CardDef = CardDef {
        number: "T-SATK",
        name: "Secattackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [Security] (effect index 2): the checked Tamer plays itself for free.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &SEC_ATK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 60;
        g.players[1].battle.push(inst(9, &["T-SATK"]));
        g.players[0].deck = vec!["T-SATK".into(); 3];
        g.players[0].security = vec![SecCard::down("EX4-064".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-064")),
            "Keenan Crier entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
    }

    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX4-064"]));
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(e.committed().memory, 3, "set to 3 from ≤2");
    }

    // [All Turns]: your purple [Avian] Digimon deleted by an effect → suspend the Tamer, Draw 1 +
    // gain 1 memory (Q3505).
    #[test]
    fn bird_deleted_by_effect_draws_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FALCOMON, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 deletes p0's Falcomon by effect
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-064"])); // the Tamer
        g.players[0].battle.push(inst(2, &["T-FALCO"])); // purple [Avian] Digimon (the victim)
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let hand_before = 0;
        let mut e = Engine::new(g, &reg);
        let mem_before = crate::memory_from(e.committed(), 0);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the suspend gate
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
        assert_eq!(c.players[0].hand.len(), hand_before + 1, "＜Draw 1＞");
        assert_eq!(
            crate::memory_from(c, 0) - mem_before,
            1,
            "gained 1 memory (deleted by an effect)"
        );
    }
}
