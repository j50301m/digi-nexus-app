//! BT7-015 AvengeKidmon（アヴェンジキッドモン） — digimon / red / Lv.6 / DP 11000 / play 12 / Mega / Virus / [Dragonkin].
//! Digivolve: colors red; cost 3; level 5.
//! Effect: 手札のこのカードを登場させるとき、自分と相手のトラッシュにある、オプションカード1枚ごとに支払う登場コストを-1する。【登場時】お互いのトラッシュにある、特徴に「三銃士」を持つカードとオプションカード全てを、持ち主のデッキの下に戻す。この効果で合計7枚以上戻したとき、特徴に「三銃士」を持つかDP8000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_015::DELETE_PICK;

/// "a card with [Three Musketeers] in its traits OR an Option card" — the return predicate (the
/// trait uses the §A7 rule-trait view).
fn return_target(d: LiveCard<'_>) -> bool {
    d.is_option_card() || crate::card_query::catalog::bt7_015::TRAIT_EXACT_1.matches(&d)
}

/// A: "−1 per Option card in YOUR trash + your OPPONENT's trash" (Q1517: total of both).
fn option_trash_reduction(c: &PersistentCtx) -> i32 {
    let opt_count = |pid: Pid| {
        c.game
            .trash(pid)
            .iter()
            .filter(|card| c.registry.get(card).is_some_and(|d| d.is_option_card()))
            .count()
    };
    let opp = 1 - c.controller;
    (opt_count(c.controller) + opt_count(opp)) as i32
}

/// The matching card slots in `player`'s trash — what clause 1 returns to
/// THAT player's deck bottom.
fn returned_from(ctx: &Ctx, player: Pid) -> Vec<usize> {
    ctx.game
        .trash(player)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(return_target))
        .map(|(i, _)| i)
        .collect()
}

fn on_play(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = 1 - me;
    let mine = returned_from(ctx, me);
    let theirs = returned_from(ctx, opp);
    if mine.is_empty() && theirs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        Simultaneous::ReturnTrashToDeck {
            order: PlacementOrder::Choose,
            selections: vec![(me, mine), (opp, theirs)],
            bottom: true,
        }
        .into_ops(),
        |ctx, applied| delete_after_returns(ctx, applied.count(0)),
    ))
}

