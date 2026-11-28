//! BT24-015 MetalGreymon（メタルグレイモン） — Digimon / Red+Black / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Cyborg]/[Titan]/[TS].
//! Digivolve: Red/Black Lv.4: Cost 4 (§4-24 — TWO single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Greymon] in name or w/[TS] trait: Cost 3.
//! [Effect]
//!   [Security] If your opponent has a level 6 or higher Digimon, play this card without
//!   battling and without paying the cost.
//!   ＜Blocker＞
//!   [All Turns] [Once Per Turn] When attack targets change, delete 1 of your opponent's Digimon
//!   with the lowest DP.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with ＜Blocker＞.
//!
//! References: §12-1-1, §13-1-8-3, §13-1-8-4, §15-16.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_015::BLOCKER_PICK;
use crate::decision::prompt::catalog::bt24_015::LOWEST_PICK;

/// `[Security]`: if the opponent (the attacking side) has a Lv.6+ Digimon, play this card
/// without battling and without paying the cost.
fn security_play_if_opp_lv6(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::opponent_digimon().min_level(6))
        .is_empty()
    {
        return Ok(Outcome::Nothing); // condition unmet → the normal Security-Digimon battle
    }
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard]))
}

/// `[All Turns][OPT]` (`When::TargetSwitched`): delete 1 opponent Digimon with the lowest DP
/// (mandatory).
fn on_target_switched(ctx: &Ctx) -> RunResult {
    let Event::TargetSwitched { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    if opps.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Ruling 57 invariant A: `filter_map` first — a DP-LESS Digimon has no DP to be lowest with
    // (§2-5-3 / Q6480), and with no DP-bearing candidate there is no lowest at all.
    let min_dp = CardNumber::lowest(opps.iter().map(|i| ctx.dp(i)));
    if !min_dp.exists() {
        return Ok(Outcome::Nothing);
    }
    let lowest: Vec<Iid> = opps.into_iter().filter(|i| ctx.dp(i) == min_dp).collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(lowest, 1, 1, &LOWEST_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// Inherited `[When Attacking][OPT]`: delete 1 opponent Digimon with ＜Blocker＞ (mandatory).
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().has_keyword(Property::Blocker),
        false,
        &BLOCKER_PICK,
    )? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Delete { iid: target }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT24-015",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed dual-colour line = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Greymon] in name OR w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with ＜Blocker＞.",
                "【アタック時】[ターンに1回]≪ブロッカー≫を持つ相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］消滅對方1隻持有《格擋》的數碼寶貝。",
                "【攻击时】[每回合1次]消灭对方1只拥有《阻挡者》效果的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When attack targets change, delete 1 of your opponent's Digimon with the lowest DP.",
                "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、最もDPの低い相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］攻擊對象變更時，消滅對方1隻DP值最低的數碼寶貝。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，消灭对方1只DP最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] If your opponent has a level 6 or higher Digimon, play this card without battling and without paying the cost.＜Blocker＞",
                "【セキュリティ】Lv.6以上の相手のデジモンがいるなら、バトルを行わずに、このカードをコストを支払わずに登場させる。≪ブロッカー≫",
                "【安全區】場上存在對方Lv.6以上的數碼寶貝，不進行對戰，這張卡片不需耗費消耗值即可登場。",
                "【安防】若对方场上存在Lv.6或更高等级的数码宝贝，则不进行战斗，并不支付费用登场此卡牌。\n《阻挡者》",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_if_opp_lv6(ctx),
            },
        ),
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_target_switched(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HOST6: CardDef = CardDef {
        number: "T-H6",
        name: "Host6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FRIEND_ATK: CardDef = CardDef {
        number: "T-FA",
        name: "Friendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn digivolve_lines_are_single_colour_or_split() {
        assert_eq!(CARD.digivolve.len(), 4);
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("グレイモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 3)
        );
    }

    // [Security] vs a Lv.6 attacker: MetalGreymon plays to the defender's field WITHOUT
    // battling — the Lv.6 attacker survives, the card is not trashed.
    #[test]
    fn security_plays_without_battling_when_opp_has_lv6() {
        let reg = Registry::new(vec![&CARD, &LV6, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].security = vec![SecCard::down("BT24-015".into())];
        g.players[1].battle.push(inst(10, &["T-L6"], false));
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-015")),
            "MetalGreymon was played to the defender's field for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT24-015"),
            "not trashed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no security battle — the Lv.6 attacker survives"
        );
    }

    // [Security] vs a Lv.4 attacker: the condition fails → the normal Security-Digimon battle
    // (7000 vs 4000) deletes the attacker, and MetalGreymon is trashed (§13-1-8-4).
    #[test]
    fn security_battles_normally_without_lv6() {
        let reg = Registry::new(vec![&CARD, &LV4, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].security = vec![SecCard::down("BT24-015".into())];
        g.players[1].battle.push(inst(10, &["T-L4"], false));
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.4 attacker lost the Security-Digimon battle"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT24-015"),
            "the checked card was trashed after the battle"
        );
    }

    // [All Turns][OPT]: a block switches the attack target → MetalGreymon (a bystander)
    // deletes the opponent's lowest-DP Digimon.
    #[test]
    fn target_switch_deletes_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &FRIEND_ATK, &BLOCKER, &LOW, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-015"], false)); // the observer
        g.players[0].battle.push(inst(2, &["T-FA"], false)); // the friendly attacker
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(10, &["T-BLK"], false)); // the blocker (3000)
        g.players[1].battle.push(inst(11, &["T-LOW"], false)); // the lowest (1000)
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut r = e.answer_choice(Answer::Iids(vec![10])); // p1 blocks → target switch
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![11], "only the tied-lowest (1000) is offered");
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the lowest-DP Digimon was deleted on the switch"
        );
    }

    // Inherited [When Attacking][OPT]: the carrier attacks → delete 1 opponent ＜Blocker＞;
    // the non-Blocker is never offered.
    #[test]
    fn inherited_attack_deletes_a_blocker() {
        let reg = Registry::new(vec![&CARD, &HOST6, &BLOCKER, &LOW, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-015", "T-H6"], false)); // MG buried under a Lv.6
        g.players[1].battle.push(inst(10, &["T-BLK"], false));
        g.players[1].battle.push(inst(11, &["T-LOW"], false));
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the ＜Blocker＞ is offered");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ＜Blocker＞ was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the non-Blocker survives"
        );
    }
}
