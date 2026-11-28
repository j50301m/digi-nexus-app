//! BT17-043 Terriermon（テリアモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / digivolve Green 0 from Lv.2
//!   / Rookie / Vaccine / [Beast].
//! Effect: [Your Turn] [Once Per Turn] When an effect plays one of your [Terriermon], [Lopmon] or
//!           green Tamers, you may suspend 1 of your opponent's Digimon.
//! Inherited: [All Turns] While this Digimon is suspended, it gets +1000 DP.
//! Security: (none)
//! Q&A:
//!   Q2797 — this card's `[Your Turn]` effect DOES trigger when this card itself is played by another
//!     card's effect (the trigger is "an effect plays one of your [Terriermon]…", and this card is a
//!     [Terriermon] played by an effect).

use crate::card_query::catalog::bt17_043 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_043::SUSPEND_OPP;
use crate::decision::prompt::catalog::bt17_043::SUSPEND_PICK;

/// "[Terriermon] or [Lopmon]" — a Digimon whose name contains either (alias-aware, §A7).
fn terriermon_or_lopmon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_TERRIERMON) || d.matches_name(&query::NAME_EXACT_LOPMON)
}

/// "[Your Turn][OPT] when an effect plays one of your [Terriermon]/[Lopmon] (Digimon) or a green
/// Tamer" → you may suspend 1 opponent Digimon. Shared body for both Whens; the played-card's player
/// and the played card's eligibility are read from whichever event half fired.
fn react_to_play_trigger(ctx: &Ctx) -> bool {
    ctx.game.turn() == ctx.controller
        && ctx.event.plays().iter().any(|play| {
            play.by_effect
                && play.player == ctx.controller
                && top_card_def(ctx.game, ctx.registry, play.iid.clone()).is_some_and(|d| {
                    (play.is_digimon && terriermon_or_lopmon(&d))
                        || (play.is_tamer && d.has_color(Color::Green))
                })
        })
}

fn react_to_play(ctx: &ActivationCtx) -> RunResult {
    // "you may suspend 1 of your opponent's Digimon."
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_OPP, |ctx| {
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-043",
    name: "テリアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When an effect plays one of your [Terriermon], [Lopmon] or green Tamers, you may suspend 1 of your opponent's Digimon.",
            "【自分のターン】[ターンに1回]効果で自分の「テリアモン」/「ロップモン」か緑のテイマーが登場したとき、相手のデジモン1体をレストできる。",
            "【我方回合】［每回合1次］我方「大耳獸」/「黑大耳獸」或綠色馴獸師因效果登場時，對方1隻數碼寶貝可以休息。",
            "【我方的回合】[每回合1次]当我方的“梗犬兽”/“垂耳兔兽”或绿色驯兽师通过效果登场时，可以将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1, // [Once Per Turn]
            condition: Some(EffectCondition::AtTrigger(react_to_play_trigger)),
            run: |ctx| react_to_play(ctx),
        };
        &[
            BOX_0.at(When::WhenPlayedByEffect),
            BOX_0.at(When::WhenTamerPlayed),
        ]
    },
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_suspended_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TERRIER_TARGET: CardDef = CardDef {
        number: "T-TER",
        name: "テリアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTAM",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An option that PLAYS a Terriermon from the controller's trash by effect (drives WhenPlayedByEffect).
    static SUMMONER: CardDef = CardDef {
        number: "T-SUM",
        name: "Summonmon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // Play the controller's first trash Terriermon by effect (free).
                let p = ctx.controller;
                let idx = ctx.game.trash(p).iter().position(|c| {
                    ctx.registry
                        .get(c)
                        .is_some_and(|d| crate::NameRef::test_contains("テリアモン").matches(&d))
                });
                match idx {
                    Some(index) => Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            payment: Payment::WithoutPaying,
                            player: p,
                            zone: Zone::Trash,
                            index,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ])),
                    None => Ok(crate::OutcomeData::Nothing),
                }
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // inherited [All Turns]: while suspended +1000 DP.
    #[test]
    fn inherited_suspended_plus_1000() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT17-043", "T-CAR"], false));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "not suspended → base"
        );
        g.players[0].battle[0].suspended = true;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "suspended → +1000 (inherited)"
        );
    }

    // [Your Turn][OPT]: an effect plays a Terriermon (the controller's) → may suspend 1 opp Digimon.
    #[test]
    fn effect_play_terriermon_suspends_opp() {
        let reg = Registry::new(vec![&CARD, &TERRIER_TARGET, &FOE, &SUMMONER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // The live BT17-043 (its reactor box) on the field + the Terriermon in trash to play by effect.
        g.players[0].battle.push(inst(1, &["BT17-043"], false));
        g.players[0].trash = vec!["T-TER".into()];
        g.players[0].hand = vec!["T-SUM".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("foe")
                .suspended,
            "the opponent's Digimon was suspended"
        );
    }

    static TAMER_SUMMONER: CardDef = CardDef {
        number: "T-TAMER-SUMMONER",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::Hand,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Only effect plays satisfy the Tamer half.
    #[test]
    fn green_tamer_only_triggers_when_played_by_effect() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER, &FOE, &TAMER_SUMMONER]);
        for by_effect in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &[CARD.number], false));
            g.players[0].hand = if by_effect {
                vec![TAMER_SUMMONER.number.into(), GREEN_TAMER.number.into()]
            } else {
                vec![GREEN_TAMER.number.into()]
            };
            g.players[1].battle.push(inst(10, &[FOE.number], false));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            for _ in 0..20 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let answer = match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                    DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![10]),
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
                let saved = serde_json::to_string(&e.snapshot()).unwrap();
                e = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
                r = e.answer_choice(answer);
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(e.committed().players[1].battle[0].suspended, by_effect);
        }
    }

    // An aura that makes every friendly card ALSO green on the board (§2-2, the Q1728
    // "gained colour" — a current fact the print cannot see).
    static GREEN_AURA: CardDef = CardDef {
        number: "T-AURA-G",
        name: "Green Aura",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Green)]),
        }],
        ..CardDef::EMPTY
    };

    // Regression: "green Tamers" is judged by the played Tamer's CURRENT colour. A
    // printed-red Tamer the board makes green IS a green Tamer — the suspend is offered. (The
    // printed read answered "red" and stayed silent.)
    #[test]
    fn a_tamer_that_is_green_only_by_board_effect_offers_suspend() {
        static RED_TAMER: CardDef = CardDef {
            number: "T-RTAM",
            name: "Redtamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &FOE, &GREEN_AURA, &TAMER_SUMMONER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-043"], false));
        g.players[0].battle.push(inst(2, &["T-AURA-G"], false));
        g.players[0].hand = vec![TAMER_SUMMONER.number.into(), "T-RTAM".into()]; // printed RED
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))],
        );
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("foe")
                .suspended,
            "the played Tamer is green NOW ⇒ the suspend was offered and taken"
        );
    }
}
