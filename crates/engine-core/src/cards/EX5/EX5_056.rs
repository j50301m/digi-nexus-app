//! EX5-056 Syakomon（シャコモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Crustacean].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect]
//!   [On Play] For each of your opponent's Digimon, ＜Draw 1＞. Then, trash 1 card in your hand.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When an effect plays an opponent's Digimon, gain 1 memory.
//! [Security] (none)
//!
//! - effect[0] `[On Play]`: N = the opponent's battle-area Digimon count (a snapshot before the
//!   draws); ＜Draw N＞ is step 1, then a MANDATORY "trash 1 card in your hand" over the hand it
//!   produced (§3-1-2-2-1: the deck is private). Both clauses are unconditional — with no opponent
//!   Digimon you draw 0 (no step 1 at all) but still trash 1, skipped only on an empty hand.
//! - inherited `[All Turns][OPT]` `When::WhenPlayedByEffect` scoped to the OPPONENT
//!   (`event.player != controller`): gain 1 memory. Live while Syakomon is a digivolution card under
//!   a battle Digimon; engine-keyed `[Once Per Turn]`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_056::TRASH_PICK;

/// "Then, trash 1 card in your hand" — mandatory, a no-op only on an empty hand.
fn trash_one(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
    if hand.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(&idx) = ctx.pick_from_cards_prompt(hand, 1, 1, &TRASH_PICK)?.first() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
        player: p,
        indices: vec![idx],
    }]))
}

/// `[On Play]`: ＜Draw N＞ (N = opponent's Digimon count), then trash 1 card of the hand it produced.
fn on_play_draw_per_opp_then_trash(ctx: &Ctx) -> RunResult {
    // N = "for each of your opponent's Digimon" — snapshot the opponent's battle-area Digimon count.
    let n = ctx.all_digimons(Filter::opponent_digimon()).len();
    if n == 0 {
        return trash_one(ctx); // no draw to sequence behind
    }
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: n as u8,
        }],
        |ctx, _applied| trash_one(ctx),
    ))
}

/// Inherited `[All Turns][OPT]` `When::WhenPlayedByEffect` (OPPONENT side): gain 1 memory.
fn inherited_opp_played_by_effect(ctx: &Ctx) -> RunResult {
    if !ctx.event.effect_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        if player == ctx.controller {
            return false; // "an OPPONENT's Digimon"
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
    number: "EX5-056",
    name: "シャコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CRUSTACEAN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an effect plays an opponent's Digimon, gain 1 memory.",
                "【お互いのターン】［ターンに1回］効果で相手のデジモンが登場したとき、メモリー+1。",
                "【雙方回合】［每回合1次］對方數碼寶貝因效果登場時，記憶體+1。",
                "【双方的回合】[每回合1次]当对方的数码宝贝因效果而登场时，内存值+1。",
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
                "[On Play] For each of your opponent's Digimon, ＜Draw 1＞. Then, trash 1 card in your hand.",
                "【登場時】相手のデジモン1体ごとに、≪1ドロー≫。その後、自分の手札を1枚破棄する。",
                "【登場時】對方每有1隻數碼寶貝，《1抽》。之後，廢除我方手牌1張。",
                "【登场时】对方的场上每存在1只数码宝贝，《抽1张卡》。此后，丢弃我方的1张手牌。",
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
                run: |ctx| on_play_draw_per_opp_then_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opp_played_by_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SUMMONED: CardDef = CardDef {
        number: "T-SUM",
        name: "Summonedmon",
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

    // [On Play] with 2 opponent Digimon: ＜Draw 2＞ then trash 1 → net +1 in hand.
    #[test]
    fn on_play_draws_per_opp_then_trashes_one() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-056".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Started with 1 (the played Syakomon left the hand → 0), drew 2, trashed 1 → 1 in hand.
        assert_eq!(c.players[0].hand.len(), 1, "drew 2, trashed 1 → net +1");
        assert_eq!(c.players[0].trash.len(), 1, "trashed exactly 1 card");
        assert_eq!(c.players[0].deck.len(), 3, "drew 2 from the deck");
    }

    // No opponent Digimon: draw 0, but still trash 1 (both clauses unconditional).
    #[test]
    fn no_opp_digimon_draws_zero_but_still_trashes() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-056".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 3, "drew 0 (no opponent Digimon)");
        assert_eq!(c.players[0].trash.len(), 1, "still trashed 1 card");
    }

    // Inherited [All Turns][OPT]: an effect plays an OPPONENT's Digimon → Syakomon's controller
    // gains 1 memory. A test Option (owned by the opponent) plays a Digimon from the opponent's trash.
    #[test]
    fn inherited_gains_memory_when_opp_played_by_effect() {
        fn opp_summon(ctx: &Ctx) -> RunResult {
            let p = ctx.controller;
            match ctx.game.trash(p).iter().position(|c| {
                ctx.registry
                    .get(c)
                    .is_some_and(|d| d.printed_card_type() == CardType::Digimon)
            }) {
                Some(i) => Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayCardFromZone {
                        player: p,
                        zone: Zone::Trash,
                        index: i,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    },
                ])),
                None => Ok(crate::OutcomeData::Nothing),
            }
        }
        static SUMMON: CardDef = CardDef {
            number: "T-SUMMON",
            name: "Summoner",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| opp_summon(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &SUMMONED, &SUMMON]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) is the turn player
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX5-056", "T-HOST"])); // Syakomon buried under a host
        // p1 needs a red field Digimon so the RED `T-SUMMON` Option meets its §4-22 colour
        // requirement (a coloured Option can't be USED without a matching-colour field source).
        g.players[1].battle.push(inst(50, &["T-SUM"]));
        g.players[1].hand = vec!["T-SUMMON".into()];
        g.players[1].trash = vec!["T-SUM".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0) - mem_before,
            1,
            "Syakomon's controller gained 1 memory (an effect played an opponent's Digimon)"
        );
    }

    // §3-1-2-2-1 / §3-2-2 (A−): the trash pick reads the hand ＜Draw N＞ produced. One opponent
    // Digimon (N = 1), empty hand, stocked deck → the continuation finds nothing to trash.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = Game::new();
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX5-056".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_play_draw_per_opp_then_trash(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-trash shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 1 }]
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
