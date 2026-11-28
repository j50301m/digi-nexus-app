//! BT20-075 Loudmon（ラウドモン） — Digimon / Purple·Red / Lv.5 / DP 8000 / play 8 / Ultimate / Virus /
//!   [Cyborg]/[LIBERATOR].
//! Digivolve: Purple·Red Lv.4: Cost 4 (a 2-colour card = two single-colour OR lines, §4-24).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Dark Dragon]/[Evil Dragon] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Trash 2 cards in your hand. Then, for the turn, 1 of your Digimon
//!     gains ＜Raid＞ and ＜Piercing＞ and gets +4000 DP.
//!   (Rule) Trait: Has [Dark Dragon] Type.
//! [Inherited]
//!   [Your Turn] While you have 4 or fewer cards in your hand, all of your Digimon with the
//!     [Dark Dragon] or [Evil Dragon] trait gain ＜Security A. +1＞.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_075::GRANT_PICK;
use crate::decision::prompt::catalog::bt20_075::TRASH_TWO_PICK;

/// `[On Play]`/`[When Digivolving]`: trash 2 hand cards (mandatory), then grant 1 of your Digimon
/// ＜Raid＞ + ＜Piercing＞ + +4000 DP for the turn.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
    if !hand.is_empty() {
        let picks = ctx.pick_from_cards_prompt(hand, 2, 2, &TRASH_TWO_PICK)?;
        if !picks.is_empty() {
            ops.push(Op::TrashFromHand {
                player: p,
                indices: picks,
            });
        }
    }
    if ops.is_empty() {
        grant_buffs(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| grant_buffs(ctx)))
    }
}

