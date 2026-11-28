//! BT17-068 Mephistomon（メフィスモン） — Digimon / Purple / Lv.5 / DP 7000 / play 8 / Ultimate / Virus /
//!   [Fallen Angel].
//! Digivolve: Purple Lv.4: Cost 4.
//! Effect: While this card is revealed from your deck, this card is also treated as level 6.
//!         When this card would be played from the hand, by returning 1 [Apocalymon] from your trash
//!           to the bottom of the deck, reduce the play cost by 3.
//!         [On Deletion] If deleted by an effect, you may play 1 [Gulfmon] or 1 level 6 [Dark Masters]
//!           trait Digimon card from your hand or trash without paying the cost.
//! Inherited: [When Attacking] [Once Per Turn] By placing 1 level 5 or lower card with [Dark Masters]
//!           in its text from your trash as this Digimon's bottom digivolution card, this Digimon
//!           gets +2000 DP for the turn.
//! Security: (none)
//!
//! References: Q2826, Q2828

use crate::card_query::catalog::bt17_068 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_068::PLACE_GATE;
use crate::decision::prompt::catalog::bt17_068::PLACE_PICK;
use crate::decision::prompt::catalog::bt17_068::PLAY_GATE;
use crate::decision::prompt::catalog::bt17_068::REDUCE_GATE;

/// "[Gulfmon] OR a level-6 [Dark Masters]-TRAIT Digimon" — the [On Deletion] play-from-zone filter.
fn gulfmon_or_lv6_dark_masters(d: LiveCard<'_>) -> bool {
    if query::NAME_EXACT_1.matches(&d) {
        return true;
    }
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(6)
        && crate::card_query::catalog::bt17_068::TRAIT_EXACT_1.matches(&d)
}

/// "1 level 5 or lower card with [Dark Masters] in its text" in the trash.
fn lv5_or_lower_dark_masters_text(d: LiveCard<'_>) -> bool {
    d.printed_level().matches(|l| l <= 5)
        && crate::card_query::catalog::bt17_068::TEXT_DARKMASTERS.matches(&d)
}

use crate::decision::prompt::catalog::bt17_068::RETURN_COST_PICK;
static WOULD_PLAY_REDUCE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some((player, card)) = ctx.event.single_play() else {
            return false;
        };
        if *player != ctx.controller || card.as_str() != "BT17-068" {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&REDUCE_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            opponent: false,
            accept: |d| query::NAME_EXACT_2.matches(&d),
            count: CostCardCount::Exact(1),
            position: CostPlacementPosition::Bottom,
            prompt: &RETURN_COST_PICK,
            auto_all: true,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(3)),
    }),
};

fn on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    let Some(Deletion { owner, cause, .. }) = ctx.event.single_deletion() else {
        return Ok(Outcome::Nothing);
    };
    // "[On Deletion] If deleted by an effect" — the OWNER is the controller and the cause is an
    // effect (Q2828: a DP-0 rule deletion is `Cause::DpZero`, NOT "by an effect").
    if *owner != ctx.controller || !cause.is_effect() {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        gulfmon_or_lv6_dark_masters,
        &PLAY_GATE,
    )
}

