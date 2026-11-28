//! BT3-050 Stingmon（スティングモン） — Green Digimon, Lv.4, DP 5000, play cost 6, Champion, [Insectoid], Free.
//! Digivolve: Green Lv.3: Cost 1.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in
//!            battle and survives, gain 1 memory.
//! Security: (none)
//!
//! M-B: inherited battle-win trigger (`When::WhenWinningBattle`, live while Stingmon is a
//! digivolution card under the surviving winner). The engine fires it only after a §14
//! Digimon-vs-Digimon battle where the carrier deleted its opponent AND survived (post
//! ＜Retaliation＞); the `run` adds the `[Your Turn]` gate (`turn == controller`) and gains 1
//! memory. `[Once Per Turn]`. Mirrors ST4-11 MegaKabuterimon (a gain instead of a security trash).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-050",
    name: "スティングモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 1,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】[每回合1次]",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle and survives, gain 1 memory.",
            "【自分のターン】[ターンに1回]このデジモンがバトルで相手のデジモンだけを消滅させたとき、メモリーを+1する。",
            "【我方回合】[每回合1次]此數碼寶貝在對戰中消滅對方數碼寶貝時，記憶體+1。",
            "【我方的回合】[每回合1次]当此数码宝贝通过战斗仅有对方的数码宝贝被消灭时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                // [Your Turn]: only on the controller's own turn (a blocker can win a battle on the
                // opponent's turn — that does NOT trigger this).
                if ctx.game.turn() != ctx.controller {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 top (no Piercing) that sits over Stingmon and wins battles.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A 9000 attacker for the equal-DP double-KO case.
    static EQUAL: CardDef = CardDef {
        number: "T-EQ",
        name: "Equalmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn winning_a_battle_gains_one_memory() {
        let reg = Registry::new(vec![&CARD, &TOP, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        // p0 attacker: Stingmon (inherited) under a 9000 top.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT3-050", "T-TOP"], false));
        g.players[1].battle.push(stack_of(10, &["T-WEAK"], true)); // suspended 4000 target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // target deleted
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1)); // winner survives
        assert_eq!(c.memory, 4, "+1 memory from the battle win");
    }

    #[test]
    fn equal_dp_double_ko_does_not_trigger() {
        // §14-2-1: equal DP ⇒ both lose. The carrier does NOT survive ⇒ no trigger.
        let reg = Registry::new(vec![&CARD, &TOP, &EQUAL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT3-050", "T-TOP"], false)); // 9000
        g.players[1].battle.push(stack_of(10, &["T-EQ"], true)); // 9000 suspended
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // carrier also deleted
        assert_eq!(c.memory, 3, "no gain — the carrier didn't survive");
    }
}
