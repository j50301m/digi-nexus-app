//! BT13-065 PlatinumSukamon（プラチナスカモン） — Digimon / Black / Lv.4 / DP 2000 / play 3 / digivolve Black 2 from Lv.3
//! Traits: Mutant · Form Champion · Attribute Virus
//! [Effect] [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top
//!   of 1 of your opponent's Digimon. Stop trashing when you would trash a level 3 card or the
//!   Digimon's last card.)
//! [Inherited] [All Turns] When this Digimon would be deleted, by deleting 1 other Digimon with
//!   [Sukamon] in its name, prevent that deletion.
//! [Security] (none)
//! Q&A: Q2307 the inherited prevent MAY delete an OPPONENT's [Sukamon] as the cost. Q2308 §15-14-1:
//!   each immediate-type "would" effect activates only once until the 1st activation resolves.
//!
//! References: §15-7, §16-12.

use crate::card_query::catalog::bt13_065 as query;
use crate::cards::prelude::*;

/// A Digimon card whose name contains [Sukamon] (alias-aware).
pub fn sukamon_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.matches_name(&query::NAME_CONTAINS_SUKAMON)
}

use crate::decision::prompt::catalog::bt13_065::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt13_065::PREVENT_COST_PICK;
use crate::decision::prompt::catalog::bt13_065::PREVENT_GATE;

fn on_deletion_dedigivolve(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 1,
    }]))
}

/// The shared inherited `[All Turns]` self-prevent (065 + 069): when this Digimon would be deleted,
/// by deleting 1 OTHER [Sukamon]-name Digimon (either side, Q2307), prevent that deletion.
pub static SUKAMON_WOULD_BE_DELETED_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBeDeleted { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // self-keyed
        }
        // §15-7-2: the cost is "delete 1 OTHER [Sukamon] Digimon" (excluding the leaver itself). Q2307:
        // an opponent's [Sukamon] is a valid cost target, so scan ALL field Digimon.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return vec![];
                };
                ctx.all_digimons(Filter::any_digimon())
                    .into_iter()
                    .filter(|i| {
                        *i != me
                            && top_card_def(ctx.game, ctx.registry, i)
                                .is_some_and(|d| sukamon_digimon(&d))
                    })
                    .collect()
            },
            read: None,
            prompt: &PREVENT_COST_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT13-065",
    name: "プラチナスカモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[
        EffectText {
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
                "[On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of 1 of your opponent's Digimon. Stop trashing when you would trash a level 3 card or the Digimon's last card.)",
                "【消滅時】相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）。",
                "【消滅時】將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
                "【消灭时】将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would be deleted, by deleting 1 other Digimon with [Sukamon] in its name, prevent that deletion.",
                "【お互いのターン】このデジモンが消滅するとき、名称に「スカモン」を含む他のデジモン1体を消滅させることで、消滅しない。",
                "【雙方回合】此數碼寶貝將消滅時，消滅1隻其他名稱包含「大便獸」的數碼寶貝，即不會消滅。",
                "【双方的回合】当此数码宝贝将要被消灭时，可消灭另1只名称中包含“大便兽”的数码宝贝，并使此数码宝贝不会被消灭。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_dedigivolve(ctx),
            },
        ),
        // [Inherited] [All Turns] self-prevent (§15-14-1 OPT so a single Sukamon can't re-prevent
        // within one resolution, Q2308).
        Effect::staged(
            When::WouldBeDeleted,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &SUKAMON_WOULD_BE_DELETED_PREVENT_STAGES,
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
        name: "Opptopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "Oppundermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SUKAMON: CardDef = CardDef {
        number: "T-SUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: ＜De-Digivolve 1＞ trashes the chosen opponent Digimon's top digivolution card.
    #[test]
    fn on_deletion_dedigivolves_opp() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-065"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[1].battle.push(inst(10, &["T-OUND", "T-OTOP"])); // a 2-card stack
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .cloned()
            .unwrap();
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OUND"),
            "top dv-card trashed"
        );
    }

    // Inherited [All Turns]: when the carrier (Platinum buried) would be deleted by an effect, by
    // deleting another [Sukamon] Digimon, the deletion is prevented.
    #[test]
    fn inherited_prevents_deletion_by_deleting_another_sukamon() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &SUKAMON, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // p0's Digimon with PlatinumSukamon buried (inherited box live), targeted by an effect delete.
        g.players[0].battle.push(inst(1, &["BT13-065", "T-CAR"]));
        g.players[0].battle.push(inst(2, &["T-SUKA"])); // another [Sukamon] = the prevent cost
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // the effect targets a Digimon to delete — choose the protected carrier (iid 1).
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && !options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the prevent
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // delete the other Sukamon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier survived (prevented)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other [Sukamon] was deleted (cost)"
        );
    }

    // §15-7-2 (Q5599): the other [Sukamon] can't be deleted by effects, so the prevention's
    // cost goes unpaid and the carrier is deleted anyway.
    #[test]
    fn an_undeletable_sukamon_lets_the_carrier_be_deleted() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &SUKAMON, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-065", "T-CAR"]));
        let mut sac = inst(2, &["T-SUKA"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && !options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 20, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the immune [Sukamon] survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — the carrier was deleted"
        );
    }
}
