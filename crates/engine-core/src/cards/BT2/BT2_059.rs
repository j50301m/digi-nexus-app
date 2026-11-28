//! BT2-059 Kurisarimon（クリサリモン） — Black Digimon, Lv.4, DP 4000, play cost 5, Champion, [Unidentified],
//! Unknown.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [Your Turn] When you play another Digimon with the same name as this Digimon,
//!            gain 1 memory.
//! Security: (none)
//!
//! Q1024: "the same name as this Digimon" means the CARRIER's current name, not the printed
//! "Kurisarimon" — this box lives on as a digivolution card under whatever it digivolved into.

use crate::cards::prelude::*;

fn on_another_kurisarimon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn] only
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "When YOU play …"
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if *iid == me {
            return false; // "ANOTHER Digimon" — not the carrying stack
        }
        if !ctx.game.shares_name(ctx.registry, &me, iid) {
            return false;
        }
        true
    })
}

fn on_another_kurisarimon_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-059",
    name: "クリサリモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    form: Form::Champion,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When you play another Digimon with the same name as this Digimon, gain 1 memory.",
            "【自分のターン】このデジモンと同じ名称の他の自分のデジモンが登場したとき、メモリーを+1する。",
            "【我方回合】與此數碼寶貝同名的我方其他數碼寶貝登場時，記憶體+1。",
            "【我方的回合】当我方与此数码宝贝名称相同的其它数码宝贝登场时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(
                on_another_kurisarimon_played_trigger,
            )),
            run: |ctx| on_another_kurisarimon_played(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A second [Topmon] to hard-play — the carrier's name is the reference (Q1024).
    static TOP2: CardDef = CardDef {
        number: "T-TOP2",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A second [Kurisarimon] — the PRINTED name of the box's own card, NOT the reference.
    static KURI2: CardDef = CardDef {
        number: "T-KURI",
        name: "クリサリモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn setup(hand: &str) -> (Registry, Game) {
        let reg = Registry::new(vec![&CARD, &TOP, &TOP2, &KURI2, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 100;
        // Kurisarimon as a digivolution card under a Lv.5 → its inherited box is live.
        g.players[0].battle.push(stack_of(1, &["BT2-059", "T-TOP"]));
        g.players[0].hand = vec![hand.into()];
        (reg, g)
    }

    #[test]
    fn playing_another_digimon_sharing_the_carriers_name_gains_one_memory() {
        let (reg, g) = setup("T-TOP2");
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 3 + 1);
    }

    /// Q1024: the reference is the carrier's name, so a second [Kurisarimon] does nothing.
    #[test]
    fn playing_another_kurisarimon_gains_nothing() {
        let (reg, g) = setup("T-KURI");
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 3);
    }

    #[test]
    fn playing_a_differently_named_digimon_gains_nothing() {
        let (reg, g) = setup("T-OTHER");
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 3);
    }
}
