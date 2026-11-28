//! BT9-047 Pomumon（ポームモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Vegetation], Data.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [All Turns] Players can't play Digimon by effects.
//! Inherited: (none)
//! Security: (none)
//!
//! - `[All Turns]` continuous both-players play-by-effect lock (M3). One `ActiveAt::Top`,
//!   `TurnScope::Always`, `RuleEffect::UNCONDITIONAL` `RuleEffect` carrying
//!   `RuleLock::NoEffectDigimonPlays`. While Pomumon is a live battle-area TOP card the engine's
//!   play-by-effect choke (`Op::PlayCardFromZone` Digimon branch, the owned reveal batch,
//!   `Op::PlayUnderCardAsDigimon`, security-card self-play, the breeding-area effect-move) bars EVERY
//!   player via the single `rule_lock_active` scan (the lock is SYMMETRIC — the holder is irrelevant).
//!   Q1846: Option-card effects are effects too, so they can't play Digimon either.
//!   Q5206: playing a Digimon into the BREEDING area by an effect is also blocked. Q1845: an effect
//!   that ONLY reduces a play cost (no Digimon play) still works — that path is not a play-by-effect.
//!   Normal play-from-hand / digivolve are unaffected (not "plays by an effect").

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-047",
    name: "ポームモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::NoEffectDigimonPlays,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Option that tries to play a purple Digimon from the trash by effect (a stand-in for
    // any "play 1 Digimon by effect" card). With Pomumon live, the play-by-effect is suppressed.
    fn play_digimon_from_trash(ctx: &Ctx) -> RunResult {
        // Play the first trash card (a Digimon) for free — an effect-driven play.
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Trash,
                index: 0,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
        ]))
    }

    static PLAYER_OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Effectplay",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| play_digimon_from_trash(ctx),
        })],
        ..CardDef::EMPTY
    };

    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    // A Purple §4-22 colour source so the Purple Option can be used and the played Purple Digimon
    // satisfies its own colour requirement.
    static PURPLE_SRC: CardDef = CardDef {
        number: "T-PSRC",
        name: "Purplesrc",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M3: with Pomumon in play, an Option that "plays a Digimon by effect" runs but the Digimon is
    // NOT played (the play-by-effect choke is suppressed for both players). Revert the persistent →
    // the play succeeds, so this asserts the lock.
    #[test]
    fn pomumon_blocks_effect_digimon_plays() {
        let reg = Registry::new(vec![&CARD, &PLAYER_OPT, &SMALL, &PURPLE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        // p0 controls Pomumon (over a green egg) and the trash holds a Digimon to be effect-played.
        g.players[0].battle.push(inst(1, &["T-EGG", "BT9-047"]));
        g.players[0].battle.push(inst(2, &["T-PSRC"])); // §4-22 Purple source so the Purple Option runs
        g.players[0].trash = vec!["T-SML".into()];
        g.players[0].hand = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::Idle, "the Option resolves with no decision");
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SML")),
            "the effect-driven Digimon play was suppressed while Pomumon is live"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SML"),
            "the Digimon stayed in the trash"
        );
    }

    // Without Pomumon, the same effect plays the Digimon (the lock is what makes the difference).
    #[test]
    fn without_pomumon_the_effect_play_succeeds() {
        let reg = Registry::new(vec![&CARD, &PLAYER_OPT, &SMALL, &PURPLE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(2, &["T-PSRC"])); // §4-22 Purple source (NOT Pomumon → no lock)
        g.players[0].trash = vec!["T-SML".into()];
        g.players[0].hand = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SML")),
            "with no lock the effect plays the Digimon"
        );
    }
}
