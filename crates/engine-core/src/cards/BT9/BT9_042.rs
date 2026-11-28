//! BT9-042 Raijinmon（ライジンモン） — Yellow/Black Digimon, Lv.6, DP 11000, play cost 11, Mega, [Cyborg], Virus.
//! Digivolve: Yellow/Black Lv.5: Cost 3.
//! Effect: [Hand][Main] If you have a Digimon in play with [Justimon] or [Raidenmon] in its name,
//!           you may pay 1 memory to place this card under that Digimon as its bottom digivolution
//!           card.
//!         [When Digivolving] You may trash 1 Digimon card with [Machine] or [Cyborg] in its traits
//!           in your hand to have 1 of your opponent's Digimon get -4000 DP for the turn.
//! Inherited: [When Attacking] 1 of your opponent's Digimon gets -4000 DP for the turn.
//! Security: (none)
//!
//! - digivolve: "Yellow/Black Lv.5 cost 3" → two single-colour OR lines (a Lv.5 source of EITHER
//!   colour, §8-1-2-1).
//!
//! References: §15-7, §15-7-5, §4-4-2, §8-1-2-7.

use crate::card_query::catalog::bt9_042 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_042::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt9_042::PLACE_GATE;
use crate::decision::prompt::catalog::bt9_042::PLACE_HOST_PICK;
use crate::decision::prompt::catalog::bt9_042::TRASH_CARD_PICK;
use crate::decision::prompt::catalog::bt9_042::TRASH_GATE;

/// A field Digimon whose CURRENT top name contains "Justimon" or "Raidenmon".
fn is_justimon_or_raidenmon(def: &FieldCard<'_>) -> bool {
    def.is_digimon()
        && (def.matches_name(&query::NAME_CONTAINS_1) || def.matches_name(&query::NAME_CONTAINS_2))
}

/// A [Machine]/[Cyborg]-trait Digimon card.
fn machine_or_cyborg_digimon(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt9_042::TRAIT_EXACT_1.matches(&def)
            || crate::card_query::catalog::bt9_042::TRAIT_EXACT_2.matches(&def))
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

/// `[Hand][Main]`: place this Raijinmon (in the controller's hand) under a [Justimon]/[Raidenmon]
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
        // M7: "this card" = the ACTIVATING hand card — the engine threads its hand index in
        // (precise even with two copies in hand), so no fragile name lookup. No-op if absent (defensive).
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

/// `[When Digivolving]`: optional trash-a-trait-Digimon cost → 1 opponent -4000 DP.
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
        let targets = ctx.all_digimons(Filter::opponent_digimon());
        if targets.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(iid) = ctx
            .pick_from_iids_prompt(targets, 1, 1, &DEBUFF_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -4000,
            duration: Duration::ThisTurn,
        }]))
    }),
});

/// inherited `[When Attacking]`: 1 opponent Digimon -4000 DP for the turn.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DEBUFF_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid,
        delta: -4000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-042",
    name: "ライジンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
                "[When Attacking] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【アタック時】このターンの間、相手のデジモン1体をDP-4000。",
                "【攻擊時】此回合內，對方1隻數碼寶貝的DP值-4000。",
                "【攻击时】本回合中，对方1只数码宝贝的DP-4000。",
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
                "[Hand][Main] If you have a Digimon in play with [Justimon] or [Raidenmon] in its name, you may pay 1 memory to place this card under that Digimon as its bottom digivolution card.",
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
                "[When Digivolving] You may trash 1 Digimon card with [Machine] or [Cyborg] in its traits in your hand to have 1 of your opponent’s Digimon get -4000 DP for the turn.",
                "【進化時】自分の手札から、特徴に「マシーン型」か「サイボーグ型」を持つカード1枚を破棄することで、このターンの間、相手のデジモン1体をDP-4000。",
                "【進化時】從我方手牌中，廢除1張擁有「機械型」或「生化型」特徴的卡片，在這個回合，對方1隻數碼寶貝的DP值-4000。",
                "【进化时】可从我方的手牌中丢弃1张拥有“机械型”或“改造型”特征的卡牌，本回合中，对方1只数码宝贝的DP-4000。",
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

    static JUSTIMON: CardDef = CardDef {
        number: "T-JUST",
        name: "ジャスティモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // effect[0] [Hand][Main]: with a [Justimon] in play, activating the hand box buries this
    // Raijinmon under it as the bottom digivolution card and pays 1 memory.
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
        g.players[0].battle.push(inst(1, &["T-JUST"])); // a [Justimon] host
        g.players[0].hand = vec!["BT9-042".into()];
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
            Some("BT9-042"),
            "buried as the bottom dv card"
        );
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-JUST"),
            "host top unchanged"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "BT9-042"),
            "left the hand"
        );
        assert_eq!(start - crate::memory_from(c, 0), 1, "paid 1 memory");
    }

    // [When Digivolving]: opt in, trash a [Cyborg] Digimon from hand → an opponent Digimon -4000 DP.
    #[test]
    fn when_digivolving_trash_cyborg_for_minus_4000() {
        let reg = Registry::new(vec![&CARD, &BASE5, &CYBORG, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B5"])); // a Lv.5 yellow base
        g.players[0].hand = vec!["BT9-042".into(), "T-CYB".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"])); // 13000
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
        assert_eq!(crate::effective_dp(c, &reg, 10), 9000, "13000 - 4000");
    }

    // No [Machine]/[Cyborg] hand card: the [When Digivolving] gate is skipped.
    #[test]
    fn when_digivolving_no_trait_card_skips() {
        let reg = Registry::new(vec![&CARD, &BASE5, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].hand = vec!["BT9-042".into(), "T-FILL".into()]; // no Machine/Cyborg
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(gates, 0, "no trait card → no [When Digivolving] gate");
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            13000,
            "DP unchanged"
        );
    }

    // inherited [When Attacking]: 1 opponent Digimon -4000 DP for the turn.
    #[test]
    fn inherited_when_attacking_minus_4000() {
        let reg = Registry::new(vec![&CARD, &JUSTIMON, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        // Raijinmon buried under Justimon (inherited box live); Justimon attacks the player.
        g.players[0].battle.push(inst(1, &["BT9-042", "T-JUST"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            9000,
            "13000 - 4000"
        );
    }

    // §15-7-5 (ruling 99): with a [Cyborg] hand Digimon to trash the gate is offered even when the
    // opponent has no Digimon to debuff. Opting in really trashes the hand card, the debuff half
    // finds nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_trash_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &BASE5, &CYBORG, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].hand = vec!["BT9-042".into(), "T-CYB".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        // the opponent's board is empty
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
}
