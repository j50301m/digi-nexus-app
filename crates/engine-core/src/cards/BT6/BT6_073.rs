//! BT6-073 Ginkakumon（ギンカクモン） — Purple Digimon, Lv.4, DP 5000, play cost 5, Champion, [Demon], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When you trash a card in your hand using one of your
//!            effects, gain 1 memory.
//! Security: (none)
//!
//! inherited `[Your Turn][Once Per Turn]` reactor (`When::HandTrashedByEffect`, A1): when one of the
//! controller's effects trashes ≥1 hand card on their turn, gain 1 memory (`Op::GainMemory` — a
//! Digimon-effect gain, threaded through the source so memory locks apply normally). Per §4-27 /
//! §15-5-2 a batch trash fires this ONCE; `[Once Per Turn]` further caps it.

use crate::cards::prelude::*;

fn on_hand_trashed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn] only
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-073",
    name: "ギンカクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DEMON],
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
            "[Your Turn][Once Per Turn] When you trash a card in your hand using one of your effects, gain 1 memory.",
            "【自分のターン】［ターンに1回］自分の効果で自分の手札を破棄したとき、メモリーを+1する。",
            "【我方回合】［每回合1次］因我方的效果而廢除我方手牌時，記憶體+1。",
            "【我方的回合】[每回合1次]当因我方的效果丢弃我方的手牌时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::HandTrashedByEffect,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_hand_trashed(ctx),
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
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashmon",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashFromHand {
                        player: ctx.controller,
                        indices: vec![0],
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited reactor: an effect trashes a hand card → controller gains 1 memory.
    #[test]
    fn inherited_gain_memory_when_effect_trashes_hand() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILLER, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-073", "T-HOST"]));
        g.players[0].hand = vec!["T-TRASH".into(), "T-F".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Started at 1, the cost-0 option costs nothing, +1 from the reactor = 2.
        assert_eq!(c.memory, 2, "+1 memory from the hand-trash reactor");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-F"),
            "the hand card was trashed"
        );
    }
}
