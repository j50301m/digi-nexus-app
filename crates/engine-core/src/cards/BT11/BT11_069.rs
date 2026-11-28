//! BT11-069 MetalGreymon (X Antibody)（メタルグレイモンX抗体） — digimon / black·red / Lv.5 / DP 8000 / play 8 / Ultimate / Virus / [Cyborg]·[X Antibody].
//! Digivolve: colors black·red; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕「メタルグレイモン」から1
//! 【進化時】次の相手のターン終了まで、このデジモンは相手の効果でDPをマイナスされず、≪退化≫の効果を受けない。その後、このデジモンの進化元に「メタルグレイモン」か「X抗体」があるとき、DP6000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【相手のターン】[ターンに1回]デジモンがアクティブになったとき、このデジモンが名称に「グレイモン」か「オメガモン」を含むなら、相手のセキュリティを上から1枚破棄する。
//! Security: (none)

use crate::card_query::catalog::bt11_069 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_069::DELETE_PICK;

/// Q-equiv (BT9-040): whether a digivolution card (strictly below the active top) of `me` has a NAME
/// equal to "MetalGreymon" or "X Antibody" (alias-aware). The [X Antibody] TRAIT does NOT count.
fn has_named_under_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            query::NAME_EXACT_METALGREYMON.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    let ops = vec![
        // Opponent-source-scoped — "by your opponent's effects".
        Op::GrantImmunity {
            targets: vec![me.clone()],
            immunity: Immunity::DpReductionByOpponentEffects,
            duration: dur.clone(),
        },
        // M6: "isn't affected by ＜De-Digivolve＞ effects" — the `Op::DeDigivolve` handler
        // skips a target carrying this immunity for the duration.
        Op::GrantImmunity {
            targets: vec![me.clone()],
            immunity: Immunity::DeDigivolve,
            duration: dur,
        },
    ];
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        let mut ops = Vec::new();
        // "Then, if [MetalGreymon]/[X Antibody] is in this Digimon's digivolution cards, delete 1
        //  opponent Digimon (≤6000 DP)." — a NAME check over the under-cards.
        if has_named_under_card(ctx, me)
            && let Some(target) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon()
                    .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
                false,
                &DELETE_PICK,
            )?
        {
            ops.push(Op::Delete { iid: target });
        }
        Ok(Outcome::Sequence(ops))
    }))
}

