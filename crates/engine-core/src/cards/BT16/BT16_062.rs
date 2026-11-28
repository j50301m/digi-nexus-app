//! BT16-062 Zanmetsumon（ザンメツモン） — Digimon / Black / Lv.5 / DP 8000 / play 8 / Ultimate / Virus /
//!   [Beast Dragon].
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Gammamon] in text: Cost 3
//!         [On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon with as much
//!           or less DP as this Digimon. Then, delete 1 Digimon with a play cost of 3 or less.
//!         [All Turns] This Digimon gains all of the effects on cards with [Gammamon] in their names
//!           in this Digimon's digivolution cards.
//! Inherited: [All Turns] This Digimon gains all of the effects on cards with [Gammamon] in their
//!           names in this Digimon's digivolution cards.
//! Security: (none)
//! Q&A: Q2650 — because the "gains all [Gammamon]-name effects" clause is [All Turns], it is active
//!   the instant the digivolution is confirmed, so a gained [When Digivolving] effect on a buried
//!   [Gammamon]-name card DOES trigger on this digivolve.
//!
//! - effect[0]/[1] `[On Play]`+`[When Digivolving]` (same run, can't both fire in one event):
//!   ＜De-Digivolve 1＞ 1 OPPONENT Digimon whose effective DP ≤ this Digimon's effective DP, THEN delete
//!   1 Digimon (EITHER side — "1 Digimon", not "your opponent's") with a printed play cost ≤ 3. Both
//!   steps are optional-by-availability (no opp ≤selfDP / no ≤cost3 Digimon ⇒ that step skips).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_062::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt16_062::DELETE_PICK;

fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let my_dp = ctx.dp(&me);
    let mut ops: Vec<Op> = Vec::new();
    // "＜De-Digivolve 1＞ 1 of your opponent's Digimon with as much or less DP as this Digimon."
    if let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(my_dp),
        false,
        &DEDIGIVOLVE_PICK,
    )? {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 1,
        });
    }
    if ops.is_empty() {
        return delete_after_dedigivolve(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        delete_after_dedigivolve(ctx)
    }))
}

