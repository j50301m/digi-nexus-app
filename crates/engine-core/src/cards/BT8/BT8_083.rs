//! BT8-083 MaloMyotismon（ベリアルヴァンデモン） — Purple Digimon, Lv.6, DP 12000, play cost 13, Mega, [Demon Lord], Virus.
//! Digivolve: Purple Lv.5: Cost 4.
//! Effect: [On Play] If there are 5 or more cards with [Myotismon] in their names in your trash,
//!         delete 1 of your opponent's unsuspended Digimon and trash the top card of your opponent's
//!         security stack.
//!         [When Digivolving] Trash the top 5 cards of your deck. Then, if there's a card with
//!         [Myotismon] in its name in your trash, gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[On Play]`: a count gate — ≥5 cards with [Myotismon] in their names in the
//!   controller's trash (alias-aware `name_contains`). When met: delete 1 opponent UNSUSPENDED
//!   Digimon (`Filter::opponent_digimon().suspended(false)`, a labeled pick → `Op::Delete`), THEN
//!   trash the top of the OPPONENT's security stack (`Op::TrashSecurityTop { player: opp, n: 1 }`).
//!   Both sub-effects are part of one [On Play] resolution — Q5975: the whole effect resolves even if
//!   MaloMyotismon itself is removed from the battle area mid-resolution (the engine resolves a
//!   started effect to completion). The delete pick + the security trash are ordered as printed.
//! - effect[1] `[When Digivolving]`: `Op::TrashTopDeck { n: 5 }` as step 1, then a count gate on the
//!   trash that mill produced — if ANY [Myotismon]-name card is in it, gain 1 memory.

use crate::card_query::catalog::bt8_083 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_083::DELETE_PICK;

fn myotismon_named(def: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&def)
}

/// How many [Myotismon]-name cards sit in `player`'s trash.
fn myotismon_in_trash(ctx: &Ctx, player: Pid) -> usize {
    ctx.game
        .trash(player)
        .iter()
        .filter(|c| ctx.registry.get(c).is_some_and(myotismon_named))
        .count()
}

