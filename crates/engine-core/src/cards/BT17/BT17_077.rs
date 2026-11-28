//! BT17-077 Imperialdramon: Paladin Mode ACE（インペリアルドラモン：パラディンモードACE） — Digimon / White·Blue·Green / Lv.7 / DP 16000 /
//!   play 9 / Mega / Vaccine / [Ancient Holy Warrior]. (Rule) Trait: Has [Free] attribute.
//! Digivolve: Blue/Green Lv.6: Cost 6.
//! Special Digivolution Condition: [Digivolve] Lv.6 w/[Imperialdramon] in name: Cost 5
//! Effect: {Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card
//!           without paying the cost.)
//!         [On Play][When Digivolving] Trash all digivolution cards of all of your opponent's Digimon.
//!           Then, return all cards in your or your opponent's trash to the bottom of the deck. If this
//!           effect returned level 7 white cards, gain 3 memory.
//!         [When Attacking] By returning 1 of your opponent's Digimon with no digivolution cards to the
//!           bottom of the deck, unsuspend this Digimon.
//! Special Rule: ＜Overflow (-5)＞
//! Inherited: (none)
//! Security: (none)
//! Q&A:
//!   Q2847 — a Digi-Egg in the trash, when returned to the deck bottom, goes to the Digi-Egg deck
//!     bottom (handled by the return op).
//!   Q2848 — "level 7 white cards" includes a 2+-colour card that INCLUDES white (e.g. a White/…
//!     Lv.7) — so "has white among its colours".
//!   Q2849 — returning 2 level-7 white cards still gains only 3 memory (NOT 6).
//!   Q4711 — the activating player CHOOSES whether to return THEIR own or the OPPONENT's trash.
//!
//! The rule adds Free without replacing Vaccine. Q2848/2849 use the actual returned
//! cards, not the chosen trash contents, and grant memory only once.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_077::MODE_OPP_TRASH;
use crate::decision::prompt::catalog::bt17_077::MODE_YOUR_TRASH;
use crate::decision::prompt::catalog::bt17_077::SIDE_MODE;
use crate::decision::prompt::catalog::bt17_077::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt17_077::UNSUSPEND_PICK;

/// A card that is "level 7 white" (Q2848: white among its colours, any number of colours).
fn is_lv7_white(d: LiveCard<'_>) -> bool {
    d.printed_level().equal_to(7) && d.printed_colors().contains(&Color::White)
}

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT17-077");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    // (i) "Trash all digivolution cards of all of your opponent's Digimon." — step 1.
    let ops: Vec<Op> = Simultaneous::TrashDigivolution(DigivolutionTrash::Bottom {
        targets: ctx.all_digimons(Filter::opponent_digimon()),
        count: Declared::All,
    })
    .into_ops();
    if ops.is_empty() {
        // No opponent Digimon: the return half is judged on the trash piles as they stand.
        return then_return_a_trash(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        then_return_a_trash(ctx)
    }))
}

/// Q4711 chooses the side after the preceding source trash has completed.
fn then_return_a_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    if ctx.game.trash(p).is_empty() && ctx.game.trash(opp).is_empty() {
        return Ok(Outcome::Nothing);
    }
    let mode = ctx.pick_mode_prompt(&[&MODE_YOUR_TRASH, &MODE_OPP_TRASH], &SIDE_MODE)?;
    let side = if mode == 0 { p } else { opp };
    let trash = &ctx.game.trash(side);
    // "Return ALL cards in that trash" → every index of it as it now stands.
    let indices: Vec<usize> = (0..trash.len()).collect();
    if indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        vec![Op::Simultaneous(Simultaneous::ReturnTrashToDeck {
            order: PlacementOrder::Choose,
            selections: vec![(side, indices)],
            bottom: true,
        })],
        move |ctx, applied| {
            let returned_white = applied
                .returned_cards(0)
                .iter()
                .any(|card| ctx.registry.get(card).is_some_and(is_lv7_white));
            Ok(if returned_white {
                Outcome::Sequence(vec![Op::GainMemory {
                    player: p,
                    delta: 3,
                }])
            } else {
                Outcome::Nothing
            })
        },
    ))
}

