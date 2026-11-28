//! BT15-051 Lillymon (X Antibody)（リリモンX抗体） — Digimon / Green / Lv.5 / DP 7000 / play 7 / digivolve Green 3
//!   from Lv.4 / Ultimate / Data
//! Traits: Fairy / X-Antibody
//! [Special Digivolution Condition] [Digivolve] [Lillymon]: Cost 0
//! [Effect]
//!   [When Digivolving] If there's a suspended Digimon, gain 1 memory. If [Lillymon] or [X Antibody]
//!     is in this Digimon's digivolution cards, ＜Draw 1＞ for each of your opponent's suspended
//!     Digimon.
//! [Inherited Effect]
//!   [Your Turn] This Digimon gets +1000 DP for each of your opponent's suspended Digimon.
//! [Security] (none)
//!
//! Q&A references: Q1827, Q1834.

use crate::cards::prelude::*;

/// Whether a digivolution UNDER-card of `me` is NAMED [Lillymon] or NAMED [X Antibody]. Both
/// brackets are §2-3-1-2 exact name references: Q1827/Q1834 answer this exact idiom with "having a
/// card with [X Antibody] in its traits doesn't count", so the [X-Antibody] TRAIT is NOT a match —
/// while BT9-109, the Option literally named [X Antibody] (which carries no such trait), is.
fn x_antibody_or_lillymon_under(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::bt15_051::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::bt15_051::NAME_EXACT_2)
}

/// The count of OPPONENT suspended field Digimon (a Tamer is not a Digimon).
fn opponent_suspended_count(ctx: &Ctx) -> usize {
    ctx.all_digimons(Filter::opponent_digimon().suspended(true))
        .len()
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    if !ctx
        .all_digimons(Filter::any_digimon().suspended(true))
        .is_empty()
    {
        return Ok(Outcome::then_sequence(
            vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }],
            |ctx, _| draw_with_named_source(ctx),
        ));
    }
    draw_with_named_source(ctx)
}

