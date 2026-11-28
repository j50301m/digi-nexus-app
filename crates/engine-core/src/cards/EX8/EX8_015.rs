//! EX8-015 WarGrowlmon (X Antibody)（メガログラウモンX抗体） — digimon / red·purple / Lv.5 / DP 8000 / play 8 / Ultimate / Virus / [Cyborg]·[X Antibody].
//! Digivolve: colors red·purple; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕「メガログラウモン」:コスト1
//! 【進化時】相手のターン終了まで、このデジモンは手札/デッキに戻らず、DP+3000。その後、このデジモンの進化元に「メガログラウモン」/「X抗体」があるなら、DP10000以下の相手のデジモン1体を消滅させる。
//! Inherited: ≪Sアタック+1≫（このデジモンがチェックする枚数+1）
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_015::DELETE_PICK;

/// Whether this Digimon's OWN digivolution cards (below the top) contain a card NAMED [WarGrowlmon]
/// or NAMED [X Antibody] (both alias-aware).
///
/// BOTH brackets are bare, so both are §2-3-1-2 exact NAME references — Q1827 rules on this exact
/// "if [X] or [X Antibody] is in this Digimon's digivolution cards" wording that a card carrying the
/// [X-Antibody] TRAIT does NOT count; only a card whose NAME is [X Antibody] does.
fn self_dv_has_wargrowlmon_or_x_antibody(ctx: &Ctx) -> bool {
    let Some(me) = ctx.self_iid.clone() else {
        return false;
    };
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex8_015::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::ex8_015::NAME_EXACT_2)
}

/// `[When Digivolving]`: grant self ReturnByEffects immunity + +3000 DP until the opponent's turn
/// ends; then, if [WarGrowlmon]/[X Antibody] in dv cards, delete 1 opponent Digimon ≤10000 DP.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    let buffs: Vec<Op> = vec![
        // "can't be returned to hands or decks" — one immunity covers both (§15-1-3).
        Op::GrantImmunity {
            targets: vec![me.clone()],
            immunity: Immunity::ReturnByEffects,
            duration: dur.clone(),
        },
        Op::ModifyDp {
            iid: me,
            delta: 3000,
            duration: dur,
        },
    ];
    Ok(Outcome::then_sequence(buffs, |ctx, _applied| {
        delete_if_named_under(ctx)
    }))
}

