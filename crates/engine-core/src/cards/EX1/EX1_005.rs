//! EX1-005 Tyrannomon（ティラノモン） — Red Digimon, Lv.4, DP 4000, play cost 5, Champion, Data, [Dinosaur].
//! Digivolve: Red/Green Lv.3: Cost 2.
//! Effect: [When Digivolving] If you don't have a [Taiga] card in play, you may play one from your
//!         hand without paying its memory cost.
//!         [Your Turn] This Digimon is also treated as green.
//! Inherited: [Your Turn] While this Digimon has [Tyrannomon] in its name, it gets +2000 DP.
//! Security: (none)
//!
//! Q&A references: Q3193, Q3194.

use crate::card_query::catalog::ex1_005 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_005::PLAY_TAIGA_GATE;

/// The card NAMED [Taiga] (§2-3-1-2).
fn is_taiga(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// "you have a [Taiga] card in play" — any battle-area card whose EFFECTIVE name is [Taiga].
fn controls_taiga(ctx: &Ctx) -> bool {
    ctx.game
        .battle(ctx.controller)
        .any(|i| ctx.matches_name(&i.iid(), &query::NAME_EXACT_1))
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    if controls_taiga(ctx) {
        return Ok(Outcome::Nothing); // "If you don't have a [Taiga] card in play"
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_taiga, &PLAY_TAIGA_GATE)
}
/// Inherited `[Your Turn]`: +2000 DP while the recipient's effective name contains "Tyrannomon".
fn inherited_tyrannomon_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|card| query::PRINTED_1.matches(&card))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-005",
    name: "ティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    // "Red/Green Lv.3" — two alternative single-colour lines (OR), not a single dual-colour source.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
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
        },
        DigivolveReq {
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
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If you don't have a [Taiga] card in play, you may play one from your hand without paying its memory cost.",
            "【進化時】自分の「タイガ」がいないとき、自分の手札から、「タイガ」1枚をコストを支払わずに登場できる。",
            "【進化時】場上不存在我方的「大河」時，從我方手牌中，1張「大河」不需耗費消耗值即可登場。",
            "【进化时】当我方的场上不存在“大河”时，可以从我方的手牌中不支付费用登场1张“大河“。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::AddColor(Color::Green)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: inherited_tyrannomon_dp_condition,
                grants: &[Modifier::Dp(2000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A red Lv.3 source that digivolves into EX1-005.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAIGA: CardDef = CardDef {
        number: "T-TAIGA",
        name: "タイガ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A recipient carrying EX1-005 as an inherited card, named to (mis)match "Tyrannomon".
    static METAL_TYRANNO: CardDef = CardDef {
        number: "T-MTYR",
        name: "メタルティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static PLAINMON: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] Tyrannomon is treated as green on the field (Q3193: enables a green digivolve).
    #[test]
    fn treated_as_green_on_your_turn_only() {
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX1-005"]));
        assert!(
            crate::effective_colors(&g, &reg, 1).contains(&Color::Green),
            "your turn ⇒ also green"
        );
        g.turn = 1; // opponent's turn
        assert!(
            !crate::effective_colors(&g, &reg, 1).contains(&Color::Green),
            "not your turn ⇒ NOT green"
        );
    }

    // Inherited [Your Turn]: +2000 DP only while the recipient is named [Tyrannomon].
    #[test]
    fn inherited_dp_gated_on_tyrannomon_name() {
        let reg = Registry::new(vec![&CARD, &METAL_TYRANNO, &PLAINMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX1-005", "T-MTYR"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 8000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "MetalTyrannomon (6000) + 2000 while named [Tyrannomon] on your turn"
        );
        g.players[0].battle.clear();
        g.players[0].battle.push(inst(2, &["EX1-005", "T-PLAIN"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            6000,
            "a non-[Tyrannomon] recipient gets no inherited DP"
        );
    }

    // [When Digivolving] with no [Taiga] in play + a [Taiga] in hand → free play via the gate.
    #[test]
    fn when_digivolving_plays_taiga_free() {
        let reg = Registry::new(vec![&CARD, &SRC, &TAIGA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX1-005".into(), "T-TAIGA".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(true)),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("T-TAIGA")),
            "Taiga was played for free on digivolve"
        );
    }

    // [When Digivolving] with a [Taiga] ALREADY in play → the gate never offers.
    #[test]
    fn when_digivolving_skips_if_taiga_in_play() {
        let reg = Registry::new(vec![&CARD, &SRC, &TAIGA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].battle.push(inst(2, &["T-TAIGA"])); // already in play
        g.players[0].hand = vec!["EX1-005".into(), "T-TAIGA".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            assert!(
                !matches!(
                    e.decision().map(|d| d.kind.selection_kind().clone()),
                    Some(DecisionKind::YesNo)
                ),
                "a [Taiga] already in play ⇒ no free-play gate"
            );
            r = e.answer_choice(Answer::Indices(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TAIGA"),
            "the hand Taiga stays put"
        );
    }
}
