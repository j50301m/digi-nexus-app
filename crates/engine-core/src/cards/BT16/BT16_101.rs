//! BT16-101 Rapidmon (X Antibody)（ラピッドモンX抗体） — Digimon / Yellow·Green / Lv.6 / DP 11000 / play 11 / Mega /
//!   Vaccine / [Holy Warrior]/[X Antibody].
//! Digivolve: Yellow/Green Lv.5: Cost 3.
//! Special Digivolution Condition: [Digivolve] [Rapidmon]: Cost 4.
//! Effect: ＜Armor Purge＞
//!         [When Digivolving] Suspend all of your opponent's Digimon. Then, this Digimon may attack.
//!         [All Turns] While [Rapidmon] or [X Antibody] is in this Digimon's digivolution cards, all of
//!           your opponent's suspended Digimon get -4000 DP.
//!         [All Turns] [Once Per Turn] When an opponent's Digimon is deleted in battle or by having
//!           0 DP, gain 2 memory.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2698 — if this card is digivolved into by an effect DURING an attack, the `[When Digivolving]`
//!   "may attack" can NOT make a second attack ("an attack declaration can't be made during an
//!   attack"). Q5452 — a §17 0-DP rule check (the suspended-opp -4000 dropping a Digimon to 0) is
//!   processed BEFORE that Digimon's own `[When Attacking]` effect.
//!
//! Q&A references: Q1827, Q1834.

use crate::card_query::catalog::bt16_101 as query;
use crate::cards::prelude::*;

