//! P-206 デジタルゲートオープン — option; colors white; play/use cost 4.
//! Level None; DP None; None; None; traits .
//! Normal digivolution: [].
//! effect (en): You can ignore this card's color requirements.[Main] Reveal the top 3 cards of your deck. Add 1 Digimon card and 1 Tamer card among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.[Main] ＜Delay＞・You may play 1 Tamer card with the same color as any of your Digimon on the field from your hand with the play cost reduced by 4.
//! inherited_effect (en): none
//! security_effect (en): [Security] You may play 1 Digimon card with a play cost of 3 or less from your hand or trash without paying the cost. Then, add this card to the hand.
//! effect (ja): このカードは色条件を無視できる。【メイン】自分のデッキの上から3枚オープンする。その中のデジモンカード1枚とテイマーカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。【メイン】≪ディレイ≫・自分の手札から、エリアの自分のデジモンと同じ色のテイマーカード1枚を支払う登場コスト-4で登場できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】自分の手札/トラッシュから、登場コスト3以下のデジモンカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。
//! effect (zh-Hant): 這張卡片可無視顏色條件。【主要】從我方卡組最上面翻開3張卡片。將其中1張數碼寶貝卡和1張馴獸師卡加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。【主要】《延遲》・從我方手牌中，1張和我方區域的數碼寶貝顏色相同的馴獸師卡耗費登場消耗值-4即可登場。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】從我方手牌/廢卡區中，1張登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。
//! effect (zh-Hans): 此卡牌可以无视颜色条件。
//! effect (zh-Hans): 【主要】翻开我方卡组最上方的3张卡牌。将其中的1张数码宝贝卡牌和1张驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。
//! effect (zh-Hans): 【主要】《延迟》
//! effect (zh-Hans): ·可以从我方的手牌中，以需支付的登场费用-4登场1张与我方区域中的数码宝贝颜色相同的驯兽师卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】可以从我方的手牌/废弃区中，不支付费用登场1张登场费用不高于3的数码宝贝卡牌。此后，此卡牌加入手牌。
//! Q5201: 指定のカードの色と同じ色を1色でも持っているカードを指します。
//! Q6521: はい、可能です。 エリアに自分のカードが1枚もなくても、色条件を無視して使用することができます。

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_206::*;

fn main(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let selected = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: REVEAL.clone(),
                        groups: vec![RevealGroup::selection(
                            &DIGIMON_GROUP,
                            revealed
                                .iter()
                                .filter(|r| r.is_digimon_card())
                                .map(|r| r.offset)
                                .collect(),
                            (1, 1),
                        )],
                    },
                    RevealRoleSpec {
                        label: REVEAL.clone(),
                        groups: vec![RevealGroup::selection(
                            &TAMER_GROUP,
                            revealed
                                .iter()
                                .filter(|r| r.is_tamer_card())
                                .map(|r| r.offset)
                                .collect(),
                            (1, 1),
                        )],
                    },
                ],
                &REVEAL,
            )?;
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(selected.into_iter().flatten().collect())],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}
fn play(ctx: &Ctx) -> RunResult {
    let colors: Vec<_> = ctx
        .game
        .battle(ctx.controller)
        .chain(ctx.game.breeding(ctx.controller))
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon()))
        .flat_map(|i| ctx.game.effective_colors(ctx.registry, &i.iid()))
        .collect();
    let cards: Vec<_> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.is_tamer_card() && d.printed_colors().iter().any(|c| colors.contains(c))
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let Some(index) = ctx
        .pick_from_cards_prompt(cards.iter().map(|(_, c)| c.clone()).collect(), 0, 1, &PLAY)?
        .first()
        .and_then(|i| cards.get(*i))
        .map(|(i, _)| *i)
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: ctx.controller,
        zone: Zone::Hand,
        index,
        payment: Payment::PrintedCost { discount: 4 },
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}
fn security(ctx: &Ctx) -> RunResult {
    if let Some(op) = pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], |d| {
        d.is_digimon_card() && d.is_play_cost_at_most(3)
    })? {
        Ok(Outcome::then_sequence(vec![op], |_, _| {
            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
        }))
    } else {
        Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
    }
}
static PLAY_STAGE: EffectStage = EffectStage::Process(|ctx, _| play(ctx));
static DELAY_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &PLAY_STAGE,
});

