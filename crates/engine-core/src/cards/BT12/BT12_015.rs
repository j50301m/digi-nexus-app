//! BT12-015 Aldamon（アルダモン） — Red Digimon, Lv.5, DP 8000, play cost 8, Hybrid, [Wizard], Variable.
//! Digivolve: Red Lv.4: Cost 3.
//! [Effect] [Hand][Main] By placing 1 [Agunimon] and 1 [BurningGreymon] from your trash under 1 of
//!          your [Takuya Kanbara]s in any order, digivolve it into this card as if that card is a
//!          level 4 red Digimon for the digivolution cost.
//!          [On Deletion] Return 1 [Takuya Kanbara] from your trash to your hand.
//! [Inherited] (none)
//! [Security] (none)

use crate::card_query::catalog::bt12_015 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_015::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::bt12_015::HOST_PICK;

fn is_takuya(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.matches_name(&query::PRINTED_1)
}

/// The controller's [Takuya Kanbara] Tamers in play.
fn takuya_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| is_takuya(&d)))
        .map(|i| i.iid())
        .collect()
}

/// The first trash index whose card is named exactly `name` (a Digimon), or `None`.
fn trash_idx_named(ctx: &Ctx, name: &crate::NameRef) -> Option<usize> {
    ctx.game.trash(ctx.controller).iter().position(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| d.printed_card_type() == CardType::Digimon && name.matches(&d))
    })
}

/// 「そのテイマーを赤のLv.4のデジモンとして扱い」 — the reading the line check uses, and the one
/// the op declares.
fn treated_as_red_lv4() -> RequirementMode {
    crate::effect_evolution::catalog::bt12_015::SOURCE_TREATED_AS.mode()
}

/// Read as that red Lv.4 Digimon, may `host` digivolve into the copy of this card sitting at
/// `hand_index`? The engine's own enumeration; the destination is fixed, so the slot is the filter.
fn host_can_digivolve(ctx: &Ctx, host: Iid, hand_index: usize) -> bool {
    ctx.effect_digivolve_candidates(
        &host,
        CardZone::Hand,
        &treated_as_red_lv4(),
        LineScope::PrintedRequirements,
        None,
        &|_| true,
    )
    .contains(&hand_index)
}

/// §15-8-4-4-1: an Agunimon + a BurningGreymon are in trash AND a [Takuya Kanbara] that may
/// actually digivolve into this card is in play — otherwise the whole box cannot be performed.
fn can_activate(ctx: &Ctx) -> bool {
    let Some(hand_index) = ctx.activating_hand_idx() else {
        return false;
    };
    trash_idx_named(
        ctx,
        &crate::card_query::catalog::bt12_015::NAME_EXACT_AGUNIMON,
    )
    .is_some()
        && trash_idx_named(
            ctx,
            &crate::card_query::catalog::bt12_015::NAME_EXACT_BURNINGGREYMON,
        )
        .is_some()
        && takuya_hosts(ctx)
            .into_iter()
            .any(|h| host_can_digivolve(ctx, h, hand_index))
}

static HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.activating_hand_idx().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HAND_MAIN_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
            first: CostTrashCard {
                accept: |d| query::NAME_EXACT_AGUNIMON.matches(&d),
                prompt: &CARD_PLACEMENT_PICK,
                auto_single: false,
            },
            second: CostTrashCard {
                accept: |d| query::NAME_EXACT_BURNINGGREYMON.matches(&d),
                prompt: &CARD_PLACEMENT_PICK,
                auto_single: false,
            },
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.activating_hand_idx().map_or_else(Vec::new, |index| {
                        takuya_hosts(ctx)
                            .into_iter()
                            .filter(|host| host_can_digivolve(ctx, host.clone(), index))
                            .collect()
                    })
                },
                prompt: &HOST_PICK,
                auto_single: true,
            },
            host_first: false,
            include_self: false,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
                return Ok(Outcome::Nothing);
            };
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            {
                Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target: host,
                    hand_index,
                    payment: Payment::PrintedCost { discount: 0 },
                    // For this digivolution's line check only; the Tamer on the field is not changed.
                    requirements: treated_as_red_lv4(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }]))
            }
        }),
    }),
};

