//! BT21-099 Xros Up（クロスアップ） — Option / Purple / play cost 1 / [Hunter].
//! [Effect]
//!   [Main] You may place 1 Digimon card with ＜Save＞ in its text from your hand or trash under any
//!     of your Tamers. Then, 1 of your Digimon may digivolve into a Digimon card with ＜Save＞ in its
//!     text in the trash.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 card with ＜Save＞ in its text and a play cost of 5 or less
//!   from your hand or trash without paying the cost. Then, add this card to the hand.
//!
//! References: Q4625, Q4626, §4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_099::DIGIVOLVE_SOURCE;
use crate::decision::prompt::catalog::bt21_099::DIGIVOLVE_TARGET;
use crate::decision::prompt::catalog::bt21_099::PLACE_CARD;
use crate::decision::prompt::catalog::bt21_099::PLACE_TAMER;
use crate::decision::prompt::catalog::bt21_099::SEC_GATE;

/// "a Digimon card with ＜Save＞ in its text" (§4-23-3 printed superset).
fn save_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt21_099::SAVE_TEXT.matches(&d)
}
/// "a card with ＜Save＞ in its text and a play cost of 5 or less" — the [Security] target.
/// §9-1-1: an Option card is USED, never PLAYED, so 「…を登場できる」 cannot reach one however
/// cheap it is (Q843 is the same shape for a card with no play cost at all).
fn save_le5(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt21_099::SAVE_TEXT.matches(&d)
        && d.is_play_cost_at_most(5)
        && !d.is_option_card()
}

/// clause A: optionally place 1 ＜Save＞ Digimon from hand/trash under a Tamer.
fn place_save_under_tamer(ctx: &Ctx) -> Result<Option<Op>, NeedDecision> {
    let p = ctx.controller;
    let tamers: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    if tamers.is_empty() {
        return Ok(None);
    }
    let mut cands: Vec<(bool, usize, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(save_digimon) {
            cands.push((false, i, c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(save_digimon) {
            cands.push((true, i, c.clone()));
        }
    }
    if cands.is_empty() {
        return Ok(None);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
    let zones: Vec<CardZone> = cands
        .iter()
        .map(|&(is_trash, _, _)| {
            if is_trash {
                CardZone::Trash
            } else {
                CardZone::Hand
            }
        })
        .collect();
    let Some(&pos) = ctx
        .pick_from_cards_zoned_prompt(opts, zones, 0, 1, &PLACE_CARD)?
        .first()
    else {
        return Ok(None);
    };
    let Some((is_trash, index, _)) = cands.get(pos).cloned() else {
        return Ok(None);
    };
    let Some(tamer) = ctx
        .pick_from_iids_prompt(tamers, 1, 1, &PLACE_TAMER)?
        .first()
        .cloned()
    else {
        return Ok(None);
    };
    Ok(Some(if is_trash {
        Op::PlaceTrashCardsUnder {
            order: PlacementOrder::Choose,
            player: p,
            host: tamer,
            indices: vec![index],
            below_top: false,
        }
    } else {
        Op::PlaceUnderTamerFromHand {
            tamer,
            hand_indices: vec![index],
        }
    }))
}

/// clause B: optionally digivolve 1 of your Digimon into a ＜Save＞ Digimon card in the trash for the
/// digivolution cost, using the current trash and selected normal-cost line.
fn digivolve_into_trash_save(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // The trash slots each of your Digimon could digivolve into.
    let per_source: Vec<(Iid, Vec<usize>)> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .map(|source| {
            let slots = ctx.effect_digivolve_candidates(
                &source,
                CardZone::Trash,
                &crate::effect_evolution::catalog::bt21_099::RESPECT.mode(),
                LineScope::PrintedRequirements,
                None,
                &|d| save_digimon(d),
            );
            (source, slots)
        })
        .collect();
    let mut trash_cands: Vec<usize> = per_source
        .iter()
        .flat_map(|(_, slots)| slots.iter().copied())
        .collect();
    trash_cands.sort_unstable();
    trash_cands.dedup();
    if trash_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = trash_cands
        .iter()
        .map(|&i| ctx.game.trash(p)[i].clone())
        .collect();
    let Some(&pos) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_TARGET)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&trash_index) = trash_cands.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    let source_iids: Vec<Iid> = per_source
        .iter()
        .filter(|(_, slots)| slots.contains(&trash_index))
        .map(|(source, _)| source.clone())
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(source_iids, 1, 1, &DIGIVOLVE_SOURCE)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
        controller: p,
        target,
        trash_index,
        payment: Payment::PrintedCost { discount: 0 },
        requirements: crate::effect_evolution::catalog::bt21_099::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

fn main_body(ctx: &Ctx) -> RunResult {
    match place_save_under_tamer(ctx)? {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            digivolve_into_trash_save(ctx)
        })),
        None => digivolve_into_trash_save(ctx),
    }
}

