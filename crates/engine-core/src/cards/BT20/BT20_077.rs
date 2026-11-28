//! BT20-077 HeavyMetaldramon ACE（ヘヴィーメタルドラモンACE） — Digimon / Purple·Red / Lv.6 / DP 12000 / play 7 / Mega / Virus /
//!   [Evil Dragon]/[LIBERATOR].
//! Digivolve: Purple·Red Lv.5: Cost 4 (a 2-colour card = two single-colour OR lines, §4-24).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Dark Dragon]/[Evil Dragon] trait: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞
//!   [On Play] [When Digivolving] Trash cards in your hand until it has 4 left. Then, play 1 8000 DP or
//!     lower Digimon card from your trash without paying the cost. For each card this effect trashed,
//!     remove 2000 from this effect's DP maximum.
//!   [All Turns] All of your [Dark Dragon] and [Evil Dragon] trait Digimon gain ＜Rush＞ and ＜Blocker＞
//!     and get +2000 DP.
//! [Special Rule] ＜Overflow (-4)＞.
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_077::BLAST_PROMPT;
use crate::decision::prompt::catalog::bt20_077::PLAY_PICK;
use crate::decision::prompt::catalog::bt20_077::TRASH_DOWN_PICK;

/// A [Dark Dragon] OR [Evil Dragon] top card (the inherited board-grant recipient predicate).
fn dark_or_evil_dragon(d: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt20_077::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt20_077::TRAIT_EXACT_2.matches(&d)
}

/// `{Hand}[Counter]` ＜Blast Digivolve＞: digivolve a legal source into THIS card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT20-077");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: trash hand down to 4, then play 1 Digimon from trash with DP ≤
/// `8000 − 2000 × (number trashed)` (floored at 0) for free.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let hand = ctx.game.own_hand().to_vec();
    let to_trash = ctx.game.hand_len(ctx.controller).saturating_sub(4);
    if to_trash == 0 {
        return play_from_current_trash(ctx, 0);
    }
    let indices =
        ctx.pick_from_cards_prompt(hand, to_trash as u8, to_trash as u8, &TRASH_DOWN_PICK)?;
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: ctx.controller,
            indices,
        }],
        |ctx, applied| play_from_current_trash(ctx, applied.count(0)),
    ))
}

