//! BT6-062 Volcanomon（ボルケーモン） — Black Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Cyborg], Data.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: [Your Turn] While your opponent has an unsuspended Digimon in play, this Digimon
//!            gains ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)
//! Security: (none)
//!
//! Q&A references: Q1457.

use crate::cards::prelude::*;

/// "While your opponent has an unsuspended Digimon in play" → ＜Security Attack +1＞.
/// `pctx.controller` is the SOURCE controller, so the opponent is `1 - controller`.
fn secatk_while_opp_unsuspended_condition(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    pctx.game.battle(opp).any(|inst| {
        !inst.suspended()
            && top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT6-062",
    name: "ボルケーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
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
    traits: &[crate::TypeTrait::CYBORG],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: secatk_while_opp_unsuspended_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Your Turn] while the opponent has an unsuspended Digimon: host gains ＜Security Attack +1＞.
    #[test]
    fn secatk_while_opponent_has_unsuspended() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-062", "T-HOST"], false));
        g.players[1].battle.push(stack_of(10, &["T-OPP"], false)); // unsuspended opponent
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
    }

    #[test]
    fn no_secatk_when_opponent_all_suspended() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-062", "T-HOST"], false));
        g.players[1].battle.push(stack_of(10, &["T-OPP"], true)); // suspended ⇒ no bonus
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }

    #[test]
    fn no_secatk_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — [Your Turn] inactive
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-062", "T-HOST"], false));
        g.players[1].battle.push(stack_of(10, &["T-OPP"], false));
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Security Attack
    /// +1＞ (proven above), so the fold lands a `MOD\tBT6-062` record.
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
        let reg = Registry::new(vec![&CARD, &HOST, &OPP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-062", "T-HOST"], false));
        g.players[1].battle.push(stack_of(10, &["T-OPP"], false));
        g.players[0].battle.push(stack_of(99, &["T-DEL"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1))); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
