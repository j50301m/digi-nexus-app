//! EX3-012 Volcanicdramon（ヴォルケニックドラモン） — Red Digimon, Lv.6, DP 12000, play cost 12, Mega, [Earth Dragon], Virus, rarity SR.
//! Digivolve: Red/Black Lv.5: Cost 4 (§4-24 dual-colour = TWO single-colour OR lines).
//! Effect: [On Play] Delete all of your opponent's Digimon with the lowest DP. If no Digimon is deleted
//!         by this effect, your opponent can't play Digimon with 5000 DP or less until the end of their
//!         turn.
//!         [When Attacking] If you have a Tamer in play, trash the top card of your opponent's security
//!         stack.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q3302, Q4669–Q4672, Q5018, Q6508.

use crate::cards::prelude::*;

fn is_tamer(d: &FieldCard<'_>) -> bool {
    d.is_tamer()
}

/// `[On Play]`: delete all opponent Digimon with the lowest effective DP; if this effect deleted
/// NOTHING (no opponent Digimon, or every lowest-DP target survived), lock their ≤5000-DP plays for
/// the rest of their turn (M4).
fn on_play(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
    // Delete every opponent Digimon sharing the minimum DP (the tie set is fixed before any delete).
    let min_dp = CardNumber::lowest(opp_digimon.iter().map(|iid| ctx.dp(iid)));
    let targets: Vec<Iid> = opp_digimon
        .into_iter()
        .filter(|iid| ctx.dp(iid) == min_dp)
        .collect();
    delete_all_or_else(ctx, targets, move |_ctx| {
        // "If no Digimon is deleted by this effect, your opponent can't play Digimon with 5000 DP
        // or less until the end of their turn."
        Ok(Outcome::Sequence(vec![
            Op::SetOpponentCantPlayDigimonUnderDpByEffect {
                player: opp,
                dp: 5000,
            },
        ]))
    })
}

