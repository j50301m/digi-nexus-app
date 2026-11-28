//! BT4-083 Cerberusmon（ケルベロモン） — Purple Digimon, Lv.5, DP 6000, play cost 6, Ultimate, [Dark Animal], Vaccine.
//! Digivolve: cost 3 from a Lv.4 Purple.
//! Effect: [On Deletion] Trigger ＜Draw 2＞. (Draw 2 cards from your deck.) Then, trash 1 card in
//!           your hand.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Deletion]` (`When::OnDeletion`): ＜Draw 2＞ is step 1; the trash then picks out of the hand
//! it produced (§3-1-2-2-1: the deck is private, so the cards about to be drawn are not candidates).
//! "Then, trash 1" is mandatory while a candidate exists (an empty hand ⇒ just the draw).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_083::TRASH_ONE;

fn on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _applied| {
            let p = ctx.controller;
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            if hand.is_empty() {
                return Ok(Outcome::Nothing); // nothing to trash
            }
            let pick = ctx
                .pick_from_cards_prompt(hand, 1, 1, &TRASH_ONE)?
                .first()
                .copied()
                .unwrap_or(0);
            Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                player: p,
                indices: vec![pick],
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-083",
    name: "ケルベロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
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
            "[On Deletion] Trigger ＜Draw 2＞. (Draw 2 cards from your deck.) Then, trash 1 card in your hand.",
            "【消滅時】≪2ドロー≫（自分のデッキからカードを2枚引く）。その後、自分の手札を1枚破棄する。",
            "【消滅時】《2抽》（從我方的卡組中抽取2張卡片）。之後，廢除我方1張手牌。",
            "【消灭时】《抽2张卡》（从我方的卡组上方抽取2张卡牌）。此后，丢弃我方的1张手牌。",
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

    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A test Option that deletes 1 of the opponent's Digimon (drives the [On Deletion]).
    fn delete_one(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killer",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_one(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: when Cerberusmon (p1's) is deleted on p0's turn, its OWNER (p1) draws 2 then
    // trashes 1 from hand.
    #[test]
    fn on_deletion_draws_two_then_trashes_one() {
        let reg = Registry::new(vec![&CARD, &OPT, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["T-KILL".into()];
        g.players[1].battle.push(stack_of(10, &["BT4-083"])); // p1's Cerberusmon (sole opp target)
        g.players[1].hand = vec!["T-OPT".into()];
        g.players[1].deck = vec!["T-OPT".into(), "T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        // Resolve: delete iid 10 → Cerberusmon's [On Deletion] for p1 (draw 2, then trash 1).
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // p1's trash-1 pick (the post-draw hand).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // p1 started with 1 hand card, drew 2 (= 3), trashed 1 → 2 in hand, 1 in trash.
        assert_eq!(c.players[1].hand.len(), 2, "drew 2, trashed 1");
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-OPT").count(),
            1
        );
    }

    // §3-1-2-2-1 / §3-2-2 (A−): the trash pick reads the hand ＜Draw 2＞ produced. An empty hand over a
    // stocked deck has nothing to trash — the cards about to be drawn are not candidates.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &OPT]);
        let mut g = Game::new();
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-OPT".into(); 4];
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT4-083".into()),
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
            [crate::OpData::Draw { player: 0, n: 2 }]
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
            "an empty hand has nothing to trash; the deck top is not a candidate"
        );
    }
}
