//! EX12-033 Amphimon（アンフィモン） — Digimon (DUAL) / Blue·Yellow / Lv.6 / DP 12000 / Cost: D (DUAL Cost 5) /
//!   Mega / Data / [Cyborg]/[DS] / DUAL Color: Blue.
//! Digivolve (standard): Blue·Yellow Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Jellymon] in text or w/[DS] trait: Cost 3
//! [Effect]
//!   [When Digivolving] [When Attacking] [Counter] You may trash up to 3 cards in your hand.
//!     Then, to 1 of your opponent's Digimon, give -4000 DP until your turn ends for each card
//!     this effect trashed.
//!   [All Turns] [Once Per Turn] When any of your Digimon with [Jellymon] in their texts or the
//!     [DS] trait would leave the battle area, by returning 3 cards from your trash to the bottom
//!     of the deck, they don't leave.
//! [DUAL Effect]
//!   ＜Use Req. ([DS] trait)＞ (Specified cards let you ignore color requirements.)
//!   [Main] Trash any 4 cards under your opponent's Digimon or Tamers. Then, you may return 1 of
//!     your opponent's Digimon or Tamers without cards under it to the hand.
//! [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into
//!   this card without paying the cost.)
//! [Inherited] / [Security] (none)
//! Q&A: Q6770, Q6771, Q6772, Q6773, Q6774.

use crate::card_query::catalog::ex12_033 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_033::COST_PICK;
use crate::decision::prompt::catalog::ex12_033::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex12_033::KEEP_GATE;
use crate::decision::prompt::catalog::ex12_033::RETURN_PICK;
use crate::decision::prompt::catalog::ex12_033::TRASH_PICK;
use crate::decision::prompt::catalog::ex12_033::UNDER_TRASH_PICK;

fn ds_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex12_033::TRAIT_EXACT_DS.matches(&d)
}
fn use_requirement(card: &FieldCard<'_>) -> bool {
    ds_trait(card)
}

/// "Until your turn ends", resolved by the firing turn (the BT23-035 idiom): on your own turn
/// that is THIS turn's end; on the opponent's turn ([Counter]) it survives through YOUR next turn.
fn until_your_turn_end(ctx: &Ctx) -> Duration {
    if ctx.game.turn() == ctx.controller {
        Duration::ThisTurn
    } else {
        Duration::UntilEndOfYourNextTurn
    }
}

/// box1 `[When Digivolving][When Attacking][Counter]`: trash up to 3 hand cards, then −4000 DP
/// per trashed card to 1 opponent Digimon until your turn ends.
fn trash_then_debuff(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.own_hand().is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "Up to 3" — a labeled mass pick, never gated (engine.md convention).
    let picks = ctx.pick_cards_prompt(p, CardZone::Hand, 0, 3, &TRASH_PICK)?;
    let n = picks.len() as i32;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let trash = Op::TrashFromHand {
        player: p,
        indices: picks,
    };
    Ok(Outcome::then_sequence(vec![trash], move |ctx, _| {
        let opps = ctx.all_digimons(Filter::opponent_digimon());
        let Some(iid) = ctx
            .pick_from_iids_prompt(opps, 1, 1, &DEBUFF_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -4000 * n,
            duration: until_your_turn_end(ctx),
        }]))
    }))
}

/// box2 `[All Turns][OPT]` board-wide leave prevent for [Jellymon]-text/[DS] Digimon of yours.
/// Q6774: batch — one payment protects EVERY simultaneously-leaving qualifier.
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                true && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller
                        && d.is_digimon
                        && (crate::card_query::catalog::ex12_033::TEXT_JELLYMON.matches_event(d)
                            || d.matches_trait(&query::TRAIT_EXACT_DS))
                })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            opponent: false,
            accept: |_| true,
            count: CostCardCount::Exact(3),
            position: CostPlacementPosition::Bottom,
            prompt: &COST_PICK,
            auto_all: false,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

/// DUAL Option side `[Main]`: trash any 4 cards under the opponent's Digimon or Tamers, then
/// optionally bounce 1 opponent D-or-T left without cards under it.
fn dual_main(ctx: &Ctx) -> RunResult {
    let ops = trash_chosen_under_slots(ctx, &opponent_hosts(ctx), 4, &UNDER_TRASH_PICK)?;
    if ops.is_empty() {
        return then_bounce_bare(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| then_bounce_bare(ctx)))
}

/// The opponent's Digimon and Tamers.
fn opponent_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|inst| inst.iid())
        .collect()
}

