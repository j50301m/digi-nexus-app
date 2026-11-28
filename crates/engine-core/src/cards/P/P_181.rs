//! P-181 Royal Base / ローヤルベース — option; green,black.
//! Lv: None; DP: None; play cost: 2; form: None; attribute: None.
//! Traits: ローヤルベース.
//! Digivolve: [].
//! effect (en): [Security] [Your Turn] [Once Per Turn] When any of your Digimon would digivolve into a Digimon card with the [Royal Base] trait, reduce the digivolution cost by 1.[Main] Add your top security card to the hand. Then, place this card face up as your bottom security card.
//! inherited_effect (en): none
//! security_effect (en): [Security] You may play 1 level 5 or lower Digimon card with the [Royal Base] trait from your hand without paying the cost.
//! effect (ja): {セキュリティ}【自分のターン】[ターンに1回]自分のデジモンが特徴に「ローヤルベース」を持つデジモンカードに進化するとき、支払う進化コスト-1。【メイン】自分のセキュリティを上から1枚手札に加える。その後、このカードを自分のセキュリティの下に表向きで置く。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】自分の手札から、特徴に「ローヤルベース」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。
//! effect (zh-Hant): ［安全區］【我方回合】［每回合1次］我方數碼寶貝進化為擁有「皇家基地」特徵的數碼寶貝卡時，耗費進化消耗值-1。【主要】從我方安全區最上面將1張卡片加入手牌。之後，將這張卡片正面朝上放置在我方安全區下面。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】從我方手牌中，1張擁有「皇家基地」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。
//! effect (zh-Hans): [安防]【我方的回合】[每回合1次]当我方数码宝贝将要进化成拥有“皇家基地”特征的数码宝贝卡牌时，需支付的进化费用-1。
//! effect (zh-Hans): 【主要】将我方安防区最上方的1张卡牌加入手牌。此后，将此卡牌正面朝上置于我方安防区的最下方。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】可以从我方的手牌中，不支付费用登场1张拥有“皇家基地”特征且等级不高于Lv.5的数码宝贝卡牌。
//! Q&A: Q4850, Q4851, Q4852, Q4853, Q4854.

use crate::card_query::catalog::p_181 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_181::*;

fn main_effect(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let n = ctx.game.security_len(ctx.controller);
    if n > 0 {
        ops.push(Op::MoveToHand {
            player: ctx.controller,
            zone: CardZone::Security,
            indices: vec![n.saturating_sub(1)],
        });
    }
    ops.push(Op::PlaceThisCardFaceUpOnSecurityBottom);
    Ok(Outcome::Sequence(ops))
}
fn discount(ctx: &Ctx) -> RunResult {
    let Event::WouldDigivolve { into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    Ok(
        if your_digimon_is_digivolving(ctx)
            && ctx
                .registry
                .get(into)
                .is_some_and(|d| d.is_digimon_card() && query::ROYAL.matches(&d))
        {
            Outcome::replace(Replace::ReduceDigivolveCost(1))
        } else {
            Outcome::Nothing
        },
    )
}
fn security(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |d| d.is_digimon_card() && d.printed_level().at_most(5) && query::ROYAL.matches(&d),
        &PLAY,
    )
}

