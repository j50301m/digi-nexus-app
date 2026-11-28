//! BT16-032 Sheepmon（シープモン） — Digimon / Yellow,Black / Lv.4 / DP 5000 / play 5 / Armor Form / Free
//! Traits: Mammal
//! Digivolve: Yellow,Black Lv.3: Cost 3.
//! [Special Digivolution Condition] [Digivolve] [Armadillomon]: Cost 2.
//! [Effect]
//!   ＜Armor Purge＞
//!   ＜Collision＞ (During this Digimon's attack, all of your opponent's Digimon gain ＜Blocker＞,
//!     and the opponent blocks if able.)
//!   [All Turns] [Once Per Turn] When an attack target is switched, you may end the attack.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2627 — "end the attack" = the current timing transitions to the END OF ATTACK timing (no
//!   counter/block timing transition, the attack doesn't succeed) = `Op::EndTheAttack` (M5 shape).
//!   Q2628 — an "end the attack" effect CAN end the attack of an effect-immune attacker (it's a
//!   TIMING change, not an effect on the attacker — `Op::EndTheAttack` already works vs immunity).
//!
//! - ＜Collision＞ (§16-30): the engine keyword rule grants Blocker and forces blocking.
//! - ＜Armor Purge＞ printed icon (§16-22).
//! - `[All Turns][Once Per Turn]` `When::TargetSwitched`: optional ("you may") end the attack —
//!   labeled yes/no gate, then `Op::EndTheAttack`. Any attacker qualifies. `[Once Per Turn]` = engine OPT cap.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_032::END_GATE;

/// `[All Turns][Once Per Turn]` `When::TargetSwitched`: when an attack target is
/// switched, you may end the attack (Q2627/Q2628).
fn on_target_switched(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&END_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::EndTheAttack]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-032",
    name: "シープモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Armadillomon]: Cost 2 (bare bracket = exact name).
        DigivolveReq {
            name_exact: Some("アルマジモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL],
    properties: &[Property::ArmorPurge, Property::Collision],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When an attack target is switched, you may end the attack.",
            "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、そのアタックを終了できる。",
            "【雙方回合】［每回合1次］攻擊對象變更時，可以結束該攻擊。",
            "【双方的回合】[每回合1次]当攻击对象被变更时，可以结束该次攻击。",
        ),
    }],
    effects: &[Effect::new(
        When::TargetSwitched,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_target_switched(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn has_printed_collision_and_armor_purge() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT16-032"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "printed ＜Collision＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::ArmorPurge),
            "printed ＜Armor Purge＞"
        );
    }

    // N1 half (a): while Sheepmon is NOT attacking, the opponent's plain Digimon has no ＜Blocker＞;
    // once Sheepmon is the in-flight attacker the grant goes live.
    #[test]
    fn blocker_granted_only_while_attacking() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT16-032"], false));
        g.players[1].battle.push(inst(10, &["T-PLN"], false));
        // Not attacking → no grant.
        assert!(
            !crate::has_keyword(&g, &reg, 10, Property::Blocker),
            "no grant when idle"
        );
        // Mark Sheepmon as the in-flight attacker → the opponent Digimon gains ＜Blocker＞.
        g.current_attack = Some(crate::AttackState::declared(
            1,
            1,
            crate::AttackTargetData::Player,
        ));
        assert!(
            crate::has_keyword(&g, &reg, 10, Property::Blocker),
            "opponent Digimon gains ＜Blocker＞ while Sheepmon attacks"
        );
    }

    // N1 full chain: Sheepmon (5000, ＜Collision＞) attacks the player; the opponent's NON-Blocker
    // 4000 Digimon gets the half (a) grant and the force-block makes the block mandatory — the
    // opponent must block (min == 1, can't decline), and the blocker is deleted (loses 4000 vs 5000).
    #[test]
    fn collision_forces_block_via_granted_blocker() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &SEC]);
        let board = || {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 1;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT16-032"], false));
            g.players[1].battle.push(inst(10, &["T-PLN"], false)); // NO printed Blocker
            g.players[1].security = vec!["T-SEC".into()];
            g
        };
        // (1) The block is MANDATORY (min == 1): the granted ＜Blocker＞ makes the opp Digimon a legal
        // blocker, and ＜Collision＞ forces it; an empty decline is rejected.
        let mut e = Engine::new(board(), &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision,
            "the forced block pauses"
        );
        match e.decision().expect("block decision").kind.selection_kind() {
            DecisionKind::ChooseDigimon {
                options, min, max, ..
            } => {
                assert!(
                    options.contains(&10),
                    "the granted-Blocker opp Digimon is offered"
                );
                assert_eq!(*min, 1, "＜Collision＞ forces the block (min == 1)");
                assert_eq!(*max, 1);
            }
            other => panic!("expected the block ChooseDigimon, got {other:?}"),
        }
        // (2) Picking the only legal blocker resolves: the player attack is redirected to a battle,
        // so security is untouched and the 4000 blocker is deleted by the 5000 attacker.
        let mut e2 = Engine::new(board(), &reg);
        let _ = e2.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut r = e2.answer_choice(Answer::Iids(vec![10]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e2.answer_choice(Answer::Bool(false));
        }
        let c = e2.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no security check ran (the attack was blocked)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000 blocker lost to the 5000 ＜Collision＞ attacker"
        );
    }

    // [All Turns][OPT] TargetSwitched: end the attack (Q2627). Drive it via the engine's own
    // block-switch (a §12-1-1 block is a target switch): Sheepmon attacks the player, the opponent
    // blocks → TargetSwitched fires → Sheepmon may end the attack → the attack ends (no battle).
    #[test]
    fn target_switch_ends_the_attack() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-032"], false));
        // Opp 4000 Digimon (gains the granted ＜Blocker＞ + is force-blocked). Ending the attack
        // means no battle resolves, so the blocker survives.
        g.players[1].battle.push(inst(10, &["T-PLN"], false));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut ended_gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                ended_gate_seen = true;
            }
            r = match d.kind.selection_kind() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // forced block → switch
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    ended_gate_seen = true;
                    e.answer_choice(Answer::Bool(true)) // end the attack
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            ended_gate_seen,
            "the TargetSwitched 'end the attack' gate was offered"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attack ended before battle → the blocker survives"
        );
        assert!(c.current_attack.is_none(), "the attack is over");
    }
    #[test]
    fn collision_forces_an_unprinted_blocker() {
        crate::persistent_test_support::assert_collision_grants_blocker(&CARD);
    }
}
