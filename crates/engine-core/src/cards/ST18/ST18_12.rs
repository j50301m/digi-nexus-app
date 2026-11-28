//! ST18-12 Zephagamon（ゼファーガモン） — Green Digimon, Lv.6, DP 11000, play cost 11, Mega,
//! [Magic Knight][Vortex Warriors][LIBERATOR], Data.
//! Digivolve: Green Lv.5: Cost 3.
//! Effect: ＜Vortex＞ (At the end of your turn, this Digimon may attack an opponent's Digimon. With
//!         this effect, it can attack the turn it was played.)
//!         [When Digivolving] Suspend 1 Digimon. Then, unsuspend 1 Digimon.
//!         [All Turns] [Once Per Turn] When any Digimon unsuspend, for the turn, this Digimon isn't
//!         affected by the effects of your opponent's Digimon and gets +3000 DP.
//!         (Rule) Trait: Has [Bird Dragon] Type.
//! Inherited: (none)
//! Security: (none)
//!
//! - properties: ＜Vortex＞ (§16-33, V1).
//!
//! - effect[0] `[When Digivolving]`: suspend 1 Digimon (any), then unsuspend 1 Digimon (any) — each
//!   mandatory.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st18_12::SUSPEND_PROMPT;
use crate::decision::prompt::catalog::st18_12::UNSUSPEND_PROMPT;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::any_digimon(), false, &SUSPEND_PROMPT)? {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| unsuspend_after_suspend(ctx),
        ));
    }
    unsuspend_after_suspend(ctx)
}

fn unsuspend_after_suspend(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, unsuspend 1 Digimon."
    if let Some(u) = ctx.pick_digimon_prompt(Filter::any_digimon(), false, &UNSUSPEND_PROMPT)? {
        ops.push(Op::Unsuspend { iid: u });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn on_any_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "for the turn, this Digimon isn't affected by opponent Digimon effects and gets +3000 DP."
    Ok(Outcome::Sequence(vec![
        Op::GrantImmunity {
            targets: vec![me.clone()],
            immunity: Immunity::OpponentDigimonEffects,
            duration: Duration::ThisTurn,
        },
        Op::ModifyDp {
            iid: me,
            delta: 3000,
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "ST18-12",
    name: "ゼファーガモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::MAGIC_KNIGHT,
        crate::TypeTrait::VORTEX_WARRIORS,
        crate::TypeTrait::LIBERATOR,
    ],
    rule_traits: &["鳥竜型"],
    properties: &[Property::Vortex],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Suspend 1 Digimon. Then, unsuspend 1 Digimon.",
                "【進化時】デジモン1体をレストさせる。その後、デジモン1体をアクティブにする。",
                "【進化時】使1隻數碼寶貝休息。之後，將1隻數碼寶貝置為活動狀態。",
                "【进化时】将1只数码宝贝转换为休息状态。此后，将1只数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any Digimon unsuspend, for the turn, this Digimon isn't affected by the effects of your opponent's Digimon and gets +3000 DP.",
                "【お互いのターン】[ターンに1回]デジモンがアクティブになったとき、ターン終了まで、このデジモンは相手のデジモンの効果を受けず、DP+3000。",
                "【雙方回合】［每回合1次］此數碼寶貝為活動狀態時，在回合結束前，此數碼寶貝不受對方數碼寶貝的效果影響、DP值+3000。",
                "【双方的回合】[每回合1次]当数码宝贝转换为活跃状态时，直到回合结束为止，此数码宝贝不受到对方数码宝贝的效果影响，DP+3000。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_any_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A minimal test card whose [Main] effect unsuspends a chosen Digimon (an `Op::Unsuspend`).
    static UNSUSPENDER: CardDef = CardDef {
        number: "T-UNS",
        name: "Unsmon",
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
                    let t = ctx.pick_digimon(crate::FilterData::any_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Unsuspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "フィルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Green Lv.5 base to digivolve Zephagamon from.
    static G5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Box coverage: effect[0] `[When Digivolving]` — suspend 1 Digimon, then unsuspend 1
    // Digimon (each mandatory, either side).
    #[test]
    fn when_digivolving_suspends_then_unsuspends() {
        let reg = Registry::new(vec![&CARD, &G5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10; // digivolve cost 3 → 7
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-G5"], false)); // the digivolve target
        g.players[0].battle.push(inst(2, &["T-FIL"], true)); // already suspended → the unsuspend target
        g.players[0].hand = vec!["ST18-12".into()];
        g.players[0].deck = vec!["T-G5".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            crate::legal_actions(e.game(), &reg)
                .expect("board query settles")
                .contains(&action)
        );
        assert_eq!(e.act(action), StepResult::AwaitDecision);
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the suspend half landed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the unsuspend half landed"
        );
    }

    // An `Op::Unsuspend` (Unsmon's [Main]) unsuspends a Digimon → Zephagamon's WhenUnsuspended
    // reactor grants itself +3000 DP and opponent-effect immunity for the turn.
    #[test]
    fn op_unsuspend_triggers_self_buff() {
        let reg = Registry::new(vec![&CARD, &UNSUSPENDER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![
            inst(1, &["ST18-12"], false), // Zephagamon (the reactor)
            inst(2, &["T-FIL"], true),    // a suspended Digimon to unsuspend
            inst(3, &["T-UNS"], false),   // Unsmon
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        while r == StepResult::AwaitDecision {
            // Unsmon's "unsuspend any" → unsuspend the suspended filler (iid 2).
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000 + 3000,
            "Zephagamon should gain +3000 DP when any Digimon unsuspends"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
        );
    }

    // The turn-start unsuspend phase (V4 routes it through the same choke) also triggers the reactor.
    #[test]
    fn turn_start_unsuspend_triggers_self_buff() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn; passing hands over to p0, whose unsuspend phase runs
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST18-12"], true)]; // suspended → unsuspends at p0's turn start
        g.players[0].security = vec!["T-FIL".into()];
        g.players[1].battle = vec![inst(2, &["T-FIL"], false)];
        g.players[1].security = vec!["T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // end p1's turn → p0's unsuspend phase
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false)); // decline any breeding/other prompt
        }
        let c = e.committed();
        assert_eq!(c.turn, 0, "it is now p0's turn");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000 + 3000,
            "unsuspending at the start of its turn triggers the +3000 reactor"
        );
    }
}
