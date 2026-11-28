//! BT20-054 Bulbmon（バルブモン） — Digimon / Black / Lv.5 / DP 7000 / play cost 7 / Ultimate / Data / [Machine].
//! Digivolve: Black 3 from Lv.4.
//! [Effect]
//!   ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!     opponent to attack it instead.)
//!   [Opponent's Turn] When this Digimon would leave the battle area, you may play 1 play cost 4 or
//!     lower Digimon card from this Digimon's digivolution cards without paying the cost.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the
//!     attack target to this Digimon.
//! [Security] (none)
//! Q&A: (no official Q&A).
//!
//! References: §15-8-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_054::PLAY_GATE;
use crate::decision::prompt::catalog::bt20_054::PLAY_PICK;
use crate::decision::prompt::catalog::bt20_054::REDIRECT_GATE;

/// A Digimon card with play cost 4 or lower (the under-card free-play filter).
fn digimon_le_cost4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.is_play_cost_at_most(4)
}

/// `[Opponent's Turn]` `When::WouldLeaveSelf`: when Bulbmon would leave, MAY free-play 1 ≤cost4 Digimon
/// from its OWN digivolution cards. Does NOT prevent the leave.
fn would_leave_self(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn] only
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // This Digimon's under-cards (strictly below the active top) that are ≤cost4 Digimon. The host is
    // still on the field here (the leave runs before the stack scatters).
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| digimon_le_cost4(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[Opponent's Turn][Once Per Turn]`: when an opponent Digimon attacks, MAY redirect the
/// attack to THIS Digimon (no "by X" cost).
fn inherited_redirect(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&REDIRECT_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
        target: AttackTarget::Digimon(me),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-054",
    name: "バルブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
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
    traits: &[crate::TypeTrait::MACHINE],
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
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When this Digimon would leave the battle area, you may play 1 play cost 4 or lower Digimon card from this Digimon's digivolution cards without paying the cost.",
                "【相手のターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、登場コスト4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【對方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，1張登場消耗值4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【对方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张登场费用不高于4的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_self(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| inherited_redirect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER4: CardDef = CardDef {
        number: "T-U4",
        name: "Under4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER5: CardDef = CardDef {
        number: "T-U5",
        name: "Under5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        // a [Main] deleter to force Bulbmon to leave.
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
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OWN: CardDef = CardDef {
        number: "T-OWN",
        name: "Ownmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-054"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }

    // [Opponent's Turn] WouldLeaveSelf: when Bulbmon would leave (effect Delete), it may play a ≤cost4
    // Digimon from its OWN under-cards for free — the Digimon enters, Bulbmon still leaves.
    #[test]
    fn would_leave_plays_le_cost4_undercard_for_free() {
        let reg = Registry::new(vec![&CARD, &UNDER4, &UNDER5, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's effect deletes p0's Bulbmon (an effect leave)
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 50;
        // p0 Bulbmon (iid 1) with a ≤cost4 (U4) and a >cost4 (U5) under-card.
        g.players[0]
            .battle
            .push(inst(1, &["T-U5", "T-U4", "BT20-054"]));
        // p1 has the deleter Digimon.
        g.players[1].battle.push(inst(21, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 21 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play the under-card
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // pick U4
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Bulbmon still left (no prevent)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-U4".to_string()]),
            "the ≤cost4 under-card was played to the battle area for free"
        );
    }

    // The >cost4 under-card is NOT a candidate: with ONLY a cost-5 under-card, no gate is offered.
    #[test]
    fn over_cost4_undercard_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &UNDER5, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-U5", "BT20-054"])); // only a cost-5 under-card
        g.players[1].battle.push(inst(21, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 21 });
        let mut any_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                any_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(!any_gate, "no play offered with only a >cost4 under-card");
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "Bulbmon still left"
        );
    }

    // inherited [Opponent's Turn][Once Per Turn] redirect: an opponent attack against the player is
    // switched to this Digimon (carrying Bulbmon) when the player accepts the gate.
    #[test]
    fn inherited_redirects_attack_to_self() {
        let reg = Registry::new(vec![&CARD, &OWN, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -5; // on the CURRENT turn holder's (p1's) side, §16-16, so the attack stays legal
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-054", "T-OWN"])); // carrier with Bulbmon inherited
        g.players[1].battle.push(inst(10, &["T-ATK"])); // the attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // redirect to iid 1
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the redirect gate was offered on a real attack");
        let c = e.committed();
        assert!(
            c.current_attack.is_none()
                || matches!(c.current_attack.as_ref(), Some(a) if a.target == crate::AttackTargetData::Digimon(1)),
            "the attack target was switched to Bulbmon's carrier"
        );
    }

    // box1 the inherited [Opponent's Turn][OPT] redirect, driven so the attack is provably legal
    // (memory kept on the CURRENT turn holder's side, §16-16) and the redirect gate is actually
    // offered and accepted.
    #[test]
    fn inherited_redirect_switches_a_real_attack_onto_the_carrier() {
        static WEAK_TARGET: CardDef = CardDef {
            number: "T-WEAKT",
            name: "Weakターゲットモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OWN, &ATTACKER, &WEAK_TARGET]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -5; // on the CURRENT turn holder's side, §16-16, so the attack stays legal
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-054", "T-OWN"])); // carrier with Bulbmon inherited
        let mut orig = inst(2, &["T-WEAKT"]);
        orig.suspended = true; // the original declared target
        g.players[0].battle.push(orig);
        g.players[1].battle.push(inst(10, &["T-ATK"])); // the attacker (6000 DP)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the redirect gate was offered on a real attack");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the original weak target survived (the attack was redirected off it)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier (5000 DP T-OWN) took the redirected hit and lost to the 6000 DP attacker"
        );
    }
}
