//! EX9-062 SkullGreymon（スカルグレイモン） — Purple Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Undead/DM/Ver.2, Virus.
//! Digivolve: Purple cost 3 from Lv.4.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.4 w/[DM] trait: Cost 3.
//! Effect:
//!   This card is also treated as level 4 for [Kimeramon]'s assembly.
//!   [On Play] [When Digivolving] For each of this Digimon's face-down digivolution cards, trash the
//!     top card of your deck. Then, you may return 1 [DM] trait Digimon card from your trash to the hand.
//!   [On Deletion] You may play 1 level 4 or lower [DM] trait Digimon card from your trash without
//!     paying the cost.
//! Inherited: [On Deletion] You may play 1 level 4 or lower Digimon card with the [DM] trait from your
//!            trash without paying the cost.
//! Security: (none)
//!
//! - digivolve: printed Purple Lv.4 Cost 3 (single colour, one line) PLUS the SDC "Lv.4 w/[DM] trait:
//!   Cost 3" (trait-scoped line, no colour gate; EX9-009 idiom).
//!
//! - The additional Assembly level applies only to [Kimeramon] (§7-3).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_062::PLAY_GATE;
use crate::decision::prompt::catalog::ex9_062::RETURN_PICK;

/// The `[On Deletion]` play accept: a level-≤4 [DM]-trait Digimon card.
fn is_le4_dm_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::ex9_062::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: mill N = this Digimon's face-down dv-card count from your deck,
/// then optionally return 1 [DM] Digimon card from your trash to your hand.
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "For each of this Digimon's face-down digivolution cards, trash the top card of your deck."
    let n = facedown_digivolution_count(ctx.game, me);
    if n > 0 {
        return Ok(Outcome::then_sequence(
            vec![Op::TrashTopDeck {
                player: p,
                n: u8::try_from(n).unwrap_or(u8::MAX),
            }],
            |ctx, _| return_dm(ctx),
        ));
    }
    return_dm(ctx)
}

fn return_dm(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::ex9_062::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
            .first()
            && let Some(&(trash_idx, _)) = cands.get(j)
        {
            return Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![trash_idx],
            }]));
        }
    }
    Ok(Outcome::Nothing)
}

