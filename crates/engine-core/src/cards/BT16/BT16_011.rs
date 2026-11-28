//! BT16-011 Garudamon (X Antibody)（ガルダモンX抗体） — Digimon / Red / Lv.5 / DP 8000 / play 8 / Ultimate / Vaccine /
//!   [Birdkin]/[X Antibody].
//! Digivolve: Red Lv.4: Cost 3.
//! Special Digivolution Condition: [Digivolve] [Garudamon]: Cost 0.
//! Effect: [On Play] [When Digivolving] You may return 1 red Digimon card from your trash to the hand.
//!           Then, if [Garudamon] or [X Antibody] is in this Digimon's digivolution cards, delete 1 of
//!           your opponent's Digimon with as much or less DP as this Digimon.
//!         [Your Turn] [Once Per Turn] When a red card returns from your trash to the hand, 1 of your
//!           Digimon gains ＜Rush＞ for the turn.
//! Inherited: [On Deletion] Trash the top card of your opponent's security stack.
//! Security: (none)
//!
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (same body): OPTIONALLY return 1 red Digimon card
//!   from trash to hand (labeled yes/no gate then pick). THEN, if a card NAMED [Garudamon]
//!   (alias-aware) or NAMED [X Antibody] (BT9-109) is among this Digimon's digivolution cards, delete
//!   1 opponent Digimon whose effective DP ≤ THIS Digimon's effective DP. Both brackets are §2-3-1-2
//!   exact NAME references — Q1827/Q1834: a buried card carrying the [X Antibody] TRAIT does NOT count.
//!
//! References: §2-3-1-3, §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_011::DELETE_PICK;
use crate::decision::prompt::catalog::bt16_011::RETURN_PICK;
use crate::decision::prompt::catalog::bt16_011::RUSH_PICK;

/// "1 red Digimon card" in the trash.
fn red_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_colors().contains(&Color::Red)
}

/// Whether `iid` has a card NAMED [Garudamon] (alias-aware) or NAMED [X Antibody] among its
/// digivolution cards (under the top). Both brackets are §2-3-1-2 exact name references — Q1827/Q1834
/// answer this exact idiom with "having a card with [X Antibody] in its traits doesn't count", so the
/// [X-Antibody] TRAIT is NOT a match here; BT9-109, the Option literally named [X Antibody] (and
/// carrying no such trait), is.
fn has_garudamon_or_x_dv_card(ctx: &Ctx, iid: Iid) -> bool {
    name_in_under_cards(
        ctx,
        iid.clone(),
        &crate::card_query::catalog::bt16_011::NAME_EXACT_1,
    ) || name_in_under_cards(
        ctx,
        iid,
        &crate::card_query::catalog::bt16_011::NAME_EXACT_2,
    )
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "You may return 1 red Digimon card from your trash to the hand" — optional gate then pick.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(red_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
            .first()
            && let Some(&(idx, _)) = cands.get(pos)
        {
            ops.push(Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![idx],
            });
        }
    }
    if ops.is_empty() {
        return delete_after_return(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        delete_after_return(ctx)
    }))
}

