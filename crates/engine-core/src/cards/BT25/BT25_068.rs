//! BT25-068 Deltamon（デルタモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Composite]/[Titan]/[TS].
//! Digivolve: Black Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   ＜Collision＞
//!   [All Turns] [Once Per Turn] When this Digimon suspends, ＜De-Digivolve 1＞ 1 of your
//!     opponent's Digimon.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//! Q&A: (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_068::DEDIGIVOLVE_PICK;

/// `[All Turns][OPT]` "when this Digimon suspends, ＜De-Digivolve 1＞ 1 opponent Digimon."
fn on_self_suspend_dedigivolve(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|member| Some(member.iid.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing); // "when THIS Digimon suspends"
    }
    // Mandatory — an empty opponent board auto-resolves to nothing.
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-068",
    name: "デルタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::COMPOSITE,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Collision],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターン1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When this Digimon suspends, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
            "【お互いのターン】[ターン1回]このデジモンがレストしたとき、相手のデジモン1体を≪退化1≫。",
            "【雙方回合】［每回合1次］此數碼寶貝休息時，將對方1隻數碼寶貝《退化1》。",
            "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，将对方的1只数码宝贝《退化1》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1, // [Once Per Turn]
            condition: None,
            run: |ctx| on_self_suspend_dedigivolve(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static L5: CardDef = CardDef {
        number: "T-L5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // [Main] helper Options that suspend / unsuspend iid 1 by effect.
    static SUS: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspendmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static UNSUS: CardDef = CardDef {
        number: "T-UNSUS",
        name: "Unsuspendmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Unsuspend {
                        iid: ctx.game.test_reference(1),
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // Suspending by effect de-digivolves the picked opponent Digimon by 1.
    #[test]
    fn suspend_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &L3, &L4, &SUS]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-068"]));
        g.players[0].hand = vec!["T-SUS".into()];
        g.players[1].battle.push(inst(10, &["T-L3", "T-L4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10);
        assert_eq!(
            opp.map(|i| i.stack().to_vec()),
            Some(vec!["T-L3".to_string()]),
            "the top digivolution card was trashed (§16-12)"
        );
        assert!(c.players[1].trash.iter().any(|t| t == "T-L4"));
    }

    // [Once Per Turn]: a second suspend in the same turn does not fire again.
    #[test]
    fn once_per_turn_caps_the_second_suspend() {
        let reg = Registry::new(vec![&CARD, &L3, &L4, &L5, &SUS, &UNSUS]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-068"]));
        g.players[0].hand = vec!["T-SUS".into(), "T-UNSUS".into(), "T-SUS".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-L3", "T-L4", "T-L5"]));
        let mut e = Engine::new(g, &reg);
        let mut picks = 0;
        for _ in 0..3 {
            let mut r = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 10 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { .. } => {
                        picks += 1;
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
        }
        assert_eq!(picks, 1, "[Once Per Turn] — only the first suspend fired");
        let c = e.committed();
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10);
        assert_eq!(
            opp.map(|i| i.stack().len()),
            Some(2),
            "only one card de-digivolved this turn"
        );
    }

    // With no opponent Digimon the mandatory pick auto-resolves — no decision at all.
    #[test]
    fn no_opponent_digimon_is_a_no_op() {
        let reg = Registry::new(vec![&CARD, &SUS]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-068"]));
        g.players[0].hand = vec!["T-SUS".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::Idle, "no pick with an empty pool");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "still suspended by the option"
        );
    }

    // Static shape: ＜Collision＞ + digivolve lines + inherited [All Turns] +1000 DP.
    #[test]
    fn static_shape_and_inherited_dp() {
        assert!(CARD.properties.contains(&Property::Collision));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 2)
        );

        let reg = Registry::new(vec![&CARD, &L3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-068", "T-L3"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000 + 1000,
            "[All Turns] +1000"
        );
    }
}
