//! BT9-029 Suijinmon（スイジンモン） — Blue/Black Digimon, Lv.6, DP 11000, play cost 11, Mega, [Machine], Data.
//! Digivolve: Blue/Black Lv.5: Cost 3.
//! Effect: [Hand][Main] If you have a Digimon with [Justimon] or [Raidenmon] in its name in play, you
//!           may pay 1 memory to place this card under that Digimon as its bottom digivolution card.
//!         [When Digivolving] You may trash 1 Digimon card with [Machine] or [Cyborg] in its traits
//!           in your hand to place 1 of your opponent's level 4 or lower Digimon at the bottom of its
//!           owner's deck.
//! Inherited: [When Attacking] Return 1 of your opponent's level 4 or lower Digimon to its owner's
//!           hand.
//! Security: (none)
//!
//! - colours: blue + black (a 2-colour Digimon); the printed cost-area line is a Blue/Black Lv.5 line.
//!
//! References: §15-7, §15-7-5, §4-4-2, §8-1-2-7.

use crate::card_query::catalog::bt9_029 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_029::DECK_PICK;
use crate::decision::prompt::catalog::bt9_029::PLACE_GATE;
use crate::decision::prompt::catalog::bt9_029::PLACE_HOST_PICK;
use crate::decision::prompt::catalog::bt9_029::RETURN_PICK;
use crate::decision::prompt::catalog::bt9_029::TRASH_GATE;
use crate::decision::prompt::catalog::bt9_029::TRASH_PICK;

/// "a Digimon card with [Machine] or [Cyborg] in its traits" — the hand-trash cost filter (the §A7
/// rule-trait view).
fn machine_or_cyborg_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt9_029::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt9_029::TRAIT_EXACT_2.matches(&d))
}

/// A field Digimon whose CURRENT top name contains "Justimon" or "Raidenmon".
fn is_justimon_or_raidenmon(def: &FieldCard<'_>) -> bool {
    def.is_digimon()
        && (def.matches_name(&query::NAME_CONTAINS_1) || def.matches_name(&query::NAME_CONTAINS_2))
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

/// M7 `[Hand][Main]`: place this Suijinmon (the activating hand card) under a
/// [Justimon]/[Raidenmon]-name Digimon as its bottom digivolution card, paying 1 memory.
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
        // "this card" = the activating hand card, identified by the engine-threaded index.
        let Some(_) = ctx.activating_hand_idx() else {
            return false;
        };
        // §15-7 "you may pay 1 memory to …" — labeled yes/no gate, then the host pick.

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

static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| machine_or_cyborg_digimon(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // §15-8-3-7: the targets are read after the cost was paid.
        let deck_targets = ctx.all_digimons(Filter::opponent_digimon().max_level(4));
        if deck_targets.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(target) = ctx
            .pick_from_iids_prompt(deck_targets, 1, 1, &DECK_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
            iid: target,
            top: false,
        }]))
    }),
});

fn inherited_when_attacking_return(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &RETURN_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-029",
    name: "スイジンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::MACHINE],
    effect_texts: &[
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
                "[When Attacking] Return 1 of your opponent’s level 4 or lower Digimon to its owner’s hand.",
                "【アタック時】Lv.4以下の相手のデジモン1体を手札に戻す。",
                "【攻擊時】將對方1隻Lv.4以下的數碼寶貝放回手牌。",
                "【攻击时】将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。",
            ),
        },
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
                "[When Digivolving] You may trash 1 Digimon card with [Machine] or [Cyborg] in its traits in your hand to place 1 of your opponent’s level 4 or lower Digimon at the bottom of its owner's deck.",
                "【進化時】自分の手札から、特徴に「マシーン型」か「サイボーグ型」を持つカード1枚を破棄することで、Lv.4以下の相手のデジモン1体をデッキの下に戻す。",
                "【進化時】從我方手牌中，廢除1張擁有「機械型」或「生化型」特徴的卡片，將對方1隻Lv.4以下的數碼寶貝放回卡組下面。",
                "【进化时】可从我方手牌中丢弃1张拥有“机械型”或“改造型”特征的卡牌，并将对方1只等级不高于Lv.4的数码宝贝放回到其卡组最下方。",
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
                run: |ctx| inherited_when_attacking_return(ctx),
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
        colors: &[Color::Blue, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static MACHINE_HAND: CardDef = CardDef {
        number: "T-MCH",
        name: "Machinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    // A [Justimon]-name field Digimon — the M7 [Hand][Main] host.
    static JUSTIMON: CardDef = CardDef {
        number: "T-JUST",
        name: "ジャスティモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A 5000 carrier so the buried Suijinmon (inherited box) sits in a real attacking stack.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: trash a [Machine] hand Digimon → place an opponent Lv.4 at the deck bottom.
    #[test]
    fn digivolving_trashes_machine_to_deck_bottom_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE5, &MACHINE_HAND, &LV4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-B5"])); // Lv.5 base
        g.players[0].hand = vec!["BT9-029".into(), "T-MCH".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(stack_of(10, &["T-L4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Machine hand card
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Lv.4 left the field"
        );
        assert!(
            c.players[1].deck.iter().any(|x| x == "T-L4"),
            "placed at the bottom of opp deck"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MCH"),
            "the Machine hand card was trashed"
        );
    }

    // §15-7-5 (ruling 99): with a [Machine] hand Digimon to trash the gate is offered even when the
    // only opponent Digimon is out of the ≤4 scope. Opting in really trashes the hand card, the
    // deck-bottom half finds nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_trash_gate_is_offered_with_only_out_of_range_targets() {
        let reg = Registry::new(vec![&CARD, &BASE5, &MACHINE_HAND, &LV5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-B5"]));
        g.players[0].hand = vec!["BT9-029".into(), "T-MCH".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-L5"])); // level 5 — never a target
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
            c.players[0].trash.iter().any(|x| x == "T-MCH"),
            "the cost really was paid — the Machine hand card is in the trash"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 opponent is untouched"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // inherited [When Attacking]: the carrier attacks → return an opponent Lv.4 to its owner's hand.
    #[test]
    fn inherited_when_attacking_returns_lv4() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &LV4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["BT9-029", "T-CAR"])); // carrier over buried Suijinmon
        g.players[1].battle.push(stack_of(10, &["T-L4"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.4 opponent bounced on attack"
        );
    }

    // M7 [Hand][Main]: with a [Justimon] in play, activating the hand box buries this Suijinmon
    // under it as the bottom digivolution card and pays 1 memory. Without a host it's NOT legal.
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
        g.players[0].battle.push(stack_of(1, &["T-JUST"])); // a [Justimon] host
        g.players[0].hand = vec!["BT9-029".into()];
        // Only legal with a host present.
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
            Some("BT9-029"),
            "buried as the bottom dv card"
        );
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-JUST"),
            "host top unchanged"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "BT9-029"),
            "left the hand"
        );
        assert_eq!(start - crate::memory_from(c, 0), 1, "paid 1 memory");
    }

    // M7 [Hand][Main]: with NO [Justimon]/[Raidenmon] in play the box is not a legal action.
    #[test]
    fn hand_main_not_legal_without_named_host() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-L4"])); // a plain Digimon — not a named host
        g.players[0].hand = vec!["BT9-029".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "[Hand][Main] not legal without a [Justimon]/[Raidenmon] host"
        );
    }
}
