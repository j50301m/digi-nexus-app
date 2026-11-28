//! BT25-104 ShineGreymon: Burst Mode（シャイングレイモン：バーストモード） — Digimon (DUAL) / Red·Yellow / Lv.7 / DP 15000 / Mega /
//!   Vaccine / [Light Dragon]·[DATA SQUAD] / SEC.
//! Digivolve: Red Lv.6: Cost 5 / Yellow Lv.6: Cost 5 (§4-24 dual colour = TWO single-colour OR
//!   lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.6 w/[DATA SQUAD] trait: Cost 5
//!   [Burst Digivolve] [ShineGreymon]: Cost 0 by returning 1 [Marcus Damon] to the hand.
//! [Effect]
//!   ＜Raid＞ ＜Piercing＞ ＜Security A. +1＞ ＜Blocker＞ ＜Barrier＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] Activate 1 [Main] effect on this card's
//!     Option side.
//!   [Your Turn] All of your [Marcus Damon]s are also treated as 12000 DP Digimon and gain ＜Rush＞.
//! [DUAL Effect] ＜Use Req. ([DATA SQUAD] trait)＞ (Specified cards let you ignore color
//!   requirements.) [Main] 1 of your opponent's Digimon gets -15000 DP for the turn. Then, you
//!   may play 1 Tamer card from your hand without paying the cost.
//! [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into
//!   this card without paying the cost.)
//! (ja) ≪突進≫≪貫通≫≪Sアタック+1≫≪ブロッカー≫≪防壁≫【進化時】【アタック時】[ターン1回]
//!   このカードのオプション側の【メイン】効果1つを発揮する。【自分のターン】自分の「大門大」全ては
//!   デジモン・DP12000としても扱い、≪速攻≫を得る。[デュアル効果] ≪使用条件《特徴「セイバーズ」》≫
//!   【メイン】ターン終了まで、相手のデジモン1体をDP-15000。その後、自分の手札から、テイマーカード
//!   1枚をコストを支払わず登場できる。[デュアルルール] ≪アーツ進化≫
//! Q&A: Q6494, Q6495, Q6496, Q6497, Q6498, Q6499, Q6505, Q6506, Q6507.

use crate::card_query::catalog::bt25_104 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_104::DEBUFF_PICK;

use crate::decision::prompt::catalog::bt25_104::TAMER_PICK;

/// "All of your [Marcus Damon]s" — Tamers so named (alias-aware; an ST24-13-style "also treated
/// as [Marcus Damon]" card qualifies via `name_is`).
fn marcus_tamer(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && d.matches_name(&query::PRINTED_1)
}
/// The Option-side `[Main]` body: 1 opponent Digimon −15000 DP for the turn, then a gated free
/// Tamer play from the hand.
fn dual_main(ctx: &Ctx) -> RunResult {
    // Mandatory when a target exists; the §17 DpZero deletion rides the next rule check (Q6495).
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? else {
        return then_may_play_tamer(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: t,
            delta: -15000,
            duration: Duration::ThisTurn,
        }],
        |ctx, _applied| then_may_play_tamer(ctx),
    ))
}

/// "Then, you may play 1 Tamer card from your hand without paying the cost." — the hand is read
/// on the board the −DP left (§15-8-3-7).
fn then_may_play_tamer(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Tamer)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    Ok(Outcome::Sequence(
        ctx.for_play(
            p,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 0, 1, &TAMER_PICK),
        )?
        .first()
        .and_then(|&j| cands.get(j).cloned())
        .map(|(index, _)| {
            vec![Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: p,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]
        })
        .unwrap_or_default(),
    ))
}

/// `[When Digivolving][When Attacking][OPT]`: activate 1 [Main] effect on this card's Option
/// side — `Op::ActivateOptionSideMain` (D7): the engine runs the sole Option-side [Main]
/// directly with the OPTION-SIDE source typing (Q6496/Q6497: an activation, NOT a "use";
/// Q6498: an Option-card effect — Digimon-effect immunity does not block it).
fn activate_option_side_main(ctx: &Ctx) -> RunResult {
    // The [When Attacking] arm is subject-keyed; gate defensively on the attacker being self.
    if let Event::Attacking { iid, .. } = ctx.event.clone()
        && ctx.self_iid.clone() != Some(iid)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ActivateOptionSideMain {
        card: "BT25-104".into(),
    }]))
}

fn use_requirement(card: &FieldCard<'_>) -> bool {
    data_squad(card, &crate::card_query::catalog::bt25_104::TRAIT_EXACT_1)
}