fn grant_buffs(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? {
        ops.push(Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Raid,
            duration: Duration::ThisTurn,
        });
        ops.push(Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Piercing,
            duration: Duration::ThisTurn,
        });
        ops.push(Op::ModifyDp {
            iid: target,
            delta: 4000,
            duration: Duration::ThisTurn,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// A [Dark Dragon] OR [Evil Dragon] top card (the inherited board-grant recipient predicate).
fn dark_or_evil_dragon(d: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt20_075::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt20_075::TRAIT_EXACT_2.matches(&d)
}

/// Inherited `[Your Turn]` board grant: while the controller has ≤4 cards in hand, grant
/// ＜Security A. +1＞ to every friendly [Dark Dragon]/[Evil Dragon] (predicate matched by
/// `Scope::YourMatching`). The hand-size GATE lives here (the recipient predicate can't see hand size).
fn inherited_security_attack_condition(pctx: &PersistentCtx) -> bool {
    let hand_size = pctx.game.hand_len(pctx.controller);
    hand_size <= 4
}

pub static CARD: CardDef = CardDef {
    number: "BT20-075",
    name: "ラウドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR lines (NOT &[Purple, Red]).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special] [Digivolve] Lv.4 w/[Dark Dragon] OR [Evil Dragon]: Cost 3 (two trait OR-lines).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["魔竜型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["邪竜型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::LIBERATOR],
    rule_traits: &["魔竜型"],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] Trash 2 cards in your hand. Then, for the turn, 1 of your Digimon gains ＜Raid＞ and ＜Piercing＞ and gets +4000 DP.",
            "【登場時】【進化時】自分の手札2枚を破棄する。その後、ターン終了まで、自分のデジモン1体は≪突進≫と≪貫通≫を得て、DP+4000。",
            "【登場時】【進化時】廢除我方手牌2張。之後，在回合結束前，我方1隻數碼寶貝獲得《突進》和《貫通》、DP值+4000。",
            "【登场时】【进化时】丢弃我方的2张手牌。此后，直到回合结束为止，我方的1只数码宝贝获得《突进》和《贯通》效果，且DP+4000。",
        ),
    }],
    effects: &[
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
        active_at: ActiveAt::Inherited,
        scope: Scope::YourMatching(dark_or_evil_dragon),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_security_attack_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PUR4: CardDef = CardDef {
        number: "T-PUR4",
        name: "Pur4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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
    // A friendly [Evil Dragon] (the inherited board-grant recipient).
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
    fn dual_lines_special_trait_lines_and_ghost_dark_dragon() {
        assert!(
            CARD.digivolve.iter().take(2).all(|r| r.colors.len() <= 1),
            "two single-colour OR lines"
        );
        // The special trait lines are colourless OR-lines (Dark Dragon OR Evil Dragon), not one AND-line.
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
        assert!(
            CARD.rule_traits.contains(&"魔竜型"),
            "[Dark Dragon] (Rule) Trait"
        );
    }

    // [When Digivolving]: trash 2 hand cards, then grant Loudmon ＜Raid＞＜Piercing＞+4000 for the turn.
    #[test]
    fn on_digivolving_trashes_two_then_grants() {
        let reg = Registry::new(vec![&CARD, &PUR4, &JUNK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PUR4"])); // the digivolve source (→ Loudmon)
        g.players[0].hand = vec!["BT20-075".into(), "T-JUNK".into(), "T-JUNK".into()];
        // Empty deck → the §8-1-3 digivolve draw-1 is a no-op (§8-1-2-8), so after Loudmon leaves
        // the hand to digivolve the hand is exactly the 2 junk → trash 2 → 0 left.
        g.players[0].deck = vec![];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])), // trash 2 junk
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(e.game().players[0].hand.is_empty());
                    assert_eq!(e.game().players[0].trash.len(), 2);
                    assert_eq!(crate::effective_dp(e.game(), &reg, 1), 8000);
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Raid),
            "Loudmon gained ＜Raid＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "Loudmon gained ＜Piercing＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            8000 + 4000,
            "+4000 DP for the turn"
        );
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "2 hand cards trashed (Loudmon left hand to digivolve)"
        );
    }

    // box #0 [On Play]: trash 2 hand cards, then grant Loudmon ＜Raid＞＜Piercing＞+4000 for the turn,
    // via a real play (not a digivolve).
    #[test]
    fn on_play_trashes_two_then_grants() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-075".into(), "T-JUNK".into(), "T-JUNK".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1]), Answer::Iids(vec![40])],
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 40, Property::Raid),
            "Loudmon gained ＜Raid＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 40, Property::Piercing),
            "Loudmon gained ＜Piercing＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 40),
            8000 + 4000,
            "+4000 DP for the turn"
        );
        assert_eq!(c.players[0].hand.len(), 0, "2 hand cards trashed");
    }

    #[test]
    fn empty_or_short_hand_still_grants_after_actual_trash() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        for count in 0..=2 {
            let mut g = base();
            g.players[0].hand = vec!["BT20-075".into()];
            g.players[0].hand.extend(vec!["T-JUNK".into(); count]);
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut saw_grant = false;
            for _ in 0..20 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone()
                {
                    DecisionKind::ChooseCards { .. } => {
                        e.answer_choice(Answer::Indices((0..count).collect()))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        saw_grant = true;
                        assert_eq!(options, vec![40]);
                        assert!(e.game().players[0].hand.is_empty());
                        assert_eq!(e.game().players[0].trash.len(), count);
                        assert_eq!(crate::effective_dp(e.game(), &reg, 40), 8000);
                        e.answer_choice(Answer::Iids(vec![40]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(saw_grant);
            assert_eq!(crate::effective_dp(e.committed(), &reg, 40), 12000);
            assert!(crate::has_keyword(e.committed(), &reg, 40, Property::Raid));
            assert!(crate::has_keyword(
                e.committed(),
                &reg,
                40,
                Property::Piercing
            ));
        }
    }

    // Inherited [Your Turn]: while ≤4 cards in hand, friendly [Evil Dragon] gains ＜Security A. +1＞.
    #[test]
    fn inherited_grants_sec_attack_when_hand_le_4() {
        let reg = Registry::new(vec![&CARD, &EVIL_DRAGON, &PUR4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT20-075", "T-PUR4"])); // Loudmon buried (inherited live)
        g.players[0].battle.push(inst(2, &["T-ED"])); // a friendly Evil Dragon
        g.players[0].hand = vec!["T-PUR4".into(); 4]; // exactly 4 → grant active
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "[Evil Dragon] gains ＜Sec A.+1＞ while ≤4 hand"
        );
    }

    // Inherited gate: with 5 cards in hand the grant turns OFF.
    #[test]
    fn inherited_off_when_hand_gt_4() {
        let reg = Registry::new(vec![&CARD, &EVIL_DRAGON, &PUR4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT20-075", "T-PUR4"]));
        g.players[0].battle.push(inst(2, &["T-ED"]));
        g.players[0].hand = vec!["T-PUR4".into(); 5]; // 5 > 4 → grant off
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "no ＜Sec A.+1＞ while >4 hand"
        );
    }
}
