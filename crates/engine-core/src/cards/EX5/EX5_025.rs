//! EX5-025 Dianamon（ディアナモン） — Digimon / Blue / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Shaman]·[Olympos XII]·[Night Claw].
//! Digivolve: Blue·Red Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Night Claw]/[Light Fang] trait: Cost 4.
//! [Effect]
//!   ＜Blocker＞
//!   [When Digivolving][When Attacking][Once Per Turn] For each of this Digimon's digivolution cards,
//!     trash any 1 digivolution card from 1 of your opponent's Digimon. Then, until the end of your
//!     opponent's turn, all of their Digimon with no digivolution cards can't suspend.
//!   [All Turns][Once Per Turn] When an opponent's Digimon's digivolution card is trashed, unsuspend
//!     this Digimon.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3584, Q3585, Q3586, Q3587, §1-3-2, §15-14-1, §4-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_025::TRASH_PICK;

/// effect[0]: trash 1 opponent digivolution card per THIS Digimon's own digivolution card, then lock
/// suspend on every 0-dvc opponent Digimon for the window.
fn trash_per_dvc_then_lock(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // "For each of this Digimon's digivolution cards, trash any 1 …" — count = own §4-3-2 count.
    let count = digivolution_card_count(ctx.game, me);
    if count > 0 {
        // The combined pool across ALL opponent Digimon: (host, stack index, card).
        let mut pool: Vec<(Iid, usize, CardId)> = Vec::new();
        for iid in ctx.all_digimons(Filter::opponent_digimon()) {
            if let Some(inst) = ctx.game.instance(&iid) {
                for (pos, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
                    pool.push((iid.clone(), pos, source_id.to_string()));
                }
            }
        }
        if !pool.is_empty() {
            // §1-3-2 do-what-you-can: fewer under-cards than `count` → trash what exists.
            let want = u8::try_from(pool.len().min(count)).unwrap_or(u8::MAX);
            let picks = ctx.choose_under_locations_prompt(
                &pool
                    .iter()
                    .map(|&(ref host, position, _)| (host.clone(), position))
                    .collect::<Vec<_>>(),
                (want, want),
                &TRASH_PICK,
            )?;

            ops.extend(
                Simultaneous::TrashDigivolution(DigivolutionTrash::Chosen {
                    cards: picks,
                    count: None,
                })
                .into_ops(),
            );
        }
    }
    // "Then, until the end of your opponent's turn, all of their Digimon with no digivolution cards
    // can't suspend." (Q3585/86/87 — a continuous window condition, pushed regardless of the board.)
    ops.push(Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: Some(Restriction::Suspend),
        max_digivolution_cards: Some(0),
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
        immunity: None,
    });
    Ok(Outcome::Sequence(ops))
}

