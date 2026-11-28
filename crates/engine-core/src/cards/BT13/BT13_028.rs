//! BT13-028 Thetismon（テティスモン） — Digimon / Blue / Lv.5 / DP 7000 / play 7 / digivolve Blue 3 from Lv.4
//! Traits: Aquabeast · Form Ultimate · Attribute Data
//! [Effect] [Hand][Main] If you have [Kiyoshiro Higashimitarai], by placing 1 [TeslaJellymon] from
//!   your hand as 1 of your [Jellymon]'s bottom digivolution card, that Digimon digivolves into
//!   this card for a digivolution cost of 3, ignoring digivolution requirements.
//! [Inherited] [End of Attack][Once Per Turn] By returning 3 cards with [Jellymon] in their text
//!   from your trash at the bottom of the deck in any order, unsuspend this Digimon.
//! [Security] (none)

use crate::card_query::catalog::bt13_028 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_028::HOST_PICK;
use crate::decision::prompt::catalog::bt13_028::PLACE_GATE;
use crate::decision::prompt::catalog::bt13_028::PLACE_TESLA_PICK;
use crate::decision::prompt::catalog::bt13_028::RETURN_GATE;
use crate::decision::prompt::catalog::bt13_028::RETURN_PICK;

/// "[Jellymon] in their text" (Q5846): the whole printed card, not just its name.
fn jellymon_text(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt13_028::TEXT_JELLYMON.matches(&d)
}

/// The §15-8-4 condition: a field [Kiyoshiro Higashimitarai] Tamer + a field [Jellymon] +
/// a [TeslaJellymon] in hand — so the [Hand][Main] is only offered when it can resolve.
fn can_activate(ctx: &Ctx) -> bool {
    let me = ctx.controller;
    // "If you have [Kiyoshiro Higashimitarai]" — a field Tamer named so. `Filter` is Digimon-only
    // (excludes Tamers, like BT13-008), so scan the controller's battle area directly for a Tamer
    // top named [Kiyoshiro Higashimitarai] (instance-aware name).
    let has_kiyoshiro = ctx.game.battle(me).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && ctx.matches_name(&inst.iid(), &query::NAME_EXACT_1))
    });
    if !has_kiyoshiro {
        return false;
    }
    let has_jellymon = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| ctx.matches_name(&iid, &query::PRINTED_1));
    let has_tesla = ctx.game.own_hand().iter().any(|c| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_2.matches(&d)
        })
    });
    has_jellymon && has_tesla
}

static HAND_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::Hand),
        accept: |d| d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_2.matches(&d),
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_TESLA_PICK),
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon().matches_name(&query::PRINTED_1))
            },
            prompt: &HOST_PICK,
            auto_single: false,
        },
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(host) = input.paid().and_then(|p| p.placement_host(0)) else {
            return Ok(Outcome::Nothing);
        };
        let Some(hand_index) = ctx.activating_hand_idx() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index,
            payment: Payment::Specified(3),
            requirements: crate::effect_evolution::catalog::bt13_028::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    }),
});

