//! BT16-047 Achillesmon（アキレウスモン） — Digimon / Green / Lv.6 / DP 11000 / play 11 / digivolve Green 3 from Lv.5
//!   / Mega / Virus / [Beastkin].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[Pulsemon] in text: Cost 3
//!         [When Digivolving] Suspend 1 of your opponent's Digimon. Then, 1 of their Digimon can't
//!           unsuspend until the end of their turn.
//!         [All Turns] When this Digimon deletes an opponent's Digimon in battle, if you have 3 or
//!           more security cards, trash the top card of your opponent's security stack. If you have
//!           3 or fewer, gain 2 memory.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2639 — with EXACTLY 3 security, BOTH halves of the [All Turns] box fire.
//!
//! - digivolve: printed Green Lv.5 cost-3 line + the named special "Lv.5 w/[Pulsemon] in text:
//!   Cost 3" (`in_text`).
//! - effect[0] `[When Digivolving]`: suspend 1 opponent Digimon, THEN 1 of their Digimon can't
//!   unsuspend until the end of their turn (`Restriction::Unsuspend`, `until_their_turn_end`). Two
//!   independent picks (the "Then" target may be the same or a different Digimon — both unforced once
//!   an opponent Digimon exists; each is its own labeled pick).
//! - effect[1] `[All Turns]` (`When::WhenWinningBattle` — this Digimon survived and deleted the
//!   battling opponent, the BT15-047 idiom): TWO INDEPENDENT sec-count branches (Q2639 — at exactly
//!   3 BOTH run): if 3+ sec → trash the OPPONENT's security top; if ≤3 sec → gain 2 memory.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_047::CANT_UNSUSPEND;
use crate::decision::prompt::catalog::bt16_047::SUSPEND_OPP;

/// `[When Digivolving]`: suspend 1 opponent Digimon, then 1 of their Digimon can't unsuspend until
/// the end of their turn. Both picks mandatory once any opponent Digimon exists; if none, both skip.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(susp) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_OPP)? {
        ops.push(Op::Suspend { iid: susp });
    }
    if ops.is_empty() {
        return lock_opponent(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| lock_opponent(ctx)))
}

fn lock_opponent(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(lock) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &CANT_UNSUSPEND)?
    {
        ops.push(Op::Restrict {
            iid: lock,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(ops_or_nothing(ops))
}

/// `[All Turns]` on a battle deletion (`When::WhenWinningBattle`): TWO INDEPENDENT sec-count branches
/// (Q2639 — at exactly 3 BOTH run): 3+ → trash the OPPONENT's security top; ≤3 → gain 2 memory.
fn on_battle_delete(ctx: &Ctx) -> RunResult {
    let sec = ctx.game.security_len(ctx.controller);
    let mut ops = Vec::new();
    if sec >= 3 {
        ops.push(Op::TrashSecurityTop {
            player: 1 - ctx.controller,
            n: 1,
        });
    }
    if ops.is_empty() {
        return gain_after_battle_delete(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        gain_after_battle_delete(ctx)
    }))
}

fn gain_after_battle_delete(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.game.security_len(ctx.controller) <= 3 {
        ops.push(Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        });
    }
    Ok(ops_or_nothing(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-047",
    name: "アキレウスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // Lv.5 w/[Pulsemon] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            in_text: Some(TextToken::Pulsemon),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Suspend 1 of your opponent’s Digimon. Then, 1 of their Digimon can't unsuspend until the end of their turn.",
                "【進化時】相手のデジモン1体をレストさせる。その後、相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
                "【進化時】使對方1隻數碼寶貝休息。之後，在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
                "【进化时】将对方的1只数码宝贝转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon deletes an opponent's Digimon in battle, if you have 3 or more security cards, trash the top card of your opponent's security stack. If you have 3 or fewer, gain 2 memory.",
                "【お互いのターン】このデジモンがバトルで相手のデジモンを消滅させたとき、自分のセキュリティが3枚以上なら、相手のセキュリティを上から1枚破棄する。自分のセキュリティが3枚以下なら、メモリー+2。",
                "【雙方回合】此數碼寶貝在對戰中消滅對方的數碼寶貝時，若我方安全區卡片有3張以上，從對方安全區最上面廢除1張卡片。若我方安全區卡片在3張以下，記憶體+2。",
                "【双方的回合】当此数码宝贝通过战斗消灭对方的数码宝贝时，若我方持有3张或更多的安防卡牌，则丢弃对方安防区最上方的1张卡牌。若我方持有的安防卡牌不多于3张，则内存值+2。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_battle_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC_LV5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A weak opponent Digimon Achillesmon (11000) deletes in battle.
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: suspend 1 opp + lock 1 opp from unsuspending.
    #[test]
    fn when_digivolving_suspends_and_locks() {
        let reg = Registry::new(vec![&CARD, &SRC_LV5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-SRC5"], false));
        g.players[0].hand = vec!["BT16-047".into()];
        g.players[1].battle.push(inst(8, &["T-OPP"], false));
        g.players[1].battle.push(inst(9, &["T-OPP"], false));
        g.players[0].security = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&SUSPEND_OPP) =>
                {
                    e.answer_choice(Answer::Iids(vec![8]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 8)
                            .unwrap()
                            .suspended
                    );
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 8)
                .expect("opp8")
                .suspended,
            "opp 8 suspended"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 9)
                .contains(&Modifier::Restrict(Restriction::Unsuspend))
        );
    }

    // [All Turns] battle delete at EXACTLY 3 security → BOTH: trash opp sec top AND gain 2 memory.
    #[test]
    fn battle_delete_at_three_security_fires_both_branches() {
        let reg = Registry::new(vec![&CARD, &SRC_LV5, &FILLER, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        // Achillesmon (11000) over a Lv.5 source, unsuspended attacker.
        g.players[0]
            .battle
            .push(inst(1, &["T-SRC5", "BT16-047"], false));
        // Weak opp Digimon to be deleted in battle. §11-2-7-1: a Digimon attack target must be a
        // SUSPENDED opponent Digimon, so this must be suspended for the attack to be legal.
        g.players[1].battle.push(inst(9, &["T-WEAK"], true));
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mem_before = e.committed().memory;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "opp deleted in battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "opp security top trashed (3+ branch)"
        );
        assert_eq!(c.memory, mem_before + 2, "gained 2 memory (≤3 branch)");
    }
}
