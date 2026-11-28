//! P-225 デジラボ — option; colors white; play/use cost 2.
//! Level None; DP None; None; None; traits CS.
//! Normal digivolution: [].
//! effect (en): While you have a [CS] trait Digimon or Tamer on the field, you can ignore this card's color requirements.[Main] ＜Draw 1＞. Then, place this card in the battle area.[Main] ＜Delay＞・By placing the top stacked card of any of your level 4 or higher [CS] trait Digimon as its bottom digivolution card, gain 2 memory.
//! inherited_effect (en): none
//! security_effect (en): [Security] Place this card in the battle area.
//! effect (ja): エリアに特徴に「CS」を持つ自分のデジモン/テイマーがいる間、このカードは色条件を無視できる。【メイン】≪1ドロー≫。その後、このカードをバトルエリアに置く。【メイン】≪ディレイ≫・特徴に「CS」を持つLv.4以上の自分のデジモン1体に重ねられているカードを上から1枚そのデジモンの進化元の下に置くことで、メモリー+2。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをバトルエリアに置く。
//! effect (zh-Hant): 在區域存在我方擁有「CS」特徵的數碼寶貝/馴獸師時，這張卡片可無視顏色條件。【主要】《1抽》。之後，將這張卡片放置在戰鬥區。【主要】《延遲》・將1張疊放在我方1隻擁有「CS」特徵Lv.4以上的數碼寶貝最上面的卡片放置在該數碼寶貝的進化元下面，記憶體+2。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】將這張卡片放置在戰鬥區。
//! effect (zh-Hans): 我方区域中存在拥有“CS”特征的数码宝贝/驯兽师期间，此卡牌可以无视颜色条件。
//! effect (zh-Hans): 【主要】《抽1张卡》。此后，将此卡牌置于战斗区。
//! effect (zh-Hans): 【主要】《延迟》
//! effect (zh-Hans): ·可将重叠在我方1只拥有“CS”特征且Lv.4或更高等级的数码宝贝最上方的1张卡牌置于该数码宝贝的进化源最下方，并使内存值+2。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】将此卡牌置于战斗区。
//! Q5774: はい、可能です。

use crate::card_query::catalog::p_225 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_225::*;

fn waiver(ctx: &PersistentCtx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        (d.is_digimon() || d.is_tamer()) && d.matches_trait(&query::CS_FIELD)
    })
}
fn main(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}
static CYCLE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::CycleTopToBottom {
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon().min_level(4))
                    .into_iter()
                    .filter(|i| {
                        top_card_def(ctx.game, ctx.registry, i)
                            .is_some_and(|d| query::CS.matches(&d))
                    })
                    .collect()
            },
            prompt: &TARGET,
            auto_single: false,
        },
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }]))
    }),
});
static DELAY_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &CYCLE,
});

