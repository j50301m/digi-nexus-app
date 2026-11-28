//! EX4-035 BlackGargomon（ブラックガルゴモン） — Digimon / Green·Black / Lv.4 / DP 4000 / play cost 4 / Champion /
//!   Vaccine / [Beastkin]. Digivolve: Green/Black 3 from Lv.3.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/[Terriermon] or [Lopmon] in name
//!   ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this Digimon
//!     adds the suspended Digimon's DP and gains ＜Security Attack +1＞ for the attack.)
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When an effect suspends another Digimon, this Digimon gets +2000 DP
//!     until the end of your opponent's turn.
//! [Security] (none)
//!
//! - digivolve: printed Green/Black Lv.3 line = TWO single-colour OR lines. Plus the special "2 from
//!   Lv.3 w/[Terriermon] or [Lopmon] in name" → two name-contains lines cost 2.

use crate::cards::prelude::*;

/// Inherited `[Your Turn][Once Per Turn]`: an effect suspended ANOTHER Digimon → +2000 DP to the
/// host until the opponent's turn ends.
fn inherited_on_other_suspended(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.iid != me && m.by_effect && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 2000,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-035",
    name: "ブラックガルゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name: Some("テリアモン"),
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name: Some("ロップモン"),
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    properties: &[Property::Alliance],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When an effect suspends another Digimon, this Digimon gets +2000 DP until the end of your opponent’s turn.",
            "【自分のターン】[ターンに1回]他のデジモンが効果でレストしたとき、次の相手のターン終了までこのデジモンをDP+2000。",
            "【我方回合】［每回合1次］其他數碼寶貝因效果而休息時，在下一個對方回合結束前此數碼寶貝的DP值+2000。",
            "【我方的回合】[每回合1次]当其它数码宝贝因效果转换为休息状态时，直到下个对方的回合结束为止，此数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_on_other_suspended(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TERRIER: CardDef = CardDef {
        number: "T-TER",
        name: "テリアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A card whose [Main] suspends a chosen own Digimon by an EFFECT (drives the inherited trigger).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspendermon",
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
                    let t = ctx
                        .pick_digimon(crate::FilterData::your_digimon().suspended(false), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Special digivolution: [Terriermon] (Lv.3) → BlackGargomon for cost 2.
    #[test]
    fn special_digivolve_from_terriermon_costs_2() {
        let reg = Registry::new(vec![&CARD, &TERRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-TER"], false));
        g.players[0].hand = vec!["EX4-035".into()];
        g.players[0].deck = vec!["T-TER".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            e.committed().memory,
            3,
            "the [Terriermon] special line cost 2"
        );
    }

    // Inherited [Your Turn][OPT]: when an effect suspends ANOTHER Digimon, the host gains +2000 DP.
    #[test]
    fn inherited_pumps_host_on_other_effect_suspend() {
        let reg = Registry::new(vec![&CARD, &HOST, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // Host over a BlackGargomon digivolution card (EX4-035 buried → inherited live; host DP 6000).
        g.players[0]
            .battle
            .push(inst(1, &["EX4-035", "T-HOST"], false));
        g.players[0].battle.push(inst(2, &["T-HOST"], false)); // the OTHER Digimon to suspend
        g.players[0].battle.push(inst(3, &["T-SUS"], false)); // the suspender
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // suspend iid 2
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            8000,
            "the host gained +2000 DP (6000 → 8000) when another Digimon was effect-suspended"
        );
    }
}
