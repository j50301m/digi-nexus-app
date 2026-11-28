//! BT14-003 Tokomon（トコモン） — Digimon (Digi-Egg) / Yellow / Lv.2 / In-Training / [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When a card is added to your security stack, ＜Draw 1＞.
//! Security: (none)
//!
//! Inherited `[Your Turn][Once Per Turn]` (`ActiveAt::Inherited`): the broadcast security-add trigger
//! (`When::CardAddedToSecurity` / `Event::CardAddedToSecurity`), gated to an add to the CONTROLLER's
//! OWN security on the controller's own turn → ＜Draw 1＞ (`Op::Draw`). Mandatory (no "you may").

use crate::cards::prelude::*;

fn inherited_own_security_added(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(_added) = ctx.event.security_added_to(ctx.controller) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-003",
    name: "トコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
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
            "[Your Turn][Once Per Turn] When a card is added to your security stack, ＜Draw 1＞.",
            "【自分のターン】［ターンに1回］自分のセキュリティが増えたとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］我方安全區卡片增加時，《1抽》。",
            "【我方的回合】[每回合1次]当我方的安防卡牌增加时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::CardAddedToSecurity,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_own_security_added(ctx),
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
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Digimon whose [Main] adds the top card of the controller's deck to their own security stack.
    static ADDER: CardDef = CardDef {
        number: "T-ADD",
        name: "Addmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
                run: |c| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ToSecurityFromDeck {
                            player: c.controller,
                            n: 1,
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

    // [Your Turn] a card added to your own security → ＜Draw 1＞.
    #[test]
    fn draws_on_own_security_added() {
        let reg = Registry::new(vec![&CARD, &HOST, &ADDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT14-003", "T-HOST"]));
        g.players[0].battle.push(stack_of(2, &["T-ADD"]));
        // Two deck cards: one becomes security, one is drawn.
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into()];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            before + 1,
            "drew 1 on own security add"
        );
    }
}
