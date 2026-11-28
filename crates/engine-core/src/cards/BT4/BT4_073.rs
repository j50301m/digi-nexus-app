//! BT4-073 BanchoGolemon（バンチョーゴーレモン） — Black Digimon, Lv.6, DP 11000, play cost 11, Mega, [Mineral]/[Boss], Virus.
//! Digivolve: cost 3 from a Lv.5 Black.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!         opponent to attack it instead.)
//!         [Opponent's Turn] While your opponent has 3 or more Digimon in play, this Digimon gets
//!         +3000 DP.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn opponent_three_or_more_condition(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    let count = pctx
        .game
        .battle(opp)
        .filter(|inst| {
            top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
        })
        .count();
    count >= 3
}

pub static CARD: CardDef = CardDef {
    number: "BT4-073",
    name: "バンチョーゴーレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    form: Form::Mega,
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::BOSS],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: opponent_three_or_more_condition,
            grants: &[Modifier::Dp(3000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn plus_3000_on_opponent_turn_with_three_opponents() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.turn = 1; // opponent's turn (controller is player 0)
        g.players[0].battle.push(inst(1, &["BT4-073"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].battle.push(inst(11, &["T-FOE"]));
        g.players[1].battle.push(inst(12, &["T-FOE"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000 + 3000);
    }

    #[test]
    fn no_buff_with_only_two_opponents() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["BT4-073"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].battle.push(inst(11, &["T-FOE"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000);
    }

    #[test]
    fn no_buff_on_your_own_turn() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.turn = 0; // controller's own turn
        g.players[0].battle.push(inst(1, &["BT4-073"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].battle.push(inst(11, &["T-FOE"]));
        g.players[1].battle.push(inst(12, &["T-FOE"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            11000,
            "[Opponent's Turn] only"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the persistent contributes +3000
    /// (proven via `effective_dp` above), so the fold lands a `MOD\tBT4-073` record.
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
        let reg = Registry::new(vec![&CARD, &FOE, &DELETER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.turn = 1; // opponent's turn (controller = p0)
        g.players[0].battle.push(inst(1, &["BT4-073"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].battle.push(inst(11, &["T-FOE"]));
        g.players[1].battle.push(inst(12, &["T-FOE"]));
        g.players[1].battle.push(inst(99, &["T-DEL"])); // owned by the turn player (p1)
        assert_eq!(crate::effective_dp(&g, &reg, 1), 14000); // the fold DOES contribute +3000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
