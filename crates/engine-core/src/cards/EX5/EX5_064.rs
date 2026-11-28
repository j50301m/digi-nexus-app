//! EX5-064 Koh & Sayo.
//! tamer; red; play cost 4; level none; DP none.
//! Traits: Light Fang.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Turn] If you have 2 or fewer memory, set it to 3.[On Play] [Main] By suspending this Tamer and placing the top card of one of your [Light Fang] or [Night claw] trait Digimon as that Digimon's bottom digivolution card, 1 of your Digimon may digivolve into a Digimon card in your hand without paying the cost.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_064::TARGET_PICK;

use crate::decision::prompt::catalog::ex5_064::SOURCE_PICK;

use crate::decision::prompt::catalog::ex5_064::CYCLE_PICK;

use crate::decision::prompt::catalog::ex5_064::GATE;
/// A field Digimon whose EFFECTIVE top trait is [Light Fang] or [Night Claw].
fn is_light_fang_night_claw(ctx: &Ctx, iid: Iid) -> bool {
    top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
        crate::card_query::catalog::ex5_064::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex5_064::TRAIT_EXACT_2.matches(&d)
    })
}

/// The hand Digimon cards `source` can digivolve into (the card prints no target restriction).
fn hand_targets_for(ctx: &Ctx, source: Iid) -> Vec<(usize, CardId)> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex5_064::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.printed_card_type() == CardType::Digimon,
    )
    .into_iter()
    .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
    .collect()
}

