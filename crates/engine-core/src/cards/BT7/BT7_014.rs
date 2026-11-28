//! BT7-014 Aldamon（アルダモン） — Red Digimon, Lv.5, DP 8000, play cost 8, Hybrid, [Hybrid]/[Wizard], Variable.
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: When one of your Digimon with a Tamer card in its digivolution cards digivolves into this
//!         card in your hand, reduce the memory cost of the digivolution by 2.
//!         [When Digivolving] If a card with [Hybrid] in its traits is in this Digimon's digivolution
//!         cards, this Digimon gets +4000 DP for the turn.
//! Inherited: [Your Turn] While this Digimon has [Hybrid] or [Ten Warriors] in its traits, it
//!            doesn't activate [Security] effects on Option cards it checks.
//! Security: (none)
//!
//! Q&A references: Q1516.

use crate::card_query::catalog::bt7_014 as query;
use crate::cards::prelude::*;

/// "[Hybrid] or [Ten Warriors] in its traits" — the inherited-persistent / +4000 gate. [Hybrid] =
/// the ＜Hybrid＞ form (or a literal "Hybrid" trait); [Ten Warriors] = a trait string.
fn hybrid_or_ten_warriors(d: &impl CardTraits) -> bool {
    d.matches_trait(&query::TRAIT_EXACT_1)
        || (crate::card_query::catalog::bt7_014::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt7_014::TRAIT_EXACT_2.matches(&d))
}

/// Whether instance `iid` has a Tamer card among its digivolution cards (the under-stack — every
/// stack card below the top). Reads PRINTED card types only (no-panic / off-field safe).
fn source_has_tamer_under(ctx: &Ctx, iid: Iid) -> bool {
    ctx.game.instance(&iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| d.printed_card_type() == CardType::Tamer)
    })
}

/// Whether instance `iid` has a [Hybrid] card among its digivolution cards (the under-stack).
fn self_has_hybrid_under(ctx: &Ctx, iid: Iid) -> bool {
    ctx.game.instance(&iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| crate::card_query::catalog::bt7_014::TRAIT_EXACT_1.matches(&d))
    })
}

