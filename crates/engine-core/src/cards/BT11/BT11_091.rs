//! BT11-091 Taiga（タイガ） — Green Tamer, play cost 3.
//! Effect:
//!   [Your Turn] All of your Digimon get +1000 DP.
//!   [Your Turn] When one of your green Digimon would digivolve into a level 5 or higher card, by
//!     suspending this Tamer, reduce the digivolution cost by 1.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_091::SUSPEND_GATE;
static WOULD_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::WouldDigivolve { into, .. } = &ctx.event else {
            return false;
        };
        // A single DNA may have two sources; either current friendly green source qualifies.
        if !ctx.digivolving_digimon_sources().iter().any(|iid| {
            crate::find_instance(ctx.game, iid).is_some_and(|(owner, _)| owner == ctx.controller)
                && ctx.digivolving_source_colors(iid).contains(&Color::Green)
        }) {
            return false;
        }
        // "would digivolve into a level 5 or higher card" — read the target card's printed level.
        if ctx
            .registry
            .get(into)
            .is_none_or(|d| !d.printed_level().at_least(5))
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|_, _| Replace::ReduceDigivolveCost(1)),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT11-091",
    name: "タイガ",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourAll,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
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
                "[Your Turn] When one of your green Digimon would digivolve into a level 5 or higher card, by suspending this Tamer, reduce the digivolution cost by 1.",
                "【自分のターン】緑の自分のデジモンがLv.5以上のカードに進化するとき、このテイマーをレストさせることで、支払う進化コスト-1。",
                "【我方回合】我方綠色數碼寶貝進化為Lv.5以上的卡片時，使此馴獸師休息，耗費進化消耗值-1。",
                "【我方的回合】当我方绿色数码宝贝将要进化成Lv.5或更高等级的卡牌时，可将此驯兽师转换为休息状态，并使需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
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

    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A green Lv.4 base that can digivolve into a Lv.5 card.
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A green Lv.5 digivolve TARGET (cost 4 line from a green Lv.4).
    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A green Lv.4 digivolve TARGET (NOT level 5+, so the discount window must NOT open).
    static GREEN4_TARGET: CardDef = CardDef {
        number: "T-G4T",
        name: "Green4Target",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn a_paid_discount_blocked_by_cutemon_warns_but_remains_choosable() {
        use crate::cards::card_bt5_033;
        let reg = Registry::new(vec![&CARD, &GREEN4, &GREEN5, &card_bt5_033::CARD]);
        for blocked in [false, true] {
            let mut g = game();
            g.players[0].battle.push(on_field(1, "BT11-091"));
            g.players[0].battle.push(on_field(2, "T-G4"));
            g.players[0].hand.push("T-G5".into());
            if blocked {
                g.players[1].battle.push(on_field(10, "BT5-033"));
            }
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 2
                }),
                StepResult::AwaitDecision
            );
            let marks = e.probe_choice_warnings();
            assert_eq!(
                marks
                    .iter()
                    .any(|w| w.kind == WarningKind::NoEffect(NoEffectReason::PaidForNothing)),
                blocked,
                "{marks:?}"
            );
            assert_eq!(
                marks.iter().find_map(|w| w.blocked.clone()),
                blocked.then(|| BlockedProcessing {
                    action: BlockedAction::DigivolveCostReduction,
                    source: Some(BlockingSource {
                        controller: Some(1),
                        card: "BT5-033".into(),
                        turn: TurnScope::OpponentTurn
                    }),
                })
            );
            assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
            assert!(e.committed().players[0].battle[0].suspended);
            assert_eq!(e.committed().memory, if blocked { 1 } else { 2 });
            assert_eq!(
                e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::PaidForNothing { .. })),
                blocked
            );
        }
    }

    // persistent: [Your Turn] all your Digimon +1000 DP (your turn only).
    #[test]
    fn your_turn_buffs_all_your_digimon() {
        let reg = Registry::new(vec![&CARD, &GREEN3]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT11-091")); // Taiga (top → buff live)
        g.players[0].battle.push(on_field(2, "T-G3")); // a friendly Digimon
        g.players[1].battle.push(on_field(10, "T-G3")); // an opponent Digimon (not buffed)
        // Your turn: friendly Digimon at 3000 + 1000 = 4000; opponent unchanged.
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            4000,
            "your Digimon +1000 on your turn"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 10),
            3000,
            "opponent unaffected"
        );
        // Opponent's turn: the [Your Turn] buff is off.
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            3000,
            "buff off on the opponent's turn"
        );
    }

    // box2: a green Digimon digivolving into a Lv.5 card → suspend Taiga to reduce the cost by 1.
    #[test]
    fn green_digivolve_into_lv5_discounted_by_suspend() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &GREEN5]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT11-091")); // Taiga (unsuspended)
        g.players[0].battle.push(on_field(2, "T-G4")); // the green Lv.4 source
        g.players[0].hand = vec!["T-G5".into()]; // green Lv.5 (cost 4 line)
        g.players[0].deck = vec!["T-G4".into(); 3];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // suspend to discount
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Taiga suspended (the cost)"
        );
        // cost 4 − 1 discount = 3 paid (the source's +1000 DP buff does not change cost).
        assert_eq!(before - c.memory, 3, "digivolve cost reduced by 1 (4 → 3)");
    }

    // box2 negative: digivolving into a Lv.4 target (not 5+) does NOT open the discount window.
    #[test]
    fn lv4_target_no_discount() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &GREEN4_TARGET]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT11-091"));
        g.players[0].battle.push(on_field(2, "T-G3")); // green Lv.3 source
        g.players[0].hand = vec!["T-G4T".into()]; // green Lv.4 target (cost 2)
        g.players[0].deck = vec!["T-G3".into(); 3];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no discount offer for a non-Lv5+ target"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert_eq!(e.committed().memory, before - 2, "full cost 2 paid");
    }

    #[test]
    fn security_plays_taiga_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT11-091".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT11-091")),
            "Taiga played from security for free"
        );
    }
    #[test]
    fn dna_green_source_on_either_side_offers_one_suspend() {
        static BLUE: CardDef = CardDef {
            number: "T-DNA-BLUE",
            name: "Blue",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static DNA: CardDef = CardDef {
            number: "T-TAIGA-DNA",
            name: "DNA",
            card_type: CardType::Digimon,
            colors: &[Color::Blue, Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Blue),
                    level: Some(4),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Green),
                    level: Some(4),
                },
                cost: 4,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE, &GREEN4, &DNA]);
        for sources in [[1, 2], [2, 1]] {
            let mut g = game();
            g.players[0].battle = vec![
                on_field(1, BLUE.number),
                on_field(2, GREEN4.number),
                on_field(3, CARD.number),
            ];
            g.players[0].hand = vec![DNA.number.into()];
            g.players[0].deck = vec![BLUE.number.into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::DnaDigivolve {
                    player: 0,
                    hand_idx: 0,
                    sources
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(SUSPEND_GATE.text())
            );
            assert_eq!(e.game().players[0].battle.len(), 3);
            assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
            assert_eq!(e.committed().memory, 2);
            assert!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .unwrap()
                    .suspended
            );
        }
    }
}
