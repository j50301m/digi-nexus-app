//! EX3-044 Brakedramon（ブレイクドラモン） — Digimon / Green / Lv.6 / DP 12000 / play cost 12 / Mega / Virus /
//!   [Machine Dragon].
//! Digivolve: (printed) Green/Blue Lv.5: Cost 4 (§4-24 OR → two single-colour lines);
//!            (special)  [Digivolve]3 from [Groundramon] or [Wingdramon].
//! [Effect]
//!   [All Turns][Once Per Turn] When this Digimon becomes suspended, suspend 1 of your opponent's Digimon.
//!   [All Turns][Once Per Turn] When one of your Digimon with [Dramon] or [Examon] in its name deletes
//!     an opponent's Digimon in battle and survives, trash the top card of your opponent's security stack.
//! [Inherited]
//!   [All Turns][Once Per Turn] When one of your Digimon with [Dramon] or [Examon] in its name deletes
//!     an opponent's Digimon in battle and survives, trash the top card of your opponent's security stack.
//! [Security] (none)
//!
//! References: §14.

use crate::card_query::catalog::ex3_044 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_044::SUSPEND_OPP;

/// `[All Turns][OPT]`: when THIS Digimon becomes suspended, suspend 1 opponent Digimon.
fn on_self_suspended(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|member| Some(member.iid.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing); // "When THIS Digimon becomes suspended"
    }
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &SUSPEND_OPP,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

/// `[All Turns][OPT]` (printed + inherited, same body) on `When::WhenAllyWinsBattle`: when any of your
/// Digimon with [Dramon]/[Examon] in its name wins a §14 battle (deleting an opponent's Digimon) and
/// survives → trash the top card of the opponent's security stack.
fn on_dramon_examon_wins_battle(ctx: &Ctx) -> RunResult {
    let Event::WonBattle { winner, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let winner = winner.clone();
    // The NEW-9 sweep scopes the event to the winner controller's OWN board (incl. the winner itself),
    // so the winner is friendly. Gate on the winner's EFFECTIVE name having [Dramon]/[Examon].
    if !(ctx.matches_name(&winner, &query::PRINTED_1)
        || ctx.matches_name(&winner, &query::PRINTED_2))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-044",
    name: "ブレイクドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Printed "Green/Blue Lv.5 cost 4" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve]3 from [Groundramon] or [Wingdramon].
        DigivolveReq {
            cost: 3,
            name_exact: Some("グラウンドラモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 3,
            name_exact: Some("ウイングドラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When one of your Digimon with [Dramon] or [Examon] in its name deletes an opponent's Digimon in battle and survives, trash the top card of your opponent's security stack.",
                "【お互いのターン】［ターンに1回］名称に「ドラモン」か「エグザモン」を含む自分のデジモンがバトルで相手のデジモンだけを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］我方名稱包含「龍獸」或「艾克薩獸」的數碼寶貝在對戰中只消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当我方名称中包含“龙兽”或“艾可萨兽”的数码宝贝通过战斗仅将对方数码宝贝消灭时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When this Digimon becomes suspended, suspend 1 of your opponent's Digimon.",
                "【お互いのターン】［ターンに1回］このデジモンがレストしたとき、相手のデジモン1体をレストさせる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，使對方1隻數碼寶貝休息。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When one of your Digimon with [Dramon] or [Examon] in its name deletes an opponent's Digimon in battle and survives, trash the top card of your opponent's security stack.",
                "【お互いのターン】［ターンに1回］名称に「ドラモン」か「エグザモン」を含む自分のデジモンがバトルで相手のデジモンだけを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］我方名稱包含「龍獸」或「艾克薩獸」的數碼寶貝在對戰中只消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当我方名称中包含“龙兽”或“艾可萨兽”的数码宝贝通过战斗仅将对方数码宝贝消灭时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_self_suspended(ctx),
            },
        ),
        Effect::new(
            When::WhenAllyWinsBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_dramon_examon_wins_battle(ctx),
            },
        ),
        Effect::new(
            When::WhenAllyWinsBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_dramon_examon_wins_battle(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dramon]-named winner strong enough to win a battle.
    static DRAMON_WIN: CardDef = CardDef {
        number: "T-DW",
        name: "コアドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A non-[Dramon]/[Examon] winner (control).
    static PLAIN_WIN: CardDef = CardDef {
        number: "T-PW",
        name: "Plantmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let t = ctx.pick_digimon_prompt(
                        crate::FilterData::your_digimon().exclude(ctx.self_iid.clone()),
                        false,
                        &PromptRef::position(0),
                    )?;
                    Ok(match t {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Suspend { iid }])
                        }
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND colour line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("グラウンドラモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ウイングドラモン") && r.cost == 3)
        );
    }

    // effect[0]: an effect suspends Brakedramon → it suspends 1 opponent Digimon.
    #[test]
    fn becomes_suspended_suspends_one_opponent() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-044"], false)); // Brakedramon (the suspend target)
        g.players[0].battle.push(inst(2, &["T-SUS"], false)); // the effect-suspender
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the opponent target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && !options.contains(&10) =>
                {
                    e.answer_choice(Answer::Iids(vec![1])) // the suspender suspends Brakedramon
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // Brakedramon suspends the opponent
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "opponent suspended"
        );
    }

    // effect[1]: a [Dramon]-name ally wins a battle → trash the opponent's top security card.
    #[test]
    fn dramon_ally_battle_win_trashes_opp_security() {
        let reg = Registry::new(vec![&CARD, &DRAMON_WIN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-044"], false)); // Brakedramon (the reactor)
        g.players[0].battle.push(inst(2, &["T-DW"], false)); // a [Dramon] attacker (9000)
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // a weak suspended loser
        g.players[1].security = vec![SecCard::down("T-FOE".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "loser deleted in battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "opponent's top security trashed by the reactor"
        );
    }

    // Box coverage: effect[2], the INHERITED copy of the same body — Brakedramon BURIED
    // under a [Dramon]-named top, which then wins the battle itself. The printed effect[1] is
    // `ActiveAt::Top` and therefore dead here, so the single security trash can only come from the
    // inherited box.
    #[test]
    fn inherited_dramon_win_trashes_opp_security() {
        let reg = Registry::new(vec![&CARD, &DRAMON_WIN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        // Brakedramon buried under Coredramon → only the inherited box is live.
        g.players[0]
            .battle
            .push(inst(1, &["EX3-044", "T-DW"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        g.players[1].security = vec![SecCard::down("T-FOE".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "loser deleted in battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the inherited box trashed the opponent's top security card"
        );
    }

    // A non-[Dramon]/[Examon] winner does NOT trigger the security trash.
    #[test]
    fn plain_winner_does_not_trash_security() {
        let reg = Registry::new(vec![&CARD, &PLAIN_WIN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-044"], false));
        g.players[0].battle.push(inst(2, &["T-PW"], false)); // a plain 9000 attacker
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        g.players[1].security = vec![SecCard::down("T-FOE".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "loser deleted in battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "a non-[Dramon]/[Examon] winner does not trash security"
        );
    }
}
