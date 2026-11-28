//! EX1-055 Tapirmon（バクモン） — Digimon / Purple / Lv.3 / DP 2000 / play 3 / Rookie / Vaccine / [Holy Beast].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect] (none)
//! [Inherited] [Your Turn][Once Per Turn] When one of your other Digimon is deleted, ＜Draw 1＞. (Draw
//!   1 card from your deck.)
//! [Security] (none)
//! Q&A: Q3240 — even if a single effect deletes multiple Digimon simultaneously, you can't draw more
//!   than 1 card per turn with this inherited effect (the [Once Per Turn] cap).
//!
//! References: §15-14-1.

use crate::cards::prelude::*;

/// `[Your Turn][Once Per Turn]`: one of your OTHER Digimon was deleted → ＜Draw 1＞.
fn on_other_deleted_draw(ctx: &Ctx) -> RunResult {
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-055",
    name: "バクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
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
            "[Your Turn][Once Per Turn] When one of your other Digimon is deleted, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】[ターンに1回]他の自分のデジモンが消滅したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］我方其他數碼寶貝消滅時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】[每回合1次]当我方的其它数码宝贝被消灭时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_other_deleted_draw(ctx),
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
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static VICTIM: CardDef = CardDef {
        number: "T-VIC",
        name: "Victimmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A colourless [Main] Option that deletes 1 of YOUR OWN Digimon (to fire the reactor on your turn).
    fn self_delete(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::your_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static SAC: CardDef = CardDef {
        number: "T-SAC",
        name: "Sacmon",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| self_delete(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn][OPT]: an OTHER friendly Digimon is deleted → the carrier's controller draws 1.
    #[test]
    fn draws_when_other_friendly_deleted() {
        let reg = Registry::new(vec![&CARD, &HOST, &VICTIM, &SAC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX1-055", "T-HOST"])); // Tapirmon buried (inherited live)
        g.players[0].battle.push(inst(2, &["T-VIC"])); // the OTHER Digimon to delete
        g.players[0].hand = vec!["T-SAC".into()];
        g.players[0].deck = vec!["T-VIC".into(), "T-HOST".into()]; // draw source
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "victim deleted"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "drew 1 card (the used Option left the hand)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "1 card drawn from the deck"
        );
    }
}
