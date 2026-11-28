//! BT25-014 Meramon（メラモン） — digimon / red / Lv.4 / DP 5000 / play 4 / Champion / Data / [Flame]·[Iliad]·[TS].
//! Digivolve: colors red; cost 2; level 3.
//! Effect: [特殊進化] 〔進化〕特徴「火炎型」/「TS」を持つLv.3:コスト2
//! 【メイン】[ターン1回]自分の手札から、特徴「火炎型」/「TS」を持つカード1枚を破棄することで、DP4000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、≪2ドロー≫。
//! Inherited: 【アタック時】DP4000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_014::COST_PICK;
use crate::decision::prompt::catalog::bt25_014::DELETE_PICK;
use crate::decision::prompt::catalog::bt25_014::MAIN_GATE;

/// "1 [Flame] or [TS] trait card" — any card type (the [Main] hand-trash cost).
fn flame_or_ts_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt25_014::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt25_014::TRAIT_EXACT_2.matches(&d)
}

/// §15-7-2: the [Main] is offered only while the "by" cost is payable (a matching hand card).
fn main_cost_payable(ctx: &Ctx) -> bool {
    ctx.game
        .own_hand()
        .iter()
        .any(|c| ctx.registry.get(c).is_some_and(flame_or_ts_card))
}

/// `[Main][OPT]`: by trashing 1 [Flame]/[TS] hand card, delete 1 opponent Digimon with ≤4000 DP;
/// if the deletion did NOT actually happen (Q6260), ＜Draw 2＞. No eligible target (Q6258) ⇒
/// "didn't delete" ⇒ ＜Draw 2＞ directly.
static MAIN_TRASH_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| flame_or_ts_card(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        {
            let targets = ctx.all_digimons(
                Filter::opponent_digimon()
                    .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            );
            if targets.is_empty() {
                // Q6258: the cost is still paid; "this effect didn't delete" ⇒ ＜Draw 2＞ directly.
                return Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]));
            }
            let Some(t) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            // Q6259: a candidate exists → the delete pick is mandatory. Q6260: the ＜Draw 2＞ is
            // judged by the ACTUAL deletion, read from the step's report on the post-op board.
            Ok(Outcome::then_sequence(
                vec![Op::Delete { iid: t.clone() }],
                move |_ctx, applied| {
                    Ok(if applied.deleted(t) {
                        Outcome::Nothing
                    } else {
                        Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }])
                    })
                },
            ))
        }
    }),
});

