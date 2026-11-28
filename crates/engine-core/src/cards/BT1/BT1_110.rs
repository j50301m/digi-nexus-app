//! BT1-110 Flower Cannon（フラウカノン） — Green Option, play cost 2.
//! Effect: [Main] Suspend 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: [Security] Suspend all of your opponent's Digimon without <Blocker>.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_110::SUSPEND_PROMPT;

pub static CARD: CardDef = CardDef {
    number: "BT1-110",
    name: "フラウカノン",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(2),
    effect_texts: &[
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
                "[Main] Suspend 1 of your opponent's Digimon.",
                "【メイン】相手のデジモン1体をレストさせる。",
                "【主要】使對方1隻數碼寶貝休息。",
                "【主要】将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Suspend all of your opponent's Digimon without ＜Blocker＞.",
                "【セキュリティ】≪ブロッカー≫を持たない相手のデジモン全てをレストさせる。",
                "【安全區】 使對方未持有《格擋》的數碼寶貝全體休息。",
                "【安防】将对方所有没有《阻挡者》效果的数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(
                    match ctx.pick_digimon_prompt(
                        Filter::opponent_digimon(),
                        false,
                        &SUSPEND_PROMPT,
                    )? {
                        Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
                        None => Outcome::Nothing,
                    },
                )
            },
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let ops: Vec<Op> = Simultaneous::Suspend {
                        targets: ctx
                            .all_digimons(Filter::opponent_digimon())
                            .into_iter()
                            .filter(|iid| !ctx.has_keyword(iid, Property::Blocker))
                            .collect(),
                    }
                    .into_ops();
                    Ok(Outcome::Sequence(ops))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_suspends_one_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 2;
        g.players[0].battle.push(on_field(1, "T-SRC"));
        g.players[0].hand = vec!["BT1-110".into()];
        g.players[1].battle.push(on_field(10, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(e.committed().players[1].battle[0].suspended);
    }

    #[test]
    fn security_suspends_all_opponents_without_blocker() {
        // p0 attacks p1; p1 reveals Flower Cannon → suspend every p0 Digimon WITHOUT <Blocker>.
        let reg = Registry::new(vec![&CARD, &SRC, &FOE, &BLK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-SRC")); // attacker, no blocker → suspended
        g.players[0].battle.push(on_field(2, "T-FOE")); // no blocker → suspended
        g.players[0].battle.push(on_field(3, "T-BLK")); // <Blocker> → NOT suspended
        g.players[1].security = vec!["BT1-110".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended
        );
    }
}