fn delete_after_return(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, if [Garudamon] or [X Antibody] is in this Digimon's digivolution cards, delete 1 of your
    // opponent's Digimon with as much or less DP as this Digimon." (Runs even if the return was
    // declined — the "if" reads the digivolution cards, not the return.)
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if has_garudamon_or_x_dv_card(ctx, me.clone()) {
        let cap = ctx.dp(&me);
        if !cap.exists() {
            return Ok(Outcome::Nothing);
        }
        if let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)?
        {
            ops.push(Op::Delete { iid: target });
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[Your Turn][Once Per Turn]` (`When::CardAddedToHand`): a red card returned from your trash to your
/// hand → grant 1 of your Digimon ＜Rush＞ for the turn. (Engine M10 approximation: the event carries
/// only `player`, so "a red card from trash" is approximated as "an effect added ≥1 card to your hand".)
fn on_red_returned_grant_rush(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::CardAddedToHand { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player != ctx.controller {
        return Ok(Outcome::Nothing); // "returns to YOUR hand"
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &RUSH_PICK)? {
            Some(target) => Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![target],
                keyword: Kw::Rush,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// inherited `[On Deletion]`: trash the top card of the OPPONENT's security stack.
fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-011",
    name: "ガルダモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Garudamon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("ガルダモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BIRDKIN, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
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
                "[On Deletion] Trash the top card of your opponent's security stack.",
                "【消滅時】相手のセキュリティを上から1枚破棄する。",
                "【消滅時】從對方安全區最上面廢除1張卡片。",
                "【消灭时】丢弃对方安防区最上方的1张卡牌。",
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
                "[On Play] [When Digivolving] You may return 1 red Digimon card from your trash to the hand. Then, if [Garudamon] or [X Antibody] is in this Digimon's digivolution cards, delete 1 of your opponent’s Digimon with as much or less DP as this Digimon.",
                "【登場時】【進化時】自分のトラッシュから、赤のデジモンカード1枚を手札に戻せる。その後、このデジモンの進化元に「ガルダモン」/「X抗体」があるなら、このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】從我方廢卡區中，可將1張紅色數碼寶貝卡放回手牌。之後，若此數碼寶貝的進化元中有「伽樓達獸」/「X抗體」，消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【登场时】【进化时】可以从我方的废弃区中，将1张红色数码宝贝卡牌放回到手牌中。此后，若此数码宝贝的进化源中存在“伽楼达兽”/“X抗体”，则消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When a red card returns from your trash to the hand, 1 of your Digimon gains ＜Rush＞ for the turn.",
                "【自分のターン】[ターンに1回]自分のトラッシュから、赤のカードが手札に戻ったとき、ターン終了まで、自分のデジモン1体は≪速攻≫を得る。",
                "【我方回合】［每回合1次］從我方廢卡區中，將紅色卡片放回手牌時，在回合結束前，我方1隻數碼寶貝獲得《速攻》。",
                "【我方的回合】[每回合1次]当从我方的废弃区中将红色卡牌放回到手牌时，直到回合结束为止，我方的1只数码宝贝获得《速攻》效果。",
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
        Effect::new(
            When::CardAddedToHand,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_red_returned_grant_rush(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GARUDAMON: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルダモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::BIRDKIN],
        ..CardDef::EMPTY
    };
    static RED_DIG: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // BT9-109's shape: an Option NAMED [X Antibody] with no [X-Antibody] trait (Q1827).
    static XAB_OPTION: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // The inverse fixture: the [X-Antibody] TRAIT under a name matching NEITHER bracket.
    static XTRAIT4: CardDef = CardDef {
        number: "T-XT4",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn ace_like_garudamon_name_alias() {
        // The printed face carries no 〈ルール〉名称:「Garudamon」としても扱う line, so the
        // "(X Antibody)" suffix does NOT make this card also named [Garudamon] — §2-3-1-4 covers
        // only ACE. The two reads stay split, which is exactly why this card's own special
        // digivolution line has to exclude the X-Antibody form by TRAIT: a name-CONTAINS
        // read still catches it.
        assert!(!crate::test_name_is(&CARD, "ガルダモン"));
        assert!(crate::test_name_contains(&CARD, "ガルダモン"));
        assert!(crate::test_name_is(&CARD, "ガルダモンX抗体"));
    }

    // [When Digivolving] onto a [Garudamon] base: return a red Digimon from trash, then (Garudamon in
    // digivolution cards) delete the ≤8000 opponent (5000). The 12000 opponent survives. The return
    // also grants a Digimon ＜Rush＞ via the [Your Turn] box.
    #[test]
    fn digivolving_returns_red_then_deletes_le_self_dp() {
        for accept_return in [true, false] {
            let reg = Registry::new(vec![&CARD, &GARUDAMON, &RED_DIG, &OPP_SMALL, &OPP_BIG]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["T-GARU"], false)); // a [Garudamon] base
            g.players[0].hand = vec!["BT16-011".into()];
            g.players[0].deck = vec!["T-RED".into()]; // §8-1-3 draw
            g.players[0].trash = vec!["T-RED".into()]; // a red Digimon to return
            g.players[1].battle.push(inst(10, &["T-OS"], false)); // 5000 (≤8000)
            g.players[1].battle.push(inst(11, &["T-OB"], false)); // 12000 (>8000)
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                let d = e.decision().expect("d");
                if d.prompt.label.as_ref() == Some(&DELETE_PICK) {
                    assert_eq!(
                        e.game().players[0].trash.len(),
                        usize::from(!accept_return),
                        "return choice completed before delete question"
                    );
                    assert_eq!(
                        e.game().players[0].hand.len(),
                        1 + usize::from(accept_return)
                    );
                    assert!(
                        !crate::has_keyword(e.game(), &reg, 1, Property::Rush),
                        "ordinary return reactor waits for the parent"
                    );
                }
                let kind = d.kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        e.answer_choice(Answer::Indices(if accept_return {
                            vec![0]
                        } else {
                            vec![]
                        }))
                    } // return the red
                    DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                        e.answer_choice(Answer::Iids(vec![10])) // delete the ≤8000 opponent
                    }
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                        e.answer_choice(Answer::Iids(vec![1])) // grant Rush to self (the [Your Turn] box)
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
                c.players[0].hand.iter().any(|x| x == "T-RED"),
                "red Digimon returned to hand"
            );
            assert!(
                !c.players[1].battle.iter().any(|i| i.iid == 10),
                "the ≤8000 opponent deleted"
            );
            assert!(
                c.players[1].battle.iter().any(|i| i.iid == 11),
                "the 12000 opponent survives"
            );
            assert_eq!(
                crate::has_keyword(c, &reg, 1, Property::Rush),
                accept_return,
                "ordinary Rush follows only the accepted return after the parent finishes"
            );
            assert_eq!(c.players[0].trash.len(), usize::from(!accept_return));
        }
    }

    // §2-3-1-2 / Q1827: a card NAMED [X Antibody] (BT9-109's shape) among the digivolution cards
    // satisfies the bracket → the delete clause runs.
    #[test]
    fn digivolving_over_named_x_antibody_deletes() {
        let reg = Registry::new(vec![&CARD, &RED_DIG, &XAB_OPTION, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // bottom→top: the [X Antibody] Option, then a plain red Lv.4 as the active top.
        g.players[0]
            .battle
            .push(inst(1, &["T-XAB", "T-RED"], false));
        g.players[0].hand = vec!["BT16-011".into()];
        g.players[0].deck = vec!["T-RED".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-RED".into()];
        g.players[1].battle.push(inst(10, &["T-OS"], false)); // 5000 (≤8000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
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
            "a card NAMED [X Antibody] under the top → the delete clause ran"
        );
    }

    // Q1827/Q1834: a digivolution card carrying only the [X-Antibody] TRAIT does NOT satisfy the
    // bracket → the delete clause is skipped (the trash-return half still runs).
    #[test]
    fn digivolving_over_x_antibody_trait_only_source_skips_delete() {
        let reg = Registry::new(vec![&CARD, &XTRAIT4, &RED_DIG, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-XT4"], false)); // [X-Antibody] TRAIT, name "Traitmon"
        g.players[0].hand = vec!["BT16-011".into()];
        g.players[0].deck = vec!["T-RED".into()];
        g.players[0].trash = vec!["T-RED".into()];
        g.players[1].battle.push(inst(10, &["T-OS"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_delete_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&DELETE_PICK) {
                saw_delete_pick = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The return half proves the effect body actually ran — otherwise "no delete" is vacuous.
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RED"),
            "the unconditional return half still fired"
        );
        assert!(!saw_delete_pick, "the delete pick was never offered");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the [X-Antibody] TRAIT is not the NAME [X Antibody] → no delete"
        );
    }

    // inherited [On Deletion]: when a buried Garudamon X is deleted, trash the opponent's security top.
    #[test]
    fn inherited_trashes_opponent_security_top() {
        let reg = Registry::new(vec![&CARD, &GARUDAMON, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // A Digimon (iid 1) with Garudamon X buried (inherited live), set to 0 DP → rule deletion.
        let mut victim = inst(1, &["BT16-011", "T-GARU"], false);
        victim.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-8000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(victim);
        g.players[1].security = vec![SecCard::down("T-OS".into()), SecCard::down("T-OS".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 0-DP Digimon was deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "opponent's security top trashed (2 → 1)"
        );
    }

    // box0 [On Play]: playing Garudamon (X Antibody) from hand also returns a red Digimon from trash,
    // and (no [Garudamon]/[X Antibody] digivolution cards on a fresh play) skips the delete clause.
    #[test]
    fn on_play_returns_red_from_trash() {
        let reg = Registry::new(vec![&CARD, &RED_DIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-011".into()];
        g.players[0].trash = vec!["T-RED".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // the [Your Turn] CardAddedToHand box also fires on this return, granting ＜Rush＞ to
                // the only Digimon on the field (mandatory, min=1) — the only Digimon is itself.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-RED"),
            "red Digimon returned to hand"
        );
    }
}
