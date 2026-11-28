//! EX2-041 Dobermon（ドーベルモン） — Digimon / Purple / Lv.4 / DP 4000 / play 5 / Champion / Vaccine /
//!   [Dark Animal].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   When you would play this card from your hand, reduce its play cost by 2 if you have
//!     [Alice McCoy] in play.
//!   [On Deletion] Trash the top 3 cards of your deck. Then, return 1 purple Digimon card or 1 purple
//!     Tamer card from your trash to your hand.
//! [Inherited] (none) / [Security] (none)
//! Q&A: (no official Q&A)
//!
//! - box0 = a declarative `play_cost_mods` self-reduction (§7-1-3, ST9-A family): −2 while the
//!   controller has an [Alice McCoy] in play (read at play time, this card still in hand → `self_iid`
//!   is the `Iid::MAX` sentinel, so the closure reads the controller's board, not `self_iid`).
//! - box1 `[On Deletion]`: the mandatory mill 3 is step 1; the return then picks out of the trash it
//!   produced (Q749: a just-milled card is a legal target BECAUSE it is really in the trash by then).
//!   The return is a single OR-predicate pick → `pick_from_cards` over `(raw_index, card)`
//!   candidates → `Op::MoveToHand`.

use crate::card_query::catalog::ex2_041 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_041::RETURN_PICK;

/// −2 while the controller has an [Alice McCoy] in play (read at play time; the card is still in
/// hand, so read the controller's board, never `self_iid`).
fn play_cost_reduction(c: &PersistentCtx) -> i32 {
    let has_alice = c.game.battle(c.controller).any(|inst| {
        top_card_def(c.game, c.registry, inst.iid())
            .is_some_and(|d| d.matches_name(&query::PRINTED_1))
    });
    if has_alice { 2 } else { 0 }
}

fn is_purple_digimon_or_tamer(d: LiveCard<'_>) -> bool {
    matches!(d.printed_card_type(), CardType::Digimon | CardType::Tamer)
        && d.printed_colors().contains(&Color::Purple)
}

/// "Then, return 1 purple Digimon/Tamer from your trash to your hand" — over the real trash.
fn return_one_purple(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .cloned()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_purple_digimon_or_tamer))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    // Mandatory when a candidate exists (do-what-you-can): min == max == 1.
    let pick = ctx.pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?;
    let Some((raw, _)) = pick.first().and_then(|&pos| cands.get(pos)) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![*raw],
    }]))
}

/// `[On Deletion]`: mill 3, then return 1 purple Digimon/Tamer from the trash it produced.
fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let deck_len = ctx.game.deck_len(p);
    let milled = 3.min(deck_len);
    if milled == 0 {
        return return_one_purple(ctx); // no mill to sequence behind
    }
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck {
            player: p,
            n: milled as u8,
        }],
        |ctx, _applied| return_one_purple(ctx),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-041",
    name: "ドーベルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    play_cost_mods: &[PlayCostMod {
        reduction: play_cost_reduction,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Trash the top 3 cards of your deck. Then, return 1 purple Digimon card or 1 purple Tamer card from your trash to your hand.",
            "【消滅時】自分のデッキの上から3枚破棄する。その後、自分のトラッシュから、紫のデジモンカードか紫のテイマーカード1枚を手札に戻す。",
            "【消滅時】從我方卡組最上面廢除3張卡片。之後，從我方廢卡區中，將1張紫色數碼寶貝卡或紫色馴獸師放回手牌。",
            "【消灭时】丢弃我方卡组最上方的3张卡牌。此后，从我方的废弃区中，将1张紫色数码宝贝卡牌或紫色驯兽师卡牌放回到手牌中。",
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
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ALICE: CardDef = CardDef {
        number: "T-ALICE",
        name: "アリス・マッコイ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static PUR_DIGI: CardDef = CardDef {
        number: "T-PDIG",
        name: "Purpledig",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_DIGI: CardDef = CardDef {
        number: "T-RDIG",
        name: "Reddig",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Play cost is reduced by 2 with an Alice McCoy in play.
    #[test]
    fn play_cost_reduced_with_alice() {
        let reg = Registry::new(vec![&CARD, &ALICE, &PUR_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ALICE"])); // Alice in play
        g.players[0].hand = vec!["EX2-041".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 5 - 3, "paid 5 − 2 = 3 with Alice out");
    }

    // No Alice → full cost.
    #[test]
    fn play_cost_full_without_alice() {
        let reg = Registry::new(vec![&CARD, &PUR_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX2-041".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 5 - 5, "no Alice → full 5 paid");
    }

    // [On Deletion]: mills 3, then returns a purple Digimon from the (post-mill) trash to hand.
    #[test]
    fn on_deletion_mills_then_returns_purple() {
        fn kill(ctx: &Ctx) -> RunResult {
            let iid = ctx
                .all_digimons(crate::FilterData::opponent_digimon())
                .first()
                .cloned();
            Ok(match iid {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }]),
                None => crate::OutcomeData::Nothing,
            })
        }
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killer",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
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
                    run: |ctx| kill(ctx),
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KILLER, &PUR_DIGI, &RED_DIGI]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 activates the killer to delete p0's Dobermon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-KILL"]));
        g.players[0].battle.push(inst(2, &["EX2-041"])); // Dobermon (p0) — will be deleted
        // p0 deck top 3 include a purple Digimon to return.
        g.players[0].deck = vec!["T-RDIG".into(), "T-RDIG".into(), "T-PDIG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            // The just-deleted Dobermon is itself in the trash and is also a purple-Digimon
            // candidate, so target the milled T-PDIG explicitly rather than blindly index 0.
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-PDIG").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PDIG".to_string()),
            "purple Digimon returned to hand"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-RDIG").count(),
            2,
            "reds milled, stay in trash"
        );
    }

    // Q749 (A): a just-milled card is a legal return target BECAUSE it is really in the trash by
    // then. With an empty trash the continuation has no candidate, however many purple Digimon are
    // still in the deck.
    #[test]
    fn the_return_pool_is_the_trash_not_the_deck_about_to_be_milled() {
        let reg = Registry::new(vec![&CARD, &PUR_DIGI]);
        let mut g = Game::new();
        g.players[0].trash = vec![];
        g.players[0].deck = vec!["T-PDIG".into(); 3];
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX2-041".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } = on_deletion(&ctx).expect("no pause")
        else {
            panic!("expected the two-step mill-then-return shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::TrashTopDeck { player: 0, n: 3 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "cards still in the deck are not return candidates"
        );
    }
}
