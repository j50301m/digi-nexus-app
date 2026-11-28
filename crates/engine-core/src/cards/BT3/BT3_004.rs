//! BT3-004 Minomon（ミノモン） — Green Digi-Egg, Lv.2, In-Training, [Larva].
//! Effect: (none)
//! Inherited: [When Attacking] If you attack one of your opponent's Digimon, this Digimon gets
//!            +1000 DP for the turn.
//! Security: (none)

use crate::cards::prelude::*;

fn when_attacking_a_digimon(ctx: &Ctx) -> RunResult {
    let Event::Attacking {
        target: AttackTarget::Digimon(_),
        ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing); // only when attacking a Digimon
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 1000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-004",
    name: "ミノモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Green],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LARVA],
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
            "[When Attacking] If you attack one of your opponent's Digimon, this Digimon gets +1000 DP for the turn.",
            "【アタック時】相手のデジモンにアタックしたとき、このターンの間、このデジモンのDPを+1000する。",
            "【攻擊時】攻擊對方的數碼寶貝時，在這個回合，此數碼寶貝的DP值+1000。",
            "【攻击时】当攻击对方的数码宝贝时，本回合中，此数码宝贝的DP+1000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_a_digimon(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 carrier so Minomon's inherited [When Attacking] is live.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Attacking a Digimon: the carrier (3000) gains +1000 for the turn.
    #[test]
    fn plus_1000_when_attacking_a_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["BT3-004", "T-TOP"], false)];
        g.players[1].battle = vec![inst(2, &["T-SML"], true)]; // suspended ⇒ a legal target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        // The carrier (3000 + 1000) deletes Smallmon and survives.
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
    }

    // Attacking the player: no bonus (the trigger is Digimon-only).
    #[test]
    fn no_bonus_when_attacking_player() {
        let reg = Registry::new(vec![&CARD, &TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["BT3-004", "T-TOP"], false)];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            3000,
            "no +1000 vs a player"
        );
    }
}
