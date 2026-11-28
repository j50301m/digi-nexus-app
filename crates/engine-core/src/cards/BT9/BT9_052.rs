//! BT9-052 Okuwamon (X Antibody)（オオクワモンX抗体） — Green Digimon, Lv.5, DP 8000, play cost 8, Ultimate,
//! [Insectoid]/[X Antibody], Virus.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Okuwamon]
//!         [When Digivolving] If [Okuwamon] or [X Antibody] is in this Digimon's digivolution cards,
//!         suspend 1 of your opponent's Digimon. Then, if this Digimon is attacking, you may switch
//!         the target of attack to 1 of your opponent's suspended Digimon.
//!         [Your Turn] When this Digimon would digivolve into a Digimon with [Insectoid] in its
//!         traits, reduce the digivolution cost by 1.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1850, §11-2-7-2/3.

use crate::card_query::catalog::bt9_052 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_052::SUSPEND_PROMPT;

use crate::decision::prompt::catalog::bt9_052::SWITCH_PICK;

/// "[Okuwamon] or [X Antibody] in this Digimon's digivolution cards" — a NAME check (Q1850 sibling)
/// over the under-cards (every stack position below the top).
fn has_named_under_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            query::NAME_EXACT_OKUWAMON.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if has_named_under_card(ctx, me.clone())
        && let Some(iid) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().suspended(false),
            false,
            &SUSPEND_PROMPT,
        )?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            move |ctx, _| retarget_after_suspend(ctx, me),
        ));
    }
    retarget_after_suspend(ctx, me)
}

fn retarget_after_suspend(ctx: &Ctx, me: Iid) -> RunResult {
    if !ctx
        .game
        .current_attack()
        .as_ref()
        .is_some_and(|attack| attack.attacker == me)
    {
        return Ok(Outcome::Nothing);
    }
    let pool = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
    if !pool.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(pool, 0, 1, &SWITCH_PICK)?
            .first()
            .cloned()
    {
        return Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(iid),
        }]));
    }
    Ok(Outcome::Nothing)
}

/// "into a Digimon card with [Insectoid] in its traits" — the cost-cut predicate over the
/// digivolve-INTO hand card.
fn into_insectoid_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt9_052::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "BT9-052",
    name: "オオクワモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Okuwamon].
        DigivolveReq {
            cost: 0,
            name_exact: Some("オオクワモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID, crate::TypeTrait::X_ANTIBODY],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_insectoid_digimon,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If [Okuwamon] or [X Antibody] is in this Digimon’s digivolution cards, suspend 1 of your opponent’s Digimon. Then, if this Digimon is attacking, you may switch the target of attack to 1 of your opponent’s suspended Digimon.",
            "【進化時】このデジモンの進化元に、「オオクワモン」か「X抗体」があるとき、相手のデジモン1体をレストさせる。その後、このデジモンがアタック中なら、アタックの対象をレスト状態の相手のデジモン1体に変更できる。",
            "【進化時】此數碼寶貝的進化元中，有「大古加獸」或「X抗體」時，使對方1隻數碼寶貝休息。之後，若此數碼寶貝在攻擊中，可將攻擊對象變為對方1隻休息狀態的數碼寶貝。",
            "【进化时】当此数码宝贝的进化源中存在“大古加兽”或“X抗体”时，将对方的1只数码宝贝转换为休息状态。此后，若此数码宝贝在攻击中，可以将攻击对象变更为对方1只处于休息状态的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OKU_BASE: CardDef = CardDef {
        number: "T-OKUB",
        name: "オオクワモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An [Insectoid] Lv.6 in hand to exercise the cost cut.
    static INS6: CardDef = CardDef {
        number: "T-INS6",
        name: "Insixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::INSECTOID],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: digivolving the base Okuwamon (an [Okuwamon] under-card) into Okuwamon (X)
    // suspends 1 opponent Digimon. (Not attacking → no switch step.)
    #[test]
    fn when_digivolving_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &OKU_BASE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-OKUB"], false));
        g.players[0].hand = vec!["BT9-052".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // Both digivolve lines match (printed + name_exact) → pick the cheapest line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent's Digimon was suspended"
        );
    }

    // A non-qualifying green Lv.4 base (NOT named [Okuwamon]/[X Antibody]) — digivolving from it
    // leaves no qualifying under-card, so the [When Digivolving] suspend is not offered.
    static PLAIN4: CardDef = CardDef {
        number: "T-PLAIN4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };

    // No qualifying under-card → no suspend (the opponent's Digimon stays unsuspended).
    #[test]
    fn no_suspend_without_qualifying_under_card() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-PLAIN4"], false));
        g.players[0].hand = vec!["BT9-052".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "no qualifying under-card → no suspend"
        );
    }

    // [Your Turn] cost cut: digivolving Okuwamon (X) into an [Insectoid] Lv.6 costs 1 less (printed
    // 4 → 3). Reading the cost via the declarative mod.
    #[test]
    fn digivolve_into_insectoid_costs_one_less() {
        let reg = Registry::new(vec![&CARD, &OKU_BASE, &INS6, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        // Okuwamon (X) on field (over its base), Insixmon (Insectoid Lv.6) in hand.
        g.players[0]
            .battle
            .push(inst(1, &["T-OKUB", "BT9-052"], false));
        g.players[0].hand = vec!["T-INS6".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Bool(false));
        }
        let after = e.committed().memory;
        assert_eq!(
            before - after,
            3,
            "printed 4 reduced to 3 by the [Your Turn] cut"
        );
    }

    // Synthetic attacking source invokes real digivolution; the original attack stays in flight.
    #[test]
    fn independent_retarget_reads_actual_rest_during_digivolution() {
        static ATTACK_DV: CardDef = CardDef {
            number: "T-ATTACK-DV",
            name: "Plain Attacker",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::EffectDigivolveFromHand {
                                target: ctx.self_iid.clone().unwrap(),
                                hand_index: 0,
                                payment: Payment::WithoutPaying,
                                controller: 0,
                                requirements: RequirementMode::test_ignore_all(),
                                lines: LineScope::PrintedRequirements,
                                line_cost_cap: None,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACK_DV, &FOE]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &[ATTACK_DV.number], false));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![FOE.number.into(); 2];
        g.players[1].battle.push(inst(11, &[FOE.number], true));
        g.players[1].security = vec![FOE.number.into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_switch = false;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap().clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if d.prompt.label.as_ref() == Some(&SWITCH_PICK) {
                        saw_switch = true;
                        assert_eq!(options, vec![11]);
                        e.answer_choice(Answer::Iids(vec![11]))
                    } else {
                        assert!(options.contains(&10));
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_switch, "independent retarget must still be offered");
        assert_eq!(e.committed().players[1].security.len(), 2);
        assert!(e.committed().players[1].battle.iter().all(|i| i.iid != 11));
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some(CARD.number)
        );
    }
}
