//! BT23-015 Phoenixmon（ホウオウモン） — Digimon / Red / Lv.6 / DP 11000 / play 11 / Mega / Vaccine /
//!   [Holy Beast]/[Zaxon]/[CS].
//! Digivolve: Red Lv.5: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS] trait: Cost 3.
//! [Effect]
//!   When this card would be played, if you have a Tamer with the [Zaxon] trait, reduce the play
//!     cost by 5.
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] Delete 1 of your opponent's
//!     Digimon with 9000 DP or less. Then, you may return up to 3 non-Digi-Egg cards from their
//!     trash to the bottom of the deck.
//!   [On Deletion] Place this card face up as the bottom security card.
//! [Inherited] (none) / [Security] (none)
//! Q&A: Q5230 — the just-deleted card CAN be returned by the "then" clause; its pending
//!     [On Deletion] then can't activate (§15-4-4).
//!   Q5231-5234 — face-up security cards stay revealed, check normally, their [Security] effects
//!     trigger, and a shuffle turns them face down.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_015::DELETE_PICK;
use crate::decision::prompt::catalog::bt23_015::RETURN_PICK;

/// "if you have a Tamer with the [Zaxon] trait" — the controller's face-up battle-area Tamers.
fn has_zaxon_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
            d.is_tamer() && crate::card_query::catalog::bt23_015::TRAIT_EXACT_1.matches(&d)
        })
    })
}

/// `When::WouldBePlayed`: with a [Zaxon] Tamer, reduce this card's play cost by 5.
fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != "BT23-015" || !has_zaxon_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(5)))
}

/// `[On Play][When Digivolving][When Attacking][OPT]`: delete 1 opponent Digimon ≤9000 DP, then
/// return up to 3 non-Digi-Egg cards from their trash to their deck's bottom.
fn delete_then_return(ctx: &Ctx) -> RunResult {
    let opponent = 1 - ctx.controller;
    let cap = CardNumber::new(9000_i32).plus(ctx.dp_deletion_cap_bonus());
    let target =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)?;
    match target {
        // The delete is step 1, and the "then" reads the trash the board really
        // has (§15-8-3-7). Q5230's just-deleted stack IS in that trash by then — an ordinary trash
        // entry, not a forecast of this effect's own op, and not a read of a field instance's cards.
        Some(iid) => Ok(Outcome::then_sequence(
            vec![Op::Delete { iid }],
            move |ctx, _applied| then_return_up_to_3(ctx, opponent),
        )),
        None => then_return_up_to_3(ctx, opponent),
    }
}

/// "Then, you may return up to 3 non-Digi-Egg cards from their trash to the bottom of their deck."
/// Tokens never reach the trash (§4-21), so the `token` filter is belt-and-braces.
fn then_return_up_to_3(ctx: &Ctx, opponent: Pid) -> RunResult {
    let pool: Vec<(usize, CardId)> = ctx
        .game
        .trash(opponent)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() != CardType::DigiEgg && !d.is_token())
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if pool.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "up to 3" mass pick — labeled, NOT gated.
    let picks = ctx.for_ordered_placement(
        ctx.pick_from_cards_prompt(
            pool.iter().map(|(_, c)| c.clone()).collect(),
            0,
            3,
            &RETURN_PICK,
        ),
        &[],
    )?;
    let cards: Vec<(Zone, usize)> = picks
        .iter()
        .filter_map(|&i| pool.get(i).map(|(index, _)| (Zone::Trash, *index)))
        .collect();
    if cards.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::PlaceCardsOnDeckBottom {
        order: PlacementOrder::Selected,
        player: opponent,
        cards,
    }]))
}

