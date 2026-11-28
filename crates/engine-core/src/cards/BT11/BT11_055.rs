//! BT11-055 MetalTyrannomon（メタルティラノモン） — Green/Black Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Cyborg],
//! Virus.
//! Digivolve: Green/Black Lv.4: Cost 4.
//! Effect: [When Digivolving][On Play] For each green or black Tamer you have in play, suspend 1 of
//!         your opponent's Digimon. Then, 1 of your opponent's suspended Digimon can't unsuspend
//!         during your opponent's next unsuspend phase.
//! Inherited: [All Turns][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle,
//!            trash the top card of your opponent's security stack.
//! Security: (none)
//!
//! - digivolve: "Green/Black Lv.4 cost 4" = TWO single-colour OR lines.
//! - effect[0]/[1] `[When Digivolving]`+`[On Play]` (one body, two `Effect` entries): suspend N of
//!   the opponent's Digimon where N = the controller's green-or-black Tamer count (Q2088: a 2-colour
//!   green+black Tamer counts as 1 Tamer — count distinct Tamer INSTANCES, not colours). A labeled
//!   pick of `min(N, opponent Digimon count)` distinct targets (mandatory-as-available). THEN
//!   "1 of your opponent's suspended Digimon can't unsuspend during your opponent's next unsuspend
//!   phase" — exactly 1 (Q2088), chosen from ALL of the opponent's currently-suspended Digimon
//!   (including ones suspended just now AND ones already suspended) → `Op::SkipNextUnsuspend`.
//! - inherited box (`ActiveAt::Inherited`, `When::WhenWinningBattle`, `[All Turns][Once Per Turn]`):
//!   when THIS Digimon deletes an opponent's Digimon in battle (the §11 battle winner = self), trash
//!   the top card of the opponent's security stack (`Op::TrashSecurityTop { n: 1 }`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_055::LOCK_PICK;
use crate::decision::prompt::catalog::bt11_055::SUSPEND_PICK;

/// "green or black Tamer you have in play" count (Q2088: distinct Tamer INSTANCES that are green OR
/// black — a 2-colour green+black Tamer is still 1 Tamer, NOT 2). Excludes face-down cards.
fn green_black_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                d.is_tamer() && (d.has_color(Color::Green) || d.has_color(Color::Black))
            })
        })
        .count()
}

fn suspend_then_lock(ctx: &Ctx) -> RunResult {
    let n = green_black_tamer_count(ctx);
    let mut ops: Vec<Op> = Vec::new();
    // "For each green or black Tamer, suspend 1 of your opponent's Digimon" — pick up to N distinct
    // opponent Digimon (capped at the opponent's count). Only the not-yet-suspended ones are
    // meaningful to suspend, but the engine `Op::Suspend` no-ops a suspended target, so the pick set
    // is just the opponent's Digimon.
    if n > 0 {
        let opp = ctx.all_digimons(Filter::opponent_digimon());
        let cap = opp.len().min(n) as u8;
        if cap > 0 {
            // mandatory-as-available count = `cap` (suspend as many as the cap permits).
            let chosen = ctx.pick_from_iids_prompt(opp, cap, cap, &SUSPEND_PICK)?;
            ops.extend(Simultaneous::Suspend { targets: chosen }.into_ops());
        }
    }
    if ops.is_empty() {
        return lock_suspended(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| lock_suspended(ctx)))
}

fn lock_suspended(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().suspended(true),
            false,
            &LOCK_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::SkipNextUnsuspend { iid }]),
            None => Outcome::Nothing,
        },
    )
}