pub static CARD: CardDef = CardDef {
    number: "BT25-104",
    name: "シャイングレイモン：バーストモード",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[],
            level: Some(6),
            cost: 5,
            traits: &["セイバーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    burst: Some(BurstReq {
        from_name: "シャイングレイモン",
        return_tamer: "大門大",
        cost: 0,
    }),
    traits: &[crate::TypeTrait::LIGHT_DRAGON, crate::TypeTrait::DATA_SQUAD],
    properties: &[
        Property::Raid,
        Property::Piercing,
        Property::SecurityAttack(1),
        Property::Blocker,
        Property::Barrier,
        Property::ArtsDigivolve,
    ],
    dual: Some(DualSide {
        name: "ファイナルシャイニングバースト",
        colors: &[Color::Red, Color::Yellow],
        use_cost: CardNumber::new(6),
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Activate 1 [Main] effect on this card's Option side.",
                "【進化時】【アタック時】[ターン1回]このカードのオプション側の【メイン】効果1つを発揮する。",
                "【進化時】【攻擊時】［每回合1次］發揮這張卡片行動選項中1項【主要】效果。",
                "【进化时】【攻击时】[每回合1次]发动此卡牌选项侧的1个【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-5",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your opponent's Digimon gets -15000 DP for the turn. Then, you may play 1 Tamer card from your hand without paying the cost.",
                "【メイン】ターン終了まで、相手のデジモン1体をDP-15000。その後、自分の手札から、テイマーカード1枚をコストを支払わず登場できる。",
                "【主要】在回合結束前，對方1隻數碼寶貝的DP值-15000。之後，從我方手牌中，1張馴獸師卡不需耗費消耗值即可登場。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除）",
                "【主要】直到回合结束为止，对方1只数码宝贝的DP-15000。此后，可以从我方的手牌中，不支付费用登场1张驯兽师卡牌。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::WhenDigivolvingOrAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| activate_option_side_main(ctx),
        },
    )],
    persistent: &[
        // [Your Turn]: all your [Marcus Damon]s are also treated as 12000 DP Digimon + <Rush>.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(marcus_tamer),
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[
                    Modifier::treated_as_digimon(12000),
                    Modifier::Keyword(Property::Rush),
                ],
            },
        },
    ],
    use_requirement: Some(use_requirement),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHINE: CardDef = CardDef {
        number: "T-SHINE",
        name: "シャイングレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static MARCUS: CardDef = CardDef {
        number: "T-MAR",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP12: CardDef = CardDef {
        number: "T-OPP12",
        name: "Opp12mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A low-level [DATA SQUAD] field card: the <Use Req.> waiver + red §4-22 colour, but never
    // an Arts Digivolve source (Lv.3 satisfies no digivolve line — no post-use §18-2-2 pause).
    static DSQ3: CardDef = CardDef {
        number: "T-DSQ3",
        name: "Dsqmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };

    // A 1-cost Digimon whose `[On Play]` deletes iid 1 — the "this card is removed from the battle
    // area" half of Q6506, driven through a real deletion rather than a board edit.
    static DELETE_IID1: CardDef = CardDef {
        number: "T-DEL1",
        name: "Deletemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: _ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // An opponent Digimon printing "isn't affected by your opponent's Digimon effects".
    static IMMUNE12: CardDef = CardDef {
        number: "T-IMM12",
        name: "Immunemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &SHINE, &MARCUS, &OPP12, &DSQ3, &IMMUNE12])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // [Burst Digivolve] cost 0 → the [When Digivolving][OPT] box activates the Option-side
    // [Main]: −15000 deletes the opponent's 12000-DP Digimon at the rule check (Q6495), then the
    // returned Marcus is played back from the hand for free.
    #[test]
    fn burst_digivolve_activates_option_side_main() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT25-104".into()];
        g.players[0].battle.push(inst(1, &["T-SHINE"])); // the burst source
        g.players[0].battle.push(inst(2, &["T-MAR"])); // the Marcus returned as the burst cost
        g.players[0].deck = vec!["T-DSQ3".into(); 3]; // §8-3-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP12"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::BurstDigivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
            tamer: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10]);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play the Tamer
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10, "the Burst line costs 0");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT25-104")),
            "burst digivolved into Burst Mode"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "12000 − 15000 ⇒ deleted at the rule check (Q6495)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-MAR")),
            "the returned Marcus was played back for free"
        );
    }

    // [Your Turn]: a [Marcus Damon] Tamer is treated as a 12000 DP Digimon with <Rush> while
    // Burst Mode is on the field — and only on the controller's turn (Q6506 lapse mirror).
    #[test]
    fn your_turn_marcus_treated_as_12000_rush_digimon() {
        let reg = reg();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SHINE", "BT25-104"]));
        g.players[0].battle.push(inst(2, &["T-MAR"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            12000,
            "treated as a 12000 DP Digimon on your turn"
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Rush),
            "gains ＜Rush＞"
        );
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Rush),
            "[Your Turn] → dormant on the opponent's turn"
        );
    }

    // D7 (Q6498): the [When Attacking] activation of the Option side is an OPTION-card
    // effect — a Digimon "not affected by your opponent's Digimon effects" still takes the
    // −15000 and dies at the rule check. Revert-proof: typed by the printed `card_type`
    // (Digimon) the immunity wrongly blocks the debuff and the target survives.
    #[test]
    fn option_side_activation_bypasses_digimon_effect_immunity() {
        let reg = reg();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SHINE", "BT25-104"]));
        g.players[1].battle.push(inst(10, &["T-IMM12"]));
        // 3 security cards: ＜Security A. +1＞ checks twice — the game must NOT end (a win
        // would wipe the loser's board and mask the immunity assertion).
        g.players[1].security = vec![
            SecCard::down("T-DSQ3".into()),
            SecCard::down("T-DSQ3".into()),
            SecCard::down("T-DSQ3".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The mandatory DEBUFF_PICK (min 1) — take iid 10. The OPTIONAL min-0 pick is
                // the printed ＜Raid＞ switch: DECLINE it (a Raid battle would delete the
                // target by BATTLE and mask the immunity assertion).
                DecisionKind::ChooseDigimon {
                    options, min: 1, ..
                } => {
                    assert_eq!(options, vec![10]);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "Q6498: the Option-side −15000 is an Option effect — the immunity must not block it"
        );
    }

    // Q6506 on the real pair: BT12-092 Marcus Damon's `[Start of Your Main Phase]`
    // treats ITSELF as a 3000-DP Digimon for the turn (its own condition — "a Digimon with
    // [Agumon] or [Greymon] in its name in play" — is satisfied by this card, whose name contains
    // [Greymon]); this card's `[Your Turn]` persistent treats every [Marcus Damon] as 12000. The
    // timed buff is folded AFTER every persistent contribution, so the last-one-wins
    // read answered 3000 the whole time. §15-12-1-3 says the persistent governs while it is in the
    // battle area, and Q6506 says the Marcus is "treated as it was before" the instant it leaves.
    // REVERT-PROOF: drop the persistent stamp (or rank card info by fold position) and both the
    // 12000 assertion and the ＜Rush＞ assertion fail at 3000 / no Rush.
    #[test]
    fn q6506_persistent_twelve_thousand_governs_until_this_card_leaves() {
        let reg = Registry::new(vec![
            &CARD,
            &SHINE,
            &crate::cards::card_bt12_092::CARD,
            &DELETE_IID1,
        ]);
        let mut g = game();
        g.phase = Phase::Breeding; // AdvancePhase → Main fires [Start of Your Main Phase]
        g.players[0].battle.push(inst(1, &["T-SHINE", "BT25-104"]));
        g.players[0].battle.push(inst(2, &["BT12-092"]));
        g.players[0].hand = vec!["T-DEL1".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // pay 1 memory for the treat-as
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .iter()
                .any(|m| matches!(m, Modifier::TreatedAsDigimon(_))),
            "BT12-092's own timed 3000-DP treat-as really did land"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            12000,
            "§15-12-1-3: this card's persistent 12000 beats the timed 3000 it was folded before"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Rush),
            "and ＜Rush＞"
        );

        // Now remove this card from the battle area, by a real deletion.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "this card left the battle area"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            3000,
            "Q6506: treated as it was before — the timed 3000 was outranked, never destroyed"
        );
        assert!(
            !crate::has_keyword(c, &reg, 2, Property::Rush),
            "Q6506: and it loses ＜Rush＞"
        );
    }

    // DUAL Option-side use: pays the Option use cost 6, −15000 deletes the target; with no
    // Tamer in hand the gated play is skipped; no Arts source → the card is trashed after use.
    #[test]
    fn dual_use_pays_six_and_debuffs() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT25-104".into()];
        g.players[0].battle.push(inst(1, &["T-DSQ3"])); // <Use Req.> waiver + red colour source
        g.players[1].battle.push(inst(10, &["T-OPP12"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory,
            10 - 6,
            "the Option side pays the Option use cost 6"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "12000 − 15000 ⇒ deleted at the rule check"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["BT25-104".to_string()],
            "§9-1-5 trash after use (no Arts Digivolve source)"
        );
    }

    // "Then, you may play 1 Tamer card" is asked on the board the −15000 left.
    #[test]
    fn tamer_question_arrives_after_the_debuff() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT25-104".into(), "T-MAR".into()];
        g.players[0].battle.push(inst(1, &["T-DSQ3"]));
        g.players[1].battle.push(inst(10, &["T-OPP12"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(TAMER_PICK.text().clone())
        );
        assert_eq!(
            crate::effective_dp(e.game(), &reg, 10),
            0,
            "the −15000 is on the board (DP floors at 0, §1-3-9) when the Tamer question is asked"
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
    }
}
