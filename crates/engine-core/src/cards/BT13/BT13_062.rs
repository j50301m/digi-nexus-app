//! BT13-062 Chuumon（チューモン） — Black Digimon / Lv.3 / DP 1000 / play 3 / digivolve Black Lv.2 cost 0.
//! Traits: Beast · Form Rookie · Attribute Virus.
//! [Effect] [On Play] By trashing 1 card with [Sukamon] or [Etemon] in its name in your hand, return
//!   1 card with [Sukamon] in its name from your trash to the hand.
//! [Inherited] [On Deletion] If this Digimon had [Sukamon] or [Etemon] in its name, you may play 1
//!   [Chuumon] from your trash suspended without paying the cost.
//! [Security] (none)
//!
//! - `[On Play]` cost-then-benefit (§15-7-2): "by trashing 1 [Sukamon]/[Etemon] card in hand, return
//!   1 [Sukamon]-name card from trash." §15-7-4 makes the cost optional, so a labeled yes/no gate
//!   comes first and the box is skipped only when the cost card itself is missing; §15-7-5 keeps the
//!   return target out of that decision. The player picks WHICH cost card and WHICH return card. The trashed
//!   cost card is in the trash by the time the return picks, so it could be the same Sukamon-name card
//!   — the cost trash is step 1 of an `Outcome::then_sequence` and the return pick reads the trash it really
//!   left, so the options and the index `Op::MoveToHand` uses are the live ones rather
//!   than "the current trash plus the card I am about to trash".
//! - inherited `[On Deletion]`: if the CARRIER's top name had [Sukamon]/[Etemon], optionally play 1
//!   [Chuumon] from trash SUSPENDED for free (labeled yes/no gate then a mandatory labeled pick).

use crate::card_query::catalog::bt13_062 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt13_062::GROUP_RETURN_SUKAMON;

use crate::decision::prompt::catalog::bt13_062::COST_GATE;
use crate::decision::prompt::catalog::bt13_062::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_062::PLAY_PICK;
use crate::decision::prompt::catalog::bt13_062::RETURN_PICK;
use crate::decision::prompt::catalog::bt13_062::TRASH_COST_PICK;

fn sukamon_or_etemon_name(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d) || query::PRINTED_2.matches(&d)
}
fn sukamon_name(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

/// `[On Play]`: by trashing 1 [Sukamon]/[Etemon] card in hand, return 1 [Sukamon]-name card from
/// trash. Only the cost gates the offer (§15-7-4); the chosen cost card is trashed first, and the
/// return target may then be that very card (it's in the trash now).
const ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| sukamon_or_etemon_name(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        return_one_sukamon_from_trash(ctx, p)
    }),
});

/// "Then, return 1 card with [Sukamon] in its name from your trash to your hand" — over the live
/// trash, so both the options the player sees and the index `Op::MoveToHand` uses are the real ones.
fn return_one_sukamon_from_trash(ctx: &Ctx, p: Pid) -> RunResult {
    let trash = ctx.game.trash(p);
    let return_cands: Vec<usize> = trash
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(sukamon_name))
        .map(|(i, _)| i)
        .collect();
    if return_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(&ret_idx) = ctx
        .pick_grouped_prompt(
            trash.to_vec(),
            vec![PromptGroup {
                label: GroupLabel::Text(GROUP_RETURN_SUKAMON.clone()),
                eligible: return_cands,
                min: 1,
                max: 1,
            }],
            &RETURN_PICK,
        )?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![ret_idx],
    }]))
}

