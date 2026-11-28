//! ST7-02 Agumon（アグモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Dinosaur].
//! Digivolve: cost 0 from a Lv.2 Red.
//! Effect: (none)
//! Inherited: [When Attacking] When this Digimon attacks a player, it gets +2000 DP for
//!            the turn.
//! Security: (none)
//!
//! References: §11-2-7-6.

use crate::cards::prelude::*;

fn when_attacking_player(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if matches!(
        ctx.event.clone(),
        Event::Attacking {
            target: AttackTarget::Player,
            ..
        }
    ) {
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: me,
            delta: 2000,
            duration: Duration::ThisTurn,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST7-02",
    name: "アグモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] When this Digimon attacks a player, it gets +2000 DP for the turn.",
            "【アタック時】プレイヤーにアタックしたとき、このターンの間、このデジモンのDPを+2000する。",
            "【攻擊時】攻擊玩家時，在這個回合，此數碼寶貝的DP值+2000。",
            "【攻击时】当攻击玩家时，本回合中，此数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_player(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 red top sitting over Agumon (which provides the inherited [When Attacking]).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static SUSP: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }
    fn has_dp_buff(inst: &Instance, delta: i32) -> bool {
        inst.buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Dp(d) if d == delta))
    }

    #[test]
    fn plus_2000_when_attacking_the_player() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST7-02", "T-TOP"], false));
        g.players[1].security = vec!["T-OPT".into()]; // a clean player attack
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let atk = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert!(has_dp_buff(atk, 2000));
    }

    #[test]
    fn no_bonus_when_attacking_a_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &SUSP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST7-02", "T-TOP"], false));
        g.players[1].battle.push(stack_of(10, &["T-SUSP"], true)); // suspended target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let atk = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives 4000 vs 1000");
        assert!(!has_dp_buff(atk, 2000)); // attacked a Digimon ⇒ no bonus
    }
}
