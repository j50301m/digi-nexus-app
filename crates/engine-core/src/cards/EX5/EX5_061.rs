//! EX5-061 Cerberusmon (X Antibody)（ケルベロモンX抗体） — Digimon / Purple / Lv.5 / DP 7000 / play 8 / Ultimate /
//!   Vaccine / [Dark Animal]·[X-Antibody].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.5 w/[Cerberusmon] in name w/o [X Antibody] trait: Cost 0
//! [Effect]
//!   [On Play] You may play 1 purple level 3 Digimon card from your trash without paying the cost.
//!   [When Digivolving] ＜Draw 1＞. Then, trash 1 card in your hand. If a Digimon card with
//!     [Cerberusmon] in its name or [X Antibody] is in this Digimon's digivolution cards, activate
//!     this Digimon's [On Play] effects.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] By deleting 1 of your other Digimon, unsuspend this Digimon.
//! [Security] (none)
//!
//! - X-Antibody trait canonical `"X-Antibody"` (HYPHEN); the card NAME prints "(X Antibody)" (SPACE).
//!
//! References: Q1827, §2-3-1-2, §2-3-1-3.

use crate::card_query::catalog::ex5_061 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_061::INH_DELETE_PICK;
use crate::decision::prompt::catalog::ex5_061::INH_UNSUSPEND_GATE;
use crate::decision::prompt::catalog::ex5_061::ON_PLAY_GATE;

/// N10 pred: "Lv.5 … w/o [X Antibody] trait" — the level + negative-trait half of the special line
/// (the name half rides `from_name_contains`). Canonical trait spelling is HYPHENATED "X-Antibody".
fn lv5_without_x_antibody(d: &LiveCard<'_>) -> bool {
    d.is_level(5) && !crate::card_query::catalog::ex5_061::TRAIT_EXACT_1.matches(&d)
}

/// A purple level-3 Digimon card (the `[On Play]` free-play target).
fn purple_lv3_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && d.printed_colors().contains(&Color::Purple)
}

/// Whether a DIGIMON card with [Cerberusmon] in its name, or a card NAMED [X Antibody], is among
/// `me`'s digivolution cards (self under-cards).
///
/// The two halves read DIFFERENTLY and asymmetrically, exactly as printed: 「進化元に名称に
/// 「ケルベロモン」を含む**デジモンカード**か「X抗体」があるなら」 / "If a **Digimon card** with
/// [Cerberusmon] in its name or [X Antibody] is in this Digimon's digivolution cards".
///
/// - [Cerberusmon] half: §2-3-1-3 substring (`name_contains`) AND restricted to `CardType::Digimon`
///   — the noun the name clause modifies is デジモンカード.
/// - [X Antibody] half: a BARE bracket, i.e. a §2-3-1-2 exact NAME reference (`name_in_under_cards`
///   → `name_is`, alias-aware) with NO card-type restriction — デジモンカード modifies only the first
///   alternative, and the canonical holder of that name (BT9-109) is an OPTION, so restricting this
///   half would read the bracket out of existence. Per Q1827 a card merely carrying the [X-Antibody]
///   TRAIT does NOT satisfy it.
fn cerberusmon_or_xab_in_digivolution(ctx: &Ctx, me: Iid) -> bool {
    if name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex5_061::NAME_EXACT_1,
    ) {
        return true;
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return false;
    };
    inst.under_cards(ctx.registry).any(|(_, d)| {
        d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_CERBERUSMON.matches(&d)
    })
}

/// `[On Play]`: you may play 1 purple Lv.3 Digimon from your trash for free.
fn on_play_free_play_from_trash(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_lv3_digimon, &ON_PLAY_GATE)
}

