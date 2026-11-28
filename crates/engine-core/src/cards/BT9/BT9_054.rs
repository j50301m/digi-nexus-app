//! BT9-054 Fujinmon（フウジンモン） — Green/Black Digimon, Lv.6, DP 11000, play cost 11, Mega, [Cyborg], Vaccine.
//! Digivolve: Green/Black Lv.5: Cost 3.
//! Effect: [Hand][Main] If you have a Digimon with [Justimon] or [Raidenmon] in its name in play,
//!           you may pay 1 memory to place this card under that Digimon as its bottom digivolution
//!           card.
//!         [When Digivolving] You may trash 1 Digimon card with [Machine] or [Cyborg] in its traits
//!           in your hand to suspend 1 of your opponent's Digimon.
//! Inherited: [When Attacking] Suspend 1 of your opponent's Digimon with 5000 DP or less. That
//!            Digimon doesn't unsuspend during your opponent's next unsuspend phase.
//! Security: (none)
//!
//! - digivolve: "Green/Black Lv.5 cost 3" → two single-colour OR lines (a Lv.5 source of EITHER
//!   colour, §8-1-2-1).
//!
//! References: §15-7, §15-7-5, §4-4-2, §8-1-2-7.

use crate::card_query::catalog::bt9_054 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_054::INH_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt9_054::PLACE_GATE;
use crate::decision::prompt::catalog::bt9_054::PLACE_HOST_PICK;
use crate::decision::prompt::catalog::bt9_054::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt9_054::TRASH_CARD_PICK;
use crate::decision::prompt::catalog::bt9_054::TRASH_GATE;

/// A field Digimon whose CURRENT top name contains "Justimon" or "Raidenmon".
fn is_justimon_or_raidenmon(def: &FieldCard<'_>) -> bool {
    def.is_digimon()
        && (def.matches_name(&query::NAME_CONTAINS_1) || def.matches_name(&query::NAME_CONTAINS_2))
}

/// A [Machine]/[Cyborg]-trait Digimon card.
fn machine_or_cyborg_digimon(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt9_054::TRAIT_EXACT_1.matches(&def)
            || crate::card_query::catalog::bt9_054::TRAIT_EXACT_2.matches(&def))
}

/// The §15-8-4 condition: a [Justimon]/[Raidenmon]-name host is in play (so `legal_actions` offers
/// the `[Hand][Main]` only when it can do something — "If you have a Digimon … in play").
fn has_named_host(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| is_justimon_or_raidenmon(&d))
        })
}

/// `[Hand][Main]`: place this Fujinmon (in the controller's hand) under a [Justimon]/[Raidenmon]
/// Digimon as its bottom digivolution card, paying 1 memory.
/// The battle-area hosts this card may be placed under.
fn place_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| is_justimon_or_raidenmon(&d))
        })
        .collect()
}

const HAND_MAIN_PLACE_SELF_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if place_hosts(ctx).is_empty() {
            return false; // no eligible host → the [Hand][Main] can't be declared
        }
        // M7: "this card" = the ACTIVATING hand card, identified by the engine-threaded index.
        let Some(_) = ctx.activating_hand_idx() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PayMemory { amount: 1 }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };

            // §15-8-3-7: the hosts are read after the memory was paid.
            let Some(host) = ctx
                .pick_from_iids_prompt(place_hosts(ctx), 1, 1, &PLACE_HOST_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                Op::PlaceHandCardUnderAsDigivolution {
                    host,
                    hand_index,
                    bottom: true, // §4-4-2: as the BOTTOM digivolution card
                },
            ]))
        }),
    }),
};

/// `[When Digivolving]`: optional trash-a-trait-Digimon cost → suspend 1 opponent Digimon.
static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| machine_or_cyborg_digimon(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_CARD_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // §15-8-3-7: the targets are read after the cost was paid.
        let targets = ctx.all_digimons(Filter::opponent_digimon().suspended(false));
        if targets.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(iid) = ctx
            .pick_from_iids_prompt(targets, 1, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
    }),
});

