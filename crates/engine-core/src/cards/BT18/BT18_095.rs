//! BT18-095 Wind to Flame, Ice to Sword（風は炎に氷牙は剣に） — Option / Red·Green·Blue / play cost 3 / [Ten Warriors].
//! Effect: [Main] You may place up to 5 [Hybrid] trait cards with different names from your hand or
//!           trash under 1 of your Tamers. Then, 1 of your Tamers with 5 or more cards under it may
//!           digivolve into [EmperorGreymon] in the hand or trash, ignoring digivolution requirements
//!           and without paying the cost.
//! Inherited: (none)
//! Security: [Security] You may play 1 Tamer card with inherited effects from your hand or trash
//!           without paying the cost. Then, add this card to the hand.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_095::SEC_PLAY_GATE;

fn main_effect(ctx: &Ctx) -> RunResult {
    let mut first = Vec::new();
    place_hybrid_under_tamer(
        ctx,
        &mut first,
        &crate::card_query::catalog::bt18_095::TRAIT_EXACT_1,
    )?;
    if first.is_empty() {
        return digivolve_named_onto_tamer(
            ctx,
            &crate::card_query::catalog::bt18_095::NAME_EXACT_1,
            &crate::effect_evolution::catalog::bt18_095::IGNORE_ALL,
        );
    }
    Ok(Outcome::then_sequence(first, |ctx, _| {
        digivolve_named_onto_tamer(
            ctx,
            &crate::card_query::catalog::bt18_095::NAME_EXACT_1,
            &crate::effect_evolution::catalog::bt18_095::IGNORE_ALL,
        )
    }))
}

