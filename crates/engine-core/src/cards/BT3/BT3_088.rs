//! BT3-088 LadyDevimon（レディーデビモン） — Purple Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Fallen Angel],
//! Virus.
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: [When Digivolving] Trigger ＜Draw 2＞. (Draw 2 cards from your deck.) Then, trash 2 cards
//!         in your hand.
//! Inherited: [Your Turn] [Once Per Turn] When you use an Option card, delete 1 of your opponent's
//!            level 3 Digimon.
//! Security: (none)
//!
//! Whole-card ownership: two boxes.
//! - `[When Digivolving]` ＜Draw 2＞ as step 1, then trash 2 out of the hand that draw produced
//!   (§3-1-2-2-1: the deck is private, so the cards about to be drawn are not candidates). "Trash 2"
//!   is mandatory (§1-3-2 do-what-you-can: with fewer than 2 cards in hand, trash what you can).
//! - Inherited `[Your Turn][Once Per Turn]` `When::WhenOptionUsed` (N4 broadcast): scoped to the
//!   controller's own turn and "YOU use" (`event.player == controller`), then a mandatory delete of
//!   1 opponent **level 3** Digimon. No opponent level-3 Digimon ⇒ `Outcome::Nothing` (which does
//!   NOT spend the §15-14-1 once-per-turn key).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_088::DELETE_LV3;
use crate::decision::prompt::catalog::bt3_088::TRASH_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _applied| {
            let p = ctx.controller;
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            // "Trash 2" — §1-3-2 do-what-you-can: trash min(2, available).
            let want = hand.len().min(2) as u8;
            if want == 0 {
                return Ok(Outcome::Nothing);
            }
            let chosen = ctx.pick_from_cards_prompt(hand, want, want, &TRASH_PICK)?;
            if chosen.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // `Op::TrashFromHand` removes high→low and dedups internally, so the raw chosen
            // indices are safe to pass through as-is.
            Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                player: p,
                indices: chosen,
            }]))
        },
    ))
}

fn inherited_option_used_delete_lv3(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // "When YOU use an Option card" — scope the broadcast to the controller as the user.
    let Event::OptionUsed { player, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "delete 1 of your opponent's level 3 Digimon" — mandatory; exactly level 3.
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &DELETE_LV3,
    )?
    else {
        return Ok(Outcome::Nothing); // no level-3 opponent Digimon → no use spent (§15-14-1)
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-088",
    name: "レディーデビモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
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
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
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
                "[When Digivolving] Trigger ＜Draw 2＞. (Draw 2 cards from your deck.) Then, trash 2 cards in your hand.",
                "【進化時】≪2ドロー≫（自分のデッキからカードを2枚引く）。その後、自分の手札を2枚破棄する。",
                "【進化時】《2抽》（從我方的卡組中抽取2張卡片）。之後，廢除我方2張手牌。",
                "【进化时】《抽2张卡》（从我方的卡组上方抽取2张卡牌）。此后，丢弃我方的2张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】[每回合1次]",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you use an Option card, delete 1 of your opponent's level 3 Digimon.",
                "【自分のターン】[ターンに1回]自分がオプションカードを使用したとき、Lv.3の相手のデジモン1体を消滅させる。",
                "【我方回合】[每回合1次]我方使用行動卡時，消滅對方1隻Lv.3的數碼寶貝。",
                "【我方的回合】[每回合1次]当我方使用选项卡牌时，消灭对方1只Lv.3的数码宝贝。",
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
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_option_used_delete_lv3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent level-3 Digimon — the inherited box's delete target.
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A plain Option (use cost 1, [Main] does nothing) — the inherited trigger source.
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &BASE, &TOP, &FILLER, &OPP3, &OPP4, &OPT])
    }

    // [When Digivolving]: ＜Draw 2＞ adds 2 cards, then 2 hand cards are trashed (net hand change 0).
    #[test]
    fn digivolving_draws_two_trashes_two() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT3-088".into(), "T-F".into()];
        // §8-1-3 bonus draw eats one top card, then ＜Draw 2＞ draws 2 more — 4 deck cards total.
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-F".into(), "T-F".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // The trash pick wants exactly 2.
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Indices(vec![0, 1]));
        }
        let c = e.committed();
        // played BT3-088 (−1 from hand) + §8-1-3 draw (+1) + ＜Draw 2＞ (+2) − trash 2 (−2) = net −0
        // relative to the pre-digivolve hand: hand_before − 1 + 1 + 2 − 2 = hand_before − 0… but the
        // played card left the hand, so post = hand_before − 1 + 3 − 2 = hand_before. Assert the 2
        // trashes landed.
        assert_eq!(
            c.players[0].trash.len(),
            2,
            "exactly 2 hand cards were trashed"
        );
        let _ = hand_before;
    }

    // Inherited [Your Turn][Once Per Turn]: using an Option deletes an opponent level-3 Digimon
    // (only the level-3 one, not the level-4).
    #[test]
    fn inherited_option_use_deletes_opponent_lv3() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        // LadyDevimon as a digivolution card under TOP so the inherited box is live.
        g.players[0].battle.push(inst(1, &["BT3-088", "T-TOP"]));
        g.players[0].hand = vec!["T-OPT".into()];
        g.players[1].battle = vec![inst(10, &["T-OPP3"]), inst(11, &["T-OPP4"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the level-3 Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-4 Digimon survived"
        );
    }

    // Inherited box does nothing when the opponent has no level-3 Digimon (the §15-14-1 key is not
    // spent, so a later level-3 use would still trigger — exercised here only as a no-op).
    #[test]
    fn inherited_no_lv3_target_is_noop() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT3-088", "T-TOP"]));
        g.players[0].hand = vec!["T-OPT".into()];
        g.players[1].battle = vec![inst(11, &["T-OPP4"])]; // only a level-4
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle,
            "no level-3 opponent Digimon → no decision"
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 11));
    }

    // §3-1-2-2-1 / §3-2-2 (A−): the trash pick reads the hand ＜Draw 2＞ produced. An empty hand over a
    // stocked deck has nothing to trash — the cards about to be drawn are not candidates.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-F".into(); 4];
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT3-088".into()),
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
