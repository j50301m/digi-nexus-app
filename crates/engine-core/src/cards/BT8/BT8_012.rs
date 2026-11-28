//! BT8-012 Flamedramon（フレイドラモン） — Red/Blue Digimon, Lv.4, DP 5000, play cost 5, Armor Form, [Dragonkin], Free.
//! Digivolve: Red Lv.3: Cost 3.
//! Special Digivolution Condition: [Digivolve] 2 from [Veemon].
//! Effect: ＜Armor Purge＞ (When this Digimon would be deleted, you may trash the top card of this
//!         Digimon to prevent that deletion.)
//!         [When Attacking] This Digimon gets +3000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1701, §16-19.

use crate::cards::prelude::*;

fn when_attacking_plus_3000(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 3000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-012",
    name: "フレイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Blue],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed Lv.3 red line (oracle "Red 3 from Lv.3").
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // [Special Digivolution Condition] [Digivolve] 2 from [Veemon] — name-exact, colour/level-agnostic.
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("ブイモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] This Digimon gets +3000 DP for the turn.",
            "【アタック時】このターンの間、このデジモンをDP+3000。",
            "【攻擊時】此回合內，此數碼寶貝的DP值+3000。",
            "【攻击时】本回合中，此数码宝贝的DP+3000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_plus_3000(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEEMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A non-Veemon Lv.3 — does NOT satisfy the [Veemon] armor line (a different name).
    static NOTVEE: CardDef = CardDef {
        number: "T-NV",
        name: "ホークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC_OPT: CardDef = CardDef {
        number: "T-SEC",
        name: "Secopt",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A big suspended foe to make Flamedramon LOSE a battle (testing ＜Armor Purge＞).
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g
    }

    // The [Veemon] armor line: digivolve Flamedramon onto a Veemon for cost 2.
    #[test]
    fn armor_digivolves_from_veemon_for_2() {
        let reg = Registry::new(vec![&CARD, &VEEMON]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-VEE"], false));
        g.players[0].hand = vec!["BT8-012".into()];
        g.players[0].deck = vec!["T-VEE".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-VEE".to_string(), "BT8-012".to_string()],
            "Flamedramon stacked onto Veemon via the armor line"
        );
    }

    // A non-Veemon Lv.3 cannot use the [Veemon] line (and the printed Red-Lv.3 line needs red, so a
    // blue Hawkmon satisfies neither) → the digivolve is illegal.
    #[test]
    fn cannot_armor_from_non_veemon() {
        let reg = Registry::new(vec![&CARD, &NOTVEE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-NV"], false));
        g.players[0].hand = vec!["BT8-012".into()];
        let mut e = Engine::new(g, &reg);
        // Illegal digivolve → no-op (stays Idle, the hand card remains).
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].hand,
            vec!["BT8-012".to_string()],
            "not digivolved"
        );
    }

    // [When Attacking] +3000: Flamedramon (5000) attacking the player reaches 8000 DP for the turn.
    #[test]
    fn when_attacking_plus_3000_dp() {
        let reg = Registry::new(vec![&CARD, &SEC_OPT]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-012"], false));
        g.players[1].security = vec!["T-SEC".into()]; // 1 Option security → checked, no battle
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            8000,
            "5000 + 3000 (the [When Attacking] buff persists for the turn)"
        );
    }

    // Q1701 + ＜Armor Purge＞: Flamedramon (over a Veemon) attacks a 9000 foe. +3000 makes it 8000 —
    // still < 9000 → it LOSES and would be deleted; ＜Armor Purge＞ trashes its top card to survive
    // as the Veemon beneath. The +3000 was on the instance, already applied (Q1701).
    #[test]
    fn armor_purge_survives_a_lost_battle() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &BIG]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-VEE", "BT8-012"], false)); // Flamedramon over Veemon
        g.players[1].battle.push(inst(10, &["T-BIG"], true)); // 9000 suspended target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            // Any [When Attacking] confirmation + the ＜Armor Purge＞ yes/no → always yes.
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT8-012".to_string()),
            "＜Armor Purge＞ trashed the Flamedramon top card"
        );
        let inst = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert_eq!(
            inst.and_then(|i| i.stack_top()).map(String::as_str),
            Some("T-VEE"),
            "the instance survives as the Veemon beneath"
        );
    }
}
