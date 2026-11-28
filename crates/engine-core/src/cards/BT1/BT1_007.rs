//! BT1-007 Tanemon（タネモン） — Green Digi-Egg, Lv.2, In-Training, [Bulb].
//! Effect: (none)
//! Inherited: [When Attacking] If you've digivolved this turn, this Digimon gets +1000 DP for
//!            the turn.
//! Security: (none)
//!
//! References: §3-4-7.

use crate::cards::prelude::*;

fn when_attacking_if_digivolved(ctx: &Ctx) -> RunResult {
    if !ctx.digivolved_this_turn() {
        return Ok(Outcome::Nothing);
    }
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
    number: "BT1-007",
    name: "タネモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Green],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BULB],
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
            "[When Attacking] If you've digivolved this turn, this Digimon gets +1000 DP for the turn.",
            "【アタック時】このターンに自分がデジモンを1回以上進化させている場合、このターンの間、このデジモンのDPを+1000する。",
            "【攻擊時】在此回合進化我方的數碼寶貝1次以上時，在這個回合，此數碼寶貝的DP值+1000。",
            "【攻击时】若本回合我方数码宝贝进行过1次或更多的进化，本回合中，此数码宝贝的DP+1000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_if_digivolved(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 carrier sitting over Tanemon (the inherited box is live under it).
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A Lv.3 base (over Tanemon) that the carrier digivolves from — gives a real digivolve to perform.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // After digivolving (Basemon → Carrier) this turn, the carrier (Tanemon under it) attacks and
    // gets +1000 DP. (Revert the `digivolved_this_turn` flag / the gate → no buff, DP stays 5000.)
    #[test]
    fn plus_1000_when_attacking_after_digivolving() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &BASE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        // Basemon (Lv.3) over Tanemon (the egg), in play; Carrier in hand to digivolve into.
        g.players[0]
            .battle
            .push(inst(1, &["BT1-007", "T-BASE"], false));
        g.players[0].hand = vec!["T-CARR".into()];
        g.players[1].battle.push(inst(2, &["T-FOE"], true)); // suspended → legal attack target
        let mut e = Engine::new(g, &reg);
        // Digivolve Basemon → Carrier (sets `digivolved_this_turn`).
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        // Now attack: the inherited [When Attacking] sees the digivolve and grants +1000.
        let mut e2 = Engine::new(e.committed().clone(), &reg);
        assert_eq!(
            e2.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::Idle
        );
        // Carrier base 5000 + 1000 (digivolved this turn) — read mid-resolution is gone, so assert
        // the ThisTurn buff landed: the instance now carries a +1000 DP buff.
        let c = e2.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            me.buffs().iter().any(
                |b| b.kind == BuffKind::Dp(1000) && b.duration == crate::DurationData::ThisTurn
            ),
            "the +1000 DP buff was applied after digivolving this turn"
        );
    }

    // Without a digivolve this turn, the inherited box does nothing.
    #[test]
    fn no_bonus_without_digivolving() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(inst(1, &["BT1-007", "T-CARR"], false));
        g.players[1].battle.push(inst(2, &["T-FOE"], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            !me.buffs().iter().any(|b| b.kind == BuffKind::Dp(1000)),
            "no digivolve this turn → no +1000 buff"
        );
    }
}