/// `[On Deletion]` (printed AND inherited): you may play 1 level-≤4 [DM] Digimon card from your trash free.
fn on_deletion_play_dm(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], is_le4_dm_digimon, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX9-062",
    name: "スカルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    assembly_treat_as: &[AssemblyTreatAs {
        target_name: "キメラモン",
        level: 4,
    }],
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[DM] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::UNDEAD,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_2,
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
                "[On Deletion] You may play 1 level 4 or lower [DM] trait Digimon card from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「DM」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「DM」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“DM”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower Digimon card with the [DM] trait from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「DM」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「DM」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“DM”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] For each of this Digimon's face-down digivolution cards, trash the top card of your deck. Then, you may return 1 [DM] trait Digimon card from your trash to the hand.",
                "【登場時】【進化時】このデジモンの裏向きの進化元1枚ごとに、自分のデッキの上から1枚破棄する。その後、自分のトラッシュから、特徴に「DM」を持つデジモンカード1枚を手札に戻せる。",
                "【登場時】【進化時】此數碼寶貝每有1張背面朝上的進化元卡，從我方卡組最上面廢除1張卡片。之後，從我方廢卡區中，可將1張擁有「DM」特徵的數碼寶貝卡放回手牌。",
                "【登场时】【进化时】此数码宝贝每持有1张正面朝下的进化源，丢弃我方卡组最上方的1张卡牌。此后，可以从我方的废弃区中，将1张拥有“DM”特征的数码宝贝卡牌放回到手牌中。",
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
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        // [On Deletion] printed box.
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_dm(ctx),
            },
        ),
        // Inherited [On Deletion] (identical clause, buried-card scope).
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_dm(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [DM] Lv.4 Digimon (trash return + free-play candidate).
    static DM4: CardDef = CardDef {
        number: "T-DM4",
        name: "Dmfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    // A [DM] Lv.6 Digimon (return candidate but NOT free-play eligible: level > 4).
    static DM6: CardDef = CardDef {
        number: "T-DM6",
        name: "Dmsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    // A non-[DM] Lv.4 Digimon (never a candidate).
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plainfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Deck-mill fodder.
    static FODDER: CardDef = CardDef {
        number: "T-FOD",
        name: "Foddermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter for the carrier at iid 1 (drives [On Deletion]).
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_shape() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 7000);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["DM"] && r.cost == 3)
        );
        // TWO [On Deletion] boxes: one printed (Top), one inherited.
        let on_del: Vec<_> = CARD
            .effects
            .iter()
            .filter(|e| e.when == When::OnDeletion)
            .collect();
        assert_eq!(on_del.len(), 2);
        assert!(on_del.iter().any(|e| e.active_at == ActiveAt::Top));
        assert!(on_del.iter().any(|e| e.active_at == ActiveAt::Inherited));
        assert!(is_le4_dm_digimon(LiveCard::loose(&DM4)));
        assert!(
            !is_le4_dm_digimon(LiveCard::loose(&DM6)),
            "level 6 is over the cap"
        );
        assert!(
            !is_le4_dm_digimon(LiveCard::loose(&PLAIN4)),
            "non-[DM] is not eligible"
        );
    }

    // [On Play] via digivolve: with 2 face-down dv cards, 2 deck-top cards are milled; then a [DM]
    // Digimon is returned from the trash. Revert-proof for the face-down → mill count AND the return.
    // [On Play] (effect index 0) end-to-end: a freshly PLAYED SkullGreymon has no face-down
    // digivolution cards, so nothing is milled — but the [DM] return still runs.
    #[test]
    fn on_play_end_to_end_returns_dm_from_trash() {
        let reg = Registry::new(vec![&CARD, &DM4, &DM6, &PLAIN4, &FODDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX9-062".into()];
        g.players[0].trash = vec!["T-PL4".into(), "T-DM4".into()];
        g.players[0].deck = vec!["T-FOD".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Bool(true),       // return a [DM] Digimon card
                Answer::Indices(vec![0]), // the lone [DM] candidate
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-DM4".to_string()],
            "the [DM] card came back to hand"
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "no face-down digivolution cards → nothing milled"
        );
        assert_eq!(c.memory, 8 - 7, "the printed play cost was paid");
    }

    // [When Digivolving] (effect index 1) end-to-end: the same body off the digivolve registration,
    // with 2 face-down digivolution cards carried up from the source → 2 deck cards milled.
    #[test]
    fn when_digivolving_end_to_end_mills_per_facedown() {
        let reg = Registry::new(vec![&CARD, &DM4, &DM6, &PLAIN4, &FODDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        let mut src = inst(1, &["T-PL4"]);
        src.set_facedown_digivolution(vec!["T-FOD".into(), "T-FOD".into()]);
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["EX9-062".into()];
        g.players[0].trash = vec![];
        // The digivolve draw takes the last FOD; the first mill then exposes DM4 for the fresh return.
        g.players[0].deck = vec![
            "T-FOD".into(),
            "T-FOD".into(),
            "T-DM4".into(),
            "T-FOD".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            guard += 1;
            assert!(guard < 30, "pause loop did not converge");
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(
                        e.game().players[0].trash.iter().any(|c| c == "T-DM4"),
                        "the newly milled [DM] is in trash before the return prompt"
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            4 - 1 - 2,
            "the §8-1-3 draw plus 1 mill per face-down digivolution card"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DM4".to_string()),
            "the newly milled [DM] card came back to hand"
        );
        assert_eq!(c.memory, 8 - 3, "the Purple Lv.4 line cost 3");
    }

    #[test]
    fn on_play_mills_per_facedown_then_returns_dm() {
        let reg = Registry::new(vec![&CARD, &DM4, &DM6, &PLAIN4, &FODDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        let mut me = inst(1, &["EX9-062"]);
        me.set_facedown_digivolution(vec!["T-FOD".into(), "T-FOD".into()]); // 2 face-down cards
        g.players[0].battle.push(me);
        g.players[0].trash = vec!["T-PL4".into(), "T-DM4".into()]; // one [DM] candidate to return
        g.players[0].deck = vec!["T-FOD".into(), "T-FOD".into(), "T-FOD".into()];
        let answers = [
            Answer::Bool(true),       // yes, return a [DM] Digimon
            Answer::Indices(vec![0]), // pick the lone [DM] candidate (T-DM4)
        ];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-062".into()),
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
        match on_play_when_dig(&ctx).expect("no pause") {
            crate::OutcomeData::ThenSequence { ops, .. } => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::TrashTopDeck { player: 0, n: 2 })),
                    "mills 2 (one per face-down card), got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [On Play] with ZERO face-down cards: no mill; the [DM] return still runs (the "then" is
    // independent of the mill count).
    #[test]
    fn on_play_no_facedown_still_offers_return() {
        let reg = Registry::new(vec![&CARD, &DM4, &FODDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-062"])); // no face-down dv cards
        g.players[0].trash = vec!["T-DM4".into()];
        g.players[0].deck = vec!["T-FOD".into()];
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-062".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        match on_play_when_dig(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    !ops.iter()
                        .any(|o| matches!(o, crate::OpData::TrashTopDeck { .. })),
                    "no mill with 0 face-down cards, got {ops:?}"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::MoveToHand { .. })),
                    "the [DM] return still runs, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [On Deletion] (printed): when SkullGreymon is deleted, it may play a level-≤4 [DM] Digimon from
    // the trash for free; the Lv.6 [DM] is NOT offered.
    #[test]
    fn on_deletion_plays_le4_dm_from_trash() {
        let reg = Registry::new(vec![&CARD, &DM4, &DM6, &DEL]);
        let mut g = Game::new();
        g.turn = 1; // opponent acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-062"]));
        g.players[0].trash = vec!["T-DM6".into(), "T-DM4".into()];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "SkullGreymon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DM4")),
            "the level-4 [DM] Digimon was played from the trash for free"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-DM6"),
            "the level-6 [DM] Digimon stayed (over the level cap)"
        );
    }

    // Inherited [On Deletion]: when the CARRIER (SkullGreymon buried under a top) is deleted, the
    // inherited box fires the same free trash-play.
    #[test]
    fn inherited_on_deletion_plays_le4_dm() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &DM4, &DEL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-062", "T-HOST"])); // SkullGreymon buried
        g.players[0].trash = vec!["T-DM4".into()];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DM4")),
            "the inherited [On Deletion] played a level-4 [DM] from the trash"
        );
    }
}
