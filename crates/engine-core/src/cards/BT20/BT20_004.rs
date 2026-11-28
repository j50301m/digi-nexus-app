//! BT20-004 Pinamon（ピナモン） — Digimon (Digi-Egg) / Green / Lv.2 / In-Training / [Bird][ACCEL].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When any of your Digimon with the [ACCEL] trait are played,
//!            this Digimon may digivolve into a Digimon card with the [ACCEL] trait in the hand with
//!            the digivolution cost reduced by 2.
//! Security: (none)
//!
//! References: §8-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_004::DV_GATE;
use crate::decision::prompt::catalog::bt20_004::DV_TARGET;

fn accel_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt20_004::TRAIT_EXACT_1.matches(&d)
}

fn inherited_on_accel_play_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        let p = ctx.controller;
        // [Your Turn] + "any of YOUR Digimon".
        if ctx.game.turn() != p || player != p {
            return false;
        }
        // The PLAYED Digimon must have the [ACCEL] trait (effective traits — a granted [ACCEL] counts).
        if !ctx
            .all_digimons(
                Filter::your_digimon()
                    .with_trait(&crate::card_query::catalog::bt20_004::TRAIT_EXACT_1),
            )
            .contains(iid)
        {
            return false;
        }
        true
    })
}

fn inherited_on_accel_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Hand [ACCEL] Digimon whose printed line ACCEPTS the carrier (so the op lands).
    let hand_cands: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 2 },
        accel_digimon,
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DV_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .map(|&i| ctx.game.own_hand()[i].clone())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &DV_TARGET)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::bt20_004::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-004",
    name: "ピナモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BIRD, crate::TypeTrait::ACCEL],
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
            "[Your Turn] [Once Per Turn] When any of your Digimon with the [ACCEL] trait are played, this Digimon may digivolve into a Digimon card with the [ACCEL] trait in the hand with the digivolution cost reduced by 2.",
            "【自分のターン】[ターンに1回]特徴に「アクセル」を持つ自分のデジモンが登場したとき、このデジモンを手札の特徴に「アクセル」を持つデジモンカードに支払う進化コスト-2で進化できる。",
            "【我方回合】［每回合1次］我方擁有「加速器」特徵的數碼寶貝登場時，此數碼寶貝可以耗費進化消耗值-2進化成手牌中擁有「加速器」特徵的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当我方拥有“ACCEL”特征的数码宝贝登场时，可以将此数码宝贝以需支付的进化费用-2进化成手牌中拥有“ACCEL”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(inherited_on_accel_play_trigger)),
            run: |ctx| inherited_on_accel_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier (Pinamon buried) — a Lv.3 [ACCEL] green Digimon that an [ACCEL] Lv.4 line accepts.
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ACCEL],
        ..CardDef::EMPTY
    };
    // An [ACCEL] Digimon to PLAY (the trigger).
    static ACCEL_PLAY: CardDef = CardDef {
        number: "T-ACC",
        name: "Accelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::ACCEL],
        ..CardDef::EMPTY
    };
    // A non-[ACCEL] Digimon to play (must NOT trigger).
    static PLAIN_PLAY: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // The hand [ACCEL] Lv.4 target with a line accepting a Lv.3 source (cost 4).
    static EVO4: CardDef = CardDef {
        number: "T-EVO4",
        name: "Evo4mon",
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
        traits: &[crate::TypeTrait::ACCEL],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: playing an [ACCEL] Digimon lets the carrier digivolve into a hand [ACCEL] card
    // with cost reduced by 2 (line cost 4 − 2 = 2 paid).
    #[test]
    fn accel_play_digivolves_carrier_reduced() {
        let reg = Registry::new(vec![&CARD, &HOST3, &ACCEL_PLAY, &EVO4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        // iid 1: the carrier (Pinamon buried) — the digivolve target.
        g.players[0].battle.push(inst(1, &["BT20-004", "T-HOST3"]));
        g.players[0].hand = vec!["T-ACC".into(), "T-EVO4".into()];
        g.players[0].deck = vec!["T-HOST3".into(); 3]; // §8-1-3 digivolve draw
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        // Play the [ACCEL] Digimon from hand (idx 0) → triggers Pinamon's observer.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut opted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) && (!opted) {
                opted = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo if !opted => {
                    opted = true;
                    e.answer_choice(Answer::Bool(true)) // opt in to the digivolve
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert_eq!(
            carrier.stack_top().map(String::as_str),
            Some("T-EVO4"),
            "the carrier digivolved into the hand [ACCEL] card"
        );
        // ACCEL_PLAY cost 0 + (line 4 − 2 = 2) paid → net −2 memory.
        assert_eq!(
            crate::memory_from(c, 0),
            before_mem - 2,
            "the digivolution cost 4 was reduced by 2 → 2 paid"
        );
    }

    // A NON-[ACCEL] play must NOT offer the digivolve.
    #[test]
    fn non_accel_play_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &HOST3, &PLAIN_PLAY, &EVO4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-004", "T-HOST3"]));
        g.players[0].hand = vec!["T-PLN".into(), "T-EVO4".into()];
        g.players[0].deck = vec!["T-HOST3".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            assert!(
                !matches!(e.decision().expect("d").kind, DecisionKind::YesNo),
                "a non-[ACCEL] play must not offer the digivolve"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert_eq!(
            carrier.stack_top().map(String::as_str),
            Some("T-HOST3"),
            "no digivolve happened (non-[ACCEL] play)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-EVO4"),
            "the hand card stays"
        );
    }

    // Declining the gate leaves the carrier unchanged.
    #[test]
    fn decline_gate_leaves_carrier() {
        let reg = Registry::new(vec![&CARD, &HOST3, &ACCEL_PLAY, &EVO4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-004", "T-HOST3"]));
        g.players[0].hand = vec!["T-ACC".into(), "T-EVO4".into()];
        g.players[0].deck = vec!["T-HOST3".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert_eq!(
            carrier.stack_top().map(String::as_str),
            Some("T-HOST3"),
            "declined → carrier unchanged"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-EVO4"),
            "hand card stays"
        );
    }
}
