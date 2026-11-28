//! BT24-005 Kyokyomon（キョキョモン） — Digi-Egg / Black / Lv.2 / In-Training /
//!   [Lesser]/[X Antibody]/[DigiPolice]/[SEEKERS].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When Tamer cards are placed in this Digimon's
//!            digivolution cards, reveal the top 3 cards of your deck. Return the revealed cards
//!            to the top or bottom of the deck.
//! Security: (none)
//! Q&A: Q5577 — the revealed cards ARE shown to the opponent; both players confirm the cards and
//!      their order, then they return to the top or bottom (the op's public `Revealed` emit).

use crate::cards::prelude::*;

/// Inherited `[Your Turn][OPT]`: a Tamer card was placed in THIS Digimon's digivolution cards →
/// reveal your top 3 and return each to the top or bottom of the deck.
fn inherited_tamer_under_placed(ctx: &Ctx) -> RunResult {
    let Event::UnderPlaced { host, tamer, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // [Your Turn] + "in THIS Digimon's digivolution cards" (the carrier) + a TAMER was placed.
    if ctx.game.turn() != ctx.controller || ctx.self_iid.clone() != Some(host) || !tamer {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, applied| match applied.reveal_batch(0) {
            Some(batch) => return_owned_revealed_top_or_bottom(ctx, batch),
            None => Ok(Outcome::Nothing),
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-005",
    name: "キョキョモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::DIGIPOLICE,
        crate::TypeTrait::SEEKERS,
    ],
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
            "[Your Turn] [Once Per Turn] When Tamer cards are placed in this Digimon's digivolution cards, reveal the top 3 cards of your deck. Return the revealed cards to the top or bottom of the deck.",
            "【自分のターン】[ターンに1回]このデジモンの進化元にテイマーカードが置かれたとき、自分のデッキの上から3枚オープンする。オープンしたカードはデッキの上か下だけに戻す。",
            "【我方回合】［每回合1次］馴獸師卡放置在此數碼寶貝的進化元時，從我方卡組最上面翻開3張卡片。將翻開的卡片只放回卡組上面或下面。",
            "【我方的回合】[每回合1次]当此数码宝贝的进化源中放置驯兽师卡牌时，翻开我方卡组最上方的3张卡牌。将翻开的卡牌仅放回到卡组最上方或最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_tamer_under_placed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A `[Main]` driver: Mind-Links the Tamer iid 2 under the carrier iid 1 → a TAMER placement.
    static TAMER_DRIVER: CardDef = CardDef {
        number: "T-TDRV",
        name: "Tamerdrivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MindLink {
                            tamer: ctx.game.test_reference(2),
                            host: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A `[Main]` driver placing a DIGIMON from the trash under the carrier (tamer = false).
    static DIGI_DRIVER: CardDef = CardDef {
        number: "T-DDRV",
        name: "Digidrivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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
                            player: ctx.controller,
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
    static A: CardDef = CardDef {
        number: "T-A",
        name: "Amon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static B: CardDef = CardDef {
        number: "T-B",
        name: "Bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static C: CardDef = CardDef {
        number: "T-C",
        name: "Cmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 30;
        g
    }

    // A Tamer Mind-Linked under the carrier → reveal top 3, per-card top/bottom routing:
    // deck [A, B, C] (C = top), answers: C→bottom, B→top, A→bottom ⇒ deck becomes [C, A, B].
    #[test]
    fn tamer_placed_reveals_and_reorders_deck() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAMER, &TAMER_DRIVER, &A, &B, &C]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT24-005", "T-HOST"])); // carrier with Kyokyomon buried
        g.players[0].battle.push(inst(2, &["T-TMR"]));
        g.players[0].battle.push(inst(3, &["T-TDRV"]));
        g.players[0].deck = vec!["T-A".into(), "T-B".into(), "T-C".into()]; // tail = top
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::ActivateMain { iid: 3 });
        // Per-revealed-card yes/no in revealed top→bottom order: C, B, A.
        let mut routed = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    assert!(e.game().players[0].deck.is_empty());
                    assert_eq!(e.decision().unwrap().prompt.revealed.len(), 3);
                    assert_eq!(options, vec!["T-C", "T-B", "T-A"]);
                    assert!(
                        e.events()
                            .iter()
                            .any(|event| matches!(event, ClientEvent::Revealed { .. }))
                    );
                    routed += 1;
                    e = Engine::restore(e.snapshot(), &reg);
                    resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![1], vec![0, 2]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(routed, 1);
        let c = e.committed();
        // Selected top-first order [C, A] becomes storage order [A, C]; B returns to the top.
        assert_eq!(
            c.players[0].deck,
            vec!["T-A".to_string(), "T-C".to_string(), "T-B".to_string()],
            "B returned to the top; C and A went to the bottom (first-selected nearest the top)"
        );
    }

    // A DIGIMON placed under the carrier (not a Tamer) must NOT trigger the reveal.
    #[test]
    fn digimon_placement_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &HOST, &DIGI_DRIVER, &A, &B, &C]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT24-005", "T-HOST"]));
        g.players[0].battle.push(inst(3, &["T-DDRV"]));
        g.players[0].trash = vec!["T-A".into()];
        g.players[0].deck = vec!["T-B".into(), "T-C".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            assert!(
                !matches!(e.decision().expect("d").kind, DecisionKind::YesNo),
                "no top/bottom prompt for a non-Tamer placement"
            );
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck,
            vec!["T-B".to_string(), "T-C".to_string()],
            "deck untouched"
        );
    }
}
