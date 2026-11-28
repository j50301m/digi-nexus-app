//! BT10-067 Justimon: Critical Arm（ジャスティモン：クリティカルアーム） — Black Digimon, Lv.6, DP 11000, play cost 11, Mega, Vaccine,
//! [Cyborg].
//! Digivolve: Black Lv.5: cost 3.  [Special Digivolution Condition] [Digivolve] 1 if name contains
//! [Justimon].
//! Effect: [When Digivolving] By returning 1 card with [Justimon] in its name other than [Justimon:
//!         Critical Arm] from this Digimon's digivolution cards to its owner's hand, delete 1 of your
//!         opponent's Digimon with a play cost of 9 or less.
//!         [When Attacking] If you have a Tamer in play, this Digimon may digivolve into a Digimon
//!         card with Justimon in its name other than [Justimon: Critical Arm] for a cost of 2,
//!         ignoring its digivolution requirements.
//! Inherited: (none)
//! Security: (none)
//!
//! Boxes:
//!
//! - digivolve: printed Black Lv.5 cost 3 + the special name line "[Digivolve] 1 if name contains
//!   [Justimon]" (`name: Some("ジャスティモン")`, contains, cost 1).
//!
//! References: §15-7.

use crate::card_query::catalog::bt10_067 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_067::DELETE_PICK;
use crate::decision::prompt::catalog::bt10_067::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt10_067::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt10_067::RETURN_CARD_PICK;
use crate::decision::prompt::catalog::bt10_067::RETURN_GATE;

/// A card with [Justimon] in its name that is NOT [Justimon: Critical Arm] (alias-aware contains,
/// excluding this exact card).
fn justimon_not_self(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d) && !query::PRINTED_2.matches(&d)
}

static WHEN_DIGIVOLVING_RETURN_FOR_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnDigivolution {
        host: CostPlacementHost::This,
        accept: |d| justimon_not_self(d),
        prompt: &RETURN_CARD_PICK,
        to_deck_bottom: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // The §15-7 benefit: delete 1 opp Digimon with play cost ≤9 (mandatory if a target
        // exists), chosen on the board the cost left behind.
        let Some(target) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_play_cost(9),
            false,
            &DELETE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
    }),
});

fn when_attacking_digivolve_into_justimon(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If you have a Tamer in play" — scan the controller's battle-area instances.
    let has_tamer = ctx
        .game
        .battle(p)
        .any(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()));
    if !has_tamer {
        return Ok(Outcome::Nothing);
    }
    // Hand [Justimon]-name Digimon cards (≠ self) — the digivolve targets (reqs ignored, fixed cost).
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &me,
            CardZone::Hand,
            &crate::effect_evolution::catalog::bt10_067::IGNORE_ALL.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| justimon_not_self(d),
        )
        .into_iter()
        .map(|i| (i, ctx.game.own_hand()[i].clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_index, _)) = cands.get(j).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::Specified(2),
            requirements: crate::effect_evolution::catalog::bt10_067::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-067",
    name: "ジャスティモン：クリティカルアーム",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 if name contains [Justimon].
        DigivolveReq {
            cost: 1,
            name: Some("ジャスティモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By returning 1 card with [Justimon] in its name other than [Justimon: Critical Arm] from this Digimon's digivolution cards to its owner's hand, delete 1 of your opponent's Digimon with a play cost of 9 or less.",
                "【進化時】このデジモンの進化元から、「ジャスティモン:クリティカルアーム」以外の「ジャスティモン」を含むカード1枚を手札に戻すことで、登場コスト9以下の相手のデジモン1体を消滅させる。",
                "【進化時】從此數碼寶貝的進化元中，將1張「裁決獸:致命臂」以外名稱包含「裁決獸」的卡片放回手牌，並消滅對方1隻登場消耗值9以下的數碼寶貝。",
                "【进化时】可从此数码宝贝的进化源中，将“正义兽：临界武装”以外的1张包含“正义兽”的卡牌放回到手牌中，并消灭对方1只登场费用不高于9的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have a Tamer in play, this Digimon may digivolve into a Digimon card with Justimon in its name other than [Justimon: Critical Arm] for a cost of 2, ignoring its digivolution requirements.",
                "【アタック時】自分のテイマーがいるとき、このデジモンを手札の「ジャスティモン:クリティカルアーム」以外の名称に「ジャスティモン」を含むデジモンカードに進化条件を無視して2コスト支払って進化できる。",
                "【攻擊時】場上存在我方馴獸師時，此數碼寶貝可無視進化條件耗費2消耗值進化為手牌中「裁決獸:致命臂」以外名稱包含「裁決獸」的數碼寶貝卡。",
                "【攻击时】当我方的场上存在驯兽师时，可以无视进化条件，支付2费用将此数码宝贝进化成手牌中“正义兽：临界武装”以外的名称中包含“正义兽”的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_RETURN_FOR_DELETE_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_digivolve_into_justimon(ctx),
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
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP9: CardDef = CardDef {
        number: "T-OPP9",
        name: "Opp9mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(9), // ≤9 → deletable
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: return a [Justimon] under-card → delete an opp Digimon (play cost ≤9).
    #[test]
    fn when_digivolving_returns_justimon_to_delete() {
        let reg = Registry::new(vec![&CARD, &JUSTIMON, &SRC5, &OPP9, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 11;
        g.next_iid = 30;
        // Stack bottom→top: Justimon (a [Justimon]-name under-card), then the digivolve source.
        g.players[0].battle.push(inst(1, &["T-JUST", "T-SRC5"]));
        g.players[0].hand = vec!["BT10-067".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP9"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-JUST"),
            "the [Justimon] under-card returned to hand"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Digimon (cost ≤9) was deleted"
        );
    }

    // [When Attacking]: with a Tamer in play, digivolve into a hand [Justimon] card for cost 2.
    #[test]
    fn when_attacking_digivolves_into_justimon_for_two() {
        let reg = Registry::new(vec![&CARD, &JUSTIMON, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT10-067"])); // attacker
        g.players[0].battle.push(inst(2, &["T-TAM"])); // a Tamer in play
        g.players[0].hand = vec!["T-JUST".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-JUST"),
            "digivolved into the hand [Justimon] card"
        );
        assert_eq!(
            before - crate::memory_from(c, 0),
            2,
            "paid the fixed cost 2"
        );
    }
}
