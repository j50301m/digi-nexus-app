//! BT19-042 Dynasmon (X Antibody)（デュナスモンX抗体） — Digimon / Yellow·Red / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Holy Warrior]·[X-Antibody]·[Royal Knight].
//! Digivolve: Yellow Lv.5: Cost 4 / Red Lv.5: Cost 4 (the two single-colour OR lines of the printed
//!   "Yellow/Red" cost-area requirement, §4-24 — NEVER one `&[Yellow,Red]` AND line).
//! Special Digivolution Condition: [Digivolve] [Dynasmon]: Cost 1.
//! [Effect]
//!   ＜Raid＞ ＜Blocker＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] If [Dynasmon] or [X Antibody] is in this
//!     Digimon's digivolution cards, by trashing your top security card, trash your opponent's top
//!     security card, and this Digimon gets +6000 DP until the end of your opponent's turn.
//!   [End of Your Turn] If you have 2 or fewer security cards, ＜Recovery +1 ≪Deck≫＞.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - traits: the [X Antibody] type is the canonical HYPHENATED `"X-Antibody"` trait; the NAME keeps the
//!   space ("Dynasmon (X Antibody)").
//!
//! - effect[1] `[End of Your Turn]`: if you have ≤2 security cards, ＜Recovery +1 ≪Deck≫＞ (mandatory).
//!
//! References: Q1827, Q1829, Q1834, §15-14-1, §15-7, §16-23, §16-5, §2-3-1-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_042::COST_GATE;

/// "[Dynasmon] or [X Antibody] is in this Digimon's DIGIVOLUTION CARDS" — two BARE brackets, so
/// §2-3-1-2 exact-name on both halves (Q1827/Q1829/Q1834), scanned over the under-cards ONLY
/// (stack below the active top, §4-3-2). A hard-played Dynasmon X (no under-cards) gates OFF.
fn dynasmon_or_x_antibody_under(ctx: &Ctx, iid: Iid) -> bool {
    name_in_under_cards(
        ctx,
        iid.clone(),
        &crate::card_query::catalog::bt19_042::NAME_EXACT_1,
    ) || name_in_under_cards(
        ctx,
        iid,
        &crate::card_query::catalog::bt19_042::NAME_EXACT_2,
    )
}

/// `[When Digivolving][When Attacking][Once Per Turn]`: if gated, by trashing your top security card,
/// trash the opponent's top security card and this Digimon gets +6000 DP until your opponent's turn ends.
const DUAL_TRIGGER_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if !dynasmon_or_x_antibody_under(ctx, me) {
            return false; // "If [Dynasmon] or [X Antibody] is in digivolution cards"
        }
        let p = ctx.controller;

        let my_sec = ctx.game.security_len(p);
        if my_sec == 0 {
            return false; // can't pay / declined the optional "By" cost
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let p = ctx.controller;
            let opp = 1 - p;
            let dur = until_their_turn_end(ctx);

            Ok(Outcome::Sequence(vec![
                // trash the opponent's top security
                Op::TrashSecurityTop { player: opp, n: 1 },
                Op::ModifyDp {
                    iid: me,
                    delta: 6000,
                    duration: dur,
                },
            ]))
        }),
    }),
};