/// `[On Deletion]`: place this card (just trashed) face up as the bottom security card.
fn on_deletion_to_bottom_security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Use the original source; another same-number copy cannot replace it.
    let Some(index) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
        player: p,
        index,
        top: false,
        face_up: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-015",
    name: "ホウオウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
        crate::TypeTrait::ZAXON,
        crate::TypeTrait::CS,
    ],
    effect_texts: &[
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
                "[On Deletion] Place this card face up as the bottom security card.",
                "【消滅時】このカードをセキュリティの下に表向きで置く。",
                "【消滅時】將這張卡片正面朝上放置在安全區下面。",
                "【消灭时】将此卡牌正面朝上置于安防区的最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with 9000 DP or less. Then, you may return up to 3 non-Digi-Egg cards from their trash to the bottom of the deck.",
                "【登場時】【進化時】【アタック時】[ターンに1回]DP9000以下の相手のデジモン1体を消滅させる。その後、相手のトラッシュから、デジタマカード以外のカード3枚までをデッキの下に戻せる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］消滅對方1隻DP值9000以下的數碼寶貝。之後，從對方廢卡區中，可將至多3張數碼蛋卡以外的卡片放回卡組下面。",
                "【登场时】【进化时】【攻击时】[每回合1次]消灭对方1只DP不高于9000的数码宝贝。此后，可以从对方的废弃区中，将最多3张数码蛋卡牌以外的卡牌放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if you have a Tamer with the [Zaxon] trait, reduce the play cost by 5.",
                "このカードが登場するとき、特徴に「ザクソン」を持つ自分のテイマーがいるなら、支払う登場コスト-5。",
                "這張卡片登場時，若場上存在我方擁有「ZAXON」特徵的馴獸師，耗費登場消耗值-5。",
                "当此卡牌将要登场时，若我方场上存在拥有“Zaxon”特征的驯兽师，则需支付的登场费用-5。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_reduce(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| delete_then_return(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_to_bottom_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ZAXON_TAMER: CardDef = CardDef {
        number: "T-ZT",
        name: "Zaxon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ZAXON],
        ..CardDef::EMPTY
    };
    static OPP9K: CardDef = CardDef {
        number: "T-O9",
        name: "Opp9kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g
    }

    // WouldBePlayed: with a [Zaxon] Tamer the play cost 11 is reduced by 5 (memory 6 → 0).
    #[test]
    fn zaxon_tamer_reduces_play_cost_by_5() {
        let reg = Registry::new(vec![&CARD, &ZAXON_TAMER]);
        let mut g = base();
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-ZT"]));
        g.players[0].hand = vec!["BT23-015".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            e.committed().memory,
            0,
            "cost 11 − 5 = 6 paid from 6 memory"
        );
    }

    // Without a [Zaxon] Tamer the full 11 is due — the memory crosses to the opponent's side
    // (§4-1: 6 − 11 = −5), proving no reduction was applied.
    #[test]
    fn no_zaxon_tamer_full_cost() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.memory = 6;
        g.players[0].hand = vec!["BT23-015".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-015")),
            "the play itself is legal"
        );
        assert_eq!(c.memory, -5, "the full unreduced 11 was paid (6 − 11 = −5)");
    }

    // [On Play][OPT]: delete the ≤9000 foe, then return the just-deleted card (offered per Q5230)
    // to the bottom of the opponent's deck — its trash never keeps it.
    #[test]
    fn on_play_deletes_then_returns_deleted_card_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &ZAXON_TAMER, &OPP9K, &FILLER]);
        let mut g = base();
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-ZT"]));
        g.players[0].hand = vec!["BT23-015".into()];
        g.players[1].battle.push(inst(10, &["T-O9"]));
        g.players[1].trash = vec!["T-FILL".into()];
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10), "the 9000 DP foe is deletable");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    // Pool = opp trash (T-FILL) + the to-be-deleted stack (T-O9, Q5230).
                    let pos = options
                        .iter()
                        .position(|c| c == "T-O9")
                        .expect("deleted card offered");
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe was deleted"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-O9"),
            "the deleted card went to the bottom of their deck"
        );
        assert!(
            !c.players[1].trash.iter().any(|x| x == "T-O9"),
            "it did not stay in the trash"
        );
    }

    /// The "then" reads the opponent's trash the board REALLY has after the
    /// delete (§15-8-3-7), so a delete the board refused contributes nothing to the pool. The old
    /// single-step spelling built the pool as "trash NOW + the target's stack", which offered cards
    /// that never left the field — pick one and the effect returns a card from the battle area.
    #[test]
    fn a_prevented_delete_puts_nothing_in_the_return_pool() {
        let reg = Registry::new(vec![&CARD, &ZAXON_TAMER, &OPP9K, &FILLER]);
        let mut g = base();
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-ZT"]));
        g.players[0].hand = vec!["BT23-015".into()];
        // The only legal delete target — and it can't be deleted by an effect (§15-1-3).
        let mut shielded = inst(10, &["T-FILL", "T-O9"]);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].trash = vec!["T-FILL".into()];
        g.players[1].deck = vec!["T-FILL".into()];
        let mut pools: Vec<Vec<String>> = Vec::new();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseCards { options, .. } => {
                    pools.push(options.clone());
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune Digimon was NOT deleted"
        );
        assert_eq!(
            pools,
            vec![vec!["T-FILL".to_string()]],
            "the return pool is the opponent's REAL trash — the survivor's stack (T-O9 over \
             T-FILL) is not in it"
        );
    }

    // [On Deletion]: Phoenixmon is deleted → it is placed FACE UP as the BOTTOM security card.
    #[test]
    fn on_deletion_places_self_face_up_bottom_security() {
        let reg = Registry::new(vec![&CARD, &FILLER, &DELETER]);
        let mut g = base();
        g.turn = 1;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["BT23-015"]));
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            2,
            "Phoenixmon joined the security stack"
        );
        let bottom = c.players[0].security.first().expect("bottom security card");
        assert_eq!(
            bottom.card.as_str(),
            "BT23-015",
            "placed as the BOTTOM card"
        );
        assert!(bottom.faceup, "placed FACE UP");
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT23-015"),
            "not left in the trash"
        );
    }
}
