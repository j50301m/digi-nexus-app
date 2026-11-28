//! EX8-054 Justimon (X Antibody)（ジャスティモンX抗体） — Digimon / Black / Lv.6 / DP 12000 / play cost 12 / Mega / Vaccine /
//!   [Cyborg]·[X Antibody].
//! Digivolve: Black Lv.5: Cost 4.
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.6 w/[Justimon] in name w/o [X Antibody] trait: Cost 1
//! [Effect]
//!   ＜Rush＞ ＜Piercing＞ ＜Security A. +1＞
//!   [When Attacking] [Once Per Turn] Activate 1 [When Digivolving] effect of 1 Digimon card with
//!     [Justimon] in its name in this Digimon's digivolution cards as an effect of this Digimon.
//!   [End of Your Turn] [Once Per Turn] If your opponent has an unsuspended Digimon, this Digimon may
//!     attack a player.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//!
//! References: §15-14-1.

use crate::card_query::catalog::ex8_054 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_054::EOT_ATTACK_GATE;
use crate::decision::prompt::catalog::ex8_054::JUSTIMON_PICK;

/// N10 pred: "Lv.6 … w/o [X Antibody] trait" — the level + negative-trait half of the special line
/// (the name half rides `from_name_contains`). Canonical trait spelling is HYPHENATED "X-Antibody".
fn lv6_without_x_antibody(d: &LiveCard<'_>) -> bool {
    d.is_level(6) && !crate::card_query::catalog::ex8_054::TRAIT_EXACT_1.matches(&d)
}

/// `[When Attacking][Once Per Turn]`: activate 1 [When Digivolving] effect of a [Justimon]-named card
/// in this Digimon's digivolution cards, as an effect of this Digimon.
fn when_attacking_activate_box(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(card) = ctx.choose_under_card_prompt(
        &me,
        |d| d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_1.matches(&d),
        &JUSTIMON_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
        target_iid: me.clone(),
        invocation: EffectInvocation {
            as_this_effect: Some(me),

            all_boxes: false,
            under_card: Some(card),
            optional: false,
        },
        when: When::WhenDigivolving,
        include_under: true, // a BURIED [Justimon]-name card's [When Digivolving] box is eligible
        only_bottom: false,
        only_top_under: false,
    }]))
}