/// `[Start of Your Turn]`: if you have 2 or fewer memory, set it to 3.
fn start_of_turn_set_memory(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// `[On Play][Main]` shared body: suspend this Tamer + ＜CS-cycle＞ a [Light Fang]/[Night Claw] Digimon,
/// then digivolve 1 of your Digimon into a hand Digimon for free (reqs enforced).
static ON_PLAY_MAIN_FREE_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::Prepared(IndependentCosts::new(
        CostStep::suspend_self(),
        CostStep::material(SuspendMaterial::CycleTopToBottom {
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.all_digimons(Filter::your_digimon())
                        .into_iter()
                        .filter(|i| is_light_fang_night_claw(ctx, i.clone()))
                        .collect()
                },
                auto_single: false,
                prompt: &CYCLE_PICK,
            },
        }),
    )),
    benefit: &EffectStage::Process(|ctx, _| {
        // §15-8-3-7: the digivolve is read on the board the cycle left behind — the cycled
        // Digimon's new active top is simply its top there (Q3668: source may differ from the
        // cycle target), so nothing about the post-cycle stack is predicted.
        let sources: Vec<Iid> = ctx
            .all_digimons(Filter::your_digimon())
            .into_iter()
            .filter(|source| !hand_targets_for(ctx, source.clone()).is_empty())
            .collect();
        if sources.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(dv_source) = ctx
            .pick_from_iids_prompt(sources, 0, 1, &SOURCE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let targets = hand_targets_for(ctx, dv_source.clone());
        let options: Vec<CardId> = targets.iter().map(|(_, c)| c.clone()).collect();
        let Some((hand_index, _)) = ctx
            .pick_from_cards_prompt(options, 1, 1, &TARGET_PICK)?
            .first()
            .and_then(|&pick| targets.get(pick))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: dv_source,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::ex5_064::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX5-064",
    name: "コウ＆サヨ",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIGHT_FANG],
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
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [Main]",
                "【登場時】【メイン】",
                "【登場時】【主要】",
                "【登场时】【主要】",
            )),
            text: PromptText::new(
                "[On Play] [Main] By suspending this Tamer and placing the top card of one of your [Light Fang] or [Night claw] trait Digimon as that Digimon's bottom digivolution card, 1 of your Digimon may digivolve into a Digimon card in your hand without paying the cost.",
                "【登場時】【メイン】このテイマーをレストさせ、特徴に「ライトファング」/「ナイトクロウ」を持つ自分のデジモンに重ねられているカードを上から1枚そのデジモンの進化元の下に置くことで、自分のデジモン1体を手札のデジモンカードにコストを支払わずに進化できる。",
                "【登場時】【主要】使此馴獸師休息，將疊放在我方擁有「光之牙」/「夜之爪」特徵的數碼寶貝最上面的1張卡片放置在該數碼寶貝的進化元最下面，我方1隻數碼寶貝不需耗費消耗值即可進化成手牌中的數碼寶貝卡。",
                "【登场时】【主要】可将此驯兽师转换为休息状态，然后将重叠在我方拥有“光之牙”/“夜之爪”特征的数码宝贝最上方的1张卡牌置于该数码宝贝进化源最下方，并可以不支付费用将我方1只数码宝贝进化成手牌中的数码宝贝卡牌。",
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
                run: |ctx| start_of_turn_set_memory(ctx),
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_MAIN_FREE_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
                // performed — an already-suspended or suspend-locked source cannot pay.
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid.clone().is_some_and(|me| {
                        !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
                    })
                })),
                stages: &ON_PLAY_MAIN_FREE_DIGIVOLVE_STAGES,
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

    // A [Light Fang] Lv.2 egg — the ＜CS-cycle＞ carrier's current top (moved to the bottom).
    static LF_EGG: CardDef = CardDef {
        number: "T-LFE",
        name: "LightFangEgg",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::LIGHT_FANG],
        ..CardDef::EMPTY
    };
    static LF_ROOKIE: CardDef = CardDef {
        number: "T-LFR",
        name: "LightFangRookie",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LIGHT_FANG],
        ..CardDef::EMPTY
    };
    // A red Lv.3 digivolve source.
    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A red Lv.4 hand target whose line accepts a red Lv.3 source (cost 4).
    static TARGET4: CardDef = CardDef {
        number: "T-T4",
        name: "Target4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Turn]: memory 2 ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-064"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [Main]: suspend the Tamer + cycle a [Light Fang] Digimon (iid 2), then digivolve a SEPARATE
    // Digimon (iid 3, a red Lv.3) into a hand Lv.4 for FREE (Q3668 — the digivolve source differs from
    // the cycled Digimon). The shared free-payment path keeps memory unchanged.
    #[test]
    fn main_cycles_one_digimon_and_free_digivolves_another() {
        let reg = Registry::new(vec![&CARD, &LF_EGG, &LF_ROOKIE, &SRC3, &TARGET4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-064"], false)); // the Tamer
        g.players[0]
            .battle
            .push(inst(2, &["T-LFE", "T-LFR"], false)); // ＜CS-cycle＞ target (LF, stack 2)
        g.players[0].battle.push(inst(3, &["T-S3"], false)); // the digivolve source (red Lv.3)
        g.players[0].hand = vec!["T-T4".into()]; // the hand digivolve target
        g.players[0].deck = vec!["T-S3".into()]; // §8-1-3 draw
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // The cycle target then the digivolve source — each a single forced candidate, but a
                // 1-option min-1 pick STILL raises a decision, so answer with that option.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The Tamer is suspended (the cost).
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Tamer suspended"
        );
        // The cycle target's top moved to the bottom (LF_ROOKIE → bottom, LF_EGG became the new top).
        let cyc = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("cycle target");
        assert_eq!(
            cyc.stack_bottom().map(String::as_str),
            Some("T-LFR"),
            "old top cycled to the bottom"
        );
        assert_eq!(
            cyc.stack_top().map(String::as_str),
            Some("T-LFE"),
            "the buried card became the new top"
        );
        // The source digivolved into the hand Lv.4, for FREE (memory unchanged).
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("digivolve source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-T4"),
            "digivolved into the hand card"
        );
        assert_eq!(
            c.memory, before,
            "digivolved for free (cost 4 fully discounted)"
        );
    }

    // [On Play] (effect index 1): the SAME cycle-then-free-digivolve body off a from-hand play of
    // the Tamer (only the printed play cost 4 is paid; the digivolution itself is free).
    #[test]
    fn on_play_cycles_one_digimon_and_free_digivolves_another() {
        let reg = Registry::new(vec![&CARD, &LF_EGG, &LF_ROOKIE, &SRC3, &TARGET4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(2, &["T-LFE", "T-LFR"], false)); // ＜CS-cycle＞ target (LF, stack 2)
        g.players[0].battle.push(inst(3, &["T-S3"], false)); // the digivolve source (red Lv.3)
        g.players[0].hand = vec!["EX5-064".into(), "T-T4".into()];
        g.players[0].deck = vec!["T-S3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Iids(vec![2]),    // pay the cost
                Answer::Iids(vec![2]),    // the ＜CS-cycle＞ target
                Answer::Bool(true),       // the post-cost "may digivolve" gate
                Answer::Iids(vec![3]),    // the digivolve source (Q3668 — a different Digimon)
                Answer::Indices(vec![0]), // the hand Lv.4 to digivolve into
            ],
        );
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX5-064"))
            .expect("the Tamer entered");
        assert!(tamer.suspended, "the Tamer suspended as the cost");
        let cyc = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("cycle target");
        assert_eq!(
            cyc.stack_bottom().map(String::as_str),
            Some("T-LFR"),
            "the old top cycled to the bottom"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-T4"),
            "the source digivolved into the hand card"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            9 - 4,
            "only the Tamer's play cost 4 was paid — the digivolution was free"
        );
    }

    // [Security]: a checked Koh & Sayo enters the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &SRC3]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-S3"], false)); // attacker
        g.players[0].security = vec!["EX5-064".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["EX5-064".to_string()]),
            "Koh & Sayo entered the field as a Tamer from security"
        );
    }

    #[test]
    fn paid_cycle_may_decline_the_free_digivolve() {
        let reg = Registry::new(vec![&CARD, &LF_EGG, &LF_ROOKIE, &SRC3, &TARGET4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-064"], false));
        g.players[0]
            .battle
            .push(inst(2, &["T-LFE", "T-LFR"], false));
        g.players[0].battle.push(inst(3, &["T-S3"], false));
        g.players[0].hand = vec!["T-T4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 1 },
            &[
                Answer::Iids(vec![2]),
                Answer::Iids(vec![2]),
                Answer::Iids(vec![]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended)
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_bottom())
                .map(String::as_str),
            Some("T-LFR")
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-S3")
        );
        assert_eq!(c.next_digivolve_discount, 0);
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-8-4-4-1: a suspend LOCK bars the cost just as being suspended does.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &LF_EGG, &LF_ROOKIE, &SRC3, &TARGET4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["EX5-064"], false)));
        g.players[0]
            .battle
            .push(inst(2, &["T-LFE", "T-LFR"], false));
        g.players[0].battle.push(inst(3, &["T-S3"], false));
        g.players[0].hand = vec!["T-T4".into()];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked Tamer cannot declare the [Main]: {legal:?}"
        );
    }
}
