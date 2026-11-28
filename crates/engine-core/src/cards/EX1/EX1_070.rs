//! EX1-070 Fight for Your Pride!（誇りをかけた戦い！） — Purple Option, play cost 4.
//! Effect: [Main] Play 1 purple level 4 or lower Digimon card from your trash without paying its
//!         memory cost. Then, if you have a Digimon with [Myotismon] in its name in play, 1 of your
//!         Digimon gains ＜Blocker＞ until the end of your opponent's next turn. (When an opponent's
//!         Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead.)
//! Inherited: (none)
//! Security: [Security] Play 1 purple level 4 or lower Digimon card from your trash without paying
//!         its memory cost.
//!
//! - shared free-play (`play_purple_le4_from_trash`): a single mandatory-as-possible pick of a purple
//!   Lv.≤4 Digimon card in the trash (`CardFilter` purple/Digimon/max_level(4)), free-played WITH its
//!   `[On Play]` (`Op::PlayCardFromZone { free: true, trigger_on_play: true }`). Empty trash pool ⇒
//!   no play. Both `[Main]` and `[Security]` run it; only `[Main]` continues to the grant.
//! - `[Main]` grant: "Then, if you have a Digimon with [Myotismon] in its NAME in play" — a
//!   `controls_field_card` name check (`name_contains("ヴァンデモン")` reads the printed top-card name,
//!   the EX1-061 idiom). If met, mandatory "1 of your Digimon gains ＜Blocker＞" →
//!   `Op::GrantKeyword { Kw::Blocker, Duration::UntilEndOfOpponentsNextTurn }`.
//!   two-step effect: the play is step 1; the "then" condition and the ＜Blocker＞ pick are the
//!   continuation, read on the POST-play board (§15-8-3-7) — the Digimon just played by this effect
//!   is on the field and is a legal ＜Blocker＞ target. No play (empty pool, or a play blocked by a
//!   "can't play Digimon by effects" lock) ⇒ the "then" still resolves on the board as it stands.
//! - `[Security]` (`When::Security`, `ActiveAt::Security`): the free-play only (no grant).

use crate::card_query::catalog::ex1_070 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_070::GRANT_PICK;
use crate::decision::prompt::catalog::ex1_070::PLAY_PICK;

/// The free-play half, shared by `[Main]` and `[Security]`. Returns the play op(s) (empty when the
/// trash holds no purple Lv.≤4 Digimon card).
fn play_purple_le4_from_trash(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let p = ctx.controller;
    let filter = CardFilter::any()
        .card_type(CardType::Digimon)
        .color(Color::Purple)
        .max_level(4);
    // "Play 1" is mandatory as-possible: min=1 forces a pick when candidates exist, and resolves to
    // an empty pick over an empty pool (no play).
    let picks = ctx.for_play(
        ctx.controller,
        CardZone::Trash,
        ctx.pick_zone_cards_prompt(p, CardZone::Trash, filter, 1, 1, &PLAY_PICK),
    )?;
    let Some(&index) = picks.first() else {
        return Ok(Vec::new());
    };
    Ok(vec![Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player: p,
        zone: Zone::Trash,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }])
}

/// "a Digimon with [Myotismon] in its name in play" (the grant condition).
fn is_myotismon_named(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.matches_name(&query::NAME_CONTAINS_MYOTISMON)
}

fn main_play_then_grant(ctx: &Ctx) -> RunResult {
    let play = play_purple_le4_from_trash(ctx)?;
    if play.is_empty() {
        // Nothing to play: the "then" is judged on the board as it stands.
        return then_grant_blocker(ctx);
    }
    // The "then" reads the POST-play board (§15-8-3-7): the Digimon step 1 just played is both a
    // ＜Blocker＞ candidate and a possible [Myotismon] for the condition.
    Ok(Outcome::then_sequence(play, |ctx, _applied| {
        then_grant_blocker(ctx)
    }))
}

