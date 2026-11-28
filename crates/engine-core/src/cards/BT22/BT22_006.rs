//! BT22-006 Moonmon（ムンモン） — Digi-Egg / Purple / Lv.2 / In-Training / [Lesser]/[Night Claw].
//! Effect: (none)
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When effects place this Digimon's top stacked card as its bottom
//!     digivolution card, ＜Draw 1＞ and trash 1 card in your hand.
//! Security: (none)

use crate::cards::prelude::*;

/// Inherited [Your Turn][OPT] `When::WhenUnderPlaced`: the carrier cycled its OWN top stacked card to
/// its OWN bottom digivolution card (`self_cycle`) → ＜Draw 1＞ and trash 1 hand card.
fn on_top_cycled_draw_trash(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // Only the ＜CS-cycle＞ (this Digimon's top → its bottom digivolution card), not a generic add.
    if !matches!(
        ctx.event.clone(),
        Event::UnderPlaced {
            self_cycle: true,
            ..
        }
    ) {
        return Ok(Outcome::Nothing);
    }
    // ＜Draw 1＞ then trash 1 hand card (mandatory when a card is available).
    draw_one_then_trash_one(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "BT22-006",
    name: "ムンモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::NIGHT_CLAW],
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
            "[Your Turn] [Once Per Turn] When effects place this Digimon's top stacked card as its bottom digivolution card, ＜Draw 1＞ and trash 1 card in your hand.",
            "【自分のターン】[ターンに1回]このデジモンに重ねられているカードが上から1枚このデジモンの進化元の下に効果で置かれたとき、≪1ドロー≫し、自分の手札1枚を破棄する。",
            "【我方回合】［每回合1次］因效果將1張疊放在此數碼寶貝最上面的卡片放置在此數碼寶貝的進化元下面時，《1抽》、廢除我方手牌1張。",
            "【我方的回合】[每回合1次]当重叠在此数码宝贝最上方的1张卡牌因效果被置于此数码宝贝的进化源最下方时，《抽1张卡》，并丢弃我方的1张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_top_cycled_draw_trash(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DRAW: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A placer whose [Main] cycles host iid 1's own top → bottom digivolution card (drives self_cycle).
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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
                        crate::OpData::PlaceOwnTopStackAsBottomDigivolution {
                            iid: ctx.game.test_reference(1),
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

    // Carrier stack [Moonmon (inherited), MID, TOP] cycles TOP → bottom (Moonmon stays inherited) →
    // ＜Draw 1＞ + trash 1 hand card.
    #[test]
    fn self_cycle_draws_and_trashes() {
        let reg = Registry::new(vec![&CARD, &MID, &TOP, &FILL, &DRAW, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["BT22-006", "T-MID", "T-TOP"])); // carrier w/ Moonmon buried
        g.players[0].battle.push(inst(2, &["T-PLC"]));
        g.players[0].hand = vec!["T-FILL".into()]; // the card to trash
        g.players[0].deck = vec!["T-DRAW".into()]; // top = ＜Draw 1＞ target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // the draw-then-trash pick → trash the filler (candidate 0).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // cycle: [BT22-006, T-MID, T-TOP] → [T-TOP, BT22-006, T-MID].
        let stack = &c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host")
            .stack();
        assert_eq!(
            stack.first().map(String::as_str),
            Some("T-TOP"),
            "old top moved to bottom"
        );
        assert_eq!(
            stack.last().map(String::as_str),
            Some("T-MID"),
            "the card beneath became the new top"
        );
        // reactor: drew T-DRAW, trashed T-FILL.
        assert_eq!(
            c.players[0].hand,
            vec![CardId::from("T-DRAW")],
            "drew, then trashed the filler"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the filler was trashed"
        );
    }

    // A GENERIC under-placement (self_cycle = false) must NOT trigger Moonmon.
    #[test]
    fn generic_under_placement_does_not_trigger() {
        static GENERIC_PLACER: CardDef = CardDef {
            number: "T-GPL",
            name: "GenPlacermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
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
        let reg = Registry::new(vec![&CARD, &MID, &TOP, &FILL, &DRAW, &GENERIC_PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["BT22-006", "T-MID", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-GPL"]));
        g.players[0].trash = vec!["T-FILL".into()]; // placed under host, NOT a self-cycle
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-DRAW".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before,
            "a generic under-placement (not a self-cycle) does not draw/trash"
        );
    }
}
