//! BT6-002 Kyaromon（キャロモン） — Blue Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When one of your opponent's digivolution cards is trashed,
//!            trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)
//!
//! References: Q1399, §4-3-2, §4-7-8.

use crate::cards::prelude::*;

fn opponent_digivolution_trashed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::DigivolutionCardTrashed { ref hosts } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !hosts
        .iter()
        .any(|(_, facts)| facts.owner == 1 - ctx.controller)
    {
        return Ok(Outcome::Nothing); // "your OPPONENT's digivolution cards"
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-002",
    name: "キャロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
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
            "[Your Turn][Once Per Turn] When one of your opponent's digivolution cards is trashed, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】［ターンに1回］相手のデジモンの進化元を破棄したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］廢除對方數碼寶貝的進化元時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】[每回合1次]当对方数码宝贝的进化源被丢弃时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::DigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| opponent_digivolution_trashed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 blue top sitting over Kyaromon (the inherited box is live).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Digimon WITH a digivolution card (so trashing its bottom under-card fires N2).
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "Otopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "Oundmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Digimon whose [Main] trashes the bottom digivolution card of 1 opponent Digimon.
    fn trash_bottom(ctx: &Ctx) -> RunResult {
        let opp = 1 - ctx.controller;
        let iid = ctx
            .game
            .battle(opp)
            .next()
            .map(|i| i.iid())
            .unwrap_or(ctx.game.test_reference(0));
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashBottomDigivolution {
                iid,
                count: Declared::Fixed(1),
            },
        ]))
    }
    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_bottom(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn draws_when_opponent_digivolution_card_trashed_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP_TOP, &OPP_UNDER, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p0 has Kyaromon buried under the trasher (inherited box live) + a deck to draw from.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-002", "T-TRSH"]));
        g.players[0].deck = vec!["T-TOP".into(), "T-TOP".into()];
        // p1 (opponent) has a Digimon with a digivolution card under it.
        g.players[1]
            .battle
            .push(stack_of(10, &["T-OUND", "T-OTOP"]));
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            before + 1,
            "drew 1 from N2 trigger"
        );
    }
}