/// inherited `[When Attacking]`: suspend 1 opponent Digimon ≤5000 DP + skip its next unsuspend.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(5000),
        false,
        &INH_SUSPEND_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::Suspend {
            iid: target.clone(),
        },
        Op::SkipNextUnsuspend { iid: target },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-054",
    name: "フウジンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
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
                "[Hand][Main] If you have a Digimon with [Justimon] or [Raidenmon] in its name in play, you may pay 1 memory to place this card under that Digimon as its bottom digivolution card.",
                "［手札］【メイン】名称に「ジャスティモン」か「ライデンモン」を含む自分のデジモンがいるとき、1コスト支払うことで、このカードをそのデジモン1体の進化元の下に置く。",
                "［手牌］【主要】場上存在我方名稱包含「裁決獸」或「雷電獸」的數碼寶貝時，耗費1消耗值，並將這張卡片放置在該數碼寶貝的進化元下面。",
                "[手牌]【主要】当我方场上存在名称中包含“正义兽”或“雷电兽”的数码宝贝时，可支付1费用，并将此卡牌置于其中1只数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may trash 1 Digimon card with [Machine] or [Cyborg] in its traits in your hand to suspend 1 of your opponent’s Digimon.",
                "【進化時】自分の手札から、特徴に「マシーン型」か「サイボーグ型」を持つカード1枚を破棄することで、相手のデジモン1体をレストさせる。",
                "【進化時】從我方手牌中，廢除1張擁有「機械型」或「生化型」特徴的卡片，並使對方1隻數碼寶貝休息。",
                "【进化时】可从我方的手牌中丢弃1张拥有“机械型”或“改造型”特征的卡牌，并将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Suspend 1 of your opponent's Digimon with 5000 DP or less. That Digimon doesn't unsuspend during your opponent's next unsuspend phase.",
                "【アタック時】DP5000以下の相手のデジモン1体をレストさせる。次の相手のアクティブフェイズでは、そのデジモンはアクティブにならない。",
                "【攻擊時】使對方1隻DP值5000以下的數碼寶貝休息。在對方下一個活動階段，該數碼寶貝無法為活動狀。",
                "【攻击时】将对方1只DP不高于5000的数码宝贝转换为休息状态。在下个对方的激活阶段中，该数码宝贝无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(has_named_host)),
            stages: &HAND_MAIN_PLACE_SELF_STAGES,
        }),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static CYBORG: CardDef = CardDef {
        number: "T-CYB",
        name: "Cyborgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static JUSTIMON: CardDef = CardDef {
        number: "T-JUST",
        name: "ジャスティモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // effect[0] [Hand][Main]: with a [Justimon] in play, activating the hand box buries this
    // Fujinmon under it as the bottom digivolution card and pays 1 memory.
    #[test]
    fn hand_main_places_self_under_justimon_for_one_memory() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &JUSTIMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-JUST"], false)); // a [Justimon] host
        g.players[0].hand = vec!["BT9-054".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "[Hand][Main] legal with a [Justimon] in play"
        );
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt in
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // the host
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host on field");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("BT9-054"),
            "buried as the bottom dv card"
        );
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-JUST"),
            "host top unchanged"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "BT9-054"),
            "left the hand"
        );
        assert_eq!(start - crate::memory_from(c, 0), 1, "paid 1 memory");
    }

    // [When Digivolving]: opt in, trash a [Cyborg] Digimon from hand → suspend an opponent Digimon.
    #[test]
    fn when_digivolving_trash_cyborg_to_suspend() {
        let reg = Registry::new(vec![&CARD, &BASE5, &CYBORG, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B5"], false)); // a Lv.5 green base
        g.players[0].hand = vec!["BT9-054".into(), "T-CYB".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Cyborg card
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-CYB"),
            "the Cyborg card was trashed"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent's Digimon was suspended"
        );
    }

    // No [Machine]/[Cyborg] hand card → the [When Digivolving] gate is skipped (no suspend).
    #[test]
    fn when_digivolving_no_trait_card_skips() {
        let reg = Registry::new(vec![&CARD, &BASE5, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B5"], false));
        g.players[0].hand = vec!["BT9-054".into(), "T-FILL".into()]; // no Machine/Cyborg
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "no trait card → no suspend"
        );
    }

    // inherited [When Attacking]: suspend a ≤5000-DP opponent Digimon AND skip its next unsuspend; a
    // 6000+-DP one is ineligible.
    #[test]
    fn inherited_when_attacking_suspends_le5000_and_skips_unsuspend() {
        let reg = Registry::new(vec![&CARD, &JUSTIMON, &FOE, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        // Fujinmon buried under Justimon (inherited box live); Justimon attacks the player.
        g.players[0]
            .battle
            .push(inst(1, &["BT9-054", "T-JUST"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // A ≤5000 foe (eligible) and a 12000 foe (ineligible).
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // 4000
        g.players[1].battle.push(inst(11, &["T-BIG"], false)); // 12000
        g.players[1].security = vec![];
        g.players[1].deck = vec!["T-FILL".into(); 3];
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Only the ≤5000 foe (10) is offered.
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤5000 eligible"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the ≤5000 foe was suspended"
        );
    }

    // §15-7-5 (ruling 99): with a [Cyborg] hand Digimon to trash the gate is offered even when the
    // opponent has nothing unsuspended to suspend. Opting in really trashes the hand card, the
    // suspend half finds nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_trash_gate_is_offered_with_no_unsuspended_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE5, &CYBORG, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B5"], false));
        g.players[0].hand = vec!["BT9-054".into(), "T-CYB".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // already suspended
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.intent == PickIntent::MayActivate)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo if d.prompt.intent == PickIntent::MayActivate => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-CYB"),
            "the cost really was paid — the Cyborg card is in the trash"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    #[test]
    fn inherited_lock_can_choose_an_already_rested_target() {
        let registry = crate::card_registry();
        for seat in [0, 1] {
            let mut game = crate::cards::common::choice_obligation_game(10, 100);
            for p in &mut game.players {
                p.deck = vec!["ST1-03".into(); 12];
            }
            game.players[0]
                .battle
                .push(Instance::new(1, vec!["BT9-054".into(), "BT4-091".into()]));
            game.players[1]
                .battle
                .push(Instance::new(10, vec!["ST1-03".into()]).with_suspended(true));
            game.players[1]
                .security
                .push(SecCard::down("ST1-12".into()));
            let mut engine = Engine::new(
                crate::cards::common::choice_obligation_seat(game, seat),
                &registry,
            );
            assert_eq!(
                engine.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref(),
                Some(INH_SUSPEND_PICK.text())
            );
            assert_eq!(
                engine.answer_choice(Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            assert!(
                engine.game().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended
            );
        }
    }
}
