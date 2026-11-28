//! BT9-044 Magnamon (X Antibody).
//! digimon; yellow, blue; play cost 12; level 6; DP 11000.
//! Traits: Holy Warrior, Royal Knight, X Antibody.
//! Form: Mega. Attribute: Vaccine.
//! Digivolve:
//! yellow/blue Lv.5: Cost 3.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] 4 from [Magnamon]
//! [Opponent’s Turn] When an opponent’s Digimon attacks, if a card with [Armor Form] in its traits or [X Antibody] is in this Digimon’s digivolution cards, you may switch the target of attack to this Digimon. [All Turns] When this Digimon would be deleted, you may place the top card of this Digimon on top of your security stack face down to prevent that deletion.
//! Inherited:
//! None.
//! Security:
//! None.

use crate::card_query::catalog::bt9_044 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_044::PREVENT_GATE;
use crate::decision::prompt::catalog::bt9_044::SWITCH_GATE;

/// Q1837: whether a digivolution card (below the active top) of `me` either carries the [Armor Form]
/// TRAIT or has the NAME "X Antibody" (alias-aware). The [X Antibody] branch is a NAME check (the
/// [X Antibody] TRAIT does NOT count for it); the [Armor Form] branch is a TRAIT check.
fn has_armor_form_or_x_antibody_under_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            crate::card_query::catalog::bt9_044::TRAIT_EXACT_1.matches(&d)
                || query::NAME_EXACT_X_ANTIBODY.matches(&d)
        })
    })
}

/// effect[0] `[Opponent's Turn]`: switch the attack's target to this Magnamon.
fn opponent_turn_switch_target(ctx: &ActivationCtx) -> RunResult {
    // The M4 sweep already scopes this to the defending side; honour `[Opponent's Turn]` explicitly.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "When an opponent's Digimon attacks" — any declared attack (player or Digimon target). The
    // switch redirects it to this Magnamon regardless.
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_armor_form_or_x_antibody_under_card(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&SWITCH_GATE)? {
        return Ok(Outcome::Nothing);
    }
    // Q1839: NOT blocking — a pure target switch (no ＜Blocker＞/suspend gate, works vs "can't be
    // blocked"). Q1838: also valid while this Magnamon is unsuspended (it then battles the attacker).
    Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
        target: AttackTarget::Digimon(me),
    }]))
}

