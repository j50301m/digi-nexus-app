//! BT1-077 Okuwamon（オオクワモン） — Green Lv.5 Digimon, DP 6000, play cost 7, Ultimate, [Insectoid], Virus.
//! Digivolve: Lv.4 Green: Cost 2.
//! Effect: (none)
//! Inherited: [Your Turn] When this Digimon deletes an opponent's Digimon in battle and survives,
//!            gain 1 memory.
//! Security: (none)
//!
//! Inherited battle-win trigger (`When::WhenWinningBattle`, `ActiveAt::Inherited`, live while this
//! card is a digivolution card under the surviving winner). The engine fires it only after a §14
//! Digimon-vs-Digimon battle where the carrier deleted its opponent AND survived (post
//! `<Retaliation>`); the `run` adds the `[Your Turn]` gate (a blocker can win a battle on the
//! opponent's turn — that must NOT trigger) and gains 1 memory.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-077",
    name: "オオクワモン",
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
    traits: &[crate::TypeTrait::INSECTOID],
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
            "[Your Turn] When this Digimon deletes an opponent's Digimon in battle and survives, gain 1 memory.",
            "【自分のターン】このデジモンがバトルで相手のデジモンだけを消滅させたとき、メモリーを+1する。",
            "【我方回合】此數碼寶貝在對戰中消滅對方數碼寶貝時，記憶體+1。",
            "【我方的回合】当此数码宝贝通过战斗仅有对方的数码宝贝被消灭时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // [Your Turn]: only on the controller's own turn.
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

    // A Lv.6 top (no Piercing) that sits over Okuwamon and wins battles.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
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
        g.memory = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-077", "T-TOP"], false));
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
        assert_eq!(c.memory, 1); // gained 1 memory
    }
}
