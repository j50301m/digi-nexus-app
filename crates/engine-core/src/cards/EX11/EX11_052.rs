//! EX11-052 HeavyMetaldramon（ヘヴィーメタルドラモン） — Digimon / Purple·Red / Lv.6 / DP 13000 / play cost 13 / Mega / Virus /
//!   [Evil Dragon]/[LIBERATOR].
//! Digivolve: Purple/Red Lv.5: Cost 5 (§4-24 dual-colour = TWO single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.5 w/[Dark Dragon]/[Evil Dragon] trait: Cost 4
//! [Effect]
//!   [On Play] [When Digivolving] [End of Attack] Trash 2 cards in your hand and delete 1 of your
//!     opponent's unsuspended Digimon. Then, if you have 4 or fewer cards in your hand, you may play 1
//!     level 5 or lower [Evil], [Dark Dragon] or [Evil Dragon] trait Digimon card from your trash
//!     without paying the cost.
//!   [All Turns] [Once Per Turn] When any of your [Dark Dragon] or [Evil Dragon] trait Digimon would
//!     leave the battle area, if you have 4 or fewer cards in your hand, trash your opponent's top
//!     security card.
//! [Inherited Effect] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q5906 — the [All Turns] reactor triggers EVEN when a would-be-deletion is PREVENTED (this card
//!     gained a prevent and stopped its own deletion): the "would leave" reaction and the prevent
//!     trigger simultaneously — the [All Turns] fires whether it activates before or after the
//!     prevention. Engine-fixed by the `When::WouldLeaveBoard` board-observer poll, which runs AFTER every
//!     §15-8-5 prevent has been decided; the reaction still fires because "would leave" was reached.
//!

