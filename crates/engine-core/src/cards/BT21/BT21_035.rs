//! BT21-035 Flamedramon（フレイドラモン） — Digimon / Blue·Red / Lv.4 / DP 6000 / play 6 / Armor Form / Free / [Dragonkin].
//! Digivolve: Blue·Red Lv.3: Cost 3 (printed dual-colour → TWO single-colour OR lines, §4-24).
//! Effect: [Special Digivolution Condition] [Digivolve] [Veemon]: Cost 2
//!         ＜Armor Purge＞
//!         [When Digivolving] This Digimon gets +2000 DP until your opponent's turn ends.
//!         [Your Turn] [Once Per Turn] When this Digimon's attack target changes, this Digimon unsuspends.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]`: +2000 DP to self until the opponent's turn ends.
//!
//! References: §16-19, §2-3-2.

use crate::cards::prelude::*;

fn when_digivolving_buff(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 2000,
        duration: until_their_turn_end(ctx),
    }]))
}

fn on_target_switched_unsuspend(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::TargetSwitched { attacker } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if Some(attacker.clone()) != ctx.self_iid.clone() {
        return Ok(Outcome::Nothing); // "THIS Digimon's attack target"
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: attacker }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-035",
    name: "フレイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Veemon]: Cost 2 (armor digivolve — exact name).
        DigivolveReq {
            cost: 2,
            name_exact: Some("ブイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    properties: &[Property::ArmorPurge],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon's attack target changes, this Digimon unsuspends.",
                "【自分のターン】[ターンに1回]このデジモンのアタックの対象が変更されたとき、このデジモンをアクティブにする。",
                "【我方回合】［每回合1次］此數碼寶貝的攻擊對象變更時，將此數碼寶貝置為活動狀態。",
                "【我方的回合】[每回合1次]当此数码宝贝的攻击对象被变更时，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] This Digimon gets +2000 DP until your opponent's turn ends.",
                "【進化時】相手のターン終了まで、このデジモンをDP+2000。",
                "【進化時】在對方回合結束前，此數碼寶貝的DP值+2000。",
                "【进化时】直到对方的回合结束为止，此数码宝贝的DP+2000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_buff(ctx),
            },
        ),
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_target_switched_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEEMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A <Blocker> defender to force the attack-target switch.
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn static_data() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ブイモン") && r.cost == 2)
        );
        assert!(CARD.properties.contains(&Property::ArmorPurge));
        assert!(
            test_base_traits(&CARD).any(|t| t == "アーマー体"),
            "§2-3-2: the form cell IS a trait, so [Armor Form] arrives through `form`"
        );
        assert_eq!(CARD.attribute.as_trait(), ["フリー"]);
    }

    // Armor digivolve from [Veemon] (cost 2) → [When Digivolving] +2000 DP to self.
    #[test]
    fn armor_digivolve_buffs_self() {
        let reg = Registry::new(vec![&CARD, &VEEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-VEE"], false)); // a Veemon source
        g.players[0].hand = vec!["BT21-035".into()];
        g.players[0].deck = vec!["T-VEE".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // The Blue/Red Veemon source matches the blue-Lv.3 / red-Lv.3 (cost 3) AND the
            // name_exact Veemon (cost 2) lines → ChooseMode over distinct costs [2, 3]; Number(0)
            // = the cost-2 Veemon armor line.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5 - 2, "the [Veemon] line cost 2");
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            6000 + 2000,
            "[When Digivolving] +2000 DP"
        );
    }

    // [Your Turn][OPT]: a <Blocker> switches Flamedramon's attack target → it unsuspends.
    #[test]
    fn unsuspends_when_target_switched() {
        let reg = Registry::new(vec![&CARD, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-035"], false)); // attacker (unsuspended, will suspend on attack)
        g.players[1].battle.push(inst(2, &["T-BLK"], false)); // <Blocker>
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // p1 declares the block → target switches → Flamedramon's box unsuspends it.
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Flamedramon unsuspended on the target switch"
        );
    }
}
