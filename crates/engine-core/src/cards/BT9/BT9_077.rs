//! BT9-077 Matadormon（マタドゥルモン） — Purple Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Undead], Virus.
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: [When Attacking] You may trash 1 card with [Undead] or [Dark Animal] in its traits in
//!         your hand to have this Digimon get +3000 DP for the turn.
//!         [Your Turn] When this Digimon would digivolve into a Digimon card from the trash, reduce
//!         the digivolution cost by 1.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1871, §15-7, §15-7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_077::TRASH_GATE;
use crate::decision::prompt::catalog::bt9_077::TRASH_PICK;

/// "[Undead] or [Dark Animal] in its traits" (the §A7 rule-trait view).
fn undead_or_dark_animal(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt9_077::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt9_077::TRAIT_EXACT_2.matches(&d)
}

const WHEN_ATTACKING_TRASH_FOR_DP_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, d| undead_or_dark_animal(d),
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: me,
                delta: 3000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

/// `[Your Turn]` "when this Digimon would digivolve into a Digimon card FROM THE TRASH, reduce the
/// digivolution cost by 1" — M8: a `When::WouldDigivolve` reducer polled by
/// `digivolve_from_trash` (`from_trash: true`). Self-gated on the from-trash flag + the controller's
/// turn; mandatory `Replace::ReduceDigivolveCost(1)` with no §15-7 cost.
fn your_turn_from_trash_reduce(ctx: &Ctx) -> RunResult {
    // Only the from-trash poll fires this (Q1871: a hand digivolve never reduces).
    let Event::WouldDigivolve {
        iid,
        origin: DigivolveOrigin::Trash,
        ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing);
    };
    // "When THIS Digimon would digivolve" — the pool-2 cross-instance sweep also polls this box
    // when a DIFFERENT Digimon of the same player digivolves; only the carrier's own digivolve
    // takes the discount (the BT23-037 fix class).
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing);
    }
    // "[Your Turn]" — only during this Digimon's controller's own turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-077",
    name: "マタドゥルモン",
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
    traits: &[crate::TypeTrait::UNDEAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may trash 1 card with [Undead] or [Dark Animal] in its traits in your hand to have this Digimon get +3000 DP for the turn.",
                "【アタック時】自分の手札から、特徴に「アンデッド型」か「魔獣型」を持つカード1枚を破棄することで、このターンの間、このデジモンをDP+3000。",
                "【攻擊時】從我方手牌中，廢除1張擁有「不死型」或「魔獸型」特徵的卡片，在這個回合，此數碼寶貝的DP值+3000。",
                "【攻击时】可从我方手牌中丢弃1张拥有“不死型”或“魔兽型”特征的卡牌，本回合中，此数码宝贝的DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon would digivolve into a Digimon card from the trash, reduce the digivolution cost by 1.",
                "【自分のターン】このデジモンがトラッシュのデジモンカードに進化するとき、支払う進化コスト-1。",
                "【我方回合】此數碼寶貝進化成廢卡區的數碼寶貝卡時，耗費進化消耗值-1。",
                "【我方的回合】当此数码宝贝将要进化成废弃区中的数码宝贝卡牌时，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_TRASH_FOR_DP_STAGES,
            },
        ),
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| your_turn_from_trash_reduce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDEAD_HAND: CardDef = CardDef {
        number: "T-UND",
        name: "Undeadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };
    static PLAIN_HAND: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DEFENDER: CardDef = CardDef {
        number: "T-DEF",
        name: "Defendermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000), // 8000 > 7000 (Matadormon survives only with the +3000 boost)
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A purple Lv.6 in the trash for Matadormon (iid 1) to digivolve INTO from the trash.
    static TRASH_TARGET: CardDef = CardDef {
        number: "T-TT",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A plain purple Lv.5 — a from-trash digivolve subject that is NOT Matadormon.
    static PLAIN_SOURCE: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A purple Lv.6 in the HAND whose printed line takes a purple Lv.5 for cost 4 — the Q1871
    // counterpart of TRASH_TARGET (same cost, reached by a normal hand digivolve).
    static HAND_TARGET: CardDef = CardDef {
        number: "T-HT",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A driver whose `[Main]` digivolves the source iid 1 (Matadormon) into trash card 0 for cost 4
    // — Matadormon's `[Your Turn]` from-trash reducer should cut it to 3.
    static DRIVER: CardDef = CardDef {
        number: "T-DRV",
        name: "Drivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::EffectDigivolveFromTrash {
                            target: ctx.game.test_reference(1),
                            trash_index: 0,
                            payment: Payment::Specified(4),
                            controller: 0,
                            requirements: RequirementMode::test_ignore_all(),
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking]: trash an [Undead] hand card → this Digimon gets +3000 DP (7000 → 10000).
    #[test]
    fn when_attacking_trashes_undead_for_plus_3000() {
        let reg = Registry::new(vec![&CARD, &UNDEAD_HAND, &PLAIN_HAND, &DEFENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT9-077"]));
        g.players[0].hand = vec!["T-UND".into()];
        let mut def = inst(10, &["T-DEF"]); // 8000 defender
        def.suspended = true; // §6-1: only a SUSPENDED opponent Digimon is a legal attack target
        g.players[1].battle.push(def);
        g.players[1].security = vec!["T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-UND"),
            "the Undead hand card was trashed"
        );
        // Matadormon (7000 + 3000 = 10000) beat the 8000 defender and survived.
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "boosted Matadormon survived the battle"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 8000 defender was deleted"
        );
    }

    // [When Attacking]: no [Undead]/[Dark Animal] hand card → the gate is never offered.
    #[test]
    fn when_attacking_no_offer_without_trait_card() {
        let reg = Registry::new(vec![&CARD, &PLAIN_HAND, &DEFENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT9-077"]));
        g.players[0].hand = vec!["T-PLN".into()]; // not a trait card
        g.players[1].security = vec!["T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            assert!(
                !matches!(kind, DecisionKind::YesNo),
                "no gate without a trait hand card"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PLN"),
            "no card trashed"
        );
    }

    // M8: "[Your Turn] when this would digivolve into a Digimon card FROM THE TRASH,
    // reduce the cost by 1" — a from-trash digivolve of Matadormon costing 4 pays only 3.
    #[test]
    fn from_trash_digivolve_reduces_cost_by_one() {
        let reg = Registry::new(vec![&CARD, &TRASH_TARGET, &DRIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT9-077"])); // Matadormon = the from-trash SOURCE
        g.players[0].battle.push(inst(2, &["T-DRV"])); // drives the from-trash digivolve (cost 4)
        g.players[0].trash = vec!["T-TT".into()]; // digivolve INTO this from the trash
        g.players[0].deck = vec!["T-PLN".into(); 3]; // §8-1-3 draw source
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-TT"),
            "digivolved from the trash"
        );
        // Cost 4 reduced by 1 (the from-trash reducer) = 3 paid.
        assert_eq!(
            start - crate::memory_from(c, 0),
            3,
            "from-trash digivolve cost 4 reduced to 3"
        );
    }

    // Q1871: the reducer is "FROM THE TRASH" only — Matadormon digivolving out of the HAND pays
    // the full printed line cost. Widening the `from_trash: true` match arm fails this.
    #[test]
    fn hand_digivolve_pays_full_cost() {
        let reg = Registry::new(vec![&CARD, &HAND_TARGET, &PLAIN_HAND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT9-077"])); // Matadormon = the digivolve source
        g.players[0].hand = vec!["T-HT".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3]; // §8-1-3 draw source
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-HT"),
            "digivolved out of the hand"
        );
        assert_eq!(
            start - crate::memory_from(c, 0),
            4,
            "full line cost 4 — the from-trash reducer must not touch a hand digivolve"
        );
    }

    // "When THIS Digimon would digivolve": a Matadormon standing NEXT TO the from-trash digivolve
    // grants NO discount — the pool-2 cross-instance `WouldDigivolve` sweep polls this box for
    // other subjects too, so the self-iid gate must reject them. Reverting the gate pays 3.
    #[test]
    fn bystander_matadormon_gives_no_discount_to_another_digimon() {
        let reg = Registry::new(vec![
            &CARD,
            &TRASH_TARGET,
            &DRIVER,
            &PLAIN_SOURCE,
            &PLAIN_HAND,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // the from-trash SOURCE (not Matadormon)
        g.players[0].battle.push(inst(2, &["T-DRV"])); // drives the from-trash digivolve (cost 4)
        g.players[0].battle.push(inst(3, &["BT9-077"])); // bystander Matadormon
        g.players[0].trash = vec!["T-TT".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-TT"),
            "the other Digimon did digivolve from the trash"
        );
        assert_eq!(
            start - crate::memory_from(c, 0),
            4,
            "full from-trash cost 4 — no bystander discount"
        );
    }
}
