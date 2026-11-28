//! BT17-087 Marcus Damon（大門大） — Tamer / Yellow·Red / play cost 4.
//! [Effect]
//!   [On Play] Until the end of your opponent's turn, 1 of your [Marcus Damon]s is also treated as a
//!     3000 DP Digimon, can't digivolve and gains ＜Blocker＞.
//!   [All Turns] When this Tamer becomes suspended, 1 of your Digimon gets +3000 DP for the turn. If
//!     you have a Digimon with [Agumon] or [Greymon] in its name, gain 1 memory.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q2870, Q6007-6011, Q6008, Q6009, Q6010, Q6011.

use crate::card_query::catalog::bt17_087 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_087::DP_PICK;
use crate::decision::prompt::catalog::bt17_087::TREAT_PICK;

/// Your [Marcus Damon] Tamers (a Tamer instance whose name contains "Marcus Damon" — includes self).
fn your_marcus(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon().card_type(Some(CardType::Tamer)))
        .into_iter()
        .filter(|iid| ctx.matches_name(iid, &query::NAME_EXACT_1))
        .collect()
}

fn on_play_treat(ctx: &Ctx) -> RunResult {
    let cands = your_marcus(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TREAT_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::TreatTamerAsDigimon {
            iid: target.clone(),
            dp: 3000,
            duration: dur.clone(),
        },
        Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Blocker,
            duration: dur,
        },
    ]))
}

fn when_this_suspended(ctx: &Ctx) -> RunResult {
    // "When THIS Tamer becomes suspended" — self-keyed via the broadcast event's iid.
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| m.iid == me) {
        return Ok(Outcome::Nothing);
    }
    let mut ops = Vec::new();
    // "1 of your Digimon gets +3000 DP for the turn."
    if let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)? {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        gain_with_agumon_or_greymon(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            gain_with_agumon_or_greymon(ctx)
        }))
    }
}

fn gain_with_agumon_or_greymon(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "If you have a Digimon with [Agumon] or [Greymon] in its name, gain 1 memory."
    let has_line = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| {
            ctx.matches_name(&iid, &query::NAME_CONTAINS_AGUMON)
                || ctx.matches_name(&iid, &query::NAME_CONTAINS_GREYMON)
        });
    if has_line {
        ops.push(Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-087",
    name: "大門大",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow, Color::Red],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Until the end of your opponent's turn, 1 of your [Marcus Damon]s is also treated as a 3000 DP Digimon, can't digivolve and gains ＜Blocker＞.",
                "【登場時】相手のターン終了まで、自分の「大門大」1体はデジモン・DP3000としても扱い、進化できず、≪ブロッカー≫を得る。",
                "【登場時】在對方回合結束前，我方1隻「大門大」可視為數碼寶貝・DP3000，無法進化，獲得《格擋》。",
                "【登场时】直到对方的回合结束为止，我方的1张“大门大”也视为数码宝贝·DP3000，无法进化，并获得《阻挡者》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Tamer becomes suspended, 1 of your Digimon gets +3000 DP for the turn. If you have a Digimon with [Agumon] or [Greymon] in its name, gain 1 memory.",
                "【お互いのターン】このテイマーがレストしたとき、ターン終了まで、自分のデジモン1体をDP+3000。名称に「アグモン」/「グレイモン」を含む自分のデジモンがいるなら、メモリー+1。",
                "【雙方回合】此馴獸師休息時，在回合結束前，我方1隻數碼寶貝的DP值+3000。若場上存在我方名稱包含「亞古獸」/「暴龍獸」的數碼寶貝，記憶體+1。",
                "【双方的回合】当此驯兽师转换为休息状态时，直到回合结束为止，我方1只数码宝贝的DP+3000。若我方场上存在名称中包含“亚古兽”/“暴龙兽”的数码宝贝，则内存值+1。",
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
                run: |ctx| on_play_treat(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_this_suspended(ctx),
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
    // A Digimon whose [Main] suspends the Tamer at iid 1 (to drive the [All Turns] self-suspend box).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: treat this Marcus as a 3000 DP Digimon that can't digivolve and gains ＜Blocker＞.
    #[test]
    fn on_play_treats_marcus_as_digimon() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-087".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![*options.first().unwrap_or(&0)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let marcus = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT17-087"))
            .expect("Marcus on the field");
        assert_eq!(
            crate::effective_dp(c, &reg, marcus.iid),
            3000,
            "treated as a 3000 DP Digimon"
        );
        assert!(
            crate::has_keyword(c, &reg, marcus.iid, Property::Blocker),
            "gained ＜Blocker＞"
        );
    }

    // [All Turns]: when this Marcus becomes suspended → +3000 DP to a Digimon, +1 memory ([Agumon] present).
    #[test]
    fn when_suspended_buffs_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-087"])); // Marcus (the reactor, unsuspended)
        g.players[0].battle.push(inst(2, &["T-AGU"])); // an [Agumon] (the memory clause + the +3000 target)
        g.players[0].battle.push(inst(3, &["T-SUS"])); // suspends iid 1
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => e.answer_choice(Answer::Iids(vec![
                    *options.iter().find(|&&x| x == 2).unwrap_or(&2),
                ])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Marcus suspended"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            3000 + 3000,
            "+3000 DP to the chosen Digimon"
        );
        assert_eq!(c.memory - before, 1, "+1 memory ([Agumon] present)");
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT17-087".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // Marcus's [On Play] (a mandatory ChooseDigimon picking which Marcus to treat as a
            // Digimon) fires when it is played from security; answer it with the right kind.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![*options.first().unwrap_or(&0)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-087")),
            "Marcus was played from security for free"
        );
    }
}
