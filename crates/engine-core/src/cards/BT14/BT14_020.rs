//! BT14-020 Gomamon（ゴマモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / digivolve Blue 0 from Lv.2
//! Traits: Sea Beast · Form Rookie · Attribute Vaccine
//! [Effect] [Start of Your Main Phase] Trash any 1 digivolution card of 1 of your opponent's
//!   Digimon. This Digimon can't be blocked for the turn.
//! [Inherited] [Opponent's Turn] When this Digimon would be deleted, you may play 1 [Gomamon] from
//!   its digivolution cards without paying the cost.
//! [Security] (none)
//! Q&A: Q2390 — the "can't be blocked" part activates even when the opponent has no digivolution
//!   card to trash. Q2391 — the inherited box "interrupts the deletion": the [Gomamon] is removed
//!   from the dying stack BEFORE [On Deletion] effects can fire (a `WouldBeDeletedSelf` self-trigger
//!   that runs its ops before the stack scatters).

use crate::card_query::catalog::bt14_020 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_020::PLAY_GATE;
use crate::decision::prompt::catalog::bt14_020::PLAY_PICK;
use crate::decision::prompt::catalog::bt14_020::TRASH_PICK;
use crate::decision::prompt::catalog::bt14_020::TRASH_WHICH;

fn start_of_main(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // "Trash any 1 digivolution card of 1 of your opponent's Digimon." Pick the target Digimon, then
    // pick WHICH of its digivolution cards (any 1). A target with no digivolution cards is still a
    // legal pick (a no-op trash) — but the "can't be blocked" rider always applies (Q2390).
    if let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_PICK)?
        && let Some(inst) = ctx.game.instance(&target)
    {
        let under: Vec<(usize, CardId)> = inst
            .under_cards_with_ids(ctx.registry)
            .map(|(pos, source_id, _d)| (pos, source_id.to_string()))
            .collect();
        if !under.is_empty()
            && let Some(stack_index) = ctx
                .choose_under_cards_where_prompt(&target, |_| true, 1, 1, &TRASH_WHICH)?
                .first()
                .cloned()
        {
            ops.push(Op::TrashDigivolutionAt {
                iid: target,
                stack_indices: vec![stack_index],
                count: None,
            });
        }
    }
    // "This Digimon can't be blocked for the turn."
    ops.push(Op::Restrict {
        iid: me,
        restriction: Restriction::Unblockable,
        duration: Duration::ThisTurn,
    });
    Ok(Outcome::Sequence(ops))
}

fn inherited_would_be_deleted(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn] only
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // [Gomamon] digivolution cards under this dying Digimon (strictly below the top).
    let mut idxs: Vec<usize> = Vec::new();

    for (pos, d) in inst.under_cards(ctx.registry) {
        if d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_GOMAMON.matches(&d) {
            idxs.push(pos);
        }
    }
    if idxs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = idxs
            .iter()
            .map(|&position| (me.clone(), position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-020",
    name: "ゴマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::SEA_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] Trash any 1 digivolution card of 1 of your opponent's Digimon. This Digimon can't be blocked for the turn.",
                "【自分のメインフェイズ開始時】相手のデジモン1体の進化元を選んで1枚破棄する。ターン終了まで、このデジモンはブロックされない。",
                "【我方主要階段開始時】選擇並廢除1張對方1隻數碼寶貝的進化元卡。在回合結束前，此數碼寶貝不會遭到格擋。",
                "【我方的主要阶段开始时】选择并丢弃对方1只数码宝贝的1张进化源。直到回合结束为止，此数码宝贝不会被阻挡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When this Digimon would be deleted, you may play 1 [Gomamon] from its digivolution cards without paying the cost.",
                "【相手のターン】このデジモンが消滅するとき、このデジモンの進化元から、「ゴマモン」1枚をコストを支払わずに登場できる。",
                "【對方回合】此數碼寶貝消滅時，從此數碼寶貝的進化元中，1張「哥瑪獸」不需耗費消耗值即可登場。",
                "【对方的回合】当此数码宝贝将要被消灭时，可以从此数码宝贝的进化源中，不支付费用登场1张“哥玛兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_would_be_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "イッカクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The deleter: a p1 [Main] effect that deletes iid 1 (drives the inherited would-be-deleted box).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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

    // [Start of Your Main Phase]: trash an opponent's chosen digivolution card + self unblockable.
    #[test]
    fn start_of_main_trashes_dv_card_and_grants_unblockable() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires Start-of-Main
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-020"]));
        g.players[1].battle.push(inst(20, &["T-UND", "T-OTOP"])); // bottom = Undermon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1].battle.iter().find(|i| i.iid == 20).unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-OTOP".to_string()],
            "the chosen dv-card was trashed"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable)),
            "Gomamon is unblockable for the turn"
        );
    }

    // Inherited [Opponent's Turn] would-be-deleted: play a [Gomamon] from under the dying Digimon.
    #[test]
    fn inherited_plays_gomamon_from_dv_cards_on_deletion() {
        let reg = Registry::new(vec![&CARD, &HOST, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        // p0 host (Ikkakumon) with a Gomamon digivolution card; iid 1 = the host (DELETER deletes it).
        g.players[0].battle.push(inst(1, &["BT14-020", "T-HOST"]));
        g.players[1].battle.push(inst(21, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 21 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host still left"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT14-020".to_string()]),
            "the [Gomamon] under-card was played to the battle area for free"
        );
    }
}
