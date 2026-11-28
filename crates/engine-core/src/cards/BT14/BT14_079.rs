//! BT14-079 Soloogarmon（ソルガルモン） — Digimon / Purple / Lv.5 / DP 8000 / play 8 / Ultimate / Virus.
//!   digivolve Purple 3 from Lv.4 · Traits: Dark Animal / X Antibody / SoC.
//! [Effect] [When Digivolving] You may play 1 level 3 or lower card with the [Dark Animal] or [SoC]
//!   trait from your trash without paying the cost. If [Eiji Nagasumi] is in this Digimon's
//!   digivolution cards, add 1 to the level this effect may choose.
//!   [When Attacking] By trashing 1 card in your hand, gain 1 memory.
//! [Inherited] [Your Turn][Once Per Turn] When you play a card with the [Dark Animal] or [SoC] trait,
//!   you may unsuspend this Digimon.
//! [Security] (none)
//!

use crate::card_query::catalog::bt14_079 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_079::ATK_GATE;
use crate::decision::prompt::catalog::bt14_079::ATK_TRASH;
use crate::decision::prompt::catalog::bt14_079::PLAY_GATE;
use crate::decision::prompt::catalog::bt14_079::PLAY_PICK;
use crate::decision::prompt::catalog::bt14_079::UNSUSPEND_GATE;

/// "a card with the [Dark Animal] or [SoC] trait".
fn dark_animal_or_soc(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt14_079::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt14_079::TRAIT_EXACT_2.matches(&d)
}

/// Whether [Eiji Nagasumi] is among `self_iid`'s digivolution cards (whole stack below the top).
fn eiji_in_digivolution_cards<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    self_iid: Iid,
) -> bool {
    let registry = registry.read_registry();

    let Some(inst) = game.instance(&self_iid) else {
        return false;
    };
    inst.under_cards(registry)
        .map(|(_, d)| d)
        .any(|d| query::NAME_EXACT_1.matches(&d))
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // cap = 3, +1 if [Eiji Nagasumi] is among this Digimon's digivolution cards.
    let cap = if eiji_in_digivolution_cards(ctx.game, ctx.registry, me) {
        4
    } else {
        3
    };
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                dark_animal_or_soc(&d) && d.printed_level().matches(|lv| lv <= cap)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.into_iter().nth(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let hand_empty = ctx.game.own_hand().is_empty();
        if hand_empty {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ATK_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &ATK_TRASH,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        }),
    }),
};

/// Inherited `[Your Turn][Once Per Turn]` — when you play a [Dark Animal]/[SoC] card, you may
/// unsuspend THIS Digimon (the carrier).
fn inherited_on_play_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, iid.clone())
            .is_some_and(|d| dark_animal_or_soc(&d))
        {
            return false;
        }
        true
    })
}

