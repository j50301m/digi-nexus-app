//! BT14-032 Chuumon（チューモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 /
//!   digivolve Yellow,Black 0 from Lv.2
//! Traits: Beast · Form Rookie · Attribute Virus
//! [Effect] [On Play] Add the top card of your security stack to the hand. Then, you may place 1
//!   card with [Sukamon] in its name from your hand on top of your security stack.
//! [Inherited] [On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.
//! [Security] (none)
//! Q&A: Q2405 — with 0 cards in your security stack you can't add one to the hand, but you MAY still
//!   perform the "place 1 [Sukamon] from your hand on top of your security stack" part. Q2406 — the
//!   card added to the hand from security need NOT be revealed to the opponent.
//!
//! - `[On Play]`: (1) add the TOP security card (the `Vec` tail) to your hand via `Op::MoveToHand
//!   { zone: Security, indices: [top] }` (skipped when security is empty, Q2405); (2) "Then, you may
//!   place 1 [Sukamon]-named card from your hand on top of your security stack" — a labeled yes/no
//!   gate, then a labeled pick over the [Sukamon]-named hand cards, placed face down on top via
//!   `Op::PlaceHandCardOnSecurityTopFacedown`. Step 2 reads the hand the add produced, so the
//!   added security card can itself be the [Sukamon] placed back.
//! - inherited `[On Deletion]`: a mandatory 1-target -3000 DP for the turn (empty board ⇒ skip).

use crate::card_query::catalog::bt14_032 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_032::DEBUFF;
use crate::decision::prompt::catalog::bt14_032::PLACE_PICK;

/// (2) "Then, you may place 1 [Sukamon] card from your hand on top of your security stack." —
/// off the hand the add produced (§15-1-6).
fn place_sukamon_from_hand(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_CONTAINS_SUKAMON.matches(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&j) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first() else {
        return Ok(Outcome::Nothing);
    };
    let Some(&(index, _)) = cands.get(j) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::PlaceHandCardOnSecurityTopFacedown {
            player: p,
            index,
            bottom: false,
            face_up: false,
        },
    ]))
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // (1) Add the top security card (Vec tail) to the hand (skipped on an empty stack, Q2405).
    let sec_len = ctx.game.security_len(p);
    let Some(top_index) = sec_len.checked_sub(1) else {
        return place_sukamon_from_hand(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![top_index],
        }],
        |ctx, _applied| place_sukamon_from_hand(ctx),
    ))
}

fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -3000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT14-032",
    name: "チューモン",
    card_type: CardType::Digimon,
    // One colour, off the printed card. The two-colour digivolve requirement below is a
    // CHOICE of source colour, not part of this card's own identity; folding it in here made
    // the card answer yes to the wrong colour reads.
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【消滅時】ターン終了まで、相手のデジモン1体をDP-3000。",
                "【消滅時】在回合結束前，對方1隻數碼寶貝的DP值-3000。",
                "【消灭时】直到回合结束为止，对方1只数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Add the top card of your security stack to the hand. Then, you may place 1 card with [Sukamon] in its name from your hand on top of your security stack.",
                "【登場時】自分のセキュリティを上から1枚手札に加える。その後、自分の手札から、名称に「スカモン」を含むカード1枚を自分のセキュリティの上に置ける。",
                "【登場時】從我方安全區最上面將1張卡片加入手牌。之後，從我方手牌中，可以將1張名稱包含「大便獸」的卡片放置在我方安全區上面。",
                "【登场时】将我方安防区最上方的1张卡牌加入手牌。此后，可以从我方的手牌中，将1张名称中包含“大便兽”的卡牌置于我方安防区最上方。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SUKAMON: CardDef = CardDef {
        number: "T-SUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: add the top security card to hand, then place a [Sukamon] from hand on top security.
    #[test]
    fn on_play_adds_top_security_then_places_sukamon() {
        let reg = Registry::new(vec![&CARD, &SUKAMON, &SEC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-032".into(), "T-SUKA".into()];
        g.players[0].security = vec![SecCard::down("T-SEC".into())]; // top = T-SEC
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    // Pick the [Sukamon] among the options.
                    let pos = options.iter().position(|c| c == "T-SUKA").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        // The original top security card was added to the hand.
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SEC"),
            "added the top security to hand"
        );
        // A [Sukamon] was placed on top of the security stack.
        assert_eq!(
            c.players[0]
                .security
                .last()
                .map(|s| s.card.number().clone()),
            Some("T-SUKA".to_string()),
            "[Sukamon] placed on top of security"
        );
    }

    // Q2405: with 0 security cards, the add is skipped but the place still happens.
    #[test]
    fn empty_security_skips_add_but_allows_place() {
        let reg = Registry::new(vec![&CARD, &SUKAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-032".into(), "T-SUKA".into()];
        g.players[0].security = vec![]; // empty
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .security
                .last()
                .map(|s| s.card.number().clone()),
            Some("T-SUKA".to_string()),
            "[Sukamon] placed even with empty security (Q2405)"
        );
    }

    static HOST32: CardDef = CardDef {
        number: "T-HOST32",
        name: "Hostmon32",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DEL32: CardDef = CardDef {
        number: "T-DEL32",
        name: "Deletermon32",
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

    // inherited [On Deletion]: Chuumon must be BURIED for ActiveAt::Inherited to be live. Deleting
    // the carrier debuffs 1 opponent Digimon -3000 DP for the turn.
    #[test]
    fn inherited_on_deletion_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &HOST32, &OPP, &DEL32]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-032", "T-HOST32"]));
        g.players[0].battle.push(inst(2, &["T-DEL32"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "opponent got -3000 DP off the inherited [On Deletion] box"
        );
    }

    // §15-1-6 / §3-1-2-2-1 (A−): the [Sukamon] list is read off the hand the add PRODUCED — a
    // [Sukamon] face down in security is not a candidate before it moves.
    #[test]
    fn the_place_list_never_reads_the_face_down_security_card() {
        let reg = Registry::new(vec![&CARD, &SUKAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].hand = vec![];
        g.players[0].security = vec![SecCard::down("T-SUKA".into())];
        let answers: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT14-032".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } = on_play(&ctx).expect("no pause")
        else {
            panic!("expected the two-step add-then-place shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::MoveToHand {
                player: 0,
                zone: CardZone::Security,
                ..
            }]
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
            "on the pre-move board the hand is empty — the face-down security card is no candidate"
        );
    }
}
