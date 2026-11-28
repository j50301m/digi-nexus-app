//! EX2-004 Gummymon（グミモン） — Green Digi-Egg, Lv.2, In-Training, [Lesser].
//! Digivolve: (Digi-Egg — none)
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When an opponent's Digimon becomes suspended, ＜Draw 1＞.
//!            (Draw 1 card from your deck.)
//! Security: (none)
//! Q&A: Q3272 — this fires even when the opponent suspends a Digimon by BLOCKING (any §4-13 suspend).
//!
//! Inherited `[Your Turn][Once Per Turn]` reactor on `When::WhenSuspended` (the §4-13
//! `Event::Suspended` broadcast, ANY instance → the `run` re-applies the printed scope). On the
//! controller's own turn, when one of the OPPONENT's Digimon (`owner != controller`, suspended top is
//! a Digimon) becomes suspended, ＜Draw 1＞. A block-cost suspend is still a §4-13 suspend, so Q3272 is
//! satisfied by the single `Sim::suspend` emit. `[Once Per Turn]` throttles to one draw per turn
//! (EX1-039 idiom).

use crate::cards::prelude::*;

fn inherited_opponent_suspended_draw(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-004",
    name: "グミモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Green],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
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
            "[Your Turn][Once Per Turn] When an opponent's Digimon becomes suspended, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】［ターンに1回］相手のデジモンがレストしたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］對方的數碼寶貝休息時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_opponent_suspended_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Main] helper that suspends iid 10 — drives the real `Event::Suspended` broadcast so the
    // inherited reactor fires through the engine.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspendermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: _ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // The host carrying Gummymon in its digivolution cards (its inherited box is live).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPPMON: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DRAWN: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawmon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn opponent_suspend_draws_one() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &HOST, &OPPMON, &DRAWN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX2-004", "T-HOST"])); // carrier
        g.players[0].battle.push(inst(3, &["T-SUSP"])); // our activator
        g.players[0].deck = vec!["T-DRAW".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // opponent's Digimon (gets suspended)
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-DRAW"), "drew 1");
        assert!(c.players[0].deck.is_empty());
    }

    #[test]
    fn own_suspend_draws_nothing() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &HOST, &OPPMON, &DRAWN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX2-004", "T-HOST"]));
        g.players[0].battle.push(inst(3, &["T-SUSP"]));
        // The suspender targets iid 10, but here iid 10 is OUR own Digimon → scope fails.
        g.players[0].battle.push(inst(10, &["T-OPP"]));
        g.players[0].deck = vec!["T-DRAW".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "no draw — own Digimon suspended"
        );
    }
}
