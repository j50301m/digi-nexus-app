//! ST5-16 Dark Side Attack（ジェノサイドアタック） — Black Option, play cost 5.
//! Effect: [Main] Delete 1 of your opponent's Digimon with a play cost of 7 or less.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! `[Main]` and `[Security]` share the body: delete 1 of the opponent's Digimon whose printed
//! play cost is ≤ 7 (`Filter::opponent_digimon().max_play_cost(7)` → `Op::Delete`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st5_16::DELETE_PICK;

/// Shared [Main]/[Security] body: delete 1 opponent Digimon with play cost ≤ 7.
fn dark_side_attack(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(7),
        false,
        &DELETE_PICK,
    )?;
    Ok(Outcome::Sequence(
        target.into_iter().map(|iid| Op::Delete { iid }).collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST5-16",
    name: "ジェノサイドアタック",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(5),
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
                "[Main] Delete 1 of your opponent's Digimon with a play cost of 7 or less.",
                "【メイン】登場コスト7以下の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻登場消耗值7以下的數碼寶貝。",
                "【主要】消灭对方1只登场费用不高于7的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| dark_side_attack(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dark_side_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CHEAP: CardDef = CardDef {
        number: "T-CHP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5), // ≤ 7 ⇒ a valid target
        ..CardDef::EMPTY
    };
    static PRICEY: CardDef = CardDef {
        number: "T-PRC",
        name: "Priceymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(10), // > 7 ⇒ NOT a valid target
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_deletes_only_a_cost_seven_or_less_digimon() {
        let reg = Registry::new(vec![&CARD, &CHEAP, &PRICEY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST5-16".into()];
        g.players[0].battle.push(on_field(1, "T-CHP")); // p0 Black field card (§4-22 color req)
        g.players[1].battle.push(on_field(10, "T-CHP")); // cost 5 — deletable
        g.players[1].battle.push(on_field(11, "T-PRC")); // cost 10 — out of range
        let mut e = Engine::new(g, &reg);
        // Only the cost-5 Digimon (iid 10) is a legal target ⇒ forced pick.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // cost 5 deleted
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11)); // cost 10 survives
    }

    #[test]
    fn security_activates_the_main_body() {
        let reg = Registry::new(vec![&CARD, &CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-CHP")); // p0 attacker (cost 5)
        g.players[1].security = vec!["ST5-16".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // p0's sole eligible Digimon (iid 1) is the forced delete target for the [Security] body.
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(e.committed().players[0].battle.len(), 0); // attacker deleted by [Security]
    }
}
