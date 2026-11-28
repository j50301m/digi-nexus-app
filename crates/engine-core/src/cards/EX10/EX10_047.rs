//! EX10-047 Arukenimon（アルケニモン） — digimon / purple·red / Lv.5 / DP 6000 / play 6 / Ultimate / Virus / [Dark Animal].
//! Digivolve: colors purple·red; cost 4; level 4.
//! Effect: 【登場時】自分の手札1枚を破棄することで、DP合計6000まで、相手のデジモンを消滅させる。【消滅時】自分のトラッシュから、「ヴァンデモン」の記述があるテイマーカード1枚をコストを支払わずに登場できる。この効果では、自分のテイマーと同じ名称のカードは登場できない。
//! Inherited: (none)
//! Security: (none)

use crate::cards::card_bt16_072::myotismon_text_tamer_on_deletion;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_047::DELETE_PICK;
use crate::decision::prompt::catalog::ex10_047::TRASH_COST_GATE;
use crate::decision::prompt::catalog::ex10_047::TRASH_COST_PICK;

/// `[On Play]`: by trashing 1 hand card (cost), delete up to 6000 DP total of opponent Digimon.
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
            // "delete up to 6000 DP total worth of your opponent's Digimon" — a mass sum-capped pick (no gate).
            let targets = ctx.pick_digimons_sum_capped_prompt(
                Filter::opponent_digimon(),
                CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus()),
                &DELETE_PICK,
            )?;
            ops.extend(Simultaneous::Delete { targets }.into_ops());
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-047",
    name: "アルケニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // §4-24: the printed Purple/Red Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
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
                "[On Play] By trashing 1 card in your hand, delete up to 6000 DP total worth of your opponent's Digimon",
                "【登場時】自分の手札1枚を破棄することで、DP合計6000まで、相手のデジモンを消滅させる。",
                "【登場時】廢除我方手牌1張，並消滅對方合計在DP值6000以內的數碼寶貝。",
                "【登场时】可丢弃我方的1张手牌，并消灭对方DP合计最高为6000的数码宝贝。",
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
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张记述有“吸血魔兽”的驯兽师卡牌。通过此效果无法登场与我方场上的驯兽师名称相同的卡牌。",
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
    // 6000-DP opponent (deletable exactly at the cap).
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A 3000-DP opponent (two of them sum to 6000).
    static FOE3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Myotismon]-text Tamer (BT16-089, by the predicate's number list).
    static MYO_TAMER: CardDef = CardDef {
        number: "BT16-089",
        name: "アルケニモン＆マミーモン",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // Driver for the [On Deletion] box: an opponent effect-play that deletes the highest-DP Digimon
    // on our side (deterministic, so the script stays about Arukenimon's own questions).
    static OPP_DELETER: CardDef = CardDef {
        number: "T-DELO",
        name: "Oppdeletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let best = ctx
                        .all_digimons(crate::FilterData::opponent_digimon())
                        .into_iter()
                        .max_by_key(|iid| ctx.game.dp(ctx.registry, iid).test_value());
                    Ok(match best {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }])
                        }
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &HANDCARD,
            &FOE6,
            &FOE3,
            &MYO_TAMER,
            &OPP_DELETER,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.colors, &[Color::Purple, Color::Red]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"魔獣型")
        );
        // §4-24: two single-colour OR digivolve lines.
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(is_myotismon_text_tamer(&MYO_TAMER));
    }

    // [On Play]: trash 1 hand card (the §15-7 cost), then delete up to 6000 total DP — here the two
    // 3000-DP foes; the 6000-DP one would have blown the budget together with them.
    #[test]
    fn on_play_trashes_hand_then_sum_capped_delete() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 8; // play cost 6
        g.players[0].hand = vec!["EX10-047".into(), "T-HAND".into()];
        g.players[1].battle.push(inst(10, &["T-F3"]));
        g.players[1].battle.push(inst(11, &["T-F3"]));
        g.players[1].battle.push(inst(12, &["T-F6"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]), // §15-7-4 activation gate
                Answer::Indices(vec![0]),
                Answer::Iids(vec![10, 11]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .all(|i| i.iid != 10 && i.iid != 11)
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the unpicked 6000-DP foe survives"
        );
        assert!(c.players[0].hand.is_empty());
        assert_eq!(c.players[0].trash, vec!["T-HAND".to_string()], "the cost");
        assert_eq!(c.memory, 8 - 6);
    }

    // An empty hand means the §15-7 cost is unpayable: no trash, no delete, and nothing is asked.
    #[test]
    fn on_play_empty_hand_no_effect() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].hand = vec!["EX10-047".into()];
        g.players[1].battle.push(inst(10, &["T-F3"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no cost, no delete"
        );
        assert!(c.players[0].trash.is_empty());
    }

    // §15-7-4: the "by trashing" cost is offered as a labeled gate, and declining it trashes
    // nothing and deletes nothing.
    #[test]
    fn declining_the_cost_gate_pays_nothing() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].hand = vec!["EX10-047".into(), "T-HAND".into()];
        g.players[1].battle.push(inst(10, &["T-F3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&TRASH_COST_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&TRASH_COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the cost was offered as a labeled gate");
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-HAND".to_string()],
            "declined — the hand card stayed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "declined — nothing was deleted"
        );
    }

    // [On Deletion]: when the opponent deletes Arukenimon, you may play a [Myotismon]-text Tamer out
    // of your trash for free.
    #[test]
    fn on_deletion_plays_myotismon_tamer() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1; // the opponent's turn — they play the deleter
        g.memory = -10;
        g.players[0].battle.push(inst(1, &["EX10-047"]));
        g.players[0].trash = vec!["BT16-089".into()];
        g.players[1].hand = vec!["T-DELO".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 1, idx: 0 },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "Arukenimon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT16-089".to_string()]),
            "the [Myotismon]-text Tamer came out of the trash"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT16-089".to_string()),
            "and left the trash"
        );
    }

    // "can't play cards with the same name as any of your Tamers": with that Tamer already on the
    // field, the trash copy is not a candidate and the box asks nothing.
    #[test]
    fn on_deletion_skips_same_named_tamer() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.push(inst(1, &["EX10-047"]));
        g.players[0].battle.push(inst(2, &["BT16-089"]));
        g.players[0].trash = vec!["BT16-089".into()];
        g.players[1].hand = vec!["T-DELO".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 1, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT16-089".to_string()),
            "the same-named Tamer stayed in the trash (alongside the deleted Arukenimon)"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            [2],
            "no second copy was played"
        );
    }
}
