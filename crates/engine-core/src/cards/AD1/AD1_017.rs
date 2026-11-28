//! AD1-017 Dynasmon（デュナスモン） — Digimon / Yellow·Red / Lv.6 / DP 11000 / play 11 / Mega / Data /
//!   [Holy Warrior]/[Royal Knight].
//! Digivolve: Yellow/Red Lv.5: Cost 3 (§4-24 dual-colour = two single-colour OR lines).
//! [Effect]
//!   When this card would be played, if you have 4 or more cards with [Lucemon] or [Witchelny]
//!     in their texts in your trash, reduce the play cost by 5.
//!   [On Play] [When Digivolving] By trashing your top or bottom security card, all of your
//!     opponent's Digimon get -6000 DP for the turn.
//!   [All Turns] [Once Per Turn] When your security stack is removed from, you may delete 1 of
//!     your opponent's lowest DP Digimon.
//! [Inherited] (none)
//! [Security] Give 1 of your opponent's Digimon ＜Security A. -1＞ for the turn. Then, 1 of their
//!   Digimon gets -3000 DP until your turn ends.
//! Q&A:
//!   Q6084: the [All Turns] effect triggered by this card's security trash resolves after the
//!     -6000 DP part of its [On Play]/[When Digivolving] effect.
//!   Q6085/Q6086: [Security]-first ordering; the security check precedes the security battle.
//!   Q6087: "in its text" includes name, traits and effect text.
//!
//! - `[Security]`: mandatory — give 1 opponent Digimon ＜Security A. -1＞ for the turn
//!   (`Kw::SecurityAttack(-1)`, `ThisTurn`), then 1 opponent Digimon gets -3000 DP "until YOUR
//!   turn ends" (opponent's turn → `UntilEndOfYourNextTurn`, resolved against the security owner;
//!   own turn → `ThisTurn` — the BT23-035 turn-conditional).
//!
//! References: Q5293, §13, §15-7.
//!
//! References: §13-1-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_017::COST_GATE;
use crate::decision::prompt::catalog::ad1_017::DELETE_GATE;
use crate::decision::prompt::catalog::ad1_017::DELETE_PICK;
use crate::decision::prompt::catalog::ad1_017::DP_PICK;
use crate::decision::prompt::catalog::ad1_017::END_PICK;
use crate::decision::prompt::catalog::ad1_017::MODE_BOTTOM;
use crate::decision::prompt::catalog::ad1_017::MODE_TOP;
use crate::decision::prompt::catalog::ad1_017::SECA_PICK;

fn lucemon_or_witchelny(def: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ad1_017::TEXT_LUCEMON.matches(&def)
        || crate::card_query::catalog::ad1_017::TEXT_WITCHELNY.matches(&def)
}

/// "When this card would be played" §7-1-3: -5 while YOUR trash holds ≥4 cards with [Lucemon] or
/// [Witchelny] in their texts.
fn trash_play_discount(ctx: &PersistentCtx) -> i32 {
    let qualifying = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .filter(|c| ctx.registry.get(c).is_some_and(lucemon_or_witchelny))
        .count();
    if qualifying >= 4 { 5 } else { 0 }
}

/// `[On Play]/[When Digivolving]`: by trashing the own TOP or BOTTOM security card, ALL opponent
/// Digimon get -6000 DP for the turn — an opponent-side timed AURA (the BT23-035/Q5293 encoding
/// of the identical wording: an opponent Digimon played LATER this turn is also covered; at
/// ≤6000 printed DP it rule-deletes on entry).
static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashOwnSecurityEnd {
        may_decline: false,
        prompt: &END_PICK,
        top_label: &MODE_TOP,
        bottom_label: &MODE_BOTTOM,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::AddTimedAura {
            suspended: None,
            recipient: None,
            controller: p,
            dp: -6000,
            keyword: None,
            requires_keyword: None,
            attack_unsuspended_scope: None,
            restriction: None,
            max_digivolution_cards: None,
            min_level: None,
            max_level: None,
            required_trait: None,
            effect: None,
            side: AuraSide::Opponent,
            duration: Duration::ThisTurn,
            immunity: None,
        }]))
    }),
});

/// `[All Turns][OPT]`: when YOUR security stack is removed from (any §13-1-6 decrease — a check,
/// an effect trash, incl. this card's own on-play cost, Q6084), you may delete 1 of the
/// opponent's lowest DP Digimon.
fn when_own_security_removed(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "YOUR security stack"
    }
    // "you may" — offer only when a target exists, then gate before the mandatory delete.
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&DELETE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    // Ruling 57 invariant A (§2-5-3 / Q6480 / Q6267): a DP-LESS Digimon has no DP, so it neither
    // sets nor ties the extreme — `NoDP` is not `DP(0)`.
    delete_one_lowest_opponent(ctx, |ctx, i| ctx.dp(&i), &DELETE_PICK)
}

