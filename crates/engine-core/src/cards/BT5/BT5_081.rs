//! BT5-081 ChaosGallantmon（カオスデュークモン） — Purple Digimon, Lv.6, DP 12000, play cost 12, Mega, [Dark Knight],
//! Virus.
//! Digivolve: Purple Lv.5: Cost 4.
//! Effect: [When Digivolving] You may delete 1 of your other Digimon to delete 1 of your opponent's
//!         level 5 or lower Digimon.
//!         [Your Turn][Once Per Turn] When one of your other Digimon is deleted, you may play 1
//!         level 3 purple Digimon card from your trash without paying its memory cost. Any [On Play]
//!         effects on Digimon played with this effect don't activate.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-7, §15-7-2, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_081::DELETE_OPP_PICK;
use crate::decision::prompt::catalog::bt5_081::DELETE_OWN_GATE;
use crate::decision::prompt::catalog::bt5_081::DELETE_OWN_PICK;
use crate::decision::prompt::catalog::bt5_081::PLAY_GATE;
use crate::decision::prompt::catalog::bt5_081::PLAY_PICK;

// [When Digivolving] "by deleting 1 of your other Digimon" → delete 1 opponent ≤Lv.5 Digimon.
const WHEN_DIGIVOLVING_DELETE_PAIR_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DELETE_OWN_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            let own_cands = ctx.all_digimons(Filter::your_digimon().exclude(Some(me)));
            // §15-7-5: the "by deleting" cost is offered whenever it is payable (you have another Digimon)
            // — an opponent board with nothing at Lv.5 or lower just leaves the delete half with nothing.
            if own_cands.is_empty() {
                return Vec::new();
            }
            own_cands
        },
        prompt: &DELETE_OWN_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(
            match ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(5),
                false,
                &DELETE_OPP_PICK,
            )? {
                Some(opp) => Outcome::Sequence(vec![Op::Delete { iid: opp }]),
                None => Outcome::Nothing,
            },
        )
    }),
});

// [Your Turn][Once Per Turn] when one of your OTHER Digimon is deleted: the BT5-078 lv3-purple play
// clause (whole-card ownership ⇒ a private copy here).
fn play_lv3_purple_from_trash_no_onplay(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_level().equal_to(3)
                    && d.printed_colors().contains(&Color::Purple)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.get(j).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: false,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn other_friendly_digimon_deleted(ctx: &Ctx) -> bool {
    ctx.game.turn() == ctx.controller
        && ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && ctx.self_iid.clone() != Some(m.iid.clone())
                && m.facts.as_ref().is_some_and(|f| f.is_digimon)
        })
}

