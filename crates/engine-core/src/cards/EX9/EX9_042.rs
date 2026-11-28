//! EX9-042 Toropiamon（トロピアモン） — Green/Purple Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Vegetation/WG,
//!   Virus.
//! Digivolve: Green/Purple Lv.4: Cost 4.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[WG] trait: Cost 3.
//! Effect: [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, 1 of their
//!         Digimon can't unsuspend until their turn ends.
//!         [All Turns] [Once Per Turn] When effects suspend any of your [WG] trait Digimon, this
//!         Digimon may digivolve into a [WG] trait Digimon card in the hand without paying the cost.
//! Inherited: [End of Your Turn] [Once Per Turn] 1 of your Digimon with the [WG] trait may unsuspend.
//! Security: (none)
//!
//! Q&A:
//!   Q4795 — the `[On Play][When Digivolving]` effect MAY apply the "can't unsuspend" lock to a
//!     DIFFERENT Digimon than the one it just suspended (the two picks are independent). So the second
//!     pick is over ALL the opponent's Digimon, not gated on the suspend target.
//!
//! - digivolve: printed Green/Purple Lv.4 line = §4-24 two single-colour OR lines (cost 4); the SDC
//!   "Lv.4 w/[WG] trait: Cost 3" = one trait line (no colour gate).
//!
//! References: §16-26.

use crate::card_query::catalog::ex9_042 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_042::EVO_CARD;
use crate::decision::prompt::catalog::ex9_042::EVO_GATE;
use crate::decision::prompt::catalog::ex9_042::LOCK_PICK;
use crate::decision::prompt::catalog::ex9_042::SUSPEND_PICK;
use crate::decision::prompt::catalog::ex9_042::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::ex9_042::UNSUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: suspend 1 opponent Digimon; then (Q4795: an independent pick) 1
/// of their Digimon can't unsuspend until their turn ends.
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid: target }],
            |ctx, _| lock_opponent(ctx),
        ));
    }
    lock_opponent(ctx)
}

