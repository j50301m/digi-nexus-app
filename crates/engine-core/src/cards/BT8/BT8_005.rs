//! BT8-005 Kyokyomon（キョキョモン） — Black Digi-Egg, Lv.2, In-Training, [Lesser]/[X-Antibody].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When an effect places a digivolution card under this
//!            Digimon, it gets +1000 DP until the end of your opponent's next turn.
//! Security: (none)
//!
//! - Q1695: even Kyokyomon itself being placed as a digivolution card under a Digimon counts — the
//!   `UnderPlaced { host }` carries the host, and the freshly-placed inherited box is scanned on the
//!   same instance, so it reacts to its own arrival. The `[Once Per Turn]` cap means a single
//!   placement of 2+ cards still yields just one +1000.

use crate::cards::prelude::*;

fn when_under_placed(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    match ctx.event.clone() {
        Event::UnderPlaced { host, .. } if host == self_iid => {
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: self_iid,
                delta: 1000,
                duration: Duration::UntilEndOfOpponentsNextTurn,
            }]))
        }
        _ => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT8-005",
    name: "キョキョモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-r0",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When an effect places a digivolution card under this Digimon, it gets +1000 DP until the end of your opponent's next turn.",
            "【自分のターン】[ターンに1回]このデジモンの進化元が効果で増えたとき、次の相手のターン終了時まで、このデジモンをDP+1000。",
            "【我方回合】［每回合1次］此數碼寶的進化元因效果而增加時，在下一個對方回合結束前，此數碼寶貝的DP值+1000。",
            "【我方的回合】[每回合1次]当此数码宝贝的进化源因效果而增加时，直到下个对方的回合结束时为止，此数码宝贝的DP+1000。",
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
    // An actor whose [Main] places iid 20 (SRC) under iid 10 (the Kyokyomon host).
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

    // An effect places a card under the host (carrying Kyokyomon) on your turn ⇒ host +1000 DP
    // until end of opponent's next turn.
    #[test]
    fn buffs_host_on_effect_under_placement() {
        let reg = Registry::new(vec![&CARD, &HOST_TOP, &SRC, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        // iid 10: HOST_TOP over Kyokyomon (the inherited box rides here). Base DP 3000.
        g.players[0]
            .battle
            .push(stack_of(10, &["BT8-005", "T-TOP"]));
        g.players[0].battle.push(stack_of(20, &["T-SRC"])); // the source to place under
        g.players[0].battle.push(stack_of(30, &["T-PLACER"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
        let c = e.committed();
        // The source was placed under iid 10 (§4-4-2: at the bottom).
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("host");
        assert_eq!(host.stack(), vec!["T-SRC", "BT8-005", "T-TOP"]);
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            3000 + 1000,
            "host gained +1000 DP"
        );
    }

    // [Your Turn] gate: an opponent-turn placement under your host does not buff it. Here player 0
    // owns the host but it is player 1's turn; player 1's effect places under player 0's host.
    #[test]
    fn no_buff_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HOST_TOP, &SRC, &PLACER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (player 1's) turn — player 0 owns the host
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(stack_of(10, &["BT8-005", "T-TOP"]));
        g.players[0].battle.push(stack_of(20, &["T-SRC"]));
        g.players[1].battle.push(stack_of(30, &["T-PLACER"])); // player 1's actor
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
        // The placement happened, but player 0's Kyokyomon box is [Your Turn] → no buff on p1's turn.
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            3000,
            "[Your Turn] gate: no buff"
        );
    }
}
