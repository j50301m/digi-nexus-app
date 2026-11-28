//! ST7-05 Growlmon（グラウモン） — Red Digimon, Lv.4, DP 5000, play cost 4, Champion, [Dark Dragon].
//! Digivolve: cost 2 from a Lv.3 Red.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When an opponent's Digimon is deleted, gain 1
//!            memory.
//! Security: (none)
//!
//! Inherited `When::OnAnyDeletion` — same red-line scope as ST7-01/03/08
//! (`opponent_digimon_deleted_on_your_turn`, ANY cause), but the payoff is +1 memory to the
//! carrier's controller. [Once Per Turn] is the engine quota.

use crate::cards::prelude::*;

fn growlmon_memory(ctx: &Ctx) -> RunResult {
    if opponent_digimon_deleted_on_your_turn(ctx) {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST7-05",
    name: "グラウモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Champion,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DARK_DRAGON],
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
            "[Your Turn][Once Per Turn] When an opponent's Digimon is deleted, gain 1 memory.",
            "【自分のターン】［ターンに1回］相手のデジモンが消滅したとき、メモリーを+1する。",
            "【我方回合】［每回合1次］對方的數碼寶貝消滅時，記憶體+1。",
            "【我方的回合】[每回合1次]当对方的数码宝贝被消灭时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| growlmon_memory(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static VICTIM: CardDef = CardDef {
        number: "T-VICT",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn kill(ctx: &Ctx) -> RunResult {
        Ok(
            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(iid),
                }]),
                None => crate::OutcomeData::Nothing,
            },
        )
    }
    static KILL: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| kill(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn gains_1_memory_when_opponent_deleted_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &VICTIM, &KILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 2; // p0 side
        g.players[0].battle.push(stack_of(1, &["ST7-05", "T-CARR"])); // Growlmon under carrier
        g.players[0].hand = vec!["T-KILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-VICT"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Sole opponent Digimon (iid 10) is the forced [Delete] target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(e.committed().players[1].battle.len(), 0); // victim deleted
        assert_eq!(e.committed().memory, 3); // +1 memory (2 → 3)
    }
}