fn would_digivolve_reduce(ctx: &IncomingDigivolutionCtx) -> RunResult {
    if !ctx
        .digivolving_digimon_sources()
        .iter()
        .any(|source| source_has_tamer_under(ctx, source.clone()))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(2)))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !self_has_hybrid_under(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 4000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-014",
    name: "アルダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    // `form: Form::Hybrid` → `base_traits` derives the "Hybrid" trait (single
    // source), so "[Hybrid] in its traits" matches without listing it in `traits` here.
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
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
                "[When Digivolving] If a card with [Hybrid] in its traits is in this Digimon's digivolution cards, this Digimon gets +4000 DP for the turn.",
                "【進化時】このデジモンの進化元に、特徴に「ハイブリッド体」を持つカードがあるとき、このターンの間、このデジモンのDPを+4000する。",
                "【進化時】此數碼寶貝的進化元中，有擁有「混合體」特徵的卡片時，在這個回合，此數碼寶貝的DP值+4000。",
                "【进化时】当此数码宝贝的进化源中存在拥有“混合体”特征的卡牌时，本回合中，此数码宝贝的DP+4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When one of your Digimon with a Tamer card in its digivolution cards digivolves into this card in your hand, reduce the memory cost of the digivolution by 2.",
                "進化元にテイマーカードを持つ自分のデジモンが手札のこのカードに進化するとき、支払う進化コストを-2する。",
                "進化元中持有馴獸師卡的我方數碼寶貝進化成手牌中這張卡片時，耗費進化消耗值-2。",
                "当我方进化源中持有驯兽师卡牌的数码宝贝将要进化成手牌中的此卡牌时，需支付的进化费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_digivolve_reduce(ctx),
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| pctx.this_card().is_some_and(|d| hybrid_or_ten_warriors(&d)),
            grants: &[Modifier::SuppressCheckedOptionSecurity],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.4 red source. Its stack will hold a Tamer under-card in the reducer test.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Hybrid]-form card to sit under Aldamon for the +4000 test.
    static HYBRID_UNDER: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Ten Warriors]-trait top card for the inherited-persistent test.
    static TEN_WARRIORS_TOP: CardDef = CardDef {
        number: "T-TW",
        name: "TenWarriormon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::TEN_WARRIORS],
        ..CardDef::EMPTY
    };
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Ultimate,
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// Drive a digivolve from hand into Aldamon onto source iid 1 and return the memory PAID.
    /// `source_stack` = the stack of iid 1 BEFORE digivolving (top must be the Lv.4 red source).
    fn digivolve_cost_paid(source_stack: &[&str]) -> i32 {
        let reg = Registry::new(vec![&CARD, &SRC, &RED_TAMER, &HYBRID_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, source_stack));
        g.players[0].hand = vec!["BT7-014".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "digivolve resolved");
        start - crate::memory_from(e.committed(), 0)
    }

    // The source has a Tamer in its digivolution cards ⇒ the printed cost 3 is reduced by 2 = 1.
    #[test]
    fn reduces_cost_when_source_has_tamer_under() {
        // iid 1: a Tamer under the Lv.4 red top (the Tamer became a digivolution card earlier).
        assert_eq!(
            digivolve_cost_paid(&["T-RTMR", "T-SRC"]),
            1,
            "3 − 2 (Tamer under the source)"
        );
    }

    // No Tamer under the source ⇒ no reduction (full printed cost 3).
    #[test]
    fn no_reduction_without_tamer_under() {
        assert_eq!(
            digivolve_cost_paid(&["T-SRC"]),
            3,
            "no Tamer under ⇒ full cost 3"
        );
    }

    // [When Digivolving] +4000 when a [Hybrid] card is among Aldamon's digivolution cards.
    #[test]
    fn when_digivolving_plus_4000_with_hybrid_under() {
        let reg = Registry::new(vec![&CARD, &SRC, &HYBRID_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        // iid 1: a [Hybrid] card under the Lv.4 red top → after digivolving into Aldamon, the Hybrid
        // card is in Aldamon's digivolution cards.
        g.players[0].battle.push(stack_of(1, &["T-HYB", "T-SRC"]));
        g.players[0].hand = vec!["BT7-014".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // Aldamon base 8000 + 4000 (a [Hybrid]-form card is among its digivolution cards).
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            8000 + 4000,
            "+4000 with Hybrid under"
        );
    }

    // [When Digivolving]: no [Hybrid] among the digivolution cards ⇒ no buff.
    #[test]
    fn when_digivolving_no_buff_without_hybrid_under() {
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-SRC"])); // no Hybrid under
        g.players[0].hand = vec!["BT7-014".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            8000,
            "no Hybrid under ⇒ no buff"
        );
    }

    // Inherited persistent: while the carrier's top has [Hybrid] (form) OR [Ten Warriors] (trait) on
    // YOUR turn, it confers SuppressCheckedOptionSecurity; a plain top does not.
    #[test]
    fn inherited_suppress_with_hybrid_or_ten_warriors() {
        let reg = Registry::new(vec![&CARD, &HYBRID_UNDER, &TEN_WARRIORS_TOP, &PLAIN_TOP]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 5;
        // iid 1: Aldamon under a [Hybrid]-FORM top.
        g.players[0].battle.push(stack_of(1, &["BT7-014", "T-HYB"]));
        // iid 2: Aldamon under a [Ten Warriors]-TRAIT top.
        g.players[0].battle.push(stack_of(2, &["BT7-014", "T-TW"]));
        // iid 3: Aldamon under a plain (non-Hybrid, non-Ten-Warriors) top.
        g.players[0]
            .battle
            .push(stack_of(3, &["BT7-014", "T-PLAIN"]));
        crate::persistent_test_support::assert_security_suppressed(&g, &reg, 1, true);
        crate::persistent_test_support::assert_security_suppressed(&g, &reg, 2, true);
        crate::persistent_test_support::assert_security_suppressed(&g, &reg, 3, false);
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::SuppressCheckedOptionSecurity)
        );
        assert!(
            crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::SuppressCheckedOptionSecurity)
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 3)
                .contains(&Modifier::SuppressCheckedOptionSecurity)
        );
    }

    // [Your Turn]: off on the opponent's turn.
    #[test]
    fn inherited_suppress_off_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HYBRID_UNDER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.players[0].battle.push(stack_of(1, &["BT7-014", "T-HYB"]));
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::SuppressCheckedOptionSecurity)
        );
    }
}
