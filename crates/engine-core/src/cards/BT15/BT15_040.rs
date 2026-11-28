//! BT15-040 Monzaemon (X Antibody)（もんざえモンX抗体） — Digimon / Yellow / Lv.5 / DP 8000 / play 8 /
//!   digivolve Yellow·Black Lv.4 cost 3 / Ultimate / Vaccine / [Puppet]/[X Antibody].
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.5 w/[Monzaemon] in name w/o [X Antibody] trait: Cost 0
//! [Effect]
//!   [When Digivolving] If a card with [Monzaemon] in its name or [X Antibody] is in this Digimon's
//!     digivolution cards, you may play 1 [Numemon] or level 3 Digimon card from your hand without
//!     paying the cost.
//!   [All Turns] [Once Per Turn] When one of your other Digimon is played, 1 of your opponent's
//!     Digimon gets -2000 DP for each of your Digimon until the end of their turn.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2524 — the `[All Turns]` effect targets EXACTLY 1 opponent Digimon (it gives that one target
//!   -2000 × your Digimon count; it does NOT spread the per-Digimon amount across multiple targets).
//!
//! - effect[0] `[When Digivolving]` GATED on "a card with [Monzaemon] in its name or [X Antibody] is
//!   in this Digimon's digivolution cards": a §2-3-1-3 name-CONTAINS read for [Monzaemon] (the card
//!   says "in its name") OR a §2-3-1-2 exact NAME match for [X Antibody] (Q1827/Q1834: the
//!   [X Antibody] TRAIT does NOT count), scanned over the DIGIVOLUTION CARDS only — §4-3-2, strictly
//!   below the active top, so this card's own [Monzaemon]-containing name and [X-Antibody] trait
//!   never satisfy its own gate. If met, optionally play 1 [Numemon] or level-3 Digimon from hand for
//!   free (labeled gate → pick).

use crate::card_query::catalog::bt15_040 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_040::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt15_040::PLAY_GATE;

/// "a [Numemon] or level 3 Digimon card" (the card NAMED [Numemon], §2-3-1-2, alias-aware, OR a Lv.3 Digimon).
fn numemon_or_lv3(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_NUMEMON.matches(&d) || d.printed_level().equal_to(3))
}

/// Whether `iid`'s DIGIVOLUTION CARDS (strictly below the active top, §4-3-2) contain a card with
/// [Monzaemon] in its name (§2-3-1-3 "in its name" — a substring read, as printed) or a card NAMED
/// [X Antibody] (§2-3-1-2 bare bracket — Q1827/Q1834: "having a card with [X Antibody] in its traits
/// doesn't count", so the [X-Antibody] TRAIT is NOT a match).
///
/// The scan excludes the top card: this card is itself named "Monzaemon (X Antibody)" and carries the
/// [X-Antibody] trait, so scanning the whole stack would make its own gate unconditionally true.
fn monzaemon_or_x_under(ctx: &Ctx, iid: Iid) -> bool {
    // The [Monzaemon] half stays a substring read (printed 名称に「もんざえモン」を含む), so only
    // the bare [X Antibody] half goes through the shared exact-name helper.
    if name_in_under_cards(
        ctx,
        iid.clone(),
        &crate::card_query::catalog::bt15_040::NAME_EXACT_1,
    ) {
        return true;
    }
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| query::NAME_CONTAINS_MONZAEMON.matches(&d))
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !monzaemon_or_x_under(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], numemon_or_lv3, &PLAY_GATE)
}

/// Count of the controller's own battle-area Digimon (the per-Digimon multiplier).
fn your_digimon_count(ctx: &Ctx) -> i32 {
    ctx.all_digimons(Filter::your_digimon()).len() as i32
}

fn all_turns_other_played(ctx: &Ctx) -> RunResult {
    if !ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "one of YOUR other Digimon"
        }
        // "OTHER" — not this Digimon itself.
        if Some(iid) == ctx.self_iid.clone().as_ref() {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    let n = your_digimon_count(ctx);
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    // Q2524: exactly 1 opponent target, -2000 × your-Digimon-count.
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -2000 * n,
        duration: common::until_their_turn_end(ctx),
    }]))
}

