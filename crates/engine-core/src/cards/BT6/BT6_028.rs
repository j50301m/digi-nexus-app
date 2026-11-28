//! BT6-028 Pukumon（プクモン） — Blue Digimon, Lv.6, DP 11000, play cost 11, Mega, [Mutant], Virus.
//! Digivolve: Blue Lv.5: Cost 3.
//! Effect: [Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's Digivolution cards to activate the
//!         effect below.)
//!         ・Your Digimon can't be blocked by your opponent's Digimon this turn.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_028::MAIN_GATE;

const MAIN_BURST: CostClause = CostClause {
    clause: CostClauseId::DigiBurst,
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::DigiBurst {
        count: 2,
        may_decline: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // Q1419: the opponent's Digimon can't block your attacks this turn. §15-11-2-2: a
        // continuous whole-side processing also covers Digimon that enter later, so this is an
        // aura over your Digimon (「自分のデジモン全ては」, not Tamers), not a buff on the
        // Digimon present now.
        Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
            max_level: None,
            suspended: None,
            controller: ctx.controller,
            dp: 0,
            restriction: Some(Restriction::Unblockable),
            max_digivolution_cards: None,
            side: AuraSide::Own,
            duration: Duration::ThisTurn,
        }]))
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT6-028",
    name: "プクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MUTANT],
    properties: &[Property::DigiBurst(2)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Main]",
            "【メイン】",
            "【主要】",
            "【主要】",
        )),
        text: PromptText::new(
            "[Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's Digivolution cards to activate the effect below.)・Your Digimon can't be blocked by your opponent's Digimon this turn.",
            "【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・このターンの間、自分のデジモン全ては、相手のデジモンにはブロックされない。",
            "【主要】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・此回合內，我方全體數碼寶貝不會遭到對方的數碼寶貝格擋。",
            "【主要】≪数码爆裂2≫（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n・本回合中，我方所有的数码宝贝不会被对方数码宝贝阻挡。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid
                    .clone()
                    .clone()
                    .is_some_and(|me| trashable_digivolution_card_count(ctx, me) >= 2)
            })),
            stages: &EffectStage::By(MAIN_BURST),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn burst_grants_unblockable_to_all_your_digimon() {
        let reg = Registry::new(vec![&CARD, &UNDER, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Pukumon with 2 digivolution cards under it (the burst cost), plus another friendly Digimon.
        g.players[0]
            .battle
            .push(stack_of(1, &["T-UND", "T-UND", "BT6-028"]));
        g.players[0].battle.push(stack_of(2, &["T-ALLY"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        ); // accept the gate
        let c = e.committed();
        // The burst cost trashed 2 under-cards (Pukumon stack now just its top).
        let puku = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Pukumon present");
        assert_eq!(
            puku.stack().len(),
            1,
            "2 digivolution cards trashed for ＜Digi-Burst 2＞"
        );
        // Both friendly Digimon (Pukumon + ally) are unblockable this turn.
        for iid in [1, 2] {
            assert!(
                crate::restriction_active(c, &reg, iid, Restriction::Unblockable),
                "iid {iid} unblockable"
            );
        }
    }

    // §15-11-2-2: "your Digimon can't be blocked for the turn" is a continuous whole-side
    // processing, so a Digimon played after the burst is unblockable too.
    #[test]
    fn a_digimon_played_after_the_burst_is_unblockable_too() {
        let reg = Registry::new(vec![&CARD, &UNDER, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-UND", "T-UND", "BT6-028"]));
        g.players[0].hand = vec!["T-ALLY".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 50),
            "the ally was played after the burst"
        );
        assert!(
            crate::restriction_active(c, &reg, 50, Restriction::Unblockable),
            "the later-played Digimon is unblockable this turn too"
        );
    }

    #[test]
    fn no_burst_without_two_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &UNDER, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Only 1 digivolution card ⇒ the [Main] is not legal / no-ops (cost can't be paid).
        g.players[0].battle.push(stack_of(1, &["T-UND", "BT6-028"]));
        let mut e = Engine::new(g, &reg);
        // The condition gates the effect: activating yields no buff (and the engine treats an
        // un-activatable [Main] as a no-op outcome).
        let _ = e.act(Action::ActivateMain { iid: 1 });
        let c = e.committed();
        let puku = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Pukumon present");
        assert_eq!(puku.stack().len(), 2, "no under-cards trashed");
        assert!(
            !crate::restriction_active(c, &reg, 1, Restriction::Unblockable),
            "no ＜Unblockable＞ without paying the burst"
        );
    }

    // §15-7-4: declining the gate trashes nothing and grants no ＜Unblockable＞.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &UNDER, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-UND", "T-UND", "BT6-028"]));
        g.players[0].battle.push(stack_of(2, &["T-ALLY"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        let puku = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Pukumon present");
        assert_eq!(puku.stack().len(), 3, "no digivolution cards were trashed");
        for iid in [1, 2] {
            assert!(!crate::restriction_active(
                c,
                &reg,
                iid,
                Restriction::Unblockable
            ));
        }
    }
}
