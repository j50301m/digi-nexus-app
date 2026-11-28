//! BT22-089 Mirei Mikagura（御神楽ミレイ） — Tamer / Yellow·Purple / play cost 3 / [CS].
//! [Effect]
//!   [Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1 play
//!     cost 4 or higher [Mirei Mikagura] or play cost 4 or higher Tamer card with the [CS] trait from
//!     your hand without paying the cost.
//!   [On Play] By trashing 1 card with the [Holy Beast], [Angel], [Archangel], [Fallen Angel] or [CS]
//!     trait from your hand, ＜Draw 2＞.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q5560, §15-7.

use crate::card_query::catalog::bt22_089 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_089::PLAY_PICK;
use crate::decision::prompt::catalog::bt22_089::RETURN_GATE;
use crate::decision::prompt::catalog::bt22_089::TRASH_GATE;
use crate::decision::prompt::catalog::bt22_089::TRASH_PICK;

/// A play-cost-≥4 [Mirei Mikagura] OR a play-cost-≥4 [CS]-trait Tamer card (the recur-play candidate).
fn recur_candidate(d: LiveCard<'_>) -> bool {
    d.is_play_cost_at_least(4)
        && (query::NAME_EXACT_1.matches(&d)
            || (d.printed_card_type() == CardType::Tamer
                && crate::card_query::catalog::bt22_089::TRAIT_EXACT_1.matches(&d)))
}

/// A card with the [Holy Beast]/[Angel]/[Archangel]/[Fallen Angel]/[CS] trait (the trash cost).
fn trash_cost_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt22_089::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt22_089::TRAIT_EXACT_3.matches(&d)
        || crate::card_query::catalog::bt22_089::TRAIT_EXACT_4.matches(&d)
        || crate::card_query::catalog::bt22_089::TRAIT_EXACT_5.matches(&d)
        || crate::card_query::catalog::bt22_089::TRAIT_EXACT_1.matches(&d)
}

/// The controller's hand slots holding a recur candidate.
fn recur_slots(ctx: &Ctx) -> Vec<usize> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(recur_candidate))
        .map(|(i, _)| i)
        .collect()
}

/// `[Start of Your Main Phase]`: by returning this Tamer, play 1 play-cost-≥4 [Mirei] / [CS] Tamer from
/// hand for free.
const START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7-5: returning this Tamer is always payable, and whether the hand holds anything to play
        // is the benefit's business — it is read in the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the hand slots are read, and chosen, on the post-cost board.
            let cands = recur_slots(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(index) = ctx
                .for_play(
                    p,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j).copied())
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: p,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