/// effect[1] `[All Turns]` (M5): would-be-deleted prevent by shedding the top to security face down.
static WOULD_BE_DELETED_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBeDeleted { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // Subject-keyed, but guard anyway. Unqualified [All Turns] ⇒ react to ANY cause (no Cause::Battle
        // gate).
        if iid != me {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::FieldTopToSecurity {
            host: CostPlacementHost::This,
            bottom: false,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-044",
    name: "マグナモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 4 from [Magnamon] — bare-bracket exact name.
        DigivolveReq {
            cost: 4,
            name_exact: Some("マグナモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::X_ANTIBODY,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would be deleted, you may place the top card of this Digimon on top of your security stack face down to prevent that deletion.",
                "【お互いのターン】このデジモンが消滅するとき、このデジモンに重ねられているカードを上から1枚自分のセキュリティの上に裏向きで置くことで、消滅しない。",
                "【雙方回合】此數碼寶貝將消滅時，從最上面將1張疊放在此數碼寶貝的卡片背面朝上放置在我方安全區上，即不會消滅。",
                "【双方的回合】当此数码宝贝将要被消灭时，可将重叠在此数码宝贝最上方的1张卡牌正面朝下置于我方安防区的最上方，并使此数码宝贝不会被消灭。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent’s Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent’s Turn] When an opponent’s Digimon attacks, if a card with [Armor Form] in its traits or [X Antibody] is in this Digimon’s digivolution cards, you may switch the target of attack to this Digimon.",
                "【相手のターン】相手のデジモンがアタックしたとき、このデジモンの進化元に特徴に「アーマー体」を持つカードか「X抗体」があるなら、アタックの対象をこのデジモンに変更できる。",
                "【對方回合】對方的數碼寶貝攻擊時，此數碼寶貝的進化元中，若有擁有「裝甲體」特徵的卡片或「X抗體」，可以將攻擊對象變為此數碼寶貝。",
                "【对方的回合】当对方的数码宝贝进行攻击时，若此数码宝贝的进化源中存在拥有“装甲体”特征的卡牌或“X抗体”，则可以将攻击对象变更为此数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| opponent_turn_switch_target(ctx),
            },
        ),
        Effect::staged(
            When::WouldBeDeleted,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_BE_DELETED_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Armor Form]-trait digivolution card → enables the switch.
    static ARMOR_UNDER: CardDef = CardDef {
        number: "T-ARMOR",
        name: "Armormon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[],
        form: Form::Armor,
        ..CardDef::EMPTY
    };
    // A plain digivolution card (no [Armor Form] trait, not named "X Antibody") → no switch enabled.
    static PLAIN_UNDER: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Opponent's Turn]: opponent attacks the PLAYER; with an [Armor Form] under-card, Magnamon may
    // switch the attack onto itself.
    #[test]
    fn switch_attack_to_self_with_armor_form_under_card() {
        let reg = Registry::new(vec![&CARD, &ARMOR_UNDER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        // p0 Magnamon X (suspended, so the attacker could otherwise hit the player) with an
        // [Armor Form] digivolution card underneath.
        g.players[0]
            .battle
            .push(inst(1, &["T-ARMOR", "BT9-044"], true));
        g.players[1].battle.push(inst(10, &["T-ATK"], false)); // 13000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // switch onto Magnamon
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_gate,
            "the switch gate was offered (Armor Form under-card)"
        );
        // The driver answers YES to BOTH gates: (1) switch the attack onto Magnamon (so the player is
        // never the attack target — no security check from the attack); (2) Magnamon (11000) loses to
        // the 13000 attacker and WOULD be deleted, so the `[All Turns]` prevent fires and places
        // Magnamon's top card ("BT9-044") on top of security FACE DOWN, de-forming it to "T-ARMOR".
        let c = e.committed();
        let mag = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(
            mag.is_some(),
            "Magnamon survived (the deletion was prevented)"
        );
        assert_eq!(
            mag.unwrap().stack_top().map(String::as_str),
            Some("T-ARMOR"),
            "de-formed to the under-card"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the prevent placed Magnamon's top card on security"
        );
    }

    // Without an [Armor Form] / [X Antibody]-named under-card, the switch is NOT offered.
    #[test]
    fn no_switch_without_qualifying_under_card() {
        let reg = Registry::new(vec![&CARD, &PLAIN_UNDER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-PLAIN", "BT9-044"], true));
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(gates, 0, "no qualifying under-card → no switch gate");
    }

    // [All Turns] M5: when Magnamon would be deleted IN BATTLE (it loses to a bigger attacker on the
    // opponent's turn), the prevent sheds the top to security face down; Magnamon de-forms to the
    // card beneath and survives. To isolate the prevent from the switch box, the under-card is PLAIN
    // (no [Armor Form]/[X Antibody]) so the switch is never offered — the attacker hits Magnamon
    // directly via a declared Digimon-target attack.
    #[test]
    fn would_be_deleted_prevent_de_forms_to_security() {
        let reg = Registry::new(vec![&CARD, &PLAIN_UNDER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        // Magnamon X (11000), 2-card stack, SUSPENDED so it is an attackable Digimon target.
        g.players[0]
            .battle
            .push(inst(1, &["T-PLAIN", "BT9-044"], true));
        g.players[1].battle.push(inst(10, &["T-ATK"], false)); // 13000 attacker
        let before_sec = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut saw_prevent_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_prevent_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_prevent_gate = true;
                    e.answer_choice(Answer::Bool(true)) // pay the prevent cost
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_prevent_gate,
            "the [All Turns] prevent gate was offered when Magnamon lost the battle"
        );
        let c = e.committed();
        let m = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(m.is_some(), "Magnamon survived the deletion (prevented)");
        assert_eq!(
            m.map(|i| i.stack_top().map(String::as_str)),
            Some(Some("T-PLAIN")),
            "Magnamon de-formed to the card beneath (the top was shed)"
        );
        assert_eq!(
            c.players[0].security.len(),
            before_sec + 1,
            "the shed top entered security face down (count +1)"
        );
    }

    // Fix 1 (M5 ↔ M4 interaction): when Magnamon's controller is locked by BT9-103 Kongou
    // (`no_effect_security_adds_for == Some(controller)`), the prevent COST (place top on OWN
    // security) is an effect-driven security ADD that the lock suppresses → §15-7-2 makes the cost
    // unpayable → the prevent must NOT fire and Magnamon is deleted (no security gain). Revert the
    // lock-gate (drop the `no_effect_security_adds_for == controller` early return) → Magnamon would
    // survive instead, so this proves the gate.
    #[test]
    fn prevent_does_not_fire_when_security_add_locked() {
        let reg = Registry::new(vec![&CARD, &PLAIN_UNDER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        // Magnamon's controller (p0) is locked from effect-driven security adds (a live Kongou).
        g.no_effect_security_adds_for = Some(0);
        g.players[0]
            .battle
            .push(inst(1, &["T-PLAIN", "BT9-044"], true));
        g.players[1].battle.push(inst(10, &["T-ATK"], false)); // 13000 attacker
        let before_sec = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut saw_prevent_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_prevent_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_prevent_gate = true;
                    e.answer_choice(Answer::Bool(true)) // would pay if offered
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !saw_prevent_gate,
            "the prevent gate is never offered when the security-add is locked"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Magnamon was deleted (the prevent could not pay its security-add cost)"
        );
        assert_eq!(
            c.players[0].security.len(),
            before_sec,
            "no card entered security (the prevent did not fire)"
        );
    }

    // Colours are Yellow + Blue; the X-evo line is [Digivolve] 4 from [Magnamon].
    #[test]
    fn two_colors_and_x_evo_line() {
        assert_eq!(CARD.colors, &[Color::Yellow, Color::Blue]);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("マグナモン") && r.cost == 4),
            "[Digivolve] 4 from [Magnamon] line present"
        );
    }
}
