//! BT11-084 BlueMeramon（ブルーメラモン） — Purple Digimon, Lv.5, DP 6000, play cost 8, Ultimate, [Flame], Virus.
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: ＜Retaliation＞ (When this Digimon is deleted in battle, delete the Digimon it battled.)
//!         [When Digivolving] ＜Draw 2＞. (Draw 2 cards from your deck.) Then, trash 2 cards in your
//!         hand.
//! Inherited: [All Turns][Once Per Turn] When you play a Digimon by an effect, gain 1 memory.
//! Security: (none)
//!
//! - printed icon ＜Retaliation＞ (`Property::Retaliation`).
//! - `[When Digivolving]`: ＜Draw 2＞ as step 1, then trash EXACTLY 2 cards from the hand it produced
//!   (mandatory at min(hand, 2); the just-drawn cards are valid trash candidates). §3-1-2-2-1: the
//!   deck is private, so both the count and the candidates are read after the draw, never before.
//! - inherited `[All Turns][Once Per Turn]` (`When::WhenPlayedByEffect`): play a Digimon by an effect
//!   → gain 1 memory (BT7-002 idiom, no turn gate).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_084::TRASH_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _applied| {
            let p = ctx.controller;
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            // §1-3-2 do-what-you-can: trash min(2, the hand the draw produced).
            let n = hand.len().min(2) as u8;
            if n == 0 {
                return Ok(Outcome::Nothing);
            }
            let picked = ctx.pick_from_cards_prompt(hand, n, n, &TRASH_PICK)?;
            if picked.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                player: p,
                indices: picked,
            }]))
        },
    ))
}

fn inherited_play_by_effect(ctx: &Ctx) -> RunResult {
    if !ctx.event.effect_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        if player != ctx.controller {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-084",
    name: "ブルーメラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FLAME],
    properties: &[Property::Retaliation],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Draw 2＞. (Draw 2 cards from your deck.) Then, trash 2 cards in your hand.",
                "【進化時】≪2ドロー≫（自分のデッキからカードを2枚引く）。その後、自分の手札を2枚破棄する。",
                "【進化時】《2抽》（從我方的卡組中抽取2張卡片）。之後，廢除我方手牌2張。",
                "【进化时】《抽2张卡》（从我方的卡组上方抽取2张卡牌）。此后，丢弃我方的2张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When you play a Digimon by an effect, gain 1 memory.",
                "【お互いのターン】[ターンに1回]効果で自分のデジモンが登場したとき、メモリー+1。",
                "【雙方回合】［每回合1次］我方數碼寶貝因效果登場時，記憶體+1。",
                "【双方的回合】[每回合1次]当我方的数码宝贝通过效果登场时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_play_by_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Source4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_retaliation_icon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT11-084"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "printed ＜Retaliation＞"
        );
    }

    // [When Digivolving]: ＜Draw 2＞ then trash 2. A battle digivolution ALSO takes the §8-1-3 draw-1
    // bonus (the shared `do_digivolve_stack` path), so the post-play hand nets: +1 (§8-1-3) + 2
    // (＜Draw 2＞) − 2 (trash) = +1. (The trashed 2 are still asserted.)
    #[test]
    fn digivolving_draws_two_then_trashes_two() {
        let reg = Registry::new(vec![&CARD, &SRC4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // the digivolve source (purple Lv.4)
        g.players[0].hand = vec!["BT11-084".into()]; // BlueMeramon in hand
        g.players[0].deck = vec!["T-FILL".into(); 6]; // plenty to draw
        // After playing BlueMeramon onto the source the hand is empty, then the §8-1-3 draw-1 adds 1
        // before the ＜Draw 2＞/trash-2: 0 + 1 + 2 − 2 = 1.
        let hand_after = 1;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    // trash the first 2 of the post-draw hand.
                    assert!(options.len() >= 2, "at least 2 to trash after drawing");
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // BlueMeramon is now the top of iid 1.
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT11-084"),
            "digivolved into BlueMeramon"
        );
        // hand: 0 (after the play) + §8-1-3 draw 1 + ＜Draw 2＞ − trashed 2 = 1.
        assert_eq!(
            c.players[0].hand.len(),
            hand_after,
            "§8-1-3 draw 1 + ＜Draw 2＞ − trash 2 = net 1"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count(),
            2,
            "trashed 2"
        );
    }

    static HOST84: CardDef = CardDef {
        number: "T-HOST84",
        name: "Hostmon84",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PLAYER84: CardDef = CardDef {
        number: "T-PLY84",
        name: "Playmon84",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::DeckTop,
                            index: ctx.game.deck_len(ctx.controller).saturating_sub(1),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // inherited [All Turns][OPT] `When::WhenPlayedByEffect`: BlueMeramon must be BURIED for
    // ActiveAt::Inherited to be live. An effect-driven Digimon play gains 1 memory.
    #[test]
    fn inherited_gains_memory_on_effect_driven_play() {
        let reg = Registry::new(vec![&CARD, &HOST84, &PLAYER84, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT11-084", "T-HOST84"]));
        g.players[0].battle.push(inst(2, &["T-PLY84"]));
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "inherited box gained 1 memory when a Digimon was played by an effect"
        );
    }

    // §3-1-2-2-1 / §3-2-2 (A−): both the trash COUNT and the trash pick read the hand ＜Draw 2＞
    // produced. An empty hand over a stocked deck has nothing to trash.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT11-084".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            when_digivolving(&ctx).expect("no pause")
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
