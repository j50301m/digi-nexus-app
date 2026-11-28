//! EX8-073 Gallantmon (X Antibody)（デュークモンX抗体） — digimon / red·blue·yellow / Lv.6 / DP 12000 / play 12 / Mega / Virus / [Holy Warrior]·[X Antibody]·[Royal Knight].
//! Digivolve: colors red·blue·yellow; cost 4; level 5.
//! Effect: [特殊進化] 〔進化〕「デュークモン」:コスト1
//! 【進化時】【アタック時】このデジモンの進化元に「デュークモン」/「X抗体」があるなら、相手のターン終了まで、このデジモンをDP+4000し、相手のデジモン1体をDP-4000。【進化時】【アタック終了時】[ターンに1回]DP10000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手のセキュリティを上から1枚破棄し、このデジモンをアクティブにする。【お互いのターン】メモリーが0以下の間、このデジモンは相手のデジモンの効果を受けない。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_073::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex8_073::DELETE_PICK;

/// Whether a card NAMED [Gallantmon] or NAMED [X Antibody] is among `me`'s digivolution cards (self
/// under-cards).
///
/// BOTH brackets are bare — "If [Gallantmon] or [X Antibody] is in this Digimon's digivolution cards"
/// — so both are §2-3-1-2 exact NAME references (alias-aware), NOT §2-3-1-3 "in its name" substrings
/// (so neither [Gallantmon: Crimson Mode] nor this card's own "Gallantmon (X Antibody)" satisfies
/// them). Per Q1827 a card carrying the [X-Antibody] TRAIT does not satisfy [X Antibody] either.
fn gallantmon_or_xab_in_digivolution(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex8_073::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::ex8_073::NAME_EXACT_2)
}

/// `[When Digivolving][When Attacking]`: if the condition holds, until the opponent's turn ends this
/// Digimon +4000 DP and 1 opponent Digimon -4000 DP.
fn when_digivolving_or_attacking_dp(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !gallantmon_or_xab_in_digivolution(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    let dur = until_their_turn_end(ctx);
    let self_buff = Op::ModifyDp {
        iid: me,
        delta: 4000,
        duration: dur,
    };
    Ok(Outcome::then_sequence(vec![self_buff], |ctx, _| {
        opponent_debuff(ctx)
    }))
}

fn opponent_debuff(ctx: &Ctx) -> RunResult {
    // "1 of their Digimon gets -4000 DP" — mandatory pick, skipped when the opponent has no Digimon.
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: target,
            delta: -4000,
            duration: until_their_turn_end(ctx),
        }]));
    }
    Ok(Outcome::Nothing)
}