/// Inherited `[When Attacking]`: delete 1 opponent Digimon with ≤4000 DP (mandatory).
fn inherited_when_attacking_delete(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(t) => Outcome::Sequence(vec![Op::Delete { iid: t }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT25-014",
    name: "メラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Flame]/[TS] trait: Cost 2 (an OR → two lines).
        DigivolveReq {
            level: Some(3),
            traits: &["火炎型"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::FLAME,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Delete 1 of your opponent's Digimon with 4000 DP or less.",
                "【アタック時】DP4000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】消滅對方1隻DP值4000以下的數碼寶貝。",
                "【攻击时】消灭对方1只DP不高于4000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターン1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] By trashing 1 [Flame] or [TS] trait card from your hand, delete 1 of your opponent's Digimon with 4000 DP or less. If this effect didn't delete, ＜Draw 2＞.",
                "【メイン】[ターン1回]自分の手札から、特徴「火炎型」/「TS」を持つカード1枚を破棄することで、DP4000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、≪2ドロー≫。",
                "【主要】［每回合1次］從我方手牌中，廢除1張擁有「火焰型」/「TS」特徵的卡片，並消滅對方1隻DP值4000以下的數碼寶貝。若以此效果沒有消滅，《2抽》。",
                "【主要】[每回合1次]可从我方的手牌中，丢弃1张拥有“火炎型”/“TS”特征的卡牌，并消灭对方1只DP不高于4000的数码宝贝。若通过此效果没有消灭，则《抽2张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(main_cost_payable)),
                stages: &MAIN_TRASH_DELETE_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FLAMECARD: CardDef = CardDef {
        number: "T-FLC",
        name: "Flamecardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::FLAME],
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
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A ≤4000 DP Digimon that can't be deleted by effects — the Q6260 prevented-deletion target.
    static IMMUNE: CardDef = CardDef {
        number: "T-IMM",
        name: "Immunemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::DeletionByEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // [Main]: trash the [Flame] hand card, delete the ≤4000 DP opponent Digimon; the 7000 DP one
    // is never offered; NO draw (the effect deleted — the continuation read `deleted(20)`).
    #[test]
    fn main_deletes_low_dp_no_draw() {
        let reg = Registry::new(vec![&CARD, &FLAMECARD, &SMALL, &BIG, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-014"], false));
        g.players[0].hand = vec!["T-FLC".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        g.players[1].battle.push(inst(20, &["T-SMALL"], false));
        g.players[1].battle.push(inst(21, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![20], "only the ≤4000 DP Digimon is a target");
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-FLC"),
            "the cost was trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the ≤4000 DP target died"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the 7000 DP one survived"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "no ＜Draw 2＞ — the effect deleted"
        );
    }

    // Q6258 + "didn't delete": with no ≤4000 DP target the cost is still paid and ＜Draw 2＞ fires.
    #[test]
    fn main_without_target_draws_two() {
        let reg = Registry::new(vec![&CARD, &FLAMECARD, &BIG, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-014"], false));
        g.players[0].hand = vec!["T-FLC".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        g.players[1].battle.push(inst(21, &["T-BIG"], false)); // only a 7000 DP Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-FLC"),
            "the cost was still paid"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "＜Draw 2＞ — this effect didn't delete (Q6258)"
        );
    }

    // Q6260: choosing a deletion-immune ≤4000 DP target — the delete is prevented, the
    // continuation reads `deleted(20) == false` on the post-op board, and ＜Draw 2＞ fires.
    #[test]
    fn q6260_prevented_deletion_draws_two() {
        let reg = Registry::new(vec![&CARD, &FLAMECARD, &IMMUNE, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-014"], false));
        g.players[0].hand = vec!["T-FLC".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        g.players[1].battle.push(inst(20, &["T-IMM"], false)); // 3000 DP, effect-delete immune
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the immune target survived the delete"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "Q6260: the prevented deletion satisfies \"didn't delete\" — ＜Draw 2＞"
        );
    }

    // §15-7-2 + OPT: not offered without a [Flame]/[TS] hand card; not offered twice a turn.
    #[test]
    fn main_gating_cost_and_opt() {
        let reg = Registry::new(vec![&CARD, &FLAMECARD, &SMALL, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-014"], false));
        g.players[0].hand = vec!["T-PLAIN".into()]; // no [Flame]/[TS] card
        g.players[1].battle.push(inst(20, &["T-SMALL"], false));
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "§15-7-2: the unpayable cost blocks the activation"
        );
        // Payable → offered; after one activation the OPT cap blocks a second.
        g.players[0].hand = vec!["T-FLC".into(), "T-FLC".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "first activation deleted"
        );
        let reg2 = Registry::new(vec![&CARD, &FLAMECARD, &SMALL, &PLAIN]);
        assert!(
            !crate::legal_actions(c, &reg2)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "[Once Per Turn]: no second activation this turn"
        );
    }

    // Inherited [When Attacking]: the buried Meramon's box deletes a ≤4000 DP opponent Digimon
    // when the carrier attacks.
    #[test]
    fn inherited_when_attacking_deletes() {
        let reg = Registry::new(vec![&CARD, &BIG, &SMALL]);
        let mut g = base();
        // A Lv.5 host carrying Meramon as a digivolution card; attack a SUSPENDED target.
        g.players[0]
            .battle
            .push(inst(1, &["BT25-014", "T-BIG"], false));
        g.players[1].battle.push(inst(20, &["T-SMALL"], true)); // suspended (§11-2-7-1) — 4000 DP
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the ≤4000 DP Digimon was deleted by the inherited [When Attacking] box"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker survived"
        );
    }

    // Static shape: the red base line + the [Flame]/[TS] OR special lines; one [Main] box + the
    // inherited box (no survival marker,).
    #[test]
    fn static_shape() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["火炎型"] && r.level == Some(3) && r.cost == 2),
            "[Flame]/[TS] is an OR — its own colour-free line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(3) && r.cost == 2)
        );
        assert!(flame_or_ts_card(LiveCard::loose(&FLAMECARD)));
        assert!(!flame_or_ts_card(LiveCard::loose(&PLAIN)));
        let main_box = CARD.effects.first().expect("main box");
        assert!((main_box.uses_per_turn == 1), "[Main] is [Once Per Turn]");
        assert!(
            main_box.condition.is_some(),
            "§15-7-2 cost-payable condition"
        );
        assert_eq!(CARD.effects.len(), 2, "one [Main] box, one inherited box");
    }
}
