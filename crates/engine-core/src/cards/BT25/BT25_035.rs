//! BT25-035 Cougarmon（クーガモン） — Digimon / Yellow / Lv.4 / DP 6000 / play 5 / Champion / Virus /
//!   [Mammal]/[Glowing Dawn]/[BEATBREAK].
//! Digivolve: Yellow Lv.3: Cost 2.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Glowing Dawn] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn. Then,
//!     by trashing 2 bottom face-down cards from under any of your Tamers, this Digimon may
//!     digivolve into a [Glowing Dawn] trait Digimon card in the hand without paying the cost.
//! [Inherited]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!     card, it isn't deleted.)
//! Security: (none)
//! (ja) 【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-3000。その後、自分のテイマーの
//!   下にある裏向きのカードを下から2枚破棄することで、このデジモンを手札の特徴「グローイングドーン」
//!   を持つデジモンカードにコストを支払わず進化できる。 [Inherited] ≪防壁≫
//! Q&A: Q6299 — a 0-DP target is deleted by the RULE CHECK after the whole effect resolves (not
//!   mid-effect). Q6300 — the "by" cost can't be part-paid: exactly 2 cards or nothing (§15-7-3).
//!   Q6301 — the 2 trashes MAY come from under multiple Tamers.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_035::COST_GATE;
use crate::decision::prompt::catalog::bt25_035::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt25_035::DIGIVOLVE_PICK;

/// `[On Play]`/`[When Digivolving]`: mandatory -3000 pick, then the ×2 under-Tamer trash cost
/// opening the free digivolve into a [Glowing Dawn] hand Digimon.
static DEBUFF_THEN_COST_DIGIVOLVE_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops = Vec::new();
        // Step 1 MANDATORY: "1 of your opponent's Digimon gets -3000 DP for the turn."
        if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            ops.push(Op::ModifyDp {
                iid: t,
                delta: -3000,
                duration: Duration::ThisTurn,
            });
        }
        Ok(ops)
    },
    next: &PAY_FOR_DIGIVOLVE_STAGES,
};

static PAY_FOR_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 2 }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        let hand_cands = glowing_dawn_digimon_in_hand(ctx, me.clone());
        if hand_cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts: Vec<CardId> = hand_cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            // "Without paying the cost" waives the price only — the line still holds (Q1740).
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt25_035::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    }),
});

