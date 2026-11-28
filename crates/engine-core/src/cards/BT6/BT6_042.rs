//! BT6-042 Babamon（ババモン） — Yellow Digimon, Lv.6, DP 10000, play cost 11, Mega, [Ancient], Vaccine.
//! Digivolve: Yellow/Green Lv.5: Cost 3.
//! Effect: [On Deletion] You may play 1 [Rosemon] or up to 2 yellow level 3 Digimon cards from your
//!         hand without paying their memory costs.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Deletion]` (`When::OnDeletion`): an OPTIONAL "you may play" with TWO branches —
//! (a) 1 Digimon named [Rosemon], OR (b) up to 2 yellow level-3 Digimon — all from hand, free.
//! Decision UX (a single optional "you may [pick]"): a labelled yes/no gate first, then — only when
//! BOTH branches are available — a labelled mode pick of which branch, then the branch's play(s):
//! * [Rosemon] branch: a mandatory labelled pick of 1 [Rosemon] in hand → free `Op::PlayCardFromZone`.
//! * yellow-Lv.3 branch: an "up to 2" labelled mass pick → free plays, emitted high→low so each
//!   hand removal at apply time leaves the next chosen index valid (the BT5-087 idiom).
//!
//! No candidate in EITHER branch ⇒ no gate at all (`Outcome::Nothing`). If only one branch has
//! candidates the gate leads straight into it (no redundant mode pick).

use crate::card_query::catalog::bt6_042 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_042::PLAY_GATE;
use crate::decision::prompt::catalog::bt6_042::ROSEMON_PICK;
use crate::decision::prompt::catalog::bt6_042::YELLOW3_PICK;

fn is_rosemon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_ROSEMON.matches(&d)
}
fn is_yellow_lv3(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Yellow)
        && d.printed_level().equal_to(3)
}

/// Hand `(index, card)` candidates matching `accept`.
fn hand_candidates(ctx: &Ctx, accept: fn(LiveCard<'_>) -> bool) -> Vec<(usize, CardId)> {
    {
        ctx.game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| ctx.registry.get(c).is_some_and(accept))
            .map(|(i, c)| (i, c.clone()))
            .collect()
    }
}

/// Free-play the picked hand `(index, _)` cards, emitted high→low (BT5-087 idiom) so each removal
/// leaves the next chosen index valid.
fn play_picked(p: Pid, cands: &[(usize, CardId)], picked: Vec<usize>) -> Vec<Op> {
    let mut idxs: Vec<usize> = picked
        .into_iter()
        .filter_map(|j| cands.get(j).map(|(i, _)| *i))
        .collect();
    idxs.sort_unstable_by(|a, b| b.cmp(a));
    Simultaneous::PlayWithoutPaying {
        sources: idxs
            .into_iter()
            .map(|index| PlaySource::Zone {
                player: p,
                zone: Zone::Hand,
                index,
            })
            .collect(),
        trigger_on_play: true,
        enters_suspended: false,
        then_grant: None,
    }
    .into_ops()
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let rosemon = hand_candidates(ctx, is_rosemon);
    let yellow3 = hand_candidates(ctx, is_yellow_lv3);
    if rosemon.is_empty() && yellow3.is_empty() {
        return Ok(Outcome::Nothing); // nothing to play in either branch
    }
    // Single optional "you may [play]" → labelled yes/no gate first.
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let mut candidates = rosemon.clone();
        candidates.extend(yellow3.iter().cloned());
        let split = rosemon.len();
        let mut combinations: Vec<_> = (0..candidates.len()).map(|i| vec![i]).collect();
        for first in split..candidates.len() {
            for second in first + 1..candidates.len() {
                combinations.push(vec![first, second]);
            }
        }
        if !yellow3.is_empty() {
            combinations.push(Vec::new());
        }
        let chosen = ctx.for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_grouped_combinations_prompt(
                candidates.iter().map(|(_, card)| card.clone()).collect(),
                vec![
                    PromptGroup::selection(&ROSEMON_PICK, (0..split).collect(), (0, 1)),
                    PromptGroup::selection(
                        &YELLOW3_PICK,
                        (split..candidates.len()).collect(),
                        (0, 2),
                    ),
                ],
                vec![CardZone::Hand; candidates.len()],
                combinations,
                &PLAY_GATE,
            ),
        )?;
        let ops = play_picked(p, &candidates, chosen);
        Ok(if ops.is_empty() {
            Outcome::Nothing
        } else {
            Outcome::Sequence(ops)
        })
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-042",
    name: "ババモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] You may play 1 [Rosemon] or up to 2 yellow level 3 Digimon cards from your hand without paying their memory costs.",
            "【消滅時】自分の手札から、「ロゼモン」1枚か黄のLv.3のデジモンカード2枚までをコストを支払わずに登場できる。",
            "【消滅時】從我方手牌中，1張「薔薇獸」或至多2張黃色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
            "【消灭时】可以从我方的手牌中，不支付费用登场1张“蔷薇兽”或最多2张Lv.3的黄色数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ROSEMON: CardDef = CardDef {
        number: "T-ROSE",
        name: "ロゼモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static YEL3: CardDef = CardDef {
        number: "T-YEL3",
        name: "Yellow3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A simple opponent effect that deletes Babamon (drives its [On Deletion]).
    fn delete_one(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killer",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_one(ctx),
        })],
        ..CardDef::EMPTY
    };
    // §4-22: a red Digimon so the controller may USE the red KILLER Option ("without a matching
    // colour in play, `use_option` silently no-ops"). It is p0's own card, never a delete target.
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion] yellow-Lv.3 branch: opt in, pick the mode (only yellow3 in hand → no mode ask
    // here because Rosemon branch is empty), play 2 yellow Lv.3 for free. Babamon is p1's; deleting
    // it makes p1 (its controller) the [On Deletion] actor.
    #[test]
    fn on_deletion_plays_two_yellow_lv3() {
        let reg = Registry::new(vec![&CARD, &YEL3, &KILLER, &RED]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn — p0 deletes
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["T-KILL".into()];
        g.players[0].battle.push(inst(1, &["T-RED"])); // §4-22 colour for the red KILLER Option
        // p1's Babamon (the deletion target) + p1 holds two yellow Lv.3 in hand for the play.
        g.players[1].battle.push(inst(10, &["BT6-042"]));
        g.players[1].hand = vec!["T-YEL3".into(), "T-YEL3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // p0 deletes Babamon
                }
                DecisionKind::ChooseGrouped { .. } | DecisionKind::ChooseMaterials { .. } => {
                    let answer = Answer::Indices(vec![0, 1]);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])), // play both
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )), // the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Both yellow Lv.3 entered p1's battle area (free, so no memory paid by p1).
        let yel3_in_play = c.players[1]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(String::as_str) == Some("T-YEL3"))
            .count();
        assert_eq!(yel3_in_play, 2, "played 2 yellow Lv.3 from hand for free");
        assert!(c.players[1].hand.is_empty(), "both left the hand");
    }

    // [On Deletion] Rosemon branch: with only a [Rosemon] in hand, opt in → play it for free.
    #[test]
    fn on_deletion_plays_rosemon() {
        let reg = Registry::new(vec![&CARD, &ROSEMON, &KILLER, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["T-KILL".into()];
        g.players[0].battle.push(inst(1, &["T-RED"])); // §4-22 colour for the red KILLER Option
        g.players[1].battle.push(inst(10, &["BT6-042"]));
        g.players[1].hand = vec!["T-ROSE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ROSE")),
            "Rosemon was played for free"
        );
    }
}
