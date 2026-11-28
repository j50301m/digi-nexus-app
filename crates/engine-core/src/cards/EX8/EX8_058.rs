//! EX8-058 Gesomon（ゲソモン） — Digimon / Purple / Lv.4 / DP 4000 / play cost 4 / Champion / Virus /
//!   [Mollusk]/[DS].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DS] trait: Cost 2.
//! [Effect]
//!   [On Deletion] Gain 1 memory.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Delete 1 of your opponent's level 3 Digimon.
//! [Security] (none)
//!
//! - digivolve: printed Purple Lv.3 cost 2 line PLUS the [Special Digivolution Condition] trait line
//!   "Lv.3 w/[DS] trait: Cost 2" (no colour gate — trait-scoped `DigivolveReq{ traits: &["DS"] }`,
//!   EX8-017 idiom). The two lines are parallel; the engine dedups equal cost.
//! - effect[0] `[On Deletion]`: "Gain 1 memory" — MANDATORY, no pick (`Op::GainMemory { delta: 1 }`
//!   to the controller). §4-1-4: memory gain is from the CONTROLLER's viewpoint.
//! - inherited `[When Attacking][Once Per Turn]`: delete 1 opponent level-3 Digimon
//!   (`Filter::opponent_digimon().min_level(3).max_level(3)`, `Op::Delete`). Mandatory labeled pick;
//!   no level-3 opponent ⇒ nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_058::DELETE_L3;

/// `[On Deletion]`: gain 1 memory (mandatory, no pick).
fn on_deletion_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// Inherited `[When Attacking][Once Per Turn]`: delete 1 of the opponent's level-3 Digimon.
fn inherited_delete_level3(ctx: &Ctx) -> RunResult {
    let filter = Filter::opponent_digimon().min_level(3).max_level(3);
    Ok(match ctx.pick_digimon_prompt(filter, false, &DELETE_L3)? {
        Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
        None => Outcome::Nothing,
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX8-058",
    name: "ゲソモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[DS] trait: Cost 2 (trait-scoped, no colour gate).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["DS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::DS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 1 memory.",
                "【消滅時】メモリー+1。",
                "【消滅時】記憶體+1。",
                "【消灭时】内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Delete 1 of your opponent's level 3 Digimon.",
                "【アタック時】[ターンに1回]Lv.3の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］消滅對方1隻Lv.3的數碼寶貝。",
                "【攻击时】[每回合1次]消灭对方1只Lv.3的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_gain_memory(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_delete_level3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 [DS] (blue) — satisfies ONLY the trait special line (not the purple colour line).
    static DS3: CardDef = CardDef {
        number: "T-DS3",
        name: "Dsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE3: CardDef = CardDef {
        number: "T-FOE3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-FOE4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A strong attacker to delete Gesomon in battle (for the [On Deletion] test).
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The [Special Digivolution Condition] trait line: a BLUE Lv.3 [DS] digivolves in for cost 2.
    #[test]
    fn digivolves_via_ds_trait_line_for_two() {
        let reg = Registry::new(vec![&CARD, &DS3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-DS3"])];
        g.players[0].hand = vec!["EX8-058".into()];
        g.players[0].deck = vec!["T-DS3".into(); 2];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 20);
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-DS3", "EX8-058"]);
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 2,
            "the trait line costs 2 memory"
        );
    }

    // [On Deletion]: gain 1 memory when Gesomon is deleted in battle.
    #[test]
    fn on_deletion_gains_one_memory() {
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — p1 attacks p0's suspended Gesomon
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // p1's side, so the turn doesn't end
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-058"])); // 4000 Gesomon
        g.players[0].battle[0].suspended = true;
        g.players[1].battle.push(inst(10, &["T-BIG"])); // 9000 attacker
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 30);
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Gesomon deleted in battle"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before + 1,
            "[On Deletion] gained 1 memory"
        );
    }

    // Inherited [When Attacking]: delete 1 opponent level-3 Digimon (a level-4 is NOT a target).
    #[test]
    fn inherited_when_attacking_deletes_level3_only() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE3, &FOE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 40;
        g.players[0].battle = vec![inst(1, &["EX8-058", "T-TOP"])]; // Gesomon under a Lv.5 top
        g.players[1].battle = vec![inst(10, &["T-FOE3"]), inst(11, &["T-FOE4"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 30);
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the level-3 opponent is deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-4 opponent survives"
        );
    }
}