/// Hand indices of the [Glowing Dawn] Digimon cards `me` may digivolve into — the engine's own
/// enumeration on the axes the op declares.
fn glowing_dawn_digimon_in_hand(ctx: &Ctx, me: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt25_035::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| {
            d.printed_card_type() == CardType::Digimon
                && glowing_dawn(&d, &crate::card_query::catalog::bt25_035::TRAIT_EXACT_1)
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT25-035",
    name: "クーガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Glowing Dawn] trait: Cost 2 (colour-free).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["グローイングドーン"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MAMMAL,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn. Then, by trashing 2 bottom face-down cards from under any of your Tamers, this Digimon may digivolve into a [Glowing Dawn] trait Digimon card in the hand without paying the cost.",
            "【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-3000。その後、自分のテイマーの下にある裏向きのカードを下から2枚破棄することで、このデジモンを手札の特徴「グローイングドーン」を持つデジモンカードにコストを支払わず進化できる。",
            "【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-3000。之後，從最下面廢除2張我方馴獸師下面背面朝上的卡片，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「灼熱黎明」特徵的數碼寶貝卡。",
            "【登场时】【进化时】直到回合结束为止，对方1只数码宝贝的DP-3000。此后，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的2张，并可以不支付费用将此数码宝贝进化成手牌中拥有“光辉黎明”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DEBUFF_THEN_COST_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DEBUFF_THEN_COST_DIGIVOLVE_STAGES,
            },
        ),
    ],
    // [Inherited] ＜Barrier＞ — a role-scoped persistent grant (BT15-037 idiom).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Glowing Dawn] Lv.5 Digimon — the free digivolve target; its line takes a yellow Lv.4.
    static GD5: CardDef = CardDef {
        number: "T-GD5",
        name: "Dawnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    /// The same card whose only line wants a BLUE Lv.4 — the yellow Cougarmon never meets it.
    static GD5_BLUE_LINE: CardDef = CardDef {
        number: "T-GD5B",
        name: "Dawnbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // A [Glowing Dawn] OPTION — never a digivolve target ("Digimon card").
    static GD_OPT: CardDef = CardDef {
        number: "T-GDOPT",
        name: "Dawnoption",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    static OPP2K: CardDef = CardDef {
        number: "T-OPP2K",
        name: "Softmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static STORE: CardDef = CardDef {
        number: "T-STORE",
        name: "Storetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn store_inst(iid: crate::Iid, stored: usize) -> Instance {
        let mut t = inst(iid, &["T-STORE"]);
        t.set_stored_facedown(vec!["T-FILL".into(); stored]);
        t
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &GD5, &GD_OPT, &OPP2K, &STORE, &FILL])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // Main line off a hard play: the 2000 DP target drops to 0 and is deleted; both stored cards
    // pay the cost (single Tamer → the Tamer pick is skipped); the [Glowing Dawn] Option is not a
    // digivolve candidate; the free digivolve lands (+§8-1-3 draw, no memory change).
    #[test]
    fn on_play_debuffs_pays_two_and_digivolves_free() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-035".into(), "T-GD5".into(), "T-GDOPT".into()];
        g.players[0].battle.push(store_inst(2, 2));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP2K"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("debuff pick");
        assert_eq!(d.prompt.label.clone(), Some(DEBUFF_PICK.text().clone()));
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision()
                .and_then(|d| d.prompt.processing_label.clone().or(d.prompt.label.clone())),
            Some(COST_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2, 2])),
            StepResult::AwaitDecision
        );
        // Single stocked Tamer → both per-card Tamer picks are skipped; next is the hand pick.
        let d = e.decision().expect("digivolve pick");
        assert_eq!(d.prompt.label.clone(), Some(DIGIVOLVE_PICK.text().clone()));
        match d.kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-GD5".to_string()],
                    "the [Glowing Dawn] OPTION is not a \"Digimon card\" candidate"
                );
            }
            other => panic!("expected ChooseCards, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "2000 - 3000 → 0 DP → deleted"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack().iter().any(|s| s == "BT25-035"))
            .expect("cougarmon stack");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-GD5"),
            "digivolved into the hand [Glowing Dawn] Digimon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stored_facedown().is_empty()),
            "both stored cards paid the cost"
        );
        assert_eq!(
            c.memory,
            10 - 5,
            "only the play cost was paid — the digivolve was free"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the §8-1-3 digivolve draw came off the deck"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Cougarmon also debuffs, pays the
    // under-Tamer cost, and free-digivolves into the hand [Glowing Dawn] Digimon.
    #[test]
    fn when_digivolving_debuffs_pays_two_and_digivolves_free() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &GD5, &GD_OPT, &OPP2K, &STORE, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["BT25-035".into(), "T-GD5".into(), "T-GDOPT".into()];
        g.players[0].battle.push(store_inst(2, 2));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP2K"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e.answer_choice(Answer::Bool(label.as_ref() == Some(&COST_GATE)))
                }
                DecisionKind::ChooseDigimonMulti { .. } => {
                    e.answer_choice(Answer::Iids(vec![2, 2]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "2000 - 3000 → 0 DP → deleted"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("cougarmon stack");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-GD5"),
            "digivolved into the hand [Glowing Dawn] Digimon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stored_facedown().is_empty()),
            "both stored cards paid the cost"
        );
    }

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements" — a blue
    // Lv.4 line refuses this yellow Lv.4 Cougarmon, and the cost is still paid.
    #[test]
    fn a_source_the_printed_line_rejects_does_not_digivolve() {
        let reg = Registry::new(vec![&CARD, &GD5_BLUE_LINE, &GD_OPT, &OPP2K, &STORE, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-035".into(), "T-GD5B".into()];
        g.players[0].battle.push(store_inst(2, 2));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP2K"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimonMulti { .. } => {
                    e.answer_choice(Answer::Iids(vec![2, 2]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack().iter().any(|s| s == "BT25-035"))
            .expect("cougarmon stack");
        assert_eq!(me.stack(), ["BT25-035"], "the stack is untouched");
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-GD5B"),
            "the card stayed in hand"
        );
        assert_eq!(
            c.memory,
            10 - 5,
            "only the play cost was paid — nothing digivolved"
        );
        assert_eq!(c.players[0].deck.len(), 3, "no §8-1-3 draw");
    }

    // No hand benefit still permits the full stored-card cost (§15-7-5).
    #[test]
    fn on_play_without_hand_target_still_offers_the_cost() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-035".into(), "T-GDOPT".into()];
        g.players[0].battle.push(store_inst(2, 2));
        g.players[1].battle.push(inst(10, &["T-OPP2K"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(DEBUFF_PICK.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            crate::effective_dp(e.game(), &reg, 10),
            0,
            "the debuff has landed, but the whole effect has not reached rule check"
        );
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(e.answer_choice(Answer::Iids(vec![2, 2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the debuff still landed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stored_facedown().is_empty()),
            "the chosen cost was paid despite no hand target"
        );
    }

    // Fewer than 2 stored cards in TOTAL → §15-7-3 forbids a partial payment: no gate.
    #[test]
    fn on_play_with_one_stored_card_cannot_pay() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-035".into(), "T-GD5".into()];
        g.players[0].battle.push(store_inst(2, 1));
        g.players[1].battle.push(inst(10, &["T-OPP2K"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stored_facedown().len() == 1),
            "1 < 2 in total — the cost can't be paid, nothing trashed"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-GD5"),
            "no digivolve"
        );
    }

    // "From under ANY of your Tamers": with two Tamers holding 1 stored card each, the ×2 trash
    // has only one legal distribution (1 from each) → it auto-resolves after the gate, no pick.
    #[test]
    fn on_play_cost_splits_across_two_tamers() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-035".into(), "T-GD5".into()];
        g.players[0].battle.push(store_inst(2, 1));
        g.players[0].battle.push(store_inst(3, 1));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "no opponent Digimon → the DP pick auto-skips; the gate asks first"
        );
        assert_eq!(
            e.decision()
                .and_then(|d| d.prompt.processing_label.clone().or(d.prompt.label.clone())),
            Some(COST_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2, 3])),
            StepResult::AwaitDecision
        );
        // Forced multiset (1 from each Tamer) → no pick; next is already the hand pick.
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(DIGIVOLVE_PICK.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.iid == 2 || i.iid == 3)
                .all(|i| i.stored_facedown().is_empty())
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack().iter().any(|s| s == "BT25-035"))
            .expect("cougarmon stack");
        assert_eq!(me.stack_top().map(String::as_str), Some("T-GD5"));
    }
}
