//! ST8-11 Victory Sword（アルフォースセイバー） — Blue Option, play cost 3.
//! Effect: [Main] Unsuspend 1 of your blue Digimon.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! `[Main]` unsuspends one of the controller's blue Digimon (`Op::Unsuspend`). `[Security]`
//! adds the revealed card to its owner's hand (`Op::ReturnThisSecurityCard`, M3 — consumes the
//! revealed card to the hand, suppressing the §13-1-8-4 trash).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st8_11::UNSUSPEND_BLUE;

fn main_unsuspend_blue(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(
        Filter::your_digimon().color(Color::Blue),
        false,
        &UNSUSPEND_BLUE,
    )?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::Unsuspend { iid })
            .collect(),
    ))
}

fn security_to_hand(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
}

pub static CARD: CardDef = CardDef {
    number: "ST8-11",
    name: "アルフォースセイバー",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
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
                "[Security] Add this card to its owner's hand.",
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
                "[Main] Unsuspend 1 of your blue Digimon.",
                "【メイン】青の自分のデジモン1体をアクティブにする。",
                "【主要】將我方1隻藍色的數碼寶貝置為活動狀態。",
                "【主要】将我方的1只蓝色数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_unsuspend_blue(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_to_hand(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    #[test]
    fn main_unsuspends_a_blue_digimon() {
        let reg = Registry::new(vec![&CARD, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for cost-3
        g.players[0].battle.push(on_field(1, "T-BLUE", true)); // suspended blue Digimon (& §4-22 source)
        g.players[0].hand = vec!["ST8-11".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Sole blue Digimon (iid 1) is the forced unsuspend target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        let blue = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("digimon");
        assert!(!blue.suspended); // unsuspended
        assert!(c.players[0].trash.iter().any(|x| x == "ST8-11")); // option spent
    }

    #[test]
    fn security_adds_this_card_to_hand() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-ATK", false)); // attacker
        g.players[1].security = vec!["ST8-11".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "ST8-11")); // returned to owner's hand
        assert!(!c.players[1].trash.iter().any(|x| x == "ST8-11")); // not trashed
        assert_eq!(c.players[1].security.len(), 0);
    }
}
