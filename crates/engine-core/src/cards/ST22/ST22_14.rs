//! ST22-14 Barbamon（バルバモン） — Purple Digimon, Lv.6, DP 12000, play cost 12, Mega,
//!         [Demon Lord]/[Seven Great Demon Lords]/[CS], Virus.
//! Digivolve: cost 4 from a Lv.5 Purple.
//!           [Special Digivolution Condition] [Digivolve] Lv.5 w/[Fallen Angel]/[CS] trait: Cost 3
//! Effect: When this card would be played, if your opponent has 10 or more cards in either their
//!         hand or trash, reduce the play cost by 5.
//!         [On Play] [When Digivolving] Your opponent trashes cards in their hand so that they
//!         have 6 cards left. If this effect didn't trash, you may play 1 level 5 or lower
//!         [Fallen Angel] trait Digimon card from your trash without paying the cost.
//!         [End of Your Turn] [Once Per Turn] If your opponent has 6 or more cards in their hand,
//!         they trash 1 of them. Then, if they have 5 or fewer, delete 1 of their lowest level
//!         Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: the printed purple Lv.5 cost-4 line (DB-verified) + the special condition's
//!   `[Fallen Angel]/[CS]` OR → TWO trait lines at cost 3 (ST20-10 precedent: traits AND within
//!   a line, OR = separate lines).
//! - "would be played" cost cut = `play_cost_mods` (§7-1-3): opponent hand ≥ 10 OR trash ≥ 10
//!   → −5.
//! - effect[0]+[1] `[On Play]`/`[When Digivolving]` share one run: the opponent chooses
//!   cards to trash down to six, then the actual trashed count determines whether the optional
//!   free play is available. An empty first step goes straight to the same optional play.
//! - effect[2] `[End of Your Turn] [Once Per Turn]`: hand ≥ 6 → the opponent trashes 1 of their
//!   choice. The ja 「その後、相手の手札が5枚以下なら…消滅させる」 clause is checked AFTER the
//!   (possible) trash but is NOT conditioned on it having happened: hand 6 → trash → 5 → delete;
//!   hand ≤ 5 → no trash, still ≤ 5 → DELETE anyway; hand ≥ 7 → trash → ≥ 6 → no delete.
//!   "Lowest level" = min printed level among the opponent's levelled Digimon (no-level cards,
//!   e.g. tokens, can't be "lowest level" — ST16-12 precedent); a tie is a real pick.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st22_14::OPP_TRASH_TO_SIX;

use crate::decision::prompt::catalog::st22_14::DELETE_LOWEST;
use crate::decision::prompt::catalog::st22_14::OPP_TRASH_ONE;

// "When this card would be played, if your opponent has 10 or more cards in either their hand
// or trash, reduce the play cost by 5."
fn played_discount(c: &PersistentCtx) -> i32 {
    if c.controller > 1 {
        return 0; // defensive: out-of-range controller (zero-panic, never index)
    }
    if c.game.hand_len(1 - c.controller) >= 10 || c.game.trash_len(1 - c.controller) >= 10 {
        5
    } else {
        0
    }
}

/// "1 level 5 or lower [Fallen Angel] trait Digimon card" — fail-closed on a missing level.
fn fallen_angel_digimon_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && crate::card_query::catalog::st22_14::TRAIT_EXACT_1.matches(&d)
}

// [On Play] [When Digivolving] Your opponent trashes cards in their hand so that they have 6
// cards left. If this effect didn't trash, you may play 1 level 5 or lower [Fallen Angel]
// trait Digimon card from your trash without paying the cost.
fn trash_to_six_or_recover(ctx: &Ctx) -> RunResult {
    if ctx.controller > 1 {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    let hand = ctx.game.hand_len(opp);
    if hand > 6 {
        // "so that they have 6 cards left" — the OPPONENT chooses which cards go (N10).
        let n = u8::try_from(hand - 6).unwrap_or(u8::MAX);
        let picks = ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, n, n, &OPP_TRASH_TO_SIX)?;
        return Ok(Outcome::then_sequence(
            vec![Op::TrashFromHand {
                player: opp,
                indices: picks,
            }],
            |ctx, applied| {
                if applied.count(0) == 0 {
                    recover_after_no_trash(ctx)
                } else {
                    Ok(Outcome::Nothing)
                }
            },
        ));
    }
    recover_after_no_trash(ctx)
}

