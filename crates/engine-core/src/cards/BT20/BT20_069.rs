//! BT20-069 Punkmon（パンクモン） — Digimon / Purple·Red / Lv.4 / DP 5000 / play cost 5 / Champion / Virus /
//!   [Dark Dragon]·[LIBERATOR].
//! Digivolve: Purple Lv.3: Cost 3 / Red Lv.3: Cost 3 (an OR — a purple OR a red Lv.3 source).
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Evil] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] Trash 1 card in your hand. Then, until the end of your opponent's
//!     turn, 1 of your Digimon gains ＜Blocker＞ and ＜Retaliation＞.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_069::GRANT_PICK;
use crate::decision::prompt::catalog::bt20_069::TRASH_PICK;

/// `[On Play]`/`[When Digivolving]`: trash 1 hand card, then grant 1 Digimon ＜Blocker＞+＜Retaliation＞.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // (1) "Trash 1 card in your hand" — mandatory if the hand is non-empty (labeled pick).
    let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
    if !hand.is_empty()
        && let Some(&idx) = ctx.pick_from_cards_prompt(hand, 1, 1, &TRASH_PICK)?.first()
    {
        ops.push(Op::TrashFromHand {
            player: p,
            indices: vec![idx],
        });
    }
    if ops.is_empty() {
        grant_keywords(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| grant_keywords(ctx)))
    }
}

fn grant_keywords(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? {
        let dur = until_their_turn_end(ctx);
        ops.push(Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Blocker,
            duration: dur.clone(),
        });
        ops.push(Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Retaliation,
            duration: dur,
        });
    }
    Ok(Outcome::Sequence(ops))
}
pub static CARD: CardDef = CardDef {
    number: "BT20-069",
    name: "パンクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24), NOT a single Purple+Red AND source.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Evil] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["小悪魔型"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_DRAGON, crate::TypeTrait::LIBERATOR],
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
            "[On Play] [When Digivolving] Trash 1 card in your hand. Then, until the end of your opponent's turn, 1 of your Digimon gains ＜Blocker＞ and ＜Retaliation＞.",
            "【登場時】【進化時】自分の手札1枚を破棄する。その後、相手のターン終了まで、自分のデジモン1体は≪ブロッカー≫と≪道連れ≫を得る。",
            "【登場時】【進化時】廢除我方手牌1張。之後，在對方回合結束前，我方1隻數碼寶貝獲得《格擋》和《同行》。",
            "【登场时】【进化时】丢弃我方的1张手牌。此后，直到对方的回合结束为止，我方的1只数码宝贝获得《阻挡者》和《同归于尽》效果。",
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
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OWN: CardDef = CardDef {
        number: "T-OWN",
        name: "Ownmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    #[test]
    fn dual_colour_is_two_single_colour_or_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND-colour digivolve line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["小悪魔型"] && r.level == Some(3) && r.cost == 2),
            "[Special Digivolution Condition] Lv.3 w/[Evil]: Cost 2"
        );
    }

    // [On Play]: trash a hand card, then grant a chosen Digimon ＜Blocker＞ + ＜Retaliation＞.
    #[test]
    fn on_play_trashes_then_grants_blocker_retaliation() {
        let reg = Registry::new(vec![&CARD, &SRC3, &OWN]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-OWN"])); // the grant recipient
        g.players[0].hand = vec!["BT20-069".into(), "T-SRC3".into()];
        g.players[0].deck = vec!["T-SRC3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash a hand card
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(e.game().players[0].trash, vec!["T-SRC3"]);
                    assert!(e.game().players[0].hand.is_empty());
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "＜Blocker＞ granted"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Retaliation),
            "＜Retaliation＞ granted"
        );
        // 1 card trashed from hand (Punkmon left the hand on play; the remaining T-SRC3 was trashed).
        assert_eq!(c.players[0].trash.len(), 1, "trashed 1 card from hand");
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): trash a hand card, then grant a chosen
    // Digimon ＜Blocker＞ + ＜Retaliation＞, via a real digivolve.
    #[test]
    fn when_digivolving_trashes_then_grants_blocker_retaliation() {
        let reg = Registry::new(vec![&CARD, &SRC3, &OWN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC3"])); // the digivolve source
        g.players[0].battle.push(inst(2, &["T-OWN"])); // the grant recipient
        g.players[0].hand = vec!["BT20-069".into(), "T-SRC3".into()];
        g.players[0].deck = vec!["T-SRC3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(e.game().players[0].trash, vec!["T-SRC3"]);
                    assert_eq!(e.game().players[0].hand.len(), 1);
                    let pick = if options.contains(&2) { 2 } else { options[0] };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker)
                || crate::has_keyword(c, &reg, 1, Property::Blocker),
            "＜Blocker＞ granted"
        );
        assert_eq!(c.players[0].trash.len(), 1, "trashed 1 card from hand");
    }

    // Inherited [Your Turn] +2000 DP: Punkmon buried grants the carrier +2000 on its controller's turn.
    #[test]
    fn inherited_your_turn_dp_2000() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT20-069", "T-HOST"]));
        let with = crate::effective_dp(&g, &reg, 1);
        // bare HOST (no Punkmon under it) for the baseline.
        let mut g2 = base();
        g2.players[0].battle.push(inst(1, &["T-HOST"]));
        let without = crate::effective_dp(&g2, &reg, 1);
        assert_eq!(with - without, 2000, "inherited [Your Turn] +2000 DP");
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