/// Inherited `[On Deletion]`: if the carrier's name had [Sukamon]/[Etemon], optionally play 1
/// [Chuumon] from trash suspended free.
fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    let had = ctx.acting_card_facts().is_some_and(|facts| {
        facts.matches_name(&query::PRINTED_1) || facts.matches_name(&query::PRINTED_2)
    });
    if !had {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((index, _)) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j))
            .cloned()
        else {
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
    number: "BT13-062",
    name: "チューモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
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
                "[On Play] By trashing 1 card with [Sukamon] or [Etemon] in its name in your hand, return 1 card with [Sukamon] in its name from your trash to the hand.",
                "【登場時】自分の手札から、名称に「スカモン」か「エテモン」を含むカード1枚を破棄することで、自分のトラッシュから、名称に「スカモン」を含むカード1枚を手札に戻す。",
                "【登場時】從我方手牌中，廢除1張名稱包含「大便獸」或「悟空獸」的卡片，並從我方廢卡區中，將1張名稱包含「大便獸」的卡片放回手牌。",
                "【登场时】可从我方的手牌中，丢弃1张名称中包含“大便兽”或“猿猴兽”的卡牌，并从我方的废弃区中，将1张名称中包含“大便兽”的卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If this Digimon had [Sukamon] or [Etemon] in its name, you may play 1 [Chuumon] from your trash suspended without paying the cost.",
                "【消滅時】このデジモンが名称に「スカモン」か「エテモン」を含んでいたなら、自分のトラッシュから、「チューモン」1枚をコストを支払わずにレスト状態で登場できる。",
                "【消滅時】若此數碼寶貝名稱包含「大便獸」或「悟空獸」，從我方廢卡區中，1隻「老鼠獸」不需耗費消耗值即可以休息狀態登場。",
                "【消灭时】若此数码宝贝的名称中包含“大便兽”或“猿猴兽”，则可以从我方的废弃区中，不支付费用以休息状态登场1张“吱吱兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SUKAMON: CardDef = CardDef {
        number: "T-SUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ETEMON: CardDef = CardDef {
        number: "T-ETE",
        name: "エテモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A carrier top whose name had [Sukamon] (for the inherited [On Deletion] gate).
    static SUKA_TOP: CardDef = CardDef {
        number: "T-KINGSUKA",
        name: "スカモン大王",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash an [Etemon] cost card from hand, return a [Sukamon] from trash to hand.
    #[test]
    fn on_play_trashes_etemon_returns_sukamon() {
        let reg = Registry::new(vec![&CARD, &SUKAMON, &ETEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT13-062".into(), "T-ETE".into()];
        g.players[0].trash = vec!["T-SUKA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let idx = groups
                        .first()
                        .and_then(|g| g.eligible.first().copied())
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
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
                .hand
                .iter()
                .any(|card| card.number() == &"T-SUKA".to_string()),
            "Sukamon returned to hand"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-ETE".to_string()),
            "Etemon trashed as cost"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-SUKA".to_string()),
            "Sukamon left the trash"
        );
    }

    // §15-7-5: an [Etemon] cost card with nothing [Sukamon]-named anywhere is the benefit being
    // empty — the cost's gate is still offered, the [Etemon] is really trashed, and no "processing
    // condition unmet" is reported.
    #[test]
    fn the_cost_gate_is_offered_with_no_sukamon_to_return() {
        let reg = Registry::new(vec![&CARD, &ETEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT13-062".into(), "T-ETE".into()];
        // Empty trash, and the cost card is an [Etemon] → nothing [Sukamon]-named can be returned.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&COST_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the cost gate was still offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-ETE".to_string()),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // §15-7-4: declining the gate pays nothing and returns nothing.
    #[test]
    fn declining_the_cost_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &SUKAMON, &ETEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT13-062".into(), "T-ETE".into()];
        g.players[0].trash = vec!["T-SUKA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ETE".to_string()),
            "the cost card stayed in hand"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-SUKA".to_string()),
            "the [Sukamon] stayed in the trash"
        );
    }

    // No cost card in hand → the [On Play] is a no-op.
    #[test]
    fn on_play_no_cost_card_is_noop() {
        let reg = Registry::new(vec![&CARD, &SUKAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT13-062".into()]; // no Sukamon/Etemon to trash
        g.players[0].trash = vec!["T-SUKA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-SUKA".to_string()),
            "untouched"
        );
    }

    // Inherited [On Deletion]: a deleted KingSukamon carrying Chuumon plays a [Chuumon] from trash
    // suspended for free.
    #[test]
    fn inherited_plays_chuumon_suspended_when_had_sukamon_name() {
        let reg = Registry::new(vec![&CARD, &SUKA_TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // iid 1: KingSukamon top over a buried Chuumon (inherited box live), name had "Sukamon".
        g.players[0]
            .battle
            .push(inst(1, &["BT13-062", "T-KINGSUKA"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].trash = vec!["BT13-062".into()]; // a Chuumon in trash to replay
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid != 2 && i.stack() == vec!["BT13-062".to_string()])
            .expect("a Chuumon was played from trash");
        assert!(played.suspended, "the [Chuumon] entered suspended");
    }
}
