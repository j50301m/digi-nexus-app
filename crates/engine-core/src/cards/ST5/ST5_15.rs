//! ST5-15 Laser Eye（レーザーアイ） — Black Option, play cost 4.
//! Effect: [Main] Trigger ＜De-Digivolve 1＞ on up to 2 of your opponent's Digimon. (Trash a
//!   card from the top of one of your opponent's Digimon. If it has no digivolution cards, or
//!   becomes a level 3 Digimon, you can't trash any more cards.)
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! `<De-Digivolve 1>` (§16-12) = `Op::DeDigivolve { max: 1 }`, which trashes the top
//! digivolution card and stops at a level-3-or-lower top. "Up to 2 of your opponent's
//! Digimon" = `pick_digimons(0, 2)`, one De-Digivolve op per chosen target. `[Main]` and
//! `[Security]` share the body.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st5_15::DE_DIGIVOLVE_PICK;

/// Shared [Main]/[Security] body: <De-Digivolve 1> on up to 2 opponent Digimon.
fn laser_eye(ctx: &Ctx) -> RunResult {
    let targets = ctx.pick_digimons_prompt(Filter::opponent_digimon(), 0, 2, &DE_DIGIVOLVE_PICK)?;
    Ok(Outcome::Sequence(
        Simultaneous::DeDigivolve { targets, max: 1 }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST5-15",
    name: "レーザーアイ",
    card_type: CardType::Option,
    colors: &[Color::Black],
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
                "[Main] Trigger ＜De-Digivolve 1＞ on up to 2 of your opponent's Digimon. (Trash a card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
                "【メイン】相手のデジモン2体までを≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
                "【主要】將對方至多2隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
                "【主要】将对方的最多2只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| laser_eye(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| laser_eye(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_de_digivolves_two_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST5-15".into()];
        g.players[0].battle.push(stack_of(1, &["T-LV3"])); // p0 Black field card (§4-22 color req)
        g.players[1].battle.push(stack_of(10, &["T-LV3", "T-LV4"])); // Lv4 over Lv3
        g.players[1].battle.push(stack_of(11, &["T-LV3", "T-LV4"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::Idle
        );
        let c = e.committed();
        // both lost their top (Lv4) digivolution card → now Lv3.
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .stack(),
            vec!["T-LV3".to_string()]
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .stack(),
            vec!["T-LV3".to_string()]
        );
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-LV4").count(),
            2
        );
    }

    #[test]
    fn de_digivolve_cannot_reduce_below_level_three() {
        // A Lv.3 with no digivolution cards is unaffected (§16-12: can't trash from a Lv.3).
        let reg = Registry::new(vec![&CARD, &LV3, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST5-15".into()];
        g.players[0].battle.push(stack_of(1, &["T-LV3"]));
        g.players[1].battle.push(stack_of(10, &["T-LV3"])); // sole opponent ⇒ forced target
        let mut e = Engine::new(g, &reg);
        // §16-12 names no eligibility, so the sole Lv.3 sourceless target IS offered
        // and the player is asked to name it (the engine marks it inert rather than deciding
        // for them). Naming it changes nothing — the floor is enforced by the op, which is the
        // engine's ONE expression of it now that the filter's copy is gone.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].battle[0].stack(), vec!["T-LV3".to_string()]); // unchanged
        assert!(c.players[1].trash.is_empty());
    }

    #[test]
    fn security_activates_the_main_body() {
        // p1 reveals Laser Eye on a security check → its [Security] runs the [Main] body.
        // "Up to 2" prompts even for a single candidate (you may target 0/1), so the attack
        // pauses for the De-Digivolve choice; p1 targets the attacker.
        let reg = Registry::new(vec![&CARD, &LV3, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-LV3", "T-LV4"])); // p0 attacker (Lv4 over Lv3)
        g.players[1].security = vec!["ST5-15".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-LV3".to_string()]
        ); // de-digivolved
    }
}
