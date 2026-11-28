//! BT3-054 Blossomon（ブロッサモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Vegetation], Data.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: ＜Digisorption -3＞ (When one of your Digimon digivolves into this card from your hand,
//!         you may suspend 1 of your Digimon to reduce the memory cost of the digivolution by 3.)
//! Inherited: (none)
//! Security: (none)
//!
//! - N1 pool-3: ＜Digisorption -N＞ is printed on the card being digivolved INTO, so it
//!   lives as a `When::WouldDigivolve` effect scanned OFF-FIELD on the in-hand `into` card
//!   (`Sim::poll_would_digivolve` pool-3). The shared `common::digisorption` helper gates on
//!   `Ctx::digivolving_into_this_card`,
//!   pays the §15-7 "suspend 1 of your Digimon" cost, and contributes
//!   `Replace::ReduceDigivolveCost(3)` (SUM across responders, floored 0 §1-3-9). Identical to
//!   BT2-045 Argomon / BT3-056 Ceresmon (minus Ceresmon's NEW-7 opponent-suspend widen).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_054::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt3_054::SUSPEND_PICK;

fn digisorption_3(ctx: &IncomingDigivolutionCtx) -> RunResult {
    digisorption(ctx, 3, &SUSPEND_GATE, &SUSPEND_PICK)
}

pub static CARD: CardDef = CardDef {
    number: "BT3-054",
    name: "ブロッサモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    // M4: ＜Digisorption -3＞ detection icon (presence-only; behaviour = `WouldDigivolve`).
    properties: &[Property::Digisorption(-3)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: None,
        text: PromptText::new(
            "＜Digisorption -3＞ (When one of your Digimon digivolves into this card from your hand, you may suspend 1 of your Digimon to reduce the memory cost of the digivolution by 3.)",
            "≪吸収進化-3≫（自分のデジモンが手札のこのカードに進化するとき、自分のデジモン1体をレストさせることで、支払う進化コストを-3する）",
            "《吸收進化-3》（將我方的數碼寶貝進化為手牌中這張卡片時，使我方1隻數碼寶貝休息，並耗費進化消耗值-3）",
            "《吸收进化-3》（当我方数码宝贝将要进化成手牌中的此卡牌时，可将我方的1只数码宝贝转换为休息状态，并使需支付的进化费用-3）",
        ),
    }],
    effects: &[Effect::hand_digivolution(IncomingDigivolutionBox {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| digisorption_3(ctx),
    })],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.4 source the player digivolves into Blossomon.
    static G4: CardDef = CardDef {
        number: "T-G4",
        name: "Greenfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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
        Registry::new(vec![&CARD, &G4, &OTHER, &FILLER])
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

    // N1 pool-3: digivolving G4 → Blossomon (this card, in hand) opens the ＜Digisorption -3＞
    // window; suspending another Digimon pays 3 − 3 = 0 of the printed line.
    #[test]
    fn digisorption_window_reduces_by_three_when_paid() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-G4"], false)); // the digivolving source
        g.players[0].battle.push(inst(2, &["T-OTHER"], false)); // the suspend-cost target
        g.players[0].hand = vec!["BT3-054".into()];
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
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10, "3 − 3 = 0 paid");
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
            Some(Some("BT3-054")),
            "digivolved into Blossomon"
        );
    }

    // §15-7-2: declining the optional ＜Digisorption＞ pays the full printed cost.
    #[test]
    fn declining_pays_full_cost() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-G4"], false));
        g.players[0].battle.push(inst(2, &["T-OTHER"], false));
        g.players[0].hand = vec!["BT3-054".into()];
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
        assert_eq!(c.memory, 10 - 3, "full printed line cost 3");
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