/// `[Security]`: give 1 opponent Digimon ＜Security A. -1＞ for the turn; then 1 of their Digimon
/// gets -3000 DP until YOUR turn ends (resolved against the security owner: on the opponent's
/// turn — the normal check timing — that survives through the owner's next turn).
fn security_effect(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    let mut ops = Vec::new();
    if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SECA_PICK)? {
        ops.push(Op::GrantKeyword {
            targets: vec![t],
            keyword: Kw::SecurityAttack(-1),
            duration: Duration::ThisTurn,
        });
    }
    let after = |ctx: &Ctx| {
        let mut ops = Vec::new();
        // "until your turn ends": on the owner's own turn = this turn's end; on the opponent's turn
        // it survives through the owner's next turn (resolved at apply time).
        let dur = if ctx.game.turn() == ctx.controller {
            Duration::ThisTurn
        } else {
            Duration::UntilEndOfYourNextTurn
        };
        if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? {
            ops.push(Op::ModifyDp {
                iid: t,
                delta: -3000,
                duration: dur,
            });
        }
        Ok(if ops.is_empty() {
            Outcome::Nothing
        } else {
            Outcome::Sequence(ops)
        })
    };
    if ops.is_empty() {
        after(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| after(ctx)))
    }
}

pub static CARD: CardDef = CardDef {
    number: "AD1-017",
    name: "デュナスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    play_cost_mods: &[PlayCostMod {
        reduction: trash_play_discount,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing your top or bottom security card, all of your opponent's Digimon get -6000 DP for the turn.",
                "【登場時】【進化時】自分のセキュリティを上か下から1枚破棄することで、ターン終了まで、相手のデジモン全てをDP-6000。",
                "【登場時】【進化時】從我方安全區上面或下面廢除1張卡片，在回合結束前，對方全數數碼寶貝的DP值-6000。",
                "【登场时】【进化时】可丢弃我方安防区最上方或最下方的1张卡牌，直到回合结束为止，对方所有数码宝贝的DP-6000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Give 1 of your opponent's Digimon ＜Security A. -1＞ for the turn. Then, 1 of their Digimon gets -3000 DP until your turn ends.",
                "【セキュリティ】ターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える。その後、自分のターン終了まで、相手のデジモン1体をDP-3000。",
                "【安全區】在回合結束前，造成對方1隻數碼寶貝《S攻擊-1》。之後，在我方回合結束前，對方1隻數碼寶貝的DP值-3000。",
                "【安防】直到回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果。此后，直到我方的回合结束为止，对方1只数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, you may delete 1 of your opponent's lowest DP Digimon.",
                "【お互いのターン】[ターンに1回]自分のセキュリティが減ったとき、最もDPの低い相手のデジモン1体を消滅できる。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，可以消滅對方1隻DP值最低的數碼寶貝。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，可以消灭对方1只DP最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_own_security_removed(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Lucemon]-named trash filler — `has_lucemon_in_text` via name-contains.
    static LUCE: CardDef = CardDef {
        number: "T-LUCE",
        name: "ルーチェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BOT: CardDef = CardDef {
        number: "T-BOT",
        name: "Botmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A 15000-DP attacker: survives the security battle even through the -3000.
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.digivolve.len(), 2, "dual-colour = two OR lines");
        assert!(
            CARD.digivolve
                .iter()
                .all(|r| r.level == Some(5) && r.cost == 3 && r.colors.len() == 1)
        );
        assert_eq!(CARD.play_cost, 11);
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Lucemon).matches(&CARD),
            "AD1-017 references [Lucemon]"
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Witchelny).matches(&CARD),
            "AD1-017 references [Witchelny]"
        );
    }

    // "would be played": 4 [Lucemon]/[Witchelny]-text trash cards → cost 11-5=6; 3 → full 11.
    #[test]
    fn play_cost_discount_needs_4_qualifying_trash() {
        for (trash_n, expect_left) in [(4usize, 4), (3usize, -1)] {
            let reg = Registry::new(vec![&CARD, &LUCE]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 10;
            g.next_iid = 40;
            g.players[0].hand = vec!["AD1-017".into()];
            g.players[0].trash = vec!["T-LUCE".into(); trash_n];
            // No security → the on-play by-cost is unpayable → no decisions at all.
            let mut e = Engine::new(g, &reg);
            let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(
                crate::memory_from(c, 0),
                expect_left,
                "{trash_n} qualifying trash cards: paid {} from 10",
                10 - expect_left
            );
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|t| t == "AD1-017")),
                "Dynasmon on the field"
            );
        }
    }

    // [On Play]: pay the cost from the BOTTOM → all opponent Digimon -6000 for the turn; the own
    // security removal then fires the [All Turns][OPT] box (Q6084 order) → delete the lowest-DP.
    #[test]
    fn on_play_bottom_trash_debuffs_all_then_opt_deletes_lowest() {
        let reg = Registry::new(vec![&CARD, &LUCE, &OPP, &WEAK, &BOT, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["AD1-017".into()];
        g.players[0].trash = vec!["T-LUCE".into(); 4]; // Printed discount keeps the paid play on this turn.
        g.players[0].security = vec!["T-BOT".into(), "T-TOP".into()]; // index 0 = bottom
        g.players[1].battle.push(inst(20, &["T-OPP"])); // 9000
        g.players[1].battle.push(inst(21, &["T-WEAK"])); // 7000 — the unique lowest
        let mut e = Engine::new(g, &reg);
        let action = Action::PlayFromHand { player: 0, idx: 0 };
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut r = e.act(action);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // Bottom
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security,
            vec!["T-TOP".to_string()],
            "the BOTTOM card was trashed, the top stayed"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-BOT"),
            "the bottom security card went to the trash"
        );
        assert_eq!(crate::effective_dp(c, &reg, 20), 3000, "9000 - 6000");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "the [All Turns] box (fired by the own cost trash, Q6084) deleted the lowest-DP"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the higher-DP Digimon survived"
        );
    }

    // [When Digivolving]: digivolving via the base Yellow line also fires the shared handler
    // (box #1, not [On Play]'s #0).
    #[test]
    fn when_digivolving_bottom_trash_debuffs_all() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5AD17",
            name: "T-SRC5AD17",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP, &WEAK, &BOT, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5AD17"]));
        g.players[0].hand = vec!["AD1-017".into()];
        g.players[0].security = vec!["T-BOT".into(), "T-TOP".into()]; // index 0 = bottom
        g.players[1].battle.push(inst(20, &["T-OPP"])); // 9000
        g.players[1].battle.push(inst(21, &["T-WEAK"])); // 7000 — the unique lowest (Q6084 target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // Bottom
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security,
            vec!["T-TOP".to_string()],
            "the BOTTOM card was trashed, the top stayed"
        );
        assert_eq!(crate::effective_dp(c, &reg, 20), 3000, "9000 - 6000");
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("AD1-017"));
    }

    // Declining the by-cost: nothing happens (no trash, no debuff, no chained delete).
    #[test]
    fn on_play_decline_does_nothing() {
        let reg = Registry::new(vec![&CARD, &LUCE, &OPP, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["AD1-017".into()];
        g.players[0].trash = vec!["T-LUCE".into(); 4]; // Printed discount keeps the paid play on this turn.
        g.players[0].security = vec!["T-TOP".into(); 2];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let action = Action::PlayFromHand { player: 0, idx: 0 };
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut r = e.act(action);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|c| c == "AD1-017"))
        );
        assert_eq!(crate::effective_dp(c, &reg, 20), 9000, "no debuff");
        assert_eq!(c.players[0].security.len(), 2, "no trash");
        assert!(c.players[1].battle.iter().any(|i| i.iid == 20), "no delete");
    }

    // [Security] from a real opponent attack: the attacker gets ＜Security A. -1＞ for the turn +
    // -3000 DP until the owner's turn ends (an opponent-turn grant → the owner's NEXT turn-end),
    // then battles the 11000-DP security Digimon at 12000 and survives.
    #[test]
    fn security_effect_grants_seca_minus_one_and_minus_3000() {
        let reg = Registry::new(vec![&CARD, &ATK]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — the normal [Security] timing
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // p1 holds the memory
        g.next_iid = 40;
        g.players[0].security = vec!["AD1-017".into()];
        g.players[1].battle.push(inst(20, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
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
            c.players[0].security.is_empty(),
            "the check consumed AD1-017"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "AD1-017"),
            "the security Digimon lost the 12000-vs-11000 battle and was trashed"
        );
        let atk = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("the attacker survived at 15000-3000=12000");
        assert_eq!(crate::effective_dp(c, &reg, 20), 12000, "-3000 applied");
        assert!(
            atk.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Keyword(Kw::SecurityAttack(-1)))),
            "＜Security A. -1＞ granted"
        );
        assert!(
            atk.buffs().iter().any(|b| matches!(
                (&b.kind, &b.duration),
                (
                    BuffKind::Dp(-3000),
                    crate::DurationData::UntilEndOfTurnCount(_)
                )
            )),
            "the -3000 lasts until the OWNER's turn ends (resolved to a concrete turn-count)"
        );
    }
}
