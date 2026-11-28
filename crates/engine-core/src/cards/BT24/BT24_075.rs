//! BT24-075 SkullBaluchimon（スカルバルキモン） — Digimon / Purple / Lv.5 / DP 7000 / play 6 / Ultimate / Data /
//!   [Undead]/[X Antibody]/[Titan]/[TS].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Demon]/[TS] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] By trashing 1 card in your hand, delete 1 each of your
//!     opponent's level 3 and level 4 Digimon.
//! [Inherited] [Your Turn] While this Digimon is [Titamon] or has the [Titan] trait, it gains
//!   ＜Security A. +1＞.
//! [Security] (none)
//! Q&A: none published for this card.

use crate::card_query::catalog::bt24_075 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_075::COST_GATE;
use crate::decision::prompt::catalog::bt24_075::COST_PICK;
use crate::decision::prompt::catalog::bt24_075::DELETE_LV3_PICK;
use crate::decision::prompt::catalog::bt24_075::DELETE_LV4_PICK;

/// `[On Play]`/`[When Digivolving]`: by trashing 1 hand card → delete 1 opponent Lv.3 AND 1 Lv.4.
/// "level 3 and level 4 opponent Digimon" — the two delete brackets.
fn opponent_at_level(ctx: &Ctx, level: u8) -> Vec<Iid> {
    ctx.all_digimons(Filter::opponent_digimon().min_level(level).max_level(level))
}

const ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            // §15-7-2 / §15-8-3-7: both brackets are read on the post-cost board.
            let lv3 = opponent_at_level(ctx, 3);
            let lv4 = opponent_at_level(ctx, 4);
            // "delete 1 each" — one mandatory pick per bracket that exists (do-what-you-can).
            if !lv3.is_empty()
                && let Some(t) = ctx
                    .pick_from_iids_prompt(lv3, 1, 1, &DELETE_LV3_PICK)?
                    .first()
                    .cloned()
            {
                ops.push(Op::Delete { iid: t });
            }
            if !lv4.is_empty()
                && let Some(t) = ctx
                    .pick_from_iids_prompt(lv4, 1, 1, &DELETE_LV4_PICK)?
                    .first()
                    .cloned()
            {
                ops.push(Op::Delete { iid: t });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// Inherited `[Your Turn]`: while this Digimon is [Titamon] or has [Titan], ＜Security A. +1＞.
fn inherited_titan_sec_attack_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        d.matches_name(&query::PRINTED_1)
            || crate::card_query::catalog::bt24_075::TRAIT_EXACT_1.matches(&d)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT24-075",
    name: "スカルバルキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["鬼人型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    // The dump spells "X Antibody" — engine canonical is the HYPHENATED trait.
    traits: &[
        crate::TypeTrait::UNDEAD,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] By trashing 1 card in your hand, delete 1 each of your opponent's level 3 and level 4 Digimon.",
            "【登場時】【進化時】自分の手札1枚を破棄することで、Lv.3とLv.4の相手のデジモン1体ずつを消滅させる。",
            "【登場時】【進化時】廢除我方手牌1張，並消滅對方Lv.3和Lv.4的數碼寶貝各1隻。",
            "【登场时】【进化时】可丢弃我方的1张手牌，并消灭对方的1只Lv.3数码宝贝和1只Lv.4数码宝贝。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_titan_sec_attack_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Purple Lv.4 digivolve target for the printed line (cost 3).
    static HOST4: CardDef = CardDef {
        number: "T-HOST4",
        name: "Host4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TITAN_TOP: CardDef = CardDef {
        number: "T-TTOP",
        name: "TitanTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::TITAN],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The [X Antibody] trait is written hyphenated — the canonical consumer spelling.
    #[test]
    fn x_antibody_trait_is_hyphenated() {
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "hyphenated canonical spelling"
        );
        assert!(
            !CARD
                .traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X-Antibody")
                && !CARD
                    .traits
                    .iter()
                    .copied()
                    .map(crate::TypeTrait::as_str)
                    .collect::<Vec<_>>()
                    .contains(&"X Antibody"),
            "never an English spelling"
        );
        assert_eq!(CARD.digivolve.len(), 3);
    }

    // [On Play] cost paid: one Lv.3 AND one Lv.4 opponent Digimon are deleted (the Lv.5 never
    // targeted).
    #[test]
    fn on_play_cost_deletes_one_each_lv3_and_lv4() {
        let reg = Registry::new(vec![&CARD, &OPP3, &OPP4, &OPP5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 7;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT24-075".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3"]));
        g.players[1].battle.push(inst(11, &["T-OPP4"]));
        g.players[1].battle.push(inst(12, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.4 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "Lv.5 untouched"
        );
        assert_eq!(c.players[0].trash.len(), 1, "the hand cost was paid");
    }

    // Only a Lv.4 exists: the cost is still offered; the Lv.4 is deleted (do-what-you-can).
    #[test]
    fn on_play_only_lv4_bracket_still_resolves() {
        let reg = Registry::new(vec![&CARD, &OPP4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 7;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT24-075".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(11, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.4 was deleted"
        );
    }

    // §15-7-4/-5: neither bracket exists (only a Lv.5 opponent) → the gate is still offered;
    // answering yes really trashes the hand card and both delete clauses are skipped.
    #[test]
    fn the_cost_gate_is_offered_with_no_lv3_or_lv4() {
        let reg = Registry::new(vec![&CARD, &OPP5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 7;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT24-075".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(12, &["T-OPP5"]));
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(
            saw_gate,
            "the gate was offered with neither bracket present"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-FILL".to_string()],
            "the cost was really paid — the hand card was trashed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the Lv.5 was never a target"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Inherited [Your Turn]: buried SkullBaluchimon grants ＜Security A. +1＞ under a [Titan] top.
    #[test]
    fn inherited_sec_attack_under_titan_top() {
        let reg = Registry::new(vec![&CARD, &TITAN_TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-075", "T-TTOP"]));
        g.players[0].battle.push(inst(2, &["BT24-075", "T-FILL"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "a non-[Titan], non-[Titamon] top gets nothing"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into SkullBaluchimon pays the hand cost and deletes one Lv.3 and one Lv.4 opponent.
    #[test]
    fn when_digivolving_cost_deletes_one_each_lv3_and_lv4() {
        let reg = Registry::new(vec![&CARD, &HOST4, &OPP3, &OPP4, &OPP5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 7;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-HOST4"]));
        g.players[0].hand = vec!["BT24-075".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3"]));
        g.players[1].battle.push(inst(11, &["T-OPP4"]));
        g.players[1].battle.push(inst(12, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.4 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "Lv.5 untouched"
        );
    }
}
