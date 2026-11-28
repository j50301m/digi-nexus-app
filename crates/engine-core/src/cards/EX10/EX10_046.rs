//! EX10-046 Devimon（デビモン） — Digimon / Purple / Lv.4 / DP 5000 / play cost 5 / Champion / Virus /
//!   [Fallen Angel].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   [Start of Your Main Phase] [When Digivolving] If your opponent has 10 or fewer cards in their
//!     trash, trash the top 2 cards of both players' decks. Then, if they have 10 or more cards in
//!     their trash, you may return 1 card with the [Fallen Angel] or [Undead] trait from your trash
//!     to the hand.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Trash the top card of both players' decks.
//! [Security] (none)
//! Q&A:
//!   Q5127 — with the opponent at 8 trash: the "if 10 or fewer" mill of their deck top 2 (→ 10) runs,
//!     and the part after "then" is still processed (each "if" reads the trash at its own point).
//!   Q5128 — with the opponent at 11 trash: the "if 10 or fewer" mill does NOT run, but the part after
//!     "then" (the ≥10 return) IS still processed. So the two gates are INDEPENDENT.
//!
//! - effect[0]/[1] `[Start of Your Main Phase]`/`[When Digivolving]` (shared body):
//!   1. If the opponent's trash is ≤10, trash the top 2 of BOTH decks (`Op::TrashTopDeck` ×2) — step 1.
//!   2. Then, if the opponent's trash is ≥10, you MAY return 1 [Fallen Angel]/[Undead] card from YOUR
//!      trash to hand — a single optional "you may": yes/no gate first, then a labeled pick. Both the
//!      ≥10 count and the return candidates read the trashes step 1 produced (Q749), so a card this
//!      effect just milled is a valid return target because it is really in the trash by then.
//! - inherited `[When Attacking][Once Per Turn]`: trash the top card of both decks (`Op::TrashTopDeck`
//!   ×2, n:1) — any attack the carrier declares.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_046::RETURN_PICK;

/// A [Fallen Angel]- or [Undead]-trait card (the return candidate).
fn fallen_angel_or_undead(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex10_046::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex10_046::TRAIT_EXACT_2.matches(&d)
}

/// "Then, if they have 10 or more cards in their trash, you may return 1 [Fallen Angel]/[Undead]
/// card from your trash to the hand." — both reads on the live board.
fn maybe_return_one(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    if ctx.game.trash_len(opp) < 10 {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(fallen_angel_or_undead))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let picked = ctx.pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?;
    let Some((idx, _)) = picked.first().and_then(|&j| cands.get(j)) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![*idx],
    }]))
}

/// Shared `[Start of Your Main Phase]`/`[When Digivolving]` body.
fn start_or_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    // "If your opponent has 10 or fewer cards in their trash, trash the top 2 of both decks."
    // Q5128: when it does not fire, the part after "then" is still processed.
    if ctx.game.trash_len(opp) > 10 {
        return maybe_return_one(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![
            Op::TrashTopDeck { player: p, n: 2 },
            Op::TrashTopDeck { player: opp, n: 2 },
        ],
        |ctx, _applied| maybe_return_one(ctx),
    ))
}