fn on_deletion_return_takuya(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let takuya_in_trash: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|card| (is_takuya)(&card)))
        .map(|(i, _)| i)
        .collect();
    if takuya_in_trash.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "Return 1 [Takuya Kanbara]" — mandatory single pick (no "you may").
    let idx = if takuya_in_trash.len() == 1 {
        takuya_in_trash[0]
    } else {
        let Some(&choice) = ctx
            .pick_cards_prompt(p, CardZone::Trash, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        choice
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

use crate::decision::prompt::catalog::bt12_015::RETURN_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT12-015",
    name: "アルダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    // §2 "Variable" (Frontier Hybrid) has no engine Attribute enum → Unknown, like every spirit card.
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand][Main]",
                "［手札］【メイン】",
                "［手牌］【主要】",
                "[手牌]【主要】",
            )),
            text: PromptText::new(
                "[Hand][Main] By placing 1 [Agunimon] and 1 [BurningGreymon] from your trash under 1 of your [Takuya Kanbara]s in any order, digivolve it into this card as if that card is a level 4 red Digimon for the digivolution cost.",
                "［手札］【メイン】自分のトラッシュから、「アグニモン」と「ヴリトラモン」1枚ずつを好きな順番で自分の「神原拓也」1体の下に置くことで、そのテイマーを赤のLv.4のデジモンとして扱いこのカードに進化コストを支払って進化する。",
                "［手牌］【主要】從我方廢卡區中，將「火神獸」和「炎龍獸」各1張依任意順序放置在我方1隻「神原拓也」下面，可使該馴獸師作為紅色Lv.4數碼寶貝耗費進化消耗值進化成這張卡片。",
                "[手牌]【主要】可从我方的废弃区中，将1张“火神兽”和1张“炎龙兽”自选顺序置于我方场上1张“神原拓也”的下方，并将该驯兽师视为Lv.4的红色数码宝贝，支付进化费用进化成此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Return 1 [Takuya Kanbara] from your trash to your hand.",
                "【消滅時】自分のトラッシュから、「神原拓也」1枚を手札に戻す。",
                "【消滅時】從我方廢卡區中，將1張「神原拓也」放回手牌。",
                "【消灭时】从我方的废弃区中，将1张“神原拓也”放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(can_activate)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_return_takuya(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAKUYA: CardDef = CardDef {
        number: "T-TK",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static AGUNIMON: CardDef = CardDef {
        number: "T-AG",
        name: "アグニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BURNING: CardDef = CardDef {
        number: "T-BG",
        name: "ヴリトラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Hand][Main]: place Agunimon + BurningGreymon from trash under Takuya, digivolve into Aldamon.
    #[test]
    fn hand_main_assembles_and_digivolves_into_aldamon() {
        let reg = Registry::new(vec![&CARD, &TAKUYA, &AGUNIMON, &BURNING]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TK"])); // a [Takuya Kanbara] in play
        g.players[0].hand = vec!["BT12-015".into()];
        g.players[0].trash = vec!["T-AG".into(), "T-BG".into()];
        g.players[0].deck = vec!["T-TK".into()]; // §8-1-3 draw
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT12-015"),
            "Aldamon stacked onto the Takuya host"
        );
        assert!(
            host.stack().iter().any(|x| x == "T-AG") && host.stack().iter().any(|x| x == "T-BG"),
            "Agunimon and BurningGreymon were placed under as the cost"
        );
        // Paid the digivolution cost 3.
        assert_eq!(
            crate::memory_from(c, 0),
            before_mem - 3,
            "paid the Lv.4 line cost 3"
        );
    }

    // [On Deletion]: return 1 [Takuya Kanbara] from trash to hand.
    #[test]
    fn on_deletion_returns_takuya() {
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
        let reg = Registry::new(vec![&CARD, &TAKUYA, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-015"]));
        g.players[0].trash = vec!["T-TK".into()];
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-TK"),
            "Takuya returned to hand"
        );
    }

    // Q1740: the requirements are consulted — only the three facts the sentence names (red, Lv.4,
    // Digimon) get the Tamer past Aldamon's printed line, and that line is also what is priced.
    // A Takuya with no such reading satisfies nothing, so the line's own cost 3 is the whole story.
    #[test]
    fn the_tamer_passes_the_printed_line_only_as_the_red_lv4_the_sentence_names() {
        let reg = Registry::new(vec![&CARD, &TAKUYA, &AGUNIMON, &BURNING]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TK"]));
        g.players[0].hand = vec!["BT12-015".into()];
        g.players[0].trash = vec!["T-AG".into(), "T-BG".into()];
        g.players[0].deck = vec!["T-TK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT12-015"),
            "the treat-as reading met the red Lv.4 line"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5,
            "the chosen printed line's cost 3 is what is paid"
        );
    }

    // §15-7-4: declining the gate places nothing and digivolves nothing.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &TAKUYA, &AGUNIMON, &BURNING]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TK"]));
        g.players[0].hand = vec!["BT12-015".into()];
        g.players[0].trash = vec!["T-AG".into(), "T-BG".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.len(),
            2,
            "both cost cards stayed in the trash"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "nothing was placed under the Takuya"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT12-015"),
            "the card stayed in hand"
        );
        assert_eq!(crate::memory_from(c, 0), 8, "no cost was paid");
    }
}
