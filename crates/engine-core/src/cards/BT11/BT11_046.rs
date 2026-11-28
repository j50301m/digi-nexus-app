//! BT11-046 Agumon（アグモン） — Green Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Reptile], Vaccine.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 Tamer card among them to your hand.
//!         Place the rest at the bottom of your deck in any order.
//! Inherited: [Your Turn] While you have a Tamer in play, this Digimon gets +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_046::ADD_TAMER_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &revealed,
                |r| r.card_type() == CardType::Tamer,
                &ADD_TAMER_PROMPT,
            )?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// inherited [Your Turn]: whether the controller has any battle-area Tamer (any colour) in play.
fn while_tamer_dp_2000_condition(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT11-046",
    name: "アグモン",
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
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 4 cards of your deck. Add 1 Tamer card among them to your hand. Place the rest at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中のテイマーカード1枚を手札に加える。残りは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中1張馴獸師卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中的1张驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: while_tamer_dp_2000_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 4, add the single Tamer to hand, rest → deck bottom.
    #[test]
    fn on_play_adds_tamer_rest_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT11-046".into()];
        // tail = top: revealed top 4 = TAMER(o0), FILL, FILL, FILL.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-TM".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TM".to_string()),
            "Tamer added to hand"
        );
        assert!(
            !c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-TM".to_string()),
            "Tamer left the deck"
        );
    }

    // inherited [Your Turn]: a Tamer in play → +2000 DP; off on the opponent's turn / no Tamer.
    #[test]
    fn inherited_plus_2000_with_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        // Agumon buried under a top so the inherited box is live.
        g.players[0].battle.push(inst(1, &["BT11-046", "T-FILL"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 2000, "no Tamer → no buff");
        g.players[0].battle.push(inst(2, &["T-TM"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000 + 2000,
            "+2000 with a Tamer"
        );
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000,
            "[Your Turn] off on opponent turn"
        );
    }
}
