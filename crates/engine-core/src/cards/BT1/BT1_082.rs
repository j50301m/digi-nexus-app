//! BT1-082 Rosemon（ロゼモン） — Green Lv.6 Digimon, DP 11000, play cost 12, Mega, [Fairy], Data.
//! Digivolve: Lv.5 Green: Cost 3.
//! Effect: [Opponent's Turn] When an opponent's Digimon attacks a player, if this Digimon is
//!         suspended, suspend 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_082::SUSPEND_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT1-082",
    name: "ロゼモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::FAIRY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Opponent's Turn]",
            "【相手のターン】",
            "【對方回合】",
            "【对方的回合】",
        )),
        text: PromptText::new(
            "[Opponent's Turn] When an opponent's Digimon attacks a player, if this Digimon is suspended, suspend 1 of your opponent's Digimon.",
            "【相手のターン】相手のデジモンがプレイヤーにアタックしたとき、このデジモンがレスト状態なら、相手のデジモン1体をレストさせる。",
            "【對方回合】對方的數碼寶貝攻擊玩家時，此數碼寶貝若為休息狀態，使對方1隻數碼寶貝休息。",
            "【对方的回合】当对方的数码宝贝攻击我方玩家时，若此数码宝贝处于休息状态，则将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenOpponentAttacks,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // [Opponent's Turn]: the broadcast already targets only the defending side, so today
                // this can only fire on the opponent's turn; assert it to stay faithful regardless.
                if ctx.game.turn() == ctx.controller {
                    return Ok(Outcome::Nothing);
                }
                // "When an opponent's Digimon attacks a player" — only a player-targeting attack.
                let Event::Attacking {
                    target: AttackTarget::Player,
                    ..
                } = &ctx.event
                else {
                    return Ok(Outcome::Nothing);
                };
                // "if this Digimon is suspended" — the carrier must be suspended.
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(Outcome::Nothing);
                };
                if !is_suspended(ctx.game, me) {
                    return Ok(Outcome::Nothing);
                }
                let target =
                    ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?;
                Ok(Outcome::Sequence(
                    target.into_iter().map(|iid| Op::Suspend { iid }).collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn suspended_rosemon_suspends_attacker_on_player_attack() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT1-082"], true)); // p0 Rosemon, suspended
        g.players[1].battle.push(stack_of(30, &["T-ATK"], false)); // p1 attacker
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 30,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // Sole opponent Digimon (the attacker, iid 30) is the forced suspend target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![30])), StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 30)
                .unwrap()
                .suspended
        );
    }

    #[test]
    fn unsuspended_rosemon_does_nothing() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["BT1-082"], false)); // NOT suspended → effect inert
        g.players[1].battle.push(stack_of(30, &["T-ATK"], false)); // the attacker
        g.players[1].battle.push(stack_of(31, &["T-ATK"], false)); // a non-attacking bystander
        let mut e = Engine::new(g, &reg);
        // No decision is raised (Rosemon's effect is skipped — an unsuspended carrier does nothing).
        assert_eq!(
            e.act(Action::Attack {
                attacker: 30,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        // The attacker (30) self-suspends from declaring; the bystander (31) is untouched — Rosemon
        // did NOT suspend an opponent Digimon (it would have, were it suspended).
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 31)
                .unwrap()
                .suspended
        );
    }
}
