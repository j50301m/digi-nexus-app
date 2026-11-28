//! BT17-044 Morphomon（モルフォモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / digivolve Green 0 from Lv.2
//!   / Rookie / Vaccine / [Insectoid].
//! Effect: [Your Turn] When this Digimon would digivolve into [Eosmon], reduce the digivolution cost
//!           by 1.
//! Inherited: [Your Turn] [Once Per Turn] When another [Eosmon] is played, this Digimon may digivolve
//!           into [Eosmon] in your hand with the digivolution cost reduced by 3.
//! Security: (none)
//! Q&A:
//!   Q2798 — the inherited effect does NOT ignore digivolution requirements: it can only digivolve
//!     into a hand [Eosmon] whose printed line ACCEPTS this Digimon as the source (a standard, reqs-
//!     enforced digivolve, just with the cost reduced by 3).

use crate::card_query::catalog::bt17_044 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_044::DV_GATE;
use crate::decision::prompt::catalog::bt17_044::DV_TARGET_PICK;

/// "[Eosmon]" — a card whose name contains "Eosmon" (alias-aware, §A7).
fn eosmon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_EOSMON)
}
/// Cost-cut predicate: the TARGET hand card is an [Eosmon].
fn into_eosmon(d: LiveCard<'_>) -> bool {
    eosmon(&d)
}

/// inherited `[Your Turn][OPT]` `When::WhenPlayed`: when ANOTHER [Eosmon] is played, this Digimon may
/// digivolve into a hand [Eosmon] (reqs enforced, Q2798) with the cost reduced by 3.
fn inherited_on_eosmon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts { iid, .. } = play.receipt();
        // "Another Eosmon" includes the opponent's Eosmon.
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "ANOTHER [Eosmon]" — the played card is an [Eosmon] and is NOT this carrier.
        if *iid == me {
            return false;
        }
        let played_is_eosmon =
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| eosmon(&d));
        if !played_is_eosmon {
            return false;
        }
        true
    })
}

fn inherited_on_eosmon_played(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The carrier must be a live BATTLE source (a digivolution source).
    if crate::find_instance(ctx.game, &me).is_none() {
        return Ok(Outcome::Nothing);
    }
    // Hand [Eosmon] whose printed line ACCEPTS this Digimon as the source (Q2798 reqs enforced).
    let p = ctx.controller;
    let valid_targets: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 3 },
        |d| eosmon(&d),
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if valid_targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DV_GATE, |ctx| {
        let opts: Vec<CardId> = valid_targets
            .iter()
            .filter_map(|&hi| ctx.game.own_hand().get(hi).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DV_TARGET_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = valid_targets.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 3 },
            requirements: crate::effect_evolution::catalog::bt17_044::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-044",
    name: "モルフォモン",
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
    traits: &[crate::TypeTrait::INSECTOID],
    // [Your Turn] when this Digimon would digivolve INTO [Eosmon], reduce the cost by 1.
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_eosmon,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When another [Eosmon] is played, this Digimon may digivolve into [Eosmon] in your hand with the digivolution cost reduced by 3.",
            "【自分のターン】[ターンに1回]他の「エオスモン」が登場したとき、このデジモンを自分の手札の「エオスモン」に支払う進化コスト-3で進化できる。",
            "【我方回合】［每回合1次］其他「厄俄斯獸」登場時，此數碼寶貝可以耗費進化消耗值-3進化成我方手牌中的「厄俄斯獸」。",
            "【我方的回合】[每回合1次]当其它的“厄俄斯兽”登场时，可以将此数码宝贝以需支付的进化费用-3进化成我方手牌中的“厄俄斯兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1, // [Once Per Turn]
            condition: Some(EffectCondition::AtTrigger(
                inherited_on_eosmon_played_trigger,
            )),
            run: |ctx| inherited_on_eosmon_played(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EOSMON4: CardDef = CardDef {
        number: "T-EOS4",
        name: "エオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OTHER_EOSMON: CardDef = CardDef {
        number: "T-EOSX",
        name: "エオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] top-box: digivolving INTO [Eosmon] off this Morphomon costs 1 less (4 → 3).
    #[test]
    fn cost_cut_into_eosmon() {
        let reg = Registry::new(vec![&CARD, &EOSMON4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        // Morphomon is a Lv.3 source; digivolve into the Lv.4 [Eosmon] (line cost 4 → 3 with the cut).
        g.players[0].battle.push(inst(1, &["BT17-044"]));
        g.players[0].hand = vec!["T-EOS4".into()];
        g.players[0].deck = vec!["T-EOS4".into(); 2]; // §8-1-3 draw
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-EOS4"))
        );
        assert_eq!(
            c.memory,
            mem_before - 3,
            "into-[Eosmon] cost reduced by 1 (4 → 3)"
        );
    }

    // inherited [Your Turn][OPT]: another [Eosmon] is played → this Morphomon digivolves into a hand
    // [Eosmon] with the cost reduced by 3 (line 4 → 1).
    #[test]
    fn inherited_digivolves_into_hand_eosmon_cost_minus_3() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EOSMON4, &OTHER_EOSMON, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        // Morphomon buried under a Lv.3 carrier (its inherited box is live); the carrier is a Lv.3
        // source that a Lv.4 [Eosmon]'s "Green Lv.3 cost 4" line accepts.
        g.players[0].battle.push(inst(1, &["BT17-044", "T-CAR"]));
        g.players[0].hand = vec!["T-EOSX".into(), "T-EOS4".into()]; // play OTHER_EOSMON, digivolve into EOS4
        g.players[0].deck = vec!["T-EOS4".into(); 2];
        let mut e = Engine::new(g, &reg);
        // Play the OTHER [Eosmon] from hand (cost 2) → triggers the inherited box.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the hand Eosmon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The carrier instance (iid 1) is now topped by the Lv.4 [Eosmon] (digivolved into).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-EOS4")),
            "Morphomon's stack digivolved into the hand [Eosmon]"
        );
        // memory: 10 − 2 (play OTHER_EOSMON) − (4 − 3) (the discounted digivolve) = 7.
        assert_eq!(
            crate::memory_from(c, 0),
            10 - 2 - 1,
            "digivolve cost 4 reduced by 3 = 1 paid"
        );
    }
}

#[cfg(test)]
mod opponent_play_regressions {
    use super::*;

    #[test]
    fn opponent_security_playing_eosmon_triggers_morphomon() {
        let registry = Registry::new(crate::cards::all_cards());
        let mut game = Game::new();
        game.turn = 0;
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 10;
        game.next_iid = 20;
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["BT17-044".into(), "BT6-083".into()]));
        game.players[0]
            .battle
            .push(Instance::new(2, vec!["ST1-03".into()]));
        game.players[0].hand = vec!["BT6-085".into()];
        game.players[1].hand = vec!["BT6-083".into()];
        game.players[1].security = vec!["ST1-03".into(), "BT6-110".into()];
        for player in &mut game.players {
            player.deck = vec!["ST1-03".into(); 10];
        }
        let mut engine = Engine::new(game, &registry);
        let mut result = engine.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..40 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match engine.decision().expect("decision").kind.selection_kind() {
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![2]),
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected decision: {other:?}"),
            };
            result = engine.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(
            engine.committed().players[0]
                .battle
                .iter()
                .find(|card| card.iid == 1)
                .expect("carrier")
                .stack_top()
                .map(String::as_str),
            Some("BT6-085")
        );
        assert_eq!(
            engine.committed().memory,
            10,
            "the normal cost 3 is reduced by 3"
        );
    }
}
