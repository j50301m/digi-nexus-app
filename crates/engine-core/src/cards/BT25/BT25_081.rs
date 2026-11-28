//! BT25-081 Fangmon（ファングモン） — Digimon / Purple / Lv.4 / DP 5000 / play 5 / Champion / Data /
//!   [Dark Animal]/[BEATBREAK].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] Suspend 1 non-purple Tamer.
//!   [All Turns] [Once Per Turn] When any of your opponent's Tamers suspend, gain 1 memory.
//! [Inherited]
//!   ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)
//! (ja) 【登場時】【進化時】紫以外のテイマー1体をレストさせる。【お互いのターン】[ターン1回]
//!   相手のテイマーがレストしたとき、メモリー+1。
//! Q&A: Q6386 — the suspend is MANDATORY (no "may").

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_081::SUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: suspend 1 non-purple Tamer (either side, mandatory).
fn suspend_non_purple_tamer(ctx: &Ctx) -> RunResult {
    let mut cands: Vec<Iid> = Vec::new();
    for __seat in 0..2usize {
        for i in ctx.game.battle(__seat) {
            if i.suspended() {
                continue; // §1-3-3: only an unsuspended card can be suspended
            }
            let is_tamer =
                top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer());
            if !is_tamer {
                continue;
            }
            // "non-purple" — the LIVE effective colours, never the printed CardDef.
            if ctx
                .game
                .effective_colors(ctx.registry, &i.iid())
                .contains(&Color::Purple)
            {
                continue;
            }
            cands.push(i.iid());
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Q6386: mandatory.
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
            .first()
        {
            Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid: iid.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[All Turns][OPT]`: when any of your OPPONENT's Tamers suspend, gain 1 memory (mandatory).
fn opponent_tamer_suspended_gain(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.is_tamer)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-081",
    name: "ファングモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL, crate::TypeTrait::BEATBREAK],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your opponent's Tamers suspend, gain 1 memory.",
                "【お互いのターン】[ターン1回]相手のテイマーがレストしたとき、メモリー+1。",
                "【雙方回合】［每回合1次］對方馴獸師休息時，記憶體+1。",
                "【双方的回合】[每回合1次]当对方的驯兽师转换为休息状态时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 1 non-purple Tamer.",
                "【登場時】【進化時】紫以外のテイマー1体をレストさせる。",
                "【登場時】【進化時】使1隻紫色以外的馴獸師休息。",
                "【登场时】【进化时】将1张紫色以外的驯兽师转换为休息状态。",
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
                run: |ctx| suspend_non_purple_tamer(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_non_purple_tamer(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opponent_tamer_suspended_gain(ctx),
            },
        ),
    ],
    // [Inherited] ＜Retaliation＞ — a role-scoped keyword grant on the carrier.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED_TAMER: CardDef = CardDef {
        number: "T-RTAMER",
        name: "Red Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static PURPLE_TAMER: CardDef = CardDef {
        number: "T-PTAMER",
        name: "Purple Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &RED_TAMER, &PURPLE_TAMER, &PLAIN])
    }

    // [On Play]: only NON-purple Tamers are offered; suspending an OPPONENT Tamer then fires the
    // [All Turns] box → +1 memory.
    #[test]
    fn on_play_suspends_opp_tamer_and_gains_memory() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-081".into()];
        g.players[0].battle.push(inst(1, &["T-PTAMER"])); // own PURPLE Tamer — never offered
        g.players[1].battle.push(inst(20, &["T-RTAMER"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![20],
                        "only the non-purple opp Tamer is offered"
                    );
                    e.answer_choice(Answer::Iids(vec![20]))
                }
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
                .find(|i| i.iid == 20)
                .is_some_and(|i| i.suspended),
            "the opp Tamer was suspended (mandatory, Q6386)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the purple Tamer was never a candidate"
        );
        // memory: 6 − 5 (play) + 1 (the [All Turns] box fired off the own suspend) = 2.
        assert_eq!(
            c.memory, 2,
            "gained 1 memory from the opponent-Tamer suspend"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Fangmon also suspends a non-purple
    // Tamer.
    #[test]
    fn when_digivolving_suspends_opp_tamer() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PLAIN"])); // digivolve source (Purple Lv.3)
        g.players[0].hand = vec!["BT25-081".into()];
        g.players[1].battle.push(inst(20, &["T-RTAMER"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![20])],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .is_some_and(|i| i.suspended),
            "the opp Tamer was suspended (mandatory, Q6386)"
        );
    }

    // Suspending your OWN non-purple Tamer is legal (JA has no owner word) but gains nothing.
    #[test]
    fn suspending_own_tamer_gains_no_memory() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-081".into()];
        g.players[0].battle.push(inst(1, &["T-RTAMER"])); // own RED Tamer — the only candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![1], "the OWN non-purple Tamer is a candidate");
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "own Tamer suspended"
        );
        assert_eq!(
            c.memory, 1,
            "6 − 5 play cost, no gain (owner == controller)"
        );
    }

    // No Tamer at all (or only suspended ones): the box resolves silently.
    #[test]
    fn no_candidate_is_a_silent_no_op() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-081".into()];
        let mut suspended_tamer = inst(20, &["T-RTAMER"]);
        suspended_tamer.suspended = true; // §1-3-3: already suspended — not a candidate
        g.players[1].battle.push(suspended_tamer);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no pick offered");
        assert_eq!(e.committed().memory, 1, "just the play cost");
    }

    // [Inherited] ＜Retaliation＞ while buried.
    #[test]
    fn inherited_retaliation_while_buried() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-081", "T-PLAIN"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "[Inherited] ＜Retaliation＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
