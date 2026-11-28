//! BT15-002 Tsunomon（ツノモン） — Digimon (Digi-Egg) / Blue / Lv.2 / In-Training / [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When one of your Digimon's effects adds cards to your hand,
//!            this Digimon gets +1000 DP until the end of your opponent's turn.
//! Security: (none)
//! Q&A: Q2489 — when an effect both gives you and trashes 1 card in hand (net-zero hand count), this
//!      inherited effect STILL activates (it fires per effect-driven hand-add, not on a net change).

use crate::cards::prelude::*;

fn inherited_hand_add_buff(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::CardAddedToHand { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player != ctx.controller {
        return Ok(Outcome::Nothing); // "adds cards to YOUR hand"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "this Digimon gets +1000 DP until the end of your opponent's turn." (Granted on your turn.)
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 1000,
        duration: Duration::UntilNextTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-002",
    name: "ツノモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When one of your Digimon's effects adds cards to your hand, this Digimon gets +1000 DP until the end of your opponent's turn.",
            "【自分のターン】［ターンに1回］自分のデジモンの効果で自分の手札が増えたとき、相手のターン終了まで、このデジモンをDP+1000。",
            "【我方回合】［每回合1次］因為我方數碼寶貝的效果增加我方手牌時，在對方回合結束前，此數碼寶貝的DP值+1000。",
            "【我方的回合】[每回合1次]当我方手牌因我方数码宝贝的效果而增加时，直到对方的回合结束为止，此数码宝贝的DP+1000。",
        ),
    }],
    effects: &[Effect::new(
        When::CardAddedToHand,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_hand_add_buff(ctx),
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
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Digimon whose [Main] effect draws 1 (an effect-driven hand-add → fires the inherited box).
    static DRAWER: CardDef = CardDef {
        number: "T-DRW",
        name: "Drawmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: c.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: an effect-driven hand-add → the carrier (host) gets +1000 DP.
    #[test]
    fn hand_add_buffs_the_carrier() {
        let reg = Registry::new(vec![&CARD, &HOST, &DRAWER]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 10;
        // Host carrying Tsunomon (inherited box live), plus a Drawer to add a card to hand.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT15-002", "T-HOST"]));
        g.players[0].battle.push(stack_of(2, &["T-DRW"]));
        g.players[0].deck = vec!["T-HOST".into()];
        let base = crate::effective_dp(&g, &reg, 1);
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
            crate::effective_dp(c, &reg, 1),
            base + 1000,
            "carrier gained +1000 DP off the hand-add"
        );
    }

    // Negative: on the OPPONENT's turn the [Your Turn] gate blocks the buff.
    #[test]
    fn no_buff_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &DRAWER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — but the carrier/Drawer belong to p0
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT15-002", "T-HOST"]));
        g.players[0].battle.push(stack_of(2, &["T-DRW"]));
        g.players[0].deck = vec!["T-HOST".into()];
        let base = crate::effective_dp(&g, &reg, 1);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            base,
            "no buff — it's not the controller's turn"
        );
    }
}