use crate::card_query::catalog::ex11_052 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_052::DELETE_PICK;
use crate::decision::prompt::catalog::ex11_052::TRASH_TWO_PICK;
/// "level 5 or lower [Evil]/[Dark Dragon]/[Evil Dragon] trait Digimon card" (the trash-play candidate).
fn level5_or_lower_evil_family(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && (crate::card_query::catalog::ex11_052::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex11_052::PRINTED_1.matches(&d)
            || crate::card_query::catalog::ex11_052::PRINTED_2.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`/`[End of Attack]`: trash 2 hand cards, delete 1 opponent
/// UNSUSPENDED Digimon, then (if hand ≤4) may play 1 level-≤5 [Evil]/[Dark Dragon]/[Evil Dragon]
/// Digimon from your trash for free.
fn trash_delete_then_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // (1) "Trash 2 cards in your hand." — trash min(2, hand). Track how many leave the hand so the
    //     "if your hand ≤4" precondition is read on the POST-trash hand.
    let hand_len = ctx.game.own_hand().len();
    let want = hand_len.min(2);
    if want > 0 {
        let idxs = ctx.pick_zone_cards_for_prompt(
            p,
            p,
            CardZone::Hand,
            CardFilter::any(),
            want as u8,
            want as u8,
            &TRASH_TWO_PICK,
        )?;
        if !idxs.is_empty() {
            return Ok(Outcome::then_sequence(
                vec![Op::TrashFromHand {
                    player: p,
                    indices: idxs,
                }],
                |ctx, _| delete_then_play_from_trash(ctx),
            ));
        }
    }
    delete_then_play_from_trash(ctx)
}

/// The delete pool is read after the hand cards actually reached trash.
fn delete_then_play_from_trash(ctx: &Ctx) -> RunResult {
    // "delete 1 of your opponent's UNSUSPENDED Digimon" (skipped when none).
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &DELETE_PICK,
    )? {
        return Ok(Outcome::then_sequence(
            vec![Op::Delete { iid }],
            |ctx, _| then_play_from_trash(ctx),
        ));
    }
    then_play_from_trash(ctx)
}

/// "Then, if you have 4 or fewer cards in your hand, you may play 1 level 5 or lower [Evil]/[Dark
/// Dragon]/[Evil Dragon] Digimon card from your trash without paying the cost." — both the hand
/// count and the trash pool are read on the board AS IT THEN STANDS (§15-8-3-7): the cards step 1
/// really trashed have left the hand and joined the trash, so one of them can be the card played.
/// (The gate is a plain yes/no: `activation_gate` belongs to step 1 only.)
fn then_play_from_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.hand_len(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    }
    let has_candidate = ctx
        .game
        .trash(p)
        .iter()
        .any(|c| ctx.registry.get(c).is_some_and(level5_or_lower_evil_family));
    if !has_candidate {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones(ctx, &[Zone::Trash], level5_or_lower_evil_family)
}

/// `[All Turns][Once Per Turn]` `When::WouldLeaveBoard` BOARD observer (a REACTION, not a prevent): when
/// any of YOUR [Dark Dragon]/[Evil Dragon] Digimon would leave, IF your hand ≤4, trash your
/// opponent's top security card (Q5906: fires even when a prevent stops the deletion).
fn leave_trashes_opp_security(ctx: &Ctx) -> RunResult {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        (true)
            && m.facts.as_ref().is_some_and(|d| {
                d.owner == ctx.controller
                    && (d.is_digimon
                        && (d.matches_trait(&query::PRINTED_1)
                            || d.matches_trait(&query::PRINTED_2)))
            })
    }) {
        return Ok(Outcome::Nothing);
    }
    if ctx.game.hand_len(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    // Nothing to trash if the opponent's security is empty (a no-op, not a failure).
    if ctx.game.security_len(opp) == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-052",
    name: "ヘヴィーメタルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // §4-24: the printed Purple·Red Lv.5 line = two single-colour OR lines (cost 5).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Dark Dragon]/[Evil Dragon] trait: Cost 4 — "/" OR
        // → two trait lines (colour-agnostic).
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["魔竜型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["邪竜型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::EVIL_DRAGON, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [End of Attack]",
                "【登場時】【進化時】【アタック終了時】",
                "【登場時】【進化時】【攻擊結束時】",
                "【登场时】【进化时】【攻击结束时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [End of Attack] Trash 2 cards in your hand and delete 1 of your opponent's unsuspended Digimon. Then, if you have 4 or fewer cards in your hand, you may play 1 level 5 or lower [Evil], [Dark Dragon] or [Evil Dragon] trait Digimon card from your trash without paying the cost.",
                "【登場時】【進化時】【アタック終了時】自分の手札2枚を破棄し、アクティブ状態の相手のデジモン1体を消滅させる。その後、自分の手札が4枚以下なら、自分のトラッシュから、特徴に「小悪魔型」/「魔竜型」/「邪竜型」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】【攻擊結束時】廢除我方手牌2張、消滅對方1隻活動狀態的數碼寶貝。之後，若我方手牌在4張卡片以下，從我方廢卡區中，1張擁有「小惡魔型」/「魔龍型」/「邪龍型」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】【攻击结束时】丢弃我方的2张手牌，并消灭对方1只活跃状态的数码宝贝。此后，若我方持有的手牌不多于4张，则可以从我方的废弃区中，不支付费用登场1张拥有“小恶魔型”/“魔龙型”/“邪龙型”特征且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [Dark Dragon] or [Evil Dragon] trait Digimon would leave the battle area, if you have 4 or fewer cards in your hand, trash your opponent's top security card.",
                "【お互いのターン】[ターンに1回]特徴に「魔竜型」/「邪竜型」を持つ自分のデジモンがバトルエリアを離れるとき、自分の手札が4枚以下なら、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］我方擁有「魔龍型」/「邪龍型」特徵的數碼寶貝即將離開戰鬥區時，若我方手牌在4張卡片以下，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当我方拥有“魔龙型”/“邪龙型”特征的数码宝贝将要离开战斗区时，若我方持有的手牌不多于4张，则丢弃对方安防区最上方的1张卡牌。",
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
                run: |ctx| trash_delete_then_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_delete_then_play(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_delete_then_play(ctx),
            },
        ),
        // [All Turns][Once Per Turn]: a would-leave board REACTION (trash opp top security).
        Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| leave_trashes_opp_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FODDER: CardDef = CardDef {
        number: "T-FOD",
        name: "Foddermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // An UNSUSPENDED opponent Digimon (deletable) vs a SUSPENDED one (not).
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A level-≤5 [Evil Dragon] trash-play candidate.
    static EVIL5: CardDef = CardDef {
        number: "T-EV5",
        name: "Evil5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::EVIL_DRAGON],
        ..CardDef::EMPTY
    };
    // A YOUR [Dark Dragon] Digimon (the leave-reactor subject).
    static DD: CardDef = CardDef {
        number: "T-DD",
        name: "DarkDragonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DARK_DRAGON],
        ..CardDef::EMPTY
    };
    static SECFILL: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 60;
        g
    }

    fn sec(n: usize) -> Vec<SecCard> {
        (0..n).map(|_| SecCard::down("T-SEC".into())).collect()
    }

    // [On Play]: trash 2 hand cards, delete an UNSUSPENDED opponent (the suspended one is safe), then
    // (hand now ≤4) play a level-≤5 [Evil Dragon] from trash for free.
    // [On Play]: trash 2 hand cards, delete the unsuspended opponent, then (hand ≤ 4) play a
    // level-≤5 [Evil Dragon] out of the trash for free.
    #[test]
    fn trashes_deletes_unsuspended_then_plays() {
        let reg = Registry::new(vec![&CARD, &FODDER, &OPP, &EVIL5, &DD, &SECFILL]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-052".into(), "T-FOD".into(), "T-FOD".into()];
        g.players[0].trash = vec!["T-EV5".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false)); // unsuspended → deletable
        g.players[1].deck = vec!["T-FOD".into(); 4]; // paying 13 hands the turn over
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0, 1]), // the two hand cards to trash
                Answer::Iids(vec![20]),      // the unsuspended opponent Digimon
                Answer::Bool(true),          // the "you may play from trash" gate
                Answer::Indices(vec![0]),    // the sole level-≤5 [Evil Dragon] in the trash
            ],
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 20), "deleted");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-EV5")),
            "the trash [Evil Dragon] was played for free"
        );
        assert!(c.players[0].hand.is_empty());
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FOD").count(),
            2
        );
    }

    // "Then, IF you have 4 or fewer cards in your hand" — step (3) only. Everything the trash-play
    // needs is present (a level-5 [Evil Dragon] sitting in the trash, exactly as in the passing
    // sibling); the ONLY difference is the hand size, which is 7 before the trash and 5 after — so
    // the post-trash read is what has to be > 4. Steps (1) and (2) still run, which proves the body
    // was reached and only its last clause declined.
    // REVERT-PROOF: widen `hand_len.saturating_sub(trashed) <= 4` to `<= 9` and the play gate is
    // offered — an unscripted pause after the two scripted answers.
    #[test]
    fn large_hand_skips_the_trash_play() {
        let reg = Registry::new(vec![&CARD, &FODDER, &OPP, &EVIL5, &DD, &SECFILL]);
        let mut g = base();
        // 8 in hand: the card itself + 7 fodder. It leaves on play → 7, then the trash takes 2 → 5.
        g.players[0].hand = vec!["EX11-052".into()];
        g.players[0].hand.extend(vec!["T-FOD".into(); 7]);
        g.players[0].trash = vec!["T-EV5".into()]; // a legal trash-play candidate, deliberately
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        g.players[1].deck = vec!["T-FOD".into(); 4]; // paying 13 hands the turn over
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0, 1]), // (1) trash 2
                Answer::Iids(vec![20]),      // (2) delete the unsuspended opponent
                                             // (3) is never asked — the post-trash hand is 5
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "step (2) still ran"
        );
        assert_eq!(c.players[0].hand.len(), 5, "step (1) still trashed 2");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-EV5"),
            "the [Evil Dragon] stayed in the trash, got {:?}",
            c.players[0].trash
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-EV5")),
            "nothing was played out of the trash"
        );
    }

    // [When Digivolving] (the SDC line: Lv.5 w/[Evil Dragon], cost 4) runs the same body.
    #[test]
    fn when_digivolving_runs_the_same_body() {
        let reg = Registry::new(vec![&CARD, &FODDER, &OPP, &EVIL5, &DD, &SECFILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-EV5"], false)); // the Lv.5 [Evil Dragon] source
        g.players[0].hand = vec!["EX11-052".into(), "T-FOD".into(), "T-FOD".into()];
        g.players[0].trash = vec!["T-EV5".into()];
        g.players[0].deck = vec!["T-FOD".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                // Two lines qualify (the SDC's 4 and the printed 5) — take the cheaper.
                Answer::Number(0),
                // The §8-1-3 bonus draw lands before the box runs, so the hand is 3 here.
                Answer::Indices(vec![0, 1]),
                Answer::Iids(vec![20]),
                Answer::Bool(true),
                Answer::Indices(vec![0]),
            ],
        );
        let c = e.committed();
        assert_eq!(c.memory, 6, "the [Evil Dragon] SDC line cost 4");
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 20));
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-EV5"))
        );
    }

    // [End of Attack] (the third timing of the same box) fires off this Digimon's own attack.
    #[test]
    fn end_of_attack_runs_the_same_body() {
        let reg = Registry::new(vec![&CARD, &FODDER, &OPP, &EVIL5, &DD, &SECFILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-052"], false)); // 13000 — survives the battle
        g.players[0].hand = vec!["T-FOD".into(), "T-FOD".into()];
        g.players[0].trash = vec!["T-EV5".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false)); // unsuspended → the delete target
        g.players[1].battle.push(inst(21, &["T-DD"], true)); // suspended → the attack target
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(21),
            },
            &[
                Answer::Indices(vec![0, 1]),
                Answer::Iids(vec![20]),
                Answer::Bool(true),
                Answer::Indices(vec![0]),
            ],
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 20), "deleted");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-EV5"))
        );
        assert!(c.players[0].hand.is_empty());
    }

    // [All Turns][OPT]: one of YOUR [Dark Dragon] Digimon leaves and your hand is ≤4 → trash the
    // opponent's top security card.
    #[test]
    fn leave_reactor_trashes_opp_security() {
        let reg = Registry::new(vec![&CARD, &FODDER, &OPP, &EVIL5, &DD, &SECFILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-DD"], false)); // the leaver (4000)
        g.players[0].battle.push(inst(2, &["EX11-052"], false)); // the observer
        g.players[0].hand = vec!["T-FOD".into()]; // ≤ 4
        g.players[1].battle.push(inst(20, &["T-OPP"], true)); // suspended, 8000 → kills the leaver
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            &[],
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1), "it left");
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the top security was trashed"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-SEC"));
    }

    // The same leave with a 5-card hand: the "if your hand ≤4" condition fails.
    #[test]
    fn leave_reactor_off_with_large_hand() {
        let reg = Registry::new(vec![&CARD, &FODDER, &OPP, &EVIL5, &DD, &SECFILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-DD"], false));
        g.players[0].battle.push(inst(2, &["EX11-052"], false));
        g.players[0].hand = vec![("T-FOD".to_string()).into(); 5];
        g.players[1].battle.push(inst(20, &["T-OPP"], true));
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            &[],
        );
        assert_eq!(e.committed().players[1].security.len(), 2, "no trash");
    }

    // "any of your [Dark Dragon] or [Evil Dragon] trait Digimon": a plain leaver does not qualify.
    #[test]
    fn leave_reactor_ignores_non_dragon() {
        let reg = Registry::new(vec![&CARD, &FODDER, &OPP, &EVIL5, &DD, &SECFILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SEC"], false)); // 3000, no dragon trait
        g.players[0].battle.push(inst(2, &["EX11-052"], false));
        g.players[0].hand = vec!["T-FOD".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], true));
        g.players[1].security = sec(2);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            &[],
        );
        assert_eq!(e.committed().players[1].security.len(), 2, "no trash");
    }
}
