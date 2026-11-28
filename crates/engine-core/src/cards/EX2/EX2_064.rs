//! EX2-064 Alice McCoy（アリス・マッコイ） — Tamer / Purple / play cost 2.
//! [Effect]
//!   [Your Turn][Once Per Turn] When one of your Digimon would digivolve from level 5 to level 6,
//!     you may delete 1 of your Digimon to reduce the digivolution cost by 3.
//! [Security]
//!   [Security] Play this card without paying its memory cost.
//!
//! References: Q3349, Q3350, §15-8-5, §16-10.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_064::COST_GATE;
use crate::decision::prompt::catalog::ex2_064::DELETE_PICK;

/// `[Your Turn][Once Per Turn]` WouldDigivolve window: a Lv.5 → Lv.6 digivolve of one of your
/// battle Digimon; by deleting 1 of your Digimon, reduce the cost by 3.
static WOULD_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::WouldDigivolve { into, .. } = &ctx.event else {
            return false;
        };
        // A single DNA qualifies when either actual friendly battle source is level 5.
        let from_lv5 = ctx.digivolving_digimon_sources().iter().any(|iid| {
            ctx.game.battle(ctx.controller).any(|i| i.iid() == *iid)
                && ctx.digivolving_source_level(iid) == 5
        });
        let into_lv6 = ctx
            .registry
            .get(into)
            .map_or(CardNumber::ABSENT, |d| d.printed_level())
            == 6;
        if !(from_lv5 && into_lv6) {
            return false;
        }
        // "you may delete 1 of your Digimon" — labeled gate, then a mandatory delete pick (Q3350: the
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
            may_decline: false,
            read: None,
            prompt: &DELETE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::ReduceDigivolveCost(3)),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX2-064",
    name: "アリス・マッコイ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[1],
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
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your Digimon would digivolve from level 5 to level 6, you may delete 1 of your Digimon to reduce the digivolution cost by 3.",
                "【自分のターン】［ターンに1回］Lv.5の自分のデジモンがLv.6に進化するとき、自分のデジモン1体を消滅させることで、支払う進化コスト-3。",
                "【我方回合】［每回合1次］我方Lv.5的數碼寶貝進化到Lv.6時，消滅我方1隻數碼寶貝，並耗費進化消耗值-3。",
                "【我方的回合】[每回合1次]当我方的Lv.5数码宝贝将要进化成Lv.6时，可消灭我方的1只数码宝贝，并使需支付的进化费用-3。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_DIGIVOLVE_STAGES,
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

    // A Lv.6 whose line accepts a purple Lv.5 for 4 — the discount target.
    static LV6: CardDef = CardDef {
        number: "T-LV6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FODDER: CardDef = CardDef {
        number: "T-FOD",
        name: "Foddermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Lv.5 → Lv.6: delete a fodder Digimon → cost 4 − 3 = 1.
    #[test]
    fn digivolve_lv5_to_lv6_reduced_by_three() {
        let reg = Registry::new(vec![&CARD, &LV6, &LV5, &FODDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LV5"])); // the digivolving Lv.5
        g.players[0].battle.push(inst(2, &["T-FOD"])); // a fodder to delete for the cost
        g.players[0].battle.push(inst(3, &["EX2-064"])); // Alice in play
        g.players[0].hand = vec!["T-LV6".into()];
        g.players[0].deck = vec!["D".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // delete fodder
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "paid 4 − 3 = 1");
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "fodder deleted as the cost"
        );
    }

    // Declining the gate → full cost, no delete.
    #[test]
    fn declining_pays_full_cost() {
        let reg = Registry::new(vec![&CARD, &LV6, &LV5, &FODDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LV5"]));
        g.players[0].battle.push(inst(2, &["T-FOD"]));
        g.players[0].battle.push(inst(3, &["EX2-064"]));
        g.players[0].hand = vec!["T-LV6".into()];
        g.players[0].deck = vec!["D".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory, 10 - 4, "no discount → full 4 paid");
    }

    // [Security]: a checked Alice enters the field for free.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &FODDER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-FOD"])); // attacker
        g.players[0].security = vec!["EX2-064".into()];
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
                .any(|i| i.stack() == vec!["EX2-064".to_string()]),
            "Alice entered from security for free"
        );
    }
    #[test]
    fn dna_second_source_qualifies_and_actual_source_deletion_aborts_payment() {
        static DNA: CardDef = CardDef {
            number: "T-ALICE-DNA",
            name: "DNA",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Purple),
                    level: Some(3),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Purple),
                    level: Some(5),
                },
                cost: 4,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV5, &FODDER, &DNA]);
        for pay_delete in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 10;
            g.next_iid = 100;
            g.players[0].battle = vec![
                inst(1, &[FODDER.number]),
                inst(2, &[LV5.number]),
                inst(3, &[CARD.number]),
            ];
            g.players[0].hand = vec![DNA.number.into()];
            g.players[0].deck = vec![FODDER.number.into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::DnaDigivolve {
                    player: 0,
                    hand_idx: 0,
                    sources: [1, 2]
                }),
                StepResult::AwaitDecision
            );
            let r = e.answer_choice(if pay_delete {
                Answer::Iids(vec![2])
            } else {
                Answer::Bool(false)
            });
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            if pay_delete {
                assert_eq!(
                    c.memory, 10,
                    "actual Would cost remains, but no evolution payment"
                );
                assert_eq!(c.players[0].hand, vec![DNA.number.to_string()]);
                assert_eq!(c.players[0].trash, vec![LV5.number.to_string()]);
                assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
                assert!(!c.players[0].battle.iter().any(|i| i.iid == 100));
            } else {
                assert_eq!(
                    c.memory, 6,
                    "declining the optional cost still pays the full amount"
                );
                assert_eq!(c.players[0].hand, vec![FODDER.number.to_string()]);
                assert!(c.players[0].battle.iter().any(|i| i.iid == 100));
            }
        }
    }
}
