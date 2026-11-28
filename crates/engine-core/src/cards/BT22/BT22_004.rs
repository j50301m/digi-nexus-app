//! BT22-004 Wanyamon（ワニャモン） — Digi-Egg / Green / Lv.2 / In-Training / [Lesser]/[CS].
//! Effect: (none)
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When effects place [CS] trait Digimon cards in this Digimon's
//!     digivolution cards, it may digivolve into a [CS] trait Digimon card in the hand with the
//!     digivolution cost reduced by 1.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_004::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt22_004::DIGIVOLVE_PICK;

/// Inherited [Your Turn][OPT] `When::WhenUnderPlaced`: a [CS] Digimon placed in THIS Digimon's
/// digivolution cards → the carrier may digivolve into a hand [CS] Digimon for cost −1.
fn on_cs_placed_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::UnderPlaced { placed, host, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !placed_digimon_has_trait(
        placed,
        ctx.registry,
        &[&crate::card_query::catalog::bt22_004::TRAIT_EXACT_1],
    ) {
        return Ok(Outcome::Nothing);
    }
    let carrier = host.clone(); // "it" = this Digimon (the carrier the reactor is inherited under)
    let p = ctx.controller;
    let cand: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        carrier.clone(),
        Payment::PrintedCost { discount: 1 },
        |d| crate::card_query::catalog::bt22_004::TRAIT_EXACT_1.matches(&d),
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if cand.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cand
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cand.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: carrier,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::bt22_004::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-004",
    name: "ワニャモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::CS],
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
            "[Your Turn] [Once Per Turn] When effects place [CS] trait Digimon cards in this Digimon's digivolution cards, it may digivolve into a [CS] trait Digimon card in the hand with the digivolution cost reduced by 1.",
            "【自分のターン】[ターンに1回]このデジモンの進化元に特徴に「CS」を持つデジモンカードが効果で置かれたとき、このデジモンを手札の特徴に「CS」を持つデジモンカードに支払う進化コスト-1で進化できる。",
            "【我方回合】［每回合1次］擁有「CS」特徵的數碼寶貝卡因效果放置在此數碼寶貝的進化元時，此數碼寶貝可以耗費進化消耗值-1進化成手牌中擁有「CS」特徵的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当拥有“CS”特征的数码宝贝卡牌因效果被置于此数码宝贝的进化源中时，可以将此数码宝贝以需支付的进化费用-1进化成手牌中拥有“CS”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_cs_placed_digivolve(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv3 [CS] top (the digivolve source).
    static CS3: CardDef = CardDef {
        number: "T-CS3",
        name: "CS3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    // A Lv4 [CS] card in hand that accepts any Lv3 source.
    static CS4: CardDef = CardDef {
        number: "T-CS4",
        name: "CS4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceTrashCardsUnder {
                            order: PlacementOrder::Choose,
                            player: 0,
                            host: ctx.game.test_reference(1),
                            indices: vec![0],
                            below_top: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Carrier [Wanyamon (inherited), CS3 (top)] gets a [CS] Digimon placed under it → digivolve into
    // the hand [CS] Lv4 for cost 2-1 = 1.
    #[test]
    fn cs_place_digivolves_into_hand_cs() {
        let reg = Registry::new(vec![&CARD, &CS3, &CS4, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-004", "T-CS3"])); // carrier w/ Wanyamon buried
        g.players[0].battle.push(inst(2, &["T-PLC"]));
        g.players[0].trash = vec!["T-CS3".into()]; // the [CS] Digimon to place under
        g.players[0].hand = vec!["T-CS4".into()]; // the [CS] Lv4 digivolve target
        g.players[0].deck = vec!["T-CS3".into(); 3]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().unwrap().prompt.processing_label.as_ref().or(e
                .decision()
                .unwrap()
                .prompt
                .label
                .as_ref()),
            Some(DIGIVOLVE_GATE.text())
        );
        assert_eq!(e.decision().unwrap().prompt.unavailable_bool_answer, None);
        let mut declined = Engine::restore(e.snapshot(), &reg);
        assert_eq!(
            declined.answer_choice(Answer::Bool(false)),
            StepResult::Idle
        );
        assert_eq!(
            declined.committed().players[0].battle[0]
                .stack()
                .len()
                .saturating_sub(1),
            2
        );
        assert_eq!(
            declined.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some(CS3.number)
        );
        assert!(declined.committed().players[0].trash.is_empty());
        assert_eq!(declined.committed().players[0].hand, [CS4.number]);
        assert_eq!(declined.committed().memory, 6);
        assert_eq!(declined.committed().next_digivolve_discount, 0);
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5);
        assert_eq!(c.next_digivolve_discount, 0);
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("T-CS4"),
            "the carrier digivolved into the hand [CS] Lv4"
        );
    }
}
