//! BT21-066 Arresterdramon（アレスタードラモン） — Digimon / Purple·Red / Lv.4 / DP 6000 / play 6 / Champion / Vaccine /
//!   [Dragon]·[Hero].
//! Digivolve: Purple·Red Lv.3: Cost 3 (the two single-colour OR lines, §4-24). PLUS [Special
//!   Digivolution Condition] [Digivolve] Lv.3 w/＜Save＞ in text or w/[Hero] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] You may play 1 Tamer card with the [Hunter] or [Hero] trait from your
//!     hand without paying the cost.
//!   [On Deletion] You may place 1 Digimon card with ＜Save＞ in its text or the [Hero] trait from your
//!     hand or trash under any of your Tamers. Then, ＜Save＞.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! [Special Play Condition] DigiXros -2: 1 Digimon card w/＜Save＞ in text
//! Q&A references: Q4574.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_066::PLACE_PICK;
use crate::decision::prompt::catalog::bt21_066::PLACE_TAMER;
use crate::decision::prompt::catalog::bt21_066::PLAY_TAMER_GATE;

/// A [Hunter] or [Hero] trait Tamer (the free-play candidate).
fn hunter_or_hero_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && (crate::card_query::catalog::bt21_066::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_066::TRAIT_EXACT_2.matches(&d))
}

/// A Digimon with ＜Save＞ in its text (the printed icon) or the [Hero] trait (the place candidate).
fn save_text_or_hero_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt21_066::SAVE_TEXT.matches(&d)
            || crate::card_query::catalog::bt21_066::TRAIT_EXACT_2.matches(&d))
}

fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], hunter_or_hero_tamer, &PLAY_TAMER_GATE)
}

fn save_after_place(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        save_on_deletion_step(ctx)?.into_iter().collect(),
    ))
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(save_text_or_hero_digimon) {
            cands.push((Zone::Hand, i, c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(save_text_or_hero_digimon) {
            cands.push((Zone::Trash, i, c.clone()));
        }
    }
    let tamers: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    let place = if !cands.is_empty() && !tamers.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
        let zones: Vec<CardZone> = if cands.windows(2).all(|w| w[0].0 == w[1].0) {
            Vec::new()
        } else {
            cands
                .iter()
                .map(|(z, _, _)| match z {
                    Zone::Trash => CardZone::Trash,
                    _ => CardZone::Hand,
                })
                .collect()
        };
        let Some(&j) = ctx
            .pick_from_cards_zoned_prompt(opts, zones, 0, 1, &PLACE_PICK)?
            .first()
        else {
            return save_after_place(ctx);
        };
        let Some((zone, index, _)) = cands.get(j).cloned() else {
            return save_after_place(ctx);
        };
        let tamer = match tamers.as_slice() {
            [only] => only.clone(),
            _ => match ctx
                .pick_from_iids_prompt(tamers, 1, 1, &PLACE_TAMER)?
                .into_iter()
                .next()
            {
                Some(tamer) => tamer,
                None => return save_after_place(ctx),
            },
        };
        Some(match zone {
            Zone::Trash => Op::PlaceTrashCardUnderTamer {
                player: p,
                trash_index: index,
                tamer,
            },
            _ => Op::PlaceUnderTamerFromHand {
                tamer,
                hand_indices: vec![index],
            },
        })
    } else {
        None
    };
    match place {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            save_after_place(ctx)
        })),
        None => save_after_place(ctx),
    }
}
pub static CARD: CardDef = CardDef {
    number: "BT21-066",
    name: "アレスタードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/＜Save＞ in text: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Hero] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["ヒーロー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGON, crate::TypeTrait::HERO],
    // [Special Play Condition] DigiXros -2: 1 Digimon card w/＜Save＞ in text.
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            prints_save: true,
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 Tamer card with the [Hunter] or [Hero] trait from your hand without paying the cost.",
                "【登場時】【進化時】自分の手札から、特徴に「ハンター」/「ヒーロー」を持つテイマーカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】從我方手牌中，1張擁有「狩獵者」/「英雄」特徵的馴獸師卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】可以从我方的手牌中，不支付费用登场1张拥有“猎人”/“HERO”特征的驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may place 1 Digimon card with ＜Save＞ in its text or the [Hero] trait from your hand or trash under any of your Tamers. Then, ＜Save＞.",
                "【消滅時】自分の手札/トラッシュから、≪セーブ≫の記述があるか特徴に「ヒーロー」を持つデジモンカード1枚を自分のテイマーの下に置ける。その後、≪セーブ≫。",
                "【消滅時】從我方手牌/廢卡區中，可將1張有記載《儲存》或擁有「英雄」特徵的數碼寶貝卡放置在我方馴獸師下面。之後，《儲存》。",
                "【消灭时】可以从我方的手牌/废弃区中，将1张记述有《保存》或拥有“HERO”特征的数码宝贝卡牌置于我方驯兽师的下方。此后，《保存》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HUNTER_TAMER: CardDef = CardDef {
        number: "T-HT",
        name: "Hunter Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::HUNTER],
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(CARD.digivolve.iter().any(|r| r.prints_save && r.cost == 2));
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
        assert!(CARD.digixros[0].materials[0].prints_save);
    }

    // [When Digivolving]: play a [Hunter] Tamer from hand for free (separate effect slot from
    // [On Play]'s identical body).
    #[test]
    fn when_digivolving_plays_hunter_tamer_free() {
        let reg = Registry::new(vec![&CARD, &HUNTER_TAMER, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT21-066".into(), "T-HT".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HT")),
            "[Hunter] Tamer played for free on digivolve"
        );
    }

    // [On Deletion]: ＜Save＞ places this card under a Tamer.
    #[test]
    fn on_deletion_saves_under_tamer() {
        static TAMER66: CardDef = CardDef {
            number: "T-TM66",
            name: "Tamer66mon",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static DELETER66: CardDef = CardDef {
            number: "T-DEL66",
            name: "Deletermon66",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
        let reg = Registry::new(vec![&CARD, &TAMER66, &DELETER66]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-066"]));
        g.players[0].battle.push(inst(2, &["T-TM66"]));
        g.players[0].battle.push(inst(3, &["T-DEL66"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;

        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Arresterdramon left the field"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "BT21-066"),
            "Arresterdramon was placed under the Tamer after declining the first step"
        );
    }

    // [On Play]: play a [Hunter] Tamer from hand for free.
    #[test]
    fn on_play_plays_hunter_tamer_free() {
        let reg = Registry::new(vec![&CARD, &HUNTER_TAMER, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-066".into(), "T-HT".into()];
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HT")),
            "[Hunter] Tamer played for free"
        );
    }
}