static INHERITED_WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
        host: CostPlacementHost::This,
        accept: lv5_or_lower_dark_masters_text,
        count: CostCardCount::Exact(1),
        auto_all: false,
        prompt: &PLACE_PICK,
        below_top: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        {
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: me,
                delta: 2000,
                duration: Duration::ThisTurn,
            }]))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT17-068",
    name: "メフィスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    revealed_also_level: Some(6), // Q2826 — additive and reveal-scoped; see the header
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By placing 1 level 5 or lower card with [Dark Masters] in its text from your trash as this Digimon's bottom digivolution card, this Digimon gets +2000 DP for the turn.",
                "【アタック時】[ターンに1回]自分のトラッシュから、特徴に「ダークマスターズ」の記述があるLv.5以下のカード1枚をこのデジモンの進化元の下に置くことで、ターン終了まで、このデジモンをDP+2000。",
                "【攻擊時】［每回合1次］從我方廢卡區中，將1張有記載「黑暗四天王」特徵Lv.5以下的卡片放置在此數碼寶貝的進化元下面，在回合結束前，此數碼寶貝的DP值+2000。",
                "【攻击时】[每回合1次]可从我方的废弃区中，将1张记述有“黑暗四天王”且等级不高于Lv.5的卡牌置于此数码宝贝的进化源最下方，直到回合结束为止，此数码宝贝的DP+2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played from the hand, by returning 1 [Apocalymon] from your trash to the bottom of the deck, reduce the play cost by 3.",
                "手札のこのカードを登場させるとき、自分のトラッシュから、「アポカリモン」1枚をデッキの下に戻すことで、支払う登場コスト-3。",
                "使手牌中這張卡片登場時，從我方廢卡區中，將1張「啟示錄獸」放回卡組下面，耗費登場消耗值-3。",
                "当将要从手牌中登场此卡牌时，可从我方的废弃区中，将1张“启示录兽”放回到卡组最下方，并使需支付的登场费用-3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If deleted by an effect, you may play 1 [Gulfmon] or 1 level 6 [Dark Masters] trait Digimon card from your hand or trash without paying the cost.",
                "【消滅時】効果で消滅していたなら、自分の手札/トラッシュから、「ガルフモン」か特徴に「ダークマスターズ」を持つLv.6のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】若因效果而消滅，從我方手牌/廢卡區中，1張「深淵獸」或擁有「黑暗四天王」特徵Lv.6的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】若因效果被消灭，则可以从我方的手牌/废弃区中，不支付费用登场1张“深渊兽”或拥有“黑暗四天王”特征的Lv.6数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_PLAY_REDUCE_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APOCALYMON: CardDef = CardDef {
        number: "T-APOC",
        name: "アポカリモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(20),
        ..CardDef::EMPTY
    };
    static GULFMON: CardDef = CardDef {
        number: "T-GULF",
        name: "ガルフモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A REAL Lv.5 [Dark Masters]-text card, qualifying the way the real one does — by number, on
    // the shared allowlist. The fixture used to be a Lv.5 "Piedmon" with the trait, which is a card
    // that does not exist (every Piedmon printing carrying the trait is Lv.6) and which only passed
    // because the old predicate answered on the NAME.
    static LADYDEVIMON: CardDef = CardDef {
        number: "BT15-077",
        name: "レディーデビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    // WouldBePlayed: returning an [Apocalymon] from the trash reduces the play cost (8 → 5).
    #[test]
    fn would_be_played_reduces_cost_by_returning_apocalymon() {
        let reg = Registry::new(vec![&CARD, &APOCALYMON]);
        let mut g = game();
        g.memory = 8;
        g.players[0].hand = vec!["BT17-068".into()];
        g.players[0].trash = vec!["T-APOC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-068"))
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-APOC"),
            "[Apocalymon] returned to deck"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-APOC"),
            "to deck bottom"
        );
        // 8 memory − (8 cost − 3 reduction = 5) = 3.
        assert_eq!(c.memory, 3, "play cost reduced by 3");
    }

    // [On Deletion] by effect: play a [Gulfmon] from the trash for free.
    #[test]
    fn on_deletion_by_effect_plays_gulfmon_from_trash() {
        // A helper card whose [Main] effect deletes iid 1 (a Cause::Effect deletion).
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GULFMON, &DEL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT17-068"])); // Mephistomon, deleted by an effect
        g.players[0].battle.push(inst(2, &["T-DEL"])); // the deleter
        g.players[0].trash = vec!["T-GULF".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Mephistomon deleted by effect"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GULF")),
            "[Gulfmon] played from the trash for free by [On Deletion]"
        );
        // predicate sanity: a Lv5 Dark Masters does NOT qualify (needs Lv6 trait Digimon).
        assert!(
            !gulfmon_or_lv6_dark_masters(LiveCard::loose(&LADYDEVIMON)),
            "a Lv5 Dark Masters is NOT (needs Lv6)"
        );
    }

    // Inherited [When Attacking]: place a Lv≤5 [Dark Masters]-text card from trash → +2000 DP.
    #[test]
    fn inherited_place_dark_masters_text_grants_dp() {
        // Carrier: a Mega with Mephistomon buried (the inherited source).
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &LADYDEVIMON]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT17-068", "T-TOP"])); // Mephistomon buried under Topmon
        g.players[0].trash = vec!["BT15-077".into()]; // LadyDevimon = a real Lv5 [Dark Masters]-text card
        // an opponent to attack.
        g.players[1].battle.push(inst(10, &["T-TOP"]));
        let dp_before = crate::effective_dp(&g, &reg, 1);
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert!(
            me.stack().iter().any(|x| x == "BT15-077"),
            "the Lv5 [Dark Masters] card was placed"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            dp_before + 2000,
            "+2000 DP for the turn"
        );
    }
}
