//! EX7-029 SaberLeomon ACE（サーベルレオモンACE） — Digimon / Yellow·Green / Lv.6 / DP 12000 / play 7 / Mega / Data /
//!   [Ancient Animal]·[NSp].
//! Digivolve (standard): Yellow/Green Lv.5: Cost 4 (§4-24 "/" = OR → two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[NSp] trait / Lv.5 w/[Leomon] in name: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the
//!     cost.)
//!   [On Play] [When Digivolving] 2 of your opponent's suspended Digimon get -8000 DP until the end of
//!     your turn.
//!   [When Digivolving] [When Attacking] [Once Per Turn] Suspend 1 of your opponent's Digimon. Then,
//!     if they have no unsuspended Digimon, this Digimon unsuspends.
//! [Special Rule] ＜Overflow (-4)＞
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_029::SUSPEND_TARGET;
use crate::decision::prompt::catalog::ex7_029::SUSPENDED_DEBUFF;

/// "Until the end of your turn", chosen by WHEN it fires: on your own turn = the current turn
/// (`ThisTurn`); off-turn (a `{Hand}[Counter]` Blast during the opponent's turn) = your NEXT turn.
fn until_your_turn_end(ctx: &Ctx) -> Duration {
    if ctx.game.turn() == ctx.controller {
        Duration::ThisTurn
    } else {
        Duration::UntilEndOfYourNextTurn
    }
}

/// `{Hand}[Counter] ＜Blast Digivolve＞`: a source Digimon may digivolve into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX7-029");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: 2 of the opponent's SUSPENDED Digimon get -8000 DP until the
/// end of your turn.
fn debuff_suspended(ctx: &Ctx) -> RunResult {
    let suspended: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| is_suspended(ctx.game, iid))
        .collect();
    if suspended.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "2 of your opponent's suspended Digimon get …" carries no "may": §15-1-5 mandatory, §1-3-2
    // as many as possible — a forced pick, not an "up to".
    let n = suspended.len().min(2) as u8;
    let picks = ctx.pick_from_iids_prompt(suspended, n, n, &SUSPENDED_DEBUFF)?;
    let duration = until_your_turn_end(ctx);
    Ok(Outcome::Sequence(
        Simultaneous::ModifyDp {
            targets: picks,
            delta: -8000,
            duration,
        }
        .into_ops(),
    ))
}

/// `[When Digivolving][When Attacking][Once Per Turn]`: suspend 1 opponent Digimon; then if the
/// opponent has no unsuspended Digimon afterwards, this Digimon unsuspends.
fn suspend_then_maybe_unsuspend(ctx: &Ctx) -> RunResult {
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_TARGET)?
    else {
        return unsuspend_self_if_they_have_none(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid: target }],
        |ctx, _applied| unsuspend_self_if_they_have_none(ctx),
    ))
}

