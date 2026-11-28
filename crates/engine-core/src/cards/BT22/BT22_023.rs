//! BT22-023 AeroVeedramon（エアロブイドラモン） — Digimon / Blue / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Holy Dragon]·[CS].
//! Digivolve: Blue Lv.4: Cost 3.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait: Cost 3
//!   [On Play] [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to the bottom
//!     of the deck.
//!   [End of Your Turn] [Once Per Turn] 1 of your blue Digimon or Tamers may unsuspend.
//! [Inherited] [All Turns] [Once Per Turn] When this Digimon with [Veedramon] in its name suspends, if
//!   you have a blue Tamer, this Digimon may unsuspend.
//! [Security] (none)
//! Q&A: (no official Q&A)
//!

use crate::card_query::catalog::bt22_023 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_023::RETURN_PICK;
use crate::decision::prompt::catalog::bt22_023::SELF_UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt22_023::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt22_023::UNSUSPEND_PICK;

/// Return 1 opponent Lv.4-or-lower Digimon to the deck bottom (mandatory when a target exists).
fn return_low_opp(ctx: &Ctx) -> RunResult {
    let Some(t) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &RETURN_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: t,
        top: false,
    }]))
}

/// Blue Digimon or Tamers; §1-3-3 permits an already-active target.
fn blue_iids(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| (d.is_digimon() || d.is_tamer()) && d.has_color(Color::Blue))
        })
        .map(|i| i.iid())
        .collect()
}

fn end_of_turn_unsuspend(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let cands = blue_iids(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&UNSUSPEND_GATE, |ctx| {
        let Some(t) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &UNSUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: t }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn has_blue_tamer(ctx: &Ctx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.is_tamer() && d.has_color(Color::Blue)
    })
}