pub static CARD: CardDef = CardDef {
    number: "P-206",
    name: "デジタルゲートオープン",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    color_waiver: Some(|_| true),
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
                run: |ctx| security(ctx),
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
                "You can ignore this card's color requirements.[Main] Reveal the top 3 cards of your deck. Add 1 Digimon card and 1 Tamer card among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "このカードは色条件を無視できる。【メイン】自分のデッキの上から3枚オープンする。その中のデジモンカード1枚とテイマーカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "這張卡片可無視顏色條件。【主要】從我方卡組最上面翻開3張卡片。將其中1張數碼寶貝卡和1張馴獸師卡加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "此卡牌可以无视颜色条件。\n【主要】翻开我方卡组最上方的3张卡牌。将其中的1张数码宝贝卡牌和1张驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。",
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
                "[Main] ＜Delay＞・You may play 1 Tamer card with the same color as any of your Digimon on the field from your hand with the play cost reduced by 4.",
                "【メイン】≪ディレイ≫・自分の手札から、エリアの自分のデジモンと同じ色のテイマーカード1枚を支払う登場コスト-4で登場できる。",
                "【主要】《延遲》・從我方手牌中，1張和我方區域的數碼寶貝顏色相同的馴獸師卡耗費登場消耗值-4即可登場。",
                "【主要】《延迟》\n·可以从我方的手牌中，以需支付的登场费用-4登场1张与我方区域中的数码宝贝颜色相同的驯兽师卡牌。",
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
                "[Security] You may play 1 Digimon card with a play cost of 3 or less from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、登場コスト3以下のデジモンカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张登场费用不高于3的数码宝贝卡牌。此后，此卡牌加入手牌。",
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
    fn delay_matches_any_shared_color_and_reduces_tamer_play_cost() {
        let (mut g, r) = setup(0);
        g.players[0].hand = vec![TAMER.number.into()];
        g.players[0]
            .battle
            .push(Instance::new(4, vec![CARD.number.into()]).with_effect_placement());
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::ActivateMain { iid: 4 }));
        finish(&mut e, &r, false);
        assert_eq!(top_count(&e, 0, TAMER.number), 1);
        assert_eq!(e.game().memory, 10);
        assert_eq!(top_count(&e, 0, CARD.number), 0);
    }
    #[test]
    fn q6521_unconditional_color_waiver_needs_no_field_card() {
        let (mut g, r) = setup(0);
        g.players[0].battle.clear();
        assert!(
            crate::legal_actions(&g, &r)
                .unwrap()
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
        let mut e = Engine::new(g, &r);
        play(&mut e, &r, false);
        assert_eq!(top_count(&e, 0, CARD.number), 1);
    }
    #[test]
    fn security_decline_still_returns_the_option_to_hand() {
        let (mut g, r) = setup(0);
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.clear();
        g.players[0].security = vec![SecCard::down(CARD.number.into())];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 10, true);
        assert!(owned(&e, 0).hand.iter().any(|c| c == CARD.number));
        assert_eq!(top_count(&e, 0, MATCH.number), 0);
    }

    #[test]
    fn accepted_security_play_from_either_zone_still_returns_the_checked_option() {
        for seat in 0..2 {
            for from_trash in [false, true] {
                let (mut g, r) = setup(seat);
                g.turn = 1 - seat;
                g.memory = if seat == 0 { -10 } else { 10 };
                g.players[seat].battle.clear();
                g.players[seat].hand.clear();
                g.players[seat].trash.clear();
                if from_trash {
                    g.players[seat].trash.push(MATCH.number.into());
                } else {
                    g.players[seat].hand.push(MATCH.number.into());
                }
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
                assert_eq!(top_count(&e, seat, MATCH.number), 1);
                assert_eq!(top_count(&e, seat, CARD.number), 0);
                assert_eq!(owned(&e, seat).hand.len(), 1);
                assert_eq!(owned(&e, seat).hand[0], CARD.number);
                assert!(owned(&e, seat).trash.is_empty());
                assert!(owned(&e, seat).security.is_empty());
                assert_eq!(e.game().memory, memory);
                assert!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event, crate::ClientEvent::SecurityChecked { player, revealed, .. } if *player == seat && revealed.card.as_deref() == Some(CARD.number))));
                assert!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event, crate::ClientEvent::EffectActivated { owner, effect_ref: Some(effect), timing: Some(EffectTiming::Security), .. } if *owner == seat && effect.card == CARD.number && effect.id == "security-1")));
            }
        }
    }
}