/// effect[1] `[All Turns][Once Per Turn]`: when an OPPONENT's digivolution card is trashed, unsuspend
/// this Digimon.
fn opp_dvc_trashed_unsuspend_self(ctx: &Ctx) -> RunResult {
    let Event::DigivolutionCardTrashed { ref hosts } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !hosts
        .iter()
        .any(|(_, facts)| facts.owner == 1 - ctx.controller)
    {
        return Ok(Outcome::Nothing); // "an OPPONENT's Digimon's digivolution card"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-025",
    name: "ディアナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24: the printed Blue·Red Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Night Claw]/[Light Fang] trait = two OR trait
        // lines (DigivolveReq.traits is AND, so an OR needs one line each), cost 4.
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["ナイトクロウ"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["ライトファング"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::NIGHT_CLAW,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][When Attacking][Once Per Turn]",
                "【進化時】【アタック時】［ターンに1回］",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving][When Attacking][Once Per Turn] For each of this Digimon's digivolution cards, trash any 1 digivolution card from 1 of your opponent's Digimon. Then, until the end of your opponent's turn, all of their Digimon with no digivolution cards can't suspend.",
                "【進化時】【アタック時】［ターンに1回］相手のデジモン1体の進化元をこのデジモンの進化元1枚ごとに、選んで1枚破棄する。その後、相手のターン終了まで、進化元を持たない相手のデジモン全てはレストできない。",
                "【進化時】【攻擊時】［每回合1次］此數碼寶貝每有1張進化元卡，選擇並廢除1張對方1隻數碼寶貝的進化元卡。之後，在對方回合結束前，對方未持有進化元的數碼寶貝全數無法休息。",
                "【进化时】【攻击时】[每回合1次]选择对方的1只数码宝贝，此数码宝贝每持有1张进化源，丢弃被选中数码宝贝的1张进化源。此后，直到对方的回合结束为止，对方所有没有进化源的数码宝贝无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an opponent's Digimon's digivolution card is trashed, unsuspend this Digimon.",
                "【お互いのターン】［ターンに1回］相手のデジモンの進化元が破棄されたとき、このデジモンをアクティブにする。",
                "【雙方回合】［每回合1次］對方數碼寶貝的進化元被廢除時，將此數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当对方数码宝贝的进化源被丢弃时，将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // Q3584: one OPT for dig OR atk
                condition: None,
                run: |ctx| trash_per_dvc_then_lock(ctx),
            },
        ),
        Effect::new(
            When::DigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opp_dvc_trashed_unsuspend_self(ctx),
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
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn has_suspend_lock(g: &Game, reg: &Registry, iid: crate::Iid) -> bool {
        crate::state::restriction_active(g, reg, iid, Restriction::Suspend)
    }

    // [When Attacking]: Dianamon has 2 digivolution cards → trashes 2 opponent under-cards, then
    // locks the 0-dvc opponent Digimon (Q3585/86/87 continuous window).
    #[test]
    fn attack_trashes_per_dvc_and_locks_no_dvc_opponents() {
        let reg = Registry::new(vec![&CARD, &BASE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        // Attacker = Dianamon over 2 digivolution cards (count 2).
        let mut atk = inst(1, &["T-FILL", "T-BASE", "EX5-025"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // Opponent: iid 10 has 3 under-cards (a pool of 3), iid 11 is bare (0 dvc → lockable).
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FILL", "T-FILL", "T-FILL"], false));
        g.players[1].battle.push(inst(11, &["T-FILL"], false));
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Trash 2 of iid 10's 3 under-cards.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // Assert on iid 10's stack shrink (the security-check battle also adds to the trash, so the
        // raw trash count is not a clean signal). 4 cards − 2 trashed = 2 (= Dianamon's own dvc count).
        let s10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("iid 10 survives");
        assert_eq!(
            s10.stack().len(),
            2,
            "2 digivolution cards trashed (= Dianamon's own count)"
        );
        // iid 11 (0 dvc) is locked; iid 10 (still 1 dvc after losing 2) is NOT locked (only 0-dvc).
        assert!(
            has_suspend_lock(c, &reg, 11),
            "the 0-dvc opponent Digimon can't suspend"
        );
        assert!(
            !has_suspend_lock(c, &reg, 10),
            "the >0-dvc opponent Digimon is unaffected"
        );
        // Q3586: a later 0-dvc entrant is locked by the live aura.
        let mut c2 = c.clone();
        c2.players[1].battle.push(inst(30, &["T-FILL"], false));
        assert!(
            has_suspend_lock(&c2, &reg, 30),
            "Q3586: a later 0-dvc entrant is locked"
        );
        // Q3587: gaining a digivolution card frees it.
        if let Some(i) = c2.players[1].battle.iter_mut().find(|i| i.iid == 30) {
            *i.stack_mut() = vec!["T-FILL".into(), "T-FILL".into()];
        }
        assert!(
            !has_suspend_lock(&c2, &reg, 30),
            "Q3587: gaining a dvc frees the Digimon"
        );
    }

    // effect[1]: when an opponent's digivolution card is trashed (by Dianamon's own box), Dianamon
    // unsuspends. Here Dianamon is SUSPENDED (post-attack) and has 1 dvc → its box trashes 1 opponent
    // under-card → the trash fires the unsuspend. Revert-proof: without the DigivolutionCardTrashed
    // reactor the attacker stays suspended.
    #[test]
    fn unsuspends_self_when_opponent_dvc_trashed() {
        let reg = Registry::new(vec![&CARD, &BASE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        // Dianamon over 1 digivolution card (count 1), SUSPENDED at the time it attacks.
        let mut atk = inst(1, &["T-BASE", "EX5-025"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // Opponent has an under-card to trash.
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FILL"], false));
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // iid 10: 2 cards − 1 trashed = 1 (the trash-count itself is muddied by the security battle).
        let s10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("iid 10 survives");
        assert_eq!(s10.stack().len(), 1, "1 opponent digivolution card trashed");
        let dia = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Dianamon on field");
        assert!(
            !dia.suspended,
            "Dianamon unsuspended after trashing an opponent's digivolution card"
        );
    }
}