fn delete_after_returns(ctx: &Ctx, total: usize) -> RunResult {
    let mut ops = Vec::new();
    // Clause 2: "if 7 or more cards were returned using this effect" → delete 1 opponent Digimon with
    // [Three Musketeers] trait OR ≤8000 effective DP.
    if total >= 7 {
        let cands: Vec<Iid> = ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|iid| {
                ctx.dp(iid) <= CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus())
                    || top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                        crate::card_query::catalog::bt7_015::TRAIT_EXACT_1.matches(&d)
                    })
            })
            .collect();
        if !cands.is_empty()
            && let Some(victim) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::Delete { iid: victim });
        }
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-015",
    name: "アヴェンジキッドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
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
    traits: &[crate::TypeTrait::DRAGONKIN],
    play_cost_mods: &[PlayCostMod {
        reduction: option_trash_reduction,
    }],
    effect_texts: &[EffectText {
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
            "[On Play] Return all cards with [Three Musketeers] in their traits and all Option cards from both players' trashes to the bottom of their owners' decks. If 7 or more cards were returned using this effect, delete 1 of your opponent's Digimon with [Three Musketeers] in its traits or 8000 DP or less.",
            "【登場時】お互いのトラッシュにある、特徴に「三銃士」を持つカードとオプションカード全てを、持ち主のデッキの下に戻す。この効果で合計7枚以上戻したとき、特徴に「三銃士」を持つかDP8000以下の相手のデジモン1体を消滅させる。",
            "【登場時】雙方的廢卡區中，擁有「三銃士」特徵的卡片和行動卡全數放回其持有者的卡組下面。以此效果合計放回7張卡片以上時，消滅對方1隻擁有「三銃士」特徵或DP值8000以下的數碼寶貝。",
            "【登场时】从双方的废弃区中，将所有的选项卡牌和拥有“三枪手”特征的卡牌放回到其持有者的卡组最下方。当通过此效果放回的卡牌合计为7张或更多时，消灭对方1只拥有“三枪手”特征或DP不高于8000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPTION: CardDef = CardDef {
        number: "T-OPT",
        name: "Anoption",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MUSKETEER: CardDef = CardDef {
        number: "T-MUSK",
        name: "Musketmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_BIG: CardDef = CardDef {
        number: "T-FBIG",
        name: "Bigfoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000), // > 8000, no [Three Musketeers] → not deletable
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE_SMALL: CardDef = CardDef {
        number: "T-FSML",
        name: "Smallfoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000), // ≤ 8000 → deletable
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // play_cost_mods: −1 per Option card across BOTH trashes (Q1517). 2 in mine + 1 in opp's = −3.
    #[test]
    fn play_cost_reduced_by_options_in_both_trashes() {
        let reg = Registry::new(vec![&CARD, &OPTION, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT7-015".into()];
        g.players[0].deck = vec!["T-PLAIN".into()]; // small deck (no returnable cards there)
        g.players[0].trash = vec!["T-OPT".into(), "T-OPT".into(), "T-PLAIN".into()]; // 2 Options
        g.players[1].trash = vec!["T-OPT".into(), "T-PLAIN".into()]; // 1 Option
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        // The [On Play] returns the Options (and any [Three Musketeers]); no delete (total < 7).
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        // Cost 12 − 3 (2 + 1 Options) = 9 paid.
        assert_eq!(
            start - crate::memory_from(e.committed(), 0),
            9,
            "12 − 3 Options across both trashes"
        );
    }

    // [On Play] clause 1: all [Three Musketeers] + Option cards from BOTH trashes return to their
    // OWNERS' deck bottoms (a plain non-matching card stays in trash).
    #[test]
    fn on_play_returns_musketeers_and_options_to_owners_decks() {
        let reg = Registry::new(vec![&CARD, &OPTION, &MUSKETEER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT7-015".into()];
        g.players[0].deck = vec!["T-PLAIN".into()];
        g.players[0].trash = vec!["T-MUSK".into(), "T-OPT".into(), "T-PLAIN".into()];
        g.players[1].deck = vec!["T-PLAIN".into()];
        g.players[1].trash = vec!["T-OPT".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // p0 trash: only the plain card remains; the Musketeer + Option went to p0's deck bottom.
        assert_eq!(c.players[0].trash, vec!["T-PLAIN".to_string()]);
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-MUSK".to_string())
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-OPT".to_string())
        );
        // p1 trash: the plain card remains; the Option returned to p1's deck bottom.
        assert_eq!(c.players[1].trash, vec!["T-PLAIN".to_string()]);
        assert!(
            c.players[1]
                .deck
                .iter()
                .any(|card| card.number() == &"T-OPT".to_string())
        );
    }

    #[test]
    fn both_players_return_only_after_both_orders_are_answered() {
        let reg = Registry::new(vec![&CARD, &OPTION, &MUSKETEER, &PLAIN]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec![CARD.number.into()];
        for player in 0..2 {
            g.players[player].trash = vec![OPTION.number.into(), MUSKETEER.number.into()];
            g.players[player].deck = vec![PLAIN.number.into()];
        }
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        for last in [false, true] {
            let question = e.decision().unwrap();
            assert_eq!(question.chooser, 0);
            assert!(
                matches!(&question.kind, DecisionKind::OrderCards { options, .. } if options == &[OPTION.number, MUSKETEER.number])
            );
            for player in 0..2 {
                assert_eq!(
                    e.game().players[player].trash,
                    [OPTION.number, MUSKETEER.number]
                );
                assert_eq!(e.game().players[player].deck, [PLAIN.number]);
            }
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![1, 0])),
                if last {
                    StepResult::Idle
                } else {
                    StepResult::AwaitDecision
                }
            );
        }
        for player in 0..2 {
            assert!(e.committed().players[player].trash.is_empty());
            assert_eq!(
                e.committed().players[player].deck,
                [OPTION.number, MUSKETEER.number, PLAIN.number]
            );
        }
    }

    // [On Play] clause 2: ≥7 returned → delete 1 opponent Digimon (≤8000 DP OR [Three Musketeers]); a
    // 12000-DP non-Musketeer foe is NOT a target.
    #[test]
    fn on_play_deletes_when_seven_or_more_returned() {
        let reg = Registry::new(vec![&CARD, &OPTION, &MUSKETEER, &FOE_BIG, &FOE_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT7-015".into()];
        g.players[0].deck = vec!["T-OPT".into()];
        // 4 returnable in p0 trash + 3 in p1 trash = 7 total → trigger the delete.
        g.players[0].trash = vec![
            "T-OPT".into(),
            "T-OPT".into(),
            "T-MUSK".into(),
            "T-MUSK".into(),
        ];
        g.players[1].deck = vec!["T-OPT".into()];
        g.players[1].trash = vec!["T-OPT".into(), "T-OPT".into(), "T-OPT".into()];
        g.players[1].battle.push(inst(10, &["T-FBIG"])); // 12000, no Musketeer → not deletable
        g.players[1].battle.push(inst(11, &["T-FSML"])); // 8000 → deletable
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        // The delete pick is over an explicit iid list (`pick_from_iids` → ChooseDigimon).
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(e.game().players[0].trash.is_empty());
                    assert!(
                        e.game().players[1].trash.is_empty(),
                        "both returns precede deletion choice"
                    );
                    assert!(
                        options.contains(&11) && !options.contains(&10),
                        "≤8000 deletable, 12000 non-Musketeer not"
                    );
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![11]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "≤8000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "12000 foe survives"
        );
    }

    // Fewer than 7 returned → no delete.
    #[test]
    fn no_delete_below_seven_returned() {
        let reg = Registry::new(vec![&CARD, &OPTION, &FOE_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT7-015".into()];
        g.players[0].deck = vec!["T-OPT".into()];
        g.players[0].trash = vec!["T-OPT".into(), "T-OPT".into()]; // only 2 returnable
        g.players[1].battle.push(inst(11, &["T-FSML"]));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "fewer than 7 returned ⇒ no delete"
        );
    }
}
