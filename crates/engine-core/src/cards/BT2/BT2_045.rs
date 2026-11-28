//! BT2-045 Argomon（アルゴモン） — Green Digimon, Lv.4, DP 5000, play cost 6, Adult, [Mutant], Virus.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: ＜Digisorption -2＞ (When one of your Digimon digivolves into this card from your
//!         hand, you may suspend 1 of your Digimon to reduce the memory cost of the
//!         digivolution by 2.)
//! Inherited: (none)
//! Security: (none)
//!
//! - N1 pool-3: ＜Digisorption -N＞ is printed on the card being digivolved INTO, so
//!   it lives as a `When::WouldDigivolve` effect scanned OFF-FIELD on the in-hand `into` card
//!   (`Sim::poll_would_digivolve` pool-3). The `run` gates `Ctx::digivolving_into_this_card` (the
//!   card text reads "digivolves INTO THIS CARD"), `[Your Turn]`-implicit via the digivolve
//!   being the controller's action, then pays the §15-7 "suspend 1 of your Digimon" cost and
//!   contributes `Replace::ReduceDigivolveCost(2)` (SUM across responders, floored 0 §1-3-9).
//!   §15-7-2: declining the optional "you may" pays nothing and reduces nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_045::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt2_045::SUSPEND_PICK;

fn digisorption_2(ctx: &IncomingDigivolutionCtx) -> RunResult {
    digisorption(ctx, 2, &SUSPEND_GATE, &SUSPEND_PICK)
}

pub static CARD: CardDef = CardDef {
    number: "BT2-045",
    name: "アルゴモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::MUTANT],
    // M4: the ＜Digisorption -2＞ detection icon (so BT5-049/100 can find this card). The
    // behaviour is the `WouldDigivolve` effect below; the icon is presence-only (see `Property`).
    properties: &[Property::Digisorption(-2)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: None,
        text: PromptText::new(
            "＜Digisorption -2＞ (When one of your Digimon digivolves into this card from your hand, you may suspend 1 of your Digimon to reduce the memory cost of the digivolution by 2.)",
            "≪吸収進化-2≫（自分のデジモンが手札のこのカードに進化するとき、自分のデジモン1体をレストさせることで、支払う進化コストを-2する）",
            "《吸收進化-2》（將我方的數碼寶貝進化為手牌中這張卡片時，使我方1隻數碼寶貝休息，並耗費進化消耗值-2）",
            "《吸收进化-2》（当我方数码宝贝将要进化成手牌中的此卡牌时，可将我方的1只数码宝贝转换为休息状态，并使需支付的进化费用-2）",
        ),
    }],
    effects: &[Effect::hand_digivolution(IncomingDigivolutionBox {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| digisorption_2(ctx),
    })],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static G3: CardDef = CardDef {
        number: "T-G3",
        name: "Greenthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A second of the controller's Digimon to suspend as the cost.
    static OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &G3, &OTHER, &FILLER])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g
    }

    // N1 pool-3: digivolving G3 → Argomon (this card, in hand) opens the ＜Digisorption -2＞
    // window printed on the IN-HAND target; suspending another Digimon pays 2 − 2 = 0... no, the
    // printed line is cost 2, so 2 − 2 = 0 paid, and the suspended Digimon is rotated.
    #[test]
    fn digisorption_window_reduces_by_two_when_paid() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-G3"], false)); // the digivolving source
        g.players[0].battle.push(inst(2, &["T-OTHER"], false)); // the suspend-cost target
        g.players[0].hand = vec!["BT2-045".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(SUSPEND_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        // Pick the OTHER Digimon (iid 2) to suspend.
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10, "2 − 2 = 0 paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the chosen Digimon was suspended as the cost"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack_top().map(String::as_str)),
            Some(Some("BT2-045")),
            "digivolved into Argomon"
        );
    }

    // N1 pool-3 identity: ＜Digisorption＞ reads "digivolves into THIS CARD from your hand" — this
    // COPY, not this card number. A second Argomon already on the field can never be the hand card
    // being digivolved into, so it must not open a window of its own: the player is asked to suspend
    // ONE Digimon, not two (the memory floor at 0 hides a doubled reduction; the second suspend
    // prompt does not).
    //
    //  the field copy is not collected at all — its box is `ActiveAt::Hand`, which the
    // on-field sweeps cannot produce — so this pins the board result, not the gate that used to be
    // the only thing separating the two copies.
    #[test]
    fn field_copy_opens_no_second_window() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-G3"], false)); // the digivolving source
        g.players[0].battle.push(inst(2, &["T-OTHER"], false)); // the suspend-cost target
        g.players[0].battle.push(inst(3, &["BT2-045"], false)); // a SECOND Argomon, already on field
        g.players[0].hand = vec!["BT2-045".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::Idle,
            "one ＜Digisorption＞ window, not two"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .filter(|i| i.suspended)
                .count(),
            1,
            "exactly one Digimon suspended as the cost"
        );
    }

    // §15-7-2: declining the optional ＜Digisorption＞ pays the full printed cost.
    #[test]
    fn declining_pays_full_cost() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-G3"], false));
        g.players[0].battle.push(inst(2, &["T-OTHER"], false));
        g.players[0].hand = vec!["BT2-045".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "full printed line cost 2");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "nothing suspended on decline"
        );
    }
}