fn security(ctx: &ActivationCtx) -> RunResult {
    let mut ops =
        match play_one_card_from_zones_gated(ctx, &[Zone::Hand, Zone::Trash], save_le5, &SEC_GATE)?
        {
            Outcome::Sequence(v) => v,
            _ => Vec::new(),
        };
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-099",
    name: "クロスアップ",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(1),
    traits: &[crate::TypeTrait::HUNTER],
    effect_texts: &[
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
                "[Main] You may place 1 Digimon card with ＜Save＞ in its text from your hand or trash under any of your Tamers. Then, 1 of your Digimon may digivolve into a Digimon card with ＜Save＞ in its text in the trash.",
                "【メイン】自分の手札/トラッシュから、≪セーブ≫の記述があるデジモンカード1枚を自分のテイマーの下に置ける。その後、自分のデジモン1体をトラッシュの≪セーブ≫の記述があるデジモンカードに進化できる。",
                "【主要】從我方手牌/廢卡區中，可將1張有記載《儲存》的數碼寶貝卡放置在我方馴獸師下面。之後，我方1隻數碼寶貝可以進化成廢卡區中有記載《儲存》的數碼寶貝卡。",
                "【主要】可以从我方的手牌/废弃区中，将1张记述有《保存》的数码宝贝卡牌置于我方驯兽师的下方。此后，可以将我方1只数码宝贝进化成废弃区中记述有《保存》的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 card with ＜Save＞ in its text and a play cost of 5 or less from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、≪セーブ≫の記述がある登場コスト5以下のカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張有記載《儲存》登場消耗值5以下的卡片不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张记述有《保存》且登场费用不高于5的卡牌。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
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
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ＜Save＞-printing Digimon (Lv.4) that digivolves from a purple Lv.3.
    static SAVE4: CardDef = CardDef {
        number: "T-SAVE4",
        name: "Savermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        prints_save: true,
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A ＜Save＞ Lv.3 (a clause-A under-Tamer candidate).
    static SAVE3: CardDef = CardDef {
        number: "T-SAVE3",
        name: "Minisavermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static PURPLE3: CardDef = CardDef {
        number: "T-P3",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main] clause A (hand) + clause B (trash): place a ＜Save＞ Lv.3 under the Tamer, then digivolve
    // the field Lv.3 into the trash ＜Save＞ Lv.4.
    #[test]
    fn main_places_under_tamer_and_digivolves_from_trash() {
        let reg = Registry::new(vec![&CARD, &SAVE4, &SAVE3, &PURPLE3, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-TMR"])); // the Tamer (destination + §4-22 purple)
        g.players[0].battle.push(inst(2, &["T-P3"])); // the Lv.3 digivolve source
        g.players[0].hand = vec!["BT21-099".into(), "T-SAVE3".into()]; // clause-A card in hand
        g.players[0].trash = vec!["T-SAVE4".into()]; // clause-B trash target
        g.players[0].deck = vec!["T-P3".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Two distinct ChooseDigimon picks arrive here: the Tamer destination (options [1])
                // and the digivolve source (options [2]) — answer each with its first legal option.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![*options.first().unwrap_or(&1)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-SAVE3"),
            "the ＜Save＞ Lv.3 placed under the Tamer"
        );
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-SAVE4"),
            "digivolved into the trash ＜Save＞"
        );
        assert_eq!(c.memory, 10 - 1 - 2, "use 1 + the paid digivolve cost 2");
    }

    // Clause B reads the post-placement trash: taking SAVE3 leaves SAVE4 as the fresh target.
    #[test]
    fn main_trash_index_stable_across_both_clauses() {
        let reg = Registry::new(vec![&CARD, &SAVE4, &SAVE3, &PURPLE3, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-TMR"]));
        g.players[0].battle.push(inst(2, &["T-P3"]));
        g.players[0].hand = vec!["BT21-099".into()];
        // Clause A takes SAVE3; clause B must freshly find SAVE4 after that move.
        g.players[0].trash = vec!["T-SAVE3".into(), "T-SAVE4".into()];
        g.players[0].deck = vec!["T-P3".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    // Clause A offers both ＜Save＞ Digimon; after it resolves, clause B offers SAVE4.
                    let pos = options
                        .iter()
                        .position(|c| c == "T-SAVE3")
                        .or_else(|| options.iter().position(|c| c == "T-SAVE4"))
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                // The Tamer destination (options [1]) and digivolve source (options [2]) picks share
                // this arm — answer each with its first legal option.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![*options.first().unwrap_or(&1)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-SAVE3"),
            "SAVE3 placed under the Tamer (from trash)"
        );
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-SAVE4"),
            "clause B found SAVE4 from the resulting trash"
        );
    }

    // §9-1-1: an Option card is USED, never PLAYED. BT12-109 has the ＜Save＞ text and costs 0, so
    // only the card-type half keeps 「…を登場できる」 off it; a Tamer, which IS played, stays in.
    #[test]
    fn the_security_play_skips_an_option_and_keeps_a_tamer() {
        let option = crate::cards::card("BT12-109").expect("BT12-109");
        let tamer = crate::cards::card("BT12-087").expect("BT12-087");
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Save).matches(option)
                && option.is_play_cost_at_most(5)
        );
        assert!(
            !save_le5(LiveCard::loose(option)),
            "an Option is used, not played"
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Save).matches(tamer)
                && save_le5(LiveCard::loose(tamer)),
            "a Tamer is played"
        );
    }

    // [Security]: gated free play of a ＜Save＞ card ≤5 from trash, then ADD THIS CARD to the hand.
    #[test]
    fn security_plays_save_le5_then_returns_self() {
        let reg = Registry::new(vec![&CARD, &SAVE4, &PURPLE3]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (security owner)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-P3"]));
        g.players[0].security = vec!["BT21-099".into()];
        g.players[0].trash = vec!["T-SAVE4".into()]; // cost 5 ＜Save＞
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SAVE4")),
            "the ＜Save＞ card played for free"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT21-099"),
            "this card added to the hand"
        );
    }
}