/// `[End of Your Turn]`: if you have ≤2 security cards, ＜Recovery +1 ≪Deck≫＞ (mandatory).
fn end_of_your_turn_recovery(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let p = ctx.controller;
    let sec_len = ctx.game.security_len(p);
    if sec_len > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: p,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-042",
    name: "デュナスモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        // [Special Digivolution Condition] [Digivolve] [Dynasmon]: Cost 1 (bare-bracket name line).
        DigivolveReq {
            name_exact: Some("デュナスモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    properties: &[Property::Raid, Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] If you have 2 or fewer security cards, ＜Recovery +1 ≪Deck≫＞.",
                "【自分のターン終了時】自分のセキュリティが2枚以下なら、≪リカバリー+1《デッキ》≫。",
                "【我方回合結束時】若我方安全區卡片在2張以下，《復活+1《卡組》》。",
                "【我方的回合结束时】若我方持有的安防卡牌不多于2张，则《恢复+1〈卡组〉》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] If [Dynasmon] or [X Antibody] is in this Digimon's digivolution cards, by trashing your top security card, trash your opponent's top security card, and this Digimon gets +6000 DP until the end of your opponent's turn.",
                "【進化時】【アタック時】[ターンに1回]このデジモンの進化元に「デュナスモン」/「X抗体」があるなら、自分のセキュリティを上から1枚破棄することで、相手のセキュリティを上から1枚破棄し、相手のターン終了まで、このデジモンをDP+6000。",
                "【進化時】【攻擊時】［每回合1次］若此數碼寶貝的進化元中有「杜納斯獸」/「X抗體」，從我方安全區最上面廢除1張卡片，並從對方安全區最上面廢除1張卡片，且在對方回合結束前，此數碼寶貝的DP值+6000。",
                "【进化时】【攻击时】[每回合1次]若此数码宝贝的进化源中存在“君主兽”/“X抗体”，则可丢弃我方安防区最上方的1张卡牌，并丢弃对方安防区最上方的1张卡牌，且直到对方的回合结束为止，此数码宝贝的DP+6000。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &DUAL_TRIGGER_STAGES,
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_your_turn_recovery(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DYNASMON: CardDef = CardDef {
        number: "T-DYN",
        name: "デュナスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[
            crate::TypeTrait::HOLY_WARRIOR,
            crate::TypeTrait::ROYAL_KNIGHT,
        ],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A FALSE POSITIVE under every wrong reading of the gate at once: its name CONTAINS both
    // "Dynasmon" and "X Antibody" AND it carries the [X-Antibody] TRAIT — but it is named neither
    // [Dynasmon] nor [X Antibody], so §2-3-1-2 (Q1827/Q1829/Q1834) excludes it.
    static DYNASMON_X: CardDef = CardDef {
        number: "T-DYNX",
        name: "デュナスモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::HOLY_WARRIOR, crate::TypeTrait::X_ANTIBODY],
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

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn icons_traits_and_dual_lines() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT19-042"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Raid),
            "printed ＜Raid＞"
        );
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "X抗体"),
            "hyphenated canonical trait"
        );
        assert_eq!(CARD.name, "デュナスモンX抗体", "the NAME keeps the space");
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "DUAL = single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("デュナスモン") && r.cost == 1)
        );
    }

    // [When Digivolving]: with [Dynasmon] in the digivolution cards, by trashing your top security →
    // trash the opponent's top security AND self +6000 DP.
    #[test]
    fn when_digivolving_trashes_both_security_and_buffs() {
        let reg = Registry::new(vec![&CARD, &DYNASMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 50;
        // p0 has [Dynasmon] on the field; digivolve Dynasmon X onto it (so [Dynasmon] becomes an
        // under-card → the gate passes).
        g.players[0].battle.push(inst(1, &["T-DYN"], false));
        g.players[0].hand = vec!["BT19-042".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // §8-1-3 draw
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "your top security was trashed (the cost)"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security was trashed (2 → 1)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            12000 + 6000,
            "Dynasmon X +6000 DP"
        );
    }

    // Gate OFF: a hard-played Dynasmon X (no [Dynasmon]/[X-Antibody] under-card) does nothing.
    #[test]
    fn gate_off_without_qualifying_under_card() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 12;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-042".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        // Hard play from hand (On Play does not fire the dual box; but even a digivolve onto a non-
        // qualifying source would gate off — here we just assert no security is touched on play).
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's security is untouched (gate off / On Play not a trigger)"
        );
    }

    // Digivolving onto a source whose name merely CONTAINS the brackets and which carries the
    // [X-Antibody] trait: §2-3-1-2 / Q1827 ⇒ neither bracket is satisfied, so nothing is trashed.
    #[test]
    fn lookalike_under_card_leaves_the_gate_shut() {
        let reg = Registry::new(vec![&CARD, &DYNASMON_X, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-DYNX"], false));
        g.players[0].hand = vec!["BT19-042".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            2,
            "the [X-Antibody] TRAIT / a containing name is not a card NAMED [Dynasmon] or \
             [X Antibody] — no security is trashed"
        );
        assert_eq!(c.players[0].security.len(), 1, "no cost was paid either");
    }

    // The other direction: a card NAMED exactly "X Antibody" among the digivolution cards DOES open
    // the gate (it has no [X-Antibody] trait, so only the exact-name half can find it).
    #[test]
    fn x_antibody_named_under_card_opens_the_gate() {
        let reg = Registry::new(vec![&CARD, &DYNASMON_X, &X_ANTIBODY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-XAB", "T-DYNX"], false));
        g.players[0].hand = vec!["BT19-042".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the [X Antibody]-NAMED digivolution card opened the gate"
        );
    }

    // [End of Your Turn]: with ≤2 security, ＜Recovery +1＞.
    #[test]
    fn end_of_your_turn_recovery_when_low_security() {
        let reg = Registry::new(vec![&CARD, &DYNASMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn-end window
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = -5; // memory on the opponent's side → AdvancePhase hands the turn over
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-DYN", "BT19-042"], false));
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())]; // 1 ≤ 2 → recovery
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            2,
            "＜Recovery +1＞ added a security card (1 → 2)"
        );
    }
}
