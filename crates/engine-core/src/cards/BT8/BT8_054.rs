//! BT8-054 Pistmon（ピストモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Vegetation], Virus.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: ＜Digisorption -2＞ (When one of your Digimon digivolves into this card from your hand, you
//!         may suspend 1 of your Digimon to reduce the memory cost of the digivolution by 2.)
//! Inherited: [All Turns] This Digimon gets +1000 DP for each of your other suspended Digimon.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_054::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt8_054::SUSPEND_PICK;

fn digisorption_2(ctx: &IncomingDigivolutionCtx) -> RunResult {
    digisorption(ctx, 2, &SUSPEND_GATE, &SUSPEND_PICK)
}

pub static CARD: CardDef = CardDef {
    number: "BT8-054",
    name: "ピストモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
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
    // ＜Digisorption -2＞ detection icon (presence-only; behaviour = `WouldDigivolve`).
    properties: &[Property::Digisorption(-2)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: None,
        text: PromptText::new(
            "＜Digisorption -2＞ (When one of your Digimon digivolves into this card from your hand, you may suspend 1 of your Digimon to reduce the memory cost of the digivolution by 2.)",
            "≪吸収進化-2≫（自分のデジモンが手札のこのカードに進化するとき、自分のデジモン1体をレストさせることで、支払う進化コスト-2）",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_matching(
                    InstanceFilter::your_digimon()
                        .suspended(true)
                        .exclude(pctx.self_iid.clone()),
                )
                .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    // A Lv.6 carrier to bury Pistmon so its `ActiveAt::Inherited` box becomes live.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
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

    // N1 pool-3: digivolving G4 → Pistmon (this card, in hand) opens ＜Digisorption -2＞; suspending
    // another Digimon pays 3 − 2 = 1 of the printed line.
    #[test]
    fn digisorption_window_reduces_by_two_when_paid() {
        let reg = Registry::new(vec![&CARD, &G4, &OTHER, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-G4"], false)); // the digivolving source
        g.players[0].battle.push(inst(2, &["T-OTHER"], false)); // the suspend-cost target
        g.players[0].hand = vec!["BT8-054".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "3 − 2 = 1 paid");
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
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT8-054"),
            "digivolved into Pistmon"
        );
    }

    // §15-7-2: declining the optional ＜Digisorption＞ pays the full printed cost.
    #[test]
    fn declining_pays_full_cost() {
        let reg = Registry::new(vec![&CARD, &G4, &OTHER, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-G4"], false));
        g.players[0].battle.push(inst(2, &["T-OTHER"], false));
        g.players[0].hand = vec!["BT8-054".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.committed().memory, 10 - 3, "full printed line cost 3");
    }

    // Inherited: a Digimon carrying Pistmon gets +1000 per other suspended Digimon (shared body).
    // The box is `ActiveAt::Inherited`, so Pistmon must be a digivolution card UNDER a carrier
    // (a naked Pistmon on top scans as `ActiveAt::Top` and the inherited persistent never applies).
    #[test]
    fn inherited_other_suspended_dp() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["BT8-054", "T-TOP"], false)); // TOP (8000) over Pistmon
        g.players[0].battle.push(inst(2, &["T-OTHER"], true)); // 1 other suspended
        g.players[0].battle.push(inst(3, &["T-OTHER"], true)); // 2 other suspended
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 8000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000 + 2000,
            "8000 + 1000 × 2 other suspended"
        );
    }
}