fn play_from_current_trash(ctx: &Ctx, trashed_count: usize) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // "play 1 8000-DP-or-lower Digimon from trash" with the DP maximum lowered 2000 per card trashed.
    let cap = 8000i32
        .saturating_sub(2000i32.saturating_mul(trashed_count as i32))
        .max(0);
    let play_cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon && d.is_dp_at_most(cap))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !play_cands.is_empty() {
        let opts: Vec<CardId> = play_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
            && let Some(&(index, _)) = play_cands.get(pos)
        {
            ops.push(Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: p,
                zone: Zone::Trash,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}
pub static CARD: CardDef = CardDef {
    number: "BT20-077",
    name: "ヘヴィーメタルドラモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR lines (NOT &[Purple, Red]).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special] [Digivolve] Lv.5 w/[Dark Dragon] OR [Evil Dragon]: Cost 3 (two trait OR-lines).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["魔竜型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["邪竜型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::EVIL_DRAGON, crate::TypeTrait::LIBERATOR],
    also_named: &["ヘヴィーメタルドラモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Trash cards in your hand until it has 4 left. Then, play 1 8000 DP or lower Digimon card from your trash without paying the cost. For each card this effect trashed, remove 2000 from this effect's DP maximum.",
                "【登場時】【進化時】自分の手札が4枚になるように破棄する。その後、自分のトラッシュから、DP8000以下のデジモンカード1枚をコストを支払わずに登場させる。この効果で破棄した1枚ごとに、この効果のDP上限-2000。",
                "【登場時】【進化時】廢除我方手牌至4張。之後，從我方廢卡區中，1張DP值8000以下的數碼寶貝卡不需耗費消耗值即可登場。以此效果每廢除1張卡片，此效果的DP上限-2000。",
                "【登场时】【进化时】丢弃我方的手牌直到变为4张。此后，从我方的废弃区中，不支付费用登场1张DP不高于8000的数码宝贝卡牌。通过此效果每丢弃1张卡牌，此效果的DP上限-2000。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(dark_or_evil_dragon),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Rush),
                Modifier::Keyword(Property::Blocker),
                Modifier::Dp(2000),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PUR5: CardDef = CardDef {
        number: "T-PUR5",
        name: "Pur5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A ≤4000-DP trash Digimon (playable when 2 cards trashed: cap = 8000 - 4000 = 4000).
    static TRASH_DIGI_4000: CardDef = CardDef {
        number: "T-TD4",
        name: "Trash4kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A 6000-DP trash Digimon (NOT playable once cap drops to 4000).
    static TRASH_DIGI_6000: CardDef = CardDef {
        number: "T-TD6",
        name: "Trash6kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static EVIL_DRAGON: CardDef = CardDef {
        number: "T-ED",
        name: "EvilDragonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::EVIL_DRAGON],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn dual_lines_special_traits_blast_overflow_alias() {
        assert!(
            CARD.digivolve.iter().take(2).all(|r| r.colors.len() <= 1),
            "two single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["魔竜型"] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["邪竜型"] && r.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(
            crate::test_name_is(&CARD, "ヘヴィーメタルドラモン"),
            "ACE alias to base name"
        );
    }

    // [When Digivolving]: trash 2 (hand 6 → 4), DP cap becomes 8000 - 2*2000 = 4000; play the 4000-DP
    // Digimon from trash free (the 6000-DP one is OUT of cap).
    #[test]
    fn trash_down_to_four_then_dynamic_cap_play() {
        let reg = Registry::new(vec![
            &CARD,
            &PUR5,
            &JUNK,
            &TRASH_DIGI_4000,
            &TRASH_DIGI_6000,
        ]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PUR5"])); // the digivolve source (→ HeavyMetaldramon)
        // Hand: HeavyMetaldramon (leaves to digivolve) + 6 junk. Empty deck → the §8-1-3 digivolve
        // draw-1 is a no-op (§8-1-2-8), so post-digivolve hand stays at 6 junk → trash 2 → cap 4000.
        g.players[0].hand = vec![
            "BT20-077".into(),
            "T-JUNK".into(),
            "T-JUNK".into(),
            "T-JUNK".into(),
            "T-JUNK".into(),
            "T-JUNK".into(),
            "T-JUNK".into(),
        ];
        g.players[0].deck = vec![];
        g.players[0].trash = vec!["T-TD6".into(), "T-TD4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut play_offered = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { min: 2, max: 2, .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseCards {
                    options,
                    min: 1,
                    max: 1,
                    ..
                } => {
                    play_offered = true;
                    assert_eq!(e.game().players[0].hand.len(), 4);
                    assert_eq!(e.game().players[0].trash.len(), 4);
                    assert!(!options.iter().any(|c| c == "T-TD6"));
                    assert!(options.iter().any(|c| c == "T-JUNK"));
                    let pick = options.iter().position(|c| c == "T-TD4").unwrap();
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Indices(vec![pick]))
                }
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            play_offered,
            "the play clause was offered after trashing down to 4"
        );
        // The 4000-DP Digimon entered (within the 4000 cap); the 6000-DP one could NOT be played.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TD4")),
            "the ≤4000-DP trash Digimon was played free"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TD6"),
            "the 6000-DP one stayed in trash (over cap)"
        );
    }

    // box #0 {Hand}[Counter] ＜Blast Digivolve＞: a legal Purple Lv.5 source digivolves into
    // HeavyMetaldramon ACE for free during an opponent's attack (a counter window).
    #[test]
    fn counter_blast_digivolve_from_field_source() {
        let reg = Registry::new(vec![&CARD, &PUR5, &EVIL_DRAGON]);
        let mut g = base();
        g.turn = 1; // opponent's turn — a counter window
        g.turn_count = 9;
        g.memory = -10; // memory on p1's (the attacker's) side — the turn hasn't ended
        g.players[0].battle.push(inst(1, &["T-PUR5"])); // legal Blast source (Purple Lv.5)
        g.players[0].hand = vec!["BT20-077".into()];
        g.players[1].battle.push(inst(10, &["T-ED"])); // the attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                // The Blast source pick (Counter timing) picks the source; the later block-window
                // offer (now that the fused ACE grants itself ＜Blocker＞) declines — it's the
                // opponent's attack on THIS player, and declining lets it resolve straight through.
                DecisionKind::ChooseDigimon { options, .. }
                    if d.prompt.timing == Some(EffectTiming::Counter) =>
                {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT20-077")),
            "blast-digivolved into HeavyMetaldramon ACE for free"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "BT20-077"),
            "left hand"
        );
    }

    // box #1 [On Play]: a plain play (not a digivolve) — trash hand down to 4 (post-play hand is 6,
    // so trash 2), then the dynamic-cap play offer (cap = 8000 - 2*2000 = 4000).
    #[test]
    fn on_play_trashes_down_to_four_then_dynamic_cap_play() {
        let reg = Registry::new(vec![&CARD, &JUNK, &TRASH_DIGI_4000, &TRASH_DIGI_6000]);
        let mut g = base();
        g.players[0].hand = vec![
            "BT20-077".into(),
            "T-JUNK".into(),
            "T-JUNK".into(),
            "T-JUNK".into(),
            "T-JUNK".into(),
            "T-JUNK".into(),
            "T-JUNK".into(),
        ];
        g.players[0].trash = vec!["T-TD6".into(), "T-TD4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.game().players[0].hand.len(), 4);
        let DecisionKind::ChooseCards {
            options,
            min: 1,
            max: 1,
            ..
        } = &e.decision().unwrap().kind
        else {
            panic!("mandatory play follows the completed discard");
        };
        assert!(!options.iter().any(|c| c == "T-TD6"));
        assert!(options.iter().any(|c| c == "T-JUNK"));
        let pick = options.iter().position(|c| c == "T-TD4").unwrap();
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![pick])),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 4, "trashed 2, down to 4");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TD4")),
            "the ≤4000-DP trash Digimon was played free"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TD6"),
            "the 6000-DP one stayed in trash (over cap)"
        );
    }

    // [All Turns] board grant: a friendly [Evil Dragon] gains ＜Rush＞＜Blocker＞ and +2000 DP.
    #[test]
    fn board_grant_rush_blocker_dp_to_evil_dragon() {
        let reg = Registry::new(vec![&CARD, &EVIL_DRAGON, &PUR5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PUR5", "BT20-077"])); // HeavyMetaldramon on top
        g.players[0].battle.push(inst(2, &["T-ED"])); // a friendly Evil Dragon
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Rush),
            "[Evil Dragon] gains ＜Rush＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "[Evil Dragon] gains ＜Blocker＞"
        );
        assert_eq!(crate::effective_dp(&g, &reg, 2), 7000 + 2000, "+2000 DP");
    }
    #[test]
    fn newly_trashed_cards_are_the_only_play_candidates() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-077".into()];
        g.players[0].hand.extend(vec!["T-JUNK".into(); 6]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.game().players[0].trash.len(), 2);
        assert!(matches!(&e.decision().unwrap().kind,
            DecisionKind::ChooseCards { options, min: 1, max: 1, .. }
            if options == &vec!["T-JUNK".to_string(); 2]));
        e = Engine::restore(e.snapshot(), &reg);
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3);
        assert_eq!(c.players[0].hand.len(), 4);
        assert_eq!(c.players[0].trash.len(), 1);
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-JUNK"))
        );
    }

    #[test]
    fn no_discard_still_requires_the_independent_play() {
        let reg = Registry::new(vec![&CARD, &TRASH_DIGI_6000]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-077".into()];
        g.players[0].trash = vec!["T-TD6".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(&e.decision().unwrap().kind,
            DecisionKind::ChooseCards { options, min: 1, max: 1, .. }
            if options == &vec!["T-TD6".to_string()]));
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(e.committed().memory, 3);
        assert!(e.committed().players[0].trash.is_empty());
    }
}
