//! BT15-004 Motimon（モチモン） — Digimon (Digi-Egg) / Green / Lv.2 / In-Training / [Lesser].
//! Effect: (none)
//! Inherited: [End of Your Turn] If this Digimon has the [Insectoid] trait, it may attack an
//!            opponent's Digimon.
//! Security: (none)
//! Q&A: Q2490 — this does NOT let a suspended / can't-attack Digimon attack (the may-attack still
//!      obeys §11 attack legality). Q2491 — with 2 carriers, only the 1st attacks (the 2nd
//!      activation fails while the 1st is still attacking).

use crate::cards::prelude::*;

fn inherited_eot_may_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has the [Insectoid] trait" — the carrier's effective traits (instance-aware).
    let has_insectoid = top_card_def(ctx.game, ctx.registry, &me)
        .is_some_and(|d| crate::card_query::catalog::bt15_004::TRAIT_EXACT_1.matches(&d));
    if !has_insectoid {
        return Ok(Outcome::Nothing);
    }
    if !ctx.can_effect_attack(&me, OptionalAttackScope::Digimon) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker: me,
        scope: OptionalAttackScope::Digimon,
        end_of_turn: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-004",
    name: "モチモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[End of Your Turn]",
            "【自分のターン終了時】",
            "【我方回合結束時】",
            "【我方的回合结束时】",
        )),
        text: PromptText::new(
            "[End of Your Turn] If this Digimon has the [Insectoid] trait, it may attack an opponent's Digimon.",
            "【自分のターン終了時】このデジモンが特徴に「昆虫型」を持つなら、このデジモンで相手のデジモンにアタックできる。",
            "【我方回合結束時】若此數碼寶貝擁有「昆蟲型」特徵，可使用此數碼寶貝攻擊對方的數碼寶貝。",
            "【我方的回合结束时】若此数码宝贝拥有“昆虫型”特征，则可以用此数码宝贝攻击对方的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_eot_may_attack(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Insectoid] Lv.4 carrier (its effective trait satisfies the gate).
    static INSECT4: CardDef = CardDef {
        number: "T-INS",
        name: "Insectmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    // A carrier WITHOUT [Insectoid] → the gate never opens.
    static PLAIN4: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // inherited [End of Your Turn]: an [Insectoid] carrier may attack an opponent's Digimon.
    #[test]
    fn insectoid_carrier_attacks_at_end_of_turn() {
        let reg = Registry::new(vec![&CARD, &INSECT4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0; // Pass with memory ≤0 hands over the turn → [End of Your Turn] fires first
        g.next_iid = 30;
        // Motimon buried under an [Insectoid] Lv.4 (the carrier qualifies).
        g.players[0]
            .battle
            .push(inst(1, &["BT15-004", "T-INS"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // a suspended Digimon to attack
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        let mut gated = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                gated = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gated = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    gated = true;
                    assert_eq!(options, vec![10]);
                    assert_eq!((min, max), (0, 1));
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(gated, "the [End of Your Turn] may-attack gate was offered");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the [Insectoid] carrier attacked and beat the 2000 Digimon"
        );
    }

    // Negative: a non-[Insectoid] carrier never opens the gate (its turn just ends).
    #[test]
    fn non_insectoid_carrier_no_attack() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT15-004", "T-PLN"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        let mut saw_yesno = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if let DecisionKind::YesNo = kind {
                saw_yesno = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !saw_yesno,
            "no may-attack gate without the [Insectoid] trait"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Digimon survives — no attack happened"
        );
    }
    #[test]
    fn effect_attack_may_be_declined_and_requires_an_attackable_digimon() {
        for (enemy_suspended, own_suspended, just_played) in [
            (true, false, false),
            (false, false, false),
            (true, true, false),
            (true, false, true),
        ] {
            let reg = Registry::new(vec![&CARD, &INSECT4, &OPP]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.next_iid = 30;
            let mut host = inst(1, &[CARD.number, INSECT4.number], own_suspended);
            host.played_this_turn = just_played;
            g.players[0].battle.push(host);
            g.players[1]
                .battle
                .push(inst(10, &[OPP.number], enemy_suspended));
            g.players[1].security.push(SecCard::down(OPP.number.into()));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Pass);
            let legal = enemy_suspended && !own_suspended && !just_played;
            if legal {
                assert_eq!(r, StepResult::AwaitDecision);
                assert!(
                    matches!(&e.decision().unwrap().kind, DecisionKind::ChooseDigimon { options, min: 0, max: 1, .. } if options == &[10])
                );
                r = e.answer_choice(Answer::Iids(vec![]));
            }
            assert_eq!(r, StepResult::Idle);
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::AttackDeclared { .. }))
            );
            assert_eq!(e.committed().players[1].security.len(), 1);
            assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        }
    }
}