fn inherited_win_trash_security(ctx: &Ctx) -> RunResult {
    // The §11 battle winner is self (the When::WhenWinningBattle self-trigger), so "this Digimon
    // deletes an opponent's Digimon in battle" is satisfied. Trash the top of the opponent's
    // security stack.
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-055",
    name: "メタルティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, trash the top card of your opponent's security stack.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][On Play]",
                "【登場時】【進化時】",
                "【進化時】【登場時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving][On Play] For each green or black Tamer you have in play, suspend 1 of your opponent's Digimon. Then, 1 of your opponent's suspended Digimon can't unsuspend during your opponent's next unsuspend phase.",
                "【登場時】【進化時】緑か黒の自分のテイマー1体ごとに、相手のデジモン1体をレストさせる。その後、レスト状態の相手のデジモン1体は次の相手のアクティブフェイズではアクティブにならない。",
                "【進化時】【登場時】我方每有1隻綠色或黑色馴獸師，使對方1隻數碼寶貝休息。之後，對方1隻休息狀態的數碼寶貝，在對方下一個活動階段無法為活動狀態。",
                "【登场时】【进化时】我方的场上每存在1张绿色或黑色驯兽师，将对方的1只数码宝贝转换为休息状态。此后，对方1只处于休息状态的数码宝贝在下个对方的激活阶段中无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_lock(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_lock(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_win_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GB_TAMER: CardDef = CardDef {
        number: "T-GBT",
        name: "GBtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green, Color::Black], // a 2-colour Tamer (Q2088: counts as 1)
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GT",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A vanilla 9000 top placed OVER buried MetalTyrannomon — wins the battle vs the 4000 foe so the
    // BURIED inherited `When::WhenWinningBattle` box fires.
    static STRONG: CardDef = CardDef {
        number: "T-STRONG",
        name: "Strongmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: with one 2-colour green+black Tamer (Q2088 = 1 Tamer), suspend 1 opponent
    // Digimon, then lock 1 suspended opponent.
    #[test]
    fn two_colour_tamer_counts_as_one() {
        let reg = Registry::new(vec![&CARD, &GB_TAMER, &SRC, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // green Lv.4 source
        g.players[0].battle.push(inst(2, &["T-GBT"])); // 1 green+black Tamer = 1 Tamer
        g.players[0].hand = vec!["BT11-055".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        // two opponent Digimon, but only 1 should be suspended (1 Tamer).
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].battle.push(inst(11, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut first_pick = true;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if first_pick {
                        first_pick = false;
                        e.answer_choice(Answer::Iids(vec![10])) // suspend foe 10
                    } else {
                        // lock pick: the just-suspended foe 10 is a candidate.
                        assert!(
                            options.contains(&10),
                            "the just-suspended foe is a lock candidate"
                        );
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let suspended = c.players[1].battle.iter().filter(|i| i.suspended).count();
        assert_eq!(
            suspended, 1,
            "exactly 1 opponent Digimon suspended (1 Tamer)"
        );
    }

    // effects[1] [On Play] (a direct hand play, not a digivolution): shares the same body — with 1
    // green/black Tamer, suspends 1 opponent Digimon then locks it.
    #[test]
    fn on_play_from_hand_suspends_and_locks() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-GT"]));
        g.players[0].hand = vec!["BT11-055".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "opponent suspended via the direct-play [On Play] box"
        );
    }

    // Regression: "each green or black Tamer you have in play" counts CURRENT colour — a
    // printed-red Tamer an effect made green (§2-2 gained colour, Q1728) IS a green Tamer, so 1
    // opponent Digimon is suspended and locked. (The printed read counted 0 and asked nothing.)
    #[test]
    fn on_play_counts_a_tamer_that_is_green_only_by_effect() {
        static RED_TAMER: CardDef = CardDef {
            number: "T-RT",
            name: "Redtamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        let mut tamer = inst(2, &["T-RT"]); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT11-055".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10]), Answer::Iids(vec![10])],
        );
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the Tamer is green NOW ⇒ 1 suspend"
        );
    }

    // inherited [All Turns][OPT]: winning a battle (deleting an opponent Digimon) trashes the
    // opponent's top security card.
    #[test]
    fn inherited_battle_win_trashes_opp_security() {
        let reg = Registry::new(vec![&CARD, &FOE, &FILLER, &STRONG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        // MetalTyrannomon BURIED as a digivolution card (so its inherited `[All Turns]` box is live)
        // under a strong 9000 top. Stack order = [under, …, top], so BT11-055 sits at index 0 and the
        // 9000 STRONG top is last (the live attacker that wins the battle).
        let mut atk = inst(1, &["BT11-055", "T-STRONG"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // opponent's weak Digimon (dies in battle). §11-2-7-1: a Digimon attack target must be
        // SUSPENDED to be legal.
        let mut foe = inst(10, &["T-FOE"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        g.players[1].security = vec![
            crate::SecCard::down("T-FILL".into()),
            crate::SecCard::down("T-FILL".into()),
        ];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon deleted in battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "1 opponent security trashed"
        );
    }

    #[test]
    fn two_single_colour_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 4)
        );
    }
    #[test]
    fn blocked_suspend_does_not_join_the_existing_suspended_pool() {
        let reg = Registry::new(vec![&CARD, &GB_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT11-055".into()];
        g.players[0].battle.push(inst(1, &["T-GBT"]));
        let mut blocked = inst(10, &["T-FOE"]);
        blocked.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(blocked);
        g.players[1]
            .battle
            .push(inst(11, &["T-FOE"]).with_suspended(true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut picks = 0;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    picks += 1;
                    if picks == 1 {
                        assert_eq!(options, vec![10, 11]);
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        assert_eq!(options, vec![11]);
                        e.answer_choice(Answer::Iids(vec![11]))
                    }
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(picks, 2);
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend))
        );
    }
}
