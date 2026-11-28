//! EX5-063 Leviamon（リヴァイアモン） — Digimon / Purple / Lv.6 / DP 13000 / play 13 / Mega / Virus /
//!   [Demon Lord]·[Seven Great Demon Lords].
//! Digivolve: Purple Lv.5: Cost 5 (single-colour line).
//! [Effect]
//!   ＜Security A. +1＞
//!   [On Play][When Digivolving] If your opponent has as many or more total Digimon and Tamers as you,
//!     delete 1 of your opponent's highest level Digimon. Then, delete 1 of your opponent's lowest
//!     level Digimon.
//!   [All Turns] When an opponent's Digimon is deleted, gain 1 memory for each Digimon deleted.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q3666: the "Then, delete 1 of your opponent's lowest level Digimon" runs REGARDLESS of the
//!     "if opp ≥ you" condition — the condition gates ONLY the FIRST (highest) delete.
//!   Q3667/Q6035: if this Leviamon is removed mid-resolution (an immediate "would leave" reaction to
//!     the first delete), the "then" (lowest) still resolves; but its now-gone [All Turns] box can't
//!     activate afterwards (naturally — it left the field).
//!   Q6037: the [All Turns] gives 1 memory PER opponent Digimon deleted, even on a simultaneous
//!     multi-delete. Q6038: your OWN Digimon deleted at the same time are EXCLUDED.
//!
//! - effect[0]/[1] `[On Play][When Digivolving]`: TWO `Effect`s (OnPlay + WhenDigivolving) with the
//!   SAME body — a card enters via a play OR a digivolve, never both, so this never double-fires (no
//!   OPT). The FIRST delete (highest level) is gated on "opp (Digimon + Tamers) ≥ your (Digimon +
//!   Tamers)"; the "then delete lowest" runs unconditionally (Q3666). The lowest is chosen from the
//!   opponent's current Digimon after the first deletion, including a surviving first target.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_063::HIGHEST_PICK;
use crate::decision::prompt::catalog::ex5_063::LOWEST_PICK;

/// Count `p`'s total battle-area Digimon AND Tamers (Options / breeding excluded).
fn digimon_tamer_count(ctx: &Ctx, p: Pid) -> usize {
    ctx.game
        .battle(p)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .count()
}

/// Choose (with tie resolution) the opponent Digimon among `ids` with the extreme level — the highest
/// when `want_max`, else the lowest. `None` when `ids` is empty.
fn pick_extreme_level(
    ctx: &Ctx,
    ids: &[Iid],
    want_max: bool,
    prompt: &'static PromptRef,
) -> Result<Option<Iid>, NeedDecision> {
    // Ruling 57 invariant A (§2-9-2 / Q2807 / Q3796): a LEVEL-LESS Digimon has no level, so it
    // neither sets nor ties the extreme (it used to enter the comparison at 0, taking every
    // "lowest level"); with no levelled Digimon in `ids` there is no extreme at all.
    let extreme = if want_max {
        CardNumber::highest(ids.iter().map(|i| ctx.level(i)))
    } else {
        CardNumber::lowest(ids.iter().map(|i| ctx.level(i)))
    };
    let target_level = extreme;
    if !target_level.exists() {
        return Ok(None);
    };
    let tied: Vec<Iid> = ids
        .iter()
        .filter(|&i| ctx.level(i) == target_level)
        .cloned()
        .collect();
    Ok(match tied.as_slice() {
        [only] => Some(only.clone()),
        _ => ctx
            .pick_from_iids_prompt(tied, 1, 1, prompt)?
            .into_iter()
            .next(),
    })
}

/// `[On Play][When Digivolving]`: (conditionally) delete the opponent's highest-level Digimon, then
/// delete the opponent's lowest-level Digimon.
fn on_play_when_dig_delete_extremes(ctx: &Ctx) -> RunResult {
    let opp_ids = ctx.all_digimons(Filter::opponent_digimon());
    if opp_ids.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let me = ctx.controller;
    let opp = if me == 0 { 1 } else { 0 };
    let mut ops: Vec<Op> = Vec::new();
    // FIRST delete (highest), gated: "if your opponent has as many or more total Digimon and Tamers".
    if digimon_tamer_count(ctx, opp) >= digimon_tamer_count(ctx, me)
        && let Some(h) = pick_extreme_level(ctx, &opp_ids, true, &HIGHEST_PICK)?
    {
        ops.push(Op::Delete { iid: h });
    }
    if ops.is_empty() {
        delete_lowest_digimon(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            delete_lowest_digimon(ctx)
        }))
    }
}