/// N10 pred: "Lv.5 … w/o [X Antibody] trait" — the level + NEGATIVE-trait half of the special line
/// (the name half rides `from_name_contains`). Canonical trait spelling is HYPHENATED "X-Antibody".
fn lv5_without_x_antibody(d: &LiveCard<'_>) -> bool {
    d.is_level(5) && !crate::card_query::catalog::bt15_040::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "BT15-040",
    name: "もんざえモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // Yellow·Black Lv.4 cost 3 — a two-colour OR rendered as two single-colour lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: Some("もんざえモン"),
        from_pred: Some(lv5_without_x_antibody),
        cost: 0,
        condition: |_| true,
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::X_ANTIBODY],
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
                "[When Digivolving] If a card with [Monzaemon] in its name or [X Antibody] is in this Digimon's digivolution cards, you may play 1 [Numemon] or level 3 Digimon card from your hand without paying the cost.",
                "【進化時】このデジモンの進化元に名称に「もんざえモン」を含むカードか「X抗体」があるなら、自分の手札から、「ヌメモン」かLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】若此數碼寶貝的進化元中有名稱包含「熊仔獸」的卡片或「X抗體」，從我方手牌中，1張「鼻涕獸」或Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】若此数码宝贝的进化源中存在名称中包含“熊仔兽”的卡牌或“X抗体”，则可以从我方的手牌中，不支付费用登场1张“鼻涕兽”或Lv.3的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When one of your other Digimon is played, 1 of your opponent's Digimon gets -2000 DP for each of your Digimon until the end of their turn.",
                "【お互いのターン】［ターンに1回］他の自分のデジモンが登場したとき、相手のターン終了まで、相手のデジモン1体を自分のデジモン1体ごとに、DP-2000。",
                "【雙方回合】［每回合1次］我方其他數碼寶貝登場時，在對方回合結束前，我方每有1隻數碼寶貝，對方1隻數碼寶貝的DP值-2000。",
                "【双方的回合】[每回合1次]当我方的其它数码宝贝登场时，直到对方的回合结束为止，我方的场上每存在1只数码宝贝，对方1只数码宝贝的DP-2000。",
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
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| all_turns_other_played(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NUMEMON: CardDef = CardDef {
        number: "T-NUM",
        name: "ヌメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static Y4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A Lv.5 with [Monzaemon] in its name and no [X Antibody] trait — the special digivolve source.
    static MONZ5: CardDef = CardDef {
        number: "T-MZ5",
        name: "ワルもんざえモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // BT9-109's shape: an Option NAMED [X Antibody] with no [X-Antibody] trait (Q1827).
    static XAB_OPTION: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // The inverse fixture: the [X-Antibody] TRAIT under a name matching NEITHER bracket.
    static XTRAIT4: CardDef = CardDef {
        number: "T-XT4",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines_and_traits() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        let c = &CARD.conditional_digivolve_from[0];
        assert_eq!((c.from_name_contains, c.cost), (Some("もんざえモン"), 0));
        assert!(
            c.from_pred.is_some(),
            "the X-Antibody exclusion rides from_pred"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "canonical hyphen trait"
        );
        // The printed face carries no 〈ルール〉名称:「Monzaemon」としても扱う line, so the
        // "(X Antibody)" suffix does NOT make this card also named [Monzaemon] — §2-3-1-4 covers
        // only ACE. The two reads stay split, which is exactly why this card's own special
        // digivolution line has to exclude the X-Antibody form by TRAIT: a name-CONTAINS
        // read still catches it.
        assert!(!crate::test_name_is(&CARD, "もんざえモン"));
        assert!(crate::test_name_contains(&CARD, "もんざえモン"));
    }

    // [When Digivolving] over a [Monzaemon]-in-name digivolution card: may play a Lv.3 Digimon free.
    #[test]
    fn when_digivolving_over_monzaemon_plays_lv3_free() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &MONZ5, &Y4, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-MZ5"])); // [Monzaemon] in name → the gate's first half
        g.players[0].hand = vec!["BT15-040".into(), "T-NUM".into()];
        g.players[0].deck = vec!["T-NUM".into(); 2]; // §8-1-3 draw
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NUM")),
            "a [Numemon] was played free via [When Digivolving]"
        );
    }

    // §2-3-1-2 / Q1827: a card NAMED [X Antibody] among the digivolution cards satisfies the bracket.
    #[test]
    fn when_digivolving_over_named_x_antibody_plays_lv3_free() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &XAB_OPTION, &Y4, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        // bottom→top: the [X Antibody] Option, then a plain Yellow Lv.4 as the active top.
        g.players[0].battle.push(inst(1, &["T-XAB", "T-Y4"]));
        g.players[0].hand = vec!["BT15-040".into(), "T-NUM".into()];
        g.players[0].deck = vec!["T-NUM".into(); 2];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NUM")),
            "a card NAMED [X Antibody] under the top → the free play ran"
        );
    }

    // Q1827/Q1834: an under-card with only the [X-Antibody] TRAIT does NOT satisfy "[X Antibody] is
    // in this Digimon's digivolution cards" — and neither does this card's own top (§4-3-2: the top
    // is not one of its own digivolution cards), so the gate stays shut.
    #[test]
    fn when_digivolving_over_x_antibody_trait_only_source_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &XTRAIT4, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-XT4"])); // [X-Antibody] TRAIT, name "Traitmon"
        g.players[0].hand = vec!["BT15-040".into(), "T-NUM".into()];
        g.players[0].deck = vec!["T-NUM".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_play_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&PLAY_GATE) {
                saw_play_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The digivolve itself went through — only the gated free play is missing.
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT15-040"),
            "the digivolve happened"
        );
        assert!(!saw_play_gate, "the free-play gate was never offered");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-NUM"),
            "the [Numemon] stayed in hand"
        );
    }

    // [All Turns][OPT]: when another of your Digimon is played, 1 opponent gets -2000 × your-Digimon.
    #[test]
    fn all_turns_other_played_debuffs_by_count() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &Y4, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        // Monzaemon (X) in play + 1 other Digimon already → after the play there are 3 of yours.
        g.players[0].battle.push(inst(1, &["BT15-040"]));
        g.players[0].battle.push(inst(2, &["T-Y4"]));
        g.players[0].hand = vec!["T-NUM".into()]; // play this (a 3rd Digimon)
        g.players[1].battle.push(inst(9, &["T-OPPD"])); // 11000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&9) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // 3 of your Digimon (Monzaemon, Yellow4mon, the just-played Numemon) → -6000.
        assert_eq!(crate::effective_dp(c, &reg, 9), 5000, "11000 - 2000×3");
    }

    // [All Turns]: this Digimon's OWN play does NOT trigger it ("one of your OTHER Digimon").
    #[test]
    fn own_play_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &Y4, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        // Play Monzaemon (X) directly from hand (cost is high, but memory covers it).
        g.players[0].hand = vec!["BT15-040".into()];
        g.players[1].battle.push(inst(9, &["T-OPPD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            11000,
            "own play doesn't trigger the [All Turns]"
        );
    }
    /// The special line prints "w/o [X Antibody] trait", and the FIRST card that clause
    /// excludes is this one — same level, a [Monzaemon] name, and it carries [X-Antibody] itself. It had been
    /// written as `DigivolveReq { name, level }` on the claim that no printed source would ever
    /// fall in the gap; a second copy of this very card always did.
    ///
    /// Both fixtures are off-colour/off-level for the printed line, so only the special line can
    /// accept them.
    #[test]
    fn its_own_x_antibody_form_cannot_use_the_no_x_antibody_line() {
        static PLAIN: CardDef = CardDef {
            number: "T-P394",
            name: "ワルもんざえモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            traits: &[crate::TypeTrait::PUPPET],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT15-040"])); // a second copy of THIS card
        g.players[0].battle.push(inst(2, &["T-P394"])); // the same shape without [X-Antibody]
        g.players[0].hand = vec!["BT15-040".into()];
        g.players[0].deck = vec!["T-P394".into(), "T-P394".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "the source WITHOUT the [X-Antibody] trait satisfies the special line"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "this card's own [X Antibody] form is exactly what \"w/o [X Antibody] trait\" excludes"
        );
    }
}
