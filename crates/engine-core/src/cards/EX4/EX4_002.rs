//! EX4-002 Kokomon（チョコモン） — Digi-Egg / Green / Lv.2 / In-Training / [Lesser].
//! Digivolve: (none — Digi-Egg).
//! [Effect] (none)
//! [Inherited] [Your Turn][Once Per Turn] When an effect suspends one of your Digimon, ＜Draw 1＞.
//!   (Draw 1 card from your deck.)
//! [Security] (none)
//! Q&A:
//!   Q3438 — a "[Start of Your Main Phase] Attack with this Digimon" effect suspends BY AN ATTACK,
//!     not by an effect, so it does NOT satisfy "When an effect suspends". Gate on the
//!     `Event::Suspended.by_effect` flag (true only for an effect-driven suspend).
//!
//! - inherited `[Your Turn][Once Per Turn]` (`When::WhenSuspended`, broadcast): fires when an
//!   EFFECT suspends one of the controller's own Digimon on the controller's turn → ＜Draw 1＞.

use crate::cards::prelude::*;

fn on_effect_suspend_draw(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner == ctx.controller && m.facts.is_digimon && m.by_effect)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-002",
    name: "チョコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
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
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When an effect suspends one of your Digimon, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】[ターンに1回]自分のデジモンが効果でレストしたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］我方的數碼寶貝因效果而休息時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】[每回合1次]当我方的数码宝贝因效果转换为休息状态时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_effect_suspend_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Digimon whose [On Play] suspends 1 of the controller's own Digimon by effect (the trigger
    // source). Also carries Kokomon as its digivolution card so the inherited box is live.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    // Suspend the controller's OTHER Digimon (the Kokomon carrier) by effect.
                    let target = ctx
                        .all_digimons(crate::FilterData::your_digimon())
                        .into_iter()
                        .find(|iid| ctx.self_iid.clone() != Some(iid.clone()));
                    match target {
                        Some(iid) => {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                                iid,
                            }]))
                        }
                        None => Ok(crate::OutcomeData::Nothing),
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carrymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DECKCARD: CardDef = CardDef {
        number: "T-DECK",
        name: "Deckmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn draws_when_effect_suspends_your_digimon() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &CARRIER, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 3; // p0's turn: positive memory on p0's side
        // Kokomon (egg) under CARRIER — the Digimon that will be effect-suspended.
        g.players[0].battle.push(inst(1, &["EX4-002", "T-CARRY"]));
        g.players[0].hand = vec!["T-SUS".into()];
        g.players[0].deck = vec!["T-DECK".into(), "T-DECK".into()];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the carrier was effect-suspended"
        );
        // hand: -1 (played Suspendmon) +1 (Kokomon draw) = net 0.
        assert_eq!(
            c.players[0].hand.len(),
            before,
            "drew 1 from the effect-suspend trigger"
        );
    }
}
