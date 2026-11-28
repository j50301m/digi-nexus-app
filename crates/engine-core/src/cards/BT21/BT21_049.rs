//! BT21-049 Woodmon（ウッドモン） — Digimon / Green / Lv.4 / DP 5000 / play 5 / Champion / Virus / [Vegetation]·[WG].
//! Digivolve: Green Lv.3: Cost 2.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[WG] trait: Cost 2
//!   [On Play] [When Digivolving] You may suspend 1 Digimon.
//!   [All Turns] [Once Per Turn] When any of your opponent's Digimon are played, if this Digimon is
//!     suspended, suspend 1 of your opponent's Digimon.
//! [Inherited] ＜Piercing＞
//! [Security] (none)
//! Q&A: Q4554 — the [On Play][When Digivolving] may suspend EITHER side's Digimon.
//!      Q4553 — the [All Turns] box can react when this Digimon switches from unsuspended to suspended.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_049::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt21_049::SUSPEND_OPP_PICK;
use crate::decision::prompt::catalog::bt21_049::SUSPEND_PICK;

fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(Filter::any_digimon().suspended(false));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn on_opponent_digimon_played(ctx: &Ctx) -> RunResult {
    if !ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        // "an OPPONENT's Digimon is played" (AnyPlayed is already Digimon-gated).
        if player == ctx.controller {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    // "if this Digimon is suspended" — require the carrier to be on the field AND suspended.
    let suspended = ctx
        .self_iid
        .clone()
        .and_then(|me| ctx.game.instance(&me))
        .is_some_and(|i| i.suspended());
    if !suspended {
        return Ok(Outcome::Nothing);
    }
    // "suspend 1 of your opponent's Digimon" — mandatory pick of an UNsuspended opponent Digimon.
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &SUSPEND_OPP_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Suspend { iid }])),
        None => Ok(Outcome::Nothing),
    }
}
pub static CARD: CardDef = CardDef {
    number: "BT21-049",
    name: "ウッドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[WG] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["WG"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::WG],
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
                "[On Play] [When Digivolving] You may suspend 1 Digimon.",
                "【登場時】【進化時】デジモン1体をレストできる。",
                "【登場時】【進化時】1隻數碼寶貝可以休息。",
                "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your opponent's Digimon are played, if this Digimon is suspended, suspend 1 of your opponent's Digimon.",
                "【お互いのターン】[ターンに1回]相手のデジモンが登場したとき、このデジモンがレスト状態なら、相手のデジモン1体をレストさせる。",
                "【雙方回合】［每回合1次］對方的數碼寶貝登場時，若此數碼寶貝為休息狀態，使對方1隻數碼寶貝休息。",
                "【双方的回合】[每回合1次]当对方的数码宝贝登场时，若此数码宝贝处于休息状态，则将对方的1只数码宝贝转换为休息状态。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| on_opponent_digimon_played(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "WGmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: you may suspend 1 Digimon (either side, Q4554).
    #[test]
    fn on_play_may_suspend_a_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-049".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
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
            "the opponent Digimon was suspended on play"
        );
    }

    // [When Digivolving]: you may suspend 1 Digimon (separate effect slot from [On Play]'s identical
    // body).
    #[test]
    fn when_digivolving_may_suspend_a_digimon() {
        let reg = Registry::new(vec![&CARD, &SRC3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"], false));
        g.players[0].hand = vec!["BT21-049".into()];
        g.players[0].deck = vec!["T-S3".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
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
            if labels.len() == 2 && labels[0].en.contains("Green") && labels[1].en.contains("WG"))
        );
        r = e.answer_choice(Answer::Number(0));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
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
            "the opponent Digimon was suspended on digivolve"
        );
    }

    // [All Turns]: on opp's turn, when the opponent plays a Digimon AND this (suspended) Woodmon is on
    // the field → suspend 1 of the opponent's Digimon.
    #[test]
    fn opp_play_while_suspended_suspends_an_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC3, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        // p0's Woodmon, SUSPENDED.
        g.players[0].battle.push(inst(1, &["BT21-049"], true));
        // p1 plays a Digimon from hand; an existing p1 Digimon (iid 11) is the suspend target.
        g.players[1].hand = vec!["T-OPP".into()];
        g.players[1].battle.push(inst(11, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended),
            "an opponent Digimon was suspended (Woodmon was suspended when they played a Digimon)"
        );
    }

    // If Woodmon is UNsuspended, the [All Turns] box does nothing.
    #[test]
    fn opp_play_while_unsuspended_does_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-049"], false)); // NOT suspended
        g.players[1].hand = vec!["T-OPP".into()];
        g.players[1].battle.push(inst(11, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.suspended),
            "unsuspended Woodmon → no reactive suspend"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
