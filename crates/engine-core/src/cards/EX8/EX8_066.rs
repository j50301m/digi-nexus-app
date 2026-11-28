//! EX8-066 Suzune Kazuki（輝月涼音） — Tamer / Blue / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [All Turns] When your Digimon are played or digivolve, if any of them have the [Ice-Snow] trait,
//!     by suspending this Tamer, trash any 1 digivolution card from your opponent's Digimon.
//!   [Security] Play this card without paying the cost.
//! [Inherited] (none)
//!
//! References: §15-14-1, §15-7-2, §15-7-4, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_066::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex8_066::TRASH_PICK;

/// Whether the just-played/digivolved instance `subject` (this controller's) has the [Ice-Snow] trait
/// on its current top — the "if any of them have the [Ice-Snow] trait" gate (a digivolve makes the new
/// card the top). The EX8-027 `subject_is_ds` idiom.
fn subject_is_ice_snow(ctx: &Ctx, subject: Iid) -> bool {
    crate::find_instance(ctx.game, &subject).map(|(p, _)| p) == Some(ctx.controller)
        && top_card_def(ctx.game, ctx.registry, subject)
            .is_some_and(|d| crate::card_query::catalog::ex8_066::TRAIT_EXACT_1.matches(&d))
}

/// effect[0] `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_main_gain_memory(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let opp_has_digimon = ctx.game.battle(opp).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
    });
    if !opp_has_digimon {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// effect[1] `[All Turns]` (`When::WhenPlayedOrYouDigivolve`): when your Digimon are played or
/// digivolve, if any have [Ice-Snow], suspend this Tamer and trash any 1 opponent dv card.
const PLAYED_OR_DIGIVOLVE_TRASH_DV_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // The triggering instance from whichever half fired; gate on its [Ice-Snow] trait (own side).
        if !your_played_or_digivolved(ctx)
            .into_iter()
            .any(|iid| subject_is_ice_snow(ctx, iid))
        {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2: the suspend cost must be payable.
        if common::is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-4: paying the suspend is the player's choice. §15-7-5: whether the opponent holds a
        // digivolution card to trash is read after the cost.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(ops_or_nothing(trash_any_n_dv_under_opponent(
                ctx,
                1,
                &TRASH_PICK,
            )?))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX8-066",
    name: "輝月涼音",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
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
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When your Digimon are played or digivolve, if any of them have the [Ice-Snow] trait, by suspending this Tamer, trash any 1 digivolution card from your opponent's Digimon.",
                "【お互いのターン】自分のデジモンが登場/進化したとき、そのデジモンが特徴に「氷雪型」を持つなら、このテイマーをレストさせることで、相手のデジモンの進化元を選んで1枚破棄する。",
                "【雙方回合】我方數碼寶貝登場/進化時，若該數碼寶貝擁有「冰雪型」特徵，使此馴獸師休息，選擇並廢除1張對方數碼寶貝的進化元卡。",
                "【双方的回合】当我方的数码宝贝登场/进化时，若该数码宝贝拥有“冰雪型”特征，则可将此驯兽师转换为休息状态，并选择对方数码宝贝的1张进化源丢弃。",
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
                run: |ctx| start_main_gain_memory(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayedOrYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAYED_OR_DIGIVOLVE_TRASH_DV_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [Ice-Snow]-trait Digimon (the play/digivolve subject that arms the trigger).
    static ICE: CardDef = CardDef {
        number: "T-ICE",
        name: "ユキダルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ICE_SNOW],
        ..CardDef::EMPTY
    };
    // A NON-[Ice-Snow] Digimon.
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main]: opponent has a Digimon → gain 1 memory.
    #[test]
    fn start_main_gains_memory_when_opponent_has_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-066"]));
        g.players[1].battle.push(on_field(2, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(crate::memory_from(e.committed(), 0), 2, "gained 1 memory");
    }

    // [All Turns] pure-effect: an [Ice-Snow] Digimon was played → suspend the Tamer, trash 1 opponent
    // dv card. Revert-proof for the trait gate + the suspend cost.
    #[test]
    fn ice_snow_play_suspends_and_trashes_opponent_dv() {
        let reg = Registry::new(vec![&CARD, &ICE, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-066"])); // the Tamer
        g.players[0].battle.push(on_field(2, &["T-ICE"])); // the just-played [Ice-Snow] Digimon
        g.players[1].battle.push(on_field(3, &["T-U", "T-OPP"])); // opponent with 1 dv card
        // §15-7-4 gate first, then the `trash_any_n_dv_under_opponent` ChooseCards pick over the lone
        // opponent dv card.
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Indices(vec![0]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-066".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 2,
                    player: 0,
                    card: String::new(),
                    from_zone: None,
                    by_effect: false,
                    by_decode: false,
                    material_count: None,

                    facts: None,

                    is_digimon: true,
                    is_tamer: false,
                })],
            },
            When::WhenPlayedOrYouDigivolve,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "suspends this Tamer as the cost, got {ops:?}"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::TrashDigivolution(crate::DigivolutionTrashData::Chosen { cards, .. })) if cards == &[crate::SelectedUnderCardData::test_selected(3, 0)])),
                    "trashes the opponent's dv card, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Box coverage: the same `[All Turns]` box (effect[1]) driven through `Engine` — the
    // siblings build a `Ctx` by hand, so the box never executed inside a run.
    #[test]
    fn ice_snow_play_through_engine_suspends_and_trashes_dv() {
        let reg = Registry::new(vec![&CARD, &ICE, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // the [Ice-Snow] Digimon costs 5
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-066"])); // the Tamer
        g.players[0].hand = vec!["T-ICE".into()];
        g.players[1].battle.push(on_field(3, &["T-U", "T-OPP"])); // opponent with 1 dv card
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Bool(true),       // §15-7-4: accept the suspend cost
                Answer::Indices(vec![0]), // trash the lone opponent digivolution card
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .map(|i| i.stack()),
            Some(vec!["T-OPP".to_string()]),
            "the opponent's digivolution card was trashed"
        );
    }

    // [All Turns] negative: a NON-[Ice-Snow] play → the trigger does nothing (no suspend / no trash).
    // Revert-proof for the [Ice-Snow] trait gate.
    #[test]
    fn non_ice_snow_play_does_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-066"]));
        g.players[0].battle.push(on_field(2, &["T-PLN"])); // NON-[Ice-Snow]
        g.players[1].battle.push(on_field(3, &["T-U", "T-OPP"]));
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-066".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 2,
                    player: 0,
                    card: String::new(),
                    from_zone: None,
                    by_effect: false,
                    by_decode: false,
                    material_count: None,

                    facts: None,

                    is_digimon: true,
                    is_tamer: false,
                })],
            },
            When::WhenPlayedOrYouDigivolve,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a non-[Ice-Snow] subject never suspends or trashes"
        );
    }

    // §15-7-5: no opponent digivolution card does not hide the gate — the suspend cost is payable,
    // so the offer stands and paying it simply trashes nothing.
    #[test]
    fn the_gate_is_offered_with_no_opponent_dv_card() {
        let reg = Registry::new(vec![&CARD, &ICE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX8-066"]));
        g.players[0].battle.push(on_field(2, &["T-ICE"]));
        g.players[1].battle.push(on_field(3, &["T-OPP"])); // no dv card
        let event = crate::LiveEvent::CardsPlayed {
            members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                iid: 2,
                player: 0,
                card: String::new(),
                from_zone: None,
                by_effect: false,
                by_decode: false,
                material_count: None,

                facts: None,

                is_digimon: true,
                is_tamer: false,
            })],
        };
        let no: [Answer; 0] = [];
        let unanswered = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-066".into()),
            0,
            event.clone(),
            When::WhenPlayedOrYouDigivolve,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            CARD.effects[1].test_run(&unanswered).is_err(),
            "the gate is still asked with nothing to trash"
        );
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-066".into()),
            0,
            event,
            When::WhenPlayedOrYouDigivolve,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let ops = flatten_paid(&ctx, CARD.effects[1].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
            "the cost really is paid, got {ops:?}"
        );
        assert!(
            !ops.iter()
                .any(|o| matches!(o, crate::OpData::TrashDigivolutionAt { .. })),
            "…and buys nothing, got {ops:?}"
        );
    }

    // [Security]: a checked Suzune is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-OPP"])); // attacker
        g.players[0].security = vec!["EX8-066".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX8-066")),
            "the Tamer played from security for free"
        );
    }
}