/// "Then, if you have a Digimon with [Myotismon] in its name in play, 1 of your Digimon gains
/// ＜Blocker＞ until the end of your opponent's next turn." — read on the current board (after the
/// play, the just-played Digimon is a candidate).
fn then_grant_blocker(ctx: &Ctx) -> RunResult {
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        is_myotismon_named(d)
    }) {
        return Ok(Outcome::Nothing);
    }
    // "1 of your Digimon gains ＜Blocker＞" — mandatory (a Myotismon is itself a valid target).
    Ok(
        match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::Blocker,
                duration: Duration::UntilEndOfOpponentsNextTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

fn security_play_only(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(play_purple_le4_from_trash(ctx)?))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-070",
    name: "誇りをかけた戦い！",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Play 1 purple level 4 or lower Digimon card from your trash without paying its memory cost. Then, if you have a Digimon with [Myotismon] in its name in play, 1 of your Digimon gains ＜Blocker＞ until the end of your opponent's next turn. (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead.)",
                "【メイン】自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場させる。その後、名称に「ヴァンデモン」を含む自分のデジモンがいるとき、次の相手のターン終了時まで、自分のデジモン1体は≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンがアクティブ状態ならレストさせることでアタックの対象をこのデジモンにする）を得る。",
                "【主要】從我方廢卡區中，使1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。之後，場上存在我方名稱包含「吸血魔獸」的數碼寶貝時，在下一個對方回合結束前，我方1隻數碼寶貝獲得《格擋》（對方的數碼寶貝攻擊時，此數碼寶貝若處於活動狀態可使其休息，將攻擊對象變為此數碼寶貝）。",
                "【主要】从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。此后，当我方场上存在名称中包含“吸血魔兽”的数码宝贝时，直到下个对方的回合结束时为止，我方的1只数码宝贝获得《阻挡者》（当对方的数码宝贝进行攻击时，可将处于活跃状态的此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play 1 purple level 4 or lower Digimon card from your trash without paying its memory cost.",
                "【セキュリティ】自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場させる。",
                "【安全區】從我方廢卡區中，使1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_play_then_grant(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_only(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Digimon named "Myotismon" — both the §4-22 colour source and the name-in-play trigger.
    static MYOTIS: CardDef = CardDef {
        number: "T-MYO",
        name: "ヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A purple non-Myotismon Digimon — colour source WITHOUT the name-in-play trigger.
    static PSRC: CardDef = CardDef {
        number: "T-PSRC",
        name: "Purplesrc",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A purple Lv.4 in the trash — the free-play target.
    static PLV4: CardDef = CardDef {
        number: "T-PLV4",
        name: "Plv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &MYOTIS, &PSRC, &PLV4])
    }

    // [Main] with a [Myotismon] in play: free-play the purple Lv.4 from trash, then grant ＜Blocker＞.
    #[test]
    fn main_plays_from_trash_then_grants_blocker_with_myotismon() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-MYO")); // Myotismon: colour source + name trigger
        g.players[0].hand = vec!["EX1-070".into()];
        g.players[0].trash = vec!["T-PLV4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(GRANT_PICK.text()) =>
                {
                    e.answer_choice(Answer::Iids(vec![1])) // grant ＜Blocker＞ to Myotismon
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])), // play the sole trash candidate
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-PLV4".to_string()]),
            "the purple Lv.4 was free-played from the trash"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "the chosen Digimon gained ＜Blocker＞"
        );
    }

    // §B-3a: the ＜Blocker＞ pick is asked on the POST-play board — the purple Lv.4 just
    // played from the trash IS offered (alongside the Myotismon) and can take the ＜Blocker＞.
    #[test]
    fn just_played_digimon_can_take_the_blocker() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-MYO"));
        g.players[0].hand = vec!["EX1-070".into()];
        g.players[0].trash = vec!["T-PLV4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut grant_options = None;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if d.prompt.label.as_ref() == Some(GRANT_PICK.text()) =>
                {
                    grant_options = Some(options.clone());
                    // Grant to the just-played Digimon (the non-Myotismon option).
                    let played = *options.iter().find(|&&o| o != 1).expect("the played one");
                    e.answer_choice(Answer::Iids(vec![played]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["T-PLV4".to_string()])
            .expect("the purple Lv.4 was free-played from the trash");
        assert_eq!(
            grant_options,
            Some(vec![1, played.iid]),
            "the just-played Digimon is offered for ＜Blocker＞ (post-play board)"
        );
        assert!(
            crate::has_keyword(c, &reg, played.iid, Property::Blocker),
            "the just-played Digimon gained ＜Blocker＞"
        );
        assert!(!crate::has_keyword(c, &reg, 1, Property::Blocker));
    }

    // [Main] WITHOUT a [Myotismon] in play: the free-play happens; no ＜Blocker＞ grant.
    #[test]
    fn main_no_myotismon_no_grant() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-PSRC")); // purple, but not named Myotismon
        g.players[0].hand = vec!["EX1-070".into()];
        g.players[0].trash = vec!["T-PLV4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("d");
            assert_ne!(
                d.prompt.label.as_ref(),
                Some(GRANT_PICK.text()),
                "no grant without a Myotismon"
            );
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-PLV4".to_string()]),
            "the Lv.4 was still played"
        );
        // No Digimon gained ＜Blocker＞.
        assert!(!crate::has_keyword(c, &reg, 1, Property::Blocker));
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["T-PLV4".to_string()])
            .unwrap();
        assert!(!crate::has_keyword(c, &reg, played.iid, Property::Blocker));
    }

    // [Security]: play only — even with a Myotismon in play, no grant.
    #[test]
    fn security_plays_from_trash_only() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-PSRC")); // p0 attacker
        g.players[1].battle.push(inst(2, "T-MYO")); // p1's Myotismon (grant must NOT run)
        g.players[1].trash = vec!["T-PLV4".into()];
        g.players[1].security = vec!["EX1-070".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("d");
            assert_ne!(
                d.prompt.label.as_ref(),
                Some(GRANT_PICK.text()),
                "the [Security] box never grants"
            );
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-PLV4".to_string()]),
            "the [Security] free-play landed the Lv.4 for p1"
        );
    }
}
