//! BT24-055 Ginryumon（ギンリュウモン） — Digimon / Black·Green / Lv.4 / DP 4000 / play 4 / Champion / Vaccine /
//!   [Beast Dragon]/[X Antibody]/[DigiPolice]/[SEEKERS].
//! Digivolve: Black/Green Lv.3: Cost 3 (§4-24 dual colour = two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DigiPolice]/[SEEKERS] trait: Cost 2
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] By placing 1 [Shuu Yulin] from your hand as this Digimon's bottom
//!     digivolution card, your opponent's ＜De-Digivolve＞ effects don't affect 1 of your
//!     [DigiPolice] or [SEEKERS] trait Digimon until their turn ends.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon suspends, suspend 1 of your opponent's Digimon
//!     or Tamers with as high or lower a play cost as this Digimon.
//! [Security] (none)
//! (no official Q&A)
//!
//! References: §15-7, §15-7-5, §4-4-2, §8-1-2-7.

use crate::card_query::catalog::bt24_055 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_055::PLACE_GATE;
use crate::decision::prompt::catalog::bt24_055::PLACE_PICK;
use crate::decision::prompt::catalog::bt24_055::PROTECT_PICK;
use crate::decision::prompt::catalog::bt24_055::SUSPEND_PICK;

/// A [DigiPolice] OR [SEEKERS] trait Digimon (the OR the AND-only `Filter` can't express).
fn digipolice_or_seekers(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt24_055::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt24_055::TRAIT_EXACT_2.matches(&d)
}

/// The benefit pool: your [DigiPolice]/[SEEKERS] Digimon (self qualifies — it has both traits).
fn protect_targets(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| digipolice_or_seekers(&d))
        })
        .collect()
}

