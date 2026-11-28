//! BT23-041 Kabuterimon（カブテリモン） — Digimon / Green·Yellow / Lv.4 / DP 5000 / play 5 / Champion / Vaccine /
//!   [Insectoid]/[Hudie]/[CS].
//! Digivolve: Green·Yellow Lv.3: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.3 w/[CS]
//!   trait: Cost 2.
//! [Effect]
//!   ＜Alliance＞
//!   [All Turns] [Once Per Turn] When this Digimon suspends, 1 of your Digimon gains ＜Piercing＞
//!     and +3000 DP for the turn.
//! [Inherited] (none)
//! [Security] (none)
//! (no official Q&A)
//!
//! - dual colour → TWO single-colour OR printed lines (§4-24) + the [CS]-trait special line.
//!
//! References: §4-13.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_041::BUFF_PICK;

/// `[All Turns][OPT]`: when THIS Digimon suspends, 1 of your Digimon gains ＜Piercing＞ + +3000 DP.
fn on_self_suspend_buff(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| m.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Digimon suspends"
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Piercing,
            duration: Duration::ThisTurn,
        },
        Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-041",
    name: "カブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[CS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::INSECTOID,
        crate::TypeTrait::HUDIE,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::Alliance],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When this Digimon suspends, 1 of your Digimon gains ＜Piercing＞ and +3000 DP for the turn.",
            "【お互いのターン】[ターンに1回]このデジモンがレストしたとき、ターン終了まで、自分のデジモン1体は≪貫通≫を得て、DP+3000。",
            "【雙方回合】［每回合1次］此數碼寶貝休息時，在回合結束前，我方1隻數碼寶貝獲得《貫通》、DP值+3000。",
            "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，直到回合结束为止，我方的1只数码宝贝获得《贯通》效果，且DP+3000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_self_suspend_buff(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 Main driver that suspends the fixed iid 1 (a real effect suspend → Event::Suspended).
    static SUSP: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // Same driver, but suspending iid 2 (NOT the Kabuterimon).
    static SUSP2: CardDef = CardDef {
        number: "T-SUSP2",
        name: "Susp2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 1; // the opponent acts (their effect suspends p0's Kabuterimon)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // p0-view axis: p1 acts
        g.next_iid = 40;
        g
    }

    // [All Turns][OPT]: an effect suspending THIS Digimon → 1 of your Digimon (the ally) gains
    // ＜Piercing＞ and +3000 DP for the turn.
    #[test]
    fn self_suspend_grants_piercing_and_dp() {
        let reg = Registry::new(vec![&CARD, &ALLY, &SUSP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-041"]));
        g.players[0].battle.push(inst(2, &["T-ALLY"]));
        g.players[1].battle.push(inst(9, &["T-SUSP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended)
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Piercing),
            "the ally gained ＜Piercing＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            3000 + 3000,
            "+3000 DP for the turn"
        );
    }

    // Scope: suspending ANOTHER of your Digimon does not fire the box.
    #[test]
    fn other_suspend_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &ALLY, &SUSP2]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-041"]));
        g.players[0].battle.push(inst(2, &["T-ALLY"]));
        g.players[1].battle.push(inst(9, &["T-SUSP2"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 9 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no trigger — the suspended Digimon is not this one"
        );
        let c = e.committed();
        assert!(!crate::has_keyword(c, &reg, 2, Property::Piercing));
        assert_eq!(crate::effective_dp(c, &reg, 2), 3000, "no buff landed");
    }
}
