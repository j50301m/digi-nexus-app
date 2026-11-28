//! BT7-005 Dorimon（ドリモン） — Black Digi-Egg, Lv.2, In-Training, [Lesser] (ja type cell: レッサー型).
//! Official ruling 2021-08-26「ネクストアドベンチャー【BT-07】カードの特徴に関するお知らせ」
//! (<https://digimoncard.com/rule/rule_change/>): 「特徴に「X抗体」を持つカードとして扱う。」
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When one of your effects places a digivolution card under
//!            this Digimon, ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)
//!
//! - Q1505: even if one effect places 2+ cards at once, you draw ONLY 1.
//!
//! References: Q1504.

use crate::cards::prelude::*;

fn when_under_placed(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // "When ONE OF YOUR EFFECTS places a digivolution card under THIS Digimon."
    match ctx.event.clone() {
        Event::UnderPlaced { host, by, .. } if host == self_iid && by == ctx.controller => {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }
        _ => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT7-005",
    name: "ドリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    // Not printed on the Japanese face: a ruling-added trait (see the header).
    rule_traits: &["X抗体"],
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
            "[Your Turn][Once Per Turn] When one of your effects places a digivolution card under this Digimon, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】［ターンに1回］自分の効果でこのデジモンの進化元が増えたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］因我方的效果增加此數碼寶貝的進化元時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】[每回合1次]当此数码宝贝的进化源因我方的效果而增加时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_under_placed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    /// 2021-08-26 ruling: 特徴に「X抗体」を持つカードとして扱う. The Japanese face prints only
    /// the type cell, so the trait has to come from `rule_traits`.
    #[test]
    fn the_ruling_added_x_antibody_trait_is_read_as_a_trait() {
        assert!(
            !CARD
                .traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "the type cell does not print it"
        );
        assert!(crate::TraitRef::test_exact("X抗体").matches(&crate::LiveCard::loose(&CARD)));
        assert!(crate::test_base_traits(&CARD).any(|t| t == "X抗体"));
        assert!(
            CardFilter::any()
                .with_trait(const { &crate::TraitRef::test_exact("X抗体") })
                .matches(Some(LiveCard::loose(&CARD)))
        );
    }

    static HOST_TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An actor whose [Main] places iid 20 (SRC) under iid 10 (the Dorimon host).
    static PLACER: CardDef = CardDef {
        number: "T-PLACER",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceUnderAsDigivolution {
                            source: _ctx.game.test_reference(20),
                            host: _ctx.game.test_reference(10),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // An effect places a card under the host (which has Dorimon as a digivolution card) ⇒ draw 1.
    #[test]
    fn draws_on_effect_under_placement() {
        let reg = Registry::new(vec![&CARD, &HOST_TOP, &SRC, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        // iid 10: HOST_TOP over Dorimon (the inherited box rides here).
        g.players[0]
            .battle
            .push(stack_of(10, &["BT7-005", "T-TOP"]));
        g.players[0].battle.push(stack_of(20, &["T-SRC"])); // the source to place under
        let mut actor = stack_of(30, &["T-PLACER"]);
        actor.played_this_turn = false;
        g.players[0].battle.push(actor);
        g.players[0].deck = vec!["T-SRC".into()]; // one card to draw
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
        let c = e.committed();
        // The source was placed under iid 10. §4-4-2: a placed-under card goes to the BOTTOM
        // (stack index 0), below the existing digivolution cards, keeping the top unchanged.
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("host");
        assert_eq!(host.stack(), vec!["T-SRC", "BT7-005", "T-TOP"]);
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "drew exactly 1 (Q1505)"
        );
    }

    // [Your Turn] gate: when player 1 owns Dorimon and player 0's effect (the active turn player)
    // places a card under player 1's host, `by == controller(p1)` is false AND it is not p1's turn,
    // so player 1's Dorimon does NOT draw. Here player 0 is the turn player; player 1's host gets a
    // card placed under it by player 0's effect → no draw for player 1.
    #[test]
    fn no_draw_when_opponent_effect_places_or_not_your_turn() {
        let reg = Registry::new(vec![&CARD, &HOST_TOP, &SRC, &PLACER]);
        let mut g = Game::new();
        g.turn = 0; // player 0's turn (player 1 owns the Dorimon host below)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        // Player 1's host (iid 10) carries Dorimon; player 1's source (iid 20) to be placed under it.
        g.players[1]
            .battle
            .push(stack_of(10, &["BT7-005", "T-TOP"]));
        g.players[1].battle.push(stack_of(20, &["T-SRC"]));
        // Player 0's actor whose [Main] places p1's iid 20 under p1's iid 10 (an OPPONENT-driven
        // placement, from player 1's point of view — and it is NOT player 1's turn).
        let mut actor = stack_of(30, &["T-PLACER"]);
        actor.played_this_turn = false;
        g.players[0].battle.push(actor);
        g.players[1].deck = vec!["T-SRC".into()];
        let p1_hand_before = g.players[1].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
        assert_eq!(
            e.committed().players[1].hand.len(),
            p1_hand_before,
            "[Your Turn] + 'your effects' gate: player 1 does not draw"
        );
    }
}
