//! EX6-041 Infermon（インフェルモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Unidentified], Unknown.
//! Digivolve: cost 3 from a Lv.4 Black.
//! Effect: [On Play] [When Digivolving] By deleting 1 of your Digimon with [Diaboromon] in its name,
//!         this Digimon may digivolve into [Diaboromon] in the hand without paying the cost.
//! Inherited: [All Turns] [Once Per Turn] When another of your Digimon with [Diaboromon] in its name
//!            is played, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! Security: (none)

use crate::card_query::catalog::ex6_041 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_041::DELETE_PICK;
use crate::decision::prompt::catalog::ex6_041::GATE;
use crate::decision::prompt::catalog::ex6_041::TARGET_PICK;

use crate::decision::prompt::catalog::ex6_041::DEDIGIVOLVE_PICK;

/// Exact-name Diaboromon targets using the same requirement scope as the evolution op.
fn hand_targets(ctx: &Ctx, host: Iid) -> Vec<(usize, CardId)> {
    ctx.effect_digivolve_candidates(
        &host,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex6_041::RESPECT.mode(),
        LineScope::StandardActionRoutes,
        None,
        &|d| d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d),
    )
    .into_iter()
    .filter_map(|index| {
        ctx.game
            .own_hand()
            .get(index)
            .cloned()
            .map(|card| (index, card))
    })
    .collect()
}

/// `[On Play]`/`[When Digivolving]` shared body.
const ON_PLAY_WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(_me) = ctx.self_iid.clone() else {
                return Vec::new();
            };

            // Cost candidates: YOUR Digimon whose effective name contains "Diaboromon" (may be the carrier's
            // own top — the field deletion doesn't touch the HAND digivolve target).
            let delete_cands: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| ctx.matches_name(iid, &query::PRINTED_2))
                .collect();
            // §15-7-5: the offer stands whenever the cost is payable — whether a hand [Diaboromon] the line
            // accepts exists is read after the deletion (the deletion can change what accepts).
            if delete_cands.is_empty() {
                return Vec::new();
            }
            delete_cands
        },
        prompt: &DELETE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        let p = ctx.controller;

        // §15-7-2 / §15-8-3-7: the accepting line AND the hand list are read off the board the
        // cost left behind (the cost may have deleted this very Digimon, changing what accepts).
        if ctx.game.live_top(ctx.registry, &me).is_none() {
            return Ok(Outcome::Nothing);
        }
        let hand_cands = hand_targets(ctx, me.clone());
        if hand_cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts: Vec<CardId> = hand_cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((hand_index, _)) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &TARGET_PICK)?
            .first()
            .and_then(|&j| hand_cands.get(j))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::ex6_041::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    }),
});

/// Inherited `[All Turns][Once Per Turn]` `When::WhenPlayed`: when another of your Digimon with
/// [Diaboromon] in its name is played, ＜De-Digivolve 1＞ 1 opponent Digimon.
fn on_diaboromon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts { iid, player, .. } = play.receipt();
        // "another of YOUR Digimon" — own side, NOT the carrier's own instance.
        if *player != ctx.controller || ctx.self_iid.clone() == Some(iid.clone()) {
            return false;
        }
        // "with [Diaboromon] in its name" — read the played field instance's effective name.
        if !ctx.matches_name(iid, &query::PRINTED_2) {
            return false;
        }
        true
    })
}