fn inherited_on_play(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-079",
    name: "ソルガルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By trashing 1 card in your hand, gain 1 memory.",
                "【アタック時】自分の手札を1枚破棄することで、メモリー+1。",
                "【攻擊時】廢除我方手牌1張，記憶體+1。",
                "【攻击时】可丢弃我方的1张手牌，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 level 3 or lower card with the [Dark Animal] or [SoC] trait from your trash without paying the cost. If [Eiji Nagasumi] is in this Digimon's digivolution cards, add 1 to the level this effect may choose.",
                "【進化時】自分のトラッシュから、特徴に「魔獣型」/「SoC」を持つLv.3以下のカード1枚をコストを支払わずに登場できる。このデジモンの進化元に「永住瑛士」があるなら、この効果で選べるLv.+1。",
                "【進化時】從我方廢卡區中，1張擁有「魔獸型」/「SoC」特徵Lv.3以下的卡片不需耗費消耗值即可登場。若此數碼寶貝的進化元中有「永住瑛士」，使用此效果可以選擇的Lv.+1。",
                "【进化时】可以从我方的废弃区中，不支付费用登场1张拥有“魔兽型”/“SoC”特征且等级不高于Lv.3的卡牌。若此数码宝贝的进化源中存在“永住瑛士”，则通过此效果可以选择的Lv.+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play a card with the [Dark Animal] or [SoC] trait, you may unsuspend this Digimon.",
                "【自分のターン】［ターンに1回］特徴に「魔獣型」/「SoC」を持つ自分のカードが登場したとき、このデジモンをアクティブにできる。",
                "【我方回合】［每回合1次］我方擁有「魔獸型」/「SoC」特徵的卡片登場時，此數碼寶貝可置為活動狀態。",
                "【我方的回合】[每回合1次]当我方拥有“魔兽型”/“SoC”特征的卡牌登场时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(inherited_on_play_trigger)),
                run: |ctx| inherited_on_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "ルガルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static EIJI: CardDef = CardDef {
        number: "BT14-087",
        name: "永住瑛士",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Dark Animal] in the trash — playable only when the cap is raised to 4 (Eiji present).
    static DA4: CardDef = CardDef {
        number: "T-DA4",
        name: "Darkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with Eiji in dvc: the Lv.4 [Dark Animal] in trash is playable (cap = 4).
    #[test]
    fn digivolving_eiji_raises_cap_to_four() {
        let reg = Registry::new(vec![&CARD, &SRC4, &EIJI, &DA4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        // Source Loogarmon over Eiji (Eiji is a digivolution card) → cap raised to 4.
        g.players[0].battle.push(inst(1, &["BT14-087", "T-SRC4"]));
        g.players[0].hand = vec!["BT14-079".into()];
        g.players[0].deck = vec!["T-SRC4".into(); 3];
        g.players[0].trash = vec!["T-DA4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DA4")),
            "the Lv.4 [Dark Animal] was played for free (Eiji raised the cap to 4)"
        );
    }

    // [When Attacking]: trash 1 hand card → gain 1 memory.
    #[test]
    fn when_attacking_trashes_hand_gains_memory() {
        let reg = Registry::new(vec![&CARD, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-079"]));
        g.players[0].hand = vec!["T-SRC4".into()];
        g.players[1].security = vec![];
        g.players[1].deck = vec!["T-SRC4".into(); 2];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SRC4"),
            "1 hand card trashed"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before + 1,
            "gained 1 memory from the trash cost"
        );
    }

    static HOST: CardDef = CardDef {
        number: "T-HOST79",
        name: "Hostmon79",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // Inherited [Your Turn][OPT]: playing a [Dark Animal] card while suspended → may unsuspend self.
    #[test]
    fn inherited_may_unsuspend_when_playing_dark_animal() {
        let reg = Registry::new(vec![&CARD, &HOST, &DA4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // Soloogarmon buried under a top Digimon that's suspended — the inherited reactor is live.
        g.players[0].battle.push(inst(1, &["BT14-079", "T-HOST79"]));
        g.players[0].battle[0].suspended = true;
        g.players[0].hand = vec!["T-DA4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle[0].suspended,
            "the inherited reactor unsuspended the carrier"
        );
    }
    #[test]
    fn self_gate_active_choice_spends_only_when_accepted() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(CARD.level, CardNumber::new(5));
        assert_eq!(crate::cards::card_bt14_080::CARD.level, CardNumber::new(6));
        assert!(
            crate::cards::card_bt14_080::CARD
                .colors
                .contains(&Color::Purple)
        );
        assert!(
            crate::cards::card_bt14_071::CARD
                .traits
                .contains(&crate::TypeTrait::DARK_ANIMAL)
        );
        for (suspended, accept_first) in
            [(false, true), (false, false), (true, true), (true, false)]
        {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = 10;
            game.next_iid = 100;
            game.players[0].battle.push(self_gate_instance(
                1,
                &["BT14-079", "BT14-080"],
                suspended,
            ));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST1-03"], false));
            game.players[0].hand = vec!["BT14-071".into(); 2];

            let mut engine = Engine::new(game, &registry);
            for index in 0..2 {
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand { player: 0, idx: 0 }),
                );
                let mut gates = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real card pause").clone();
                    let answer = if decision.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        gates += 1;
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(decision.prompt.source.as_deref(), Some("BT14-080"));
                        assert_eq!(decision.prompt.inherited_from.as_deref(), Some("BT14-079"));
                        assert!(matches!(
                            decision.kind.selection_kind(),
                            DecisionKind::YesNo | DecisionKind::Confirm
                        ));
                        Answer::Bool(index != 0 || accept_first)
                    } else {
                        match decision.kind.selection_kind() {
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }

                            other => panic!("unexpected formal card choice: {other:?}"),
                        }
                    };
                    result = self_gate_answer(&mut engine, &registry, answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(
                    gates,
                    if index == 0 || !accept_first { 1 } else { 0 },
                    "declining preserves the OPT; accepting spends it even when already active"
                );
                assert_eq!(engine.game().turn, 0);
                assert_eq!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .filter(
                            |instance| instance.stack_top().map(String::as_str) == Some("BT14-071")
                        )
                        .count(),
                    index + 1
                );
                assert_eq!(engine.game().memory, 10 - 3 * (index as i32 + 1));
                let carrier = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("original carrier remains");
                assert_eq!(carrier.suspended, index == 0 && suspended && !accept_first);
                assert_eq!(carrier.stack_top().map(String::as_str), Some("BT14-080"));
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 2 && !instance.suspended)
                );
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed action before idle restore");
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_first || index == 1 && suspended && !accept_first));
            }
        }
    }
}
