//! BT13-095 Marcus Damon（大門大） — Tamer / Red,Yellow / play 5
//! [Effect]
//!   [Start of Your Turn] If you have 2 or fewer memory, set it to 3.
//!   [On Play] You may suspend this Tamer.
//!   [All Turns] When this Tamer becomes suspended, 1 of your opponent's Digimon gets -3000 DP for the
//!     turn. Then, if you have a Digimon with [Agumon] or [Greymon] in its name, gain 1 memory.
//! [Inherited] (none)
//! [Security] Play this card without paying the cost.
//!
//! References: Q2341.

use crate::card_query::catalog::bt13_095 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_095::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt13_095::SUSPEND_GATE;

fn agumon_or_greymon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_AGUMON) || d.matches_name(&query::NAME_CONTAINS_GREYMON)
}

// [Start of Your Turn]: if memory ≤ 2, set it to 3.
fn start_turn_set_memory(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) <= 2 {
        Ok(Outcome::Sequence(vec![Op::SetMemory {
            player: ctx.controller,
            value: 3,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

// [On Play]: you may suspend this Tamer.
fn on_play_may_suspend(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&SUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: me }]))
}

// [All Turns] when THIS Tamer becomes suspended: 1 opp Digimon -3000 DP; then if you have an
// [Agumon]/[Greymon] Digimon, +1 memory (Q2341 — independent halves).
fn when_suspended(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing);
    }
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        return Ok(Outcome::then_sequence(
            vec![Op::ModifyDp {
                iid,
                delta: -3000,
                duration: Duration::ThisTurn,
            }],
            |ctx, _| gain_for_agumon_or_greymon(ctx),
        ));
    }
    gain_for_agumon_or_greymon(ctx)
}

fn gain_for_agumon_or_greymon(ctx: &Ctx) -> RunResult {
    let has = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| agumon_or_greymon(&d))
        });
    Ok(if has {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }])
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT13-095",
    name: "大門大",
    card_type: CardType::Tamer,
    colors: &[Color::Red, Color::Yellow],
    play_cost: CardNumber::new(5),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or fewer memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may suspend this Tamer.",
                "【登場時】このテイマーをレストできる。",
                "【登場時】可以使此馴獸師休息。",
                "【登场时】可以将此驯兽师转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Tamer becomes suspended, 1 of your opponent's Digimon gets -3000 DP for the turn. Then, if you have a Digimon with [Agumon] or [Greymon] in its name, gain 1 memory.",
                "【お互いのターン】このテイマーがレストしたとき、このターンの間、相手のデジモン1体をDP-3000。その後、名称に「アグモン」か「グレイモン」を含む自分のデジモンがいるなら、メモリー+1。",
                "【雙方回合】此馴獸師休息時，在這個回合，對方1隻數碼寶貝的DP值-3000。之後，若場上存在我方名稱包含「亞古獸」或「暴龍獸」的數碼寶貝，記憶體+1。",
                "【双方的回合】当此驯兽师转换为休息状态时，本回合中，对方1只数码宝贝的DP-3000。此后，若我方场上存在名称中包含“亚古兽”或“暴龙兽”的数码宝贝，则内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_turn_set_memory(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_may_suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_suspended(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] suspend self → WhenSuspended: opp -3000 + (with Agumon) +1 memory.
    #[test]
    fn on_play_suspend_triggers_debuff_and_memory() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(2, &["T-AGU"]));
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        g.players[0].hand = vec!["BT13-095".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            2000,
            "opp got -3000 (5000 → 2000)"
        );
        // memory: -5 play cost, +1 from the Agumon → before -5 +1.
        assert_eq!(crate::memory_from(c, 0), before - 5 + 1, "paid 5, gained 1");
    }

    // Q2341: with an Agumon but NO opponent Digimon, still gain 1 memory (the -3000 fizzles).
    #[test]
    fn gains_memory_without_opp_digimon() {
        let reg = Registry::new(vec![&CARD, &AGUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(2, &["T-AGU"]));
        g.players[0].hand = vec!["BT13-095".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // suspend
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before - 5 + 1,
            "gained 1 (Q2341)"
        );
    }

    static OPP_ATTACKER: CardDef = CardDef {
        number: "T-OPP2",
        name: "Oppattacker",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // box0 [Start of Your Turn]: memory ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_3() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-095"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // box3 [Security]: revealed on security, played for free.
    #[test]
    fn security_plays_for_free() {
        let reg = Registry::new(vec![&CARD, &OPP_ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-OPP2"])); // attacker
        g.players[1].security = vec!["BT13-095".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // Playing BT13-095 also fires its own [On Play] "you may suspend this Tamer" gate — decline.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT13-095".to_string()]),
            "the Tamer entered p1's battle area for free"
        );
        assert!(c.players[1].security.is_empty());
    }
}