fn on_diaboromon_played(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid: t, max: 1 }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-041",
    name: "インフェルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Unknown,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[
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
                "[On Play] [When Digivolving] By deleting 1 of your Digimon with [Diaboromon] in its name, this Digimon may digivolve into [Diaboromon] in the hand without paying the cost.",
                "【登場時】【進化時】名称に「ディアボロモン」を含む自分のデジモン1体を消滅させることで、このデジモンを手札の「ディアボロモン」にコストを支払わずに進化できる。",
                "【登場時】【進化時】消滅我方1隻名稱包含「超惡魔獸」的數碼寶貝，此數碼寶貝不需耗費消耗值即可進化成手牌中的「超惡魔獸」。",
                "【登场时】【进化时】可消灭我方1只名称中包含“超恶魔兽”的数码宝贝，并可以不支付费用将此数码宝贝进化成手牌中的“超恶魔兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When another of your Digimon with [Diaboromon] in its name is played, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【お互いのターン】[ターンに1回]名称に「ディアボロモン」を含む他の自分のデジモンが登場したとき、相手のデジモン1体を≪退化1≫。",
                "【雙方回合】［每回合1次］我方其他名稱包含「超惡魔獸」的數碼寶貝登場時，將對方1隻數碼寶貝《退化1》。",
                "【双方的回合】[每回合1次]当我方其它名称中包含“超恶魔兽”的数码宝贝登场时，将对方的1只数码宝贝《退化1》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(on_diaboromon_played_trigger)),
                run: |ctx| on_diaboromon_played(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Diaboromon]-name Lv.6 hand target whose line accepts a black Lv.5 source (cost 5).
    static DIABOROMON: CardDef = CardDef {
        number: "T-DIA",
        name: "ディアボロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::UNIDENTIFIED],
        ..CardDef::EMPTY
    };
    // A [Diaboromon]-name Lv.4 field Digimon to delete as the cost.
    static KURISARIMON: CardDef = CardDef {
        number: "T-KUR",
        name: "ディアボロモン (X)", // name contains "Diaboromon" — a valid deletion target
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] via a hard play from hand: by deleting a [Diaboromon]-name Digimon, Infermon (self)
    // digivolves into a hand [Diaboromon] for FREE. Revert-proof for "free": the accepting line
    // costs 5 — play cost 7 paid, digivolve free → net -7; with the discount removed it would be -12.
    #[test]
    fn on_play_via_hand_play() {
        let reg = Registry::new(vec![&CARD, &DIABOROMON, &KURISARIMON, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        // A black Lv.4 source on field so Infermon can be PLAYED via digivolve (fires [When Digivolving]);
        // simpler: hard-play Infermon (fires [On Play]).
        g.players[0].battle.push(inst(2, &["T-KUR"])); // the [Diaboromon]-name delete target
        g.players[0].hand = vec!["EX6-041".into(), "T-DIA".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        // Infermon entered play (as a new instance), the [Diaboromon]-name Digimon (iid 2) deleted,
        // and the Infermon instance digivolved into the hand [Diaboromon] for free.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "cost Digimon deleted"
        );
        let infer = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DIA"))
            .expect("Infermon digivolved into hand [Diaboromon]");
        assert!(
            infer.stack().contains(&"EX6-041".to_string()),
            "Infermon is the source under [Diaboromon]"
        );
        // play cost 7 paid, digivolve free → net -7 from before.
        assert_eq!(
            crate::memory_from(c, 0),
            before - 7,
            "play 7 paid, digivolve free"
        );
    }

    // effect[1] `[When Digivolving]`: the same body off the DIGIVOLVE entry (the tests around it enter
    // through the `[On Play]` box). Infermon digivolves onto a black Lv.4 for 3, then deletes the OTHER
    // [Diaboromon]-name Digimon to digivolve itself into the hand [Diaboromon] for free.
    #[test]
    fn when_digivolving_deletes_and_digivolves_into_hand_diaboromon() {
        let reg = Registry::new(vec![&CARD, &DIABOROMON, &KURISARIMON, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-KUR"])); // the black Lv.4 digivolve source
        g.players[0].battle.push(inst(2, &["T-KUR"])); // the OTHER [Diaboromon]-name Digimon (the cost)
        g.players[0].hand = vec!["EX6-041".into(), "T-DIA".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3]; // §8-1-3 draws (both digivolves)
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![2]),    // the activation gate
                Answer::Iids(vec![2]),    // delete the OTHER [Diaboromon]-name Digimon (the cost)
                Answer::Bool(true),       // digivolve after paying the cost
                Answer::Indices(vec![0]), // the hand [Diaboromon] to digivolve into
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Diaboromon]-name Digimon was deleted as the cost"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec![
                "T-KUR".to_string(),
                "EX6-041".to_string(),
                "T-DIA".to_string(),
            ]),
            "Infermon digivolved, then digivolved again into the hand [Diaboromon]"
        );
        // Only the 3 for Infermon's own digivolve — the [Diaboromon] line (cost 5) was fully discounted.
        assert_eq!(
            crate::memory_from(c, 0),
            before - 3,
            "the second digivolve was free"
        );
    }

    #[test]
    fn declining_after_the_delete_keeps_the_hand_target_and_source() {
        let reg = Registry::new(vec![&CARD, &DIABOROMON, &KURISARIMON, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(2, &["T-KUR"]));
        g.players[0].hand = vec!["EX6-041".into(), "T-DIA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 0, .. }
                    if d.prompt.label.as_ref() == Some(&TARGET_PICK) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate && guard < 20, "the post-cost choice was reached");
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DIA".to_string())
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-041"))
        );
    }

    // §15-7-5: no [Diaboromon] card in hand does not hide the gate — the deletion cost is payable, so
    // the offer stands, and accepting really deletes the sacrifice with no digivolution to follow.
    #[test]
    fn the_gate_is_offered_without_a_hand_diaboromon() {
        let reg = Registry::new(vec![&CARD, &KURISARIMON, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(2, &["T-KUR"])); // the [Diaboromon]-name delete target (the cost)
        g.players[0].hand = vec!["EX6-041".into()]; // no hand [Diaboromon] to digivolve into
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(saw_gate, "the gate is offered with an empty hand pool");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the cost really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid in full — only the digivolve had no target"
        );
    }

    // Inherited [All Turns][OPT]: when ANOTHER of your [Diaboromon]-name Digimon is played,
    // ＜De-Digivolve 1＞ 1 opponent Digimon. Infermon sits UNDER a host (as a digivolution card).
    #[test]
    fn inherited_dedigivolves_on_other_diaboromon_played() {
        let reg = Registry::new(vec![&CARD, &DIABOROMON, &KURISARIMON, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        // Infermon buried under a host (its inherited box is live for the host's owner, p0).
        g.players[0].battle.push(inst(1, &["EX6-041", "T-OPP"]));
        g.players[0].hand = vec!["T-KUR".into()]; // another [Diaboromon]-name Digimon to play
        // Opponent Digimon with a digivolution card to strip.
        g.players[1].battle.push(inst(10, &["T-OPP", "T-DIA"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp alive");
        assert_eq!(
            opp.stack().len(),
            1,
            "opponent Digimon was ＜De-Digivolve 1＞'d (top trashed)"
        );
    }
}