fn draw_with_named_source(ctx: &Ctx) -> RunResult {
    if !ctx
        .self_iid
        .clone()
        .clone()
        .is_some_and(|iid| x_antibody_or_lillymon_under(ctx, iid))
    {
        return Ok(Outcome::Nothing);
    }
    let n = opponent_suspended_count(ctx).min(u8::MAX as usize) as u8;
    Ok(if n == 0 {
        Outcome::Nothing
    } else {
        Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n,
        }])
    })
}
pub static CARD: CardDef = CardDef {
    number: "BT15-051",
    name: "リリモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("リリモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FAIRY, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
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
            "[When Digivolving] If there's a suspended Digimon, gain 1 memory. If [Lillymon] or [X Antibody] is in this Digimon's digivolution cards, ＜Draw 1＞ for each of your opponent's suspended Digimon.",
            "【進化時】レスト状態のデジモンがいるなら、メモリー+1。このデジモンの進化元に「リリモン」/「X抗体」があるなら、レスト状態の相手のデジモン1体ごとに≪1ドロー≫。",
            "【進化時】若場上存在休息狀態的數碼寶貝，記憶體+1。若此數碼寶貝的進化元中有「花仙獸」/「X抗體」，對方每有1隻休息狀態的數碼寶貝，《1抽》。",
            "【进化时】若场上存在处于休息状态的数码宝贝，则内存值+1。若此数码宝贝的进化源中存在“花仙兽”/“X抗体”，则对方场上每存在1只处于休息状态的数码宝贝，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_battle(Side::Opponent, |inst| {
                    inst.suspended()
                        && top_card_def(pctx.game, pctx.registry, inst.iid())
                            .is_some_and(|d| d.is_digimon())
                })
                .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LILLYMON: CardDef = CardDef {
        number: "T-LILY",
        name: "リリモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plain4",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // BT9-109's shape: an Option NAMED [X Antibody] with no [X-Antibody] trait — what the bracket
    // actually matches (Q1827).
    static XAB_OPTION: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // The inverse fixture: the [X-Antibody] TRAIT under a name matching NEITHER bracket.
    static XTRAIT4: CardDef = CardDef {
        number: "T-XT4",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving] over [Lillymon] with 2 suspended foes: +1 memory AND ＜Draw 2＞.
    #[test]
    fn digivolving_over_lillymon_gains_memory_and_draws_per_suspended() {
        for initial_memory in [4, 10] {
            let reg = Registry::new(vec![&CARD, &LILLYMON, &FOE]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = initial_memory;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["T-LILY"], false)); // a [Lillymon] source
            g.players[0].hand = vec!["BT15-051".into()];
            g.players[0].deck = vec!["T-FOE".into(), "T-FOE".into(), "T-FOE".into()]; // draw source + §8-1-3
            g.players[1].battle.push(inst(10, &["T-FOE"], true)); // suspended foe
            g.players[1].battle.push(inst(11, &["T-FOE"], true)); // suspended foe
            let deck_before = g.players[0].deck.len();
            let mut e = Engine::new(g, &reg);
            // The [Lillymon] source matches BOTH digivolve lines (printed Green cost 3 + special cost 0),
            // so the digivolve asks which cost line to use — choose the cost-0 special line.
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 10 {
                guard += 1;
                r = e.answer_choice(Answer::Number(0)); // cost-0 line
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(
                c.memory,
                (initial_memory + 1).min(10),
                "+1 memory (a suspended Digimon exists), cost-0 digivolve"
            );
            // §8-1-3 digivolve draws 1, then Draw 2 from the X effect = 3 total off the deck.
            assert_eq!(
                c.players[0].deck.len(),
                deck_before - 3,
                "digivolve draw + Draw 2 per opp suspended"
            );
        }
    }

    // [When Digivolving] over a NON-Lillymon, non-X source with a suspended Digimon present: +1
    // memory only (no draw — condition unmet).
    #[test]
    fn digivolving_over_plain_source_only_gains_memory() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P4"], false));
        g.players[0].hand = vec!["BT15-051".into()];
        g.players[0].deck = vec!["T-FOE".into(), "T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // suspended foe
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The plain source matches only the printed Green Lv.4 cost-3 line: 4 − 3 + 1 = 2.
        assert_eq!(c.memory, 2, "+1 memory after the cost-3 digivolve");
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "only the §8-1-3 digivolve draw (no X draw)"
        );
    }

    // §2-3-1-2 / Q1827: a card NAMED [X Antibody] among the digivolution cards satisfies the bracket.
    #[test]
    fn digivolving_over_named_x_antibody_draws() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &XAB_OPTION, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 30;
        // bottom→top: the [X Antibody] Option, then a plain Lv.4 as the active top.
        g.players[0].battle.push(inst(1, &["T-XAB", "T-P4"], false));
        g.players[0].hand = vec!["BT15-051".into()];
        g.players[0].deck = vec!["T-FOE".into(), "T-FOE".into(), "T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        g.players[1].battle.push(inst(11, &["T-FOE"], true));
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 3,
            "digivolve draw + Draw 2 (a card NAMED [X Antibody] is under the top)"
        );
    }

    // Q1827/Q1834: the [X-Antibody] TRAIT does NOT satisfy "[X Antibody] is in this Digimon's
    // digivolution cards" — the source carries the trait but is named neither bracket.
    #[test]
    fn digivolving_over_x_antibody_trait_only_source_does_not_draw() {
        let reg = Registry::new(vec![&CARD, &XTRAIT4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-XT4"], false)); // [X-Antibody] TRAIT, name "Traitmon"
        g.players[0].hand = vec!["BT15-051".into()];
        g.players[0].deck = vec!["T-FOE".into(), "T-FOE".into(), "T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        g.players[1].battle.push(inst(11, &["T-FOE"], true));
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The memory half proves the effect ran at all — otherwise "no draw" would be vacuous.
        assert_eq!(c.memory, 2, "+1 memory after the cost-3 digivolve");
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "only the §8-1-3 digivolve draw — the TRAIT is not the NAME [X Antibody]"
        );
    }

    // Inherited [Your Turn]: +1000 DP per opponent suspended Digimon.
    #[test]
    fn inherited_dp_per_opponent_suspended() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0]
            .battle
            .push(inst(1, &["BT15-051", "T-P4"], false)); // Lillymon X under a Lv.4
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        g.players[1].battle.push(inst(11, &["T-FOE"], true));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "5000 carrier + 2×1000"
        );
    }
}
