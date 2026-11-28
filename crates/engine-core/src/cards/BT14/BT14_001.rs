//! BT14-001 Koromon（コロモン） — Digimon (Digi-Egg) / Red / Lv.2 / In-Training / [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When a card is removed from your opponent's security stack,
//!            ＜Draw 1＞.
//! Security: (none)

use crate::cards::prelude::*;

fn inherited_opp_security_removed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "from your OPPONENT's security stack"
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-001",
    name: "コロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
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
            "[Your Turn][Once Per Turn] When a card is removed from your opponent's security stack, ＜Draw 1＞.",
            "【自分のターン】［ターンに1回］相手のセキュリティが減ったとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］對方安全區卡片減少時，《1抽》。",
            "【我方的回合】[每回合1次]当对方的安防卡牌减少时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSecurityRemoved,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_opp_security_removed(ctx),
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
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Digimon whose [Main] removes the top card of the controller's OPPONENT's security stack.
    static OPP_TRASHER: CardDef = CardDef {
        number: "T-OTR",
        name: "OppTrashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                        crate::OpData::TrashSecurityTop {
                            player: 1 - c.controller,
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

    // [Your Turn] a card removed from the OPPONENT's security → ＜Draw 1＞.
    #[test]
    fn draws_on_opponent_security_removed() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP_TRASHER]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 10;
        // p0's host carrying Koromon, plus the OppTrasher to remove a p1 security card.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT14-001", "T-HOST"]));
        g.players[0].battle.push(stack_of(2, &["T-OTR"]));
        g.players[0].deck = vec!["T-HOST".into()];
        g.players[1].security = vec!["T-HOST".into(), "T-HOST".into()];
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
            "drew 1 on opp security removal"
        );
    }

    // Negative: removal from the CONTROLLER's OWN security does not draw.
    #[test]
    fn no_draw_on_own_security_removed() {
        // OwnTrasher removes the controller's own security top.
        static OWN_TRASHER: CardDef = CardDef {
            number: "T-OWN",
            name: "OwnTrashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                            crate::OpData::TrashSecurityTop {
                                player: c.controller,
                                n: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &OWN_TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT14-001", "T-HOST"]));
        g.players[0].battle.push(stack_of(2, &["T-OWN"]));
        g.players[0].security = vec!["T-HOST".into(), "T-HOST".into()];
        g.players[0].deck = vec!["T-HOST".into()];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            before,
            "no draw on own security removal"
        );
    }
}