fn on_play(ctx: &Ctx) -> RunResult {
    // Gate: 5 or more [Myotismon]-name cards in YOUR trash.
    if myotismon_in_trash(ctx, ctx.controller) < 5 {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    let mut ops = Vec::new();
    // "delete 1 of your opponent's UNSUSPENDED Digimon"
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &DELETE_PICK,
    )? {
        ops.push(Op::Delete { iid });
    }
    // "and trash the top card of your opponent's security stack" — always (Q5975: fully resolved).
    ops.push(Op::TrashSecurityTop { player: opp, n: 1 });
    Ok(Outcome::Sequence(ops))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck {
            player: ctx.controller,
            n: 5,
        }],
        |ctx, _applied| {
            // "Then, if there's a [Myotismon]-name card in your trash, gain 1 memory" — read the
            // trash the mill produced.
            let p = ctx.controller;
            if myotismon_in_trash(ctx, p) == 0 {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-083",
    name: "ベリアルヴァンデモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DEMON_LORD],
    effect_texts: &[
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
                "[On Play] If there are 5 or more cards with [Myotismon] in their names in your trash, delete 1 of your opponent's unsuspended Digimon and trash the top card of your opponent's security stack.",
                "【登場時】自分のトラッシュに名称に「ヴァンデモン」を含むカードが5枚以上あるとき、アクティブ状態の相手のデジモン1体を消滅させ、相手のセキュリティを上から1枚破棄する。",
                "【登場時】在我方廢卡區中名稱包含「吸血魔獸」的卡片有5張以上時，消滅對方1隻置為活動狀態的數碼寶貝，從對方安全區最上面廢除1張卡片。",
                "【登场时】当我方的废弃区中有5张或更多名称中包含“吸血魔兽”的卡牌时，消灭对方1只处于活跃状态的数码宝贝，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Trash the top 5 cards of your deck. Then, if there's a card with [Myotismon] in its name in your trash, gain 1 memory.",
                "【進化時】自分のデッキの上から5枚破棄する。その後、自分のトラッシュに名称に「ヴァンデモン」を含むカードがあるとき、メモリー+1。",
                "【進化時】從我方卡組最上面廢除5張卡片。之後，在我方廢卡區中有名稱包含「吸血魔獸」的卡片時，記憶體+1。",
                "【进化时】丢弃我方卡组最上方的5张卡牌。此后，当我方的废弃区中有名称中包含“吸血魔兽”的卡牌时，内存值+1。",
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
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MYO: CardDef = CardDef {
        number: "T-MYO",
        name: "ヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play] with ≥5 Myotismon in trash: delete 1 opp UNSUSPENDED + trash opp security top.
    #[test]
    fn on_play_deletes_unsuspended_and_trashes_security() {
        let reg = Registry::new(vec![&CARD, &MYO, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 13;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT8-083".into()];
        g.players[0].trash = vec!["T-MYO".into(); 5]; // exactly 5 Myotismon-name cards
        g.players[1].battle.push(inst(10, &["T-FILL"], false)); // unsuspended → a valid target
        g.players[1].battle.push(inst(11, &["T-FILL"], true)); // suspended → NOT a target
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()]; // opp security: 2
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the unsuspended is a target"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the unsuspended Digimon was deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "opp security top trashed"
        );
    }

    // [On Play] with <5 Myotismon in trash: nothing happens.
    #[test]
    fn on_play_below_threshold_does_nothing() {
        let reg = Registry::new(vec![&CARD, &MYO, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 13;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT8-083".into()];
        g.players[0].trash = vec!["T-MYO".into(); 4]; // only 4 → gate fails
        g.players[1].battle.push(inst(10, &["T-FILL"], false));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no deletion"
        );
        assert_eq!(c.players[1].security.len(), 1, "no security trash");
    }

    // [When Digivolving]: mill 5; a Myotismon among the milled cards → +1 memory.
    #[test]
    fn digivolving_mills_five_and_gains_on_myotismon() {
        let reg = Registry::new(vec![&CARD, &MYO, &FILLER, &BASE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE5"], false)); // Lv.5 purple source
        g.players[0].hand = vec!["BT8-083".into()];
        // deck (tail = top): 1 §8-1-3 draw + 5 to mill; one milled card is a Myotismon.
        g.players[0].deck = vec![
            "T-FILL".into(), // bottom
            "T-FILL".into(),
            "T-FILL".into(),
            "T-MYO".into(), // among the 5 milled
            "T-FILL".into(),
            "T-FILL".into(), // top = §8-1-3 draw
        ];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // net memory = start − digivolve cost 4 + 1 gain.
        assert_eq!(
            c.memory,
            mem_before - 4 + 1,
            "+1 memory (a Myotismon is in the trash after the mill)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MYO"),
            "the Myotismon was milled"
        );
    }

    // [When Digivolving]: no Myotismon anywhere → mill 5, no memory gain.
    #[test]
    fn digivolving_no_myotismon_no_gain() {
        let reg = Registry::new(vec![&CARD, &FILLER, &BASE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE5"], false));
        g.players[0].hand = vec!["BT8-083".into()];
        g.players[0].deck = vec!["T-FILL".into(); 6]; // draw + 5 mill, none Myotismon
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        // net memory = start − digivolve cost 4 (no gain).
        assert_eq!(
            e.committed().memory,
            mem_before - 4,
            "no memory gain without a Myotismon"
        );
    }

    // §15-1-6 (A−) / Q749 (A): "Then, if there's a [Myotismon]-name card in your trash" is read on
    // the trash the mill produced. A [Myotismon] sitting on top of the DECK is not in the trash.
    #[test]
    fn the_memory_gate_reads_the_trash_not_the_deck_about_to_be_milled() {
        let reg = Registry::new(vec![&CARD, &MYO, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].trash = vec![];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-MYO".into()];
        let answers: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT8-083".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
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
            panic!("expected the two-step mill-then-test shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::TrashTopDeck { player: 0, n: 5 }]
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
            "a [Myotismon] still in the deck does not satisfy the trash condition"
        );
    }
}