fn on_any_deletion_play(ctx: &ActivationCtx) -> RunResult {
    if !other_friendly_digimon_deleted(ctx) {
        return Ok(Outcome::Nothing);
    }
    play_lv3_purple_from_trash_no_onplay(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "BT5-081",
    name: "カオスデュークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DARK_KNIGHT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may delete 1 of your other Digimon to delete 1 of your opponent's level 5 or lower Digimon.",
                "【進化時】他の自分のデジモン1体を消滅させることで、Lv.5以下の相手のデジモン1体を消滅させる。",
                "【進化時】消滅我方1隻其他的數碼寶貝，並消滅對方1隻Lv.5以下的數碼寶貝。",
                "【进化时】可消灭我方的另1只数码宝贝，并消灭对方1只等级不高于Lv.5的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your other Digimon is deleted, you may play 1 level 3 purple Digimon card from your trash without paying its memory cost. Any [On Play] effects on Digimon played with this effect don't activate.",
                "【自分のターン】［ターンに1回］他の自分のデジモンが消滅したとき、自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
                "【我方回合】［每回合1次］我方其他的數碼寶貝消滅時，從我方廢卡區中，使1張紫色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝被消灭时，可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_DELETE_PAIR_STAGES,
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_any_deletion_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FRIEND: CardDef = CardDef {
        number: "T-FRND",
        name: "Friendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV3_PURPLE: CardDef = CardDef {
        number: "T-L3P",
        name: "Lv3purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 3,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: delete a friendly to delete an opponent ≤Lv.5 Digimon. The deleted
    // friendly then triggers effect[1] (play a lv3 purple from trash, [On Play] suppressed).
    #[test]
    fn when_digivolving_deletes_pair_and_triggers_play() {
        let reg = Registry::new(vec![&CARD, &SRC, &FRIEND, &OPP5, &LV3_PURPLE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-SRC"])); // the digivolve source (→ ChaosGallantmon)
        g.players[0].battle.push(stack_of(2, &["T-FRND"])); // the friendly sacrifice
        g.players[0].hand = vec!["BT5-081".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[0].trash = vec!["T-L3P".into()]; // a lv3 purple to recur
        g.players[1].battle.push(stack_of(10, &["T-O5"])); // an opponent ≤Lv.5 Digimon
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision").clone();
            let prompt_is_play = d
                .prompt
                .label
                .as_ref()
                .map(|l| l.en.contains("level 3 purple"))
                .unwrap_or(false);
            // Disambiguate the two delete picks by their OPTIONS (the in-flight draft, not the
            // stale `committed()` — deletions don't commit until the action completes): the cost
            // pick offers the own friendly (iid 2), the second pick offers the opponent ≤Lv.5 (10).
            r = match d.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // both gates: opt in
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // delete the friendly first…
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // …then the opponent Digimon
                }
                DecisionKind::ChooseCards { .. } if prompt_is_play => {
                    e.answer_choice(Answer::Indices(vec![0])) // the lv3 purple in trash
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent ≤Lv.5 Digimon deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-L3P")),
            "the reactive box played a lv3 purple from trash"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 4,
            "paid digivolve 4; recur free + [On Play] suppressed"
        );
    }

    // §15-7-5 (ruling 99): the sacrifice is offered when the opponent fields nothing at Lv.5 or
    // lower — the delete half then finds nothing. The own Digimon really dies and no §15-7-2 line
    // is emitted.
    #[test]
    fn the_sacrifice_gate_is_offered_with_no_eligible_opponent() {
        static OPP6: CardDef = CardDef {
            number: "T-O6",
            name: "Oppsixmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        // A Lv.4 sacrifice, so the card it puts in the trash is not a lv3-purple recur candidate
        // for the reactive box — this test is about the [When Digivolving] gate only.
        static FRIEND4: CardDef = CardDef {
            number: "T-FR4",
            name: "Friend4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC, &FRIEND4, &OPP6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-SRC"]));
        g.players[0].battle.push(stack_of(2, &["T-FR4"])); // the payable sacrifice
        g.players[0].hand = vec!["BT5-081".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        // Trash empty so the reactive box has nothing to offer either.
        g.players[1].battle.push(stack_of(10, &["T-O6"])); // Lv.6 — never a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut steps = 0;
        while r == StepResult::AwaitDecision && steps < 20 {
            steps += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                saw_gate = true;
            }
            r = match d.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, &vec![2], "only the cost pick is ever raised");
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the payable sacrifice was offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the cost really was paid"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 opponent survives"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the sacrifice evades ⇒ the "by deleting" cost was not executed ⇒ the
    // opponent's Digimon is NOT deleted (and effect[1] never sees a deletion either).
    #[test]
    fn evaded_sacrifice_withholds_the_opponent_deletion() {
        let reg = Registry::new(vec![&CARD, &SRC, &EVADER, &OPP5, &LV3_PURPLE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-SRC"]));
        g.players[0].battle.push(stack_of(2, &["T-EVA"])); // the sacrifice can evade
        g.players[0].hand = vec!["BT5-081".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[0].trash = vec!["T-L3P".into()];
        g.players[1].battle.push(stack_of(10, &["T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut steps = 0;
        while r == StepResult::AwaitDecision && steps < 40 {
            steps += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match &kind {
                // The activation gate then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    panic!("the benefit's target must not be asked when the cost went unpaid")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(steps < 40, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "§15-7-2: the cost was not executed ⇒ the opponent's Digimon is not deleted"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-L3P")),
            "nothing of yours was deleted ⇒ the reactive box did not fire"
        );
    }
}
