//! BT7-075 Rhihimon（ライヒモン） — Purple Digimon, Lv.5, DP 7000, play cost 7, Hybrid, [Warrior], Variable.
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: When one of your Digimon with a Tamer card in its digivolution cards digivolves into this
//!         card in your hand, reduce the memory cost of the digivolution by 2.
//!         [On Deletion] If a card with [Hybrid] in its traits is in this Digimon's digivolution
//!         cards, you may play 1 purple Tamer card from your trash without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1641, §1-3-9.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_075::ON_DEL_GATE;

/// "1 purple Tamer card" in the trash.
fn purple_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Purple)
}

/// Whether the battle-area instance `iid` has a TAMER card among its digivolution cards (any card
/// below the top, §4-3-2). A Tamer placed in the digivolution cards (e.g. a Spirit Evolution onto a
/// Tamer) keeps `card_type == Tamer` (Q1159).
fn has_tamer_in_digivolution_cards(ctx: &Ctx, iid: Iid) -> bool {
    ctx.game.instance(&iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| d.printed_card_type() == CardType::Tamer)
    })
}

/// N1 pool-3: when one of YOUR Digimon WITH A TAMER in its digivolution cards would digivolve INTO
/// this card (in hand), reduce the cost by 2 (unconditional).
fn would_digivolve_discount(ctx: &IncomingDigivolutionCtx) -> RunResult {
    if !ctx
        .digivolving_digimon_sources()
        .iter()
        .any(|source| has_tamer_in_digivolution_cards(ctx, source.clone()))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(2)))
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    let has_hybrid_under = if let Some(iid) = ctx.self_iid.clone() {
        ctx.game.instance(&iid).is_some_and(|inst| {
            inst.under_cards(ctx.registry)
                .any(|(_, card)| crate::card_query::catalog::bt7_075::TRAIT_EXACT_1.matches(&card))
        })
    } else if let Some(Deletion {
        digivolution_cards, ..
    }) = ctx.event.single_deletion()
    {
        digivolution_cards.iter().any(|c| {
            ctx.registry
                .get(c)
                .is_some_and(|d| crate::card_query::catalog::bt7_075::TRAIT_EXACT_1.matches(&d))
        })
    } else {
        false
    };
    if !has_hybrid_under {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_tamer, &ON_DEL_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT7-075",
    name: "ライヒモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::WARRIOR],
    attribute: Attribute::Variable,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If a card with [Hybrid] in its traits is in this Digimon's digivolution cards, you may play 1 purple Tamer card from your trash without paying its memory cost.",
                "【消滅時】このデジモンの進化元に、特徴に「ハイブリッド体」を持つカードがあるとき、自分のトラッシュから、紫のテイマーカード1枚をコストを支払わずに登場できる。",
                "【消滅時】此數碼寶貝的進化元中，有擁有「混合體」特徵的卡片時，從我方廢卡區中，1張紫色馴獸師卡不需耗費消耗值即可登場。",
                "【消灭时】当此数码宝贝的进化源中存在拥有“混合体”特征的卡牌时，可以从我方的废弃区中，不支付费用登场1张紫色的驯兽师卡牌。",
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
            run: |ctx| would_digivolve_discount(ctx),
        }),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.4 source that already has a Tamer in its digivolution cards.
    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Basefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static PTAMER: CardDef = CardDef {
        number: "T-PTMR",
        name: "木村輝一",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A non-Tamer digivolution under-card (so the source has NO Tamer in its digivolution cards).
    static P3: CardDef = CardDef {
        number: "T-P3",
        name: "Purplethreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Hybrid]-trait Lv.4 under-card (for the [On Deletion] condition).
    static HYB4: CardDef = CardDef {
        number: "T-H4",
        name: "Hybridfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 9;
        g.next_iid = 50;
        g
    }

    /// Drive a digivolve of `source` (already on the field) into Rhihimon in hand; return memory PAID.
    fn digivolve_cost_paid(source_stack: &[&str], reg: &Registry) -> i32 {
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, source_stack)); // the digivolving source
        g.players[0].hand = vec!["BT7-075".into()];
        g.players[0].deck = vec!["T-B4".into()]; // §8-1-3 draw
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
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

    // N1 pool-3: a source WITH a Tamer in its digivolution cards digivolves into Rhihimon → cost
    // reduced by 2 (printed 3 → 1).
    #[test]
    fn reduces_cost_when_source_has_tamer_under() {
        let reg = Registry::new(vec![&CARD, &BASE4, &PTAMER]);
        // The source's stack: Tamer (digivolution card) then the Lv.4 top.
        assert_eq!(
            digivolve_cost_paid(&["T-PTMR", "T-B4"], &reg),
            1,
            "3 − 2 (Tamer under)"
        );
    }

    // N1 pool-3 identity: "into THIS card in your hand" is about THIS COPY, not this card NUMBER.
    // A second Rhihimon already on the field is not in anyone's hand, so its own printed reducer
    // must stay silent — only the in-hand copy being digivolved into may reduce, or the discount
    // applies TWICE (3 − 2 − 2, floored to 0).
    //
    // Made that structural: the box is `ActiveAt::Hand`, a scope the on-field sweeps
    // cannot produce, so the field copy below never enters the responder list. This pins the board
    // result; the keying itself is pinned by `sim::digivolve`'s
    // `a_hand_keyed_box_never_fires_from_the_board`.
    #[test]
    fn field_copy_does_not_reduce_for_the_in_hand_copy() {
        let reg = Registry::new(vec![&CARD, &BASE4, &PTAMER]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["T-PTMR", "T-B4"])); // the digivolving source
        g.players[0].battle.push(on_field(2, &["BT7-075"])); // a SECOND Rhihimon, already on field
        g.players[0].hand = vec!["BT7-075".into()];
        g.players[0].deck = vec!["T-B4".into()]; // §8-1-3 draw
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "a flat reducer asks nothing");
        assert_eq!(
            start - crate::memory_from(e.committed(), 0),
            1,
            "3 − 2 ONCE: the field copy's own reducer is not in play"
        );
    }

    // N1 pool-3 boundary: a source with NO Tamer in its digivolution cards → no reduction (full 3).
    #[test]
    fn no_reduction_without_tamer_under() {
        let reg = Registry::new(vec![&CARD, &BASE4, &P3]);
        assert_eq!(
            digivolve_cost_paid(&["T-P3", "T-B4"], &reg),
            3,
            "no Tamer under → full cost 3"
        );
    }

    // [On Deletion]: with a [Hybrid] under-card, play a purple Tamer from the trash for free.
    #[test]
    fn on_deletion_plays_purple_tamer_with_hybrid_under() {
        let reg = Registry::new(vec![&CARD, &HYB4, &PTAMER, &SELFDEL]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["T-H4", "BT7-075"])); // Rhihimon over a [Hybrid] card
        g.players[0].battle.push(on_field(2, &["T-SDEL"])); // the [Main] that deletes Rhihimon
        g.players[0].trash = vec!["T-PTMR".into()]; // the purple Tamer to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut gate_done = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!gate_done) {
                gate_done = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // delete Rhihimon
                }
                DecisionKind::YesNo if !gate_done => {
                    gate_done = true;
                    e.answer_choice(Answer::Bool(true)) // opt into the [On Deletion] play
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top() == Some(&"T-PTMR".to_string())),
            "the purple Tamer entered the battle area from the trash"
        );
    }

    // A [Main] Digimon whose effect deletes the controller's Rhihimon (to fire [On Deletion]).
    static SELFDEL: CardDef = CardDef {
        number: "T-SDEL",
        name: "Selfdelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let cands = ctx.all_digimons(
                        crate::FilterData::your_digimon()
                            .matches_name(const { &crate::NameRef::test_contains("ライヒモン") }),
                    );
                    match cands.first() {
                        Some(iid) => {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                iid: iid.clone(),
                            }]))
                        }
                        None => Ok(crate::OutcomeData::Nothing),
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };
}
