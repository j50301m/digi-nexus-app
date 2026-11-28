//! ST9-07 KoKabuterimon（コカブテリモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Insectoid], Virus.
//! Digivolve: cost 0 from a Lv.2 Green.
//! Effect: [Opponent's Turn] While you have a blue Digimon in play, this Digimon gains
//!         ＜Blocker＞. (When an opponent's Digimon attacks, you may suspend this Digimon to
//!         force the opponent to attack it instead.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST9-07",
    name: "コカブテリモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::INSECTOID],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.game.battle(pctx.controller).any(|i| {
                    top_card_def(pctx.game, pctx.registry, i.iid())
                        .is_some_and(|d| d.is_digimon() && d.has_color(Color::Blue))
                })
            },
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Does KoKabuterimon (iid 1) have <Blocker> on player `turn`'s turn, with/without a blue?
    fn has_blocker(turn: Pid, with_blue: bool) -> bool {
        let reg = Registry::new(vec![&CARD, &BLUE]);
        let mut g = Game::new();
        g.turn = turn;
        g.players[0].battle.push(stack_of(1, &["ST9-07"]));
        if with_blue {
            g.players[0].battle.push(stack_of(2, &["T-BLUE"]));
        }
        crate::has_keyword(&g, &reg, 1, Property::Blocker)
    }

    #[test]
    fn gains_blocker_on_opponents_turn_with_a_blue() {
        assert!(has_blocker(1, true));
    }

    #[test]
    fn no_blocker_without_a_blue() {
        assert!(!has_blocker(1, false));
    }

    #[test]
    fn no_blocker_on_your_own_turn() {
        assert!(!has_blocker(0, true)); // [Opponent's Turn] only
    }

    // Regression: "a blue Digimon in play" is the Digimon's CURRENT colour. A second
    // KoKabuterimon (printed green) an effect made blue (§2-2 gained colour, Q1728) IS blue →
    // ＜Blocker＞. (The printed read answered "green" and withheld it.)
    #[test]
    fn gains_blocker_with_a_digimon_that_is_blue_only_by_effect() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 1;
        g.players[0].battle.push(stack_of(1, &["ST9-07"]));
        let mut other = stack_of(2, &["ST9-07"]); // printed GREEN
        other.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(other);
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the persistent contributes ＜Blocker＞
    /// (proven above), so the fold lands a `MOD\tST9-07` record.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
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
        let reg = Registry::new(vec![&CARD, &BLUE, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["ST9-07"]));
        g.players[0].battle.push(stack_of(2, &["T-BLUE"]));
        g.players[1].battle.push(stack_of(99, &["T-DEL"])); // owned by the turn player (p1)
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
