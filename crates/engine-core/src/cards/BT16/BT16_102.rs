//! BT16-102 Magnamon (X Antibody)（マグナモンX抗体） — Digimon / Yellow+Blue+Black / Lv.6 / DP 12000 / play 12 / Mega /
//!   Vaccine / [Holy Warrior]/[X-Antibody]/[Royal Knight].
//! Digivolve: Yellow+Blue+Black Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 2-color w/[Magnamon] in name: Cost 5
//!         ＜Blocker＞＜Armor Purge＞
//!         [When Digivolving] If [Magnamon (X Antibody)] or an [Armor Form] trait card is in this
//!           Digimon's digivolution cards, until the end of your opponent's turn, this Digimon gets
//!           +3000 DP and isn't affected by your opponent's effects. Then, unsuspend it.
//!         [All Turns] [Once Per Turn] When a card is removed from a security stack, you may activate
//!           1 of this Digimon's [When Digivolving] effects.
//!         (Rule) Trait: Has [Free] attribute.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2699 — "isn't affected by your opponent's effects" still lets the attack target be SWITCHED
//!   to this Digimon (a "switch the target of attack" effect affects the ATTACKER, not this Digimon).
//!   Q2700 — the [All Turns] box activates even when YOUR OWN effect removes a card from YOUR security.
//!   Q2701 — the part after "then" (unsuspend) runs even if the "if" condition fails.

use crate::card_query::catalog::bt16_102 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_102::ACTIVATE_GATE;

/// "[Magnamon (X Antibody)] or an [Armor Form] trait card is in this Digimon's DIGIVOLUTION cards":
/// scan only the UNDER-cards (§4-3-2 — the stack BELOW the active top), so this card's own name
/// ("マグナモンX抗体") on the TOP does not self-satisfy the condition. Match a card named
/// "マグナモンX抗体" OR one carrying the [Armor Form] trait.
fn magnamon_x_or_armor_form_in_digivolution<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    iid: Iid,
) -> bool {
    let registry = registry.read_registry();

    if let Some(inst) = game.instance(&iid) {
        return inst.under_cards(registry).any(|(_, d)| {
            query::NAME_EXACT_MAGNAMON_X_ANTIBODY.matches(&d)
                || crate::card_query::catalog::bt16_102::TRAIT_EXACT_1.matches(&d)
        });
    }
    false
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // "If [Magnamon (X Antibody)] or [Armor Form] in digivolution cards" → +3000 DP + immune to opp
    // effects until the opponent's turn end.
    if magnamon_x_or_armor_form_in_digivolution(ctx.game, ctx.registry, me.clone()) {
        let dur = until_their_turn_end(ctx);
        ops.push(Op::ModifyDp {
            iid: me.clone(),
            delta: 3000,
            duration: dur.clone(),
        });
        ops.push(Op::GrantImmunity {
            targets: vec![me.clone()],
            immunity: Immunity::OpponentAllEffects,
            duration: dur,
        });
    }
    // "Then, unsuspend it." — UNCONDITIONAL (Q2701: runs even if the "if" failed).
    if ops.is_empty() {
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    } else {
        Ok(Outcome::then_sequence(ops, move |_, _| {
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }))
    }
}

