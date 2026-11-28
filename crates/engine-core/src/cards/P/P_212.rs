//! P-212 城木明日奈 — tamer; colors purple; play/use cost 3.
//! Level None; DP None; None; None; traits TS.
//! Normal digivolution: [].
//! effect (en): [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.[On Play] ＜Draw 1＞ and trash 1 card in your hand. If this effect trashed a card with the [Three Musketeers] or [TS] trait, delete 1 of your opponent's level 3 Digimon.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。【登場時】≪1ドロー≫し、自分の手札1枚を破棄する。この効果で特徴に「三銃士」/「TS」を持つカードを破棄したなら、Lv.3の相手のデジモン1体を消滅させる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わずに登場させる。
//! effect (zh-Hant): 【我方主要階段開始時】若場上存在對方數碼寶貝，記憶體+1。【登場時】《1抽》、廢除我方手牌1張。若以此效果廢除擁有「三槍手」/「TS」特徵的卡片，消滅對方1隻Lv.3的數碼寶貝。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。
//! effect (zh-Hans): 【登场时】《抽1张卡》，并丢弃我方的1张手牌。若通过此效果丢弃拥有“三枪手”/“TS”特征的卡牌，则消灭对方1只Lv.3的数码宝贝。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。

use crate::card_query::catalog::p_212 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_212::*;

fn memory(ctx: &Ctx) -> RunResult {
    Ok(if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }])
    })
}
fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _| {
            let indices = ctx.pick_from_cards_prompt(ctx.game.own_hand().to_vec(), 1, 1, &COST)?;
            if indices.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::then_sequence(
                vec![Op::TrashFromHand {
                    player: ctx.controller,
                    indices,
                }],
                |ctx, applied| {
                    if !applied.trashed_hand_cards().any(|c| {
                        ctx.registry
                            .get(c)
                            .is_some_and(|d| query::MUSKETEERS.matches(&d) || query::TS.matches(&d))
                    }) {
                        return Ok(Outcome::Nothing);
                    }
                    Ok(ctx
                        .pick_digimon_prompt(
                            Filter::opponent_digimon().min_level(3).max_level(3),
                            false,
                            &TARGET,
                        )?
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::Delete { iid }])
                        }))
                },
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "P-212",
    name: "城木明日奈",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::TS],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| memory(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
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
    effect_texts: &[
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
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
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
                "[On Play] ＜Draw 1＞ and trash 1 card in your hand. If this effect trashed a card with the [Three Musketeers] or [TS] trait, delete 1 of your opponent's level 3 Digimon.",
                "【登場時】≪1ドロー≫し、自分の手札1枚を破棄する。この効果で特徴に「三銃士」/「TS」を持つカードを破棄したなら、Lv.3の相手のデジモン1体を消滅させる。",
                "【登場時】《1抽》、廢除我方手牌1張。若以此效果廢除擁有「三槍手」/「TS」特徵的卡片，消滅對方1隻Lv.3的數碼寶貝。",
                "【登场时】《抽1张卡》，并丢弃我方的1张手牌。若通过此效果丢弃拥有“三枪手”/“TS”特征的卡牌，则消灭对方1只Lv.3的数码宝贝。",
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
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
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
            assert!(
                !e.game().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10)
            );
            assert_eq!(owned(&e, seat).hand.len(), 1);
        }
    }
    #[test]
    fn own_main_start_memory_needs_an_opposing_digimon() {
        for enemy in [false, true] {
            let (mut g, r) = setup(0);
            g.phase = Phase::Breeding;
            g.memory = 0;
            g.players[0].hand.clear();
            g.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            if !enemy {
                g.players[1].battle.clear();
            }
            let mut e = Engine::new(g, &r);
            input(&mut e, &r, Ok(Action::AdvancePhase));
            finish(&mut e, &r, true);
            assert_eq!(e.game().memory, if enemy { 1 } else { 0 });
        }
    }

    fn attack<'r>(e: &mut Engine<'r>, r: &'r Registry, attacker: u32, decline: bool) {
        input(
            e,
            r,
            Ok(Action::Attack {
                attacker,
                target: crate::AttackTarget::Player,
            }),
        );
        finish(e, r, decline);
    }
    #[test]
    fn actual_security_check_plays_this_tamer_without_cost() {
        let (mut g, r) = setup(0);
        g.turn = 1;
        g.memory = -10;
        g.players[0].hand.clear();
        g.players[0].battle.clear();
        g.players[0].security = vec![SecCard::down(CARD.number.into())];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 10, true);
        assert_eq!(top_count(&e, 0, CARD.number), 1);
        assert_eq!(e.game().memory, -10);
    }
    #[test]
    fn unrelated_actual_hand_trash_does_not_delete() {
        let (mut g, r) = setup(0);
        g.players[0].hand = vec![CARD.number.into(), OTHER.number.into()];
        g.players[0].deck = vec![OTHER.number.into(); 20];
        let mut e = Engine::new(g, &r);
        play(&mut e, &r, false);
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
    }
}