/// inherited [End of Attack][OPT]: return 3 [Jellymon]-text trash cards to the deck bottom →
/// unsuspend the carrier.
const INHERITED_EOA_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            auto_all: false,
            opponent: false,
            accept: jellymon_text,
            count: CostCardCount::Exact(3),
            prompt: &RETURN_PICK,
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT13-028",
    name: "テティスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUABEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand][Main]",
                "[手札]【メイン】",
                "［手牌］【主要】",
                "[手牌]【主要】",
            )),
            text: PromptText::new(
                "[Hand][Main] If you have [Kiyoshiro Higashimitarai], by placing 1 [TeslaJellymon] from your hand as 1 of your [Jellymon]'s bottom digivolution card, that Digimon digivolves into this card for a digivolution cost of 3, ignoring digivolution requirements.",
                "[手札]【メイン】自分の「東御手洗清司郎」がいるなら、自分の手札の「テスラジェリーモン」1枚を自分の「ジェリーモン」1体の進化元の下に置くことで、そのデジモンをこのカードに進化条件を無視して進化コスト3で進化する。",
                "［手牌］【主要】若場上存在我方的「東御手洗清司郎」，將我方手牌中的1張「特斯拉海蜇獸」放置在我方1隻「海蜇獸」的進化元下面，該數碼寶貝可無視此卡片的進化條件，以進化消耗值3進化。",
                "[手牌]【主要】若我方的场上存在“东御手洗清司郎”，则可将我方手牌中的1张“特斯拉洁莉兽”置于我方1只“洁莉兽”的进化源最下方，并将该数码宝贝无视进化条件支付3费用进化成此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack][Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack][Once Per Turn] By returning 3 cards with [Jellymon] in their text from your trash at the bottom of the deck in any order, unsuspend this Digimon.",
                "【アタック終了時】[ターンに1回]自分のトラッシュから、「ジェリーモン」の記述があるカード3枚を好きな順番でデッキの下に戻すことで、このデジモンをアクティブにする。",
                "【攻擊結束時】［每回合1次］從我方廢卡區中，將3張有記載「海蜇獸」的卡片依任意順序放回卡組下面，並將此數碼寶貝置為活動狀態。",
                "【攻击结束时】[每回合1次]可从我方的废弃区中，将3张记述有“洁莉兽”的卡牌自选顺序放回到卡组最下方，并将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(can_activate)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_EOA_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KIYOSHIRO: CardDef = CardDef {
        number: "T-KIY",
        name: "東御手洗清司郎",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static JELLYMON: CardDef = CardDef {
        number: "T-JEL",
        name: "ジェリーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TESLA: CardDef = CardDef {
        number: "T-TES",
        name: "テスラジェリーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // [Hand][Main]: place TeslaJellymon under Jellymon, then digivolve Jellymon into Thetismon (cost 3).
    #[test]
    fn hand_main_places_tesla_then_digivolves() {
        let reg = Registry::new(vec![&CARD, &KIYOSHIRO, &JELLYMON, &TESLA]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-028".into(), "T-TES".into()]; // Thetismon idx 0, Tesla idx 1
        g.players[0].battle.push(inst(1, &["T-JEL"], false)); // the field Jellymon host
        g.players[0].battle.push(inst(2, &["T-KIY"], false)); // Kiyoshiro Tamer
        g.players[0].deck = vec!["T-JEL".into(); 3]; // §8-1-3 draw
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Tesla
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // the Jellymon host
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT13-028"),
            "digivolved into Thetismon"
        );
        // The under-stack: TeslaJellymon at the BOTTOM, then Jellymon, then Thetismon on top.
        assert_eq!(
            host.stack(),
            vec![
                "T-TES".to_string(),
                "T-JEL".to_string(),
                "BT13-028".to_string()
            ]
        );
        assert_eq!(c.memory, mem_before - 3, "paid the cost-3 digivolution");
    }

    // [Hand][Main] not offered without Kiyoshiro.
    #[test]
    fn hand_main_blocked_without_kiyoshiro() {
        let reg = Registry::new(vec![&CARD, &JELLYMON, &TESLA]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-028".into(), "T-TES".into()];
        g.players[0].battle.push(inst(1, &["T-JEL"], false));
        g.players[0].deck = vec!["T-JEL".into(); 3];
        let mut e = Engine::new(g, &reg);
        // The condition gate makes the action illegal → engine ignores it as a no-op.
        let r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::Idle, "no Kiyoshiro → not activatable");
        assert_eq!(e.committed().players[0].hand.len(), 2, "nothing happened");
    }

    // inherited [End of Attack][OPT]: return 3 Jellymon-text trash cards → unsuspend the carrier.
    #[test]
    fn inherited_returns_three_jellymon_unsuspend() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &JELLYMON, &TESLA, &ATTACKER]);
        let mut g = game();
        // Thetismon under a carrier (inherited box live), the carrier currently suspended (it will
        // attack to fire End of Attack, becoming suspended on declaration).
        g.players[0]
            .battle
            .push(inst(1, &["BT13-028", "T-CAR"], false));
        g.players[0].trash = vec![
            "T-JEL".into(),
            "T-TES".into(),
            "T-JEL".into(),
            "T-ATK".into(),
        ];
        g.players[1].battle.push(inst(10, &["T-ATK"], true)); // a suspended target to attack
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // 3 Jellymon-text cards (the two Jellymon + the TeslaJellymon) returned to deck bottom.
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 3,
            "returned 3 to deck"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ATK"),
            "the non-Jellymon stays in trash"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the carrier was unsuspended"
        );
    }
}