/// Inherited `[When Attacking][Once Per Turn]`: trash the top card of both decks.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::Sequence(vec![
        Op::TrashTopDeck { player: p, n: 1 },
        Op::TrashTopDeck {
            player: 1 - p,
            n: 1,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-046",
    name: "デビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Trash the top card of both players' decks.",
                "【アタック時】[ターンに1回]お互いのデッキの上から1枚破棄する。",
                "【攻擊時】［每回合1次］從雙方卡組最上面廢除1張卡片。",
                "【攻击时】[每回合1次]丢弃双方卡组最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [When Digivolving]",
                "【自分のメインフェイズ開始時】【進化時】",
                "【我方主要階段開始時】【進化時】",
                "【我方的主要阶段开始时】【进化时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [When Digivolving] If your opponent has 10 or fewer cards in their trash, trash the top 2 cards of both players' decks. Then, if they have 10 or more cards in their trash, you may return 1 card with the [Fallen Angel] or [Undead] trait from your trash to the hand.",
                "【自分のメインフェイズ開始時】【進化時】相手のトラッシュが10枚以下なら、お互いのデッキの上から2枚破棄する。その後、相手のトラッシュが10枚以上なら、自分のトラッシュから、特徴に「堕天使型」/「アンデッド型」を持つカード1枚を手札に戻せる。",
                "【我方主要階段開始時】【進化時】若對方廢卡區的卡片10張以下，從雙方卡組最上面廢除2張卡片。之後，若對方廢卡區的卡片10張以上，從我方廢卡區中，可將1張擁有「墮天使型」/「不死型」特徵的卡片放回手牌。",
                "【我方的主要阶段开始时】【进化时】若对方废弃区中的卡牌不多于10张，则丢弃双方卡组最上方的2张卡牌。此后，若对方的废弃区中有10张或更多卡牌，则可以从我方的废弃区中，将1张拥有“堕天使型”/“不死型”特征的卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 purple digivolve source.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MILL: CardDef = CardDef {
        number: "T-MILL",
        name: "Millmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Fallen Angel] card in the trash (the return candidate).
    static FALLEN: CardDef = CardDef {
        number: "T-FALL",
        name: "Fallenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    // A Lv.4 top so the inherited box is live.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.form.as_trait(), ["成熟期"]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"堕天使型")
        );
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].cost, 2);
        // The inherited box is a once-per-turn mill on both decks.
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.active_at == ActiveAt::Inherited && (e.uses_per_turn == 1))
        );
    }

    // [When Digivolving] with opp trash ≤10: mill top 2 of both decks. Opp starts at 9 → after milling
    // 2 → 11 ≥ 10 → the return step opens; a [Fallen Angel] in own trash is returnable.
    #[test]
    fn mill_both_decks_then_return_when_opp_hits_ten() {
        let reg = Registry::new(vec![&CARD, &BASE, &MILL, &FALLEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["EX10-046".into()];
        g.players[0].deck = vec!["T-MILL".into(); 5];
        g.players[0].trash = vec!["T-FALL".into()]; // a returnable [Fallen Angel]
        g.players[1].deck = vec!["T-MILL".into(); 5];
        g.players[1].trash = vec!["T-MILL".into(); 9]; // 9 → after +2 mill = 11 ≥ 10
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The normal digivolve draws 1 (§8-1-3) BEFORE the effect mills 2 → own deck 5 − 1 − 2 = 2.
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "own deck: digivolve draw 1 + mill 2"
        );
        assert_eq!(c.players[1].deck.len(), 3, "opponent deck milled by 2");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FALL"),
            "the [Fallen Angel] was returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-FALL"),
            "the returned card left the trash"
        );
    }

    // box #0 [Start of Your Main Phase] (real drive): the same body, reached by the phase advance
    // into Main with Devimon already on the field (no digivolve draw to net out).
    #[test]
    fn start_of_main_mills_both_decks_then_returns() {
        let reg = Registry::new(vec![&CARD, &MILL, &FALLEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.turn_count = 5;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["EX10-046"]));
        g.players[0].deck = vec!["T-MILL".into(); 5];
        g.players[0].trash = vec!["T-FALL".into()]; // a returnable [Fallen Angel]
        g.players[1].deck = vec!["T-MILL".into(); 5];
        g.players[1].trash = vec!["T-MILL".into(); 9]; // 9 → after +2 mill = 11 ≥ 10
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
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
        assert_eq!(c.players[0].deck.len(), 3, "own deck milled by 2");
        assert_eq!(c.players[1].deck.len(), 3, "opponent deck milled by 2");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FALL"),
            "the [Fallen Angel] was returned to hand"
        );
    }

    // opp trash > 10: the ≤10 mill is SKIPPED, but the ≥10 return still runs (Q5128).
    #[test]
    fn no_mill_but_return_when_opp_over_ten() {
        let reg = Registry::new(vec![&CARD, &BASE, &MILL, &FALLEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["EX10-046".into()];
        g.players[0].deck = vec!["T-MILL".into(); 5];
        g.players[0].trash = vec!["T-FALL".into()];
        g.players[1].deck = vec!["T-MILL".into(); 5];
        g.players[1].trash = vec!["T-MILL".into(); 11]; // 11 > 10 → no mill, but ≥10 return runs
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // No effect mill (opp trash > 10), but the normal digivolve still draws 1 → own deck 5 − 1 = 4.
        assert_eq!(
            c.players[0].deck.len(),
            4,
            "no effect mill; only the digivolve draw"
        );
        assert_eq!(c.players[1].deck.len(), 5, "no mill (opp trash > 10)");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FALL"),
            "the ≥10 return still ran (Q5128)"
        );
    }

    // opp trash small (≤10) AND stays below 10 after mill: mill both decks, NO return step.
    #[test]
    fn mill_only_when_still_below_ten() {
        let reg = Registry::new(vec![&CARD, &BASE, &MILL, &FALLEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["EX10-046".into()];
        g.players[0].deck = vec!["T-MILL".into(); 5];
        g.players[0].trash = vec!["T-FALL".into()];
        g.players[1].deck = vec!["T-MILL".into(); 5];
        g.players[1].trash = vec!["T-MILL".into(); 3]; // 3 → after +2 = 5 < 10 → no return
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "no return gate below 10");
        let c = e.committed();
        // The normal digivolve draws 1 (§8-1-3) before the effect mills 2 → own deck 5 − 1 − 2 = 2.
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "own deck: digivolve draw 1 + mill 2"
        );
        assert_eq!(c.players[1].deck.len(), 3, "opponent deck milled by 2");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FALL"),
            "no return — the card stays in trash"
        );
    }

    // Inherited [When Attacking]: mill the top card of BOTH decks.
    #[test]
    fn inherited_attacking_mills_both_decks() {
        let reg = Registry::new(vec![&CARD, &TOP, &MILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX10-046", "T-TOP"])); // Devimon inherited under a Lv.4 top
        g.players[0].deck = vec!["T-MILL".into(); 3];
        g.players[1].deck = vec!["T-MILL".into(); 3];
        g.players[1].security = vec!["T-MILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 2, "own deck milled by 1");
        assert_eq!(c.players[1].deck.len(), 2, "opponent deck milled by 1");
    }

    // §15-1-6 / Q749 (A): "if they have 10 or more cards in their trash" counts the trash the mill
    // produced. Opponent at 8 with 2 cards left in their deck: the old projection said 10 and opened
    // the return; the continuation reads the real 8 and asks nothing.
    #[test]
    fn the_ten_card_test_reads_the_real_trash_not_the_deck() {
        let reg = Registry::new(vec![&CARD, &MILL, &FALLEN]);
        let mut g = Game::new();
        g.players[0].trash = vec!["T-FALL".into()];
        g.players[0].deck = vec!["T-MILL".into(); 4];
        g.players[1].trash = vec!["T-MILL".into(); 8];
        g.players[1].deck = vec!["T-MILL".into(); 2];
        let answers = [Answer::Bool(true)];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-046".into()),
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
            start_or_digivolving(&ctx).expect("no pause")
        else {
            panic!("expected the two-step mill-then-return shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [
                crate::OpData::TrashTopDeck { player: 0, n: 2 },
                crate::OpData::TrashTopDeck { player: 1, n: 2 }
            ]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![
                        crate::OpReportData::Took,
                        crate::OpReportData::Took
                    ])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "8 in the opponent's trash is not 10 — the cards the mill will move are not counted early"
        );
    }
}
