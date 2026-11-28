//! BT19-086 Ryo Akiyama.
//! tamer; black; play cost 3; level none; DP none.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Main Phase] By placing 1 Option card with the [Device] trait from your hand in the battle area, ＜Draw 1＞.[Main] By suspending this Tamer and trashing 4 of your Option cards with the [Device] trait in the battle area, you may play 1 [Cyberdramon] from your hand or trash without paying the cost.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::card_query::catalog::bt19_086 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_086::MAIN_GATE;
use crate::decision::prompt::catalog::bt19_086::PLACE_GATE;
use crate::decision::prompt::catalog::bt19_086::PLACE_PICK;
use crate::decision::prompt::catalog::bt19_086::PLAY_PICK;
use crate::decision::prompt::catalog::bt19_086::TRASH_PICK;

/// "Option card with the [Device] trait" (rule-trait aware).
fn is_device_option(d: &impl CardTraits) -> bool {
    d.is_option_card() && crate::card_query::catalog::bt19_086::TRAIT_EXACT_1.matches(&d)
}

/// "[Cyberdramon]" in its name (§A7 alias-aware), a Digimon card.
fn is_cyberdramon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_CYBERDRAMON.matches(&d)
}

/// The controller's battle-area [Device] Option instances (the trash-cost candidates).
fn device_options_in_battle(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            ctx.game.is_battle_option(ctx.registry, &i.iid())
                && top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| is_device_option(&d))
        })
        .map(|i| i.iid())
        .collect()
}

static START_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceHandOptionInBattle {
        accept: |d| is_device_option(&d),
        prompt: &PLACE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});

/// Whether the `[Main]` cost can actually be paid (— gate so an unpayable [Main] is not an
/// infinitely-repeatable no-op): Ryo unsuspended AND ≥4 battle-area [Device] Options to trash.
fn can_pay_main(ctx: &Ctx) -> bool {
    ctx.self_iid.clone().is_some_and(|me| {
        !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
    }) && device_options_in_battle(ctx).len() >= 4
}

