//! BT17-002 Xiaomon（シャオモン） — Digimon (Digi-Egg) / Blue / Lv.2 / In-Training / [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When one of your Digimon is played from digivolution
//!            cards, ＜Draw 1＞.
//! Security: (none)
//! Q&A:
//!   Q2702: if 2 of your Digimon are played from digivolution cards at the SAME timing, this fires
//!          only ONCE — a single play timing, [Once Per Turn].
//!
//! - Inherited `[Your Turn][Once Per Turn]` BOARD OBSERVER (`ActiveAt::Inherited`, N2 consumer): live
//!   while Xiaomon sits as a digivolution card under a carrier; reacts to ANY of the controller's
//!   Digimon being played FROM digivolution cards (§8-1-2-7 — a card played out from under a stack).
//!   Rides the A4 `When::WhenPlayed` / `Event::AnyPlayed` broadcast, gated on the N2
//!   `from_digivolution` flag (true only at the `play_under_card_as_digimon` choke).
//! - Gates: `[Your Turn]` (the play is on the controller's turn), `from_digivolution == true`, and
//!   "one of YOUR Digimon" (`event.player == controller`). Then ＜Draw 1＞ (`Op::Draw { n: 1 }`).
//!   `[Once Per Turn]` (engine-keyed) gives the Q2702 single-fire on a same-timing multi-play.

use crate::cards::prelude::*;

fn inherited_played_from_digivolution(ctx: &Ctx) -> RunResult {
    if !ctx.event.digimon_plays().any(|play| {
        let from_digivolution = play.from_digivolution();
        let &CardPlayFacts { player, .. } = play.receipt();
        // [Your Turn] + "one of YOUR Digimon" + "played from digivolution cards".
        if ctx.game.turn() != ctx.controller || player != ctx.controller || !from_digivolution {
            return false;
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
    number: "BT17-002",
    name: "シャオモン",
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
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When one of your Digimon is played from digivolution cards, ＜Draw 1＞.",
            "【自分のターン】[ターンに1回]進化元から自分のデジモンが登場したとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］我方數碼寶貝從進化元中登場時，《1抽》。",
            "【我方的回合】[每回合1次]当我方数码宝贝从进化源中登场时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1, // [Once Per Turn]
            condition: None,
            run: |ctx| inherited_played_from_digivolution(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A host carrying Xiaomon (the observer) + a played-out under-card.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.3 that sits under HOST and gets played out from digivolution cards.
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A `[Main]` driver: plays the under-card at stack index 0 of host iid 2 OUT as a Digimon (a
    // from-digivolution play — the only choke that sets `from_digivolution: true`).
    static DRIVER: CardDef = CardDef {
        number: "T-DRV",
        name: "Drivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayUnderCardAsDigimon {
                            card: crate::SelectedUnderCardData::test_selected(
                                ctx.game.test_reference(2),
                                0,
                            ),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: a from-digivolution play of one of your Digimon → Xiaomon's carrier draws 1.
    #[test]
    fn play_from_digivolution_draws_one() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER, &DRIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // iid 1: a carrier with Xiaomon buried (the inherited observer is live).
        g.players[0]
            .battle
            .push(on_field(1, &["BT17-002", "T-HOST"]));
        // iid 2: a host with UNDER as a digivolution card (stack index 0) — the play source.
        g.players[0].battle.push(on_field(2, &["T-UND", "T-HOST"]));
        // iid 3: the driver that plays the under-card out from digivolution cards.
        g.players[0].battle.push(on_field(3, &["T-DRV"]));
        g.players[0].deck = vec!["T-HOST".into(); 3];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-UND".to_string()]),
            "the under-card was played out as a Digimon"
        );
        assert!(
            c.players[0].hand.len() > before,
            "Xiaomon's carrier drew 1 on the from-digivolution play"
        );
    }

    // REVERT-PROOF: a normal play-from-hand of a Digimon must NOT draw (from_digivolution is false).
    #[test]
    fn normal_play_from_hand_does_not_draw() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(on_field(1, &["BT17-002", "T-HOST"]));
        g.players[0].hand = vec!["T-UND".into()];
        g.players[0].deck = vec!["T-HOST".into(); 3];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        // hand: -1 (the Undermon left) and NO +1 draw → net one fewer than `before`.
        assert_eq!(
            c.players[0].hand.len(),
            before - 1,
            "a hard play from hand leaves from_digivolution false → no extra draw"
        );
    }
}
