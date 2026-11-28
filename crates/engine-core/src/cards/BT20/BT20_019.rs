//! BT20-019 Jesmon (X Antibody)（ジエスモンX抗体） — Digimon / Red / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Holy Warrior]/[X Antibody]/[Royal Knight].
//! Digivolve: Red Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] [Jesmon]: Cost 1
//!         ＜Alliance＞
//!         [When Digivolving] If [Jesmon] or [X Antibody] is in this Digimon's digivolution cards, for
//!           the turn, 1 of your Digimon isn't affected by your opponent's effects. Then, 1 of your
//!           Digimon may attack.
//!         [Your Turn] All of your Digimon with [Sistermon] in their names or the [Royal Knight] trait
//!           gain ＜Piercing＞ and can also attack your opponent's unsuspended Digimon.
//! Inherited: [Your Turn] While this Digimon is [Jesmon GX], all of your Digimon gain ＜Piercing＞ and
//!            can also attack your opponent's unsuspended Digimon.
//! Security: (none)
//! Q&A: Q4302 — the immunity may be given to one Digimon and a DIFFERENT Digimon used for the "may
//!   attack". Q4303/Q4304/Q4305/Q4306/Q4307/Q4308 — "isn't affected by effects" semantics (it can
//!   still be CHOSEN/given an effect, but won't be affected by it; a triggered effect granted to an
//!   immune Digimon won't fire while immune). Q4717 — the part after "Then" (1 of your Digimon may
//!   attack) is processed EVEN IF the "if" condition fails (no [Jesmon]/[X Antibody] dv-card).
//!
//! Q&A references: Q1827, Q1829, Q1834.

use crate::card_query::catalog::bt20_019 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_019::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt20_019::IMMUNE_PICK;

/// "[Sistermon] in name OR [Royal Knight] in traits" — the board-grant recipient predicate.
fn sistermon_or_rk(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::PRINTED_1)
        || crate::card_query::catalog::bt20_019::TRAIT_EXACT_1.matches(&d)
}

/// "[Jesmon] or [X Antibody] is in this Digimon's DIGIVOLUTION cards": scan only the UNDER-cards
/// (§4-3-2, below the active top), so this card's own name on the TOP doesn't self-satisfy. Two BARE
/// brackets ⇒ §2-3-1-2 exact-name on both halves (Q1827/Q1829/Q1834).
fn jesmon_or_xantibody_in_digivolution(ctx: &Ctx, iid: Iid) -> bool {
    name_in_under_cards(
        ctx,
        iid.clone(),
        &crate::card_query::catalog::bt20_019::NAME_EXACT_1,
    ) || name_in_under_cards(
        ctx,
        iid,
        &crate::card_query::catalog::bt20_019::NAME_EXACT_2,
    )
}

fn able_attackers(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Any))
        .collect()
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // Clause 1: IF [Jesmon]/[X Antibody] in digivolution cards → 1 of your Digimon immune for the turn.
    if jesmon_or_xantibody_in_digivolution(ctx, me)
        && let Some(target) =
            ctx.pick_digimon_prompt(Filter::your_digimon(), false, &IMMUNE_PICK)?
    {
        ops.push(Op::GrantImmunity {
            targets: vec![target],
            immunity: Immunity::OpponentAllEffects,
            duration: Duration::ThisTurn, // "for the turn" — the current ([When Digivolving]) turn
        });
    }
    if ops.is_empty() {
        may_attack(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| may_attack(ctx)))
    }
}

