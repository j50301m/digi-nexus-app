//! BT14-070 Goblimon（ゴブリモン） — Digimon / Purple / Lv.3 / DP 2000 / play 3 / digivolve Purple 0 from Lv.2.
//! Traits: Demon · Form Rookie · Attribute Virus
//! [Effect] (none)
//! [Inherited] [Your Turn][Once Per Turn] When one of your effects trashes a card in your hand,
//!   gain 1 memory.
//! [Security] (none)
//!
//! A pure inherited `[Your Turn][Once Per Turn]` (`When::HandTrashedByEffect`, `ActiveAt::Inherited`):
//! while Goblimon sits as a digivolution card, whenever one of the controller's effects trashes a
//! hand card (§4-16-2 — incl. a "by trashing N" cost), gain 1 memory once per turn. The broadcast
//! reactor is scoped to the controller's own turn; the OPT cap collapses a batch hand-trash to one
//! gain.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT14-070",
    name: "ゴブリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DEMON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-r0",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When one of your effects trashes a card in your hand, gain 1 memory.",
            "【自分のターン】［ターンに1回］自分の効果で自分の手札が破棄されたとき、メモリー+1。",
            "【我方回合】［每回合1次］因我方效果廢除我方手牌時，記憶體+1。",
            "【我方的回合】[每回合1次]当我方手牌因我方的效果被丢弃时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::HandTrashedByEffect,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| hand_trashed_gain_memory(ctx),
        },
    )],
    ..CardDef::EMPTY
};

/// "[Your Turn] when one of YOUR effects trashes a card in your hand" → +1 memory.
fn hand_trashed_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Main] Digimon that trashes 1 chosen hand card by effect (→ HandTrashedByEffect).
    static TRASHER: CardDef = CardDef {
        number: "T-TRA",
        name: "Trashermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let ix = ctx.pick_cards(ctx.controller, CardZone::Hand, 1, 1)?;
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashFromHand {
                            player: ctx.controller,
                            indices: ix,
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

    #[test]
    fn inherited_hand_trash_gains_one_memory() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT14-070", "T-CAR"])); // Goblimon under a carrier
        g.players[0].battle.push(inst(2, &["T-TRA"]));
        g.players[0].hand = vec!["T-CAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "effect-driven hand trash → +1 memory (OPT)"
        );
    }
}
