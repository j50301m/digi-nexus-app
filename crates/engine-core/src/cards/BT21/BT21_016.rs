//! BT21-016 Shoutmon (King Version)（シャウトモン キングVer.） — Digimon / Red·Yellow / Lv.4 / DP 5000 / play 5 / Champion /
//!   Data / [Mini Dragon]·[Xros Heart]·[Hero].
//! Digivolve: Red/Yellow Lv.3: Cost 3 (the two single-colour OR lines of the printed "Red/Yellow"
//!   requirement, §4-24 — NEVER one `&[Red,Yellow]` AND line). PLUS [Special Digivolution Condition]
//!   [Digivolve] Lv.3 w/[Xros Heart]/[Hero] trait: Cost 2 (two trait OR lines, level 3, colour-agnostic).
//! [Effect]
//!   ＜Raid＞ ＜Piercing＞
//!   [On Deletion] You may place 1 Digimon card with the [Xros Heart], [Blue Flare] or [Hero] trait
//!     from your hand or trash under any of your Tamers. Then, ＜Save＞.
//!   (Rule) Name: Also treated as [Shoutmon].
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! [Special Play Condition] DigiXros -1: 1 Digimon card w/[Xros Heart] trait

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_016::PLACE_PICK;
use crate::decision::prompt::catalog::bt21_016::PLACE_TAMER;

/// "a Digimon card with the [Xros Heart], [Blue Flare] or [Hero] trait".
fn xros_heart_blue_flare_or_hero(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt21_016::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_016::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt21_016::TRAIT_EXACT_3.matches(&d))
}

/// `[On Deletion]`: optionally place a matching Digimon, then resolve ＜Save＞ from the resulting state.
fn save_after_place(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        save_on_deletion_step(ctx)?.into_iter().collect(),
    ))
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx
            .registry
            .get(c)
            .is_some_and(xros_heart_blue_flare_or_hero)
        {
            cands.push((Zone::Hand, i, c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx
            .registry
            .get(c)
            .is_some_and(xros_heart_blue_flare_or_hero)
        {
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
    number: "BT21-016",
    name: "シャウトモン キングVer.",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Xros Heart] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["クロスハート"],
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
    traits: &[
        crate::TypeTrait::MINI_DRAGON,
        crate::TypeTrait::XROS_HEART,
        crate::TypeTrait::HERO,
    ],
    // "(Rule) Name: Also treated as [Shoutmon]" (A7 name-alias).
    also_named: &["シャウトモン"],
    // [Special Play Condition] DigiXros -1: 1 Digimon card w/[Xros Heart] trait.
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            traits: &["クロスハート"],
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 1,
        distinct_numbers: false,
        distinct_names: false,
    }],
    properties: &[Property::Raid, Property::Piercing],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] You may place 1 Digimon card with the [Xros Heart], [Blue Flare] or [Hero] trait from your hand or trash under any of your Tamers. Then, ＜Save＞.",
            "【消滅時】自分の手札/トラッシュから、特徴に「クロスハート」/「ブルーフレア」/「ヒーロー」を持つデジモンカード1枚を自分のテイマーの下に置ける。その後、≪セーブ≫。",
            "【消滅時】從我方手牌/廢卡區中，可將1張擁有「Xros Heart」/「Blue Flare」/「英雄」特徵的數碼寶貝卡放置在我方馴獸師下面。之後，《儲存》。",
            "【消灭时】可以从我方的手牌/废弃区中，将1张拥有“Xros Heart”/“蓝色闪耀”/“HERO”特征的数码宝贝卡牌置于我方驯兽师的下方。此后，《保存》。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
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

    static XROS_HEART: CardDef = CardDef {
        number: "T-XH",
        name: "バリスタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "工藤タイキ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn static_data() {
        assert!(CARD.properties.contains(&Property::Raid));
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(
            crate::test_name_is(&CARD, "シャウトモン"),
            "alias [Shoutmon]"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(CARD.digixros[0].cost_reduction, 1);
    }

    // [On Deletion]: ＜Save＞ this card under a Tamer AND place a [Xros Heart] Digimon from hand under it.
    #[test]
    fn on_deletion_saves_self_and_places_from_hand() {
        let reg = Registry::new(vec![&CARD, &XROS_HEART, &TAMER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks and deletes p0's King Shoutmon
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 40;
        let mut king = inst(1, &["BT21-016"]);
        king.suspended = true; // legal attack target
        g.players[0].battle.push(king);
        g.players[0].battle.push(inst(2, &["T-TM"]));
        g.players[0].hand = vec!["T-XH".into()];
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;

        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    {
                        let tamer = e.game().players[0]
                            .battle
                            .iter()
                            .find(|instance| instance.iid == 2)
                            .expect("Tamer");
                        assert!(
                            tamer.stack().iter().any(|card| card == "T-XH"),
                            "the Save decision observes the completed first placement"
                        );
                    }
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "King Shoutmon deleted"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "BT21-016"),
            "self ＜Save＞d under the Tamer"
        );
        assert!(
            tamer.stack().iter().any(|x| x == "T-XH"),
            "[Xros Heart] placed under the Tamer"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "the [Xros Heart] left the hand"
        );
    }

    // Inherited [Your Turn] +2000 DP: a buried King Shoutmon adds +2000 to its host on your turn.
    #[test]
    fn inherited_plus_2000() {
        let reg = Registry::new(vec![&CARD, &XROS_HEART]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-016", "T-XH"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "5000 carrier + 2000"
        );
    }
}