fn delete_lowest_digimon(ctx: &Ctx) -> RunResult {
    let low_pool = ctx.all_digimons(Filter::opponent_digimon());
    Ok(
        match pick_extreme_level(ctx, &low_pool, false, &LOWEST_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[All Turns]` (`When::OnAnyDeletion`): +1 memory each time an OPPONENT's Digimon is deleted
/// (fires once per deleted instance → 1 memory per opponent Digimon, your own excluded).
fn all_turns_memory_per_opp_deletion(ctx: &Ctx) -> RunResult {
    if !ctx
        .event
        .deletions()
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.as_ref().is_some_and(|f| f.is_digimon))
    {
        return Ok(Outcome::Nothing);
    }

    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-063",
    name: "リヴァイアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    properties: &[Property::SecurityAttack(1)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] If your opponent has as many or more total Digimon and Tamers as you, delete 1 of your opponent's highest level Digimon. Then, delete 1 of your opponent’s lowest level Digimon.",
                "【登場時】【進化時】相手のデジモンとテイマーの合計体数が自分のデジモンとテイマーの合計体数以上なら、最もLv.の高い相手のデジモン1体を消滅させる。その後、最もLv.の低い相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】若對方場上數碼寶貝和馴獸師合計的數量多於等於我方場上數碼寶貝和馴獸師合計的數量，消滅對方1隻Lv.最高的數碼寶貝。之後，消滅對方1隻Lv.最低的數碼寶貝。",
                "【登场时】【进化时】若对方数码宝贝和驯兽师的合计数量与我方数码宝贝和驯兽师的合计数量相同或更多，则消灭对方1只Lv.最高的数码宝贝。此后，消灭对方1只Lv.最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When an opponent's Digimon is deleted, gain 1 memory for each Digimon deleted.",
                "【お互いのターン】相手のデジモンが消滅したとき、消滅したデジモン1体ごとに、メモリー+1。",
                "【雙方回合】對方的數碼寶貝消滅時，每消滅1隻數碼寶貝，記憶體+1。",
                "【双方的回合】当对方的数码宝贝被消灭时，每有1只被消灭的数码宝贝，内存值+1。",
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
                run: |ctx| on_play_when_dig_delete_extremes(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig_delete_extremes(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| all_turns_memory_per_opp_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_L6: CardDef = CardDef {
        number: "T-O6",
        name: "OppSixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP_L3: CardDef = CardDef {
        number: "T-O3",
        name: "OppThreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OWN_MON: CardDef = CardDef {
        number: "T-OWN",
        name: "Ownmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A Purple Lv.5 body — the printed digivolve line's source.
    static PUR5: CardDef = CardDef {
        number: "T-P5",
        name: "Purplefive",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): the same highest-then-lowest delete off a real Purple
    // Lv.5 digivolution, and the [All Turns] box gains 1 memory per opponent Digimon deleted.
    #[test]
    fn when_digivolving_deletes_highest_and_lowest_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPP_L6, &OPP_L3, &PUR5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-P5"]));
        g.players[0].hand = vec!["EX5-063".into()];
        g.players[0].deck = vec!["T-P5".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(9, &["T-O6"])); // lv6 highest
        g.players[1].battle.push(inst(10, &["T-O3"])); // lv3 lowest
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            // Each extreme has exactly one candidate, so both picks are forced and nothing is asked.
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.is_empty(),
            "both the highest (lv6) and the lowest (lv3) opponent Digimon were deleted"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            10 - 5 + 2,
            "digivolution cost 5, then 1 memory per opponent Digimon deleted"
        );
    }

    // [On Play] with opp (2 Digimon) ≥ you (Leviamon only, 1) → delete highest (lv6) THEN lowest (lv3):
    // both opp Digimon deleted, and the [All Turns] gains 2 memory (1 per opp Digimon deleted).
    #[test]
    fn on_play_deletes_highest_and_lowest_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPP_L6, &OPP_L3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10; // the play may cross zero while its effect finishes
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-063".into()];
        g.players[1].battle.push(inst(9, &["T-O6"])); // lv6 highest
        g.players[1].battle.push(inst(10, &["T-O3"])); // lv3 lowest
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "highest (lv6) deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "lowest (lv3) deleted"
        );
        // 10 − 13 + 2 = -1 after the effect.
        assert_eq!(
            crate::memory_from(c, 0),
            -1,
            "gained 1 memory per opp Digimon deleted (2 total)"
        );
    }

    // Q3666 revert-proof: opp (1) is FEWER than you (Leviamon + own Digimon = 2), so the "if" fails →
    // the highest delete is SKIPPED, but the "then delete lowest" STILL runs. With a single opp
    // Digimon, only that one is deleted (as the lowest), and +1 memory. If the condition wrongly gated
    // the whole effect, nothing would be deleted.
    #[test]
    fn then_delete_lowest_runs_even_when_condition_fails() {
        let reg = Registry::new(vec![&CARD, &OPP_L3, &OWN_MON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10; // enough capacity to pay 13
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-063".into()];
        g.players[0].battle.push(inst(1, &["T-OWN"])); // your own Digimon → you have 2, opp has 1
        g.players[1].battle.push(inst(10, &["T-O3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest still deleted despite the failed 'if'"
        );
        // 10 − 13 + 1 = -2 after the effect.
        assert_eq!(
            crate::memory_from(c, 0),
            -2,
            "1 memory for the single opp Digimon deleted"
        );
    }

    #[test]
    fn lowest_delete_can_choose_the_survivor_of_the_highest_delete() {
        static ARMOR: CardDef = CardDef {
            number: "T-ARMOR",
            name: "Armored Six",
            card_type: CardType::Digimon,
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            properties: &[Property::ArmorPurge],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ARMOR, &OPP_L3, &OWN_MON]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![inst(9, &["T-O3", "T-ARMOR"]), inst(10, &["T-OWN"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision().unwrap().chooser, 1);
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 9));
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    }
}
