//! EX5-006 Xiaomon（シャオモン） — Digi-Egg / Purple / Lv.2 / In-Training / [Lesser].
//! Digivolve: (none)
//! [Effect] (none)
//! [Inherited] [Your Turn][Once Per Turn] When an effect plays one of your Digimon, ＜Draw 1＞.
//! [Security] (none)
//!
//! - Inherited-only Digi-Egg. `When::WhenPlayedByEffect` (the dedicated effect-driven-play broadcast,
//!   NOT a normal play-from-hand) scoped to own side via `event.player == controller`, gated
//!   `[Your Turn]` + engine-keyed `[Once Per Turn]` → ＜Draw 1＞. Live while Xiaomon is a digivolution
//!   card under a battle Digimon ("your Digimon" = the controller's side). No self-exclusion: the text
//!   says "one of your Digimon" (not "another"), and the carrier is already in play so it is never the
//!   just-played instance.

use crate::cards::prelude::*;

fn on_your_digimon_played_by_effect(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !ctx.event.effect_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        if player != ctx.controller {
            return false; // "one of YOUR Digimon"
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-006",
    name: "シャオモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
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
            "[Your Turn][Once Per Turn] When an effect plays one of your Digimon, ＜Draw 1＞.",
            "【自分のターン】［ターンに1回］効果で自分のデジモンが登場したとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］我方數碼寶貝因效果登場時，《1抽》。",
            "【我方的回合】[每回合1次]当我方的数码宝贝因效果而登场时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayedByEffect,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_your_digimon_played_by_effect(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The active top over the buried Xiaomon (so its inherited box is live).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SUMMONED: CardDef = CardDef {
        number: "T-SUM",
        name: "Summonedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A test-only Option that plays the first Digimon in your trash via an EFFECT (free) — to drive
    // `Event::PlayedByEffect`.
    fn summon_from_trash(ctx: &Ctx) -> RunResult {
        let p = ctx.controller;
        match ctx.game.trash(p).iter().position(|c| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon)
        }) {
            Some(i) => Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::PlayCardFromZone {
                    player: p,
                    zone: Zone::Trash,
                    index: i,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                },
            ])),
            None => Ok(crate::OutcomeData::Nothing),
        }
    }
    static SUMMON: CardDef = CardDef {
        number: "T-SUMMON",
        name: "Summoner",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| summon_from_trash(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // On your turn, an effect plays one of your Digimon (from trash) → Xiaomon's controller ＜Draw 1＞.
    #[test]
    fn effect_play_draws_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &SUMMONED, &SUMMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX5-006", "T-HOST"])); // Xiaomon buried under a host
        g.players[0].hand = vec!["T-SUMMON".into()];
        g.players[0].trash = vec!["T-SUM".into()]; // the Digimon the Summoner effect plays
        g.players[0].deck = vec!["T-HOST".into()]; // the ＜Draw 1＞ target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SUM")),
            "the Digimon was played by the effect"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "＜Draw 1＞ from Xiaomon's inherited"
        );
    }

    // A NORMAL play-from-hand is NOT "played using an effect" → Xiaomon does not draw (the deck is
    // untouched, so the only hand change is the played card leaving).
    #[test]
    fn normal_play_from_hand_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &HOST, &SUMMONED, &SUMMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX5-006", "T-HOST"])); // Xiaomon buried
        g.players[0].hand = vec!["T-SUM".into()]; // played normally from hand
        g.players[0].deck = vec!["T-HOST".into()]; // must stay untouched (no draw)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "played card left hand, no draw refilled it"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "no ＜Draw 1＞ — a normal play is not by-effect"
        );
    }
}