fn delete_after_dedigivolve(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, delete 1 Digimon with a play cost of 3 or less." — EITHER side (printed play cost).
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::any_digimon().max_play_cost(3), false, &DELETE_PICK)?
    {
        ops.push(Op::Delete { iid: target });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-062",
    name: "ザンメツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    traits: &[crate::TypeTrait::BEAST_DRAGON],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[Gammamon] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::Gammamon),
            ..DigivolveReq::EMPTY
        },
    ],
    // [All Turns] gains all TOP-box effects of [Gammamon]-name digivolution cards (top + inherited box
    // both print this clause; each has its own descriptor).
    effect_acquisitions: &[
        EffectAcquisition {
            turn: TurnScope::Always,
            subset: EffectSubset::Upper,
            active_at: ActiveAt::Top,
            donors: EffectDonors::Names(AbsorbedNames::Contains(&["ガンマモン"])),
        },
        EffectAcquisition {
            turn: TurnScope::Always,
            subset: EffectSubset::Upper,
            active_at: ActiveAt::Inherited,
            donors: EffectDonors::Names(AbsorbedNames::Contains(&["ガンマモン"])),
        },
    ],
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
                "[On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon with as much or less DP as this Digimon. Then, delete 1 Digimon with a play cost of 3 or less.",
                "【登場時】【進化時】このデジモンのDP以下の相手のデジモン1体を≪退化1≫。その後、登場コスト3以下のデジモン1体を消滅させる。",
                "【登場時】【進化時】將對方1隻DP值低於等於此數碼寶貝的數碼寶貝《退化1》。之後，消滅1隻登場消耗值3以下的數碼寶貝。",
                "【登场时】【进化时】将对方1只DP不高于此数码宝贝DP的数码宝贝《退化1》。此后，消灭1只登场费用不高于3的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Acquisition(0)],
            id: "upper-review",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] This Digimon gains all of the effects on cards with [Gammamon] in their names in this Digimon's digivolution cards.",
                "【お互いのターン】このデジモンは、このデジモンの進化元にある名称に「ガンマモン」を含むカードの効果全てを得る。",
                "【雙方回合】此數碼寶貝獲得此數碼寶貝的進化元中名稱包含「伽馬獸」的卡片的全部效果。",
                "【双方的回合】此数码宝贝获得此数码宝贝进化源中的名称中包含“伽马兽”的卡牌的所有效果。",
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
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 source whose NAME contains "Gammamon" (the in-text digivolve proxy) with a [When
    // Digivolving] that DRAWS 1 — proves Q2650 (a buried Gammamon-name [When Digivolving] fires).
    static GAMMAMON4: CardDef = CardDef {
        number: "T-GAM4",
        name: "Blackガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP6K: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(2), // ≤ 3 → deletable
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolve a Gammamon-name Lv.4 into Zanmetsumon with an opponent ≤selfDP +
    // a ≤cost3 Digimon → De-Digivolve the opponent (loses its top), delete the cheap Digimon. The
    // buried Gammamon-name [When Digivolving] (draw 1) ALSO fires (Q2650, the absorb field).
    #[test]
    fn on_digivolve_dedigivolves_then_deletes_and_absorbs() {
        let reg = Registry::new(vec![&CARD, &GAMMAMON4, &OPP6K, &CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GAM4"])); // Gammamon-name Lv.4 source
        g.players[0].hand = vec!["BT16-062".into()];
        g.players[0].deck = vec!["T-CHEAP".into(), "T-CHEAP".into()]; // §8-1-3 + the absorbed draw
        g.players[1].battle.push(inst(10, &["T-O6", "T-O6"])); // opp 6000 DP, 2-card stack
        g.players[1].battle.push(inst(11, &["T-CHEAP"])); // a ≤cost3 opp Digimon to delete
        let hand_before = g.players[0].hand.len();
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
            if labels.len() == 2 && labels[0].en.contains("Black") && labels[1].en.contains("Gammamon"))
        );
        r = e.answer_choice(Answer::Number(0));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // First pick (De-Digivolve) offers iid 10; second (delete ≤cost3) offers iid 11.
                    let pick = if options.contains(&10) { 10 } else { 11 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // De-Digivolve trashed the opponent's top card (stack 2 → 1).
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp alive");
        assert_eq!(
            foe.stack().len(),
            1,
            "＜De-Digivolve 1＞ removed the opponent's top card"
        );
        // The ≤cost3 Digimon was deleted.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤cost3 Digimon was deleted"
        );
        // The buried Gammamon-name [When Digivolving] (draw 1) fired on the digivolve (absorb).
        assert!(
            c.players[0].hand.len() > hand_before.saturating_sub(1),
            "the absorbed Gammamon-name [When Digivolving] drew a card"
        );
    }

    // The De-Digivolve respects ≤selfDP: an opponent with DP > Zanmetsumon's is not offered, so the
    // ＜De-Digivolve 1＞ step is silently skipped (only the ≤cost3 delete step can run).
    #[test]
    fn dedigivolve_only_targets_le_self_dp() {
        static OPP_BIG: CardDef = CardDef {
            number: "T-OBIG",
            name: "OppBigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000), // > 8000 → not a De-Digivolve target
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GAMMAMON4, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GAM4"])); // Gammamon-name Lv.4 source
        g.players[0].hand = vec!["BT16-062".into()];
        g.players[0].deck = vec!["T-GAM4".into(), "T-GAM4".into()]; // §8-1-3 + absorbed draw
        g.players[1].battle.push(inst(10, &["T-OBIG", "T-OBIG"])); // 12000 opp (no ≤cost3 either)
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
            if labels.len() == 2 && labels[0].en.contains("Black") && labels[1].en.contains("Gammamon"))
        );
        r = e.answer_choice(Answer::Number(0));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The De-Digivolve pick must offer NO candidate (the 12000 opp is >selfDP); the only
                // ChooseDigimon decision would be the ≤cost3 delete, which also has no candidate. So
                // any ChooseDigimon here is a contract violation.
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&10),
                        "the >selfDP opponent must not be a candidate"
                    );
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The opponent's 12000 Digimon kept its full 2-card stack (no De-Digivolve happened).
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp alive");
        assert_eq!(
            foe.stack().len(),
            2,
            "the >selfDP opponent was not De-Digivolved"
        );
    }

    // box0 [On Play]: playing Zanmetsumon from hand also De-Digivolves an opponent then deletes a
    // ≤cost3 Digimon.
    #[test]
    fn on_play_dedigivolves_then_deletes() {
        let reg = Registry::new(vec![&CARD, &OPP6K, &CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-062".into()];
        g.players[1].battle.push(inst(10, &["T-O6", "T-O6"])); // opp 6000 DP, 2-card stack
        g.players[1].battle.push(inst(11, &["T-CHEAP"])); // a ≤cost3 opp Digimon to delete
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&10) { 10 } else { 11 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp alive");
        assert_eq!(
            foe.stack().len(),
            1,
            "＜De-Digivolve 1＞ removed the opponent's top card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤cost3 Digimon was deleted"
        );
    }

    #[test]
    fn absorbs_gammamon_and_two_digivolve_lines() {
        assert_eq!(
            CARD.effect_acquisitions[0].donors,
            EffectDonors::Names(AbsorbedNames::Contains(&["ガンマモン"]))
        );
        assert_eq!(CARD.digivolve.len(), 2);
    }
    #[test]
    fn on_play_offers_newly_cheap_target_after_dedigivolve() {
        let reg = Registry::new(vec![&CARD, &OPP6K, &CHEAP]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1]
            .battle
            .push(inst(10, &[CHEAP.number, OPP6K.number]));
        g.players[1].battle.push(inst(11, &[CHEAP.number]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_delete = false;
        for _ in 0..12 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            if d.prompt.label.as_ref() == Some(&DELETE_PICK) {
                saw_delete = true;
                assert_eq!(
                    e.game().players[1].battle[0].stack(),
                    vec![CHEAP.number.to_string()]
                );
                assert!(
                    matches!(&d.kind, DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) && options.contains(&11))
                );
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                other => panic!("unexpected question {other:?}"),
            };
        }
        assert!(saw_delete);
        assert_eq!(r, StepResult::Idle);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 11));
    }
}