/// "Then, you may return 1 … without cards under it" — read on the post-trash board.
fn then_bounce_bare(ctx: &Ctx) -> RunResult {
    let bounce: Vec<Iid> = opponent_hosts(ctx)
        .into_iter()
        .filter(|iid| {
            ctx.game
                .instance(iid)
                .is_some_and(|inst| inst.digivolution_len() == 0)
        })
        .collect();
    if bounce.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx
            .pick_from_iids_prompt(bounce, 0, 1, &RETURN_PICK)?
            .first()
        {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid: iid.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX12-033",
    name: "アンフィモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::DS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[DS] trait: Cost 3 (the trait half).
        DigivolveReq {
            traits: &["DS"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Jellymon] in text: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            in_text: Some(TextToken::Jellymon),
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::ArtsDigivolve],
    dual: Some(DualSide {
        name: "クリスタルフリーザー",
        colors: &[Color::Blue],
        use_cost: CardNumber::new(5),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| dual_main(ctx),
        })],
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Counter]",
                "【進化時】【アタック時】【カウンター】",
                "【進化時】【攻擊時】【反擊】",
                "【进化时】【攻击时】【反击】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Counter] You may trash up to 3 cards in your hand. Then, to 1 of your opponent's Digimon, give -4000 DP until your turn ends for each card this effect trashed.",
                "【進化時】【アタック時】【カウンター】自分の手札3枚までを破棄できる。その後、自分のターン終了まで、相手のデジモン1体をこの効果で破棄した1枚ごとに、DP-4000。",
                "【進化時】【攻擊時】【反擊】可以廢除我方手牌至多3張。之後，在我方回合結束前，以此效果每廢除1張卡片，對方1隻數碼寶貝的DP值-4000。",
                "【进化时】【攻击时】【反击】可以丢弃我方的最多3张手牌。此后，选择对方的1只数码宝贝，直到我方的回合结束为止，通过此效果每丢弃1张卡牌，被选中的数码宝贝DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-5",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Trash any 4 cards under your opponent's Digimon or Tamers. Then, you may return 1 of your opponent's Digimon or Tamers without cards under it to the hand.",
                "【メイン】相手のデジモン/テイマーの下から選んで4枚破棄する。その後、下にカードがない相手のデジモン/テイマー1体を手札に戻せる。",
                "【主要】選擇並廢除4張對方數碼寶貝/馴獸師下面的卡片。之後，可將對方1隻下面沒有卡片的數碼寶貝/馴獸師放回手牌。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除。）",
                "【主要】选择并丢弃对方数码宝贝/驯兽师下方的4张卡牌。此后，可以将对方1只下方没有卡牌的数码宝贝/驯兽师放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon with [Jellymon] in their texts or the [DS] trait would leave the battle area, by returning 3 cards from your trash to the bottom of the deck, they don't leave.",
                "【お互いのターン】[ターン1回]「ジェリーモン」の記述があるか特徴「DS」を持つ自分のデジモンがバトルエリアを離れるとき、自分のトラッシュ3枚をデッキの下に戻すことで、離れない。",
                "【雙方回合】［每回合1次］我方有記載「海蜇獸」或擁有「DS」特徵的數碼寶貝即將離開戰鬥區時，將3張我方廢卡區中的卡片放回卡組下面，即不會離開。",
                "【双方的回合】[每回合1次]当我方记述有“洁莉兽”或拥有“DS”特征的数码宝贝将要离开战斗区时，可将我方废弃区中的3张卡牌放回到卡组最下方，并使其不会离开。\n选项：冰晶冻结\n《使用条件《特征“DS”》》（我方存在指定的卡牌也可以无视颜色条件）",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_then_debuff(ctx),
            },
        ),
        // The [Counter] timing of the same printed box (BT25-085 shape; no OPT printed).
        Effect::new(
            When::Counter,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_then_debuff(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
    ],
    use_requirement: Some(use_requirement),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    static FILL: CardDef = CardDef {
        number: "T-FILL33",
        name: "T-FILL33",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG33",
        name: "T-EGG33",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A red Lv.5 [DS] — the SDC trait-line source AND a leave-prevent qualifier.
    static DS5: CardDef = CardDef {
        number: "T-DS5",
        name: "T-DS5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A red [DS] TAMER — a waiver source that can never Arts-Digivolve (keeps the DUAL-use
    // test pause-free after the [Main], the BT25-043 trick).
    static DS_TAMER: CardDef = CardDef {
        number: "T-DST33",
        name: "T-DST33",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    static BIG14: CardDef = CardDef {
        number: "T-BIG14",
        name: "T-BIG14",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTAM33",
        name: "T-OTAM33",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A p1 colourless Option: [Main] deletes p0's iids 1 AND 2 in ONE effect (the batch frame).
    static MASSDEL: CardDef = CardDef {
        number: "T-MASSDEL33",
        name: "T-MASSDEL33",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(
                    crate::SimultaneousData::Delete {
                        targets: vec![ctx.game.test_reference(1), ctx.game.test_reference(2)],
                    }
                    .into_ops(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &FILL, &EGG, &DS5, &DS_TAMER, &BIG14, &OPP_TAMER, &MASSDEL,
        ])
    }

    // §4-6-2: the printed card reads `Can't play to the field.` above its cost circle (verified on
    // its own image), and the two ways to use a DUAL card are digivolving with the Digimon
    // information or using the Option information. The engine used to hard-play it for the printed
    // cost, and this test asserted that it did.
    #[test]
    fn the_dual_digimon_side_cannot_be_played_to_the_field() {
        let reg = registry();
        let mut g = game();
        g.memory = 10;
        g.players[0].hand = vec!["EX12-033".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::PlayFromHand { player: 0, idx: 0 })),
            "no play is offered for the DUAL card"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["EX12-033".to_string()]);
        assert_eq!(c.memory, 10, "and nothing was paid");
        assert!(c.players[0].battle.is_empty());
    }

    // box1 at the [When Digivolving] timing: trash 2 of 3 hand cards → −8000 to the picked
    // opponent Digimon for the turn (fired on the controller's own turn → ThisTurn).
    #[test]
    fn digivolving_trashes_up_to_three_then_debuffs_per_card() {
        let reg = registry();
        let mut g = game();
        g.memory = 4;
        g.players[0].battle.push(inst(1, &["T-DS5"]));
        g.players[0].hand = vec!["EX12-033".into(), "T-FILL33".into(), "T-FILL33".into()];
        g.players[0].deck = vec!["T-FILL33".into(); 3]; // the §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-BIG14"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 8 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The "up to 3" hand mass pick — trash the two fillers.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 4 - 3, "the [DS] SDC line costs 3");
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            14000 - 8000,
            "2 trashed × -4000 until your turn ends"
        );
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|t| *t == "T-FILL33")
                .count(),
            2,
            "exactly the 2 picked hand cards were trashed"
        );
    }

    // Box coverage: the [Counter] registration (effect[1], same handler as box1) —
    // activated during the opponent's attack, trashes 2 hand cards and debuffs the attacker.
    #[test]
    fn counter_timing_trashes_then_debuffs_per_card() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        let mut target = inst(4, &["EX12-033"]);
        target.suspended = true;
        g.players[0].battle.push(target);
        g.players[0].hand = vec!["T-FILL33".into(), "T-FILL33".into()];
        g.players[1].battle.push(inst(10, &["T-BIG14"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(4),
        });
        assert_eq!(r, StepResult::AwaitDecision, "the counter offer pauses");
        let mut r = e.answer_choice(Answer::Indices(vec![0])); // activate the sole field [Counter]
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 8 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|t| *t == "T-FILL33")
                .count(),
            2,
            "both hand cards trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "2 trashed × -4000 dropped the 14000-DP attacker to 6000 — it lost the battle \
             against the 12000-DP defender and was deleted"
        );
    }

    // box2 + Q6774: ONE opponent effect deletes Amphimon AND the [DS] ally simultaneously — one
    // payment (3 trash cards → deck bottom) protects them BOTH, with no second gate.
    #[test]
    fn one_payment_prevents_all_simultaneous_leavers() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.players[0].battle = vec![inst(1, &["EX12-033"]), inst(2, &["T-DS5"])];
        g.players[0].trash = vec!["T-FILL33".into(); 4];
        g.players[0].deck = vec!["T-FILL33".into()];
        g.players[1].hand = vec!["T-MASSDEL33".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(
                &mut e,
                Action::UseOption {
                    player: 1,
                    hand_idx: 0,
                }
            ),
            StepResult::AwaitDecision,
            "the keep gate pauses"
        );
        assert_eq!(
            crate::cards::common::resume_with_placement_order(
                &mut e,
                Answer::Indices(vec![0, 1, 2])
            ),
            StepResult::Idle,
            "no second gate for the second simultaneous leaver (Q6774)"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Amphimon stayed"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [DS] ally was covered by the SAME activation"
        );
        assert_eq!(
            c.players[0].trash.len(),
            1,
            "exactly 3 cards paid for the batch"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1 + 3,
            "the 3 cards went to the deck"
        );
    }

    // Q6772: a picked Digi-Egg routes to the EGG-deck bottom — the "by" is still met and the
    // leave is still prevented.
    #[test]
    fn cost_routes_digi_egg_to_egg_deck_bottom() {
        let mut g = game();
        g.turn = 1;
        g.players[0].battle = vec![inst(1, &["EX12-033"]), inst(3, &["T-OTAM33"])];
        g.players[0].trash = vec!["T-EGG33".into(), "T-FILL33".into(), "T-FILL33".into()];
        g.players[0].deck = vec!["T-FILL33".into()];
        // A p1 option deleting just Amphimon (iid 1).
        static DEL_ONE: CardDef = CardDef {
            number: "T-DELONE33",
            name: "T-DELONE33",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FILL, &EGG, &OPP_TAMER, &DEL_ONE]);
        g.players[1].hand = vec!["T-DELONE33".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(
                &mut e,
                Action::UseOption {
                    player: 1,
                    hand_idx: 0,
                }
            ),
            StepResult::AwaitDecision
        );
        assert_eq!(
            crate::cards::common::resume_with_placement_order(
                &mut e,
                Answer::Indices(vec![0, 1, 2])
            ),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the leave was prevented (Q6772: the 'by' is met)"
        );
        assert_eq!(
            c.players[0].egg_deck.first().map(|s| s.as_str()),
            Some("T-EGG33"),
            "the Digi-Egg went to the EGG-deck bottom"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1 + 2,
            "the 2 non-eggs went to the deck bottom"
        );
        assert!(c.players[0].trash.is_empty());
    }

    // The DUAL Option side: use cost 5 (＜Use Req.＞ waived by the red [DS] Tamer on an otherwise
    // colour-mismatched board), trash 4 under-cards spread across a Digimon AND a TAMER, then
    // bounce the emptied Tamer to the hand.
    #[test]
    fn dual_use_trashes_under_digimon_and_tamers_then_bounces() {
        let reg = registry();
        let mut g = game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-DST33"])); // waiver, never an arts source
        g.players[0].hand = vec!["EX12-033".into()];
        g.players[1].battle = vec![
            inst(10, &["T-FILL33", "T-FILL33", "T-OTAM33"]), // a Tamer with 2 under-cards
            inst(11, &["T-FILL33", "T-FILL33", "T-BIG14"]),  // a Digimon with 2 under-cards
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 8 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 4, "under-cards of BOTH hosts are offered");
                    e.answer_choice(Answer::Indices(vec![0, 1, 2, 3]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 5, "the Option side pays use_cost 5");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the emptied TAMER was returned to the hand"
        );
        assert!(
            c.players[1].hand.iter().any(|h| h == "T-OTAM33"),
            "the Tamer card reached the opponent's hand"
        );
        let dgm = c.players[1].battle.iter().find(|i| i.iid == 11).unwrap();
        assert_eq!(
            dgm.stack(),
            vec!["T-BIG14"],
            "the Digimon's under-cards were trashed"
        );
        assert_eq!(
            c.players[1]
                .trash
                .iter()
                .filter(|t| *t == "T-FILL33")
                .count(),
            4,
            "all 4 picked under-cards reached the trash"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "EX12-033"),
            "no arts source → the used card was trashed (§9-1-5)"
        );
    }

    #[test]
    fn static_shape() {
        assert!(!(CARD.play_cost).exists());
        assert_eq!(
            CARD.dual
                .as_ref()
                .map_or(CardNumber::ABSENT, |d| d.use_cost),
            5
        );
        assert!(CARD.properties.contains(&Property::ArtsDigivolve));
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "two colour lines + the [DS] SDC line + the [Jellymon]-text line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::Jellymon)
                    && r.level == Some(5)
                    && r.cost == 3),
            "the [Jellymon]-in-text SDC half"
        );
        static JELLY5: CardDef = CardDef {
            number: "BT13-028",
            name: "テティスモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        assert!(
            JELLY5.level == 5
                && crate::TextRef::test_family(crate::TextFamily::Jellymon).matches(&JELLY5)
        );
    }

    // The in-text line, actually taken: it is a claim about a real digivolution, so it is proved
    // by completing one. The source deliberately FAILS every printed requirement, so the line that
    // got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "ジェリーモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].hand = vec!["EX12-033".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![])],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the cost-3 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX12-033"),
            "digivolved onto the source"
        );
    }
}
