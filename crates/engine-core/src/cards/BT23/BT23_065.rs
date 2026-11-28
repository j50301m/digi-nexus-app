//! BT23-065 Phantomon（ファントモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Ghost]·[LIBERATOR].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Effect]
//!   {Hand} [Main] If you have [Violet Inboots], by placing 1 [Bakemon] from your trash as any of
//!     your [Ghostmon]'s bottom digivolution card, it digivolves into this card for a digivolution
//!     cost of 3, ignoring digivolution requirements.
//!   [On Deletion] You may play 1 level 4 or lower Digimon card with the [Ghost] trait from your
//!     trash without paying the cost.
//! [Inherited]
//!   [On Deletion] You may play 1 level 4 or lower Digimon card with the [Ghost] trait from your
//!     trash without paying the cost.
//! [Security] (none)
//! Q&A: Q5334 / Q5335 — (unanswered).

use crate::card_query::catalog::bt23_065 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_065::BAKEMON_PICK;
use crate::decision::prompt::catalog::bt23_065::HOST_PICK;
use crate::decision::prompt::catalog::bt23_065::PLACE_GATE;
use crate::decision::prompt::catalog::bt23_065::PLAY_GATE;

/// A ≤Lv.4 Digimon card with the [Ghost] trait (the on-deletion trash-play target).
fn ghost_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::bt23_065::TRAIT_EXACT_1.matches(&d)
}

/// Your battle-area [Ghostmon] Digimon (instance-aware name read).
fn ghostmon_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon())
                && ctx.matches_name(&i.iid(), &query::NAME_EXACT_1)
        })
        .map(|i| i.iid())
        .collect()
}

/// [Bakemon] card indices in your trash.
fn bakemon_in_trash(ctx: &Ctx) -> Vec<usize> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_2.matches(&d))
        })
        .map(|(i, _)| i)
        .collect()
}

/// "If you have [Violet Inboots]" — a battle-area card with that exact name (alias-aware).
fn has_violet_inboots(ctx: &Ctx) -> bool {
    ctx.game
        .battle(ctx.controller)
        .any(|i| ctx.matches_name(&i.iid(), &query::NAME_EXACT_3))
}

/// The {Hand}[Main] legality condition: the textual gate AND the "by placing" cost payable.
fn hand_main_ready(ctx: &Ctx) -> bool {
    has_violet_inboots(ctx) && !ghostmon_hosts(ctx).is_empty() && !bakemon_in_trash(ctx).is_empty()
}

/// `{Hand}[Main]`: place a trash [Bakemon] under a [Ghostmon] (bottom), then that [Ghostmon]
/// digivolves into this card for a digivolution cost of 3, ignoring requirements.
static HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.activating_hand_idx().is_some() && hand_main_ready(ctx),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
            host: CostPlacementHost::Field {
                candidates: ghostmon_hosts,
                prompt: &HOST_PICK,
                auto_single: false,
            },
            accept: |d| query::NAME_EXACT_2.matches(&d),
            count: CostCardCount::Exact(1),
            auto_all: false,
            prompt: &BAKEMON_PICK,
            below_top: false,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
                return Ok(Outcome::Nothing);
            };
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            {
                Ok(Outcome::Sequence(vec![
                    // "it digivolves into this card for a digivolution cost of 3, ignoring digivolution
                    // requirements" — the fixed-cost ignore-reqs A7 family.
                    Op::EffectDigivolveFromHand {
                        controller: ctx.controller,
                        target: host,
                        hand_index,
                        payment: Payment::Specified(3),
                        requirements: crate::effect_evolution::catalog::bt23_065::IGNORE_ALL.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                ]))
            }
        }),
    }),
};

