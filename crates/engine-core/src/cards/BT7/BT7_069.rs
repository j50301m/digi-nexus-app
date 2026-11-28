//! BT7-069 Eyesmon: Scatter Mode（アイズモン：スキャッターモード） — Purple Digimon, Lv.4, DP 4000, play cost 4, Champion,
//! [Dark Dragon], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: [On Deletion] ＜Draw 3＞. (Draw 3 cards from your deck.) Then, trash 2 cards in your hand.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Deletion]` ＜Draw 3＞ then trash 2 (§4-16). Two steps like
//! `common::draw_one_then_trash_one`: the draw is step 1, the trash picks from the hand it produced.
//! "trash 2" is mandatory and capped at how many cards that hand has (forced when ≤2). NOTE the
//! colon in the name.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_069::TRASH_PROMPT;

fn on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, _applied| {
            let p = ctx.controller;
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            if hand.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // "trash 2 cards in your hand" — mandatory; capped at the hand size (forced when ≤2
            // cards exist). `pick_from_cards` auto-resolves when it can't reach `min`.
            let want = hand.len().min(2) as u8;
            let chosen = ctx.pick_from_cards_prompt(hand, want, want, &TRASH_PROMPT)?;
            if chosen.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                player: p,
                indices: chosen,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-069",
    name: "アイズモン：スキャッターモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DARK_DRAGON],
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
            "[On Deletion] ＜Draw 3＞. (Draw 3 cards from your deck.) Then, trash 2 cards in your hand.",
            "【消滅時】≪3ドロー≫（自分のデッキからカードを3枚引く）。その後、自分の手札を2枚破棄する。",
            "【消滅時】《3抽》（從我方的卡組中抽取3張卡片）。之後，廢除我方手牌2張。",
            "【消灭时】《抽3张卡》（从我方的卡组上方抽取3张卡牌）。此后，丢弃我方的2张手牌。",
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

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static C: CardDef = CardDef {
        number: "T-C",
        name: "Cardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Deletion]: Eyesmon loses a battle and is deleted → ＜Draw 3＞ then trash 2 from the
    // (now 3-card) hand. Start hand empty; draw 3 → hand has the 3 drawn cards; trash 2 of them.
    #[test]
    fn on_deletion_draws_three_then_trashes_two() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &C]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        // p0's Eyesmon (4000) attacks p1's suspended 9000 → loses, deleted.
        g.players[0].battle = vec![inst(1, &["BT7-069"], false)];
        g.players[1].battle = vec![inst(2, &["T-ATK"], true)];
        g.players[0].hand = vec![]; // start empty → after draw, hand = the 3 drawn
        g.players[0].deck = vec!["T-C".into(), "T-C".into(), "T-C".into(), "T-C".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // trash 2 of the (post-draw) 3-card hand (positions 0 and 1).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Eyesmon deleted"
        );
        assert_eq!(c.players[0].hand.len(), 1, "drew 3, trashed 2 → 1 left");
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-C").count(),
            2,
            "2 cards trashed from hand"
        );
    }

    // §3-1-2-2-1 / §3-2-2 (A−): the trash pick reads the hand ＜Draw 3＞ produced, never the deck.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &C]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-C".into(), "T-C".into(), "T-C".into()];
        let answers = [Answer::Indices(vec![0, 1])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT7-069".into()),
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
            panic!("expected the two-step draw-then-trash shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 3 }]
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
            "an empty hand has nothing to trash; the deck top 3 are not candidates"
        );
    }
}