/// "Then, if they have no unsuspended Digimon, this Digimon unsuspends." — read on the board the
/// suspend left. §15-15-5-3: a Digimon that "isn't affected by your effects" can be CHOSEN by the
/// suspend and stay unsuspended, and then the condition is not met.
fn unsuspend_self_if_they_have_none(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let any_unsuspended = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .any(|iid| !is_suspended(ctx.game, iid));
    if any_unsuspended {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-029",
    name: "サーベルレオモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Standard "Yellow/Green Lv.5: Cost 4" — §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[NSp] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Leomon] in name: Cost 3 (§2-3-1-3 name-CONTAINS).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("レオモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_ANIMAL, crate::TypeTrait::NSP],
    also_named: &["サーベルレオモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 2 of your opponent's suspended Digimon get -8000 DP until the end of your turn.",
                "【登場時】【進化時】自分のターン終了まで、レスト状態の相手のデジモン2体をDP-8000。",
                "【登場時】【進化時】在我方回合結束前，對方2隻休息狀態的數碼寶貝的DP值-8000。",
                "【登场时】【进化时】直到我方的回合结束为止，对方2只休息状态的数码宝贝DP-8000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Suspend 1 of your opponent's Digimon. Then, if they have no unsuspended Digimon, this Digimon unsuspends.",
                "【進化時】【アタック時】[ターンに1回]相手のデジモン1体をレストさせる。その後、アクティブ状態の相手のデジモンがいないなら、このデジモンをアクティブにする。",
                "【進化時】【攻擊時】［每回合1次］使對方1隻數碼寶貝休息。之後，若場上不存在對方活動狀態的數碼寶貝，將此數碼寶貝置為活動狀態。",
                "【进化时】【攻击时】[每回合1次]将对方的1只数码宝贝转换为休息状态。此后，若对方场上不存在活跃状态的数码宝贝，则将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_suspended(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_suspended(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| suspend_then_maybe_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    /// A yellow Lv.5 with neither [NSp] nor "Leomon" in its name: it matches exactly ONE digivolve
    /// line, so the engine never asks a `ChooseMode` before the card's own effects.
    static SRC5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellowfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    /// An Option in security: it checks without opening a §13-1-8-3 battle.
    static SEC_OPT: CardDef = CardDef {
        number: "T-SOPT",
        name: "Secopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &FOE, &SRC5, &SEC_OPT])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 20;
        g
    }

    // [On Play]: only SUSPENDED opponent Digimon are eligible; up to 2 get -8000 DP.
    #[test]
    fn on_play_debuffs_up_to_two_suspended_opponents() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["EX7-029".into()];
        g.players[1].battle.push(inst(2, &["T-FOE"], true)); // suspended
        g.players[1].battle.push(inst(3, &["T-FOE"], true)); // suspended
        g.players[1].battle.push(inst(4, &["T-FOE"], false)); // NOT suspended ⇒ ineligible
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2, 3])],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 2), 1000, "9000 - 8000");
        assert_eq!(crate::effective_dp(c, &reg, 3), 1000);
        assert_eq!(
            crate::effective_dp(c, &reg, 4),
            9000,
            "the unsuspended one was never offered"
        );
    }

    // No suspended opponent at all: the pick is skipped entirely (an unscripted pause would fail).
    #[test]
    fn no_suspended_opponent_skips_the_debuff() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["EX7-029".into()];
        g.players[1].battle.push(inst(4, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 4), 9000);
    }

    // §15-15-5-3: a Digimon may be CHOSEN by the suspend and still not become suspended, so "if they
    // have no unsuspended Digimon" is FALSE and this Digimon stays suspended. Reverting the two-step
    // split predicts the suspend and unsuspends anyway.
    #[test]
    fn a_suspend_that_never_landed_leaves_them_with_an_unsuspended_digimon() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-Y5"], true)); // suspended source
        g.players[0].hand = vec!["EX7-029".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        let mut foe = inst(3, &["T-FOE"], false); // the only opponent Digimon; it cannot suspend
        foe.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2), Answer::Iids(vec![3])], // the only pick: the suspend target (no suspended foe to debuff)
        );
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .expect("still there")
                .suspended,
            "the suspend was prohibited"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .suspended,
            "they still have an unsuspended Digimon, so this one does not unsuspend"
        );
    }

    // [When Digivolving]: the debuff box AND the once-per-turn suspend box both fire off one
    // digivolve. Suspending the opponent's last unsuspended Digimon unsuspends this one.
    #[test]
    fn when_digivolving_debuffs_and_suspends() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-Y5"], true)); // suspended source
        g.players[0].hand = vec!["EX7-029".into()];
        g.players[0].deck = vec!["T-FOE".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(2, &["T-FOE"], true)); // suspended
        g.players[1].battle.push(inst(3, &["T-FOE"], false)); // the only unsuspended
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),
                Answer::Iids(vec![2]), // debuff the one suspended opponent
                Answer::Iids(vec![3]), // suspend the last unsuspended opponent
            ],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 2), 1000);
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .expect("still there")
                .suspended
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .suspended,
            "no unsuspended opponent remains ⇒ this Digimon unsuspends"
        );
    }

    // [When Attacking]: the attack suspends the attacker, then the box suspends the opponent's last
    // unsuspended Digimon and unsuspends this one right back.
    #[test]
    fn when_attacking_suspends_then_self_unsuspends() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-029"], false));
        g.players[1].battle.push(inst(2, &["T-FOE"], false)); // the only unsuspended
        g.players[1].battle.push(inst(3, &["T-FOE"], true));
        g.players[1].security = vec!["T-SOPT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("still there")
                .suspended
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .suspended,
            "the attacker suspended to attack and the box unsuspended it"
        );
    }

    #[test]
    fn no_opponent_digimon_still_unsuspends_after_digivolving_or_attacking() {
        let reg = registry();
        for digivolve in [true, false] {
            let mut g = base_game();
            let action = if digivolve {
                g.players[0].battle.push(inst(1, &["T-Y5"], true));
                g.players[0].hand = vec!["EX7-029".into()];
                g.players[0].deck = vec!["T-FOE".into()];
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }
            } else {
                g.players[0].battle.push(inst(1, &["EX7-029"], false));
                g.players[1].security = vec!["T-SOPT".into(); 2];
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }
            };
            let mut e = Engine::new(g, &reg);
            act_scripted(
                &mut e,
                action,
                if digivolve { &[Answer::Number(2)] } else { &[] },
            );
            assert!(
                !e.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .expect("SaberLeomon stays in battle")
                    .suspended
            );
            if !digivolve {
                assert_eq!(e.committed().players[1].security.len(), 1);
            }
        }
    }

    // An unsuspended opponent still remains after the suspend ⇒ no self-unsuspend.
    #[test]
    fn no_self_unsuspend_when_opponent_still_has_unsuspended() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-029"], false));
        g.players[1].battle.push(inst(2, &["T-FOE"], false));
        g.players[1].battle.push(inst(3, &["T-FOE"], false)); // ANOTHER unsuspended remains
        g.players[1].security = vec!["T-SOPT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![2])],
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .suspended,
            "it stays suspended from attacking"
        );
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: on the opponent's attack, digivolve a board Lv.5 into this
    // card from HAND for free — and the [When Digivolving] boxes then resolve off-turn, where
    // "until the end of your turn" means your NEXT turn.
    #[test]
    fn hand_counter_blast_digivolves_for_free() {
        let reg = registry();
        let mut g = base_game();
        g.turn = 1; // the opponent's turn
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["T-Y5"], false)); // the blast source
        g.players[0].hand = vec!["EX7-029".into()];
        g.players[0].security = vec!["T-SOPT".into()];
        g.players[1].battle.push(inst(20, &["T-FOE"], false)); // the attacker
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
                Answer::Number(2), // blast-digivolve the Lv.5 into SaberLeomon ACE
                Answer::Iids(vec![20]), // the attacker suspended itself ⇒ eligible for -8000
                Answer::Iids(vec![20]), // and the OPT box suspends it (already suspended)
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .stack(),
            vec!["T-Y5".to_string(), "EX7-029".to_string()],
            "the hand card stacked on for free"
        );
        assert_eq!(c.memory, before, "＜Blast Digivolve＞ pays no cost");
        assert_eq!(crate::effective_dp(c, &reg, 20), 1000, "9000 - 8000");
    }
}
