//! BT11-052 Tyrannomon（ティラノモン） — Green/Red Digimon, Lv.4, DP 5000, play cost 5, Champion, [Dinosaur], Data.
//! Digivolve: Green/Red Lv.3: Cost 3.
//! Effect: [On Play][When Digivolving] You may play 1 Tamer card with a play cost of 3 or less from
//!         your hand without paying the cost.
//! Inherited: [Your Turn] While you have a Tamer in play, this Digimon gets +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_052::PLAY_TAMER_GATE;

/// "a Tamer card with a play cost of 3 or less" — the free-play candidate (hand only).
fn cheap_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && d.is_play_cost_at_most(3)
}

fn play_cheap_tamer(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], cheap_tamer, &PLAY_TAMER_GATE)
}

/// inherited [Your Turn]: a Tamer of any colour in play → +2000 DP to the carrier.
fn while_tamer_dp_2000_condition(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT11-052",
    name: "ティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] You may play 1 Tamer card with a play cost of 3 or less from your hand without paying the cost.",
            "【登場時】【進化時】自分の手札から、登場コスト3以下のテイマーカード1枚をコストを支払わずに登場できる。",
            "【登場時】【進化時】從我方手牌中，1張登場消耗值3以下的馴獸師卡不需耗費消耗值即可登場。",
            "【登场时】【进化时】可以从我方的手牌中，不支付费用登场1张登场费用不高于3的驯兽师卡牌。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_cheap_tamer(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_cheap_tamer(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: while_tamer_dp_2000_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CHEAP_TAMER: CardDef = CardDef {
        number: "T-CT",
        name: "Cheaptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EXP_TAMER: CardDef = CardDef {
        number: "T-ET",
        name: "Exptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: play a cost-3 Tamer from hand for free (gate yes → pick it).
    #[test]
    fn on_play_plays_cheap_tamer_free() {
        let reg = Registry::new(vec![&CARD, &CHEAP_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-052".into(), "T-CT".into()];
        let before = crate::memory_from(&g, 0); // 10, before any cost
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CT")),
            "the cost-3 Tamer was played"
        );
        // The Tamer was played for FREE — the only memory spent is Tyrannomon's own play cost (5); the
        // free Tamer play does NOT deduct its cost on top. (`committed()` is the pre-action state while
        // a decision is pending, so the spend is asserted on the FINAL resolved state.)
        assert_eq!(
            before - crate::memory_from(c, 0),
            5,
            "only Tyrannomon's cost paid; Tamer was free"
        );
    }

    // A cost-4 Tamer is NOT a candidate → the gate is never offered (no candidate).
    #[test]
    fn expensive_tamer_not_a_candidate() {
        let reg = Registry::new(vec![&CARD, &EXP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-052".into(), "T-ET".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no cost-≤3 Tamer → no prompt, resolves immediately"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ET")),
            "the cost-4 Tamer was not played"
        );
    }

    // inherited [Your Turn] +2000 DP with a Tamer in play.
    #[test]
    fn inherited_plus_2000_with_tamer() {
        let reg = Registry::new(vec![&CARD, &CHEAP_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0].battle.push(inst(1, &["BT11-052", "T-FILL"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000,
            "no Tamer → base only"
        );
        g.players[0].battle.push(inst(2, &["T-CT"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000 + 2000,
            "+2000 with a Tamer"
        );
    }

    // effects[1] [When Digivolving]: digivolving into Tyrannomon shares the same body.
    #[test]
    fn when_digivolving_plays_cheap_tamer_free() {
        static SRC3G: CardDef = CardDef {
            number: "T-SRC3G",
            name: "Src3g",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3G, &CHEAP_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC3G"]));
        g.players[0].hand = vec!["BT11-052".into(), "T-CT".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CT")),
            "the cost-3 Tamer was played via the [When Digivolving] box"
        );
    }

    #[test]
    fn two_single_colour_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 3)
        );
    }
}