/// `[All Turns][Once Per Turn]`: a card left EITHER security stack — the sister line on BT16-013
/// (Q2608) fires on the opponent's checks too, Q2700 on your own effect — → you may activate 1 of
/// THIS Digimon's [When Digivolving] effects.
fn on_security_removed(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&ACTIVATE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
        target_iid: me,
        invocation: EffectInvocation {
            as_this_effect: None,

            all_boxes: false,
            under_card: None,
            optional: false,
        },
        when: When::WhenDigivolving,
        include_under: false,
        only_bottom: false,
        only_top_under: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-102",
    name: "マグナモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue, Color::Black],
    attribute: Attribute::Vaccine,
    rule_traits: &["フリー"],
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    digivolve: &[
        // Printed 3-colour Lv.5 cost 4 (the standard route). A colour list in ONE requirement slot is
        // an OR (Q2965,), so this is three single-colour lines, not one 3-colour AND.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    // [Special Digivolution Condition] [Digivolve] 2-color w/[Magnamon] in name: Cost 5 — no level
    // is printed on the line. The colour half asks the source AS IT STANDS (printed ∪ AddColor) for
    // EXACTLY two colours (Q2226), which a `DigivolveReq` cannot.
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        from_name_contains: Some("マグナモン"),
        from_pred: Some(source_has_exactly_two_colours),
        cost: 5,
        ..ConditionalDigivolveFrom::CONDITION
    }],
    properties: &[Property::Blocker, Property::ArmorPurge],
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
                "[When Digivolving] If [Magnamon (X Antibody)] or an [Armor Form] trait card is in this Digimon's digivolution cards, until the end of your opponent's turn, this Digimon gets +3000 DP and isn't affected by your opponent's effects. Then, unsuspend it.",
                "【進化時】このデジモンの進化元に「マグナモンX抗体」か特徴に「アーマー体」を持つカードがあるなら、相手のターン終了まで、このデジモンは相手の効果を受けず、DP+3000。その後、このデジモンをアクティブにする。",
                "【進化時】若此數碼寶貝的進化元中有「金甲龍獸X抗體」或擁有「裝甲體」特徵的卡片，在對方回合結束前，此數碼寶貝不受對方的效果影響，DP值+3000。之後，將此數碼寶貝置為活動狀態。",
                "【进化时】若此数码宝贝进化源中存在“金甲龙兽X抗体”或拥有“装甲体”特征的卡牌，则直到对方的回合结束为止，此数码宝贝不受到对方效果的影响，DP+3000。此后，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When a card is removed from a security stack, you may activate 1 of this Digimon's [When Digivolving] effects.",
                "【お互いのターン】[ターンに1回]セキュリティが減ったとき、このデジモンの【進化時】効果1つを発揮できる。",
                "【雙方回合】［每回合1次］安全區卡片減少時，可以發揮此數碼寶貝1項【進化時】的效果。",
                "【双方的回合】[每回合1次]当安防卡牌减少时，可以发动此数码宝贝的1个【进化时】效果。",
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
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A 3-colour Lv.5 source so Magnamon X's printed line accepts it; carries the [Armor Form] trait
    // so the "if" condition holds once it's a digivolution card. Named "Magnamon", but THREE colours
    // is not "2-color" (Q2226), so only the printed cost-4 line is offered — no line choice.
    static ARMOR5: CardDef = CardDef {
        number: "T-AR5",
        name: "マグナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Blue, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[],
        form: Form::Armor,
        ..CardDef::EMPTY
    };
    // A plain Lv.5 source (no [Armor Form], not Magnamon X) → the "if" fails, only the unsuspend runs.
    static PLAIN5: CardDef = CardDef {
        number: "T-P5",
        name: "Plain5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Blue, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static SECTRASHER: CardDef = CardDef {
        number: "T-ST",
        name: "Sectrashermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: digivolve an [Armor Form] Lv.5 INTO Magnamon X → the "if" holds → +3000 DP +
    // immune to opp effects until opp turn end, then unsuspend.
    #[test]
    fn when_digivolving_buffs_and_immunizes_then_unsuspends() {
        let reg = Registry::new(vec![&CARD, &ARMOR5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        // The source is SUSPENDED — proves the unsuspend.
        g.players[0].battle.push(inst(1, &["T-AR5"], true));
        g.players[0].hand = vec!["BT16-102".into()];
        g.players[0].deck = vec!["T-AR5".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // Should the engine ever offer a line choice here (§8-1-2-1), take the first; today the
            // three-colour source gets only the printed line (see ARMOR5).
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // +3000 DP (12000 base + 3000).
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            15000,
            "+3000 DP from the conditional buff"
        );
        // Immune to the opponent's effects.
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentAllEffects)),
            "immune to the opponent's effects"
        );
        // Unsuspended.
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the Digimon was unsuspended"
        );
    }

    // Q2701: the "if" fails (plain Lv.5 source) → no buff/immunity, but the unsuspend STILL runs.
    #[test]
    fn unsuspend_runs_even_when_condition_fails() {
        let reg = Registry::new(vec![&CARD, &PLAIN5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P5"], true)); // suspended, no [Armor Form]
        g.players[0].hand = vec!["BT16-102".into()];
        g.players[0].deck = vec!["T-P5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // No +3000 (12000 base only) and no immunity, but unsuspended.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            12000,
            "no buff (the 'if' failed)"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentAllEffects)),
            "no immunity (the 'if' failed)"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the unsuspend still ran (Q2701)"
        );
    }

    // [All Turns][OPT] (Q2700): a card removed from YOUR security by your OWN effect → you may activate
    // 1 [When Digivolving] effect. Magnamon X (with [Armor Form] under it) is suspended; the activate
    // re-runs its [When Digivolving] (which unsuspends it + re-applies the buff).
    // Q2608 (BT16-013, same trigger line): a card leaving the OPPONENT's security triggers it too.
    #[test]
    fn opponents_security_removed_activates_when_digivolving() {
        let reg = Registry::new(vec![&CARD, &ARMOR5, &SECTRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn: they trash their OWN security top
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-AR5", "BT16-102"], true));
        g.players[1].battle.push(inst(2, &["T-ST"], false));
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let mon = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            !mon.suspended,
            "the opponent's security check also opens the [When Digivolving] re-activation"
        );
    }

    #[test]
    fn security_removed_activates_when_digivolving() {
        let reg = Registry::new(vec![&CARD, &ARMOR5, &SECTRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        // Magnamon X on top of an [Armor Form] card, SUSPENDED (so the re-activated [When Digivolving]
        // unsuspend is observable).
        g.players[0]
            .battle
            .push(inst(1, &["T-AR5", "BT16-102"], true));
        g.players[0].battle.push(inst(2, &["T-ST"], false)); // your own security-trasher
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // activate the [When Digivolving]
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The re-activated [When Digivolving] unsuspended Magnamon X (and re-applied the +3000 buff).
        let mon = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            !mon.suspended,
            "the activated [When Digivolving] unsuspended Magnamon X"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            15000,
            "the activated [When Digivolving] re-applied +3000 DP ([Armor Form] under it)"
        );
    }

    #[test]
    fn keywords_traits_and_lines() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.properties.contains(&Property::ArmorPurge));
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        ); // HYPHEN canonical
        // Yellow/Blue/Black Lv.5 cost 4 (a colour list in ONE slot is an OR — three
        // single-colour lines); the "2-color w/[Magnamon]" line lives in `conditional_digivolve_from`.
        assert_eq!(CARD.digivolve.len(), 3);
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        // Printed Vaccine (the [Free] attribute rule has no field / no in-set consumer — l3 note).
        assert_eq!(CARD.attribute.as_trait(), ["ワクチン種"]);
    }

    // ── follow-up: "[Digivolve] 2-color w/[Magnamon] in name: Cost 5" ──────────────────

    static MONO_MAGNAMON4: CardDef = CardDef {
        number: "T-MM4",
        name: "マグナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // Mono-colour at the level the OLD line invented, in a colour no printed line takes — the one
    // source the old `name: "マグナモン"` Lv.5 `DigivolveReq` sold the SDC to and nothing else did.
    static MONO_GREEN_MAGNAMON5: CardDef = CardDef {
        number: "T-GM5",
        name: "マグナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static YELLOW_BLUE_MAGNAMON4: CardDef = CardDef {
        number: "T-YBM4",
        name: "マグナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // Q2226's shape: two printed colours, an effect adds a third — a 3-color Digimon that still
    // contains the pair.
    fn also_black(_pctx: &PersistentCtx) -> Vec<Modifier> {
        vec![Modifier::AddColor(Color::Black)]
    }
    static YELLOW_BLUE_ALSO_BLACK_MAGNAMON4: CardDef = CardDef {
        number: "T-YBKM4",
        name: "マグナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(also_black),
        }],
        ..CardDef::EMPTY
    };
    // Q2225's shape: printed mono-colour, an effect makes it a second colour.
    fn also_blue(_pctx: &PersistentCtx) -> Vec<Modifier> {
        vec![Modifier::AddColor(Color::Blue)]
    }
    static YELLOW_ALSO_BLUE_MAGNAMON4: CardDef = CardDef {
        number: "T-YBM4X",
        name: "マグナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(also_blue),
        }],
        ..CardDef::EMPTY
    };
    static YELLOW_BLUE_NOT_MAGNAMON4: CardDef = CardDef {
        number: "T-YBN4",
        name: "フレイドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The name half contains "Magnamon" (§2-3-1-3): the line is "in name", so this qualifies.
    static YELLOW_BLUE_MAGNAMON_X6: CardDef = CardDef {
        number: "T-YBMX6",
        name: "マグナモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    /// A real `Action::Digivolve` of BT16-102 from hand onto a battle-area source whose top is
    /// `source`. Returns the memory the engine charged — the SDC line is the only cost-5 line and
    /// the printed lines cost 4, so the number says which line was taken — or `None` when no line
    /// accepts the source (the action is not even legal). With two distinct costs offered the script
    /// takes the cheapest, as a player would. The `[When Digivolving]` box never asks anything
    /// (its "if" only decides whether the buff ops are emitted), so that is the whole script.
    fn memory_paid_from(source: &'static CardDef) -> Option<i32> {
        let reg = Registry::new(vec![&CARD, source]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &[source.number], false));
        g.players[0].hand = vec!["BT16-102".into()];
        g.players[0].deck = vec![source.number.into()]; // the §8-1-3 draw
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        if !crate::legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&action)
        {
            return None;
        }
        let preview = crate::action_costs(&g, &reg, std::slice::from_ref(&action))
            .expect("board query settles")
            .first()
            .copied()
            .flatten()
            .expect("a digivolve previews a cost");
        let script: Vec<Answer> = if preview.min < preview.max {
            vec![Answer::Number(0)] // the cheapest of the offered lines
        } else {
            Vec::new()
        };
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, action, &script);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().is_some_and(|t| t == "BT16-102")),
            "the digivolve completed: BT16-102 is the source's new top"
        );
        Some(10 - c.memory)
    }

    // The defect this follow-up fixes: the line used to be a plain `name: "マグナモン"` Lv.5
    // `DigivolveReq` with no colour count, so a MONO-colour Lv.5 Magnamon was sold the cost-5 line
    // (and a Lv.4 one was refused for a level the card never prints). Revert to that line and the
    // mono-green Lv.5 reads Some(5); the Lv.4 rows flip too.
    #[test]
    fn sdc_refuses_a_mono_colour_magnamon() {
        assert_eq!(
            memory_paid_from(&MONO_GREEN_MAGNAMON5),
            None,
            "mono-green Lv.5 [Magnamon]: not 2-color, and no printed line is green"
        );
        assert_eq!(
            memory_paid_from(&MONO_MAGNAMON4),
            None,
            "mono-yellow Lv.4 [Magnamon]: not 2-color, and no printed line takes a Lv.4"
        );
    }

    #[test]
    fn sdc_accepts_a_two_colour_magnamon() {
        assert_eq!(
            memory_paid_from(&YELLOW_BLUE_MAGNAMON4),
            Some(5),
            "yellow+blue Lv.4 [Magnamon]: the SDC (5) — the only line; no level is printed on it"
        );
    }

    // Q2225 (BT12-090): a Digimon that is two colours because of an effect is "2-color".
    #[test]
    fn sdc_counts_a_colour_an_effect_added() {
        assert_eq!(
            memory_paid_from(&YELLOW_ALSO_BLUE_MAGNAMON4),
            Some(5),
            "printed mono-yellow + AddColor(Blue) Lv.4 [Magnamon] is a 2-color source"
        );
    }

    // Q2226 (BT12-090): "Can I also activate … when my 3-color Digimon with blue and green attacks?"
    // — "No, you can't." Three colours is not "2-color", even though it contains a qualifying pair.
    #[test]
    fn sdc_refuses_three_colours_via_add_color() {
        assert_eq!(
            memory_paid_from(&YELLOW_BLUE_ALSO_BLACK_MAGNAMON4),
            None,
            "yellow+blue + AddColor(Black) Lv.4 [Magnamon]: three colours — the SDC is not offered"
        );
    }

    // The same row on a PRINTED three-colour source: the 3-colour Lv.5 "Magnamon" of the box tests
    // is only ever sold the printed cost-4 line, never the cost-5 SDC.
    #[test]
    fn sdc_refuses_a_printed_three_colour_magnamon() {
        assert_eq!(
            memory_paid_from(&ARMOR5),
            Some(4),
            "yellow+blue+black Lv.5 [Magnamon]: printed line only (4)"
        );
    }

    #[test]
    fn sdc_refuses_a_two_colour_source_not_named_magnamon() {
        assert_eq!(
            memory_paid_from(&YELLOW_BLUE_NOT_MAGNAMON4),
            None,
            "yellow+blue Lv.4 [Flamedramon]: the name half fails, and no printed line takes a Lv.4"
        );
    }

    // "w/[Magnamon] in name" is a contains reference (§2-3-1-3): Magnamon (X Antibody) itself
    // qualifies, and the line has no level, so Lv.6 → Lv.6 is fine (the X-Antibody idiom).
    #[test]
    fn sdc_accepts_a_two_colour_magnamon_x_by_name_contains() {
        assert_eq!(
            memory_paid_from(&YELLOW_BLUE_MAGNAMON_X6),
            Some(5),
            "yellow+blue Lv.6 [Magnamon (X Antibody)]: the SDC (5)"
        );
    }

    // The printed requirement circles are untouched by the move.
    #[test]
    fn printed_three_colour_line_unchanged() {
        assert_eq!(
            memory_paid_from(&PLAIN5),
            Some(4),
            "yellow+blue+black Lv.5 non-Magnamon: the printed line (4)"
        );
    }
}
