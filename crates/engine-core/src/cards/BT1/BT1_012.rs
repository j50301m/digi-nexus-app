//! BT1-012 Biyomon（ピヨモン） — Red Lv.3 Digimon, DP 2000, play cost 3, Rookie, [Bird], Vaccine.
//! Digivolve: cost 0 from a Lv.2 Red.
//! Effect: (none)
//! Inherited: [Your Turn] When this Digimon is blocked, it gets +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

fn when_blocked(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-012",
    name: "ピヨモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BIRD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this Digimon is blocked, it gets +2000 DP.",
            "【自分のターン】このデジモンがブロックされたとき、このデジモンのDPを＋2000する。",
            "【我方回合】此數碼寶貝遭到格擋時，此數碼寶貝的DP值+2000。",
            "【我方的回合】当此数码宝贝被阻挡时，此数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenBlocked,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.game.turn() == ctx.controller
            })), // [Your Turn]
            run: |ctx| when_blocked(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 red top over Biyomon, attacking with DP 3000.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // <Blocker> DP 4000 — beats 3000, but loses to 3000 + 2000.
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn plus_2000_when_blocked_wins_battle() {
        let reg = Registry::new(vec![&CARD, &TOP, &BLOCKER, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, &["BT1-012", "T-TOP"]));
        g.players[1].battle.push(on_field(2, &["T-BLK"]));
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // block
        let c = e.committed();
        // 3000 + 2000 = 5000 beats 4000 blocker ⇒ blocker deleted, attacker survives.
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 2));
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
    }

    #[test]
    fn no_buff_when_not_blocked() {
        let reg = Registry::new(vec![&CARD, &TOP, &BLOCKER, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, &["BT1-012", "T-TOP"]));
        g.players[1].battle.push(on_field(2, &["T-BLK"]));
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle); // decline block
        let atk = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert!(
            !atk.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(2000)))
        );
    }
}