fn delete_if_named_under(ctx: &Ctx) -> RunResult {
    if self_dv_has_wargrowlmon_or_x_antibody(ctx)
        && let Some(target) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(10000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )?
    {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX8-015",
    name: "メガログラウモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // §4-24: the printed Red/Purple Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [WarGrowlmon]: Cost 1 (bare-bracket exact name).
        DigivolveReq {
            cost: 1,
            name_exact: Some("メガログラウモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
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
            "[When Digivolving] Until the end of your opponent's turn, this Digimon can't be returned to hands or decks and gets +3000 DP. Then, if [WarGrowlmon] or [X Antibody] is in this Digimon's digivolution cards, delete 1 of your opponent's Digimon with 10000 or less DP.",
            "【進化時】相手のターン終了まで、このデジモンは手札/デッキに戻らず、DP+3000。その後、このデジモンの進化元に「メガログラウモン」/「X抗体」があるなら、DP10000以下の相手のデジモン1体を消滅させる。",
            "【進化時】在對方回合結束前，此數碼寶貝不會放回手牌/卡組、DP值+3000。之後，若此數碼寶貝的進化元中有「大古拉獸」/「X抗體」，消滅對方1隻DP值10000以下的數碼寶貝。",
            "【进化时】直到对方的回合结束为止，此数码宝贝不会放回到手牌/卡组，且DP+3000。此后，若此数码宝贝的进化源中存在“大古拉兽”/“X抗体”，则消灭对方1只DP不高于10000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    // [Inherited] ＜Security A. +1＞ — role-scoped keyword grant (live only while buried under a host).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WARGROWLMON: CardDef = CardDef {
        number: "T-WG",
        name: "メガログラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A Lv.4 base that is NOT named "WarGrowlmon" but CARRIES the [X-Antibody] trait — the §2-3-1-2
    // NEGATIVE fixture: a trait carrier must NOT satisfy the [X Antibody] name bracket (Q1827).
    static XBASE: CardDef = CardDef {
        number: "T-XB",
        name: "Xbasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A card literally NAMED "X Antibody" (the BT9-109 shape), carrying NO [X-Antibody] trait — the
    // §2-3-1-2 POSITIVE fixture.
    static XA_NAMED: CardDef = CardDef {
        number: "T-XANAME",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static FOE10000: CardDef = CardDef {
        number: "T-F10",
        name: "Foe10000",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FOE11000: CardDef = CardDef {
        number: "T-F11",
        name: "Foe11000",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 60;
        g
    }

    // [When Digivolving] over a [WarGrowlmon] base: +3000 DP, ReturnByEffects immunity, and (since
    // [WarGrowlmon] is in dv cards) delete a ≤10000 opponent Digimon.
    #[test]
    fn digivolving_buffs_self_and_deletes_le_10000() {
        let reg = Registry::new(vec![&CARD, &WARGROWLMON, &FOE10000, &FOE11000]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-WG"])); // Red Lv.4 WarGrowlmon base
        g.players[0].hand = vec!["EX8-015".into()];
        g.players[1].battle.push(inst(10, &["T-F10"])); // 10000 (≤10000, deletable)
        g.players[1].battle.push(inst(11, &["T-F11"])); // 11000 (NOT deletable)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 40, "resume loop did not converge");
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // cheapest special line
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&DELETE_PICK) =>
                {
                    assert_eq!(crate::effective_dp(e.game(), &reg, 1), 11000);
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .is_some_and(|i| i.buffs().iter().any(|b| matches!(
                                b.kind,
                                BuffKind::Immune(Immunity::ReturnByEffects)
                            )))
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000,
            "+3000 DP (8000 base → 11000)"
        );
        let wg = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("WarGrowlmon-X alive");
        assert!(
            wg.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::ReturnByEffects))),
            "granted ReturnByEffects immunity"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤10000 foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 11000 foe survived"
        );
    }

    /// Drive the `[When Digivolving]` body directly over a stack of `[under, EX8-015]` (with one
    /// deletable 10000 DP foe) and return whether the conditional delete fired.
    fn deletes_over_under_card(reg: &Registry, under: &str) -> bool {
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &[under, "EX8-015"]));
        g.players[1].battle.push(inst(10, &["T-F10"])); // 10000 DP (≤10000, deletable)
        let answers = [Answer::Iids(vec![10])]; // the delete pick chooses the ≤10000 foe
        let ctx = Ctx::test_new(
            &g,
            reg,
            Some(1),
            Some("EX8-015".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { then, .. } =
            when_digivolving(&ctx).expect("no pause")
        else {
            panic!("expected buffs then delete");
        };
        match then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![
                crate::OpReportData::Took,
                crate::OpReportData::Took,
            ]),
        )
        .expect("no pause")
        {
            crate::OutcomeData::Sequence(ops) => ops
                .iter()
                .any(|o| matches!(&(o), crate::OpData::Delete { iid: expected_instance_0 } if expected_instance_0.eq(&ctx.game.test_reference(10)))),
            crate::OutcomeData::Nothing => false,
            other => panic!("expected delete ops, got {other:?}"),
        }
    }

    // §2-3-1-2 / Q1827, POSITIVE half: an under-card whose NAME is [X Antibody] (carrying no
    // [X-Antibody] trait) satisfies the bracket → the ≤10000 DP delete fires.
    #[test]
    fn x_antibody_named_under_card_deletes() {
        let reg = Registry::new(vec![&CARD, &XA_NAMED, &FOE10000]);
        assert!(
            deletes_over_under_card(&reg, "T-XANAME"),
            "a card NAMED [X Antibody] satisfies the bracket"
        );
    }

    // §2-3-1-2 / Q1827, NEGATIVE half: an under-card carrying only the [X-Antibody] TRAIT (named
    // neither [WarGrowlmon] nor [X Antibody]) does NOT satisfy the bracket → no delete.
    #[test]
    fn x_antibody_trait_only_under_card_does_not_delete() {
        let reg = Registry::new(vec![&CARD, &XBASE, &FOE10000]);
        assert!(
            !deletes_over_under_card(&reg, "T-XB"),
            "the [X-Antibody] TRAIT does not satisfy the [X Antibody] name bracket (Q1827)"
        );
    }

    // REVERT-PROOF: over a PLAIN Lv.4 base (no [WarGrowlmon] name / [X Antibody] trait in dv cards),
    // the buffs still apply but NO deletion happens.
    #[test]
    fn no_delete_without_wargrowlmon_or_x_antibody_in_dv() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &FOE10000]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-P4"])); // Red Lv.4, NOT WarGrowlmon, no X Antibody
        g.players[0].hand = vec!["EX8-015".into()];
        g.players[1].battle.push(inst(10, &["T-F10"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 40, "resume loop did not converge");
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000,
            "+3000 DP still applies unconditionally"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no deletion without [WarGrowlmon]/[X Antibody] in dv cards"
        );
    }

    #[test]
    fn inherited_security_attack_plus_1() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = base_game();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["EX8-015", "T-TOP"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "inherited ＜Security A. +1＞ live while buried under a host"
        );
    }
}
