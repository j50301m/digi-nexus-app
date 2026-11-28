//! BT1-101 Howling Crusher（ネイルクラッシャー） — Blue Option, play cost 7.
//! Effect: [Main] Trash all digivolution cards under all of your opponent's Digimon.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.

use crate::cards::prelude::*;

fn trash_all_under_all(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(
        Simultaneous::TrashDigivolution(DigivolutionTrash::Bottom {
            targets: ctx.all_digimons(Filter::opponent_digimon()),
            count: Declared::All,
        })
        .into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-101",
    name: "ネイルクラッシャー",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(7),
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
                "[Main] Trash all digivolution cards under all of your opponent's Digimon.",
                "【メイン】相手のデジモン全ての進化元を全て破棄する。",
                "【主要】廢除對方1隻數碼寶貝的全部進化元卡。",
                "【主要】丢弃对方所有数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| trash_all_under_all(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_all_under_all(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BDIGI: CardDef = CardDef {
        number: "T-BDG",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_trashes_under_every_opponent() {
        let reg = Registry::new(vec![&CARD, &BDIGI, &BASE, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.players[0].hand = vec!["BT1-101".into()];
        g.players[0].battle.push(stack_of(1, &["T-BDG"]));
        g.players[1].battle.push(stack_of(10, &["T-BASE", "T-TOP"])); // 1 digivolution card
        g.players[1]
            .battle
            .push(stack_of(11, &["T-BASE", "T-BASE", "T-TOP"])); // 2
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[1].battle[0].stack(), vec!["T-TOP".to_string()]);
        assert_eq!(c.players[1].battle[1].stack(), vec!["T-TOP".to_string()]);
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-BASE").count(),
            3
        );
    }

    // box1 [Security]: revealed off an attack on p1, "your opponent" reads as the ATTACKER
    // (p0) — the digivolution card under p0's own Digimon is trashed.
    #[test]
    fn security_trashes_the_attacking_sides_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &BDIGI, &BASE, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.players[0].battle.push(stack_of(1, &["T-BASE", "T-TOP"])); // the attacker, 1 digivolution card
        g.players[1].security = vec!["BT1-101".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        let attacker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker still present");
        assert_eq!(attacker.stack(), vec!["T-TOP".to_string()]);
        assert!(c.players[0].trash.iter().any(|x| x == "T-BASE"));
    }
}