fn recover_after_no_trash(ctx: &Ctx) -> RunResult {
    play_one_card_from_zones_step(ctx, &[Zone::Trash], fallen_angel_digimon_le5)
}

// [End of Your Turn] [Once Per Turn] If your opponent has 6 or more cards in their hand, they
// trash 1 of them. Then, if they have 5 or fewer, delete 1 of their lowest level Digimon.
fn end_of_turn_squeeze(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller || ctx.controller > 1 {
        return Ok(Outcome::Nothing); // [End of Your Turn] only
    }
    let opp = 1 - ctx.controller;
    let hand = ctx.game.hand_len(opp);
    if hand >= 6 {
        let picks = ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, 1, 1, &OPP_TRASH_ONE)?;
        return Ok(Outcome::then_sequence(
            vec![Op::TrashFromHand {
                player: opp,
                indices: picks,
            }],
            |ctx, _| delete_after_trash(ctx),
        ));
    }
    delete_after_trash(ctx)
}

fn delete_after_trash(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.game.hand_len(1 - ctx.controller) <= 5 {
        // "their lowest level Digimon": min printed level among LEVELLED opponent Digimon
        // (a no-level card — §2-9 — is excluded), then a tie is a real pick.
        let min_level = CardNumber::lowest(
            ctx.all_digimons(Filter::opponent_digimon())
                .into_iter()
                .map(|iid| {
                    top_card_def(ctx.game, ctx.registry, iid)
                        .map_or(CardNumber::ABSENT, |d| d.effective_level())
                }),
        );
        let lvl = min_level;
        if lvl.exists()
            && let Some(t) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().min_level(lvl).max_level(lvl),
                false,
                &DELETE_LOWEST,
            )?
        {
            ops.push(Op::Delete { iid: t });
        }
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "ST22-14",
    name: "バルバモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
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
        },
        // [Special Digivolution Condition] Lv.5 w/[Fallen Angel]/[CS] trait: Cost 3 — the
        // trait OR splits into two lines (traits AND within a line; ST20-10 precedent).
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &["堕天使型"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
        crate::TypeTrait::CS,
    ],
    play_cost_mods: &[PlayCostMod {
        reduction: played_discount,
    }],
    effect_texts: &[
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
                "[On Play] [When Digivolving] Your opponent trashes cards in their hand so that they have 6 cards left. If this effect didn't trash, you may play 1 level 5 or lower [Fallen Angel] trait Digimon card from your trash without paying the cost.",
                "【登場時】【進化時】相手は自身の手札が6枚になるように破棄する。この効果で破棄しなかったなら、自分のトラッシュから、特徴に「堕天使型」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】對方廢除自身手牌至6張。若以此效果沒有廢除，從我方廢卡區中，1張擁有「墮天使型」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】对方丢弃其手牌直到变为6张。若通过此效果没有丢弃，则可以从我方的废弃区中，不支付费用登场1张拥有“堕天使型”特征且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] If your opponent has 6 or more cards in their hand, they trash 1 of them. Then, if they have 5 or fewer, delete 1 of their lowest level Digimon.",
                "【自分のターン終了時】[ターンに1回]相手の手札が6枚以上なら、相手は自身の手札1枚を破棄する。その後、相手の手札が5枚以下なら、最もLv.の低い相手のデジモン1体を消滅させる。",
                "【我方回合結束時】［每回合1次］若對方手牌在6張以上，對方廢除自身手牌1張。之後，若對方手牌在5張以下，消滅對方1隻Lv.最低的數碼寶貝。",
                "【我方的回合结束时】[每回合1次]若对方持有6张或更多的手牌，则对方丢弃其1张手牌。此后，若对方持有的手牌不多于5张，则消灭对方1只Lv.数值最低的数码宝贝。",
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
                run: |ctx| trash_to_six_or_recover(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_to_six_or_recover(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_squeeze(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Trash-recover candidates: a Lv.5 [Fallen Angel] (eligible) and a Lv.6 one (too high).
    static FA5: CardDef = CardDef {
        number: "T-FA5",
        name: "Fallen5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    static FA6: CardDef = CardDef {
        number: "T-FA6",
        name: "Fallen6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    // Opponent board pieces for the EOT delete: two Lv.3 (a tie) and a Lv.5.
    static OPP3A: CardDef = CardDef {
        number: "T-O3A",
        name: "Threemon A",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP3B: CardDef = CardDef {
        number: "T-O3B",
        name: "Threemon B",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &FA5, &FA6, &OPP3A, &OPP3B, &OPP5])
    }

    fn fillers(n: usize) -> Vec<CardId> {
        (0..n).map(|i| format!("H{i}")).collect()
    }

    // Opponent hand ≥ 10 → play cost 12−5 = 7; [On Play] then makes the OPPONENT (the decision's
    // chooser) trash down to exactly 6.
    #[test]
    fn discounted_on_big_hand_and_opponent_chooses_down_to_six() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST22-14".into()];
        g.players[1].hand = (fillers(10)).into_iter().map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("decision");
        assert_eq!(d.chooser, 1, "the OPPONENT picks which cards they trash");
        assert_eq!(
            d.prompt.label.as_ref(),
            Some(OPP_TRASH_TO_SIX.text()),
            "the opponent-facing prompt names the effect"
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2, 3])),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 7, "paid 12 − 5 = 7");
        assert_eq!(c.players[1].hand.len(), 6, "trashed down to exactly 6");
        assert_eq!(c.players[1].trash.len(), 4);
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST22-14".to_string()])
        );
    }

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    // effect[1] [When Digivolving]: same trash-to-six-or-recover body, driven by a real digivolve.
    #[test]
    fn when_digivolving_trashes_opponent_down_to_six() {
        let reg = Registry::new(vec![&CARD, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"])); // Lv.5 purple digivolve source
        g.players[0].hand = vec!["ST22-14".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[1].hand = (fillers(9)).into_iter().map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            6,
            "the opponent was trashed down to 6 via [When Digivolving]"
        );
    }

    // Opponent TRASH ≥ 10 (hand small) also triggers the −5; with no [Fallen Angel] in OUR
    // trash the recover branch is silently skipped.
    #[test]
    fn discounted_on_big_trash() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST22-14".into()];
        g.players[1].trash = (fillers(10)).into_iter().map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 10 - 7, "paid 12 − 5 = 7");
    }

    // Hand 9 / trash 9 → no discount: the full 12 is paid (and the [On Play] still trashes
    // 9 → 6).
    #[test]
    fn full_cost_below_both_thresholds() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST22-14".into()];
        g.players[1].hand = (fillers(9)).into_iter().map(Into::into).collect();
        g.players[1].trash = (fillers(9)).into_iter().map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.game().memory, -2, "the full 12 was paid");
        assert_eq!(
            e.game().players[1].hand.len(),
            6,
            "On Play completed before turn end"
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(OPP_TRASH_ONE.text())
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, -2, "paid the full 12 from legal memory 10");
        assert_eq!(
            c.players[1].hand.len(),
            5,
            "the separate End of Turn effect trashed one"
        );
    }

    // Opponent hand already ≤ 6 → "this effect didn't trash" → the gated free play from the
    // trash is offered; only the Lv.≤5 [Fallen Angel] is a candidate.
    #[test]
    fn no_trash_branch_offers_recover_from_trash() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST22-14".into()];
        g.players[0].trash = vec!["T-FA5".into(), "T-FA6".into()];
        g.players[1].hand = (fillers(5)).into_iter().map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("decision").prompt.label.as_ref(),
            Some(GATED_PLAY_PICK_PROMPT.text()),
            "the optional play has a labeled choice"
        );
        match e.decision().expect("decision").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-FA5".to_string()],
                    "Lv.6 [Fallen Angel] is NOT 'level 5 or lower'"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-FA5".to_string()]),
            "the Lv.5 [Fallen Angel] was played for free"
        );
        assert_eq!(c.players[0].trash, vec!["T-FA6".to_string()]);
        assert_eq!(c.players[1].hand.len(), 5, "no opponent card was trashed");
        assert_eq!(c.memory, -2, "the recover play itself cost nothing");
    }

    // EOT, hand exactly 6: trash 1 (opponent chooses) → 5 left → delete 1 lowest-level; the
    // Lv.3 tie is a real pick and the Lv.5 is never offered.
    #[test]
    fn end_of_turn_hand_six_trashes_then_deletes_lowest_level_tie_pick() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0; // §6-6-4: the turn end is postponed (stays p0) so the result is observable
        g.players[0].battle.push(inst(1, &["ST22-14"]));
        g.players[1].hand = (fillers(6)).into_iter().map(Into::into).collect();
        g.players[1].battle = vec![inst(2, &["T-O3A"]), inst(3, &["T-O3B"]), inst(4, &["T-O5"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert_eq!(
            e.decision().expect("decision").chooser,
            1,
            "the opponent trashes"
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.game().players[1].hand.len(),
            5,
            "trash is complete before the delete choice"
        );
        match e.decision().expect("decision").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(
                    options.contains(&2) && options.contains(&3),
                    "both Lv.3s tie"
                );
                assert!(!options.contains(&4), "the Lv.5 is not 'lowest level'");
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![3])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].hand.len(), 5, "trashed 1");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "the picked Lv.3 was deleted"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 2));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 4));
    }

    // EOT, hand 4 (< 6): NO trash happens, but the ja 「その後」 clause still reads "5 or
    // fewer" → the delete happens anyway (encoded faithfully).
    #[test]
    fn end_of_turn_hand_four_no_trash_but_delete_still_happens() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["ST22-14"]));
        g.players[1].hand = (fillers(4)).into_iter().map(Into::into).collect();
        g.players[1].battle = vec![inst(2, &["T-O3A"])];
        let mut e = Engine::new(g, &reg);
        // The sole lowest-level Digimon is still confirmed via the labeled pick.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert_eq!(
            e.decision().expect("decision").prompt.label.as_ref(),
            Some(DELETE_LOWEST.text())
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].hand.len(), 4, "no card was trashed");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "deleted anyway"
        );
    }

    // EOT, hand 7: trash 1 → 6 left → "5 or fewer" fails → no delete. A second turn-end emit
    // in the SAME turn (the §6-6-4 postponed end re-fires `[End of Your Turn]`) is blocked by
    // [Once Per Turn].
    #[test]
    fn end_of_turn_hand_seven_no_delete_and_once_per_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0; // turn end postponed → we can advance again within the same turn
        g.players[0].battle.push(inst(1, &["ST22-14"]));
        g.players[1].hand = (fillers(7)).into_iter().map(Into::into).collect();
        g.players[1].battle = vec![inst(2, &["T-O3A"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        {
            let c = e.committed();
            assert_eq!(c.players[1].hand.len(), 6, "trashed 1");
            assert!(
                c.players[1].battle.iter().any(|i| i.iid == 2),
                "7→6: no delete"
            );
        }
        // Second [End of Your Turn] in the same turn: hand is 6 (≥ 6 would trash again),
        // but [Once Per Turn] blocks the whole effect — no decision, nothing changes.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            6,
            "[Once Per Turn]: no second trash"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 2));
    }
}
