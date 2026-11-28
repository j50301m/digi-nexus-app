//! EX5-058 Octomon（オクタモン） — Digimon / Purple / Lv.4 / DP 5000 / play 5 / Champion / Virus / [Mollusk].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] If there are 4 or more total Digimon, play 1 [Fujitsumon] Token
//!     suspended to your battle area. (Digimon/Purple/3000 DP/"[All Turns] This Digimon can't
//!     unsuspend. [On Deletion] Trash 1 card in your hand.") If there are 3 or fewer, play it
//!     suspended to your opponent's battle area.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When an effect plays an opponent's Digimon, gain 1 memory.
//! [Security] (none)
//!
//! References: Q3649, Q3651, §4-21.

use crate::cards::prelude::*;

/// `[On Play]`/`[When Digivolving]`: play the [Fujitsumon] Token suspended to your field (≥4 total
/// Digimon) or the opponent's field (≤3).
fn play_fujitsumon_token(ctx: &Ctx) -> RunResult {
    // "total Digimon" = both players' battle-area Digimon (a snapshot; Octomon itself counts).
    let total = ctx.all_digimons(Filter::any_digimon()).len();
    let target = if total >= 4 {
        ctx.controller
    } else {
        1 - ctx.controller
    };
    // The token enters unsuspended, so the suspend names the instance the creation reported; a
    // creation the DP-threshold lock barred reports none, and nothing is suspended.
    Ok(Outcome::then_sequence(
        vec![Op::CreateToken {
            player: target,
            token: "EX5-FujitsumonToken".to_string(),
            count: 1,
        }],
        |_ctx, applied| {
            let Some(token) = applied.played().first().cloned() else {
                return Ok(Outcome::Nothing); // no token entered — nothing to suspend
            };
            Ok(Outcome::Sequence(vec![Op::Suspend { iid: token }]))
        },
    ))
}

