//! ST8-12 V-Wing Blade（Vウイングブレード） — Blue Option, play cost 6.
//! Effect: [Main] Return 1 of your opponent's level 6 or lower Digimon to its owner's hand.
//!         Trash all of the digivolution cards of that Digimon.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! `[Main]` and `[Security]` share one body (template ST7-12): bounce one opponent level-≤6
//! Digimon via `Op::ReturnToHand` — §4-7-8 trashes its digivolution + link cards automatically.
//! Run from security the controller is the defender, so "your opponent" = the attacker's side.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st8_12::BOUNCE_LV6;

fn v_wing_blade(ctx: &Ctx) -> RunResult {
    let target =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(6), false, &BOUNCE_LV6)?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::ReturnToHand { iid })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST8-12",
    name: "Vウイングブレード",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(6),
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
                "[Main] Return 1 of your opponent's level 6 or lower Digimon to its owner's hand. Trash all of the digivolution cards of that Digimon.",
                "【メイン】Lv.6以下の相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。",
                "【主要】將對方1隻Lv.6以下的數碼寶貝放回手牌。廢除該數碼寶貝所持有的進化元。",
                "【主要】将对方1只等级不高于Lv.6的数码宝贝放回到其手牌中。丢弃该数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| v_wing_blade(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| v_wing_blade(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE_SRC: CardDef = CardDef {
        number: "T-BSRC",
        name: "Bsrcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-LV6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_bounces_a_level6_or_lower_and_trashes_digivolution() {
        let reg = Registry::new(vec![&CARD, &BLUE_SRC, &LV6, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for cost-6
        g.players[0].battle.push(stack_of(1, &["T-BSRC"])); // §4-22 blue source
        g.players[0].hand = vec!["ST8-12".into()];
        g.players[1].battle.push(stack_of(10, &["T-EGG", "T-LV6"])); // level-6 over an egg
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Sole opponent Digimon (iid 10) is the forced bounce target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // bounced
        assert!(c.players[1].hand.iter().any(|x| x == "T-LV6")); // top → owner's hand
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG")); // §4-7-8 digivolution trashed
    }

    #[test]
    fn security_runs_main_against_the_attacker() {
        let reg = Registry::new(vec![&CARD, &LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-LV6"])); // attacker (level 6, ≤6)
        g.players[1].security = vec!["ST8-12".into()];
        let mut e = Engine::new(g, &reg);
        // p0 attacks the player; the revealed [Security] runs [Main] for p1, bouncing p0's sole
        // Digimon (the attacker, level-6) — forced single target.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // p0's sole Digimon (the attacker, iid 1) is the forced bounce target for [Security].
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle.is_empty()); // attacker bounced
        assert!(c.players[0].hand.iter().any(|x| x == "T-LV6")); // → owner's hand
        assert!(c.players[1].trash.iter().any(|x| x == "ST8-12")); // option trashed after use
    }
}