fn lock_opponent(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // Q4795: the lock target is chosen independently over ALL the opponent's Digimon (may differ from
    // the suspend target).
    if let Some(locked) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LOCK_PICK)? {
        ops.push(Op::Restrict {
            iid: locked,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[All Turns][Once Per Turn]` `When::WhenSuspended`: when an EFFECT suspends any of YOUR [WG]
/// Digimon, this Digimon may free-digivolve into a [WG]-trait hand card.
fn on_wg_effect_suspended(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.is_digimon
            && m.by_effect
            && m.facts.matches_trait(&query::PRINTED_1)
    }) {
        return Ok(Outcome::Nothing);
    }
    let mut cards: Vec<usize> = Vec::new();
    for (hand_index, card) in ctx.game.own_hand().iter().enumerate() {
        let ok = ctx.registry.get(card).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon
                && crate::card_query::catalog::ex9_042::PRINTED_1.matches(&d)
        });
        if ok && ctx.blast_digivolve_sources(card).contains(&me) {
            cards.push(hand_index);
        }
    }
    if cards.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EVO_GATE, |ctx| {
        let picked = ctx.pick_from_cards_prompt(
            cards
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect(),
            1,
            1,
            &EVO_CARD,
        )?;
        let Some(into) = picked.first().and_then(|&i| cards.get(i)) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: me,
            hand_index: *into,
            payment: Payment::WithoutPaying,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[End of Your Turn][Once Per Turn]`: 1 of your [WG] Digimon may unsuspend.
fn inherited_end_of_turn_unsuspend(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    // The [WG] condition applies regardless of orientation (§1-3-3).
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| crate::card_query::catalog::ex9_042::PRINTED_1.matches(&d))
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&UNSUSPEND_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &UNSUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-042",
    name: "トロピアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Green/Purple Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[WG] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["WG"],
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
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, 1 of their Digimon can't unsuspend until their turn ends.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。その後、相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。之後，在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your Digimon with the [WG] trait may unsuspend.",
                "【自分のターン終了時】[ターンに1回]特徴に「WG」を持つ自分のデジモン1体をアクティブにできる。",
                "【我方回合結束時】［每回合1次］我方1隻擁有「WG」特徵的數碼寶貝可置為活動狀態。",
                "【我方的回合结束时】[每回合1次]可以将我方1只拥有“WG”特征的数码宝贝转换为活跃状态。",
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
                "[All Turns] [Once Per Turn] When effects suspend any of your [WG] trait Digimon, this Digimon may digivolve into a [WG] trait Digimon card in the hand without paying the cost.",
                "【お互いのターン】[ターンに1回]特徴に「WG」を持つ自分のデジモンが効果でレストしたとき、このデジモンを手札の特徴に「WG」を持つデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】［每回合1次］我方擁有「WG」特徵的數碼寶貝因效果而休息時，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「WG」特徵的數碼寶貝卡。",
                "【双方的回合】[每回合1次]当我方拥有“WG”特征的数码宝贝因效果转换为休息状态时，可以不支付费用将此数码宝贝进化成手牌中拥有“WG”特征的数码宝贝卡牌。",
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
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_wg_effect_suspended(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_end_of_turn_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [WG] Lv.4 base + a delete/suspend WG source.
    static WG4: CardDef = CardDef {
        number: "T-WG4",
        name: "Wg4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    // A [WG] Lv.6 hand card whose line accepts a Lv.5 [WG] top (the free-digivolve target).
    static WG6: CardDef = CardDef {
        number: "T-WG6",
        name: "Wg6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["WG"],
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };

    // Driver for the `When::WhenSuspended` box: an effect-play that suspends the opponent's
    // highest-DP Digimon (deterministic, so the script stays about Toropiamon's own questions).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspendermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let best = ctx
                        .all_digimons(crate::FilterData::opponent_digimon())
                        .into_iter()
                        .max_by_key(|iid| ctx.game.dp(ctx.registry, iid).test_value());
                    Ok(match best {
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

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &OPP, &WG4, &WG6, &SUSPENDER])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].deck = vec!["T-OPP".into(); 4]; // §8-1-3 digivolve draw
        g.players[1].deck = vec!["T-OPP".into(); 4];
        g
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: suspend 1 opponent Digimon, then (Q4795 — an independent pick) lock a DIFFERENT one
    // out of unsuspending.
    #[test]
    fn on_play_suspends_one_locks_another() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9; // play cost 7
        g.players[0].hand = vec!["EX9-042".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut suspended = false;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 30, "pause loop did not converge");
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if !suspended => {
                    suspended = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(d.prompt.label.as_ref(), Some(LOCK_PICK.text()));
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .is_some_and(|i| i.suspended)
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let ten = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still there");
        let eleven = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("still there");
        assert!(ten.suspended, "the suspend target");
        assert!(!eleven.suspended, "the lock target was NOT the suspend one");
        assert!(
            eleven
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
            "Q4795: the lock lands on the independently chosen Digimon"
        );
        assert!(
            !ten.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(_))),
            "the suspend target is not also locked"
        );
        assert_eq!(c.memory, 9 - 7);
    }

    // The same box on the [When Digivolving] side, entered through the SDC [WG] Lv.4 line.
    #[test]
    fn when_digivolving_suspends_and_locks() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(1, &["T-WG4"]));
        g.players[0].hand = vec!["EX9-042".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                // A green Lv.4 [WG] base fits both the colour line (4) and the SDC trait line (3),
                // so the cost question comes before any card-effect question.
                Answer::Number(0),
                Answer::Iids(vec![10]),
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still there");
        assert!(opp.suspended);
        assert!(
            opp.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend)))
        );
        assert_eq!(c.memory, 9 - 3, "the cheaper SDC [WG] line");
    }

    // [All Turns][OPT]: an OPPONENT effect suspends this [WG] Digimon → it may free-digivolve into a
    // [WG] hand card. Runs on the opponent's turn, which is what [All Turns] buys.
    #[test]
    fn wg_effect_suspend_offers_free_digivolve() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1; // the opponent's turn — they play the suspender
        g.memory = -10;
        g.players[0].battle.push(inst(1, &["T-WG4", "EX9-042"]));
        g.players[0].hand = vec!["T-WG6".into()];
        g.players[1].hand = vec!["T-SUSP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 1, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(
            me.stack(),
            ["T-WG4", "EX9-042", "T-WG6"],
            "free-digivolved into the [WG] hand card"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-WG6".to_string()),
            "the card left the hand (what remains is the digivolve draw)"
        );
    }

    // A DECLARATION suspend (attacking) is not "effects suspend" — the box stays asleep, so no gate
    // is raised and the [WG] hand card is untouched.
    #[test]
    fn declaration_suspend_does_not_trigger() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(1, &["T-WG4", "EX9-042"]));
        g.players[0].hand = vec!["T-WG6".into()];
        g.players[1].security = vec![SecCard::down("T-OPP".into()); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert!(me.suspended, "the declaration DID suspend it");
        assert_eq!(me.stack_top().map(String::as_str), Some("EX9-042"));
        assert_eq!(c.players[0].hand, vec!["T-WG6".to_string()]);
    }

    // Inherited [End of Your Turn][OPT]: 1 of your suspended [WG] Digimon may unsuspend.
    #[test]
    fn inherited_unsuspends_wg_digimon() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 0; // Pass hands memory over, opening the end-of-turn window
        let mut carrier = inst(1, &["EX9-042", "T-WG4"]);
        carrier.suspended = true;
        g.players[0].battle.push(carrier);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![1]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the [WG] carrier unsuspended at the end of your turn"
        );
    }

    // An active [WG] carrier remains a legal optional target (§1-3-3).
    #[test]
    fn inherited_offers_an_active_wg() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX9-042", "T-WG4"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![1]))))],
        );
        assert!(e.committed().players[0].battle.iter().all(|i| !i.suspended));
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    fn selection_b_pick(chosen: Option<crate::Iid>) -> Answer {
        Answer::Iids(chosen.into_iter().collect())
    }

    #[test]
    fn selection_b_optional_wg_end_turn_keeps_active_target_and_skip() {
        let plain = &crate::cards::card_st1_03::CARD;
        assert!(CARD.traits.contains(&crate::TypeTrait::WG));
        let registry = Registry::new(vec![&CARD, plain]);
        for chosen in [Some(2), Some(3), None] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[CARD.number, CARD.number], false),
                selection_b_instance(2, &[CARD.number], false),
                selection_b_instance(3, &[CARD.number], true),
                selection_b_instance(4, &[plain.number], true),
            ];
            game.players[1].deck = vec![plain.number.into(); 3];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            selection_b_drive(&mut engine, &registry, Action::Pass, |d, _| {
                if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                    saw = true;
                    selection_b_options(d, &[1, 2, 3]);
                    selection_b_pick(chosen)
                } else {
                    selection_b_default(d)
                }
            });
            assert!(saw);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != Some(3)))
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 4 && i.suspended)
            );
        }
    }
}
