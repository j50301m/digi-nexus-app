//! ST19-02 Junkmon（ジャンクモン） — Yellow Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Puppet], Virus.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: ＜Decoy ([Puppet] trait)＞ (When your opponent's effects would delete any of your other
//!         Digimon with the [Puppet] trait, by deleting this Digimon, 1 of those Digimon isn't deleted.)
//! Inherited: ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!            card, it isn't deleted.)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST19-02",
    name: "ジャンクモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::PUPPET],
    properties: &[Property::Decoy {
        colors: &[],
        traits: &["パペット型"],
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A puppet Digimon for the opponent's effect to target.
    static PUPPET: CardDef = CardDef {
        number: "T-PUP",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };

    // An opponent Option that deletes 1 of YOUR (p0's) puppet Digimon by effect.
    fn delete_puppet(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(
            crate::FilterData::opponent_digimon()
                .with_trait(const { &crate::TraitRef::test_exact("パペット型") }),
            false,
        )?
        else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[], // colourless test helper → no §4-22 colour requirement to satisfy
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_puppet(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // W3 ＜Decoy ([Puppet])＞: the opponent's effect would delete p0's OTHER [Puppet] Digimon; by
    // deleting Junkmon, that Digimon isn't deleted. p1 is the turn player (their Option deletes).
    #[test]
    fn decoy_by_trait_prevents_deletion_of_another_puppet() {
        let reg = Registry::new(vec![&CARD, &PUPPET, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's effect deletes
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // memory on p1's side so they can act
        g.next_iid = 10;
        // p0 controls Junkmon (the Decoy) + another [Puppet] Digimon (the protected target).
        g.players[0].battle = vec![inst(1, &["ST19-02"]), inst(2, &["T-PUP"])];
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        // p1 uses the Option → it deletes p0's puppet (iid 2). The ＜Decoy＞ then offers p0 to sacrifice
        // Junkmon (iid 1) to prevent it.
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // p1 picks which puppet to delete → the protected one (iid 2).
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&2) && options.contains(&1) =>
                {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                // p0's ＜Decoy＞ offer: sacrifice Junkmon (iid 1) to save iid 2.
                DecisionKind::ChooseDigimon { options, .. } if options == vec![1] => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the protected [Puppet] Digimon survives (Decoy paid)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Junkmon was deleted as the ＜Decoy＞ cost"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Barrier＞ (a static
    /// grant), so the fold lands a `MOD\tST19-02` record. ＜Barrier＞'s own "trash security" cost
    /// is only payable against a `Cause::Battle` deletion (`keyword_payable`), so an
    /// effect-caused `Op::Delete` (`Cause::Effect`) still folds the modifier without raising a
    /// decision.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static SIMPLE_DELETER: CardDef = CardDef {
            number: "T-SDEL",
            name: "Simple Deleter",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(1),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &SIMPLE_DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["ST19-02", "T-HOST"]));
        g.players[0].battle.push(inst(99, &["T-SDEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