/// `[End of Your Turn][Once Per Turn]`: if the opponent has an unsuspended Digimon, this Digimon may
/// attack a player.
fn end_of_turn_attack_player(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn] — only at the end of YOUR turn
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If your opponent has an unsuspended Digimon" — the activation condition.
    let opp = 1 - ctx.controller;
    let opp_has_unsuspended = ctx.game.battle(opp).any(|i| {
        !i.suspended()
            && top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon())
    });
    if !opp_has_unsuspended {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&EOT_ATTACK_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker: me,
        scope: OptionalAttackScope::Player,
        end_of_turn: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-054",
    name: "ジャスティモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    // [Special Digivolution Condition] Lv.6 w/[Justimon] in name w/o [X Antibody] trait: Cost 1.
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: Some("ジャスティモン"),
        from_pred: Some(lv6_without_x_antibody),
        cost: 1,
        condition: |_| true,
    }],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
    properties: &[
        Property::Rush,
        Property::Piercing,
        Property::SecurityAttack(1),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Activate 1 [When Digivolving] effect of 1 Digimon card with [Justimon] in its name in this Digimon's digivolution cards as an effect of this Digimon.",
                "【アタック時】[ターンに1回]このデジモンの進化元にある名称に「ジャスティモン」を含むデジモンカード1枚の【進化時】効果1つをこのデジモンの効果として発揮する。",
                "【攻擊時】［每回合1次］此數碼寶貝的進化元中1張名稱包含「裁決獸」的數碼寶貝卡的1項【進化時】效果將作為此數碼寶貝的效果發揮。",
                "【攻击时】[每回合1次]将此数码宝贝进化源中1张名称中包含“正义兽”的数码宝贝卡牌的1个【进化时】效果作为此数码宝贝的效果发动。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] If your opponent has an unsuspended Digimon, this Digimon may attack a player.",
                "【自分のターン終了時】[ターンに1回]アクティブ状態の相手のデジモンがいるなら、このデジモンでプレイヤーにアタックできる。",
                "【我方回合結束時】［每回合1次］若場上存在對方活動狀態的數碼寶貝，可以使用此數碼寶貝攻擊玩家。",
                "【我方的回合结束时】[每回合1次]若对方场上存在活跃状态的数码宝贝，则可以用此数码宝贝攻击玩家。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_activate_box(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_attack_player(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Justimon]-named Lv.6 source WITHOUT the X-Antibody trait (satisfies the special line) that
    // ALSO carries a [When Digivolving] box — the activate-box target. Its box suspends the opponent's
    // iid 9 (a visible, revert-sensitive effect).
    static JUSTI6: CardDef = CardDef {
        number: "T-JUSTI6",
        name: "ジャスティモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::CYBORG],
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(9),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A [Justimon]-named Lv.6 source WITH the hyphenated X-Antibody trait (excluded by the pred).
    static JUSTI6_XA: CardDef = CardDef {
        number: "T-JUSTI6XA",
        name: "ジャスティモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static PLAIN_UNDER: CardDef = CardDef {
        number: "T-PLNU",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 6,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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

    #[test]
    fn static_shape() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.dp, 12000);
        assert!(CARD.properties.contains(&Property::Rush));
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(CARD.properties.contains(&Property::SecurityAttack(1)));
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        let c = &CARD.conditional_digivolve_from[0];
        assert_eq!((c.from_name_contains, c.cost), (Some("ジャスティモン"), 1));
        assert!(
            c.from_pred.is_some(),
            "the X-Antibody exclusion must ride from_pred"
        );
        assert!(
            !lv6_without_x_antibody(&LiveCard::loose(&CARD)),
            "X-Antibody Lv.6 Justimon is NOT a cost-1 source"
        );
        assert!(
            !lv6_without_x_antibody(&LiveCard::loose(&JUSTI6_XA)),
            "X-Antibody trait excluded (\"w/o\")"
        );
        assert!(
            lv6_without_x_antibody(&LiveCard::loose(&JUSTI6)),
            "plain Lv.6 Justimon IS a cost-1 source"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "canonical hyphen trait"
        );
        assert_eq!(CARD.effects.len(), 2);
    }

    // [When Attacking]: with a [Justimon]-name card under this Digimon → activate its [When Digivolving]
    // box (which suspends opponent iid 9). Revert-proof: with only a NON-[Justimon] under-card the offer
    // is never made (the gate is skipped).
    #[test]
    fn when_attacking_activates_buried_justimon_box() {
        for (under, expect_box) in [("T-JUSTI6", true), ("T-PLNU", false)] {
            let reg = Registry::new(vec![&CARD, &JUSTI6, &PLAIN_UNDER, &OPP]);
            let mut g = Game::new();
            g.turn = 0;
            g.next_iid = 30;
            g.players[0]
                .battle
                .push(inst(1, &[under, "EX8-054"], false));
            g.players[1].battle.push(inst(9, &["T-OPP"], false));
            let answers = [Answer::Bool(true)];
            let ctx = Ctx::test_new(
                &g,
                &reg,
                Some(1),
                Some("EX8-054".into()),
                0,
                crate::LiveEvent::Attacking {
                    iid: 1,
                    target: crate::AttackTargetData::Player,

                    facts: None,
                },
                When::WhenAttacking,
                None,
                None,
                None,
                &answers,
                0,
            );
            let got = matches!(
                when_attacking_activate_box(&ctx).expect("no pause"),
                crate::OutcomeData::Sequence(ref ops) if ops.iter().any(|o| matches!(
                    o, crate::OpData::ActivateEffectBox { target_iid, when: When::WhenDigivolving, include_under: true, .. } if target_iid == &ctx.game.test_reference(1)
                ))
            );
            assert_eq!(
                got, expect_box,
                "activate-box offered iff a [Justimon] dv card is present"
            );
        }
    }

    // Box coverage: the same `[When Attacking]` (effect[0]) driven through `Engine` — the
    // sibling builds a `Ctx` by hand, so the box never executed inside a run. The buried
    // [Justimon]'s [When Digivolving] body suspends the opponent's iid 9.
    #[test]
    fn when_attacking_activates_buried_box_through_engine() {
        let reg = Registry::new(vec![&CARD, &JUSTI6, &PLAIN_UNDER, &OPP, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-PLNU", "T-JUSTI6", "EX8-054"], false));
        g.players[1].battle.push(inst(9, &["T-OPP"], false));
        // ＜Security A. +1＞ checks 2 — keep enough so the game does not end mid-test.
        g.players[1].security = vec!["T-SEC".into(); 4];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[], // the mandatory single qualifying box needs no activation answer
        );
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| i.suspended),
            "the activated [When Digivolving] body suspended the opponent's Digimon"
        );
        assert_eq!(
            e.committed().memory,
            2,
            "the non-Justimon under-card is never invoked"
        );
    }

    // [End of Your Turn][OPT]: with an unsuspended opponent Digimon, this Digimon may attack a player.
    // Revert-proof end-to-end: the attack checks the opponent's security.
    #[test]
    fn end_of_turn_attacks_player_when_opp_has_unsuspended() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX8-054"], false));
        g.players[1].battle.push(inst(9, &["T-OPP"], false)); // an unsuspended opponent Digimon
        g.players[1].security = vec!["T-SEC".into()];
        g.players[1].deck = vec!["T-SEC".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the end-of-turn attack gate
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            0,
            "the end-of-turn attack checked security"
        );
        assert_eq!(c.turn, 1, "the turn then handed over");
    }

    // [End of Your Turn][OPT]: with the opponent's ONLY Digimon suspended, the condition fails → no
    // attack (the turn just hands over untouched).
    #[test]
    fn end_of_turn_no_attack_when_opp_all_suspended() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX8-054"], false));
        g.players[1].battle.push(inst(9, &["T-OPP"], true)); // SUSPENDED → condition fails
        g.players[1].security = vec!["T-SEC".into()];
        g.players[1].deck = vec!["T-SEC".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Pass),
            StepResult::Idle,
            "no dead gate is asked"
        );
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 1, "no attack happened");
        assert_eq!(c.turn, 1);
    }

    // `conditional_digivolve_from`, actually taken: the alternate line is a claim about a real
    // digivolution, so it is proved by completing one. The source deliberately FAILS every printed
    // requirement, so the line that got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "ジャスティモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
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
        g.players[0].hand = vec!["EX8-054".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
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
            Some("EX8-054"),
            "digivolved onto the source"
        );
    }
}
