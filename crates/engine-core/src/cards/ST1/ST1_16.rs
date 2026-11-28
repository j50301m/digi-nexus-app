//! ST1-16 Gaia Force（ガイアフォース） — Red Option, play cost 8.
//! Effect: [Main] Delete 1 of your opponent's Digimon.
//! Security: [Security] Activate this card's [Main] effect.
//! Inherited: (none)
//!
//! [Main] and [Security] share the same body: delete 1 of the opponent's Digimon
//! (`pick_digimon(opponent)` → `Op::Delete`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st1_16::DELETE_PROMPT;

/// Shared [Main]/[Security] body: delete 1 of the opponent's Digimon.
fn gaia_force(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PROMPT)?;
    Ok(Outcome::Sequence(
        target.into_iter().map(|iid| Op::Delete { iid }).collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST1-16",
    name: "ガイアフォース",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(8),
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
                "[Main] Delete 1 of your opponent's Digimon.",
                "【メイン】相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻數碼寶貝。",
                "【主要】消灭对方的1只数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| gaia_force(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| gaia_force(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VAN: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_deletes_chosen_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &VAN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST1-16".into()];
        // §4-22 (B2): using a Red Option requires a Red Digimon/Tamer on p0's field.
        g.players[0].battle.push(on_field(1, "T-VAN")); // p0's Red field card (color req)
        g.players[1].battle.push(on_field(10, "T-VAN"));
        g.players[1].battle.push(on_field(11, "T-VAN"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        assert_eq!(e.committed().players[1].battle.len(), 1); // 11 deleted
        assert_eq!(e.committed().players[1].battle[0].iid, 10);
        assert_eq!(e.committed().players[0].trash, vec!["ST1-16".to_string()]); // option trashed
    }

    #[test]
    fn security_activates_the_main_body() {
        // p1 reveals Gaia Force on a security check; its [Security] runs the [Main]
        // body, deleting p0's sole Digimon (forced single target).
        let reg = Registry::new(vec![&CARD, &VAN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-VAN")); // p0 attacker → sole opp target
        g.players[1].security = vec!["ST1-16".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // p0's sole Digimon (iid 1) is the forced delete target for the [Security] body.
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(e.committed().players[0].battle.len(), 0); // attacker deleted by [Security]
    }
}