/// Printed + inherited `[On Deletion]`: play 1 ≤Lv.4 [Ghost] Digimon from the trash for free.
fn on_deletion_play_ghost(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], ghost_le4, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT23-065",
    name: "ファントモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GHOST, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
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
                "[On Deletion] You may play 1 level 4 or lower Digimon card with the [Ghost] trait from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「ゴースト型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「幽靈型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“幽灵型”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower Digimon card with the [Ghost] trait from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「ゴースト型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「幽靈型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“幽灵型”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Main]",
                "{手札}【メイン】",
                "｛手牌｝【主要】",
                "{手牌}【主要】",
            )),
            text: PromptText::new(
                "{Hand} [Main] If you have [Violet Inboots], by placing 1 [Bakemon] from your trash as any of your [Ghostmon]'s bottom digivolution card, it digivolves into this card for a digivolution cost of 3, ignoring digivolution requirements.",
                "{手札}【メイン】自分の「ヴァイオレット・インブーツ」がいるなら、自分のトラッシュから、「バケモン」1枚を自分の「ゴースモン」の進化元の下に置くことで、そのデジモンをこのカードに進化条件を無視して進化コスト3で進化させる。",
                "｛手牌｝【主要】若場上存在我方的「紫靴」，從我方廢卡區中，將1張「猛鬼獸」放置在我方「幽靈獸」的進化元下面，該數碼寶貝可無視進化條件耗費進化消耗值3進化成這張卡片。",
                "{手牌}【主要】若我方的场上存在“薇奥莱特·因卜兹”，则可从我方的废弃区中，将1张“鬼怪兽”置于我方“幽灵兽”的进化源最下方，并将该数码宝贝无视进化条件支付3费用进化成此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(hand_main_ready)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_ghost(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_ghost(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GHOSTMON: CardDef = CardDef {
        number: "T-GHO",
        name: "ゴースモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    static VIOLET: CardDef = CardDef {
        number: "T-VIO",
        name: "ヴァイオレット・インブーツ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BAKE: CardDef = CardDef {
        number: "T-BAKE",
        name: "バケモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    // A ≤Lv.4 [Ghost] trash-play target for the [On Deletion] box.
    static GHOST4: CardDef = CardDef {
        number: "T-GH4",
        name: "GhostChampmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opposing deleter used to delete Phantomon from the field.
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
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
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // {Hand}[Main]: place the trash [Bakemon] under the [Ghostmon] (bottom), digivolve it into
    // Phantomon for cost 3, ignoring requirements (a Lv.2 → Lv.5 jump).
    #[test]
    fn hand_main_places_bakemon_and_digivolves_ghostmon() {
        let reg = Registry::new(vec![&CARD, &GHOSTMON, &VIOLET, &BAKE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT23-065".into()];
        g.players[0].battle.push(inst(1, &["T-GHO"]));
        g.players[0].battle.push(inst(2, &["T-VIO"]));
        g.players[0].trash = vec!["T-BAKE".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Ghostmon instance");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT23-065"),
            "the Ghostmon digivolved into Phantomon (requirements ignored)"
        );
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-BAKE"),
            "the Bakemon sits at the BOTTOM of the digivolution cards"
        );
        assert!(c.players[0].trash.is_empty(), "the Bakemon left the trash");
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "paid the fixed digivolution cost 3"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "activating card left, §8-1-3 drew 1"
        );
    }

    // Inherited [On Deletion]: the buried carrier is deleted → play the ≤Lv.4 [Ghost] from the
    // trash for free.
    #[test]
    fn inherited_on_deletion_plays_ghost_from_trash() {
        static TOPCARD: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GHOST4, &PLAIN, &TOPCARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // the deleter's controller (p1) acts
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-065", "T-TOP"])); // Phantomon buried under TOPCARD
        g.players[0].trash = vec!["T-GH4".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(10, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier (Phantomon buried inside) was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GH4")),
            "the ≤Lv.4 [Ghost] was played from the trash for free"
        );
    }

    // Without a [Violet Inboots] the {Hand}[Main] is not even offered.
    #[test]
    fn hand_main_not_offered_without_violet_inboots() {
        let reg = Registry::new(vec![&CARD, &GHOSTMON, &BAKE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT23-065".into()];
        g.players[0].battle.push(inst(1, &["T-GHO"]));
        g.players[0].trash = vec!["T-BAKE".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "no [Violet Inboots] → the {{Hand}}[Main] can't be declared"
        );
    }

    // [On Deletion] (printed): Phantomon deleted → play the ≤Lv.4 [Ghost] from the trash for free.
    #[test]
    fn on_deletion_plays_ghost_from_trash() {
        let reg = Registry::new(vec![&CARD, &GHOST4, &PLAIN, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // the deleter's controller (p1) acts
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-065"]));
        g.players[0].trash = vec!["T-GH4".into(), "T-PLAIN".into()];
        g.players[1].battle.push(inst(10, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 1, "only the ≤Lv.4 [Ghost] is offered");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Phantomon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GH4")),
            "the ≤Lv.4 [Ghost] was played from the trash for free"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            -3,
            "no cost paid for the free play"
        );
    }
}