/// `[On Play]`/`[When Digivolving]`: by placing 1 hand [Shuu Yulin] under self (bottom), 1 of your
/// [DigiPolice]/[SEEKERS] Digimon is unaffected by the opponent's ＜De-Digivolve＞ until their turn
/// ends.
static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: |d| query::NAME_EXACT_1.matches(&d),
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let targets = protect_targets(ctx);
            if targets.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &PROTECT_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::GrantImmunity {
                targets: vec![target],
                immunity: Immunity::DeDigivolveByOpponentEffects,
                duration: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

/// Inherited `[All Turns][OPT]` `When::WhenSuspended` (self): suspend 1 opponent Digimon-or-Tamer
/// with a play cost at most this Digimon's (the BT24-054 twin box).
fn on_self_suspend(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|member| Some(member.iid.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing); // "this Digimon" — the broadcast scoped to self
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Ruling 56 / Q843: the yardstick and the candidates must both HAVE a play cost. With no
    // yardstick there is no "play cost N or less" to satisfy, and a cost-less candidate is outside
    // the play-cost order rather than at 0.
    let my_cost = ctx.game.effective_play_cost(ctx.registry, &me);
    if !my_cost.exists() {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<Iid> = opponent_digimon_or_tamer(ctx)
        .into_iter()
        .filter(|i| {
            ctx.game
                .effective_play_cost(ctx.registry, i)
                .matches(|c| c <= my_cost)
        })
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-055",
    name: "ギンリュウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // §4-24 dual colour = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[DigiPolice]/[SEEKERS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["デジ対"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["シーカーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST_DRAGON,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::DIGIPOLICE,
        crate::TypeTrait::SEEKERS,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 [Shuu Yulin] from your hand as this Digimon's bottom digivolution card, your opponent's ＜De-Digivolve＞ effects don't affect 1 of your [DigiPolice] or [SEEKERS] trait Digimon until their turn ends.",
                "【登場時】【進化時】自分の手札から、「徐月鈴」1枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、特徴に「デジ対」/「シーカーズ」を持つ自分のデジモン1体は相手の≪退化≫の効果を受けない。",
                "【登場時】【進化時】從我方手牌中，將1張「徐月鈴」放置在此數碼寶貝的進化元下面，在對方回合結束前，我方1隻擁有「數對」/「追尋者」特徵的數碼寶貝不受對方的《退化》效果影響。",
                "【登场时】【进化时】可从我方的手牌中，将1张“徐月铃”置于此数码宝贝的进化源最下方，直到对方的回合结束为止，我方1只拥有“数码部队”/“SEEKERS”特征的数码宝贝不受到对方的《退化》效果影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon suspends, suspend 1 of your opponent's Digimon or Tamers with as high or lower a play cost as this Digimon.",
                "【お互いのターン】[ターンに1回]このデジモンがレストしたとき、このデジモンの登場コスト以下の相手のデジモン/テイマー1体をレストさせる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，使對方1隻登場消耗值小於等於此數碼寶貝的數碼寶貝/馴獸師休息。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，将对方1只登场费用不高于此数码宝贝登场费用的数码宝贝/驯兽师转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_self_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_target_public_attack_keeps_the_inherited_cost_cap() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            game.players[owner].battle = vec![witness::instance(1, &["BT24-055", "BT25-056"])];
            let mut expensive = witness::instance(12, &["BT21-101"]);
            expensive.suspended = true;
            game.players[1 - owner].battle.push(expensive);
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Player,
                },
            );
            assert_eq!(
                witness::default_pending_order(&mut engine, &registry, step),
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, SUSPEND_PICK.text(), &[10, 11]);
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 12 && i.suspended)
            );
            assert_eq!(engine.committed().players[1 - owner].security.len(), 3);
        }
    }

    static SHUU: CardDef = CardDef {
        number: "T-SHU",
        name: "徐月鈴",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static SEEKER: CardDef = CardDef {
        number: "T-SEEK",
        name: "Seekermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SEEKERS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Black Lv.3 digivolve target for the printed line (cost 3).
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: pay the cost (place the hand Shuu Yulin as the BOTTOM digivolution card) →
    // grant the opponent-scoped ＜De-Digivolve＞ immunity to a [SEEKERS] Digimon.
    #[test]
    fn on_play_places_shuu_yulin_and_protects() {
        let reg = Registry::new(vec![&CARD, &SHUU, &SEEKER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-055".into(), "T-SHU".into()];
        g.players[0].battle.push(inst(1, &["T-SEEK"]));
        g.players[0].battle.push(inst(2, &["T-PLN"])); // no qualifying trait — never offered
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The protect pool = the [SEEKERS] Digimon + the just-played Ginryumon
                    // (it has both traits); the plain Digimon is never offered.
                    assert!(
                        !options.contains(&2),
                        "the traitless Digimon is not a target"
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT24-055"))
            .expect("Ginryumon on the field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-SHU"),
            "the Shuu Yulin became the BOTTOM digivolution card"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SHU".to_string()),
            "left the hand"
        );
        let seeker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("seeker");
        assert!(
            seeker.buffs().iter().any(|b| matches!(
                b.kind,
                BuffKind::Immune(Immunity::DeDigivolveByOpponentEffects)
            )),
            "the [SEEKERS] Digimon is protected from the opponent's ＜De-Digivolve＞"
        );
    }

    // Declining the "by …" cost does nothing (no placement, no grant).
    #[test]
    fn declining_the_cost_is_a_no_op() {
        let reg = Registry::new(vec![&CARD, &SHUU, &SEEKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-055".into(), "T-SHU".into()];
        g.players[0].battle.push(inst(1, &["T-SEEK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the cost
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SHU".to_string()),
            "the Shuu Yulin stayed in hand"
        );
        let seeker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("seeker");
        assert!(seeker.buffs().is_empty(), "no immunity granted");
    }

    // Inherited [All Turns][OPT]: when the carrier suspends (attack declaration), suspend 1
    // opponent Digimon/Tamer with play cost ≤ the carrier's.
    #[test]
    fn inherited_self_suspend_suspends_cheap_opponent() {
        static TOP5: CardDef = CardDef {
            number: "T-TOP5",
            name: "Topfivemon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        // A p0 [Main] driver that suspends the carrier (iid 1) by effect.
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUS",
            name: "Suspendermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static PRICY: CardDef = CardDef {
            number: "T-PRC",
            name: "Pricymon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP5, &PLAIN, &PRICY, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-055", "T-TOP5"])); // carrier, play cost 7
        g.players[0].battle.push(inst(2, &["T-SUS"]));
        g.players[1].battle.push(inst(10, &["T-PLN"])); // cost 3 ≤ 7 — eligible
        g.players[1].battle.push(inst(11, &["T-PRC"])); // cost 11 > 7 — not eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the ≤cost-7 Digimon is offered");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 && i.suspended)
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 11 && !i.suspended)
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Ginryumon places the hand Shuu Yulin and protects a [SEEKERS] Digimon.
    #[test]
    fn when_digivolving_places_shuu_yulin_and_protects() {
        let reg = Registry::new(vec![&CARD, &HOST3, &SHUU, &SEEKER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HOST3"]));
        g.players[0].hand = vec!["BT24-055".into(), "T-SHU".into()];
        g.players[0].battle.push(inst(2, &["T-SEEK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Ginryumon on the field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-SHU"),
            "the Shuu Yulin became the BOTTOM digivolution card"
        );
        let seeker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("seeker");
        assert!(
            seeker.buffs().iter().any(|b| matches!(
                b.kind,
                BuffKind::Immune(Immunity::DeDigivolveByOpponentEffects)
            )),
            "the [SEEKERS] Digimon is protected from the opponent's ＜De-Digivolve＞"
        );
    }
}
