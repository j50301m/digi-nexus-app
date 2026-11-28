//! BT12-062 Greymon（グレイモン） — Black/Red Digimon, Lv.4, DP 5000, play cost 5, Champion, Vaccine, [Dinosaur].
//! Digivolve: Black Lv.3: Cost 3.
//! [Effect] [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/[Agumon] in name
//!          [When Digivolving] If you don't have a Tamer with [Tai Kamiya] in its name in play, you
//!            may play 1 Tamer card with [Tai Kamiya] in its name from your hand without paying the cost.
//! [Inherited] [All Turns] While this Digimon has [Greymon] or [Omnimon] in its name, it gets +1000 DP.
//! [Security] (none)

use crate::card_query::catalog::bt12_062 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_062::PLAY_TAI_GATE;

/// "a Tamer with [Tai Kamiya] in its name."
fn tai_tamer(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.matches_name(&query::NAME_CONTAINS_1)
}

/// Whether the controller has a [Tai Kamiya] Tamer in play.
fn controls_tai(ctx: &Ctx) -> bool {
    ctx.game
        .battle(ctx.controller)
        .any(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| tai_tamer(&d)))
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    // "If you don't have a Tamer with [Tai Kamiya] in its name in play" — board gate first.
    if controls_tai(ctx) {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |card| (tai_tamer)(&card),
        &PLAY_TAI_GATE,
    )
}

fn inherited_greymon_omnimon_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-062",
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 2 from a Lv.3 w/[Agumon] in name.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("アグモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If you don't have a Tamer with [Tai Kamiya] in its name in play, you may play 1 Tamer card with [Tai Kamiya] in its name from your hand without paying the cost.",
            "【進化時】名称に「八神太一」を含む自分のテイマーがいないとき、自分の手札から、名称に「八神太一」を含むテイマーカード1枚をコストを支払わずに登場できる。",
            "【進化時】場上不存在我方名稱包含「八神太一」的馴獸師時，從我方手牌中，1張名稱包含「八神太一」的馴獸師卡不需耗費消耗值即可登場。",
            "【进化时】当我方场上不存在名称中包含“八神太一”的驯兽师时，可以从我方的手牌中，不支付费用登场1张名称中包含“八神太一”的驯兽师卡牌。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_greymon_omnimon_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static AGUMON: CardDef = CardDef {
        number: "T-AG",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAI: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn agumon_name_digivolve_line_present() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert_eq!(CARD.digivolve[1].name, Some("アグモン"));
        assert_eq!(CARD.digivolve[1].level, Some(3));
        assert_eq!(CARD.digivolve[1].cost, 2);
    }

    // [When Digivolving] with no Tai in play: play a Tai Kamiya Tamer from hand for free.
    #[test]
    fn digivolving_plays_tai_when_none_in_play() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &TAI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-AG"])); // an [Agumon] base (Lv.3)
        g.players[0].hand = vec!["BT12-062".into(), "T-TAI".into()];
        g.players[0].deck = vec!["T-AG".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // T-AG matches BOTH digivolve lines (Black Lv.3 cost 3 / Lv.3 w/[Agumon] cost 2) →
                // the engine asks which cost line; pick line 0.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The gated play's mandatory [Tai Kamiya] pick is a ChooseCards.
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAI")),
            "Tai played free"
        );
    }

    // [When Digivolving] with a Tai already in play: the clause is skipped (no prompt).
    #[test]
    fn digivolving_skips_when_tai_already_in_play() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &TAI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-AG"]));
        g.players[0].battle.push(inst(2, &["T-TAI"])); // a Tai already in play
        g.players[0].hand = vec!["BT12-062".into(), "T-TAI".into()];
        g.players[0].deck = vec!["T-AG".into(); 3];
        let mut e = Engine::new(g, &reg);
        // The only decision is the digivolve-line ChooseMode (T-AG matches both lines); the [When
        // Digivolving] gate then fails (a [Tai Kamiya] is already in play) so the play clause is
        // skipped — no yes/no, no card pick.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // No other decision should arise — the play clause is gated off.
                other => panic!("unexpected decision after the gate fails: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TAI".to_string()),
            "the spare Tai stayed in hand"
        );
    }

    // inherited [All Turns]: a [Greymon]-name carrier gets +1000 DP.
    #[test]
    fn inherited_plus_1000_while_name() {
        static OMNIMON: CardDef = CardDef {
            number: "T-OM",
            name: "オメガモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(13),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OMNIMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-062", "T-OM"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 14000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            14000,
            "13000 + 1000 from the inherited buff"
        );
    }
}