const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&UNSUSPEND_GATE),
    payment: CostPlan::One(CostPart::ReturnFieldToDeckBottom {
        may_decline: false,
        candidates: |ctx| {
            let Some(_me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // "by returning 1 of your opponent's Digimon with NO digivolution cards" — stackless (len == 1).
            let cands: Vec<Iid> = ctx
                .all_digimons(Filter::opponent_digimon())
                .into_iter()
                .filter(|iid| {
                    ctx.game
                        .battle(1 - ctx.controller)
                        .find(|i| i.iid() == *iid)
                        .is_some_and(|i| i.digivolution_len() == 0)
                })
                .collect();
            if cands.is_empty() {
                return Vec::new();
            }
            cands
        },
        prompt: &UNSUSPEND_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT17-077",
    name: "インペリアルドラモン：パラディンモードACE",
    card_type: CardType::Digimon,
    colors: &[Color::White, Color::Blue, Color::Green],
    attribute: Attribute::Vaccine,
    rule_traits: &["フリー"],
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        // Printed "Blue/Green Lv.6" = OR (§4-24) → two single-colour lines (a one-line
        // `&[Blue, Green]` ANDs them, wrongly demanding a source that is BOTH colours).
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.6 w/[Imperialdramon] in name: Cost 5
        DigivolveReq {
            level: Some(6),
            name: Some("インペリアルドラモン"),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_HOLY_WARRIOR],
    also_named: &["インペリアルドラモン：パラディンモード"],
    properties: &[Property::BlastDigivolve, Property::Overflow(5)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand] [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "[Hand] [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Trash all digivolution cards of all of your opponent's Digimon. Then, return all cards in your or your opponent's trash to the bottom of the deck. If this effect returned level 7 white cards, gain 3 memory.",
                "【登場時】【進化時】相手のデジモン全ての進化元を全て破棄する。その後、自分/相手のトラッシュのカード全てをデッキの下に戻す。この効果で白のLv.7のカードを戻したなら、メモリー+3。",
                "【登場時】【進化時】廢除對方全數數碼寶貝的全數進化元卡。之後，將我方/對方廢卡區中的卡片全數放回卡組下面。若以此效果放回白色Lv.7的卡片，記憶體+3。",
                "【登场时】【进化时】丢弃对方所有数码宝贝的所有进化源。此后，将我方/对方废弃区中的所有卡牌放回到其卡组最下方。若通过此效果放回了Lv.7的白色卡牌，则内存值+3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By returning 1 of your opponent's Digimon with no digivolution cards to the bottom of the deck, unsuspend this Digimon.",
                "【アタック時】進化元を持たない相手のデジモン1体をデッキの下に戻すことで、このデジモンをアクティブにする。",
                "【攻擊時】將對方1隻未持有進化元的數碼寶貝放回卡組下面，並將此數碼寶貝置為活動狀態。",
                "【攻击时】可将对方1只没有进化源的数码宝贝放回到其卡组最下方，并将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_colour_digivolve_is_or_not_and() {
        // Printed "X/Y" digivolve = OR (§4-24): every printed colour line is single-colour so a
        // mono-colour source qualifies. A one-line `&[X, Y]` ANDs them (reverting this split fails).
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "インペリアルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static LV7_WHITE: CardDef = CardDef {
        number: "T-L7W",
        name: "Whitemega",
        card_type: CardType::Digimon,
        colors: &[Color::White, Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn icons_alias_and_free_attribute() {
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(5)));
        // The printed row reads `Mega ｜ Vaccine ｜ Ancient Holy Warrior`; `(Rule) Trait: Has
        // [Free] attribute` ADDS [Free] (§2-3-4-2) rather than replacing the printed Vaccine.
        assert!(CARD.attribute.as_trait() == Attribute::Vaccine.as_trait());
        assert!(CARD.rule_traits.contains(&"フリー"));
        let t: Vec<&str> = test_base_traits(&CARD).collect();
        assert!(t.contains(&"ワクチン種") && t.contains(&"フリー"), "{t:?}");
        assert!(crate::test_name_is(
            &CARD,
            "インペリアルドラモン：パラディンモード"
        ));
        assert!(crate::test_name_is(
            &CARD,
            "インペリアルドラモン：パラディンモードACE"
        ));
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: a legal source blast-digivolves into the ACE for free.
    #[test]
    fn blast_digivolve_into_self() {
        let reg = Registry::new(vec![&CARD, &LV6, &JUNK]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window during their attack
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L6"], false)); // a Lv.6 Imperialdramon (legal source)
        g.players[0].hand = vec!["BT17-077".into()];
        g.players[0].deck = vec!["T-JUNK".into(); 2];
        g.players[1].battle.push(inst(10, &["T-L6"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut blasted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    blasted = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(blasted, "the blast source was offered");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT17-077"),
            "blast-digivolved into the ACE"
        );
    }

    // [On Play]: trash all opp digivolution cards; return opp's trash to deck bottom; +3 mem for a Lv7 white.
    #[test]
    fn on_play_trashes_dv_cards_returns_trash_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &LV6, &FOE, &LV7_WHITE, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-077".into()];
        // opponent Digimon with a digivolution card to be trashed.
        g.players[1]
            .battle
            .push(inst(10, &["T-JUNK", "T-FOE"], false)); // T-JUNK is a dv-card under T-FOE
        // opponent trash holds a Lv7 white card → returning it grants +3 memory.
        g.players[1].trash = vec!["T-L7W".into(), "T-JUNK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // side pick: choose the OPPONENT's trash (mode 1).
                DecisionKind::ChooseMode { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(1))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        // opp Digimon's digivolution card trashed (its stack is now just the top).
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp survives");
        assert_eq!(
            opp.stack().len(),
            1,
            "all of opp's digivolution cards trashed"
        );
        // opponent's trash returned to deck bottom (now empty).
        assert!(
            c.players[1].trash.is_empty(),
            "opponent's trash returned to the deck bottom"
        );
        // +3 memory for returning a Lv7 white card. Net memory = 5 (start) - 9 (play cost of the ACE)
        // + 3 (the effect's bonus) = -1; the +3 bonus is the +3 over the bare play.
        assert_eq!(
            c.memory,
            5 - 9 + 3,
            "+3 memory for returning a level 7 white card"
        );
    }

    // [When Attacking]: return a stackless opponent Digimon to the deck bottom → unsuspend self.
    #[test]
    fn when_attacking_returns_stackless_opp_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &FOE, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        let mut ace = inst(1, &["BT17-077"], false);
        ace.entered_turn = 0; // may attack
        g.players[0].battle.push(ace);
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // stackless (len 1) → eligible
        g.players[1]
            .battle
            .push(inst(11, &["T-JUNK", "T-FOE"], false)); // has dv-card → not eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only stackless opp"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "stackless opp returned to deck"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.suspended)
                .unwrap_or(true),
            "the ACE unsuspended"
        );
    }
    #[test]
    fn return_gain_uses_actual_white_cards_even_when_return_is_partial() {
        static PARTIAL: CardDef = CardDef {
            number: "T-PARTIAL",
            name: "Partial return fixture",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let outcome = then_return_a_trash(ctx)?;
                        let crate::OutcomeData::ThenSequence { mut ops, then } = outcome else {
                            return Ok(outcome);
                        };
                        // Synthetic stale slots distinguish actual cards from the original selection.
                        if let Some(crate::OpData::Simultaneous(
                            crate::SimultaneousData::ReturnTrashToDeck { selections, .. },
                        )) = ops.first_mut()
                        {
                            selections[0].1 = match ctx.game.security_len(ctx.controller) {
                                0 => vec![1, 999],
                                1 => vec![0, 999],
                                2 => vec![0, 1, 999],
                                _ => vec![999],
                            };
                        }
                        Ok(crate::OutcomeData::ThenSequence { ops, then })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&PARTIAL, &LV7_WHITE, &JUNK]);
        for (case, gain, remaining) in [(0, 0, 1), (1, 3, 1), (2, 3, 0), (3, 0, 2)] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 5;
            g.players[0].battle.push(inst(1, &["T-PARTIAL"], false));
            g.players[0].trash = vec![LV7_WHITE.number.into(), JUNK.number.into()];
            g.players[0].security = vec![JUNK.number.into(); case];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                crate::cards::common::act_with_placement_order(
                    &mut e,
                    Action::ActivateMain { iid: 1 }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0)),
                StepResult::Idle
            );
            assert_eq!(e.game().memory, 5 + gain, "case {case}");
            assert_eq!(e.game().players[0].trash.len(), remaining, "case {case}");
        }
    }
}
