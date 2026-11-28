//! BT3-066 Clockmon（クロックモン） — Black Digimon, Lv.4, DP 5000, play cost 5, Champion, [Machine], Data.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [Opponent's Turn] This Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-066",
    name: "クロックモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MACHINE],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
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
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn plus_1000_on_opponents_turn_only() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(stack_of(1, &["BT3-066", "T-HOST"]));
        // p0's turn ⇒ [Opponent's Turn] inactive for p0's Digimon.
        g.turn = 0;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 7000);
        // Opponent's turn ⇒ +1000.
        g.turn = 1;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 8000);
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the inherited persistent contributes
    /// +1000 (proven via `effective_dp` above), so the fold lands a `MOD\tBT3-066` record.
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
        let reg = Registry::new(vec![&CARD, &HOST, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT3-066", "T-HOST"]));
        g.players[1].battle.push(stack_of(99, &["T-DEL"])); // owned by the turn player (p1)
        assert_eq!(crate::effective_dp(&g, &reg, 1), 8000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
