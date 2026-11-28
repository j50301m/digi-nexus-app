//! EX5-018 Garurumon (X Antibody)（ガルルモンX抗体） — Digimon / Blue·Purple / Lv.4 / DP 6000 / play 6 / Champion /
//!   Vaccine / [Beast]·[X-Antibody].
//! Digivolve: Blue·Purple Lv.3: Cost 3 (§4-24 dump row `["blue","purple"]` = TWO single-colour OR
//!   lines). [Special Digivolution Condition] [Digivolve] [Garurumon]: Cost 0.
//! [Effect]
//!   [When Digivolving] ＜Draw 2＞. Then, trash 2 cards in your hand. If [Garurumon] or [X Antibody] is
//!     in this Digimon's digivolution cards, gain 1 memory.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon with [Garurumon] or [Omnimon] in its name would be
//!     deleted in battle, by returning 2 non-Digi-Egg cards from your trash to the bottom of the
//!     deck, prevent that deletion.
//! [Security] (none)
//! (no official Q&A rows for this card)
//!
//! - effect[0] `[When Digivolving]`: ＜Draw 2＞ as step 1, then a MANDATORY trash of 2 cards out of
//!   the hand it produced (§3-1-2-2-1: the deck is private, so the cards about to be drawn are not
//!   candidates); THEN, if a card NAMED [Garurumon] or NAMED [X Antibody] is
//!   in this Digimon's digivolution cards (self under-cards), gain 1 memory (independent clause).
//!   Both brackets are BARE (JA 「進化元に「ガルルモン」/「X抗体」がある」, no 「特徴に」) ⇒ §2-3-1-2 exact
//!   name on both halves — Q1827/Q1829/Q1834 (BT9-028 is this card's twin idiom): the [X-Antibody]
//!   TRAIT does not count, and "WereGarurumon"/"Garurumon (X Antibody)" are not [Garurumon].
//!
//! References: §15-7.

use crate::card_query::catalog::ex5_018 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_018::PREVENT_GATE;
use crate::decision::prompt::catalog::ex5_018::RETURN_PICK;
use crate::decision::prompt::catalog::ex5_018::TRASH_PICK;

/// Whether a card NAMED [Garurumon] or NAMED [X Antibody] is among `me`'s digivolution cards — two
/// BARE brackets, so §2-3-1-2 exact-name on both halves (Q1827/Q1829/Q1834).
fn garurumon_or_xab_in_digivolution(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex5_018::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::ex5_018::NAME_EXACT_2)
}

/// `[When Digivolving]`: ＜Draw 2＞, then trash 2 cards of the hand it produced and gain 1 memory if
/// [Garurumon]/[X Antibody] is among this Digimon's digivolution cards.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        move |ctx, _applied| {
            let p = ctx.controller;
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            let want = hand.len().min(2);
            let picks = if want == 0 {
                Vec::new()
            } else {
                ctx.pick_from_cards_prompt(hand, want as u8, want as u8, &TRASH_PICK)?
            };
            Ok(Outcome::then_sequence(
                vec![Op::TrashFromHand {
                    player: p,
                    indices: picks,
                }],
                move |ctx, _| {
                    Ok(if garurumon_or_xab_in_digivolution(ctx, me) {
                        Outcome::Sequence(vec![Op::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        }])
                    } else {
                        Outcome::Nothing
                    })
                },
            ))
        },
    ))
}

