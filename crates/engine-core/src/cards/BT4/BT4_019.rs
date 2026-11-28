//! BT4-019 VictoryGreymon（ビクトリーグレイモン） — digimon / red / Lv.6 / DP 12000 / play 11 / Mega / Vaccine / [Dragonkin].
//! Digivolve: colors red; cost 4; level 5.
//! Effect: 【進化時】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・DP8000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_019::DELETE_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT4-019",
    name: "ビクトリーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
    properties: &[Property::DigiBurst(2)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the effect below.)・Delete 1 of your opponent's Digimon with 8000 DP or less.",
            "【進化時】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・DP8000以下の相手のデジモン1体を消滅させる。",
            "【進化時】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・消滅對方1隻DP值8000以下的數碼寶貝。",
            "【进化时】≪数码爆裂2≫（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n・消灭对方1只DP不高于8000的数码宝贝。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::By(CostClause {
                clause: CostClauseId::DigiBurst,
                offer: CostOffer::Required,
                payment: CostPlan::One(CostPart::DigiBurst {
                    count: 2,
                    may_decline: true,
                }),
                benefit: &EffectStage::Process(|ctx, _| {
                    let Some(iid) = ctx.pick_digimon_prompt(
                        Filter::opponent_digimon()
                            .max_dp(CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus())),
                        false,
                        &DELETE_PICK,
                    )?
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
                }),
            }),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The Lv.5 red source VictoryGreymon digivolves from.
    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BASE4: CardDef = CardDef {
        number: "T-BASE4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolving_digi_burst_deletes_le_8000() {
        let reg = Registry::new(vec![&CARD, &BASE5, &BASE4, &FOE, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        // Base4 → Base5 already stacked ⇒ after digivolving VictoryGreymon on top there are 2
        // under-cards (Base4, Base5), so ＜Digi-Burst 2＞ is payable.
        g.players[0].battle.push(stack(1, &["T-BASE4", "T-BASE5"]));
        g.players[0].hand = vec!["BT4-019".into()];
        g.players[1].battle.push(stack(10, &["T-FOE"]));
        g.players[1].battle.push(stack(11, &["T-BIG"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards {
                    min: 2,
                    max: 2,
                    allow_none: true,
                    ..
                } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10), "the 8000 Digimon is eligible");
                    assert!(!options.contains(&11), "the 12000 Digimon is out of range");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["BT4-019".to_string()]);
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10), "deleted");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "big survives"
        );
    }

    #[test]
    fn cannot_burst_with_only_one_under_card() {
        let reg = Registry::new(vec![&CARD, &BASE5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        // Only a single Lv.5 base (no deeper stack) ⇒ after digivolve only 1 under-card.
        g.players[0].battle.push(stack(1, &["T-BASE5"]));
        g.players[0].hand = vec!["BT4-019".into()];
        g.players[1].battle.push(stack(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        // Only 1 under-card ⇒ ＜Digi-Burst 2＞ couldn't pay ⇒ no delete.
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    }

    #[test]
    fn selected_burst_rejects_guarded_sources_before_payment() {
        let reg = Registry::new(vec![
            &CARD,
            &BASE5,
            &BASE4,
            &FOE,
            &crate::cards::card_bt9_109::CARD,
        ]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.players[0]
            .battle
            .push(stack(1, &["BT9-109", "T-BASE4", "T-BASE5"]));
        g.players[0].hand = vec!["BT4-019".into()];
        g.players[1].battle.push(stack(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(&e.decision().unwrap().kind, DecisionKind::ChooseCards { options, allow_none: true, .. } if options == &["BT9-109", "T-BASE4", "T-BASE5"])
        );
        e = Engine::restore(
            serde_json::from_str(&serde_json::to_string(&e.snapshot()).unwrap()).unwrap(),
            &reg,
        );
        assert_eq!(e.decision().unwrap().prompt.untrashable_options, vec![0]);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        assert!(e.committed().players[0].trash.is_empty());
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 2])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["BT9-109", "BT4-019"]
        );
        assert_eq!(e.committed().players[0].trash, vec!["T-BASE4", "T-BASE5"]);
        assert!(e.committed().players[1].battle.is_empty());
    }

    #[test]
    fn optional_burst_declines_without_payment_and_rejects_partial_payment() {
        for decline in [false, true] {
            let reg = Registry::new(vec![&CARD, &BASE5, &BASE4, &FOE]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 6;
            g.players[0]
                .battle
                .push(stack(1, &["T-BASE4", "T-BASE4", "T-BASE5"]));
            g.players[0].hand = vec!["BT4-019".into()];
            g.players[1].battle.push(stack(10, &["T-FOE"]));
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseCards {
                    min: 2,
                    max: 2,
                    allow_none: true,
                    ..
                }
            ));
            let question = e.decision().unwrap().clone();
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap(),
                &question,
                "partial payment changes nothing"
            );
            let r = e.answer_choice(Answer::Indices(if decline { vec![] } else { vec![0, 2] }));
            if decline {
                assert_eq!(r, StepResult::Idle);
                let state = e.committed();
                assert_eq!(
                    state.players[0].battle[0].stack(),
                    vec!["T-BASE4", "T-BASE4", "T-BASE5", "BT4-019"]
                );
                assert!(state.players[0].trash.is_empty());
                assert_eq!(state.players[1].battle.len(), 1);
                assert_eq!(state.memory, 2, "only normal digivolution cost was paid");
            } else {
                assert_eq!(r, StepResult::AwaitDecision);
                assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
                let state = e.committed();
                assert_eq!(
                    state.players[0].battle[0].stack(),
                    vec!["T-BASE4", "BT4-019"]
                );
                assert_eq!(state.players[0].trash.len(), 2);
                assert!(state.players[1].battle.is_empty());
            }
        }
    }
}
