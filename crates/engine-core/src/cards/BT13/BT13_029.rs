//! BT13-029 MachGaogamon（マッハガオガモン） — Digimon / Blue / Lv.5 / DP 7000 / play 7 / digivolve Blue 3 from Lv.4
//! Traits: Cyborg · Form Ultimate · Attribute Data
//! [Effect] [When Attacking] If your opponent has 8 or more cards in their hand, for the turn, this
//!   Digimon's attack target can't be switched.
//! [Inherited] [All Turns][Once Per Turn] When an effect adds cards to your opponent's hand,
//!   unsuspend this Digimon.
//! [Security] (none)
//! Q&A: Q2280 — "attack target can't be switched" is STRONGER than "can't be blocked": it also
//!   blocks effect-driven target switches (e.g. "switch the target of attack to this Digimon") AND a
//!   ＜Blocker＞ block (a §12-1-1 target switch).
//!
//! References: §11-2, §15-8-3-9.

use crate::cards::prelude::*;

/// [When Attacking]: if the OPPONENT has 8+ cards in hand, this Digimon's attack target can't change
/// FOR THE TURN (Q2280: stronger than ＜Unblockable＞ — also bars effect / ＜Raid＞ / ＜Blocker＞
/// switches). No pick → no `PromptText` needed. The hand-size condition is read HERE, once; the lock
/// it grants then runs to the end of the turn regardless of what the hand does afterwards.
fn when_attacking_lock_target(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if ctx.game.hand_len(opp) < 8 {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![attack_target_lock_for(
        me,
        Duration::ThisTurn,
    )]))
}

/// inherited [All Turns][Once Per Turn]: when an effect adds cards to the OPPONENT's hand, unsuspend
/// the carrier. `When::OpponentCardAddedToHand` is the broadcast delivered only to the
/// hand-grower's opponent (the carrier's controller); defensively re-check the grown player.
fn inherited_opp_hand_grew_unsuspend(ctx: &Ctx) -> RunResult {
    let Event::CardAddedToHand { player, count } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player == ctx.controller || count == 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-029",
    name: "マッハガオガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an effect adds cards to your opponent's hand, unsuspend this Digimon.",
                "【お互いのターン】[ターンに1回]効果で相手の手札が増えたとき、このデジモンをアクティブにする。",
                "【雙方回合】［每回合1次］對方因效果而增加手牌時，此數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当对方的手牌因效果而增加时，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If your opponent has 8 or more cards in their hand, for the turn, this Digimon's attack target can't be switched.",
                "【アタック時】相手の手札が8枚以上なら、このターンの間、このデジモンのアタックの対象は変更されない。",
                "【攻擊時】若對方手牌8張以上時，在這個回合，此數碼寶貝的攻擊對象無法變更。",
                "【攻击时】若对方持有8张或更多手牌，则本回合中，此数码宝贝的攻击对象不会被变更。",
            ),
        },
    ],
    effects: &[
        // [When Attacking]: if opp hand ≥ 8, this Digimon's attack target can't change for the turn.
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_lock_target(ctx),
            },
        ),
        // [Inherited][All Turns][Once Per Turn]: opponent's hand grew by an effect → unsuspend self.
        Effect::new(
            When::OpponentCardAddedToHand,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opp_hand_grew_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HC",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 [Main] Digimon whose effect grows p1's OWN hand by 2 → OpponentCardAddedToHand on p0.
    static GROWER: CardDef = CardDef {
        number: "T-GROW",
        name: "Growmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 2,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // A MachGaogamon attack with opp hand ≥ 8 resolves cleanly — the lock refuses switches, it must
    // not refuse the attack itself.
    #[test]
    fn attacking_with_opp_hand_8_resolves() {
        let reg = Registry::new(vec![&CARD, &BASE, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT13-029", "T-BASE"], false));
        g.players[1].hand = vec!["T-HC".into(); 8];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle, "the attack resolves with no error");
    }

    // box0 [When Attacking]: with opp hand ≥ 8, ＜Blocker＞ can't redirect this attack — the offer
    // is barred, so the ＜Blocker＞ never pays the §12-1-7 suspend cost.
    #[test]
    fn when_attacking_lock_suppresses_blocker() {
        static BLOCKER: CardDef = CardDef {
            number: "T-BLK29",
            name: "T-BLK29",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(4),
            properties: &[Property::Blocker],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &HANDCARD, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        // BT13-029 must be the TOP of its stack for its own (non-inherited) box0 to be live.
        g.players[0]
            .battle
            .push(inst(1, &["T-BASE", "BT13-029"], false));
        g.players[1].hand = vec!["T-HC".into(); 8];
        g.players[1].battle.push(inst(2, &["T-BLK29"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the ＜Blocker＞ never suspended (the block was barred by the attack-target lock)"
        );
    }

    // (the printed live-span): 「このターンの間」/"for the turn" fixes the hand-size
    // condition ONCE, when the trigger resolves. The opponent emptying their hand afterwards does
    // not give the lock back for a LATER attack in the same turn.
    //
    // The legacy shape marked only the in-flight attack, so the second declaration re-sampled
    // the hand (now 7) and found no lock — the ＜Blocker＞ redirected. `act_scripted(&[])` fails on
    // exactly that: an unscripted block pause.
    #[test]
    fn the_turn_long_lock_outlives_the_hand_size_condition() {
        static BLOCKER: CardDef = CardDef {
            number: "T-BLK29B",
            name: "T-BLK29B",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(4),
            properties: &[Property::Blocker],
            ..CardDef::EMPTY
        };
        // A vanilla Tamer as security: §13-1-8-2 trashes it with no battle and no decision.
        static SEC: CardDef = CardDef {
            number: "T-SEC29",
            name: "Secmon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &HANDCARD, &BLOCKER, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        // BT13-029 must be the TOP of its stack for its own (non-inherited) box0 to be live.
        g.players[0]
            .battle
            .push(inst(1, &["T-BASE", "BT13-029"], false));
        g.players[1].hand = vec!["T-HC".into(); 9]; // ≥ 8 when the first attack is declared
        g.players[1].battle.push(inst(2, &["T-BLK29B"], false));
        g.players[1].security = vec!["T-SEC29".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let after_first = e.committed();
        assert!(
            after_first.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "attack 1: the ＜Blocker＞ was never offered (opponent hand was 9)"
        );

        // Same turn: the opponent spends down to 7 cards and the attacker unsuspends (either is an
        // ordinary counter-timing effect). Neither touches the lock the first attack already granted.
        let mut g2 = after_first.clone();
        g2.players[1].hand.truncate(7);
        if let Some(a) = g2.players[0].battle.iter_mut().find(|i| i.iid == 1) {
            a.suspended = false;
        }
        assert_eq!(g2.turn_count, 3, "still the same turn");
        let mut e2 = Engine::new(g2, &reg);
        act_scripted(
            &mut e2,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e2.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "attack 2: the lock still holds for the turn — the ＜Blocker＞ is still not offered, \
             even though the hand is now 7"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "both attacks reached the player and checked security"
        );
    }

    // inherited: an effect grows the OPPONENT's hand → unsuspend this (suspended) Digimon.
    #[test]
    fn inherited_unsuspends_when_opponent_hand_grows() {
        let reg = Registry::new(vec![&CARD, &BASE, &GROWER, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        let mut carrier = inst(1, &["BT13-029", "T-BASE"], true);
        carrier.suspended = true;
        g.players[0].battle.push(carrier);
        g.players[1].hand = vec!["T-GROW".into()];
        g.players[1].deck = vec!["T-HC".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "MachGaogamon unsuspended when the opponent's hand grew"
        );
    }
}