/// Inherited `[All Turns][OPT]` `When::WhenPlayedByEffect` (OPPONENT side): gain 1 memory.
fn inherited_opp_played_by_effect(ctx: &Ctx) -> RunResult {
    if !ctx.event.effect_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        if player == ctx.controller {
            return false; // "an OPPONENT's Digimon"
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-058",
    name: "オクタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an effect plays an opponent's Digimon, gain 1 memory.",
                "【お互いのターン】［ターンに1回］効果で相手のデジモンが登場したとき、メモリー+1。",
                "【雙方回合】［每回合1次］對方數碼寶貝因效果登場時，記憶體+1。",
                "【双方的回合】[每回合1次]当对方的数码宝贝因效果而登场时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] If there are 4 or more total Digimon, play 1 [Fujitsumon] Token suspended to your battle area. (Digimon/Purple/3000 DP/\"[All Turns] This Digimon can't unsuspend. [On Deletion] Trash 1 card in your hand.\") If there are 3 or fewer, play it suspended to your opponent's battle area.",
                "【登場時】【進化時】「フジツモン」（デジモン・紫・DP3000・【お互いのターン】このデジモンはアクティブにならない。【消滅時】自分の手札を1枚破棄する。）のトークン1体を、お互いのデジモンの合計が、4体以上なら自分のバトルエリアにレスト状態で登場させる。3体以下なら相手のバトルエリアにレスト状態で登場させる。",
                "【登場時】【進化時】若場上雙方的數碼寶貝合計4隻以上，使1隻「藤壺獸」（數碼寶貝・紫・DP3000・【雙方回合】此數碼寶貝無法為活動狀態。【消滅時】廢除我方手牌1張。）的指示物以休息狀態在我方戰鬥區登場。若3隻以下則以休息狀態在對方戰鬥區登場。",
                "【登场时】【进化时】若双方场上的数码宝贝合计为4只或更多，则将1只“藤壶兽”（数码宝贝·紫色·DP3000·【双方的回合】此数码宝贝无法转换为活跃状态。",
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
                run: |ctx| play_fujitsumon_token(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_fujitsumon_token(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opp_played_by_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_ex5_fujitsumontoken::CARD as FUJITSU;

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
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] (effect index 1) + the inherited [All Turns][OPT] box (effect index 2) in
    // one run: with ≤3 total Digimon the token enters the OPPONENT's field, which is one of YOUR
    // effects playing an opponent's Digimon — so a BURIED Octomon copy gains 1 memory.
    #[test]
    fn when_digivolving_token_to_opponent_feeds_the_buried_inherited_box() {
        let reg = Registry::new(vec![&CARD, &PUR3, &FILLER, &FUJITSU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-P3"])); // the Purple Lv.3 digivolve source
        g.players[0].battle.push(inst(2, &["EX5-058", "T-P3"])); // a BURIED Octomon = inherited box
        g.players[0].hand = vec!["EX5-058".into()];
        g.players[0].deck = vec!["T-F".into(); 3]; // §8-1-3 draw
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
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX5-FujitsumonToken")),
            "2 total Digimon (≤3) ⇒ the token entered the OPPONENT's field"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i.suspended),
            "…suspended"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 2 + 1,
            "cost 2 paid, then the buried Octomon's inherited box gained 1 memory"
        );
    }

    // ≥4 total Digimon: the suspended token enters YOUR field.
    #[test]
    fn four_or_more_total_token_to_own_field() {
        let reg = Registry::new(vec![&CARD, &PUR3, &FILLER, &FUJITSU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        // p0: Octomon (played from hand → +1 to the count) + 1 other = 2; p1: 2 → total 4 after play.
        g.players[0].hand = vec!["EX5-058".into()];
        g.players[0].battle.push(inst(1, &["T-P3"]));
        g.players[1].battle.push(inst(10, &["T-F"]));
        g.players[1].battle.push(inst(11, &["T-F"]));
        g.players[0].deck = vec!["T-P3".into()];
        let p0_before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let tok = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX5-FujitsumonToken"));
        assert!(tok.is_some(), "token entered YOUR field (≥4 total Digimon)");
        assert!(tok.unwrap().suspended, "the token entered suspended");
        // The suspend names the instance the creation reported, so nobody who was already
        // standing is caught by it. (`Op::CreateToken` is unconditional and is this batch's first
        // op, so there is no blocked-step-1 case to write for this card — see the spec.)
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && !i.suspended),
            "the Digimon that was already on the field is untouched"
        );
        assert!(
            c.players[0].battle.len() > p0_before,
            "own field grew by Octomon + the token"
        );
    }

    // ≤3 total Digimon: the suspended token enters the OPPONENT's field.
    #[test]
    fn three_or_fewer_total_token_to_opponent_field() {
        let reg = Registry::new(vec![&CARD, &FUJITSU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        // Only Octomon on the board after the play → total 1 (≤3) → token to opponent.
        g.players[0].hand = vec!["EX5-058".into()];
        g.players[0].deck = vec!["EX5-058".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let tok = c.players[1]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX5-FujitsumonToken"));
        assert!(
            tok.is_some(),
            "token entered the OPPONENT's field (≤3 total Digimon)"
        );
        assert!(tok.unwrap().suspended, "the token entered suspended");
    }

    // Q1831/Q2381: a token is a Digimon an effect plays, so "Players can't play Digimon by
    // effects" bars it. The lock is symmetric, so it does not matter whose field it names.
    #[test]
    fn a_players_cant_play_by_effect_lock_bars_the_token() {
        let reg = Registry::new(vec![&CARD, &FUJITSU, &crate::cards::card_bt9_033::CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-058".into()];
        g.players[1].battle.push(inst(10, &["BT9-033"])); // Pillomon: no effect-plays for anyone
        g.players[0].deck = vec!["T-P3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.refusals()
                .contains(&Refusal::new(None, FailReason::PlayerLocked)),
            "the lock refused the play: {:?}",
            e.refusals()
        );
        let c = e.committed();
        assert!(
            c.players.iter().flat_map(|pl| pl.battle.iter()).all(|i| i
                .stack()
                .last()
                .map(String::as_str)
                != Some("EX5-FujitsumonToken")),
            "no token was minted on either field"
        );
    }

    // Q3652: Crimson Blaze locks the OPPONENT, and Octomon's controller may still play the token
    // onto that locked opponent's field — what the lock reads is who is executing the play, not
    // whose field the token lands on.
    #[test]
    fn a_lock_on_the_opponent_does_not_stop_a_token_played_onto_their_field() {
        let reg = Registry::new(vec![
            &CARD,
            &FUJITSU,
            &FILLER,
            &crate::cards::card_bt8_097::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 11; // Crimson Blaze (6) then Octomon (5)
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-F"])); // §4-22: a red card for the Option
        g.players[0].hand = vec!["BT8-097".into(), "EX5-058".into()];
        g.players[0].deck = vec!["T-P3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().cant_play_digimon_by_effect,
            Some(1),
            "Crimson Blaze locked the opponent"
        );
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX5-FujitsumonToken")),
            "the token entered the locked opponent's field"
        );
    }

    // The mirror of Q3652: the same one-sided lock (the flag Crimson Blaze sets) on the player
    // whose effect is doing the playing stops the token, wherever it would have landed.
    #[test]
    fn a_lock_on_the_playing_player_stops_the_token() {
        let reg = Registry::new(vec![&CARD, &FUJITSU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.cant_play_digimon_by_effect = Some(0); // Octomon's controller is the locked one
        g.players[0].hand = vec!["EX5-058".into()];
        g.players[0].deck = vec!["T-P3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.is_empty(),
            "the token the locked player's effect would have played never entered"
        );
    }
}
