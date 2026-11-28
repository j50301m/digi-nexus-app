//! EX3-001 Bebydomon（ベビドモン） — Blue Digi-Egg, Lv.2, In-Training, [Baby Dragon], rarity U.
//! Effect: (none)
//! Inherited: [All Turns][Once Per Turn] When this Digimon with [Dramon] or [Examon] in its name
//!            becomes unsuspended, this Digimon gets +1000 DP for the turn.
//! Security: (none)
//!
//! References: Q3369, §2-3-1.

use crate::card_query::catalog::ex3_001 as query;
use crate::cards::prelude::*;

fn on_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Digimon becomes unsuspended"
    }
    // "this Digimon with [Dramon] or [Examon] in its name" — read the carrier's effective name.
    if !(ctx.matches_name(&me, &query::NAME_CONTAINS_1)
        || ctx.matches_name(&me, &query::NAME_CONTAINS_EXAMON))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 1000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-001",
    name: "ベビドモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BABY_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns][Once Per Turn]",
            "【お互いのターン】［ターンに1回］",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns][Once Per Turn] When this Digimon with [Dramon] or [Examon] in its name becomes unsuspended, this Digimon gets +1000 DP for the turn.",
            "【お互いのターン】［ターンに1回］名称に「ドラモン」か「エグザモン」を含むこのデジモンがアクティブになったとき、このターンの間、このデジモンをDP+1000。",
            "【雙方回合】［每回合1次］名稱包含「龍獸」或「艾克薩獸」的此數碼寶貝為活動狀態時，在這個回合，此數碼寶貝的DP值+1000。",
            "【双方的回合】[每回合1次]当名称中包含“龙兽”或“艾可萨兽”的此数码宝贝转换为活跃状态时，本回合中，此数码宝贝的DP+1000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnsuspended,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1, // [Once Per Turn]
            condition: None,
            run: |ctx| on_unsuspend(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dramon]-named Lv.3 carrier so Bebydomon rides as its digivolution card.
    static DRAMON_TOP: CardDef = CardDef {
        number: "T-DRA",
        name: "コアドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A carrier WITHOUT [Dramon]/[Examon] in its name (must NOT get the +1000).
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "Seadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A driver whose [Main] unsuspends iid 1 (the actual transition that fires WhenUnsuspended).
    static DRIVER: CardDef = CardDef {
        number: "T-DRV",
        name: "Drivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Unsuspend {
                            iid: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // A [Dramon] carrier over Bebydomon: unsuspending it grants +1000 DP for the turn.
    #[test]
    fn unsuspend_grants_1000_when_dramon_name() {
        let reg = Registry::new(vec![&CARD, &DRAMON_TOP, &DRIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle = vec![
            inst(1, &["EX3-001", "T-DRA"], true), // suspended → real transition on unsuspend
            inst(2, &["T-DRV"], false),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        // 3000 printed + 1000 for the turn.
        assert_eq!(
            crate::collect_modifiers(c, &reg, 1)
                .iter()
                .filter_map(|m| match m {
                    Modifier::Dp(v) => Some(*v),
                    _ => None,
                })
                .sum::<i32>(),
            1000,
            "Coredramon carrier got +1000 DP"
        );
    }

    // A non-[Dramon]/[Examon] carrier: no DP buff.
    #[test]
    fn no_buff_without_dramon_examon_name() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &DRIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle = vec![
            inst(1, &["EX3-001", "T-PLN"], true),
            inst(2, &["T-DRV"], false),
        ];
        let mut e = Engine::new(g, &reg);
        e.act(Action::ActivateMain { iid: 2 });
        let c = e.committed();
        assert!(
            !crate::collect_modifiers(c, &reg, 1)
                .iter()
                .any(|m| matches!(m, Modifier::Dp(_))),
            "no DP buff without [Dramon]/[Examon] in the carrier's name"
        );
    }
}