pub static CARD: CardDef = CardDef {
    number: "P-181",
    name: "ローヤルベース",
    card_type: CardType::Option,
    colors: &[Color::Green, Color::Black],
    play_cost: CardNumber::new(2),
    traits: &[TypeTrait::ROYAL_BASE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-discount",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Security] [Your Turn] [Once Per Turn]",
                "{セキュリティ}【自分のターン】[ターンに1回]",
                "［安全區］【我方回合】［每回合1次］",
                "[安防]【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Security] [Your Turn] [Once Per Turn] When any of your Digimon would digivolve into a Digimon card with the [Royal Base] trait, reduce the digivolution cost by 1.",
                "{セキュリティ}【自分のターン】[ターンに1回]自分のデジモンが特徴に「ローヤルベース」を持つデジモンカードに進化するとき、支払う進化コスト-1。",
                "［安全區］【我方回合】［每回合1次］我方數碼寶貝進化為擁有「皇家基地」特徵的數碼寶貝卡時，耗費進化消耗值-1。",
                "[安防]【我方的回合】[每回合1次]当我方数码宝贝将要进化成拥有“皇家基地”特征的数码宝贝卡牌时，需支付的进化费用-1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Add your top security card to the hand. Then, place this card face up as your bottom security card.",
                "【メイン】自分のセキュリティを上から1枚手札に加える。その後、このカードを自分のセキュリティの下に表向きで置く。",
                "【主要】從我方安全區最上面將1張卡片加入手牌。之後，將這張卡片正面朝上放置在我方安全區下面。",
                "【主要】将我方安防区最上方的1张卡牌加入手牌。此后，将此卡牌正面朝上置于我方安防区的最下方。",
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
                "[Security] You may play 1 level 5 or lower Digimon card with the [Royal Base] trait from your hand without paying the cost.",
                "【セキュリティ】自分の手札から、特徴に「ローヤルベース」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌中，1張擁有「皇家基地」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌中，不支付费用登场1张拥有“皇家基地”特征且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Security,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| discount(ctx),
            },
        ),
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
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T537-EARLY-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::TS,
            TypeTrait::ROYAL_BASE,
            TypeTrait::SOC,
            TypeTrait::OLYMPOS_XII,
            TypeTrait::APPMON,
        ],
        ..CardDef::EMPTY
    };
    static TARGET: CardDef = CardDef {
        number: "T537-EARLY-TARGET",
        name: "Target",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECOND: CardDef = CardDef {
        number: "T537-EARLY-SECOND",
        name: "Second",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T537-EARLY-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T537-EARLY-MATCH",
        name: "Match",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[
            TypeTrait::TS,
            TypeTrait::LIBERATOR,
            TypeTrait::ROYAL_BASE,
            TypeTrait::WICKED_GOD,
        ],
        digivolve: &[DigivolveReq {
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T537-EARLY-EVOLUTION",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[TypeTrait::TS, TypeTrait::ROYAL_BASE, TypeTrait::DINOSAUR],
        digivolve: &[DigivolveReq {
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-EARLY-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup() -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE, &TARGET, &SECOND, &TAMER, &MATCH, &EVOLUTION, &DRIVER,
        ]);
        let registry = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 100;
        game.manual_breeding_skip = true;
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
        game.players[1].battle = vec![Instance::new(10, vec![TARGET.number.into()])];
        for p in &mut game.players {
            p.deck = vec![TARGET.number.into(); 12];
            p.security = vec![SecCard::down(TARGET.number.into()); 3];
        }
        (game, registry)
    }
    fn choose(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(choose(selection, false))))
                }
            }
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } if decline && (*min == 0 || *allow_none) => Answer::Iids(vec![]),
            DecisionKind::ChooseCards {
                min, allow_none, ..
            } if decline && (*min == 0 || *allow_none) => Answer::Indices(vec![]),
            DecisionKind::ChooseRevealedRoles { roles, .. } => {
                let mut used = std::collections::BTreeSet::new();
                Answer::RoleIndices(
                    roles
                        .iter()
                        .map(|r| {
                            r.groups
                                .iter()
                                .flat_map(|g| {
                                    let chosen = g
                                        .eligible
                                        .iter()
                                        .filter(|i| !used.contains(*i))
                                        .take(usize::from(g.min))
                                        .copied()
                                        .collect::<Vec<_>>();
                                    used.extend(chosen.iter().copied());
                                    chosen
                                })
                                .collect()
                        })
                        .collect(),
                )
            }
            other => crate::card_test_choices::first_complete_selection(other),
        }
    }
    fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, decline: bool) {
        for _ in 0..64 {
            let Some(d) = engine.decision().cloned() else {
                return;
            };
            let a = choose(&d.kind, decline);
            assert!(!matches!(
                answer(engine, registry, a),
                StepResult::Failed(_)
            ));
        }
        panic!("real public choices did not complete")
    }
    fn act<'r>(engine: &mut Engine<'r>, registry: &'r Registry, action: Action, decline: bool) {
        assert!(!matches!(
            input(engine, registry, Ok(action)),
            StepResult::Failed(_)
        ));
        finish(engine, registry, decline);
    }
    #[test]
    fn main_places_face_up_even_with_empty_security() {
        for count in [0, 3] {
            let (mut g, r) = setup();
            g.players[0].security.truncate(count);
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
                false,
            );
            assert_eq!(e.game().players[0].security.len(), count.max(1));
            assert_eq!(e.game().players[0].security[0].card, CARD.number);
            assert!(e.game().players[0].security[0].faceup);
            assert_eq!(e.game().players[0].hand.len(), usize::from(count > 0));
        }
    }
    #[test]
    fn face_up_security_discount_is_once_per_turn() {
        let (mut g, r) = setup();
        g.players[0].hand = vec![EVOLUTION.number.into(), EVOLUTION.number.into()];
        g.players[0].battle = vec![
            Instance::new(1, vec![MATCH.number.into()]),
            Instance::new(2, vec![MATCH.number.into()]),
        ];
        g.players[0].security = vec![SecCard::up(CARD.number.into())];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            false,
        );
        assert_eq!(e.game().memory, 8);
        act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            false,
        );
        assert_eq!(e.game().memory, 5);
    }
    #[test]
    fn checked_security_plays_royal_lv5_or_lower_from_hand() {
        let (mut g, r) = setup();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.clear();
        g.players[0].hand = vec![MATCH.number.into()];
        g.players[0].security = vec![SecCard::down(CARD.number.into())];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            false,
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some(MATCH.number))
        );
        assert!(e.game().players[0].security.is_empty());
    }
}