pub static CARD: CardDef = CardDef {
    number: "P-225",
    name: "デジラボ",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(2),
    traits: &[TypeTrait::CS],
    color_waiver: Some(waiver),
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_STAGE,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "While you have a [CS] trait Digimon or Tamer on the field, you can ignore this card's color requirements.[Main] ＜Draw 1＞. Then, place this card in the battle area.",
                "エリアに特徴に「CS」を持つ自分のデジモン/テイマーがいる間、このカードは色条件を無視できる。【メイン】≪1ドロー≫。その後、このカードをバトルエリアに置く。",
                "在區域存在我方擁有「CS」特徵的數碼寶貝/馴獸師時，這張卡片可無視顏色條件。【主要】《1抽》。之後，將這張卡片放置在戰鬥區。",
                "我方区域中存在拥有“CS”特征的数码宝贝/驯兽师期间，此卡牌可以无视颜色条件。\n【主要】《抽1张卡》。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞・By placing the top stacked card of any of your level 4 or higher [CS] trait Digimon as its bottom digivolution card, gain 2 memory.",
                "【メイン】≪ディレイ≫・特徴に「CS」を持つLv.4以上の自分のデジモン1体に重ねられているカードを上から1枚そのデジモンの進化元の下に置くことで、メモリー+2。",
                "【主要】《延遲》・將1張疊放在我方1隻擁有「CS」特徵Lv.4以上的數碼寶貝最上面的卡片放置在該數碼寶貝的進化元下面，記憶體+2。",
                "【主要】《延迟》\n·可将重叠在我方1只拥有“CS”特征且Lv.4或更高等级的数码宝贝最上方的1张卡牌置于该数码宝贝的进化源最下方，并使内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將這張卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
            ),
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T537-MIDDLE-SOURCE",
        name: "シードラモン",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::XROS_HEART,
            TypeTrait::CS,
            TypeTrait::CHRONICLE,
            TypeTrait::TS,
            TypeTrait::MINERAL,
            TypeTrait::DM,
            TypeTrait::COMPOSITE,
        ],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T537-MIDDLE-MATCH",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        attribute: Attribute::Social,
        traits: &[
            TypeTrait::TS,
            TypeTrait::TITAN,
            TypeTrait::DARK_MASTERS,
            TypeTrait::X_ANTIBODY,
            TypeTrait::CHRONICLE,
            TypeTrait::DM,
            TypeTrait::CS,
            TypeTrait::MINERAL,
            TypeTrait::THREE_MUSKETEERS,
            TypeTrait::XROS_HEART,
            TypeTrait::COMPOSITE,
            TypeTrait::LIBERATOR,
            TypeTrait::NAVI,
        ],
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        number: "T537-MIDDLE-ENEMY",
        name: "Enemy",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T537-MIDDLE-OTHER",
        name: "Other",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T537-MIDDLE-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-MIDDLE-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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
    fn setup(seat: Pid) -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &ENEMY, &OTHER, &TAMER, &DRIVER]);
        let r = Registry::new(cards);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.turn = seat;
        g.memory = if seat == 0 { 10 } else { -10 };
        g.ensure_next_iid(100);
        for p in &mut g.players {
            p.deck = vec![MATCH.number.into(); 20];
            p.security = vec![SecCard::down(OTHER.number.into()); 5];
        }
        g.players[seat].battle = vec![
            Instance::new(1, vec![SOURCE.number.into()]),
            Instance::new(2, vec![MATCH.number.into()]),
        ];
        g.players[1 - seat].battle = vec![
            Instance::new(10, vec![ENEMY.number.into()]),
            Instance::new(11, vec![OTHER.number.into()]),
        ];
        g.players[seat].hand = vec![CARD.number.into(), MATCH.number.into()];
        g.players[seat].trash = vec![
            MATCH.number.into(),
            SOURCE.number.into(),
            OTHER.number.into(),
        ];
        (g, r)
    }
    fn pick(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(pick(selection, false))))
                }
            }
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseRevealedRoles { roles, .. } => common::greedy_role_answer(roles),
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } => Answer::Iids(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                options
                    .iter()
                    .take(usize::from((*min).max(1)))
                    .copied()
                    .collect()
            }),
            DecisionKind::ChooseCards {
                options,
                min,
                allow_none,
                ..
            } => Answer::Indices(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                (0..options.len().min(usize::from((*min).max(1)))).collect()
            }),
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseMode { decline: d, .. } => {
                Answer::Number(if decline { d.unwrap_or(0) as i32 } else { 0 })
            }
            DecisionKind::ChooseNumber { min, .. } => Answer::Number(*min),
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseGrouped {
                groups,
                combos,
                allow_none,
                ..
            } => Answer::Indices(if decline && *allow_none {
                vec![]
            } else if let Some(c) = combos.first() {
                c.clone()
            } else {
                groups
                    .iter()
                    .flat_map(|g| g.eligible.iter().take(usize::from(g.min)))
                    .copied()
                    .collect()
            }),
            other => panic!("unhandled actual decision {other:?}"),
        }
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        for _ in 0..80 {
            let Some(d) = e.decision().cloned() else {
                return;
            };
            assert!(!matches!(
                answer(e, r, pick(&d.kind, decline)),
                StepResult::Failed(_)
            ));
        }
        panic!("actual choices did not finish")
    }
    fn play<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        let p = e.game().turn;
        let a = if CARD.card_type == CardType::Option {
            Action::UseOption {
                player: p,
                hand_idx: 0,
            }
        } else {
            Action::PlayFromHand { player: p, idx: 0 }
        };
        assert!(!matches!(input(e, r, Ok(a)), StepResult::Failed(_)));
        finish(e, r, decline);
    }
    fn owned<'a>(e: &'a Engine<'_>, seat: Pid) -> &'a crate::Player {
        &e.game().players[seat]
    }
    fn top_count(e: &Engine<'_>, seat: Pid, number: &str) -> usize {
        owned(e, seat)
            .battle
            .iter()
            .filter(|i| i.stack_top().is_some_and(|c| c == number))
            .count()
    }
    #[test]
    fn actual_on_play_or_option_main_at_both_seats() {
        for seat in 0..2 {
            let (g, r) = setup(seat);
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, false);
            assert_eq!(top_count(&e, seat, CARD.number), 1);
            assert_eq!(owned(&e, seat).hand.len(), 2);
        }
    }

    #[test]
    fn delay_cycles_the_actual_top_below_existing_under_cards_before_memory_gain() {
        let (mut g, r) = setup(0);
        g.memory = 0;
        g.players[0].hand.clear();
        g.players[0].battle[0] = Instance::new(1, vec![MATCH.number.into(), SOURCE.number.into()]);
        g.players[0]
            .battle
            .push(Instance::new(4, vec![CARD.number.into()]).with_effect_placement());
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::ActivateMain { iid: 4 }));
        finish(&mut e, &r, false);
        assert_eq!(
            owned(&e, 0)
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack(),
            vec![SOURCE.number.to_owned(), MATCH.number.to_owned()]
        );
        assert_eq!(e.game().memory, 2);
        assert_eq!(top_count(&e, 0, CARD.number), 0);
    }
    #[test]
    fn no_under_card_cannot_pay_cycle_cost_but_delay_can_be_consumed() {
        let (mut g, r) = setup(0);
        g.players[0].hand.clear();
        g.players[0]
            .battle
            .push(Instance::new(4, vec![CARD.number.into()]).with_effect_placement());
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::ActivateMain { iid: 4 }));
        finish(&mut e, &r, false);
        assert_eq!(e.game().memory, 10);
        assert_eq!(
            owned(&e, 0).battle[0].stack(),
            vec![SOURCE.number.to_owned()]
        );
    }

    #[test]
    fn security_places_the_checked_option_without_drawing_or_paying() {
        for seat in 0..2 {
            let (mut g, r) = setup(seat);
            g.turn = 1 - seat;
            g.memory = if seat == 0 { -10 } else { 10 };
            g.players[seat].battle.clear();
            g.players[seat].hand.clear();
            g.players[seat].trash.clear();
            g.players[seat].security = vec![SecCard::down(CARD.number.into())];
            let memory = g.memory;
            let mut e = Engine::new(g, &r);
            let action = crate::legal_actions(e.game(), &r)
                .unwrap()
                .into_iter()
                .find(|a| {
                    matches!(
                        a,
                        Action::Attack {
                            attacker: 10,
                            target: crate::AttackTarget::Player
                        }
                    )
                })
                .unwrap();
            input(&mut e, &r, Ok(action));
            finish(&mut e, &r, false);
            assert_eq!(top_count(&e, seat, CARD.number), 1);
            assert!(owned(&e, seat).security.is_empty());
            assert!(owned(&e, seat).hand.is_empty());
            assert!(owned(&e, seat).trash.is_empty());
            assert_eq!(owned(&e, seat).deck.len(), 20);
            assert_eq!(e.game().memory, memory);
            assert!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event, crate::ClientEvent::SecurityChecked { player, revealed, .. } if *player == seat && revealed.card.as_deref() == Some(CARD.number))));
            assert!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event, crate::ClientEvent::EffectActivated { owner, effect_ref: Some(effect), timing: Some(EffectTiming::Security), .. } if *owner == seat && effect.card == CARD.number && effect.id == "security-1")));
        }
    }

    #[test]
    fn cs_color_waiver_requires_an_owned_battle_digimon_or_tamer() {
        static CS_TAMER: CardDef = CardDef {
            number: "T537-MIDDLE-CS-TAMER",
            name: "CS Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            traits: &[TypeTrait::CS],
            ..CardDef::EMPTY
        };
        for seat in 0..2 {
            for source in 0..5 {
                let (mut g, _) = setup(seat);
                let mut cards = crate::cards::all_cards();
                cards.extend([&SOURCE, &MATCH, &ENEMY, &OTHER, &TAMER, &DRIVER, &CS_TAMER]);
                let r = Registry::new(cards);
                g.players[seat].battle.clear();
                g.players[seat].breeding.clear();
                g.players[1 - seat].battle = vec![Instance::new(10, vec![MATCH.number.into()])];
                match source {
                    0 => g.players[seat]
                        .battle
                        .push(Instance::new(1, vec![MATCH.number.into()])),
                    1 => g.players[seat]
                        .battle
                        .push(Instance::new(1, vec![CS_TAMER.number.into()])),
                    2 => g.players[seat]
                        .battle
                        .push(Instance::new(1, vec![TAMER.number.into()])),
                    4 => g.players[seat]
                        .breeding
                        .push(Instance::new(1, vec![MATCH.number.into()])),
                    _ => {}
                }
                g.players[seat].hand = vec![CARD.number.into()];
                let action = crate::legal_actions(&g, &r).unwrap().into_iter().find(
                    |a| matches!(a, Action::UseOption { player, hand_idx: 0 } if *player == seat),
                );
                assert_eq!(
                    action.is_some(),
                    source < 2,
                    "seat {seat}, field source {source}"
                );
                if let Some(action) = action {
                    let mut e = Engine::new(g, &r);
                    input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, false);
                    assert_eq!(top_count(&e, seat, CARD.number), 1);
                    assert_eq!(owned(&e, seat).deck.len(), 19);
                    assert_eq!(owned(&e, seat).hand.len(), 1);
                    assert_eq!(e.game().memory, if seat == 0 { 8 } else { -8 });
                }
            }
        }
    }
}
