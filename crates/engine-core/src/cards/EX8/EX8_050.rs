//! EX8-050 Gogmamon（ゴグマモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Vaccine, [Rock].
//! Digivolve: Black Lv.4: Cost 3 (printed same-colour cost-area line).
//! [Effect]
//!   ＜Blocker＞
//!   [On Deletion] Reveal the top 3 cards of your deck. You may play 1 [Mineral] or [Rock] trait
//!     Digimon card with a play cost of 5 or less among them without paying the cost. Trash the rest.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the
//!     attack target to this Digimon.
//! [Security] (none)
//! Q&A: [Q3933] the [On Deletion] can play 1 [Mineral]-trait OR 1 [Rock]-trait Digimon, play cost ≤5.
//!
//! - digivolve: only the printed Black Lv.4 cost-3 line (mono-black, no SDC per oracle).
//!
//! References: §16-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_050::REDIRECT_GATE;

/// "1 [Mineral] or [Rock] trait Digimon card with a play cost of 5 or less" (Q3933).
fn mineral_rock_digimon_le5(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && d.is_play_cost_at_most(5)
        && (crate::card_query::catalog::ex8_050::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex8_050::TRAIT_EXACT_2.matches(&d))
}

/// `[On Deletion]`: reveal top 3, you may play 1 [Mineral]/[Rock] Digimon ≤5 free, trash the rest.
fn on_deletion_reveal_play(ctx: &Ctx) -> RunResult {
    common::reveal_then_play_one(
        ctx,
        3,
        RevealRest::Trash,
        false,
        mineral_rock_digimon_le5,
        |_| Ok(Outcome::Sequence(Vec::new())),
    )
}

/// Inherited `[Opponent's Turn][Once Per Turn]` `When::WhenOpponentAttacks`: you may change the
/// attack target to the CARRIER (this Digimon).
fn inherited_redirect_to_self(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Attacking {
        iid: attacker,
        target,
        ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing);
    };
    // Self can't redirect an attack it is making; redirecting to the current target is no change.
    if *attacker == me || matches!(target, AttackTarget::Digimon(t) if *t == me) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&REDIRECT_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
        target: AttackTarget::Digimon(me),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-050",
    name: "ゴグマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ROCK],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to this Digimon.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象をこのデジモンに変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變更為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为此数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Reveal the top 3 cards of your deck. You may play 1 [Mineral] or [Rock] trait Digimon card with a play cost of 5 or less among them without paying the cost. Trash the rest.",
                "【消滅時】自分のデッキの上から3枚オープンする。その中の特徴に「鉱物型」/「鉱石型」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場できる。残りは破棄する。",
                "【消滅時】從我方卡組最上面翻開3張卡片。其中1張擁有「礦物型」/「礦石型」特徵登場消耗值5以下的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。",
                "【消灭时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“矿物型”/“矿石型”特征且登场费用不高于5的数码宝贝卡牌。剩余的卡牌丢弃。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_reveal_play(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_redirect_to_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A playable [Rock] Digimon with play cost ≤5 (the On-Deletion candidate).
    static ROCK4: CardDef = CardDef {
        number: "T-ROCK4",
        name: "Rock4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    // A non-[Mineral]/[Rock] card (never a candidate → trashed).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter that deletes iid 1 (Cause::Effect → fires [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: Gogmamon deleted by an effect → reveal top 3, play the [Rock] ≤5 free, trash the
    // rest. Revert-sensitive: without the body the [Rock] stays in the deck / doesn't enter.
    #[test]
    fn on_deletion_plays_rock_free() {
        let reg = Registry::new(vec![&CARD, &ROCK4, &PLAIN, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn so p1 activates the deleter
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-050"])); // Gogmamon (p0)
        // Deck top-of-3: ROCK4 (playable), then two PLAIN (trashed). Top = Vec tail.
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-ROCK4".into()];
        g.players[1].battle.push(inst(9, &["T-DEL"])); // deletes iid 1
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    // play the first (only) candidate = ROCK4
                    e.answer_choice(Answer::Indices(if options.is_empty() {
                        vec![]
                    } else {
                        vec![0]
                    }))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("T-ROCK4")),
            "the [Rock] ≤5 was played free from the revealed top 3"
        );
    }

    // Inherited [Opponent's Turn]: an opponent Digimon attacks → redirect to the carrier (buried
    // Gogmamon's host). Revert-proof: the redirect targets the CARRIER iid.
    #[test]
    fn inherited_redirects_attack_to_self() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER]);
        let answers = [Answer::Bool(true)];
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn; p0 carries the box
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(5, &["EX8-050", "T-HOST"])); // Gogmamon under a host
        g.players[1].battle.push(inst(9, &["T-ATK"])); // the opponent attacker
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(5), // self_iid = the carrier host
            Some("EX8-050".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 9,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenOpponentAttacks,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match inherited_redirect_to_self(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(&(o), crate::OpData::SwitchAttackTarget {
                        target: crate::AttackTargetData::Digimon(expected_instance_0)
                    } if expected_instance_0.eq(&ctx.game.test_reference(5)))),
                "redirects the attack to the carrier (iid 5), got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Box coverage: the same inherited redirect (effect[1]) driven through `Engine` — the
    // sibling builds a `Ctx` by hand, so the box never executed inside a run. The attack lands on
    // the 11000 carrier instead of the security stack, and the 4000 attacker dies for it.
    #[test]
    fn inherited_redirect_through_engine_saves_security() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(5, &["EX8-050", "T-HOST"])); // Gogmamon under a host
        g.players[0].security = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(9, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true)], // accept the redirect
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the attack never reached the security stack"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the 4000 attacker lost the battle against the 11000 carrier"
        );
    }

    // No redirect on the CONTROLLER's own turn ([Opponent's Turn] gate).
    #[test]
    fn no_redirect_on_own_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER]);
        let no: [Answer; 0] = [];
        let mut g = Game::new();
        g.turn = 0; // p0's own turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(5, &["EX8-050", "T-HOST"]));
        g.players[1].battle.push(inst(9, &["T-ATK"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(5),
            Some("EX8-050".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 9,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenOpponentAttacks,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                inherited_redirect_to_self(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "[Opponent's Turn] gate → no redirect on the controller's own turn"
        );
    }
}
