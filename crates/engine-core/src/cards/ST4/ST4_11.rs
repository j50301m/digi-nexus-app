//! ST4-11 MegaKabuterimon（アトラーカブテリモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Insectoid], Vaccine.
//! Digivolve: cost 3 from a Lv.4 Green.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in
//!            battle and survives, trash the top card of your opponent's security stack.
//! Security: (none)
//!
//! M-B: inherited battle-win trigger (`When::WhenWinningBattle`, live while MegaKabuterimon
//! is a digivolution card under the surviving winner). The engine fires it only after a §14
//! Digimon-vs-Digimon battle where the carrier deleted its opponent AND survived (post
//! `<Retaliation>`); the `run` adds the `[Your Turn]` gate (`turn == controller`) and trashes
//! the opponent's top security card (`Op::TrashSecurityTop`). `[Once Per Turn]`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST4-11",
    name: "アトラーカブテリモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    colors: &[Color::Green],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
            "【我方的回合】［每回合1次］",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle and survives, trash the top card of your opponent's security stack.",
            "【自分のターン】[ターンに1回]このデジモンがバトルで相手のデジモンだけを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
            "【我方回合】[每回合1次]此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。。",
            "【我方的回合】［每回合1次］当此数码宝贝通过战斗仅有对方的数码宝贝被消灭时，丢弃对方安防区最上方的1张卡牌。",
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
                // [Your Turn]: only on the controller's own turn (a blocker can win a battle on
                // the opponent's turn — that does NOT trigger this).
                if ctx.game.turn() != ctx.controller {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                    player: 1 - ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 top (no Piercing) that sits over MegaKabuterimon and wins battles.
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
    // Same, but with <Blocker> so it can block on the opponent's turn (the [Your Turn] gate).
    static TOP_BLK: CardDef = CardDef {
        number: "T-TOPB",
        name: "TopBlkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        properties: &[Property::Blocker],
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
    // A 12000 attacker for the equal-DP double-KO case.
    static EQUAL: CardDef = CardDef {
        number: "T-EQ",
        name: "Equalmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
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

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn winning_a_battle_trashes_opponent_security_top() {
        let reg = Registry::new(vec![&CARD, &TOP, &WEAK, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p0 attacker: MegaKabuterimon (inherited) under a 12000 top.
        g.players[0]
            .battle
            .push(stack_of(1, &["ST4-11", "T-TOP"], false));
        g.players[1].battle.push(stack_of(10, &["T-WEAK"], true)); // suspended 4000 target
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()]; // 2-card stack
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
        assert_eq!(c.players[1].security.len(), 1); // M-B trashed the top security card
    }

    #[test]
    fn equal_dp_double_ko_does_not_trigger() {
        // §14-2-1: equal DP ⇒ both lose. The carrier does NOT survive ⇒ no trigger.
        let reg = Registry::new(vec![&CARD, &TOP, &EQUAL, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST4-11", "T-TOP"], false)); // 12000
        g.players[1].battle.push(stack_of(10, &["T-EQ"], true)); // 12000 suspended
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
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
        assert_eq!(c.players[1].security.len(), 2); // NO trash (didn't survive)
    }

    #[test]
    fn blocker_win_on_opponents_turn_is_gated_by_your_turn() {
        // [Your Turn]: on the OPPONENT's turn, the carrier blocks and wins a battle, but the
        // trigger must not fire (it would trash p1's own — i.e. the controller's-opponent's —
        // security). p1 attacks; p0 blocks with the 12000 <Blocker> carrier and wins.
        let reg = Registry::new(vec![&CARD, &TOP_BLK, &WEAK, &SECOPT]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // keep memory on p1's side so the turn doesn't end
        g.players[0]
            .battle
            .push(stack_of(2, &["ST4-11", "T-TOPB"], false)); // p0 blocker carrier
        g.players[1].battle.push(stack_of(1, &["T-WEAK"], false)); // p1's 4000 attacker
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // block with the carrier
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 1)); // p1's attacker deleted in battle
        assert!(c.players[0].battle.iter().any(|i| i.iid == 2)); // carrier survives
        assert_eq!(c.players[1].security.len(), 2); // [Your Turn] gate ⇒ NO trash
    }
}
