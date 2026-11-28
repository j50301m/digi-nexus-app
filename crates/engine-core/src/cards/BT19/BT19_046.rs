//! BT19-046 Chamblemon（シャンブルモン） — Green Digimon / Lv.4 / DP 3000 / play 4 / Champion / Virus / [Vegetation].
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, 1 of their Digimon
//!         with the [Data] trait can't unsuspend until the end of their turn.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_046::RESTRICT_PROMPT;
use crate::decision::prompt::catalog::bt19_046::SUSPEND_PROMPT;

/// The opponent's field Digimon (incl. egg §4-3-1) whose TOP card has the [Data] ATTRIBUTE.
fn opponent_data_digimon(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                    d.is_digimon()
                        && crate::card_query::catalog::bt19_046::TRAIT_EXACT_1.matches(&d)
                })
            })
            .map(|i| i.iid())
            .collect()
    }
}

// [On Play] [When Digivolving]: suspend 1 opp Digimon, then a [Data]-attribute opp Digimon can't
// unsuspend until the end of their turn.
fn suspend_then_restrict(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) Suspend 1 of the opponent's Digimon (mandatory; skipped when the opponent has none).
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PROMPT)?
    {
        ops.push(Op::Suspend { iid: target });
    }
    if ops.is_empty() {
        return restrict_data(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| restrict_data(ctx)))
}

fn restrict_data(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let data_cands = opponent_data_digimon(ctx);
    if !data_cands.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(data_cands, 1, 1, &RESTRICT_PROMPT)?
            .first()
            .cloned()
    {
        ops.push(Op::Restrict {
            iid,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT19-046",
    name: "シャンブルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, 1 of their Digimon with the [Data] trait can't unsuspend until the end of their turn.",
            "【登場時】【進化時】相手のデジモン1体をレストさせる。その後、相手のターン終了まで、特徴に「データ種」を持つ相手のデジモン1体はアクティブにならない。",
            "【登場時】【進化時】使對方1隻數碼寶貝休息。之後，在對方回合結束前，對方1隻擁有「數據種」特徵的數碼寶貝無法為活動狀態。",
            "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。此后，直到对方的回合结束为止，对方1只拥有“数据种”特征的数码宝贝无法转换为活跃状态。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_restrict(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_restrict(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Data]-ATTRIBUTE opponent Digimon (the restrict target).
    static DATA_OPP: CardDef = CardDef {
        number: "T-DATA",
        name: "ナノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Data,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A NON-[Data] opponent Digimon — suspendable, but never a restrict target.
    //
    // It used to carry a digi-TYPE literally spelled "Data" while its attribute was Virus, to assert
    // that the type cell does not satisfy a `[Data]` gate. §2-3-2 says the opposite — "Traits:
    // Includes form, attribute, type" — so a card whose TYPE cell reads `Data` does have the [Data]
    // trait, and the old fixture was proving a distinction the rules do not make (on a card that
    // does not exist: no card in the pool prints an attribute name as a digi-type).
    static VIRUS_OPP: CardDef = CardDef {
        number: "T-VIR",
        name: "Virusmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Virus,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn suspended(g: &Game, iid: crate::Iid) -> bool {
        g.players
            .iter()
            .flat_map(|p| p.battle.iter())
            .find(|i| i.iid == iid)
            .map(|i| i.suspended)
            .unwrap_or(false)
    }

    // [On Play]: suspend the opp Digimon, then the [Data]-attribute opp Digimon can't unsuspend.
    #[test]
    fn on_play_suspends_then_restricts_data_digimon() {
        for blocked in [false, true] {
            let reg = Registry::new(vec![&CARD, &DATA_OPP, &VIRUS_OPP]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].hand = vec!["BT19-046".into()];
            g.players[1].battle.push(inst(2, &["T-DATA"])); // [Data] attribute
            g.players[1].battle.push(inst(3, &["T-VIR"])); // not [Data] in any of its three trait cells
            if blocked {
                g.players[1].battle[1].buffs_mut().push(Buff::rule(
                    BuffKind::Restrict(Restriction::Suspend),
                    crate::DurationData::ThisTurn,
                ));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut suspended_pick = false;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    // first ChooseDigimon = suspend (any opp Digimon) → pick the Virus one (3);
                    // second ChooseDigimon = restrict ([Data] only) → its options exclude 3.
                    DecisionKind::ChooseDigimon { options, .. } if !suspended_pick => {
                        suspended_pick = true;
                        assert!(
                            options.contains(&2) && options.contains(&3),
                            "suspend = any opp Digimon"
                        );
                        e.answer_choice(Answer::Iids(vec![3]))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        assert_eq!(
                            suspended(e.game(), 3),
                            !blocked,
                            "suspension has already resolved"
                        );
                        assert!(
                            options.contains(&2) && !options.contains(&3),
                            "restrict candidates = the [Data] trait only (§2-3-2: form/attribute/type)"
                        );
                        e.answer_choice(Answer::Iids(vec![2]))
                    }
                    // Retain each gate in the default pending order.
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            let c = e.committed();
            assert_eq!(suspended(c, 3), !blocked);
            let mods = crate::collect_modifiers(c, &reg, 2);
            assert!(
                mods.contains(&Modifier::Restrict(Restriction::Unsuspend)),
                "the [Data]-attribute opp Digimon can't unsuspend"
            );
            assert!(
                !crate::collect_modifiers(c, &reg, 3)
                    .contains(&Modifier::Restrict(Restriction::Unsuspend)),
                "the non-[Data] Digimon is not restricted"
            );
        }
    }

    // No [Data]-attribute opponent Digimon → only the suspend happens (the restrict is skipped).
    #[test]
    fn restrict_skipped_without_data_digimon() {
        let reg = Registry::new(vec![&CARD, &VIRUS_OPP, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC3"])); // a Lv.3 green source to digivolve from
        g.players[0].hand = vec!["BT19-046".into()];
        g.players[0].deck = vec!["T-SRC3".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(3, &["T-VIR"])); // only a non-[Data] Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // Count the Digimon picks: exactly ONE (the suspend) — the [Data] restrict is skipped because
        // there is no [Data]-attribute opponent Digimon.
        let mut choose_digimon_count = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    choose_digimon_count += 1;
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                // Retain each gate in the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(suspended(c, 3), "the only opp Digimon was suspended");
        assert_eq!(
            choose_digimon_count, 1,
            "only the suspend pick — the [Data] restrict is skipped (no [Data] Digimon)"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 3)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "no [Data] Digimon → no unsuspend restriction applied"
        );
    }
}