/// `[When Digivolving]`: ＜Draw 1＞ + trash 1, then re-activate the [On Play] if the condition holds.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        move |ctx, _applied| {
            let ops = trash_one_in_hand(ctx)?;
            if ops.is_empty() {
                activate_after_trash(ctx, me)
            } else {
                Ok(Outcome::then_sequence(ops, move |ctx, _| {
                    activate_after_trash(ctx, me)
                }))
            }
        },
    ))
}

fn activate_after_trash(ctx: &Ctx, me: Iid) -> RunResult {
    Ok(if cerberusmon_or_xab_in_digivolution(ctx, me.clone()) {
        Outcome::Sequence(vec![Op::ActivateEffectBox {
            target_iid: me,
            invocation: EffectInvocation {
                as_this_effect: None,

                all_boxes: true,
                under_card: None,
                optional: false,
            },
            when: When::OnPlay,
            include_under: false,
            only_bottom: false,
            only_top_under: false,
        }])
    } else {
        Outcome::Nothing
    })
}

/// Inherited `[When Attacking][OPT]`: by deleting 1 of your OTHER Digimon, unsuspend this Digimon.
const INHERITED_ON_ATTACKING_UNSUSPEND_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&INH_UNSUSPEND_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(host) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // Candidates: your OTHER Digimon (exclude the carrier). None → the cost is unpayable, no prompt.
            let others = ctx.all_digimons(Filter::your_digimon().exclude(Some(host)));
            if others.is_empty() {
                return Vec::new();
            }
            others
        },
        prompt: &INH_DELETE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(host) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: host }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX5-061",
    name: "ケルベロモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: Some("ケルベロモン"),
        from_pred: Some(lv5_without_x_antibody),
        cost: 0,
        condition: |_| true,
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] By deleting 1 of your other Digimon, unsuspend this Digimon.",
                "【アタック時】［ターンに1回］他の自分のデジモン1体を消滅させることで、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］消滅我方1隻其他的數碼寶貝，並將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]可消灭我方的另1只数码宝贝，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may play 1 purple level 3 Digimon card from your trash without paying the cost.",
                "【登場時】自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】從我方廢卡區中，1張紫色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Draw 1＞. Then, trash 1 card in your hand. If a Digimon card with [Cerberusmon] in its name or [X Antibody] is in this Digimon's digivolution cards, activate this Digimon's [On Play] effects.",
                "【進化時】≪1ドロー≫。その後、自分の手札を1枚破棄する。このデジモンの進化元に名称に「ケルベロモン」を含むデジモンカードか「X抗体」があるなら、このデジモンの【登場時】効果を発揮する。",
                "【進化時】《1抽》。之後，廢除我方手牌1張。若此數碼寶貝的進化元中有名稱包含「沙路比獸」的數碼寶貝卡或有「X抗體」，發揮此數碼寶貝的【登場時】效果。",
                "【进化时】《抽1张卡》。此后，丢弃我方的1张手牌。若此数码宝贝的进化源中存在名称中包含“刻耳柏洛兽”的数码宝贝卡牌或“X抗体”，则发动此数码宝贝的【登场时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_free_play_from_trash(ctx),
            },
        ),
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
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_ON_ATTACKING_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [Cerberusmon]-named source WITHOUT the X-Antibody trait (satisfies the special line).
    static CERB5: CardDef = CardDef {
        number: "T-CERB5",
        name: "ケルベロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        ..CardDef::EMPTY
    };
    // A Lv.5 [Cerberusmon]-named source WITH the hyphenated X-Antibody trait (excluded by the pred).
    static CERB5_XA: CardDef = CardDef {
        number: "T-CERB5XA",
        name: "ケルベロモン: Werewolf Mode (X Antibody)",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::DARK_ANIMAL, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A NON-Digimon card with [Cerberusmon] in its name — the card-type half of the
    // "Digimon card with [Cerberusmon] in its name" clause (it must NOT qualify).
    static CERB_OPTION: CardDef = CardDef {
        number: "T-CERBOPT",
        name: "ケルベロモン's Howl",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A purple Lv.3 in the trash (the [On Play] free-play target).
    static PUR3: CardDef = CardDef {
        number: "T-P3",
        name: "Purplethree",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A card literally NAMED "X Antibody" (the BT9-109 shape), carrying NO [X-Antibody] trait — the
    // §2-3-1-2 POSITIVE fixture (sits as a bottom digivolution card).
    static XA_NAMED: CardDef = CardDef {
        number: "T-XANAME",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // The mirror image: the [X-Antibody] TRAIT, but [Cerberusmon] is not in its name and its name is
    // not [X Antibody] — the §2-3-1-2 NEGATIVE fixture (Q1827).
    static XA_TRAIT_ONLY: CardDef = CardDef {
        number: "T-XATRAIT",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DARK_ANIMAL, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A plain purple Lv.4 source for the standard digivolve line (no name/trait of interest).
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plainfour",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A high-DP top so the carrier survives the §13-1-8-3 security-Digimon battle (2000).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static INVOKER: CardDef = CardDef {
        number: "T-INVOKER",
        name: "Invoker",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ActivateEffectBox {
                            target_iid: ctx.game.test_reference(2),
                            invocation: crate::EffectInvocationData {
                                as_this_effect: None,

                                all_boxes: true,
                                under_card: None,
                                optional: false,
                            },
                            when: When::WhenAttacking,
                            include_under: false,
                            only_bottom: false,
                            only_top_under: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn static_shape() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        let c = &CARD.conditional_digivolve_from[0];
        assert_eq!((c.from_name_contains, c.cost), (Some("ケルベロモン"), 0));
        assert!(lv5_without_x_antibody(&LiveCard::loose(&CERB5)));
        assert!(
            !lv5_without_x_antibody(&LiveCard::loose(&CERB5_XA)),
            "X-Antibody trait excluded (\"w/o\")"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    // Special line (cost 0) from a plain Lv.5 [Cerberusmon]: ＜Draw 1＞ + trash 1, then the [On Play]
    // re-activates (a [Cerberusmon] digivolution card is present) → free-play a purple Lv.3 from trash.
    #[test]
    fn digivolving_from_cerberusmon_reactivates_on_play() {
        let reg = Registry::new(vec![&CARD, &CERB5, &PUR3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-CERB5"], false)); // the [Cerberusmon] source
        g.players[0].hand = vec!["EX5-061".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].trash = vec!["T-P3".into()]; // the [On Play] free-play target
        let battle_before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x != "T-P3"),
            "＜Draw 1＞ + trash 1 happened"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P3")),
            "the re-activated [On Play] free-played the purple Lv.3 from trash"
        );
        assert!(
            c.players[0].battle.len() > battle_before,
            "own field grew by the played Lv.3"
        );
    }

    /// Digivolve EX5-061 onto a base whose stack is `base` (bottom-up) and report whether the
    /// re-activated `[On Play]` free-played the purple Lv.3 from the trash.
    fn reactivates_on_play_over(reg: &Registry, base: &[&str]) -> bool {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, base, false));
        g.players[0].hand = vec!["EX5-061".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].trash = vec!["T-P3".into()]; // the [On Play] free-play target
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().map(String::as_str) == Some("T-P3"))
    }

    // §2-3-1-2 / Q1827, POSITIVE half: an under-card whose NAME is [X Antibody] (carrying no
    // [X-Antibody] trait) satisfies the bare bracket → the [On Play] re-activates.
    #[test]
    fn x_antibody_named_under_card_reactivates_on_play() {
        let reg = Registry::new(vec![&CARD, &XA_NAMED, &PUR3, &FILL, &PLAIN4]);
        assert!(
            reactivates_on_play_over(&reg, &["T-XANAME", "T-PL4"]),
            "a card NAMED [X Antibody] satisfies the bare bracket"
        );
    }

    // §2-3-1-2 / Q1827, NEGATIVE half: an under-card carrying only the [X-Antibody] TRAIT satisfies
    // neither bracket → no re-activation.
    #[test]
    fn x_antibody_trait_only_under_card_does_not_reactivate_on_play() {
        let reg = Registry::new(vec![&CARD, &XA_TRAIT_ONLY, &PUR3, &FILL]);
        assert!(
            !reactivates_on_play_over(&reg, &["T-XATRAIT"]),
            "the [X-Antibody] TRAIT does not satisfy the bare [X Antibody] bracket (Q1827)"
        );
    }

    // The [Cerberusmon] half is restricted to DIGIMON cards (「…を含むデジモンカード」): a non-Digimon
    // under-card whose name contains [Cerberusmon] does NOT satisfy it. Paired with the Digimon-named
    // positive above it, so the card-type filter is pinned in both directions.
    #[test]
    fn non_digimon_cerberusmon_named_under_card_does_not_reactivate_on_play() {
        let reg = Registry::new(vec![&CARD, &CERB_OPTION, &PLAIN4, &PUR3, &FILL]);
        assert!(
            !reactivates_on_play_over(&reg, &["T-CERBOPT", "T-PL4"]),
            "an OPTION with [Cerberusmon] in its name is not a \"Digimon card with [Cerberusmon] in \
             its name\""
        );
        // Same stack shape, but the [Cerberusmon]-named under-card IS a Digimon → it does qualify.
        let reg_digimon = Registry::new(vec![&CARD, &CERB5, &PLAIN4, &PUR3, &FILL]);
        assert!(
            reactivates_on_play_over(&reg_digimon, &["T-CERB5", "T-PL4"]),
            "a DIGIMON card with [Cerberusmon] in its name does qualify"
        );
    }

    #[test]
    fn invoked_inherited_cost_remains_optional() {
        let reg = Registry::new(vec![&CARD, &INVOKER, &OTHER, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-INVOKER"], false));
        g.players[0]
            .battle
            .push(inst(2, &["EX5-061", "T-TOP"], true));
        g.players[0].battle.push(inst(3, &["T-OTH"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        let mut declined = Engine::restore(e.snapshot(), &reg);
        assert_eq!(
            declined.answer_choice(Answer::Bool(false)),
            StepResult::Idle
        );
        assert!(
            declined.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended)
        );
        assert!(
            declined.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 3)
        );

        assert_eq!(e.answer_choice(Answer::Iids(vec![3])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && !i.suspended)
        );
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 3));
    }

    // Inherited [When Attacking][OPT]: the deletion cost is optional.
    #[test]
    fn inherited_deletes_other_to_unsuspend() {
        let reg = Registry::new(vec![&CARD, &OTHER, &FILL, &TOP]);
        for (has_other, accept, expect_unsuspended) in [
            (true, true, true),
            (true, false, false),
            (false, true, false),
        ] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 3;
            g.next_iid = 40;
            // iid 1: the carrier (Cerberusmon X buried under a high-DP top). It suspends to attack.
            g.players[0]
                .battle
                .push(inst(1, &["EX5-061", "T-TOP"], false));
            if has_other {
                g.players[0].battle.push(inst(2, &["T-OTH"], false)); // an OTHER own Digimon (the cost)
            }
            g.players[1].security = vec![SecCard::down("T-FILL".into())];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(accept))
                    }
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(if accept {
                        Answer::Iids(vec![2])
                    } else {
                        Answer::Bool(false)
                    }),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            let c = e.committed();
            let me = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("carrier");
            assert_eq!(
                !me.suspended, expect_unsuspended,
                "carrier unsuspends only when it could pay by deleting an OTHER Digimon"
            );
            if has_other && accept {
                assert!(
                    !c.players[0].battle.iter().any(|i| i.iid == 2),
                    "the other Digimon was deleted as the cost"
                );
            } else if has_other {
                assert!(c.players[0].battle.iter().any(|i| i.iid == 2));
            }
        }
    }
}
