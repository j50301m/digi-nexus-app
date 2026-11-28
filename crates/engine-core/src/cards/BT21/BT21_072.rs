//! BT21-072 Arresterdramon: Superior Mode（アレスタードラモン：スペリオルモード） — Purple/Red Digimon, Lv.5, DP 10000, play cost 9,
//! Ultimate, Vaccine, [Dragon]/[Hero].
//! Digivolve: Purple/Red Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/＜Save＞ in text or w/[Hero] trait:
//!           Cost 3
//!         ＜Raid＞ ＜Piercing＞
//!         [When Digivolving] This Digimon may attack without suspending.
//!         [All Turns] This Digimon gets +1000 DP for each of its digivolution cards.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//!
//! Q&A references: Q4580.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_072::ATTACK_GATE;

fn when_digivolving_attack(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Pre-filter a Digimon that can't attack so the gate is never dead (the op re-validates fully).
    // "without suspending" ⇒ a SUSPENDED attacker is still offered (Q4580); only a genuine attack bar
    // (summoning sickness without ＜Rush＞, `Restriction::Attack`) blocks it.
    // `played_this_turn` (§7-1-2-1 summoning sickness) is a PUBLIC `Instance` field — it carries no
    // card identity, so wall leaves it where it is.
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    if (inst.played_this_turn() && !ctx.has_keyword(&me, Property::Rush))
        || ctx.restricted(&me, Restriction::Attack)
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&ATTACK_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::EndOfTurnAttack {
        attacker: me,
        suspend: false,
    }]))
}
pub static CARD: CardDef = CardDef {
    number: "BT21-072",
    name: "アレスタードラモン：スペリオルモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/＜Save＞ in text: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Hero] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["ヒーロー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGON, crate::TypeTrait::HERO],
    properties: &[Property::Raid, Property::Piercing],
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
            "[When Digivolving] This Digimon may attack without suspending.",
            "【進化時】このデジモンでレストせずにアタックできる。",
            "【進化時】此數碼寶貝可以不置為休息狀態進行攻擊。",
            "【进化时】可以不将此数码宝贝转换为休息状态而进行攻击。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_attack(ctx),
        },
    )],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Counted {
                count: |pctx| pctx.digivolution_count(pctx.self_iid.as_ref()?).nonzero(),
                grants: &[CountedModifier::Dp(1000)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(2000)],
            },
        },
    ],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    #[test]
    fn data_lines_and_keywords() {
        assert_eq!(CARD.digivolve.len(), 4);
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(CARD.digivolve[2].prints_save);
        assert_eq!(CARD.digivolve[3].traits, &["ヒーロー"]);
        assert!(CARD.properties.contains(&Property::Raid));
        assert!(CARD.properties.contains(&Property::Piercing));
    }

    // [All Turns] +1000 DP per digivolution card: 2 under-cards → 10000 + 2000 = 12000.
    #[test]
    fn dp_scales_with_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-U", "T-U", "BT21-072"], false));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 12000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "10000 base + 1000×2 under-cards"
        );
    }

    // [When Digivolving]: a SUSPENDED Arresterdramon:SM is still offered the attack (Q4580) and
    // attacks the player without suspending further.
    #[test]
    fn attacks_without_suspending_even_while_suspended() {
        let reg = Registry::new(vec![&CARD, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // Already on the field, SUSPENDED, with an under-card to digivolve from.
        let mut mon = inst(1, &["T-U"], true);
        mon.entered_turn = 0;
        g.players[0].battle.push(mon);
        g.players[0].hand = vec!["BT21-072".into()];
        g.players[0].deck = vec!["T-U".into()];
        g.players[1].security = vec!["T-U".into(), "T-U".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_attack_gate = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_attack_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_attack_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                // Op::EndOfTurnAttack target pick — labels ["decline", "player"]; Number(1) attacks
                // the player (the only legal target here) so the security check runs.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_attack_gate,
            "the attack-without-suspending gate was offered while suspended"
        );
        let c = e.committed();
        // The attack checked the opponent's security (a card was removed).
        assert!(
            c.players[1].security.len() < 2,
            "the attack went through (security checked)"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
