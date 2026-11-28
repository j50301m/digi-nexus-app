//! BT7-068 Lopmon（ロップモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Beast], Data.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When you play a Tamer, gain 1 memory.
//! Security: (none)
//!
//! Inherited box (M9 `When::WhenTamerPlayed`): the dedicated Tamer-play broadcast — gated to
//! `[Your Turn]` + the play was YOURS (`event.player == controller`) + `[Once Per Turn]` → gain 1
//! memory. (A4 `When::WhenPlayed`/`Event::AnyPlayed` is Digimon-gated and never sees a Tamer.) This
//! is the carrying digivolution card's own inherited box, so `ActiveAt::Inherited`.

use crate::cards::prelude::*;

fn inherited_on_your_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts { player, .. } = play.receipt();
        if player != ctx.controller {
            return false; // "YOU play a Tamer"
        }
        true
    })
}

fn inherited_on_your_tamer_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-068",
    name: "ロップモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEAST],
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
            "[Your Turn][Once Per Turn] When you play a Tamer, gain 1 memory.",
            "【自分のターン】［ターンに1回］自分のテイマーが登場したとき、メモリーを+1する。",
            "【我方回合】［每回合1次］我方馴獸師登場時，記憶體+1。",
            "【我方的回合】[每回合1次]当我方的驯兽师登场时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(
                inherited_on_your_tamer_played_trigger,
            )),
            run: |ctx| inherited_on_your_tamer_played(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Tamer to play (triggers the inherited box).
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Henrymon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // The carrier sitting OVER Lopmon (so its inherited box is live).
    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] play a Tamer → the inherited box gains 1 memory.
    #[test]
    fn inherited_gains_memory_on_your_tamer_play() {
        let reg = Registry::new(vec![&CARD, &TAMER, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 20;
        // Carrier over Lopmon — Lopmon's inherited box is live.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-068", "T-CARRY"]));
        g.players[0].hand = vec!["T-TMR".into()];
        let mut e = Engine::new(g, &reg);
        // Play the Tamer (costs 2): memory 3 → 1, then the inherited box +1 → 2.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            2,
            "3 − 2 (Tamer cost) + 1 (inherited) = 2"
        );
    }
}
