//! BT13-086 Gizmon: XT（ギズモン：XT） — Digimon / Purple / Lv.5 / DP 9000 / play 9 / Ultimate / Unknown
//! Traits: (none)
//! [Effect]
//!   When you would play this card, by deleting 1 of your level 4 Digimon, reduce the play cost by 6.
//!   ＜Blocker＞
//!   [On Play] Play 1 [Akihiro Kurata] from your trash without paying the cost.
//!   [All Turns] This Digimon can't digivolve.
//!   [On Deletion] You may play 1 [ProtoGizmon] from your trash without paying the cost.
//! [Inherited] (none)
//! [Security] (none)

use crate::card_query::catalog::bt13_086 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_086::PLAY_COST_GATE;
use crate::decision::prompt::catalog::bt13_086::PLAY_COST_PICK;
use crate::decision::prompt::catalog::bt13_086::PLAY_KURATA;
use crate::decision::prompt::catalog::bt13_086::RECUR_GATE;
use crate::decision::prompt::catalog::bt13_086::RECUR_PICK;

static WOULD_BE_PLAYED_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLAY_COST_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon().min_level(4).max_level(4)),
        read: None,
        prompt: &PLAY_COST_PICK,
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(6)),
});

// [On Play] (mandatory): play 1 [Akihiro Kurata] from your trash for free (skip if none).
fn on_play_kurata(ctx: &Ctx) -> RunResult {
    let filter = CardFilter::any().matches_name(&query::NAME_EXACT_1);
    let picks = ctx.for_play(
        ctx.controller,
        CardZone::Trash,
        ctx.pick_zone_cards_prompt(ctx.controller, CardZone::Trash, filter, 1, 1, &PLAY_KURATA),
    )?;
    let Some(&idx) = picks.first() else {
        return Ok(Outcome::Nothing); // no Kurata in trash → nothing happens
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: ctx.controller,
        zone: Zone::Trash,
        index: idx,
        payment: Payment::WithoutPaying,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

// [On Deletion]: you may play 1 [ProtoGizmon] from your trash for free.
fn on_deletion_recur(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let has = ctx.game.trash(p).iter().any(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| query::NAME_EXACT_2.matches(&d))
    });
    if !has {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RECUR_GATE, |ctx| {
        let filter = CardFilter::any().matches_name(&query::NAME_EXACT_2);
        let picks = ctx.for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_zone_cards_prompt(p, CardZone::Trash, filter, 1, 1, &RECUR_PICK),
        )?;
        let Some(&idx) = picks.first() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Trash,
            index: idx,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-086",
    name: "ギズモン：XT",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    colors: &[Color::Purple],
    attribute: Attribute::Unknown,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(9),
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [ProtoGizmon] from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、「プロトギズモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張「原型基茲獸」不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张“原型基兹兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Play 1 [Akihiro Kurata] from your trash without paying the cost.",
                "【登場時】自分のトラッシュから、「倉田明宏」1枚をコストを支払わずに登場させる。",
                "【登場時】從我方廢卡區中，1張「倉田明宏」不需耗費消耗值即可登場。",
                "【登场时】从我方的废弃区中，不支付费用登场1张“仓田明宏”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When you would play this card, by deleting 1 of your level 4 Digimon, reduce the play cost by 6.",
                "このカードが登場するとき、Lv.4の自分のデジモン1体を消滅させることで、支払う登場コスト-6。",
                "這張卡片登場時，消滅我方1隻Lv.4的數碼寶貝，耗費登場消耗值-6。",
                "当此卡牌将要登场时，可消灭我方1只Lv.4的数码宝贝，并使需支付的登场费用-6。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_BE_PLAYED_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_kurata(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_recur(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::RecipientConditional {
            condition: |_| true,
            grants: &[NonKeywordModifier::Restrict(Restriction::Digivolve)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lvfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static KURATA: CardDef = CardDef {
        number: "T-KURATA",
        name: "倉田明宏",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PROTO: CardDef = CardDef {
        number: "T-PROTO",
        name: "プロトギズモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // WouldBePlayed: delete a Lv.4 → cost 9 − 6 = 3. [On Play] plays Kurata from trash.
    #[test]
    fn play_deletes_lv4_for_discount_then_plays_kurata() {
        let reg = Registry::new(vec![&CARD, &LV4, &KURATA]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-LV4"]));
        g.players[0].hand = vec!["BT13-086".into()];
        g.players[0].trash = vec!["T-KURATA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Lv.4 was deleted"
        );
        assert_eq!(crate::memory_from(c, 0), 7, "10 − (9 − 6) = 7");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-KURATA")),
            "Kurata played from trash for free"
        );
    }

    // [On Deletion]: play [ProtoGizmon] from trash for free.
    #[test]
    fn on_deletion_plays_protogizmon() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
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
        let reg = Registry::new(vec![&CARD, &PROTO, &DEL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-086"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].trash = vec!["T-PROTO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PROTO")),
            "ProtoGizmon played from trash"
        );
    }
}