fn security_effect(ctx: &ActivationCtx) -> RunResult {
    let play = pick_free_play_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |card| (tamer_with_inherited)(&card),
        &SEC_PLAY_GATE,
    )?;
    match play {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |_, _| {
            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
        })),
        None => Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-095",
    name: "風は炎に氷牙は剣に",
    card_type: CardType::Option,
    colors: &[Color::Red, Color::Green, Color::Blue],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::TEN_WARRIORS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 Tamer card with inherited effects from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、進化元効果を持つテイマーカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張持有進化元效果的馴獸師卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有进化源效果的驯兽师卡牌。此后，此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may place up to 5 [Hybrid] trait cards with different names from your hand or trash under 1 of your Tamers. Then, 1 of your Tamers with 5 or more cards under it may digivolve into [EmperorGreymon] in the hand or trash, ignoring digivolution requirements and without paying the cost.",
                "【メイン】自分の手札/トラッシュから、特徴に「ハイブリッド体」を持ち、名称の異なるカード5枚までを自分のテイマー1体の下に置ける。その後、下にカードが5枚以上ある自分のテイマー1体を手札/トラッシュの「カイゼルグレイモン」に進化条件を無視してコストを支払わずに進化できる。",
                "【主要】從我方手牌/廢卡區中，可將至多5張擁有「混合體」特徵名稱不同的卡片放置在我方1隻馴獸師下面。之後，我方1隻下面有5張以上卡片的馴獸師可無視進化條件，不需耗費消耗值即可進化成手牌/廢卡區中的「凱撒暴龍獸」。",
                "【主要】可以从我方的手牌/废弃区中，将最多5张拥有“混合体”特征且名称不同的卡牌置于我方1张驯兽师的下方。此后，可以不支付费用将我方1张下方有5张或更多卡牌的驯兽师无视进化条件进化成手牌/废弃区中的“恺撒暴龙兽”。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Red·Green·Blue Tamer so the Option's §4-22 colour requirement (Red·Green·Blue) is met by one host.
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Green, Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Five DIFFERENT-name [Hybrid] cards for the under-placement.
    static H1: CardDef = CardDef {
        number: "T-H1",
        name: "Hyb1mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static H2: CardDef = CardDef {
        number: "T-H2",
        name: "Hyb2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static H3: CardDef = CardDef {
        number: "T-H3",
        name: "Hyb3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static H4: CardDef = CardDef {
        number: "T-H4",
        name: "Hyb4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static H5: CardDef = CardDef {
        number: "T-H5",
        name: "Hyb5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static EMPEROR: CardDef = CardDef {
        number: "T-EMP",
        name: "カイゼルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::DRAGON_WARRIOR],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Tamer-with-inherited (the ＜Security＞ optional play target).
    static INH_TAMER: CardDef = CardDef {
        number: "T-IT",
        name: "Inhtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };

    // effect[1] [Security]: no Tamer-with-inherited to play → declines the optional part, then
    // unconditionally adds this card to the hand.
    #[test]
    fn security_adds_to_hand_with_no_tamer_to_play() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT18-095".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT18-095"),
            "the card was added to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT18-095"),
            "not trashed"
        );
    }

    // effect[1] [Security]: WITH a Tamer-with-inherited in hand, accept the play → it's played free,
    // AND this card still lands in the hand ("then, add this card to the hand" — unconditional).
    #[test]
    fn security_plays_tamer_and_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &INH_TAMER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT18-095".into()];
        g.players[0].hand = vec!["T-IT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IT")),
            "the Tamer-with-inherited was played from hand for free"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT18-095"),
            "this card was also added to the hand"
        );
    }

    // [Main]: place 5 different-name [Hybrid] from hand under the Tamer, then digivolve it into
    // EmperorGreymon from the hand for free.
    #[test]
    fn places_five_hybrid_then_digivolves_into_emperor() {
        let reg = Registry::new(vec![&CARD, &TAMER, &H1, &H2, &H3, &H4, &H5, &EMPEROR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TMR"]));
        g.players[0].hand = vec![
            "BT18-095".into(),
            "T-H1".into(),
            "T-H2".into(),
            "T-H3".into(),
            "T-H4".into(),
            "T-H5".into(),
            "T-EMP".into(),
        ];
        g.players[0].deck = vec!["T-H1".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 60 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The place-under "up to 5" picks: choose option 0 each time (a remaining [Hybrid]).
                DecisionKind::ChooseCards { min: 0, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                } // accept the digivolve gate
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                } // the Tamer host
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseMaterials {
                    options, locations, ..
                } => {
                    let selected = options
                        .iter()
                        .enumerate()
                        .filter_map(|(i, card)| {
                            (card.starts_with("T-H") || locations[i].is_some()).then_some(i)
                        })
                        .collect();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(selected),
                    )
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let selected = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, selected)
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-EMP"),
            "the Tamer (≥5 under) digivolved into EmperorGreymon for free"
        );
        assert!(
            host.stack().len() >= 6,
            "≥5 [Hybrid] under + EmperorGreymon on top"
        );
    }
    #[test]
    fn placement_lands_before_digivolve_and_keeps_the_other_duplicate() {
        let reg = Registry::new(vec![&CARD, &TAMER, &H1, &EMPEROR]);
        for selected in [Some(0), Some(1), None] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 6;
            let mut stack = vec!["T-H1"; if selected.is_some() { 4 } else { 5 }];
            stack.push("T-TMR");
            g.players[0].battle.push(inst(1, &stack));
            g.players[0].hand = vec!["BT18-095".into(), "T-EMP".into()];
            if selected.is_some() {
                g.players[0].hand.push("T-EMP".into());
            }
            g.players[0].deck = vec!["T-H1".into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            let prompt = e.decision().unwrap().clone();
            if selected.is_some() {
                assert_eq!(
                    e.answer_choice(Answer::Indices(vec![0])),
                    StepResult::AwaitDecision,
                    "a card without its destination is incomplete"
                );
                assert_eq!(e.decision(), Some(&prompt));
                assert_eq!(
                    e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                    StepResult::AwaitDecision,
                    "two copies with the same name cannot both be placed"
                );
                assert_eq!(e.decision(), Some(&prompt));
            }
            assert_eq!(
                e.answer_choice(Answer::Indices(
                    selected.map(|index| vec![index, 2]).unwrap_or_default()
                )),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                e.decision().unwrap().kind.selection_kind(),
                DecisionKind::ChooseGrouped { .. }
            ));
            assert_eq!(e.game().players[0].battle[0].stack().len(), 6);
            assert_eq!(e.game().players[0].hand, vec!["T-EMP".to_owned()]);
            let snapshot = e.snapshot();
            let mut restored = Engine::restore(
                serde_json::from_str(&serde_json::to_string(&snapshot).unwrap()).unwrap(),
                &reg,
            );
            let prompt = e.decision().unwrap().clone();
            assert_eq!(
                restored.answer_choice(Answer::Iids(vec![999])),
                StepResult::AwaitDecision
            );
            assert_eq!(restored.decision(), Some(&prompt));
            for run in [&mut e, &mut restored] {
                assert_eq!(
                    run.answer_choice(Answer::Indices(vec![0, 1])),
                    StepResult::Idle
                );
                let done = run.committed();
                assert_eq!(
                    done.players[0].battle[0].stack_top().map(String::as_str),
                    Some("T-EMP")
                );
                assert_eq!(done.players[0].battle[0].stack().len(), 7);
                assert_eq!(done.players[0].hand, vec!["T-H1".to_owned()]);
                assert_eq!(done.memory, 3);
            }
        }
    }
}
