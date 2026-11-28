//! EX5-002 Moonmon（ムンモン） — Digi-Egg / Blue / Lv.2 / In-Training / [Lesser]/[Night Claw].
//! Digivolve: (none)
//! [Effect] (none)
//! [Inherited] [Your Turn][Once Per Turn] When you play a Tamer with the [Night Claw] or [Light Fang]
//!   trait, this Digimon may digivolve into a Digimon card in your hand.
//! [Security] (none)
//!
//! References: §4-3-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_002::DV_GATE;
use crate::decision::prompt::catalog::ex5_002::DV_TARGET_PICK;

/// Whether the just-played Tamer's top def carries the [Night Claw] or [Light Fang] trait.
fn night_claw_or_light_fang(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex5_002::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex5_002::TRAIT_EXACT_2.matches(&d)
}

fn on_your_trait_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "when YOU play a Tamer"
        }
        if !top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| night_claw_or_light_fang(&d))
        {
            return false; // "with the [Night Claw] or [Light Fang] trait"
        }
        true
    })
}

fn on_your_trait_tamer_played(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "digivolve into a Digimon card in your hand" whose printed line accepts THIS carrier (reqs
    // enforced). Offer the "may" gate only when a legal target exists.
    let valid_targets: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 0 },
        |_| true,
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
            payment: Payment::FULL,
            requirements: crate::effect_evolution::catalog::ex5_002::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-002",
    name: "ムンモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::NIGHT_CLAW],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you play a Tamer with the [Night Claw] or [Light Fang] trait, this Digimon may digivolve into a Digimon card in your hand.",
            "【自分のターン】［ターンに1回］特徴に「ナイトクロウ」/「ライトファング」を持つ自分のテイマーが登場したとき、このデジモンを手札のデジモンカードに進化できる。",
            "【我方回合】［每回合1次］我方擁有「夜之爪」/「光之牙」特徵的馴獸師登場時，此數碼寶貝可進化成手牌中的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当我方拥有“夜之爪”/“光之牙”特征的驯兽师登场时，可以将此数码宝贝进化成手牌中的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(
                on_your_trait_tamer_played_trigger,
            )),
            run: |ctx| on_your_trait_tamer_played(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A blue Lv.3 carrier that hatched from Moonmon (the active top; Moonmon buried beneath it).
    static HOST3: CardDef = CardDef {
        number: "T-H3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A blue Lv.4 hand target whose printed line accepts a blue Lv.3 source.
    static TARGET4: CardDef = CardDef {
        number: "T-T4",
        name: "Target4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Tamer WITH [Night Claw].
    static NC_TAMER: CardDef = CardDef {
        number: "T-NCT",
        name: "NightClawTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        ..CardDef::EMPTY
    };
    // A Tamer WITHOUT [Night Claw]/[Light Fang].
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "PlainTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Playing a [Night Claw] Tamer on your turn → the carrier (Moonmon buried) may digivolve into a
    // hand Digimon at normal cost.
    #[test]
    fn night_claw_tamer_play_offers_digivolve() {
        let reg = Registry::new(vec![&CARD, &HOST3, &TARGET4, &NC_TAMER, &PLAIN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-002", "T-H3"])); // Moonmon buried under a Lv.3
        g.players[0].hand = vec!["T-NCT".into(), "T-T4".into()]; // Tamer + digivolve target
        g.players[0].deck = vec!["T-H3".into()]; // §8-1-3 draw after digivolving
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play the Night Claw Tamer
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
            .expect("carrier on field");
        assert_eq!(
            carrier.stack_top().map(String::as_str),
            Some("T-T4"),
            "the carrier digivolved into the hand Digimon"
        );
        // cost-3 line, normal cost paid from 5 → 2.
        assert_eq!(c.memory, 2, "normal digivolution cost 3 paid (5 → 2)");
    }

    // Playing a Tamer WITHOUT the trait → no digivolve gate offered.
    #[test]
    fn plain_tamer_play_no_digivolve() {
        let reg = Registry::new(vec![&CARD, &HOST3, &TARGET4, &NC_TAMER, &PLAIN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-002", "T-H3"]));
        g.players[0].hand = vec!["T-PT".into(), "T-T4".into()];
        g.players[0].deck = vec!["T-H3".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            gates, 0,
            "no [Night Claw]/[Light Fang] Tamer → no digivolve gate"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack(),
            vec!["EX5-002", "T-H3"],
            "the carrier did not digivolve"
        );
    }
}
