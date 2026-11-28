//! EX10-013 Lucemon（ルーチェモン） — Digimon / Yellow / Lv.3 / DP 10000 / play cost 10 / Rookie / Vaccine / [Angel].
//! Digivolve: (none printed — a Lv.3 Rookie has no standard digivolve line).
//!   [Special Digivolution Condition] [Digivolve] [Cupimon]: Cost 5.
//! [Effect]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//!   {Breeding} [When Digivolving] This Digimon may move.
//!   [End of Your Turn] By returning 5 cards with [Lucemon] in their texts from your trash to the
//!     bottom of the deck, this Digimon may digivolve into [Lucemon: Chaos Mode] in the trash without
//!     paying the cost.
//! [Inherited]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Security] (none)
//! Q&A:
//!   Q5038 — "[Lucemon] in their texts" reads name/traits/effects/inherited/(Rule)/digivolve/DNA/
//!     DigiXros/App Fusion/Link/Assembly requirements.
//!   Q5039 — the "by returning 5" cost is all-or-nothing (§15-7): returning only 4 does NOT meet it.
//!   Q5040 — you MAY return the 5 cards and then choose NOT to digivolve (the digivolve is optional).
//!   Q5041 — you may NOT digivolve into a BT7-111 [Lucemon: Chaos Mode] in the trash: "No, you
//!     can't. You can't ignore the digivolution requirements." The line has to accept the source.
//!   Q5734 — a Digi-Egg card among the 5 returned goes to the bottom of the Digi-Egg DECK (per the
//!     Digi-Egg/token rules), but it STILL counts toward the "by" cost.
//!
//! Q&A references: Q1740.

use crate::card_query::catalog::ex10_013 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_013::MOVE_GATE;

fn breeding_digivolve_move(ctx: &ActivationCtx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&MOVE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::MoveBreedingInstanceToBattle {
        iid,
    }]))
}

use crate::decision::prompt::catalog::ex10_013::RETURN_GATE;
use crate::decision::prompt::catalog::ex10_013::RETURN_PICK;
/// A card with [Lucemon] in its text (Q5038).
fn lucemon_in_text(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex10_013::TEXT_LUCEMON.matches(&d)
}

/// `[End of Your Turn]`: by returning 5 [Lucemon]-text trash cards to the deck bottom, this Digimon may
/// digivolve into [Lucemon: Chaos Mode] in the trash for free (Q5039 all-or-nothing 5; Q5040 the
/// digivolve is optional; Q5734 eggs still count).
static END_OF_YOUR_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            opponent: false,
            accept: lucemon_in_text,
            count: CostCardCount::Exact(5),
            auto_all: false,
            prompt: &RETURN_PICK,
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            // Q5040: the digivolve is optional. Q5041: a [Lucemon: Chaos Mode] card in the trash is the
            // target — read on the trash the return left, so every index is the live one.
            let targets = chaos_mode_trash_indices(ctx, me.clone());
            let cards = targets
                .iter()
                .filter_map(|&index| ctx.game.trash(ctx.controller).get(index).cloned())
                .collect();
            let Some(&trash_index) = ctx
                .pick_from_cards_prompt(cards, 0, 1, &OPTIONAL_DIGIVOLVE_CARD_PICK)?
                .first()
                .and_then(|&choice| targets.get(choice))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
                controller: ctx.controller,
                target: me,
                trash_index,
                payment: Payment::WithoutPaying, // "without paying the cost"
                requirements: crate::effect_evolution::catalog::ex10_013::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