/// `[When Attacking]`: if the controller has a Tamer in play, trash the top of the opponent's security.
fn when_attacking(ctx: &Ctx) -> RunResult {
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, is_tamer) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-012",
    name: "ヴォルケニックドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Red/Black Lv.5 cost 4 = §4-24 colour OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::EARTH_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have a Tamer in play, trash the top card of your opponent's security stack.",
                "【アタック時】自分のテイマーがいるとき、相手のセキュリティを上から1枚破棄する。",
                "【攻擊時】場上存在我方馴獸師時，從對方安全區最上面廢除1張卡片。",
                "【攻击时】当我方的场上存在驯兽师时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Delete all of your opponent's Digimon with the lowest DP. If no Digimon is deleted by this effect, your opponent can't play Digimon with 5000 DP or less until the end of their turn.",
                "【登場時】最もDPの低い相手のデジモン全てを消滅させる。この効果で相手のデジモンが消滅しなかったとき、次の相手のターン終了まで、相手はDP5000以下のデジモンを登場できない。",
                "【登場時】消滅對方全數DP值最低的數碼寶貝。以此效果沒有消滅對方的數碼寶貝時，在下一個對方回合結束前，對方DP值5000以下的數碼寶貝無法登場。",
                "【登场时】消灭对方所有DP最低的数码宝贝。当通过此效果没有消灭对方的数码宝贝时，直到下个对方的回合结束为止，对方无法登场DP不高于5000的数码宝贝。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DP2000: CardDef = CardDef {
        number: "T-2K",
        name: "Twomon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DP5000: CardDef = CardDef {
        number: "T-5K",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DP6000: CardDef = CardDef {
        number: "T-6K",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] (played from hand): delete EVERY opponent Digimon at the lowest DP (the two 2000s),
    // keep the higher ones; a deletion happened, so NO play-lock is set. (Cost 12 with memory 12 → 0,
    // which is not < 0, so p0's turn continues.)
    #[test]
    fn on_play_deletes_all_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &DP2000, &DP5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-012".into()];
        g.players[1].battle.push(inst(10, &["T-2K"])); // lowest DP
        g.players[1].battle.push(inst(11, &["T-2K"])); // lowest DP (tie)
        g.players[1].battle.push(inst(12, &["T-5K"])); // higher — survives
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "lowest-DP Digimon deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the tied lowest-DP Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the 5000-DP Digimon survives"
        );
        assert_eq!(
            c.cant_play_digimon_under_dp_by_effect, None,
            "a Digimon was deleted → no ≤5000 play-lock"
        );
    }

    // [On Play] with NO opponent Digimon → "no Digimon is deleted" → the M4 ≤5000-DP play lock is set
    // against the opponent (Q6508).
    #[test]
    fn on_play_no_target_sets_low_dp_play_lock() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-012".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().cant_play_digimon_under_dp_by_effect,
            Some((1, 5000)),
            "no deletion → opponent (p1) can't play ≤5000-DP Digimon"
        );
    }

    // A 2000-DP opponent Digimon that can't be deleted by effects — the fixture.
    static IMMUNE_2K: CardDef = CardDef {
        number: "T-IMM2K",
        name: "Immunetwomon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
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

    // (Q5017's logic): the opponent's ONLY lowest-DP Digimon can't be deleted by effects —
    // the mass delete targets it, nothing is deleted, and "no Digimon is deleted by this effect" is
    // read from the applied report ⇒ the ≤5000 play-lock is set against the opponent.
    #[test]
    fn play_lock_is_set_when_the_sole_lowest_is_deletion_immune() {
        let reg = Registry::new(vec![&CARD, &IMMUNE_2K, &DP5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-012".into()];
        g.players[1].battle.push(inst(10, &["T-IMM2K"])); // the lone lowest — immune
        g.players[1].battle.push(inst(12, &["T-5K"])); // higher — never a target
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune lowest survives"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the 5000 was never a target"
        );
        assert_eq!(
            c.cant_play_digimon_under_dp_by_effect,
            Some((1, 5000)),
            "nothing was deleted ⇒ the ≤5000 play-lock is set"
        );
    }

    // (Q5018's logic): two Digimon tied at the lowest DP, one deletion-immune and one
    // plain — the plain one IS deleted, so "no Digimon is deleted" is NOT met ⇒ NO play-lock.
    #[test]
    fn no_play_lock_when_one_of_the_tied_lowest_is_deleted() {
        let reg = Registry::new(vec![&CARD, &IMMUNE_2K, &DP2000, &DP5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-012".into()];
        g.players[1].battle.push(inst(10, &["T-IMM2K"])); // lowest — immune
        g.players[1].battle.push(inst(11, &["T-2K"])); // lowest — plain (tie)
        g.players[1].battle.push(inst(12, &["T-5K"])); // higher
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune one survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the plain tied-lowest one was deleted"
        );
        assert_eq!(
            c.cant_play_digimon_under_dp_by_effect, None,
            "even 1 deletion means the condition isn't met ⇒ no play-lock"
        );
    }

    // End-to-end: with the M4 lock live against p1, p1 CANNOT play a ≤5000 Digimon but CAN play a
    // >5000 one (the `Reader::cant_play_digimon_under_dp` enforcement the op wires up, Q6508).
    #[test]
    fn low_dp_play_lock_blocks_opponent_play() {
        let reg = Registry::new(vec![&CARD, &DP5000, &DP6000]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -10; // p1-signed: deep on p1's side so paying never flips the turn
        g.next_iid = 30;
        g.cant_play_digimon_under_dp_by_effect = Some((1, 5000)); // the M4 lock, aimed at p1
        g.players[1].hand = vec!["T-5K".into(), "T-6K".into()];
        let mut e = Engine::new(g, &reg);
        // A 5000-DP play is barred → a no-op (the card stays in hand).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 1, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-5K".to_string()),
            "the ≤5000 Digimon can't be played"
        );
        // A 6000-DP play is above the cap → allowed.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 1, idx: 1 }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-6K")),
            "a >5000 Digimon is unaffected"
        );
    }

    // [When Attacking]: with a Tamer in play, the attack trashes the top of the opponent's security.
    #[test]
    fn when_attacking_with_tamer_trashes_security() {
        let reg = Registry::new(vec![&CARD, &TAMER, &DP2000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-012"])); // the attacker (unsuspended)
        g.players[0].battle.push(inst(2, &["T-TAM"])); // a Tamer in play
        g.players[1].security = vec!["T-2K".into(), "T-2K".into(), "T-2K".into()];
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
        // 3 security − 1 (the effect trash) − 1 (the §13 check) = 1 left.
        assert_eq!(
            e.committed().players[1].security.len(),
            1,
            "the [When Attacking] Tamer clause trashed the top security card, plus the attack checked 1"
        );
    }

    // [When Attacking] WITHOUT a Tamer: no security is trashed by the effect.
    #[test]
    fn when_attacking_without_tamer_does_nothing() {
        let reg = Registry::new(vec![&CARD, &DP2000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-012"]));
        g.players[1].security = vec!["T-2K".into(), "T-2K".into(), "T-2K".into()];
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
        // Only the attack's own §13 check removed a security card (no effect trash on top of it):
        // 3 − 1 = 2 left.
        assert_eq!(
            e.committed().players[1].security.len(),
            2,
            "no Tamer → the effect trashes nothing; only the attack checked 1 security"
        );
    }
}
