//! BT1-104 Golden Ripper（ヘブンズリッパー） — Yellow Option, play cost 3.
//! Effect: [Main] All of your Digimon gain the following effect for the turn: "[When Attacking] 1
//!         of your opponent's Digimon gets -2000 DP for the turn."
//! Inherited: (none)
//! Security: (none)
//!
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_104::DEBUFF_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT1-104",
    name: "ヘブンズリッパー",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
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
                "[Main] All of your Digimon gain the following effect for the turn: \"[When Attacking] 1 of your opponent's Digimon gets -2000 DP for the turn.\"",
                "【メイン】このターンの間、自分のデジモン全ては、「【アタック時】このターンの間、相手のデジモン1体のDPを-2000する。」の効果を得る。",
                "【主要】此回合內，我方全體數碼寶貝獲得「【攻擊時】此回合內，對方1隻數碼寶貝的DP值-2000。」的效果。",
                "【主要】本回合中，我方所有数码宝贝获得“【攻击时】本回合中，对方1只数码宝贝的DP-2000。”的效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】このターンの間、相手のデジモン1体のDPを-2000する。",
                "【攻擊時】此回合內，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】本回合中，对方1只数码宝贝的DP-2000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::AddTimedAura {
                    suspended: None,
                    recipient: None,
                    controller: ctx.controller,
                    dp: 0,
                    keyword: None,
                    requires_keyword: None,
                    attack_unsuspended_scope: None,
                    restriction: None,
                    immunity: None,
                    max_digivolution_cards: None,
                    min_level: None,
                    max_level: None,
                    required_trait: None,
                    effect: Some(("BT1-104".into(), 1)),
                    side: AuraSide::Own,
                    duration: Duration::ThisTurn,
                }]))
            },
        }),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(target) =
                        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::ModifyDp {
                        iid: target,
                        delta: -2000,
                        duration: Duration::ThisTurn,
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YDIGI: CardDef = CardDef {
        number: "T-YDG",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
    fn granted_digimon_debuffs_on_attack() {
        // p0 grants the effect to all of its Digimon, then attacks the player; the granted
        // [When Attacking] body gives the opponent's Digimon -2000 DP for the turn.
        let reg = Registry::new(vec![&CARD, &YDIGI, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT1-104".into()];
        g.players[0].battle.push(on_field(1, "T-YDG"));
        g.players[1].battle.push(on_field(20, "T-FOE")); // 4000 (sole opp ⇒ forced debuff)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        // Now attack the player; the granted [When Attacking] fires + picks the foe.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 20), 2000); // 4000 - 2000
    }
}
