//! BT9-013 OmniShoutmon (X Antibody)（オメガシャウトモンX抗体） — Red Digimon, Lv.5, DP 8000, play cost 8, Ultimate,
//! [Dragonkin]/[X Antibody], Vaccine.
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [OmniShoutmon]
//!         [When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more
//!           memory.)
//!         [Your Turn] While this Digimon has [OmniShoutmon] or [X Antibody] in its digivolution
//!           cards, this Digimon can also attack your opponent's unsuspended Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt9_013 as query;
use crate::cards::prelude::*;

/// Whether `iid` has a card NAMED [OmniShoutmon] or [X Antibody] among its digivolution cards (the
/// under-stack, strictly below the top). Q1806: a NAME match (alias-aware `name_is`), NOT the
/// [X Antibody] trait. Off-field / unknown ⇒ false (no-panic).
fn has_named_dv_card(pctx: &PersistentCtx) -> bool {
    pctx.this_instance().is_some_and(|inst| {
        inst.under_cards(pctx.registry)
            .any(|(_, d)| query::PRINTED_1.matches(&d) || query::PRINTED_2.matches(&d))
    })
}

fn when_digivolving_blitz(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: me }]))
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "BT9-013",
    name: "オメガシャウトモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("オメガシャウトモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::X_ANTIBODY],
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
            "[When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more memory.)",
            "【進化時】≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）",
            "【進化時】《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）",
            "【进化时】《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_blitz(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: has_named_dv_card,
            grants: &[Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OMNISHOUT: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガシャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A non-matching Lv.4 (no [OmniShoutmon]/[X Antibody] name).
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] grants ＜Blitz＞; the persistent opens unsuspended-attack while an
    // [OmniShoutmon] dv-card is present, on the controller's turn.
    #[test]
    fn digivolving_grants_blitz_and_may_attack_unsuspended() {
        let reg = Registry::new(vec![&CARD, &OMNISHOUT, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        let mut src = stack_of(1, &["T-OMNI"]); // OmniShoutmon source
        src.entered_turn = 1;
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["BT9-013".into()];
        g.players[0].deck = vec!["T-OMNI".into()]; // §8-1-3 draw
        g.players[1].battle.push(stack_of(10, &["T-OPP"])); // UNSUSPENDED opponent Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // Both digivolve lines match (Red Lv.4 cost 3 + name_exact cost 0) → pick line 0.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blitz),
            "gained ＜Blitz＞"
        );
        // With OmniShoutmon as a dv-card on its own turn, attacking the unsuspended opponent is legal.
        let acts = crate::legal_actions(c, &reg).expect("board query settles");
        assert!(
            acts.iter().any(|a| matches!(
                a,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(10)
                }
            )),
            "can attack the unsuspended opponent Digimon"
        );
    }

    // No [OmniShoutmon]/[X Antibody] dv-card → the unsuspended-attack permission is closed.
    #[test]
    fn no_named_dv_card_no_unsuspended_attack() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        // BT9-013 over a non-matching Lv.4 base — no qualifying dv-card.
        let mut mon = stack_of(1, &["T-P4", "BT9-013"]);
        mon.entered_turn = 1;
        g.players[0].battle.push(mon);
        g.players[1].battle.push(stack_of(10, &["T-OPP"])); // unsuspended
        let acts = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !acts.iter().any(|a| matches!(
                a,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(10)
                }
            )),
            "no qualifying dv-card ⇒ cannot attack the unsuspended opponent"
        );
    }
}