fn inherited_on_suspend(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| m.iid == me) {
        return Ok(Outcome::Nothing); // "this Digimon suspends" (self)
    }
    // "this Digimon with [Veedramon] in its name" — gate on the carrier's top.
    if !top_card_def(ctx.game, ctx.registry, &me)
        .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_1))
    {
        return Ok(Outcome::Nothing);
    }
    if !has_blue_tamer(ctx) {
        return Ok(Outcome::Nothing); // "if you have a blue Tamer"
    }
    if !ctx.activation_gate(&SELF_UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-023",
    name: "エアロブイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_DRAGON, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to the bottom of the deck.",
                "【登場時】【進化時】Lv.4以下の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【進化時】將對方1隻Lv.4以下的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】将对方1只等级不高于Lv.4的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your blue Digimon or Tamers may unsuspend.",
                "【自分のターン終了時】[ターンに1回]青の自分のデジモン/テイマー1体をアクティブにできる。",
                "【我方回合結束時】［每回合1次］我方1隻藍色數碼寶貝/馴獸師可置為活動狀態。",
                "【我方的回合结束时】[每回合1次]可以将我方的1只蓝色数码宝贝/驯兽师转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with [Veedramon] in its name suspends, if you have a blue Tamer, this Digimon may unsuspend.",
                "【お互いのターン】[ターンに1回]名称に「ブイドラモン」を含むこのデジモンがレストしたとき、青の自分のテイマーがいるなら、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］名稱包含「V龍獸」的此數碼寶貝休息時，若場上存在我方藍色馴獸師，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当名称中包含“V龙兽”的此数码宝贝转换为休息状态时，若我方的场上存在蓝色驯兽师，则可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_low_opp(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_low_opp(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_unsuspend(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: return a Lv.4 opponent Digimon to the deck bottom; a Lv.6 is not a legal target.
    #[test]
    fn on_play_returns_low_level_only() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        // Enough memory to hard-play AeroVeedramon (cost 7) WITHOUT flipping the turn — a flip would
        // start p1's turn and p1's draw phase would draw the just-returned card out of the deck.
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT22-023".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        g.players[1].battle.push(inst(11, &["T-O6"]));
        // A pre-existing top-of-deck card (deck top = last index) so "returned to the BOTTOM"
        // (index 0) is distinguishable from the top.
        g.players[1].deck = vec!["T-O6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only Lv.4-or-lower is targetable"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.4 returned to deck"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-O4"),
            "returned to the BOTTOM (index 0)"
        );
        assert_eq!(
            c.players[1].deck.last().map(|card| card.as_str()),
            Some("T-O6"),
            "the pre-existing top card is untouched"
        );
    }

    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): digivolving into AeroVeedramon also returns a Lv.4-or-
    // lower opponent Digimon to the deck bottom (same body as [On Play]).
    #[test]
    fn when_digivolving_returns_low_level_only() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &OPP4, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4"])); // Lv.4 [CS] digivolve source
        g.players[0].hand = vec!["BT22-023".into()];
        g.players[0].deck = vec!["T-B4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-O4"]));
        g.players[1].battle.push(inst(11, &["T-O6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Blue") && labels[1].en.contains("CS"))
        );
        r = e.answer_choice(Answer::Number(0));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10) && !options.contains(&11));
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    }

    // A [Veedramon]-named blue top card so the inherited box is active while BT22-023 is buried.
    static VEE_TOP: CardDef = CardDef {
        number: "T-VTOP",
        name: "アルフォースブイドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTAM",
        name: "BlueTamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static WEAK_FOE: CardDef = CardDef {
        number: "T-WF",
        name: "Weakfoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Inherited [All Turns][Once Per Turn] (effect index 3): when the [Veedramon]-named carrier
    // suspends and the controller has a blue Tamer, it may unsuspend.
    #[test]
    fn inherited_on_suspend_may_unsuspend() {
        let reg = Registry::new(vec![&CARD, &VEE_TOP, &BLUE_TAMER, &WEAK_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["BT22-023", "T-VTOP"])); // buried under the [Veedramon]-named top (11000)
        g.players[0].battle.push(inst(2, &["T-BTAM"])); // blue Tamer
        // A weak (1000 DP) security card — the attacker (11000 DP) wins the security battle and
        // survives, so its own suspend (from declaring the attack) is observable afterward.
        g.players[1].security = vec!["T-WF".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true)], // self-unsuspend gate
            |_| {},
        );
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(
            host.is_some_and(|i| !i.suspended),
            "the carrier unsuspended itself after attacking"
        );
    }

    // [End of Your Turn]: an unsuspend of a suspended blue Digimon (driven via a real attack that
    // suspends the attacker, then the turn ending). Setup: AeroVeedramon attacks (suspends), the turn
    // is ended, and the [End of Your Turn] box offers to unsuspend it.
    #[test]
    fn end_of_turn_unsuspends_blue() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // A suspended AeroVeedramon (a blue Digimon) on the field, controller's turn.
        let mut me = inst(1, &["BT22-023"]);
        me.suspended = true;
        g.players[0].battle.push(me);
        let mut e = Engine::new(g, &reg);
        // Pass to reach the end of the turn — the [End of Your Turn] box fires; accept + pick iid 1.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.suspended)
                .unwrap_or(true),
            "[End of Your Turn] unsuspended the blue Digimon"
        );
    }

    // Regression (the inherited gate): "if you have a blue Tamer" is the Tamer's CURRENT
    // colour. A printed-red Tamer an effect made blue (§2-2 gained colour, Q1728) IS a blue Tamer
    // — the self-unsuspend is offered. (The printed read answered "red" and stayed silent.)
    #[test]
    fn inherited_unsuspends_with_a_tamer_that_is_blue_only_by_effect() {
        static RED_TAMER: CardDef = CardDef {
            number: "T-RTAM",
            name: "RedTamermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VEE_TOP, &RED_TAMER, &WEAK_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["BT22-023", "T-VTOP"]));
        let mut tamer = inst(2, &["T-RTAM"]); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].security = vec!["T-WF".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true)],
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the Tamer is blue NOW ⇒ the carrier unsuspended itself after attacking"
        );
    }

    // Regression (the end-of-turn pool): "your blue Digimon or Tamers" is the card's
    // CURRENT colour. A suspended printed-red Digimon an effect made blue IS a candidate and is
    // unsuspended. (The printed read answered "red": no candidate, no gate.)
    #[test]
    fn end_of_turn_unsuspends_a_digimon_that_is_blue_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &WEAK_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-023"])); // the box's source, unsuspended
        let mut mine = inst(2, &["T-WF"]); // printed RED, suspended
        mine.suspended = true;
        mine.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(mine);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the Digimon is blue NOW ⇒ offered ⇒ unsuspended at end of turn"
        );
    }

    use crate::state_selection_test_support::{input as state_input, instance as state_instance};

    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_end_of_turn_keeps_active_printed_recipients_and_decline()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for (rested, accept) in [(false, true), (true, true), (true, false)] {
            // Trusted snapshot: the selected recipient satisfies this card's printed color, role and trait.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![
                state_instance(1, &[CARD.number], false),
                state_instance(2, &["BT1-086"], rested),
                state_instance(3, &["BT1-036"], true),
                state_instance(4, &["ST1-03"], true),
            ];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(&mut engine, &registry, Ok(Action::Pass)),
                StepResult::AwaitDecision
            );
            let d = engine.decision().ok_or("end-of-turn selection")?;
            let DecisionKind::ChooseDigimon {
                options, min, max, ..
            } = d.kind.selection_kind()
            else {
                return Err("own optional selection".into());
            };
            assert_eq!(options, &vec![1, 2, 3]);
            assert_eq!((*min, *max), (1, 1));
            assert_eq!(
                state_selection_answer(
                    &mut engine,
                    &registry,
                    if accept {
                        Answer::Iids(vec![2])
                    } else {
                        Answer::Optional(None)
                    }
                )?,
                StepResult::Idle
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .map(|i| i.suspended),
                Some(rested && !accept)
            );
            for iid in [3, 4] {
                assert_eq!(
                    engine.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == iid)
                        .map(|i| i.suspended),
                    Some(true)
                );
            }
            let step = engine.completed_steps().first().ok_or("completed pass")?;
            assert_eq!(step.events.iter().filter(|event| matches!(event, ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some(CARD.number))).count(), usize::from(accept));
            assert_eq!(step.events.iter().filter(|event| matches!(event, ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(2))).count(), usize::from(rested && accept));
        }
        Ok(())
    }
}