fn may_attack(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let attackers = able_attackers(ctx);
    if !attackers.is_empty()
        && let Some(attacker) = ctx
            .pick_from_iids_prompt(attackers, 0, 1, &ATTACKER_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::ForceAttack {
            attacker,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}
/// inherited `[Your Turn]` `Scope::YourAll`: while the CARRIER's top is [Jesmon GX], grant ＜Piercing＞
/// and the unsuspended-attack permission to ALL of the controller's Digimon (else nothing). The
/// carrier-identity gate reads the SOURCE's top (static name), recursion-safe → `DpAndKeyword`.
fn inherited_jesmon_gx_board_grant_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance().is_some_and(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid())
            .is_some_and(|d| d.matches_name(&query::PRINTED_2))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT20-019",
    name: "ジエスモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ジエスモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    properties: &[Property::Alliance],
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
            "[When Digivolving] If [Jesmon] or [X Antibody] is in this Digimon's digivolution cards, for the turn, 1 of your Digimon isn't affected by your opponent's effects. Then, 1 of your Digimon may attack.",
            "【進化時】このデジモンの進化元に「ジエスモン」/「X抗体」があるなら、ターン終了まで、自分のデジモン1体は相手の効果を受けない。その後、自分のデジモン1体でアタックできる。",
            "【進化時】若此數碼寶貝的進化元中有「傑斯獸」/「X抗體」，在回合結束前，我方1隻數碼寶貝不受對方的效果影響。之後，可以使用我方1隻數碼寶貝進行攻擊。",
            "【进化时】若此数码宝贝的进化源中存在“杰斯兽”/“X抗体”，则直到回合结束为止，我方1只数码宝贝不受到对方的效果影响。此后，可以用我方的1只数码宝贝进行攻击。",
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
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(sistermon_or_rk),
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[
                    Modifier::Keyword(Property::Piercing),
                    Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any),
                ],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::YourAll,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: inherited_jesmon_gx_board_grant_condition,
                grants: &[
                    Modifier::Keyword(Property::Piercing),
                    Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any),
                ],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static JESMON: CardDef = CardDef {
        number: "T-JES",
        name: "ジエスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A FALSE POSITIVE under every wrong reading of the gate at once: its name CONTAINS both
    // "Jesmon" and "X Antibody" AND it carries the [X-Antibody] TRAIT — but it is named neither
    // [Jesmon] nor [X Antibody], so §2-3-1-2 (Q1827/Q1829/Q1834) excludes it.
    static JESMON_X: CardDef = CardDef {
        number: "T-JESX",
        name: "ジエスモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT, crate::TypeTrait::X_ANTIBODY],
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
    static SISTERMON: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン ブラン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static JESMON_GX: CardDef = CardDef {
        number: "T-GX",
        name: "ジエスモンGX",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_alliance_and_lines() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT20-019"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Alliance,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "printed ＜Alliance＞"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ジエスモン") && r.cost == 1)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        ); // HYPHEN canonical
    }

    // [When Digivolving] from a Jesmon (special line cost 1): grant a chosen ally opponent-effect
    // immunity for the turn, then have a Digimon attack the opponent.
    #[test]
    fn when_digivolving_immunizes_then_attacks() {
        let reg = Registry::new(vec![&CARD, &JESMON, &ALLY, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // Jesmon source (becomes a [Jesmon]-named digivolution card → clause 1's "if" holds).
        let mut src = inst(1, &["T-JES"]);
        src.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(src);
        g.players[0].battle.push(inst(2, &["T-ALLY"])); // an ally that can attack
        g.players[0].hand = vec!["BT20-019".into()];
        g.players[0].deck = vec!["T-JES".into()]; // §8-1-3 draw
        g.players[1].security = vec!["T-OPP".into()]; // a security so the attack is legal
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut immune_target_chosen = false;
        let mut attacked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // digivolve cost line
                DecisionKind::ChooseDigimon { min: 1, .. } => {
                    immune_target_chosen = true;
                    e.answer_choice(Answer::Iids(vec![2])) // immunity → the ally
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    assert!(
                        crate::collect_modifiers(e.game(), &reg, 2)
                            .contains(&Modifier::Immune(Immunity::OpponentAllEffects))
                    );
                    attacked = true;
                    e.answer_choice(Answer::Iids(vec![2])) // opt in to "may attack"
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![2])), // attacker pick (the ally)
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(immune_target_chosen && attacked, "both clauses offered");
        assert!(e.committed().players[1].security.is_empty());
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("attacker")
                .suspended
        );
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Immune(Immunity::OpponentAllEffects)),
            "the chosen ally is immune to the opponent's effects"
        );
    }

    // §2-3-1-2 / Q1827: an under-card that merely CONTAINS the bracket text and carries the
    // [X-Antibody] TRAIT satisfies NEITHER bracket — clause 1 (the immunity) is skipped.
    #[test]
    fn lookalike_under_card_skips_the_immunity_clause() {
        let reg = Registry::new(vec![&CARD, &JESMON_X, &ALLY, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        let mut src = inst(1, &["T-JESX"]);
        src.entered_turn = 1;
        g.players[0].battle.push(src);
        g.players[0].battle.push(inst(2, &["T-ALLY"]));
        g.players[0].hand = vec!["BT20-019".into()];
        g.players[0].deck = vec!["T-JESX".into()];
        g.players[1].security = vec!["T-OPP".into()];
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline clause 2's attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        let c = e.committed();
        for iid in [1, 2] {
            assert!(
                !crate::collect_modifiers(c, &reg, iid)
                    .contains(&Modifier::Immune(Immunity::OpponentAllEffects)),
                "the [X-Antibody] trait / a containing name is not a card NAMED [Jesmon] or \
                 [X Antibody] — no immunity is granted (iid {iid})"
            );
        }
    }

    // The other direction: a card NAMED exactly "X Antibody" (no [X-Antibody] trait) DOES satisfy it.
    #[test]
    fn x_antibody_named_under_card_grants_the_immunity() {
        let reg = Registry::new(vec![&CARD, &JESMON_X, &X_ANTIBODY, &ALLY, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        let mut src = inst(1, &["T-XAB", "T-JESX"]);
        src.entered_turn = 1;
        g.players[0].battle.push(src);
        g.players[0].battle.push(inst(2, &["T-ALLY"]));
        g.players[0].hand = vec!["BT20-019".into()];
        g.players[0].deck = vec!["T-JESX".into()];
        g.players[1].security = vec!["T-OPP".into()];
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Immune(Immunity::OpponentAllEffects)),
            "the [X Antibody]-NAMED digivolution card satisfies the bracket"
        );
    }

    // [Your Turn] board grant: a [Sistermon]-named ally and a [Royal Knight]-trait ally gain
    // ＜Piercing＞ + can attack unsuspended; a plain ally does NOT.
    #[test]
    fn printed_board_grant_to_sistermon_and_royal_knight() {
        let reg = Registry::new(vec![&CARD, &JESMON, &SISTERMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // Jesmon X on field (carries the [Royal Knight] trait → grants itself too).
        g.players[0].battle.push(inst(1, &["BT20-019"]));
        g.players[0].battle.push(inst(2, &["T-SIS"])); // [Sistermon] in name
        g.players[0].battle.push(inst(3, &["T-PLN"])); // plain — no grant
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Piercing),
            "[Sistermon] gains ＜Piercing＞"
        );
        assert!(
            crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)),
            "[Sistermon] can attack unsuspended"
        );
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "the [Royal Knight] Jesmon X too"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Piercing),
            "the plain ally does NOT"
        );
    }

    // Inherited [Your Turn]: while a Jesmon GX sits on top of this card, ALL your Digimon gain
    // ＜Piercing＞ + can attack unsuspended. Without the GX on top, the grant is closed.
    #[test]
    fn inherited_jesmon_gx_grants_all() {
        let reg = Registry::new(vec![&CARD, &JESMON_GX, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        // Jesmon GX on TOP of Jesmon X (so Jesmon X is a digivolution card; "this Digimon is Jesmon GX").
        g.players[0].battle.push(inst(1, &["BT20-019", "T-GX"]));
        g.players[0].battle.push(inst(2, &["T-PLN"])); // a plain ally — gains via the board grant
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Piercing),
            "all your Digimon gain ＜Piercing＞"
        );
        assert!(
            crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)),
            "all your Digimon can attack unsuspended"
        );

        // Without a Jesmon GX on top (Jesmon X is the active top) the inherited grant is closed for the
        // plain ally (the printed YourMatching grant doesn't match a plain ally either).
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.next_iid = 30;
        g2.players[0].battle.push(inst(1, &["T-JES2", "BT20-019"])); // Jesmon X is the active top, not GX
        g2.players[0].battle.push(inst(2, &["T-PLN"]));
        let reg2 = Registry::new(vec![&CARD, &PLAIN, &JESMON2]);
        assert!(
            !crate::has_keyword(&g2, &reg2, 2, Property::Piercing),
            "no Jesmon GX on top ⇒ the inherited board grant is closed"
        );
    }

    static JESMON2: CardDef = CardDef {
        number: "T-JES2",
        name: "ジエスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
}