/// Whether `iid`'s digivolution cards (below the top) include a card NAMED [Rapidmon] (alias-aware)
/// or NAMED [X Antibody] (BT9-109). Both brackets are §2-3-1-2 exact name references — Q1827/Q1834
/// answer this exact idiom with "having a card with [X Antibody] in its traits doesn't count", so a
/// buried X-Antibody-TRAIT Digimon does NOT satisfy it.
///
/// Takes `game`/`registry` rather than a `Ctx` because the persistent read below runs from a
/// `PersistentCtx`, which is why this cannot use `common::name_in_under_cards` (a `Ctx` helper); the
/// scan is otherwise identical to it.
fn rapidmon_or_x_antibody_under<'g, B: BoardRead<'g>>(
    game: B,
    registry: impl RegistryRead<'g>,
    iid: impl std::borrow::Borrow<<B::Identities as IdentityFamily>::Instance>,
) -> bool {
    let registry = registry.read_registry();

    game.instance(iid).is_some_and(|inst| {
        inst.under_cards(registry)
            .any(|(_, d)| query::PRINTED_1.matches(&d) || query::PRINTED_2.matches(&d))
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Simultaneous::Suspend {
        targets: ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|iid| !is_suspended(ctx.game, iid))
            .collect(),
    }
    .into_ops();
    // "Then, this Digimon may attack." Q2698: no attack declaration during an attack — if Rapidmon was
    // digivolved into mid-attack, skip the "may attack".
    if ctx.game.current_attack().is_none() {
        ops.push(Op::EndOfTurnAttack {
            attacker: me,
            suspend: true,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// effect[1] persistent (W4): opponent's suspended Digimon get -4000 DP, but ONLY while THIS Digimon
/// (the source — `pctx.self_iid`) has [Rapidmon]/[X-Antibody] among its digivolution cards.
fn suspended_opp_minus_4000_condition(pctx: &PersistentCtx) -> bool {
    pctx.self_iid
        .clone()
        .as_ref()
        .is_some_and(|iid| rapidmon_or_x_antibody_under(pctx.game, pctx.registry, iid))
}

/// effect[2] `[All Turns][OPT]` `When::OnAnyDeletion`: an OPPONENT's Digimon deleted in battle or by
/// 0 DP → gain 2 memory.
fn on_opponent_deleted(ctx: &Ctx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        m.owner != ctx.controller
            && matches!(m.cause, Cause::Battle | Cause::DpZero)
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-101",
    name: "ラピッドモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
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
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Rapidmon]: Cost 4 (bare-bracket name line).
        DigivolveReq {
            cost: 4,
            name_exact: Some("ラピッドモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_WARRIOR, crate::TypeTrait::X_ANTIBODY],
    properties: &[Property::ArmorPurge],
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
                "[When Digivolving] Suspend all of your opponent’s Digimon. Then, this Digimon may attack.",
                "【進化時】相手のデジモン全てをレストさせる。その後、このデジモンでアタックできる。",
                "【進化時】使對方數碼寶貝全數休息。之後，可使用此數碼寶貝進行攻擊。",
                "【进化时】将对方所有的数码宝贝转换为休息状态。此后，可以用此数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When an opponent's Digimon is deleted in battle or by having 0 DP, gain 2 memory.",
                "【お互いのターン】[ターンに1回]相手のデジモンがバトルかDPが0になって消滅したとき、メモリー+2。",
                "【雙方回合】［每回合1次］對方的數碼寶貝在對戰後或DP值變成0後消滅時，記憶體+2。",
                "【双方的回合】[每回合1次]当对方的数码宝贝因战斗或DP变为0而被消灭时，内存值+2。",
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
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opponent_deleted(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|_, inst| inst.suspended()),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: suspended_opp_minus_4000_condition,
            grants: &[Modifier::Dp(-4000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static RAPID5: CardDef = CardDef {
        number: "T-RAP5",
        name: "ラピッドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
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
    static XTRAIT5: CardDef = CardDef {
        number: "T-XT5",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: suspend all opponent Digimon. (The "may attack" is declined.)
    #[test]
    fn when_digivolving_suspends_all_opp() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["BT16-101".into()];
        g.players[0].deck = vec!["T-FOE".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // EndOfTurnAttack mode pick: 0 = decline.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended)
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended)
        );
    }

    // [All Turns] W4 persistent: opponent SUSPENDED Digimon get -4000 DP, while [Rapidmon] is under.
    #[test]
    fn suspended_opp_minus_4000_while_rapidmon_under() {
        let reg = Registry::new(vec![&CARD, &RAPID5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        // Rapidmon X on top of [Rapidmon] (Lv.5) → has [Rapidmon] in digivolution cards.
        g.players[0]
            .battle
            .push(inst(1, &["T-RAP5", "BT16-101"], false));
        // A suspended opponent Digimon (5000 DP) → -4000 → 1000.
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        // An UNSUSPENDED opponent Digimon → no debuff.
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000 - 4000,
            "suspended opp -4000"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            5000,
            "unsuspended opp unaffected"
        );
    }

    // The W4 debuff is OFF without [Rapidmon]/[X-Antibody] in the digivolution cards.
    #[test]
    fn no_debuff_without_rapidmon_or_x_under() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        // Rapidmon X on top of a plain Lv.5 (no [Rapidmon] name, no [X-Antibody] trait).
        g.players[0]
            .battle
            .push(inst(1, &["T-SRC5", "BT16-101"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // suspended but no debuff
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000,
            "no [Rapidmon]/[X-Antibody] under → no debuff"
        );
    }

    // §2-3-1-2 / Q1827: the [X Antibody] Option (a NAME match, no trait) keeps the W4 debuff on.
    #[test]
    fn debuff_on_with_named_x_antibody_under() {
        let reg = Registry::new(vec![&CARD, &XAB_OPTION, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        // Rapidmon X over the [X Antibody] Option → the bracket's NAME is in the digivolution cards.
        g.players[0]
            .battle
            .push(inst(1, &["T-XAB", "BT16-101"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000 - 4000,
            "a card NAMED [X Antibody] under the top → debuff on"
        );
    }

    // Q1827/Q1834: a digivolution card carrying only the [X-Antibody] TRAIT does NOT satisfy the
    // bracket → the W4 debuff stays off.
    #[test]
    fn no_debuff_for_x_antibody_trait_only_under() {
        let reg = Registry::new(vec![&CARD, &XTRAIT5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        // Rapidmon X over a Lv.5 whose only claim is the [X-Antibody] TRAIT (name "Traitmon").
        g.players[0]
            .battle
            .push(inst(1, &["T-XT5", "BT16-101"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000,
            "the [X-Antibody] TRAIT is not the NAME [X Antibody] → no debuff"
        );
    }

    // [All Turns][OPT]: an opponent Digimon deleted in battle → gain 2 memory.
    #[test]
    fn gains_2_memory_on_opponent_battle_deletion() {
        let reg = Registry::new(vec![&CARD, &RAPID5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        // Rapidmon X (11000) attacks and deletes a 5000 opponent Digimon in battle.
        let mut me = inst(1, &["T-RAP5", "BT16-101"], false);
        me.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // suspended → a legal §11-2-7-1 target
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Digimon deleted in battle"
        );
        assert!(
            crate::memory_from(c, 0) >= before + 2,
            "gained 2 memory on the opponent's battle deletion"
        );
    }

    // X-Antibody trait + [Rapidmon] alias.
    #[test]
    fn trait_and_alias() {
        assert!(crate::test_base_traits(&CARD).any(|t| t == "X抗体"));
        // The printed face carries no 〈ルール〉名称:「Rapidmon」としても扱う line, so the
        // "(X Antibody)" suffix does NOT make this card also named [Rapidmon] — §2-3-1-4 covers
        // only ACE. The two reads stay split, which is exactly why this card's own special
        // digivolution line has to exclude the X-Antibody form by TRAIT: a name-CONTAINS
        // read still catches it.
        assert!(!crate::test_name_is(&CARD, "ラピッドモン"));
        assert!(crate::test_name_contains(&CARD, "ラピッドモン"));
    }
}