/// The trash slots holding a [Lucemon: Chaos Mode] card this Digimon can reach, read on the trash
/// as it stands (Q1740: free is not a waiver of that card's printed requirement).
fn chaos_mode_trash_indices(ctx: &Ctx, me: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &me,
        CardZone::Trash,
        &crate::effect_evolution::catalog::ex10_013::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_LUCEMON_CHAOS_MODE.matches(&d),
    )
}
pub static CARD: CardDef = CardDef {
    number: "EX10-013",
    name: "ルーチェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        // SDC: [Cupimon] bare-bracket exact-name line, cost 5.
        name_exact: Some("キュピモン"),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ANGEL],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By returning 5 cards with [Lucemon] in their texts from your trash to the bottom of the deck, this Digimon may digivolve into [Lucemon: Chaos Mode] in the trash without paying the cost.",
                "【自分のターン終了時】自分のトラッシュから、「ルーチェモン」の記述があるカード5枚をデッキの下に戻すことで、このデジモンをトラッシュの「ルーチェモン：フォールダウンモード」にコストを支払わずに進化できる。",
                "【我方回合結束時】從我方廢卡區中，將5張有記載「光明獸」的卡片放回卡組下面，此數碼寶貝不需耗費消耗值即可進化成廢卡區中的「光明獸：墮落形態」。",
                "【我方的回合结束时】可从我方的废弃区中，将5张记述有“光明兽”的卡牌放回到卡组最下方，并可以不支付费用将此数码宝贝进化成废弃区中的“光明兽：堕落形态”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Breeding} [When Digivolving]",
                "{育成}【進化時】",
                "{育成}【進化時】",
                "{养成}【进化时】",
            )),
            text: PromptText::new(
                "{Breeding} [When Digivolving] This Digimon may move.",
                "{育成}【進化時】このデジモンを移動できる。",
                "{育成}【進化時】可以移動此數碼寶貝。",
                "{养成}【进化时】可以移动此数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_YOUR_TURN_STAGES,
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::BreedingTop,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| breeding_digivolve_move(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        // [Inherited] ＜Blocker＞ — live while this card is a digivolution card.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CUPIMON: CardDef = CardDef {
        number: "T-CUPI",
        name: "キュピモン",
        card_type: CardType::DigiEgg,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Lucemon: Chaos Mode] (the digivolve target in the trash). Its printed line accepts this
    // Yellow Lv.3, so the free digivolve is requirement-valid either way (§8-1-1 waives memory only).
    static CHAOS: CardDef = CardDef {
        number: "T-CHAOS",
        name: "ルーチェモン：フォールダウンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A plain [Lucemon]-text card used to pad the trash cost.
    static LUCE_FILLER: CardDef = CardDef {
        number: "T-LFILL",
        name: "ルーチェモン：ラルバ",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Lucemon]-text Digi-Egg (Q5734: routes to the egg deck bottom, still counts).
    static LUCE_EGG: CardDef = CardDef {
        number: "T-LEGG",
        name: "ルーチェモン (egg)",
        card_type: CardType::DigiEgg,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static NON_LUCE: CardDef = CardDef {
        number: "T-NL",
        name: "Notluce",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn breeding_digivolution_moves_this_lucemon_only_when_accepted() {
        let reg = Registry::new(vec![&CARD, &CUPIMON]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 10;
            g.next_iid = 20;
            g.players[0].breeding.push(inst(1, &["T-CUPI"]));
            g.players[0].breeding.push(inst(2, &["EX10-013"]));
            g.players[0].hand = vec!["EX10-013".into()];
            g.players[0].deck = vec!["T-CUPI".into(); 3];
            let mut engine = Engine::new(g, &reg);
            assert_eq!(
                crate::cards::common::act_with_placement_order(
                    &mut engine,
                    Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1
                    }
                ),
                StepResult::AwaitDecision
            );
            let saved = serde_json::to_string(&engine.snapshot()).expect("save pending move");
            let mut restored = Engine::restore(
                serde_json::from_str(&saved).expect("restore pending move"),
                &reg,
            );
            assert_eq!(
                crate::cards::common::resume_with_placement_order(
                    &mut engine,
                    Answer::Bool(accept)
                ),
                StepResult::Idle
            );
            assert_eq!(
                restored.answer_choice(Answer::Bool(accept)),
                StepResult::Idle
            );
            assert_eq!(
                serde_json::to_value(engine.committed()).unwrap(),
                serde_json::to_value(restored.committed()).unwrap()
            );
            let g = engine.committed();
            assert_eq!(g.players[0].battle.iter().any(|i| i.iid == 1), accept);
            assert!(g.players[0].breeding.iter().any(|i| i.iid == 2));
            assert_eq!(g.players[0].deck.len(), 2);
            assert_eq!(g.memory, 5);
        }
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 3);
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("キュピモン") && r.cost == 5),
            "SDC [Cupimon]:5 bare-name line"
        );
        // Inherited ＜Blocker＞ persistent.
        assert!(
            CARD.persistent
                .iter()
                .any(|p| matches!(p.active_at, ActiveAt::Inherited)),
            "inherited ＜Blocker＞ grant"
        );
    }

    // Inherited ＜Blocker＞: while EX10-013 is a digivolution card under a Digimon, the carrier gains
    // ＜Blocker＞.
    #[test]
    fn inherited_blocker_grants_keyword() {
        let reg = Registry::new(vec![&CARD, &NON_LUCE]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        // EX10-013 sits UNDER a Digimon (a digivolution card) → its inherited box is live.
        g.players[0].battle.push(inst(1, &["EX10-013", "T-NL"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "the carrier gains ＜Blocker＞ from the inherited box"
        );
    }

    /// End p0's turn with EX10-013 (iid 1) out and `trash` in the trash, running `script` through
    /// its `[End of Your Turn]` box. Returns the committed board.
    fn end_turn_with_trash(trash: &[&str], script: &[Answer]) -> Game {
        let reg = Registry::new(vec![
            &CARD,
            &CHAOS,
            &LUCE_FILLER,
            &LUCE_EGG,
            &CUPIMON,
            &NON_LUCE,
        ]);
        let mut g = Game::new();
        g.turn = 0; // [End of Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-013"])); // this Lucemon (the digivolve target)
        g.players[0].trash = trash
            .iter()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        // The handover chains the opponent's turn opening, which draws.
        g.players[1].deck = vec!["T-NL".into(); 5];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(&mut e, Action::Pass, script);
        e.committed().clone()
    }

    // The trash layout both return tests share: one non-[Lucemon] card, four [Lucemon] fillers, a
    // [Lucemon] Digi-Egg, and the [Lucemon: Chaos Mode] that stays behind as the digivolve target.
    // Pool positions 0..4 are trash indices 1..5 (index 6, the Chaos Mode, is pool position 5).
    const TRASH: &[&str] = &[
        "T-NL",    // 0 — not [Lucemon]-text (not in the pool)
        "T-LFILL", // 1  pool pos 0
        "T-LFILL", // 2  pool pos 1
        "T-LEGG",  // 3  pool pos 2 (a [Lucemon] Digi-Egg → egg deck, Q5734)
        "T-LFILL", // 4  pool pos 3
        "T-LFILL", // 5  pool pos 4
        "T-CHAOS", // 6  pool pos 5 — kept in trash (the digivolve target)
    ];

    // [End of Your Turn]: the 5 chosen cards leave the trash — the Digi-Egg to the Digi-Egg deck
    // (Q5734), the rest to the deck bottom — and Lucemon digivolves into the surviving Chaos Mode.
    #[test]
    fn returns_five_and_digivolves_into_chaos_mode() {
        let c = end_turn_with_trash(
            TRASH,
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1, 2, 3, 4])))),
                Answer::Indices(vec![0]),
            ],
        );
        assert_eq!(
            c.players[0].egg_deck,
            vec!["T-LEGG".to_string()],
            "the [Lucemon] Digi-Egg went to the Digi-Egg deck, not the main deck"
        );
        // Four non-egg [Lucemon] cards went to the deck (index 0 = bottom); the §8-1-3 digivolve
        // draw then took one back off the top, so three are left and one sits in hand.
        assert_eq!(c.players[0].deck, vec!["T-LFILL".to_string(); 3]);
        assert_eq!(c.players[0].hand, vec!["T-LFILL".to_string()]);
        assert_eq!(
            c.players[0].trash,
            vec!["T-NL".to_string()],
            "only the non-[Lucemon] card is left — the Chaos Mode was digivolved onto"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ルーチェモン");
        assert_eq!(
            me.stack(),
            vec!["EX10-013".to_string(), "T-CHAOS".to_string()],
            "digivolved into the [Lucemon: Chaos Mode] that was in the trash"
        );
        assert_eq!(
            c.memory, -3,
            "§6-5-1 pass hands the turn over; the digivolve itself cost nothing"
        );
    }

    // Q5040: return the 5 but DECLINE the digivolve — the cost is still paid, the stack unchanged.
    #[test]
    fn returns_five_but_declines_digivolve() {
        let c = end_turn_with_trash(
            TRASH,
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1, 2, 3, 4])))),
                Answer::Indices(vec![]),
            ],
        );
        assert_eq!(c.players[0].deck, vec!["T-LFILL".to_string(); 4]);
        assert_eq!(
            c.players[0].trash,
            vec!["T-NL".to_string(), "T-CHAOS".to_string()],
            "the Chaos Mode stayed in the trash"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ルーチェモン");
        assert_eq!(me.stack(), vec!["EX10-013".to_string()]);
    }

    // Q1740: "without paying the cost" waives the payment, not the requirements. A Chaos Mode whose
    // only line wants a RED Lv.3 refuses this yellow Lv.3 — the 5 cards still leave (the cost was
    // paid) and the digivolve gate is never asked (the script would have an unspent answer).
    #[test]
    fn a_source_the_printed_line_rejects_asks_nothing() {
        static CHAOS_RED_LINE: CardDef = CardDef {
            number: "T-CHAOSR",
            name: "ルーチェモン：フォールダウンモード",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(13),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 4,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &CHAOS_RED_LINE,
            &LUCE_FILLER,
            &LUCE_EGG,
            &CUPIMON,
            &NON_LUCE,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-013"]));
        g.players[0].trash = vec![
            "T-NL".into(),
            "T-LFILL".into(),
            "T-LFILL".into(),
            "T-LEGG".into(),
            "T-LFILL".into(),
            "T-LFILL".into(),
            "T-CHAOSR".into(),
        ];
        g.players[1].deck = vec!["T-NL".into(); 5];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Pass,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1, 2, 3, 4,
            ]))))],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ルーチェモン");
        assert_eq!(
            me.stack(),
            vec!["EX10-013".to_string()],
            "the stack is unchanged"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-NL".to_string(), "T-CHAOSR".to_string()],
            "the Chaos Mode stayed in the trash"
        );
        assert_eq!(
            c.memory, -3,
            "§6-5-1 pass hands the turn over; nothing else was spent"
        );
    }

    // Q5039: with only 4 [Lucemon]-text cards in the trash the box no-ops — nothing is even asked.
    #[test]
    fn fewer_than_five_lucemon_no_ops() {
        let c = end_turn_with_trash(&["T-LFILL", "T-LFILL", "T-LFILL", "T-LFILL"], &[]);
        assert_eq!(c.players[0].trash.len(), 4, "the cost was never paid");
        assert!(c.players[0].deck.is_empty());
    }
}