/// Inherited `[All Turns][OPT]` `When::WouldBeDeleted`: a [Garurumon]/[Omnimon]-named carrier
/// prevents a BATTLE deletion by returning 2 non-Digi-Egg trash cards to the deck bottom.
static INHERITED_BATTLE_DEATH_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBeDeleted { iid, cause } = ctx.event.clone() else {
            return false;
        };
        if cause != Cause::Battle {
            return false;
        }
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false;
        }
        let name_ok = top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| {
            d.matches_name(&query::PRINTED_1) || d.matches_name(&query::NAME_CONTAINS_OMNIMON)
        });
        if !name_ok {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            opponent: false,
            accept: |d| d.printed_card_type() != CardType::DigiEgg,
            count: CostCardCount::Exact(2),
            position: CostPlacementPosition::Bottom,
            prompt: &RETURN_PICK,
            auto_all: false,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX5-018",
    name: "ガルルモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // Printed "Blue·Purple Lv.3 cost 3" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Garurumon]: Cost 0 (bare-bracket name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ガルルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Draw 2＞. Then, trash 2 cards in your hand. If [Garurumon] or [X Antibody] is in this Digimon's digivolution cards, gain 1 memory.",
                "【進化時】≪2ドロー≫。その後、自分の手札を2枚破棄する。このデジモンの進化元に「ガルルモン」/「X抗体」があるなら、メモリー+1。",
                "【進化時】《2抽》。之後，廢除我方手牌2張。若此數碼寶貝的進化元中有「加魯魯獸」/「X抗體」，記憶體+1。",
                "【进化时】《抽2张卡》。此后，丢弃我方的2张手牌。若此数码宝贝的进化源中存在“加鲁鲁兽”/“X抗体”，则内存值+1。",
            ),
        },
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
                "[All Turns][Once Per Turn] When this Digimon with [Garurumon] or [Omnimon] in its name would be deleted in battle, by returning 2 non-Digi-Egg cards from your trash to the bottom of the deck, prevent that deletion.",
                "【お互いのターン】［ターンに1回］名称に「ガルルモン」/「オメガモン」を含むこのデジモンがバトルで消滅するとき、自分のトラッシュのデジタマカード以外のカード2枚をデッキの下に戻すことで、消滅しない。",
                "【雙方回合】［每回合1次］名稱包含「加魯魯獸」/「奧米加獸」的此數碼寶貝在對戰中即將消滅時，將我方廢卡區中2張數碼蛋卡以外的卡片放回卡組下面，即不會消滅。",
                "【双方的回合】[每回合1次]当名称中包含“加鲁鲁兽”/“奥米加兽”的此数码宝贝在战斗中将要被消灭时，可将我方废弃区中除数码蛋卡牌以外的2张卡牌放回到卡组最下方，并使此数码宝贝不会被消灭。",
            ),
        },
    ],
    effects: &[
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
        Effect::staged(
            When::WouldBeDeleted,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_BATTLE_DEATH_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 named "Garurumon" — the [Garurumon] cost-0 source, and a [Garurumon]-name digivolution
    // card (so the memory-gain clause fires).
    static GARURU3: CardDef = CardDef {
        number: "T-GARU3",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // A FALSE POSITIVE under every wrong reading of the gate at once: its name CONTAINS both
    // "Garurumon" and "X Antibody" AND it carries the [X-Antibody] TRAIT — but it is named neither
    // [Garurumon] nor [X Antibody], so §2-3-1-2 (Q1827 on BT9-028, this idiom's twin) excludes it.
    static GARURU_X3: CardDef = CardDef {
        number: "T-GARUX3",
        name: "ガルルモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // The [X Antibody] Option (BT9-109): NAMED exactly "X Antibody", with no [X-Antibody] trait.
    static X_ANTIBODY: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A plain Lv.3 (non-Garurumon, non-X-Antibody) source via the regular cost-3 line.
    static PLAIN3: CardDef = CardDef {
        number: "T-PL3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Inherited-prevent fixtures.
    static GARURU_TOP: CardDef = CardDef {
        number: "T-GTOP",
        name: "ワーガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ガルルモン") && r.cost == 0)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    // [When Digivolving] from a [Garurumon] Lv.3: ＜Draw 2＞ + trash 2, and +1 memory (a [Garurumon]
    // digivolution card is present). Revert-proof for the memory clause: a plain source gains nothing.
    #[test]
    fn digivolving_from_garurumon_draws_trashes_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &GARURU3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-GARU3"], false)); // the [Garurumon] source
        g.players[0].hand = vec!["EX5-018".into()];
        g.players[0].deck = vec!["T-FILL".into(); 6];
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
                // The [Garurumon] source satisfies two lines (cost 0 / cost 3) → pick the cost-0 line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // cost-0 digivolve (memory unchanged) + the [Garurumon]-digivolution clause → +1 memory.
        assert_eq!(
            crate::memory_from(c, 0),
            6,
            "gained 1 memory (Garurumon in digivolution cards)"
        );
        assert_eq!(c.players[0].trash.len(), 2, "trashed exactly 2 hand cards");
    }

    // [When Digivolving] from a PLAIN source (via the cost-3 line): draw 2 / trash 2 but NO memory
    // gain (no [Garurumon]/[X Antibody] digivolution card).
    #[test]
    fn digivolving_from_plain_source_no_memory_gain() {
        let reg = Registry::new(vec![&CARD, &PLAIN3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-PL3"], false)); // plain Blue Lv.3 → cost-3 line
        g.players[0].hand = vec!["EX5-018".into()];
        g.players[0].deck = vec!["T-FILL".into(); 6];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // memory: 5 − 3 (cost-3 digivolve) = 2; no +1 (no matching digivolution card).
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "no memory gain from a plain source"
        );
        assert_eq!(c.players[0].trash.len(), 2, "still trashed 2 hand cards");
    }

    /// Digivolves this card onto a stack of `under` via the cost-3 blue Lv.3 line (memory 5 → 2) and
    /// returns the post-run memory, so +1 means the "[Garurumon]/[X Antibody] in dvc" clause fired.
    fn memory_after_digivolve(under: &[&str], extra: Vec<&'static CardDef>) -> i32 {
        let mut defs: Vec<&'static CardDef> = vec![&CARD, &FILL];
        defs.extend(extra);
        let reg = Registry::new(defs);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, under, false));
        g.players[0].hand = vec!["EX5-018".into()];
        g.players[0].deck = vec!["T-FILL".into(); 6];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        crate::memory_from(e.committed(), 0)
    }

    // §2-3-1-2 / Q1827: a digivolution card whose name merely CONTAINS the bracket text (and which
    // carries the [X-Antibody] trait) is NOT a match; a card NAMED exactly "X Antibody" is.
    #[test]
    fn memory_gain_needs_an_exactly_named_digivolution_card() {
        assert_eq!(
            memory_after_digivolve(&["T-GARUX3"], vec![&GARURU_X3]),
            2,
            "\"Garurumon (X Antibody)\" / the [X-Antibody] trait is neither a card NAMED \
             [Garurumon] nor one NAMED [X Antibody] — no memory gain"
        );
        assert_eq!(
            memory_after_digivolve(&["T-XAB", "T-GARUX3"], vec![&GARURU_X3, &X_ANTIBODY]),
            3,
            "a card NAMED exactly \"X Antibody\" satisfies the bracket → +1 memory"
        );
    }

    // Inherited [All Turns][OPT]: a [Garurumon]-named carrier prevents a battle deletion by returning
    // 2 non-Digi-Egg trash cards to the deck bottom.
    #[test]
    fn inherited_prevents_battle_deletion() {
        let reg = Registry::new(vec![&CARD, &GARURU_TOP, &BIG, &FILL, &EGG]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks p0's WereGarurumon
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX5-018", "T-GTOP"], true)); // Garurumon(X) under a Garurumon-named top
        g.players[0].trash = vec!["T-FILL".into(), "T-FILL".into(), "T-EGG".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-BIG"], false)); // 15000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::OrderCards { selected, .. } => {
                    e.answer_choice(Answer::Indices(selected))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options.len(),
                        2,
                        "only the 2 non-Digi-Egg trash cards are candidates"
                    );
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle, "the prevention and attack must finish");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "WereGarurumon survived (prevent paid)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-EGG"),
            "the Digi-Egg stayed in the trash"
        );
    }

    // Empty Draw/Trash steps do not suppress the independent conditional memory gain.
    #[test]
    fn empty_draw_and_trash_still_read_the_named_source() {
        let reg = Registry::new(vec![&CARD, &GARURU3]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-GARU3"], false));
        g.players[0].hand = vec!["EX5-018".into()];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::Digivolve {
            player: 0,
            target: 1,
            hand_idx: 0,
        });
        if result == StepResult::AwaitDecision {
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseMode { .. }
            ));
            result = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(e.committed().memory, 6);
        assert!(e.committed().players[0].hand.is_empty());
        assert!(e.committed().players[0].trash.is_empty());
    }
}
