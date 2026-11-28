//! BT5-079 BlackWarGrowlmon（ブラックメガログラウモン） — Purple Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Cyborg],
//! Virus.
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: [Main] ＜Digi-Burst 3＞ (Trash 3 of this Digimon's Digivolution cards to activate the
//!         effect below.)
//!         ・You may play 1 level 3 purple Digimon card from your trash without paying its memory
//!         cost. Any [On Play] effects on Digimon played with this effect don't activate.
//! Inherited: [When Attacking][Once Per Turn] You may delete 1 of your other Digimon to unsuspend
//!            this Digimon.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_079::MAIN_GATE;
use crate::decision::prompt::catalog::bt5_079::PLAY_PICK;
use crate::decision::prompt::catalog::bt5_079::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt5_079::UNSUSPEND_PICK;

// [Main] benefit (the same clause as BT5-078; whole-card ownership ⇒ a private copy here).
fn play_lv3_purple_from_trash_no_onplay(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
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
        return Ok(Vec::new());
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&j) = ctx
        .for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
        )?
        .first()
    else {
        return Ok(Vec::new());
    };
    let Some((index, _)) = cands.get(j).cloned() else {
        return Ok(Vec::new());
    };
    Ok(vec![Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player: p,
        zone: Zone::Trash,
        index,
        trigger_on_play: false, // "Any [On Play] effects … don't activate"
        then_grant: None,
        enters_suspended: false,
    }])
}

const MAIN_BURST_PLAY: CostClause = CostClause {
    clause: CostClauseId::DigiBurst,
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::DigiBurst {
        count: 3,
        may_decline: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(play_lv3_purple_from_trash_no_onplay(
            ctx,
        )?))
    }),
};

const INHERITED_DELETE_TO_UNSUSPEND_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&UNSUSPEND_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(host) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            let cands = ctx.all_digimons(Filter::your_digimon().exclude(Some(host)));
            if cands.is_empty() {
                return Vec::new();
            }
            cands
        },
        prompt: &UNSUSPEND_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(host) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: host }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT5-079",
    name: "ブラックメガログラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::DigiBurst(3)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] You may delete 1 of your other Digimon to unsuspend this Digimon.",
                "【アタック時】［ターンに1回］他の自分のデジモン1体を消滅させることで、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］消滅我方1隻其他的數碼寶貝，此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]可消灭我方的另1只数码宝贝，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Digi-Burst 3＞ (Trash 3 of this Digimon's Digivolution cards to activate the effect below.)・You may play 1 level 3 purple Digimon card from your trash without paying its memory cost. Any [On Play] effects on Digimon played with this effect don't activate.",
                "【メイン】≪デジバースト3≫（このデジモンの進化元を、選んで3枚破棄することで、以下の効果を発揮する）・自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
                "【主要】《數碼爆裂3》（選擇並廢除3張此數碼寶貝的進化元卡，發揮以下的效果）・從我方廢卡區中，使1張紫色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
                "【主要】≪数码爆裂3≫（可选择并丢弃此数码宝贝的3张进化源，并发动以下效果）\n・可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid
                        .clone()
                        .clone()
                        .is_some_and(|me| trashable_digivolution_card_count(ctx, me) >= 3)
                })),
                stages: &EffectStage::By(MAIN_BURST_PLAY),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_DELETE_TO_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.6 top (no Rush) that sits over BlackWarGrowlmon for the inherited attack test.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // Another friendly Digimon (the sacrifice).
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

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main] ＜Digi-Burst 3＞: trash 3 digivolution cards, play a lv3 purple from trash for free,
    // its [On Play] suppressed (no +3 memory).
    #[test]
    fn main_burst_plays_lv3_purple_without_on_play() {
        let reg = Registry::new(vec![&CARD, &LV3_PURPLE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        // BlackWarGrowlmon over 3 digivolution cards ⇒ ＜Digi-Burst 3＞ payable.
        g.players[0].battle.push(stack_of(
            1,
            &["T-FILL", "T-FILL", "T-FILL", "BT5-079"],
            false,
        ));
        g.players[0].trash = vec!["T-L3P".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..usize::from(min.max(1))).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "3 digivolution cards trashed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-L3P")),
            "lv3 purple played from trash"
        );
        assert_eq!(crate::memory_from(c, 0), mem_before, "[On Play] suppressed");
    }

    // Inherited [When Attacking]: delete another friendly Digimon to unsuspend the attacker.
    #[test]
    fn inherited_attack_deletes_other_to_unsuspend() {
        let reg = Registry::new(vec![&CARD, &TOP, &FRIEND, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Attacker: a Lv.6 top over BlackWarGrowlmon (inherited box live).
        g.players[0]
            .battle
            .push(stack_of(1, &["BT5-079", "T-TOP"], false));
        g.players[0].battle.push(stack_of(2, &["T-FRND"], false)); // the sacrifice
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into "by deleting"
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // delete the friend
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2)); // friend deleted as cost
        let attacker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(
            !attacker.suspended,
            "the attacker was unsuspended (attacking suspends it first)"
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

    // §15-7-2: the sacrifice evades ⇒ the "by deleting" cost was not executed ⇒ this
    // Digimon is NOT unsuspended (it stays suspended from having attacked).
    #[test]
    fn evaded_sacrifice_withholds_the_unsuspend() {
        let reg = Registry::new(vec![&CARD, &TOP, &EVADER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT5-079", "T-TOP"], false));
        g.players[0].battle.push(stack_of(2, &["T-EVA"], false));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
            r = match kind {
                // Both the activation gate and the ＜Evade＞ offer are yes/no ⇒ opt in, then evade.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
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
        let attacker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(
            attacker.suspended,
            "§15-7-2: the cost was not executed ⇒ no unsuspend"
        );
    }

    // Q3663 / Q1567: the cost runs first, so a lv3 purple the ＜Digi-Burst＞ itself just trashed
    // is a candidate for the play.
    #[test]
    fn a_just_trashed_digivolution_card_is_a_candidate() {
        let reg = Registry::new(vec![&CARD, &LV3_PURPLE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(
            1,
            &["T-FILL", "T-FILL", "T-FILL", "BT5-079"],
            false,
        ));
        g.players[0].trash = vec![]; // the ONLY candidates are the three the cost trashes
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..usize::from(min.max(1))).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FILL")),
            "a card the cost trashed came back"
        );
        assert_eq!(c.players[0].trash.len(), 2, "the other two stayed trashed");
    }

    // §15-7-4: declining the gate trashes no digivolution card and plays nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &LV3_PURPLE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(
            1,
            &["T-FILL", "T-FILL", "T-FILL", "BT5-079"],
            false,
        ));
        g.players[0].trash = vec!["T-L3P".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(4),
            "all 3 digivolution cards are still under this Digimon"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-L3P".to_string()],
            "the trash is untouched — nothing was burst, nothing was played"
        );
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "the ＜Digi-Burst 3＞ [Main] is still offered"
        );
    }
}