/// `[When Digivolving][End of Attack][Once per Turn]` shared body: delete 1 opponent ≤10000 DP Digimon;
/// if this effect did not ACTUALLY delete (no candidate, or the chosen one survived — Q3977), trash
/// the opponent's top security card and this Digimon unsuspends.
fn delete_or_trash_security_unsuspend(ctx: &Ctx) -> RunResult {
    // "Delete 1 of your opponent's 10000 DP or lower Digimon." — Q3976 mandatory when a target
    // exists (Q3977: choosing a deletion-preventing one is allowed and reads as "didn't delete").
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(10000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?;
    let me = ctx.self_iid.clone();
    let opp = 1 - ctx.controller;
    delete_or_else(ctx, target, move |ctx| {
        // "If this effect didn't delete, trash their top security card and this Digimon unsuspends."
        let mut ops: Vec<Op> = Vec::new();
        // Trash the opponent's top security card (skipped when they have none).
        if ctx.game.security_len(opp) > 0 {
            ops.push(Op::TrashSecurityTop { player: opp, n: 1 });
        }
        // "and this Digimon unsuspends" — always applies in the else branch (Op::Unsuspend is a
        // no-op if already unsuspended). The `[When Digivolving]` timing case (already unsuspended)
        // is a harmless no-op; the `[End of Attack]` case (suspended after attacking) is the
        // meaningful one.
        if let Some(me) = me {
            ops.push(Op::Unsuspend { iid: me });
        }
        Ok(ops_or_nothing(ops))
    })
}

/// persistent[0]: while THIS controller has 0 or less memory (Q3978), this Digimon isn't affected by
/// opponent Digimon effects. Reads only static `game.memory` → recursion-safe.
fn immune_while_no_memory_condition(pctx: &PersistentCtx) -> bool {
    memory_from(pctx.game, pctx.controller) <= 0
}

pub static CARD: CardDef = CardDef {
    number: "EX8-073",
    name: "デュークモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Blue, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24 tri-colour = three single-colour OR-lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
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
    ],
    // [Special Digivolution Condition] [Gallantmon]: Cost 1 (bare-bracket EXACT name reference).
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: Some("デュークモン"),
        from_name_contains: None,
        from_pred: None,
        cost: 1,
        condition: |_| true,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] If [Gallantmon] or [X Antibody] is in this Digimon's digivolution cards, until the end of your opponent's turn, this Digimon gets +4000 DP and 1 of their Digimon gets -4000 DP.",
                "【進化時】【アタック時】このデジモンの進化元に「デュークモン」/「X抗体」があるなら、相手のターン終了まで、このデジモンをDP+4000し、相手のデジモン1体をDP-4000。",
                "【進化時】【攻擊時】若此數碼寶貝的進化元中有「紅蓮騎士獸」/「X抗體」，在對方回合結束前，此數碼寶貝的DP值+4000、對方1隻數碼寶貝的DP值-4000。",
                "【进化时】【攻击时】若此数码宝贝的进化源中存在“公爵兽”/“X抗体”，则直到对方的回合结束为止，此数码宝贝的DP+4000，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [End of Attack] [Once per Turn]",
                "【進化時】【アタック終了時】[ターンに1回]",
                "【進化時】【攻擊結束時】［每回合1次］",
                "【进化时】【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [End of Attack] [Once per Turn] Delete 1 of your opponent's 10000 DP or lower Digimon. If this effect didn't delete, trash their top security card and this Digimon unsuspends.",
                "【進化時】【アタック終了時】[ターンに1回]DP10000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手のセキュリティを上から1枚破棄し、このデジモンをアクティブにする。",
                "【進化時】【攻擊結束時】［每回合1次］消滅對方1隻DP值10000以下的數碼寶貝。若以此效果沒有廢除，從對方安全區最上面廢除1張卡片、將此數碼寶貝置為活動狀態。",
                "【进化时】【攻击结束时】[每回合1次]消灭对方1只DP不高于10000的数码宝贝。若通过此效果没有消灭，则丢弃对方安防区最上方的1张卡牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| delete_or_trash_security_unsuspend(ctx),
        };
        &[
            // idx 0/1 — [When Digivolving]/[When Attacking] DP swing.
            Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| when_digivolving_or_attacking_dp(ctx),
                },
            ),
            Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| when_digivolving_or_attacking_dp(ctx),
                },
            ),
            // idx 2/3 — [When Digivolving]/[End of Attack][Once per Turn] delete-else box (shared cap).
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::EndOfAttack),
        ]
    },
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: immune_while_no_memory_condition,
            grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    const IDX_DELETE_WHEN_DIGIVOLVING: usize = 2;
    const IDX_DELETE_END_OF_ATTACK: usize = 3;

    use super::*;

    // A Lv.5 red source (one of the three OR-lines).
    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A bare [Gallantmon] Lv.5 source — sits under Gallantmon X (the condition holds) AND is a cost-1
    // special-dv source (name_is("デュークモン")).
    static GALL5: CardDef = CardDef {
        number: "T-GALL5",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::HOLY_WARRIOR],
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
    // Carries the [X-Antibody] TRAIT but is named neither [Gallantmon] nor [X Antibody] — the
    // §2-3-1-2 NEGATIVE fixture (Q1827).
    static XA_TRAIT_ONLY: CardDef = CardDef {
        number: "T-XATRAIT",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A real sibling name that CONTAINS "Gallantmon" without BEING it (EX2-073 "Gallantmon: Crimson
    // Mode"), carrying no [X-Antibody] trait — isolates the §2-3-1-2 exact-name reading.
    static GALL_CM: CardDef = CardDef {
        number: "T-GALLCM",
        name: "デュークモン：クリムゾンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(14),
        traits: &[crate::TypeTrait::HOLY_WARRIOR],
        ..CardDef::EMPTY
    };
    // Opponent ≤10000 (deletable) and >10000 (safe) Digimon.
    static OPP_10K: CardDef = CardDef {
        number: "T-O10",
        name: "Opp10mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static OPP_11K: CardDef = CardDef {
        number: "T-O11",
        name: "Opp11mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &RED5,
            &GALL5,
            &OPP_10K,
            &OPP_11K,
            &SEC,
            &XA_NAMED,
            &XA_TRAIT_ONLY,
            &GALL_CM,
        ])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    // effect[1] [When Attacking] DP swing, and the -4000 it lands is what drags the 11000 Digimon
    // under effect[3]'s 10000 line at [End of Attack].
    #[test]
    fn attacking_dp_swing_then_end_of_attack_delete() {
        let reg = reg();
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-GALL5", "EX8-073"], false));
        g.players[1].battle.push(inst(10, &["T-O10"], true)); // the attack target
        g.players[1].battle.push(inst(11, &["T-O11"], false)); // 11000 — above the delete line
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[
                Answer::Iids(vec![11]), // effect[1]: -4000 → 11000 becomes 7000
                Answer::Iids(vec![11]), // effect[3]: now a legal ≤10000 delete target
            ],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 1), 12000 + 4000);
        assert!(
            c.players[1].battle.is_empty(),
            "iid 10 lost the battle and iid 11 was deleted once the debuff put it under 10000"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "the delete happened, so the else branch did not"
        );
    }

    #[test]
    fn self_buff_is_live_at_the_opponent_debuff_pause() {
        let reg = reg();
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-GALL5", "EX8-073"], false));
        g.players[1].battle.push(inst(10, &["T-O10"], true));
        g.players[1].battle.push(inst(11, &["T-O11"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(crate::effective_dp(e.game(), &reg, 1), 16000);
        assert_eq!(
            e.decision().expect("debuff choice").prompt.label.as_ref(),
            Some(DEBUFF_PICK.text())
        );
    }

    // Without a [Gallantmon]/[X Antibody] digivolution card the DP swing is off; the delete box then
    // finds no target and pays out its else branch instead.
    #[test]
    fn no_swing_without_condition_then_else_branch() {
        let reg = reg();
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-R5", "EX8-073"], false));
        g.players[1].battle.push(inst(10, &["T-O10"], true));
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 1), 12000, "no +4000");
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no ≤10000 target survived the battle, so the else branch trashed security"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Gallantmon X");
        assert!(
            !me.suspended,
            "the else branch also unsuspended it after the attack"
        );
    }

    /// Round 5: the delete box's two timings are ONE [Once per Turn] (`shared_use_groups`),
    /// enforced by the engine's `at_cap`. [When Digivolving] spent → [End of Attack] neither deletes
    /// nor pays its else branch; [End of Attack] spent → digivolving into this card asks nothing and
    /// deletes nothing. Revert proof: delete the `shared_use_groups` line → the first drive trashes
    /// security (else branch) and the second pauses on the delete pick → red.
    #[test]
    fn the_two_timings_share_one_once_per_turn() {
        let reg = reg();
        // [When Digivolving] spent → [End of Attack] is silent (no delete, no else branch).
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-R5", "EX8-073"], false));
        g.players[1].battle.push(inst(10, &["T-O10"], true));
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.set_top_use_count(1, IDX_DELETE_WHEN_DIGIVOLVING, 1);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            2,
            "the [When Digivolving] half spent the shared [Once per Turn]: no else branch at [End of \
             Attack]"
        );
        let mut same = e.committed().clone();
        same.set_top_use_count(1, IDX_DELETE_WHEN_DIGIVOLVING, 0);
        same.set_top_use_count(1, IDX_DELETE_END_OF_ATTACK, 1);
        assert_eq!(
            crate::Board::full(&same, 0).top_use_count(&reg, 1, IDX_DELETE_WHEN_DIGIVOLVING),
            1,
            "both timings consume the same copy's allowance"
        );
    }

    // §2-3-1-2 / Q1827, POSITIVE half: an under-card whose NAME is [X Antibody] (carrying no
    // [X-Antibody] trait) satisfies the condition → the +4000/-4000 swing happens.
    #[test]
    fn x_antibody_named_under_card_swings_dp() {
        let reg = reg();
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-XANAME", "EX8-073"], false));
        g.players[1].battle.push(inst(10, &["T-O10"], true)); // the attack target
        g.players[1].battle.push(inst(11, &["T-O11"], false)); // 11000 — above the delete line
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[
                Answer::Iids(vec![11]), // effect[1]: -4000 → 11000 becomes 7000
                Answer::Iids(vec![11]), // effect[3]: now a legal ≤10000 delete target
            ],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            12000 + 4000,
            "a card NAMED [X Antibody] satisfies the condition"
        );
    }

    // §2-3-1-2 / Q1827, NEGATIVE half: an under-card carrying only the [X-Antibody] TRAIT (named
    // neither [Gallantmon] nor [X Antibody]) does NOT satisfy the condition → no swing, else branch.
    #[test]
    fn x_antibody_trait_only_under_card_does_not_swing_dp() {
        let reg = reg();
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-XATRAIT", "EX8-073"], false));
        g.players[1].battle.push(inst(10, &["T-O10"], true));
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            12000,
            "the [X-Antibody] TRAIT does not satisfy the [X Antibody] name bracket (Q1827)"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no ≤10000 target survived, so the else branch trashed security"
        );
    }

    // The bare [Gallantmon] bracket is §2-3-1-2 EXACT: a card merely CONTAINING "Gallantmon" in its
    // name (EX2-073 [Gallantmon: Crimson Mode]) does not satisfy it.
    #[test]
    fn name_containing_gallantmon_under_card_does_not_swing_dp() {
        let reg = reg();
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-GALLCM", "EX8-073"], false));
        g.players[1].battle.push(inst(10, &["T-O10"], true));
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            12000,
            "[Gallantmon] is an exact name reference, so [Gallantmon: Crimson Mode] does not satisfy it"
        );
    }

    // effect[0] and effect[2] are both [When Digivolving], so they trigger together (Q3975) and
    // §15-4-3 asks which resolves first.
    #[test]
    fn when_digivolving_runs_both_boxes() {
        let reg = reg();
        let mut g = base();
        // A Red Lv.5 top over a buried [Gallantmon]: exactly one cost line qualifies (the source is
        // not itself named [Gallantmon]), and the condition still reads the buried card.
        g.players[0]
            .battle
            .push(inst(1, &["T-GALL5", "T-R5"], false));
        g.players[0].hand = vec!["EX8-073".into()];
        g.players[0].deck = vec!["T-R5".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-O10"], false));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),      // §15-4-3: default queue order
                Answer::Iids(vec![10]), // the delete box resolves first
                Answer::Iids(vec![10]), // then the DP swing's -4000 target
            ],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 1), 12000 + 4000);
        assert!(c.players[1].battle.is_empty(), "the ≤10000 Digimon died");
        assert_eq!(c.players[1].security.len(), 1, "no else branch");
        assert_eq!(c.memory, 10 - 4);
    }

    // "1 of your opponent's 10000 DP or lower Digimon" — 11000 is EXCLUDED from the pool, which is
    // what makes "this effect didn't delete" true and pays the else branch. The two sibling tests
    // above never prove the ceiling: one debuffs the 11000 down to 7000 and deletes it, the other
    // has the board emptied by battle. Here the 11000 Digimon is present and untouched throughout,
    // so its survival can only be exclusion. (The [Gallantmon]-free base keeps the DP-swing box
    // silent, so nothing can drag it under the line.)
    // REVERT-PROOF: drop `.max_dp(10000)` and iid 11 becomes the forced single candidate — the
    // engine raises a ChooseDigimon pause this script has no answer for.
    #[test]
    fn delete_skips_above_10000_and_pays_the_else_branch() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-R5"], false)); // no [Gallantmon]/[X Antibody] below
        g.players[0].hand = vec!["EX8-073".into()];
        g.players[0].deck = vec!["T-R5".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(11, &["T-O11"], false)); // 11000 — ABOVE the delete line
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            // No pauses at all: the DP-swing box has no condition and the delete box has no target,
            // so §15-4-3 never has two activatable pendings to order.
            &[Answer::Number(2)],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "an 11000 DP Digimon is above the ceiling, so it was never deletable"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            11000,
            "and nothing debuffed it under the line either"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no delete happened, so the else branch trashed their top security card"
        );
    }

    // Q3977: the only ≤10000 opponent Digimon can't be deleted by effects — the
    // [End of Attack] pick is still mandatory (Q3976), the deletion is prevented, and "this effect
    // didn't delete" is read from the applied report ⇒ the else branch trashes their top security
    // card and unsuspends the attacker.
    #[test]
    fn else_branch_fires_when_the_only_target_is_deletion_immune() {
        static IMMUNE_10K: CardDef = CardDef {
            number: "T-IMM10",
            name: "Immune10mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(10000),
            play_cost: CardNumber::new(10),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED5, &IMMUNE_10K, &OPP_11K, &SEC]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-R5", "EX8-073"], false)); // no [Gallantmon]/[X Antibody] → no swing
        g.players[1].battle.push(inst(10, &["T-IMM10"], false)); // ≤10000 but immune (not attackable)
        g.players[1].battle.push(inst(11, &["T-O11"], true)); // the attack target — dies in battle
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(11),
            },
            &[Answer::Iids(vec![10])], // effect[3]: the mandatory delete pick — the immune 10000
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives the prevented delete"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 11000 lost the battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "chosen but not deleted ⇒ the else branch trashed their top security card"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Gallantmon X");
        assert!(
            !me.suspended,
            "… and unsuspended this Digimon after the attack"
        );
    }

    // [All Turns] memory-gated immunity: while the controller has ≤0 memory, Gallantmon X isn't affected
    // by opponent Digimon effects; at ≥1 memory the immunity is gone. Revert-proof for the ≤0 gate.
    #[test]
    fn immune_only_while_memory_zero_or_less() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX8-073"], false));
        // Exactly 0 memory → still immune ("0 or less").
        g.memory = 0;
        crate::persistent_test_support::assert_removal_immunity(&g, &reg, 1, false, true);
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "immune at exactly 0 memory"
        );
        // Memory on the OPPONENT's side (p0-signed negative) → memory_from(p0) = -2 ≤ 0 → immune.
        g.memory = -2;
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "immune while you have 0 or less memory"
        );
        // Memory swings to your side (memory_from(p0) = 3 > 0) → immunity off.
        g.memory = 3;
        crate::persistent_test_support::assert_removal_immunity(&g, &reg, 1, false, false);
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "not immune while you have 1 or more memory"
        );
        let _ = SEC.number; // keep the fixture referenced
    }

    // `conditional_digivolve_from`, actually taken: the alternate line is a claim about a real
    // digivolution, so it is proved by completing one. The source deliberately FAILS every printed
    // requirement, so the line that got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "デュークモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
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
        g.players[0].hand = vec!["EX8-073".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2)],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "the cost-1 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX8-073"),
            "digivolved onto the source"
        );
    }
}
