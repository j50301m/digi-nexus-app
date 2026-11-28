//! EX3-043 Entmon（エントモン） — Digimon / Green / Lv.5 / DP 8000 / play cost 8 / Ultimate / Virus / [Vegetation].
//! Digivolve: Green Lv.4: Cost 4.
//! [Effect] ＜Digisorption -3＞ (When one of your Digimon digivolves into this card from your hand,
//!            you may suspend 1 of your Digimon to reduce the digivolution cost by 3.)
//!          [When Digivolving] If you have 2 or more suspended Digimon in play, unsuspend this Digimon.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: §16-10.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_043::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex3_043::SUSPEND_PICK;

fn digisorption_3(ctx: &IncomingDigivolutionCtx) -> RunResult {
    digisorption(ctx, 3, &SUSPEND_GATE, &SUSPEND_PICK)
}

/// `[When Digivolving]`: if you have 2+ suspended Digimon in play, unsuspend this Digimon.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If you have 2 or more suspended Digimon in play" — the controller's suspended field Digimon
    // (Entmon itself counts if it inherited a suspended source).
    if ctx
        .all_digimons(Filter::your_digimon().suspended(true))
        .len()
        < 2
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-043",
    name: "エントモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    // §16-10 ＜Digisorption -3＞ detection icon (presence-only; behaviour = `WouldDigivolve`).
    properties: &[Property::Digisorption(-3)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you have 2 or more suspended Digimon in play, unsuspend this Digimon.",
                "【進化時】レスト状態の自分のデジモンが2体以上いるとき、このデジモンをアクティブにする。",
                "【進化時】場上存在我方休息狀態的數碼寶貝2隻以上時，此數碼寶貝置為活動狀態。",
                "【进化时】当我方场上存在2只或更多处于休息状态的数码宝贝时，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Digisorption -3＞ (When one of your Digimon digivolves into this card from your hand, you may suspend 1 of your Digimon to reduce the digivolution cost by 3.)",
                "≪吸収進化-3≫（手札のこのカードに進化するとき、自分のデジモン1体をレストさせることで、支払う進化コスト-3）",
                "《吸收進化-3》（進化為手牌中這張卡片時，使我方1隻數碼寶貝休息，並耗費進化消耗值-3）",
                "《吸收进化-3》（当将要进化成手牌中的此卡牌时，可将我方的1只数码宝贝转换为休息状态，并使需支付的进化费用-3）",
            ),
        },
    ],
    effects: &[
        Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| digisorption_3(ctx),
        }),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // ＜Digisorption -3＞ icon present.
    #[test]
    fn digisorption_icon_present() {
        assert!(CARD.properties.contains(&Property::Digisorption(-3)));
    }

    // Box coverage: [WouldDigivolve] ＜Digisorption -3＞ (effect[0]) — the sibling tests
    // both decline every gate (Bool(false)), so the box ran but never produced a Prevent op; this
    // ACCEPTS the gate and pays the suspend cost.
    #[test]
    fn would_digivolve_digisorption_reduces_cost_by_suspending() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G4"], false));
        g.players[0].battle.push(inst(2, &["T-OTH"], false)); // the ＜Digisorption＞ suspend cost
        g.players[0].hand = vec!["EX3-043".into()];
        g.players[0].deck = vec!["T-G4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the digisorption gate
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.memory,
            10 - 1,
            "line cost 4 − ＜Digisorption -3＞ = 1 paid"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the suspend cost was paid on the OTHER Digimon"
        );
    }

    // [When Digivolving]: with 2 already-suspended own Digimon in play, digivolving into Entmon (from
    // a SUSPENDED source, so Entmon itself is suspended) unsuspends Entmon.
    #[test]
    fn when_digivolving_unsuspends_self_with_two_suspended() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // The digivolve target: a SUSPENDED Lv.4 source → Entmon inherits suspended (counts as #2).
        g.players[0].battle.push(inst(1, &["T-G4"], true));
        // One more already-suspended own Digimon (#1).
        g.players[0].battle.push(inst(2, &["T-OTH"], true));
        g.players[0].hand = vec!["EX3-043".into()];
        g.players[0].deck = vec!["T-G4".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        let entmon = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Entmon on field");
        assert_eq!(entmon.stack_top().map(String::as_str), Some("EX3-043"));
        assert!(
            !entmon.suspended,
            "Entmon unsuspended itself (2+ suspended Digimon in play)"
        );
    }

    // With fewer than 2 suspended Digimon, the box does nothing (Entmon stays suspended).
    #[test]
    fn when_digivolving_no_unsuspend_below_threshold() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // A SUSPENDED source → Entmon is the ONLY suspended Digimon (count 1 < 2).
        g.players[0].battle.push(inst(1, &["T-G4"], true));
        g.players[0].battle.push(inst(2, &["T-OTH"], false)); // unsuspended → does not count
        g.players[0].hand = vec!["EX3-043".into()];
        g.players[0].deck = vec!["T-G4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "only 1 suspended Digimon → Entmon stays suspended"
        );
    }
}