fn inherited_on_unsuspend(ctx: &Ctx) -> RunResult {
    // "[Opponent's Turn]" — only on the opponent's turn.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // Q2098: fires on ANY Digimon unsuspending (incl. the opponent's), so no `event.iid == self` gate.
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| m.facts.is_digimon) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "if this Digimon has [Greymon] or [Omnimon] in its name" — the carrier's current EFFECTIVE name
    // (instance-aware single source, honouring an opponent KingSukamon's M1 override of this Digimon).
    if !(ctx.matches_name(&me, &query::PRINTED_1)
        || ctx.matches_name(&me, &query::NAME_CONTAINS_OMNIMON))
    {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-069",
    name: "メタルグレイモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 from [MetalGreymon] (bare exact name).
        DigivolveReq {
            cost: 1,
            name_exact: Some("メタルグレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] Until the end of your opponent's turn, this Digimon can't have its DP reduced by your opponent's effects, and isn't affected by ＜De-Digivolve＞ effects. Then, if [MetalGreymon] or [X Antibody] is in this Digimon's digivolution cards, delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【進化時】次の相手のターン終了まで、このデジモンは相手の効果でDPをマイナスされず、≪退化≫の効果を受けない。その後、このデジモンの進化元に「メタルグレイモン」か「X抗体」があるとき、DP6000以下の相手のデジモン1体を消滅させる。",
                "【進化時】在下一個對方回合結束前，此數碼寶貝不會因對方的效果減少DP值，也不受《退化》的效果影響。之後，此數碼寶貝的進化元中有「機械暴龍獸」或「X抗體」，消滅對方1隻DP值6000以下的數碼寶貝。",
                "【进化时】直到下个对方的回合结束为止，此数码宝贝不会因对方的效果而减少DP，不会受到《退化》效果影响。此后，当此数码宝贝的进化源中存在“机械暴龙兽”或“X抗体”时，消灭对方1只DP不高于6000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When a Digimon becomes unsuspended, if this Digimon has [Greymon] or [Omnimon] in its name, trash the top card of your opponent's security stack.",
                "【相手のターン】[ターンに1回]デジモンがアクティブになったとき、このデジモンが名称に「グレイモン」か「オメガモン」を含むなら、相手のセキュリティを上から1枚破棄する。",
                "【對方回合】［每回合1次］數碼寶貝為活動狀態時，若此數碼寶貝的名稱包含「暴龍獸」或「奧米加獸」，從對方安全區最上面廢除1張卡片。",
                "【对方的回合】[每回合1次]当数码宝贝转换为活跃状态时，若此数码宝贝的名称中包含“暴龙兽”或“奥米加兽”，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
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
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [MetalGreymon] source (so after the X-evo it is a digivolution card → the name check passes).
    static METALGREY: CardDef = CardDef {
        number: "T-MG",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A plain Black Lv.4 (printed line, leaves no named under-card).
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE6000: CardDef = CardDef {
        number: "T-F6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.6 [Greymon]-name top for the inherited box test.
    static GREYTOP: CardDef = CardDef {
        number: "T-GT",
        name: "ウォーグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving] X-evo from [MetalGreymon]: grant DpReduction immunity + (named under-card)
    // delete a ≤6000 opponent.
    #[test]
    fn x_evo_grants_immunity_and_deletes_le6000() {
        let reg = Registry::new(vec![&CARD, &METALGREY, &FOE6000, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-MG"], false)); // MetalGreymon source → the X-evo line
        g.players[0].hand = vec!["BT11-069".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-F6"], false)); // 6000 → deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // T-MG matches BOTH the printed Black Lv.4 line (cost 4) and the X-evo special
                // `name_exact` line (cost 1) → a distinct-cost mode pick `["1","4"]`; pick index 0
                // (cost 1, the X-evo line). Either line leaves T-MG as a [MetalGreymon] under-card.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects)),
            "self gained the opponent-scoped DP-reduction immunity"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 opponent was deleted"
        );
    }

    // Review fix (M13/Q1990 §15-15-5): granting the SCOPED DP-reduction immunity also
    // RESTORES DP an OPPONENT's effect already reduced (Q1990's precedent card BT10-068 itself
    // prints the opponent-scoped wording), while an OWN-side reduction stays (not prohibited).
    // Revert the `op_grant_immunity` restore match to the unscoped-only variant → the opponent's
    // -3000 survives the grant → this fails.
    #[test]
    fn x_evo_restores_opponent_dp_reduction_but_keeps_own() {
        let reg = Registry::new(vec![&CARD, &METALGREY, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // The pre-evolution MetalGreymon already carries TWO -3000 reductions: one applied by an
        // OPPONENT effect (granter 1 — to be restored) and one by an OWN effect (granter 0 — to
        // stay). Instance buffs survive the digivolve.
        let mut src = inst(1, &["T-MG"], false);
        src.buffs_mut().push(Buff::from_effect(
            BuffKind::Dp(-3000),
            crate::DurationData::UntilNextTurn,
            Some(crate::EffectProvenance {
                source_iid: None,
                granter: 1,
                source_types: EffectTypeSet::of(EffectType::Digimon),
            }),
        ));
        src.buffs_mut().push(Buff::from_effect(
            BuffKind::Dp(-3000),
            crate::DurationData::UntilNextTurn,
            Some(crate::EffectProvenance {
                source_iid: None,
                granter: 0,
                source_types: EffectTypeSet::of(EffectType::Digimon),
            }),
        ));
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["BT11-069".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            5000,
            "the OPPONENT's -3000 was restored by the grant; the OWN -3000 stays (8000 − 3000)"
        );
    }

    // [When Digivolving] no named under-card (plain Lv.4): grant immunity only, NO delete.
    #[test]
    fn x_evo_no_named_under_card_skips_delete() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &FOE6000, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P4"], false)); // plain Lv.4 → printed line (cost 4)
        g.players[0].hand = vec!["BT11-069".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-F6"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no named under-card → no delete"
        );
    }

    // Inherited [Opponent's Turn]: on the opponent's turn, when a Digimon unsuspends and the carrier
    // has [Greymon] in name, trash the opponent's top security card.
    #[test]
    fn inherited_unsuspend_trashes_opponent_security() {
        let reg = Registry::new(vec![&CARD, &GREYTOP, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn ending; Pass → p0's turn, p0's unsuspend sweep fires Unsuspended for p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        // p1 (the NON-turn player after Pass) owns MetalGreymon X buried under a [Greymon]-name Lv.6
        // top — its `[Opponent's Turn]` inherited box is live on p0's turn. It is NOT suspended (so the
        // trigger comes from p0's unsuspend, Q2098 — any Digimon unsuspending fires it).
        g.players[1]
            .battle
            .push(inst(1, &["BT11-069", "T-GT"], false));
        // p0's own suspended Digimon unsuspends at p0's turn start (the trigger).
        g.players[0].battle.push(inst(2, &["T-FILL"], true));
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // → p0's turn, p0's unsuspend phase (iid 2 unsuspends)
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.turn, 0, "now p0's turn");
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the reactor's opponent (p0) had its top security card trashed"
        );
    }

    // Regression: the immunity is SCOPED to the opponent's effects — an opponent
    // effect's DP reduction is blocked while YOUR OWN effect's DP reduction still applies.
    // Revert the grant to the unscoped `Immunity::DpReduction` → the own-side -3000 is blocked
    // too → this fails.
    #[test]
    fn dp_immunity_scoped_to_opponent_effects_only() {
        // p0 [Main]: -3000 to iid 1 (an OWN-side reduction).
        static OWN_DEBUFF: CardDef = CardDef {
            number: "T-OWND",
            name: "OwnDebuffmon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(1),
                                delta: -3000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // p1 [Main]: -3000 to iid 1 (an OPPONENT-side reduction).
        static OPP_DEBUFF: CardDef = CardDef {
            number: "T-OPPD",
            name: "OppDebuffmon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(1),
                                delta: -3000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &METALGREY, &OWN_DEBUFF, &OPP_DEBUFF, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        // Drive the REAL X-evo so the card's own grant is what protects iid 1.
        g.players[0].battle.push(inst(1, &["T-MG"], false));
        g.players[0].battle.push(inst(2, &["T-OWND"], false));
        g.players[0].hand = vec!["BT11-069".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // The OWN-side -3000 applies (the scope is the point of the migration).
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            5000,
            "your OWN effect still reduces the DP (8000 − 3000)"
        );
        // Hand the turn context to p1 for the opponent-side attempt on a fresh board.
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.turn_count = 5;
        g2.memory = -5;
        g2.next_iid = 50;
        let mut me2 = inst(1, &["T-MG", "BT11-069"], false);
        me2.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DpReductionByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g2.players[0].battle.push(me2);
        g2.players[1].battle.push(inst(3, &["T-OPPD"], false));
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r2 = e2.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e2.committed(), &reg, 1),
            8000,
            "the OPPONENT's effect can't reduce the DP"
        );
    }

    // M6: a Digimon carrying `Immunity::DeDigivolve` (granted by the `[When Digivolving]`
    // box) isn't affected by an opponent's ＜De-Digivolve＞ effect — the `Op::DeDigivolve` is a no-op.
    #[test]
    fn dedigivolve_immunity_blocks_de_digivolve() {
        // An opponent's [Main] effect that ＜De-Digivolve 1＞s iid 1.
        static DEDIGI: CardDef = CardDef {
            number: "T-DD",
            name: "DeDigimon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::DeDigivolve {
                                iid: ctx.game.test_reference(1),
                                max: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &METALGREY, &DEDIGI]);
        let mut g = Game::new();
        g.turn = 1; // p1 (opponent of iid 1's owner) acts
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // p0's Lv.5 BT11-069 over a Lv.4 [MetalGreymon] (≥2 cards so ＜De-Digivolve＞ could bite),
        // pre-carrying the M6 De-Digivolve immunity (as the `[When Digivolving]` box grants it).
        let mut me = inst(1, &["T-MG", "BT11-069"], false);
        me.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeDigivolve),
            crate::DurationData::UntilNextTurn,
        ));
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(2, &["T-DD"], false)); // the opponent ＜De-Digivolve＞ source
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let target = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            target.stack().len(),
            2,
            "＜De-Digivolve＞ trashed nothing (immune)"
        );
        assert_eq!(
            target.stack_top().map(String::as_str),
            Some("BT11-069"),
            "top unchanged"
        );
    }
}
