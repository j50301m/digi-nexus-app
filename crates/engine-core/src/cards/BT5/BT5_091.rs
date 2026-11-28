//! BT5-091 Takumi Aiba（相羽タクミ） — White Tamer, play cost 2.
//! Effect: [Your Turn] When one of your Digimon digivolves, you may suspend this Tamer to trigger
//!           ＜Draw 1＞.
//!         [All Turns] All level 3 Digimon gain "[When Attacking] Lose 1 memory."
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: Q1369, Q1370.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_091::SUSPEND_GATE;

/// The board-grant recipient: "all level 3 Digimon". asks it of the recipient AS IT
/// STANDS — the same answer today (no effect changes a level), routed so a level-changing effect
/// lands in `LiveCard::effective_level` alone.
fn is_level_3(d: &FieldCard<'_>) -> bool {
    d.is_level(3)
}

const WHEN_YOU_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "When one of your Digimon digivolves" — any digivolve on your side (the V5/M5 broadcast).
        if !matches!(ctx.event.clone(), Event::Digivolved { .. }) {
            return false;
        }
        // §15-7 cost = suspend THIS Tamer.
        if is_suspended(ctx.game, me) || false {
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

// M6 granted body: the attacking instance's controller loses 1 memory ("[When Attacking] Lose 1
// memory" granted to all Lv.3 Digimon). `ctx.controller` here is the granted-effect controller =
// the attacking Digimon's owner.
fn granted_lose_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-091",
    name: "相羽タクミ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(2),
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
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Lose 1 memory.",
                "【アタック時】メモリーを-1する。",
                "【攻擊時】記憶體-1。",
                "【攻击时】内存值-1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon digivolves, you may suspend this Tamer to trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【自分のターン】自分のデジモンが進化したとき、このテイマーをレストさせることで、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【我方回合】我方的數碼寶貝進化時，使此馴獸師休息，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【我方的回合】当我方的数码宝贝进化时，可将此驯兽师转换为休息状态，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_YOU_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_lose_memory(ctx),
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
    granted_board_effects: &[BoardEffectGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        side: GrantSide::Both,
        recipient: is_level_3,
        grant_effect_idx: 1, // the granted [When Attacking] body above
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn drive(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
        while r == StepResult::AwaitDecision {
            let kind = e.decision().map(|d| d.kind.selection_kind().clone());
            r = match kind {
                Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(false)),
                Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        r
    }

    // box2 (M6): a level-3 Digimon attacking loses its controller 1 memory; a Lv.5 attacker doesn't.
    #[test]
    fn level3_attacker_loses_memory_both_sides() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[1].battle.push(on_field(1, "BT5-091")); // the Tamer on p1's side
        let mut atk = on_field(2, "T-L3"); // p0's Lv.3 attacker
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].security = vec!["T-L3".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let r = drive(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            -1,
            "the attacking Lv.3 lost 1 memory via the both-sides board grant"
        );
    }

    #[test]
    fn continuous_grant_pending_ends_when_its_recipient_stops_qualifying() {
        let reg = crate::card_registry();
        for grant_first in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 10;
            g.next_iid = 10;
            g.players[0]
                .battle
                .push(Instance::new(1, vec!["BT9-109".into(), "ST2-03".into()]));
            g.players[0].hand = vec!["BT9-024".into()];
            g.players[1].battle.push(on_field(2, CARD.number));
            g.players[1].security = vec!["ST2-03".into(); 2];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut ordered = false;
            for _ in 0..15 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let answer = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        assert_eq!(options.len(), 2);
                        ordered = true;
                        let index = options
                            .iter()
                            .position(|p| p.granted == grant_first)
                            .unwrap();
                        Answer::Number(index as i32)
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                    DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                    other => panic!("unexpected choice: {other:?}"),
                };
                result = e.answer_choice(answer);
            }
            assert!(ordered);
            assert_eq!(result, StepResult::Idle);
            assert_eq!(
                e.committed().players[0].battle[0]
                    .stack()
                    .last()
                    .unwrap()
                    .as_str(),
                "BT9-024"
            );
            assert_eq!(
                e.committed().memory,
                if grant_first { 7 } else { 8 },
                "the Lv.3-only grant resolves before digivolving, but is lost if X Antibody resolves first"
            );
        }
    }

    // box1: digivolving suspends the Tamer and draws 1.
    #[test]
    fn digivolve_suspends_tamer_and_draws() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "BT5-091")); // Tamer
        g.players[0].battle.push(on_field(2, "T-L3")); // a Lv.3 base
        g.players[0].hand = vec!["T-L4".into()];
        g.players[0].deck = vec!["D0".into(), "D1".into()]; // one for the digivolve draw, one for ＜Draw 1＞
        let hand_before = 1;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true)); // suspend → draw 1
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer suspended"
        );
        // hand: started 1 (the Lv.4, consumed by digivolve); +1 digivolve draw +1 ＜Draw 1＞ = 2.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "drew 1 from ＜Draw 1＞ (after the digivolve draw)"
        );
    }

    // box #2 [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &LV5]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-L5")); // attacker
        g.players[0].security = vec!["BT5-091".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let r = drive(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT5-091".to_string()]),
            "the Tamer entered the field for free from security"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-7-2: a Tamer that cannot be suspended pays nothing, so the extra draw never happens.
    #[test]
    fn a_suspend_locked_takumi_draws_nothing_cannot_be_chosen() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0]
            .battle
            .push(suspend_locked(on_field(1, "BT5-091")));
        g.players[0].battle.push(on_field(2, "T-L3"));
        g.players[0].hand = vec!["T-L4".into()];
        g.players[0].deck = vec!["D0".into(), "D1".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            assert_ne!(
                e.decision().unwrap().prompt.source.as_deref(),
                Some(CARD.number),
                "an unavailable cost must not be offered"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("Takumi")
                .suspended
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "only the digivolve draw, not the bought one"
        );
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("BT5-091")
            )),
            "an unavailable cost is not attempted: {:?}",
            e.events()
        );
    }
}