static MAIN_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::Prepared(IndependentCosts::new(
        CostStep::suspend_self(),
        CostStep::material(SuspendMaterial::TrashBattleOptions {
            count: 4,
            candidates: device_options_in_battle,
            prompt: &TRASH_PICK,
        }),
    )),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(is_cyberdramon) {
                cands.push((Zone::Hand, i, c.clone()));
            }
        }
        for (i, c) in ctx.game.trash(p).iter().enumerate() {
            if ctx.registry.get(c).is_some_and(is_cyberdramon) {
                cands.push((Zone::Trash, i, c.clone()));
            }
        }
        if cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
        let zones: Vec<CardZone> = cands
            .iter()
            .map(|(z, _, _)| match z {
                Zone::Hand => CardZone::Hand,
                _ => CardZone::Trash,
            })
            .collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_zoned_prompt(opts, zones, 0, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((zone, index, _)) = cands.get(pos).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT19-086",
    name: "秋山遼",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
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
                "[Start of Your Main Phase] By placing 1 Option card with the [Device] trait from your hand in the battle area, ＜Draw 1＞.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴に「デヴァイス」を持つオプションカード1枚をバトルエリアに置くことで、≪1ドロー≫。",
                "【我方主要階段開始時】從我方手牌中，將1張擁有「裝置」特徵的行動卡放置在戰鬥區，並《1抽》。",
                "【我方的主要阶段开始时】可从我方的手牌中，将1张拥有“装置”特征的选项卡牌置于战斗区中，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By suspending this Tamer and trashing 4 of your Option cards with the [Device] trait in the battle area, you may play 1 [Cyberdramon] from your hand or trash without paying the cost.",
                "【メイン】このテイマーをレストさせ、バトルエリアの特徴に「デヴァイス」を持つ自分のオプションカード4枚を破棄することで、自分の手札/トラッシュから、「サイバードラモン」1枚をコストを支払わずに登場できる。",
                "【主要】使此馴獸師休息，廢除我方4張戰鬥區中擁有「裝置」特徵的行動卡，並從我方手牌/廢卡區中，1張「電子龍獸」不需耗費消耗值即可登場。",
                "【主要】可将此驯兽师转为休息状态，然后丢弃我方战斗区中4张拥有“装置”特征的选项卡牌，并可以从我方的手牌/废弃区中，不支付费用登场1张“电子龙兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_MAIN_STAGES,
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(can_pay_main)),
                stages: &MAIN_PLAY_STAGES,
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
    use crate::legal_actions;

    static DEVICE_OPT: CardDef = CardDef {
        number: "T-DEV",
        name: "Some Device",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::DEVICE],
        ..CardDef::EMPTY
    };
    static CYBERDRAMON: CardDef = CardDef {
        number: "T-CYB",
        name: "サイバードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Main Phase] (N3): place a [Device] Option from hand into the battle area → draw 1.
    #[test]
    fn start_of_main_places_device_and_draws() {
        let reg = Registry::new(vec![&CARD, &DEVICE_OPT, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase reaches Main
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT19-086"));
        g.players[0].hand = vec!["T-DEV".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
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
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "drew 1"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DEV".to_string()),
            "the [Device] Option left the hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DEV")),
            "the [Device] Option is now a battle-area instance"
        );
    }

    // [Main]: trash 4 battle-area [Device] Options (suspend Ryo) → play a [Cyberdramon] from hand free.
    #[test]
    fn main_trashes_four_devices_and_plays_cyberdramon() {
        let reg = Registry::new(vec![&CARD, &DEVICE_OPT, &CYBERDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT19-086")); // Ryo
        for iid in 2..=5 {
            g.players[0]
                .battle
                .push(inst(iid, "T-DEV").with_effect_placement()); // 4 [Device] Options
        }
        g.players[0].hand = vec!["T-CYB".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    e.answer_choice(Answer::Iids(vec![2, 3, 4, 5]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Ryo suspended (the §15-7 cost)"
        );
        let devices_left = c.players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(String::as_str) == Some("T-DEV"))
            .count();
        assert_eq!(devices_left, 0, "all 4 [Device] Options trashed");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CYB")),
            "Cyberdramon played for free"
        );
    }

    // Q3151: pay the cost (suspend + trash 4) but DECLINE the [Cyberdramon] play.
    #[test]
    fn main_pays_cost_but_declines_cyberdramon() {
        let reg = Registry::new(vec![&CARD, &DEVICE_OPT, &CYBERDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT19-086"));
        for iid in 2..=5 {
            g.players[0]
                .battle
                .push(inst(iid, "T-DEV").with_effect_placement());
        }
        g.players[0].hand = vec!["T-CYB".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        // The first yes/no is the §15-7-4 activation gate (accepted); the second is the Q3151
        // "you may play" (declined).
        let mut gated = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!gated) {
                gated = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    e.answer_choice(Answer::Iids(vec![2, 3, 4, 5]))
                }
                DecisionKind::YesNo if !gated => {
                    gated = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                } // decline the play (Q3151)
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Ryo still suspended (cost paid)"
        );
        let devices_left = c.players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(String::as_str) == Some("T-DEV"))
            .count();
        assert_eq!(
            devices_left, 0,
            "the 4 [Device] Options were still trashed (Q3151)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-CYB".to_string()),
            "Cyberdramon stayed in hand (the play was declined)"
        );
    }

    // §15-7-4: declining the gate suspends nothing, trashes nothing, and leaves the box offered.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &DEVICE_OPT, &CYBERDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT19-086"));
        for iid in 2..=5 {
            g.players[0]
                .battle
                .push(inst(iid, "T-DEV").with_effect_placement());
        }
        g.players[0].hand = vec!["T-CYB".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("Ryo")
                .suspended,
            "Ryo stayed unsuspended"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-DEV"))
                .count(),
            4,
            "all 4 [Device] Options are still in the battle area"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-CYB".to_string()),
            "Cyberdramon stayed in hand"
        );
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "the [Main] is still offered"
        );
    }

    // The [Main] is NOT offered without 4 trashable [Device] Options.
    #[test]
    fn main_not_offered_without_four_devices() {
        let reg = Registry::new(vec![&CARD, &DEVICE_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT19-086"));
        for iid in 2..=4 {
            g.players[0]
                .battle
                .push(inst(iid, "T-DEV").with_effect_placement()); // only 3 Options
        }
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "the [Main] must NOT be offered with only 3 [Device] Options"
        );
        g.players[0]
            .battle
            .push(inst(5, "T-DEV").with_effect_placement()); // the 4th
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "with 4 [Device] Options the [Main] is offered"
        );
    }

    // [Security]: play Ryo for free off a security check.
    #[test]
    fn security_plays_ryo_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FOE"));
        g.players[0].security = vec!["BT19-086".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-086")),
            "Ryo played from security for free"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-8-4-4-1: a suspend LOCK bars the cost just as being suspended does.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &DEVICE_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, "BT19-086")));
        for iid in 2..=5 {
            g.players[0]
                .battle
                .push(inst(iid, "T-DEV").with_effect_placement());
        }
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal.contains(&Action::ActivateMain { iid: 1 }),
            "a suspend-locked Ryo cannot declare the [Main]: {legal:?}"
        );
    }
}