/// `[On Play]`: by trashing 1 [Holy Beast]/[Angel]/[Archangel]/[Fallen Angel]/[CS] hand card, ＜Draw 2＞.
const ON_PLAY_TRASH_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| trash_cost_card(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT22-089",
    name: "御神楽ミレイ",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow, Color::Purple],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::CS],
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
                "[Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1 play cost 4 or higher [Mirei Mikagura] or play cost 4 or higher Tamer card with the [CS] trait from your hand without paying the cost.",
                "【自分のメインフェイズ開始時】このテイマーをデッキの下に戻すことで、自分の手札から、登場コスト4以上の「御神楽ミレイ」か特徴に「CS」を持つ登場コスト4以上のテイマーカード1枚をコストを支払わずに登場できる。",
                "【我方主要階段開始時】將此馴獸師放回卡組下面，從我方手牌中，1張登場消耗值4以上的「御神樂米蕾」或擁有「CS」特徵登場消耗值4以上的馴獸師卡不需耗費消耗值即可登場。",
                "【我方的主要阶段开始时】可将此驯兽师放回到卡组的最下方，并可以从我方的手牌中，不支付费用登场1张登场费用为4或更高的“御神乐美丽”或拥有“CS”特征且登场费用为4或更高的驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By trashing 1 card with the [Holy Beast], [Angel], [Archangel], [Fallen Angel] or [CS] trait from your hand, ＜Draw 2＞.",
                "【登場時】自分の手札から、特徴に「聖獣型」/「天使型」/「大天使型」/「堕天使型」/「CS」を持つカード1枚を破棄することで、≪2ドロー≫。",
                "【登場時】從我方手牌中，廢除1張擁有「聖獸型」/「天使型」/「大天使型」/「墮天使型」/「CS」特徵的卡片，並《2抽》。",
                "【登场时】可从我方的手牌中，丢弃1张拥有“圣兽型”/“天使型”/“大天使型”/“堕天使型”/“CS”特征的卡牌，并《抽2张卡》。",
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
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_TRASH_DRAW_STAGES,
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

    // A play-cost-5 [CS] Tamer — a valid recur candidate.
    static CS_TAMER: CardDef = CardDef {
        number: "T-CST",
        name: "CS Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    // An [Angel] card to trash for the [On Play] cost.
    static ANGEL: CardDef = CardDef {
        number: "T-ANG",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A play-cost-4 [Mirei Mikagura] (a bigger printing) is a candidate; the printed cost-3 Mirei is NOT
    // (the "play cost 4 or higher" gate applies to the named arm too).
    static BIG_MIREI: CardDef = CardDef {
        number: "T-BM",
        name: "御神楽ミレイ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };

    #[test]
    fn recur_candidate_gates() {
        assert!(recur_candidate(LiveCard::loose(&CS_TAMER))); // cost 5 [CS] Tamer
        assert!(recur_candidate(LiveCard::loose(&BIG_MIREI))); // cost 4 named Mirei
        assert!(!recur_candidate(LiveCard::loose(&CARD))); // the printed Mirei is cost 3 (< 4)
        assert!(!recur_candidate(LiveCard::loose(&FILLER)));
    }

    // [Start of Your Main Phase]: return self, play a cost-5 [CS] Tamer from hand for free.
    #[test]
    fn start_of_main_recurs_and_plays_cs_tamer() {
        let reg = Registry::new(vec![&CARD, &CS_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing into Main fires [Start of Your Main Phase]
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-089"]));
        g.players[0].hand = vec!["T-CST".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].deck.first().map(|card| card.as_str()) == Some("BT22-089"),
            "Mirei returned to deck bottom"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CST")),
            "the [CS] Tamer was played from hand"
        );
    }

    // §15-7-5: with no play-cost-4+ [Mirei]/[CS] Tamer in hand, the return is still offered —
    // putting this Tamer on the bottom of the deck is worth doing on its own.
    #[test]
    fn the_return_gate_is_offered_with_no_hand_candidate() {
        let reg = Registry::new(vec![&CARD, &CS_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-089"]));
        g.players[0].hand = vec!["T-FILL".into()]; // not a Tamer, not cost 4+ [CS]
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&RETURN_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&RETURN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to play");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "the cost was really paid — the Tamer left the field"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT22-089"),
            "it went to the bottom of the deck"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [On Play]: by trashing an [Angel] card, ＜Draw 2＞.
    #[test]
    fn on_play_trash_angel_draw_two() {
        let reg = Registry::new(vec![&CARD, &ANGEL, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-089".into(), "T-ANG".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ANG"),
            "the [Angel] card was trashed"
        );
        // Hand: started [Mirei, Angel]; played Mirei, trashed Angel → 0, then ＜Draw 2＞ → 2.
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "＜Draw 2＞ after the trash cost"
        );
    }

    // [Security] (effect index 2): a checked Mirei is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-FILL"])); // attacker
        g.players[0].security = vec!["BT22-089".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT22-089".to_string()]),
            "Mirei entered the field as a Tamer from security"
        );
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &CS_TAMER, &FILLER]);
            let mut g = crate::cards::common::choice_obligation_game(5, 40);
            g.phase = Phase::Breeding;
            g.players[0].battle.push(inst(1, &["BT22-089"]));
            g.players[0].hand = vec!["T-CST".into()];
            g.players[0].deck = vec!["T-FILL".into(); 3];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first =
                crate::cards::common::act_with_placement_order(&mut e, Action::AdvancePhase);
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, PLAY_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(c.players[seat].battle.iter().all(|i| i.iid != 1));
            assert!(c.players[seat].deck.iter().any(|v| v == "BT22-089"));
            assert!(c.players[seat].hand.iter().any(|v| v == "T-CST"));
            assert!(
                c.players[seat]
                    .battle
                    .iter()
                    .all(|i| i.stack_top().map(String::as_str) != Some("T-CST"))
            );
        }
    }
}
