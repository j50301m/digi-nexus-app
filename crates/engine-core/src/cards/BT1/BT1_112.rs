//! BT1-112 Dimension Scissor（ディメンションシザー） — Green Option, play cost 3.
//! Effect: [Main] 1 of your Digimon gains the following effect for the turn: "When this
//!         Digimon deletes an opponent's Digimon in battle and survives, unsuspend it."
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_112::GRANT_PROMPT;

pub static CARD: CardDef = CardDef {
    number: "BT1-112",
    name: "ディメンションシザー",
    card_type: CardType::Option,
    colors: &[Color::Green],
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
                "[Main] 1 of your Digimon gains the following effect for the turn: \"When this Digimon deletes an opponent's Digimon in battle and survives, unsuspend it.\"",
                "【メイン】このターンの間、自分のデジモン1体は、「このデジモンがバトルで相手のデジモンだけを消滅させたとき、このデジモンをアクティブにする。」の効果を得る。",
                "【主要】此回合內，我方1隻數碼寶貝獲得「此數碼寶貝在對戰階段只消滅對方數碼寶貝時，將此數碼寶貝置為活動狀態。」的效果。",
                "【主要】本回合中，我方的1只数码宝贝获得“当此数码宝贝在战斗中仅有对方的数码宝贝被消灭时，将此数码宝贝转换为活跃状态”的效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: None,
            text: PromptText::new(
                "When this Digimon deletes an opponent's Digimon in battle and survives, unsuspend it.",
                "このデジモンがバトルで相手のデジモンだけを消滅させたとき、このデジモンをアクティブにする。",
                "此數碼寶貝在對戰階段只消滅對方數碼寶貝時，將此數碼寶貝置為活動狀態。",
                "当此数码宝贝在战斗中仅有对方的数码宝贝被消灭时，将此数码宝贝转换为活跃状态",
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
                    match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PROMPT)? {
                        Some(iid) => Outcome::Sequence(vec![Op::GrantEffect {
                            targets: vec![iid],
                            source: "BT1-112".to_string(),
                            effect_idx: 2, // the granted body below
                            expires: Duration::ThisTurn,
                        }]),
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
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MIN",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn granted_digimon_unsuspends_after_winning_battle() {
        // p0 grants the effect to its 8000 Digimon, then attacks a suspended 4000 foe.
        // The attacker suspends to attack, wins, survives → granted body unsuspends it.
        let reg = Registry::new(vec![&CARD, &MINE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(on_field(1, "T-MIN"));
        g.players[0].hand = vec!["BT1-112".into()];
        let mut foe = on_field(20, "T-FOE");
        foe.suspended = true; // legal attack target
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        // Now attack: attacker suspends, deletes the foe, survives → unsuspend itself.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[1].battle.len(), 0); // foe deleted
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        ); // unsuspended
    }

    #[test]
    fn security_returns_card_to_hand() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-MIN")); // attacker
        g.players[1].security = vec!["BT1-112".into()];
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
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"BT1-112".to_string())
        );
        assert!(c.players[1].security.is_empty());
    }
}
