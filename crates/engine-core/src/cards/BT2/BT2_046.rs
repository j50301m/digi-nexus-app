//! BT2-046 MetalTyrannomon（メタルティラノモン） — Green Digimon, Lv.5, DP 6000, play cost 7, Perfect, [Cyborg], Virus.
//! Digivolve: Green Lv.4: Cost 2.
//! Effect: (none)
//! Inherited: [Your Turn] When this Digimon deletes one of your opponent's level 6 or higher
//!            Digimon in battle, unsuspend this Digimon.
//! Security: (none)

use crate::cards::prelude::*;

fn when_winning_unsuspend(ctx: &Ctx) -> RunResult {
    // [Your Turn]: only on the controller's own turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::WonBattle { winner, loser_top } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // "level 6 or higher Digimon": read the deleted opponent's pre-deletion top level. An empty
    // id (old paused save) / unknown card reads no level → the gate fails closed.
    let loser_lv = ctx
        .registry
        .get(loser_top)
        .map_or(CardNumber::ABSENT, |d| d.printed_level());
    if loser_lv < 6 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend {
        iid: winner.clone(),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-046",
    name: "メタルティラノモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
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
    traits: &[crate::TypeTrait::CYBORG],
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
            "[Your Turn] When this Digimon deletes one of your opponent's level 6 or higher Digimon in battle, unsuspend this Digimon.",
            "【自分のターン】このデジモンがバトルでLv.6以上の相手のデジモンだけを消滅させたとき、このデジモンをアクティブにする。",
            "【我方回合】此數碼寶貝在對戰中只消滅對方Lv.6以上的數碼寶貝時，此數碼寶貝置為活動狀態。",
            "【我方的回合】当此数码宝贝通过战斗仅有对方Lv.6或更高等级的数码宝贝被消灭时，将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_winning_unsuspend(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The Lv.6 top over MetalTyrannomon that wins battles (and attacks while suspended).
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Topsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    // A Lv.6 opponent (13000) — at level 6, so the deletion of it triggers the unsuspend.
    static FOE6: CardDef = CardDef {
        number: "T-FOE6",
        name: "Foesixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A Lv.5 opponent (11000) — below level 6, so winning against it does NOT unsuspend.
    static FOE5: CardDef = CardDef {
        number: "T-FOE5",
        name: "Foefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // N4: deleting a level-6 opponent in battle unsuspends the carrier (it attacked suspended,
    // and after winning it is rotated upright again).
    #[test]
    fn deleting_a_lv6_opponent_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &TOP6, &FOE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Attacker: TOP6 over MetalTyrannomon (inherited). 13000 beats the 11000 Lv.6 foe.
        g.players[0]
            .battle
            .push(inst(1, &["BT2-046", "T-TOP6"], false));
        g.players[1].battle.push(inst(10, &["T-FOE6"], true)); // suspended 11000 Lv.6 target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // foe deleted
        let winner = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("winner");
        assert!(
            !winner.suspended,
            "the winner was unsuspended (it deleted a Lv.6)"
        );
    }

    // N4 negative: deleting a level-5 opponent does NOT unsuspend (the attack left it suspended).
    #[test]
    fn deleting_a_lv5_opponent_does_not_unsuspend() {
        let reg = Registry::new(vec![&CARD, &TOP6, &FOE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(inst(1, &["BT2-046", "T-TOP6"], false));
        g.players[1].battle.push(inst(10, &["T-FOE5"], true)); // suspended 10000 Lv.5 target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // foe deleted
        // The attack itself suspended the attacker; the Lv.5 win does not unsuspend it.
        let winner = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("winner");
        assert!(winner.suspended, "level-5 win → no unsuspend");
    }
}
