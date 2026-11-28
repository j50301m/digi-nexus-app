//! BT3-103 Hidden Potential Discovered! Q1137–Q1140: the next matching field digivolution.
//! Its suspension payment is not a Digisorption keyword payment.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_103::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt3_103::SUSPEND_PICK;

static MAIN: EffectStage = EffectStage::NextDigivolution(&NextDigivolutionCost {
    clause: CostClauseId::By(0),
    color: Some(Color::Green),
    reduce: 5,
    gate: &SUSPEND_GATE,
    pick: &SUSPEND_PICK,
    cost: DigisorptionCost::SuspendDigimon,
});

pub static CARD: CardDef = CardDef {
    number: "BT3-103",
    name: "秘めたる力の発現！！",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(0),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to your hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] The next time one of your green Digimon digivolves this turn, you may suspend 1 of your Digimon to reduce the memory cost of the digivolution by 5.",
                "【メイン】このターンの間、次に緑の自分のデジモンが進化するとき、自分のデジモン1体をレストさせることで、支払う進化コストを-5する。",
                "【主要】此回合內，要將我方綠色數碼寶貝進化時，使我方1隻數碼寶貝休息，並耗費進化消耗值-5。",
                "【主要】本回合中，当下次我方的绿色数码宝贝将要进化时，可将我方的1只数码宝贝转换为休息状态，并使需支付的进化费用-5。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_SRC: CardDef = CardDef {
        number: "T-GSRC",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GREEN_LV5: CardDef = CardDef {
        number: "T-GLV5",
        name: "Greenultmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main] sets the window; the next GREEN digivolve (cost 4) may suspend 1 of your Digimon to pay
    // only 4 − 5 → 0. Revert NEW-4's pool-4 (or the window) and the digivolve costs the full 4.
    #[test]
    fn window_reduces_next_green_digivolve_by_five() {
        let reg = Registry::new(vec![&CARD, &GREEN_SRC, &GREEN_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4; // exactly the digivolve cost (4); the −5 makes it 0
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-GSRC"])); // a green Lv.4 to digivolve
        g.players[0].battle.push(inst(2, &["T-GSRC"])); // a second Digimon to suspend as the cost
        g.players[0].hand = vec!["BT3-103".into(), "T-GLV5".into()];
        let mut e = Engine::new(g, &reg);
        // Use the Option (cost 0): register the window.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        // Digivolve T-GSRC (iid 1) into the green Lv.5 (hand idx 0 now, since the Option left).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the suspend cost
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // suspend iid 2
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        // Cost was 4 − 5 = 0 (floored): memory stayed at 4.
        assert_eq!(
            crate::memory_from(c, 0),
            4,
            "the −5 window reduced the cost to 0"
        );
        // The chosen Digimon (iid 2) is suspended (the paid cost).
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
        // The window was consumed.
        assert!(c.next_digisorption_window.is_none());
        // The digivolve happened.
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack()
                .last()
                .map(|s| s.as_str()),
            Some("T-GLV5")
        );
    }

    // Declining the gate leaves the cost unreduced but still CONSUMES the window (one-shot).
    #[test]
    fn declining_consumes_the_window_without_reducing() {
        let reg = Registry::new(vec![&CARD, &GREEN_SRC, &GREEN_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-GSRC"]));
        g.players[0].battle.push(inst(2, &["T-GSRC"]));
        g.players[0].hand = vec!["BT3-103".into(), "T-GLV5".into()];
        let mut e = Engine::new(g, &reg);
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        let c = e.committed();
        // Full cost 4 paid (4 − 4 = 0 memory).
        assert_eq!(crate::memory_from(c, 0), 0);
        assert!(
            c.next_digisorption_window.is_none(),
            "window consumed even when declined"
        );
    }

    // A NON-green digivolve does not consume the window (it doesn't match), so a later green one
    // still gets the discount.
    #[test]
    fn non_green_digivolve_leaves_the_window_standing() {
        static RED_SRC: CardDef = CardDef {
            number: "T-RSRC",
            name: "Redmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static RED_LV5: CardDef = CardDef {
            number: "T-RLV5",
            name: "Redultmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(4),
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
        let reg = Registry::new(vec![&CARD, &RED_SRC, &RED_LV5, &GREEN_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-RSRC"]));
        g.players[0].battle.push(inst(3, &["T-GSRC"])); // §4-22 green source so the green Option is usable
        g.players[0].hand = vec!["BT3-103".into(), "T-RLV5".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert!(
            e.committed().next_digisorption_window.is_some(),
            "window set"
        );
        // A RED digivolve (the window is green) — no yes/no, no consumption.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.next_digisorption_window.is_some(),
            "a non-green digivolve leaves the green window standing"
        );
    }

    // [Security] adds this card to its owner's hand.
    #[test]
    fn security_adds_to_hand() {
        static ATK: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-ATK"]));
        g.players[1].security = vec!["BT3-103".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT3-103"));
    }

    // ── : Ceresmon does NOT reach this window ─────────────────────────────────────────
    //
    // BT3-103 prints "suspend 1 of YOUR Digimon" and no ＜Digisorption＞ keyword, while BT3-056
    // Ceresmon only substitutes targets "when suspending Digimon FOR A ＜Digisorption＞ SKILL"
    // (JA 自分の≪吸収進化≫でレストさせる…). Board: a green Lv.4 to digivolve (iid 1), a live
    // Ceresmon (iid 2), a spare own Digimon (iid 3), and on the opponent's side EX2-007 Mother
    // D-Reaper (iid 10, "[All Turns] … isn't affected by your opponent's effects") next to a plain
    // Digimon (iid 11). Memory 6 keeps the run on p0's side (6 with the −5, 6 − 4 = 2 without).
    fn ceresmon_and_window_board() -> (Registry, Game) {
        let mother = crate::cards::card("EX2-007").expect("EX2-007 registered");
        let ceresmon = crate::cards::card("BT3-056").expect("BT3-056 registered");
        let reg = Registry::new(vec![&CARD, &GREEN_SRC, &GREEN_LV5, mother, ceresmon]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-GSRC"]));
        g.players[0].battle.push(inst(2, &["BT3-056"])); // a LIVE Ceresmon — its permission is live
        g.players[0].battle.push(inst(3, &["T-GSRC"])); // the own Digimon this window may suspend
        g.players[0].hand = vec!["BT3-103".into(), "T-GLV5".into()];
        g.players[0].deck = vec!["T-GSRC".into(); 3]; // §8-1-3 draws 1 — don't deck out
        g.players[1].battle.push(inst(10, &["EX2-007"]));
        g.players[1].battle.push(inst(11, &["T-GSRC"]));
        (reg, g)
    }

    /// Use BT3-103, then digivolve iid 1 into the green Lv.5, paying the window's suspend with
    /// `suspend`. Returns the committed game + the offered suspend pool.
    fn run_window(reg: &Registry, g: Game, suspend: crate::Iid) -> (Game, Vec<crate::Iid>) {
        let mut e = Engine::new(g, reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut offered: Vec<crate::Iid> = Vec::new();
        for _ in 0..8 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    offered = options;
                    e.answer_choice(Answer::Iids(vec![suspend]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle, "the digivolution ran to completion");
        (e.committed().clone(), offered)
    }

    // The root cause fixes: Ceresmon used to widen EVERY pool built by the shared helper,
    // including this window's — so a card whose text says "your Digimon" offered the opponent's.
    // The offered pool must be own-side only, immune or not: an opponent's Digimon is excluded by
    // LEGALITY here, not by any later immunity check. Suspending the own pick still takes the −5.
    #[test]
    fn ceresmon_does_not_widen_this_windows_pool() {
        let (reg, g) = ceresmon_and_window_board();
        let (c, offered) = run_window(&reg, g, 3);
        assert!(
            !offered.iter().any(|i| [10, 11].contains(i)),
            "BT3-103 prints no ＜Digisorption＞, so Ceresmon offers no opponent target; pool was {offered:?}"
        );
        assert!(
            offered.contains(&3),
            "your own Digimon are still the pool; it was {offered:?}"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .is_some_and(|i| i.suspended),
            "the own pick suspends"
        );
        assert_eq!(crate::memory_from(&c, 0), 6, "cost 4 − 5 floored to 0");
    }
}
