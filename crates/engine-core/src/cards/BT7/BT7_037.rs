//! BT7-037 Boutmon（バウトモン） — Yellow Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Beastkin], Vaccine.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: [Opponent's Turn] When an opponent's Digimon attacks a player, if you have 3 or more
//!            security cards, unsuspend this Digimon.
//! Security: (none)
//!
//! References: Q1566.

use crate::cards::prelude::*;

fn unsuspend_on_player_attack(ctx: &Ctx) -> RunResult {
    // [Opponent's Turn]: the broadcast already targets only the non-attacking side, but honour the
    // printed bracket explicitly so the box stays faithful if an out-of-turn attack is ever added.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "attacks a PLAYER" — an attack declared on a Digimon does not trigger it.
    let Event::Attacking { target, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if target != AttackTarget::Player {
        return Ok(Outcome::Nothing);
    }
    // "if you have 3 or more security cards".
    if ctx.game.security_len(ctx.controller) < 3 {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-037",
    name: "バウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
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
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Opponent's Turn]",
            "【相手のターン】",
            "【對方回合】",
            "【对方的回合】",
        )),
        text: PromptText::new(
            "[Opponent's Turn] When an opponent's Digimon attacks a player, if you have 3 or more security cards, unsuspend this Digimon.",
            "【相手のターン】相手のデジモンがプレイヤーにアタックしたとき、自分のセキュリティが3枚以上なら、このデジモンをアクティブにする。",
            "【對方回合】對方的數碼寶貝攻擊玩家時，我方安全區若有3張卡片以上，此數碼寶貝將置為活動狀態。",
            "【对方的回合】当对方的数码宝贝攻击玩家时，若我方持有3张或更多的安防卡牌，将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenOpponentAttacks,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| unsuspend_on_player_attack(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 host carrying Boutmon as a digivolution card → the inherited box is live.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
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
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Opponent's Turn] p1 attacks p0 the PLAYER with ≥3 security → p0's suspended Boutmon-stack
    // unsuspends.
    #[test]
    fn unsuspends_when_opponent_attacks_player_with_three_security() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack(1, &["BT7-037", "T-HOST"], true)); // p0, suspended
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(stack(30, &["T-ATK"], false)); // p1 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 30,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "engine settled (not stuck on a decision)"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Boutmon's stack unsuspended"
        );
    }

    // Below 3 security: no unsuspend.
    #[test]
    fn no_unsuspend_below_three_security() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack(1, &["BT7-037", "T-HOST"], true));
        g.players[0].security = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(stack(30, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 30,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "engine settled (not stuck on a decision)"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "stayed suspended (only 2 security)"
        );
    }

    // An attack on a DIGIMON (not the player) does not trigger it.
    #[test]
    fn no_unsuspend_when_attack_targets_a_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // p0 Boutmon-stack suspended; ALSO a second p0 Digimon for the attacker to target.
        g.players[0]
            .battle
            .push(stack(1, &["BT7-037", "T-HOST"], true));
        g.players[0].battle.push(stack(2, &["T-FILL"], true)); // suspended → legal attack target
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(stack(30, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 30,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "engine settled (not stuck on a decision)"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "no unsuspend — the attack targeted a Digimon, not the player"
        );
    }
}
