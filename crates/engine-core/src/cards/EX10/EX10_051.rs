//! EX10-051 Mummymon（マミーモン） — Digimon / Purple·Black / Lv.5 / DP 6000 / play cost 6 / Ultimate / Virus /
//!   [Undead].
//! Digivolve: Purple/Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Effect]
//!   [On Play] By trashing 1 card in your hand, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//!   [On Deletion] You may play 1 Tamer card with [Myotismon] in its text from your trash without
//!     paying the cost. This effect can't play cards with the same name as any of your Tamers.
//! [Inherited] (none) / [Security] (none)
//!
//! References: Q2659, Q5134, §15-7-4.

use crate::cards::card_bt16_072::myotismon_text_tamer_on_deletion;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_051::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex10_051::TRASH_COST_GATE;
use crate::decision::prompt::catalog::ex10_051::TRASH_COST_PICK;

/// `[On Play]`: by trashing 1 hand card (cost), ＜De-Digivolve 1＞ 1 opponent Digimon.
const ON_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            if let Some(target) = ctx
                .pick_from_iids_prompt(
                    ctx.all_digimons(Filter::opponent_digimon()),
                    1,
                    1,
                    &DEDIGIVOLVE_PICK,
                )?
                .first()
                .cloned()
            {
                ops.push(Op::DeDigivolve {
                    iid: target,
                    max: 1,
                });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-051",
    name: "マミーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // §4-24: the printed Purple/Black Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By trashing 1 card in your hand, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【登場時】自分の手札1枚を破棄することで、相手のデジモン1体を≪退化1≫。",
                "【登場時】廢除我方手牌1張，並將對方1隻數碼寶貝《退化1》。",
                "【登场时】可丢弃我方的1张手牌，并将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 Tamer card with [Myotismon] in its text from your trash without paying the cost. This effect can't play cards with the same name as any of your Tamers.",
                "【消滅時】自分のトラッシュから、「ヴァンデモン」の記述があるテイマーカード1枚をコストを支払わずに登場できる。この効果では、自分のテイマーと同じ名称のカードは登場できない。",
                "【消滅時】從我方廢卡區中，1張有記載「吸血魔獸」的馴獸師卡不需耗費消耗值即可登場。以此效果，和我方馴獸師相同名稱的卡片無法登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张记述有“吸血魔兽”的驯兽师卡牌。通过此效果，无法登场与我方场上的驯兽师名称相同的卡牌。",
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
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| myotismon_text_tamer_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt16_072::is_myotismon_text_tamer;

    static HANDCARD: CardDef = CardDef {
        number: "T-HAND",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A stacked opponent Digimon (has an under-card to ＜De-Digivolve＞).
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "Opptopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "Oppundermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static MYO_TAMER: CardDef = CardDef {
        number: "BT16-089",
        name: "アルケニモン＆マミーモン",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.colors, &[Color::Purple, Color::Black]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"アンデッド型")
        );
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(is_myotismon_text_tamer(&MYO_TAMER));
    }

    // [On Play]: trash the CHOSEN hand card (cost), then ＜De-Digivolve 1＞ the opponent's stack.
    #[test]
    fn on_play_trashes_hand_then_dedigivolve() {
        let reg = Registry::new(vec![&CARD, &HANDCARD, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        // Two distinct cards behind Mummymon, so the cost pick names one and only one of them.
        g.players[0].hand = vec!["EX10-051".into(), "T-HAND".into(), "T-OTOP".into()];
        g.players[1].battle.push(inst(10, &["T-OUND", "T-OTOP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![1])))),
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-HAND".to_string()]);
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-OTOP".to_string()),
            "the card at the CHOSEN index paid the cost: {:?}",
            c.players[0].trash
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the opponent Digimon survives ＜De-Digivolve＞");
        assert_eq!(
            opp.stack(),
            vec!["T-OUND".to_string()],
            "＜De-Digivolve 1＞ trimmed the top card, exposing the previous stage"
        );
        assert_eq!(c.memory, 10 - 6, "only the play cost was paid");
    }

    // §15-7-5: with no opponent Digimon the gate is still offered, and saying yes really trashes the
    // hand card — the ＜De-Digivolve＞ simply finds nothing.
    #[test]
    fn the_trash_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX10-051".into(), "T-HAND".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                    == Some(&TRASH_COST_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&TRASH_COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-HAND".to_string()],
            "the cost really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // §15-7-4: declining the gate trashes nothing and de-digivolves nothing.
    #[test]
    fn declining_the_cost_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &HANDCARD, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX10-051".into(), "T-HAND".into()];
        g.players[1].battle.push(inst(10, &["T-OUND", "T-OTOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-HAND".to_string()],
            "declined — the hand card stayed"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(2),
            "declined — no ＜De-Digivolve＞"
        );
    }

    // [On Deletion]: losing a battle plays a [Myotismon]-text Tamer out of the trash for free.
    #[test]
    fn on_deletion_plays_myotismon_tamer() {
        let reg = Registry::new(vec![&CARD, &MYO_TAMER, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-051"]));
        g.players[0].trash = vec!["BT16-089".into()];
        // 6000 < 7000: Mummymon dies in the battle it declares.
        let mut wall = inst(10, &["T-OTOP"]);
        wall.suspended = true;
        g.players[1].battle.push(wall);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-089")),
            "the Tamer entered play from the trash"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "BT16-089"));
        assert_eq!(c.memory, 4, "the Tamer was played without paying its cost");
    }
}
