//! ST16-16 Baldy Blow（ボールディブロー） — Purple Option, play cost 4.
//! Effect: [Main] Delete 1 of your opponent's level 5 or lower Digimon.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! `[Main]` and `[Security]` share the body: delete 1 of the opponent's Digimon whose printed level
//! is ≤ 5 (`Filter::opponent_digimon().max_level(5)` → `Op::Delete`). No colour-requirement waiver
//! is printed on this card. The pick is forced when exactly one eligible target exists, optional
//! (declinable to nothing) only when none match.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st16_16::DELETE_OPP;

/// Shared [Main]/[Security] body: delete 1 opponent Digimon of level ≤ 5.
fn baldy_blow(ctx: &Ctx) -> RunResult {
    let target =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(5), false, &DELETE_OPP)?;
    Ok(Outcome::Sequence(
        target.into_iter().map(|iid| Op::Delete { iid }).collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST16-16",
    name: "ボールディブロー",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] Delete 1 of your opponent's level 5 or lower Digimon.",
                "【メイン】Lv.5以下の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻Lv.5以下的數碼寶貝。",
                "【主要】消灭对方1只等级不高于Lv.5的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| baldy_blow(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| baldy_blow(ctx), // "[Security] Activate this card's [Main] effect."
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5), // ≤ 5 ⇒ a valid target
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-LV6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6), // > 5 ⇒ NOT a valid target
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A purple p0 field Digimon so the §4-22 purple colour requirement for the Option is met.
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_deletes_only_a_level_five_or_lower_digimon() {
        let reg = Registry::new(vec![&CARD, &LV5, &LV6, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.players[0].hand = vec!["ST16-16".into()];
        g.players[0].battle.push(stack_of(1, &["T-MINE"])); // p0 purple field card (§4-22)
        g.players[1].battle.push(stack_of(10, &["T-LV5"])); // Lv.5 — deletable
        g.players[1].battle.push(stack_of(11, &["T-LV6"])); // Lv.6 — out of range
        let mut e = Engine::new(g, &reg);
        // Only the Lv.5 Digimon (iid 10) is a legal target ⇒ forced pick.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // Lv.5 deleted
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11)); // Lv.6 survives
    }

    #[test]
    fn a_level_six_is_not_a_legal_target() {
        let reg = Registry::new(vec![&CARD, &LV6, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.players[0].hand = vec!["ST16-16".into()];
        g.players[0].battle.push(stack_of(1, &["T-MINE"]));
        g.players[1].battle.push(stack_of(11, &["T-LV6"])); // only a Lv.6 opponent Digimon
        let mut e = Engine::new(g, &reg);
        // No legal ≤5 target ⇒ the effect auto-resolves with no deletion.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 11)); // Lv.6 survived
    }

    #[test]
    fn security_activates_the_main_body() {
        let reg = Registry::new(vec![&CARD, &LV5, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-LV5"])); // p0 attacker (Lv.5)
        g.players[1].security = vec!["ST16-16".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // p1's [Security] body deletes p0's sole eligible Lv.5 Digimon (iid 1, forced).
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(e.committed().players[0].battle.len(), 0); // attacker deleted by [Security]
    }
}
