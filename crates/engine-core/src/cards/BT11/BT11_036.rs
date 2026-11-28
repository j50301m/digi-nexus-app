//! BT11-036 Chuumon（チューモン） — Yellow/Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Beast], Virus.
//! Digivolve: Yellow/Black Lv.2: Cost 1.
//! Effect: [Your Turn] When this Digimon would digivolve into a card with [Sukamon] in its name,
//!           reduce the digivolution cost by 1.
//! Inherited: [On Deletion] If this Digimon has [Sukamon] or [Etemon] in its name, you may play 1
//!           [Chuumon] from your trash suspended without paying the cost.
//! Security: (none)
//!
//! - digivolve: the printed Yellow/Black Lv.2 cost 1 line authored as TWO single-colour OR lines
//!   (Yellow Lv.2 cost 1, Black Lv.2 cost 1) per the BT8 2-colour convention.
//! - effect[0] `[Your Turn]` cost cut: a DECLARATIVE `digivolve_cost_mods` entry (ST10-04 Gatomon
//!   precedent) — while this Chuumon is the source's live top on your turn, a digivolve INTO a target
//!   card whose name CONTAINS [Sukamon] (alias-aware) costs 1 less. `delta` is the REDUCTION amount.
//! - inherited `[On Deletion]` (`ActiveAt::Inherited`, fires for the CARRIER this card sits under):
//!   IF the carrier's name contains [Sukamon] or [Etemon] → "you may play 1 [Chuumon] from your trash
//!   suspended without paying the cost". A labeled gate, then a labeled pick of a [Chuumon] in trash,
//!   played free + `enters_suspended`. No [Chuumon] in trash → the gate is not offered.

use crate::card_query::catalog::bt11_036 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_036::PLAY_GATE;
use crate::decision::prompt::catalog::bt11_036::PLAY_PICK;

/// "a card with [Sukamon] in its name" — the digivolve-target predicate (alias-aware contains).
fn into_sukamon(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_SUKAMON.matches(&d)
}

/// "1 [Chuumon]" — the play candidate (alias-aware name; a Digimon).
fn chuumon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_2.matches(&d)
}

fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let name_ok = ctx.acting_card_facts().is_some_and(|facts| {
        facts.matches_name(&query::NAME_CONTAINS_SUKAMON)
            || facts.matches_name(&query::NAME_CONTAINS_ETEMON)
    });
    if !name_ok {
        return Ok(Outcome::Nothing);
    }
    // "you may play 1 [Chuumon] from your trash suspended without paying the cost".
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(chuumon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(index, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: true,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-036",
    name: "チューモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If this Digimon has [Sukamon] or [Etemon] in its name, you may play 1 [Chuumon] from your trash suspended without paying the cost.",
            "【消滅時】このデジモンが名称に「スカモン」か「エテモン」を含んでいたとき、自分のトラッシュから、「チューモン」1枚をコストを支払わずにレスト状態で登場できる。",
            "【消滅時】當此數碼寶貝在名稱包含「大便獸」或「悟空獸」時，從我方廢卡區中，1張「老鼠獸」不需耗費消耗值即可以休息狀態登場。",
            "【消灭时】当此数码宝贝的名称中包含“大便兽”或“猿猴兽”时，可以从我方的废弃区中，不支付费用以休息状态登场1张“吱吱兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_on_deletion(ctx),
        },
    )],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_sukamon,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Sukamon]-name Lv.4 to digivolve into (the cost-cut target).
    static SUKA: CardDef = CardDef {
        number: "T-SUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::ABNORMAL],
        ..CardDef::EMPTY
    };
    // A non-Sukamon Lv.4 (no cut).
    static OTHER4: CardDef = CardDef {
        number: "T-OTH4",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A carrier named "Sukamon" (so the inherited name gate passes).
    static SUKA_TOP: CardDef = CardDef {
        number: "T-STOP",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ABNORMAL],
        ..CardDef::EMPTY
    };
    // A non-Sukamon/Etemon carrier (name gate fails).
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PTOP",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Your Turn] cost cut: digivolving Chuumon INTO a [Sukamon] costs 1 less (3 → 2). Drive the real
    // digivolve and assert the memory delta (the ST10-04 idiom).
    #[test]
    fn cost_cut_into_sukamon() {
        let reg = Registry::new(vec![&CARD, &SUKA, &OTHER4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10; // headroom so the cheap digivolve doesn't flip memory (assert the delta)
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-036"], false)); // Chuumon as the source top
        g.players[0].hand = vec!["T-SUKA".into()];
        let mut e = Engine::new(g, &reg);
        // Sukamon's printed yellow Lv.3 line is cost 3; this Chuumon's [Your Turn] mod reduces it to 2.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 8, "cost 3 − 1 = 2 paid (10 → 8)");
    }

    // No cut for a non-[Sukamon] target.
    #[test]
    fn no_cut_into_non_sukamon() {
        let reg = Registry::new(vec![&CARD, &SUKA, &OTHER4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-036"], false));
        g.players[0].hand = vec!["T-OTH4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 7, "full cost 3, no discount (10 → 7)");
    }

    // Inherited [On Deletion]: a Sukamon carrier (with Chuumon buried) is deleted → may play a
    // [Chuumon] from trash SUSPENDED for free.
    #[test]
    fn inherited_plays_chuumon_suspended_on_deletion() {
        let reg = Registry::new(vec![&CARD, &SUKA_TOP, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks p0's Sukamon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        // p0's Sukamon (4000 effective? printed 1000) with a Chuumon digivolution card under it.
        g.players[0]
            .battle
            .push(inst(1, &["BT11-036", "T-STOP"], true));
        g.players[1].battle.push(inst(10, &["T-BIG"], false)); // 15000 attacker
        g.players[0].trash = vec!["BT11-036".into()]; // a Chuumon in trash to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let chuu = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT11-036"));
        assert!(chuu.is_some(), "a Chuumon was played from trash");
        assert!(chuu.unwrap().suspended, "it entered SUSPENDED");
    }

    // Inherited name gate: a non-Sukamon/Etemon carrier doesn't offer the play.
    #[test]
    fn inherited_no_play_when_name_fails() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT11-036", "T-PTOP"], true));
        g.players[1].battle.push(inst(10, &["T-BIG"], false));
        g.players[0].trash = vec!["BT11-036".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(gates, 0, "name gate failed → no play offered");
    }

    #[test]
    fn two_single_colour_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 1)
        );
    }

    #[test]
    fn inherited_deletion_keeps_the_carriers_effective_name() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_st1_04::CARD,
            &crate::cards::card_bt11_043::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        let mut carrier = inst(1, &["BT11-036", "ST1-04"], true);
        // The effective state created by KingSukamon's name/colour/DP replacement.
        carrier.buffs_mut().push(crate::Buff::rule(
            crate::BuffKind::OverrideCardInfo {
                name: Some("スカモン".into()),
                colors: vec![Color::White],
                base_dp: Some(3000),
            },
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(carrier);
        g.players[1].battle.push(inst(10, &["BT11-043"], false));
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut offered_play = false;
        for _ in 0..30 {
            if result != StepResult::AwaitDecision {
                break;
            }
            if crate::card_test_choices::has_offered_selection(&e) {
                offered_play = true;
            }
            result = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    offered_play = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert!(offered_play, "the effective Sukamon name survives deletion");
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| { i.stack_top().map(String::as_str) == Some("BT11-036") && i.suspended })
        );
    }
}
