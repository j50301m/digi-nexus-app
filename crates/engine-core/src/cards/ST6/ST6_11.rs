//! ST6-11 WereGarurumon（ワーガルルモン） — Purple Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Beastkin], Virus.
//! Digivolve: cost 3 from a Lv.4 Purple.
//! Effect: (none)
//! Inherited: [Your Turn] While there are 5 or more cards in your trash, this Digimon gets
//!   +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST6-11",
    name: "ワーガルルモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::BEASTKIN],
    persistent: &[Persistent {
        // [Your Turn] While >= 5 cards in your trash, this Digimon gets +2000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| pctx.game.trash_len(pctx.controller) >= 5,
            grants: &[Modifier::Dp(2000)],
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
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JNK",
        name: "ジャンクモン",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn trash(n: usize) -> Vec<CardId> {
        (0..n).map(|_| "T-JNK".to_string()).collect()
    }

    #[test]
    fn plus_2000_while_five_or_more_in_trash_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &JUNK, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        // WereGarurumon as a digivolution card under a Lv.6 host; 5 cards in trash.
        g.players[0].battle.push(stack_of(1, &["ST6-11", "T-HOST"]));
        g.players[0].trash = (trash(5)).into_iter().map(Into::into).collect();
        assert_eq!(crate::effective_dp(&g, &reg, 1), 13000); // 11000 + 2000
    }

    #[test]
    fn no_bonus_with_fewer_than_five_in_trash() {
        let reg = Registry::new(vec![&CARD, &JUNK, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["ST6-11", "T-HOST"]));
        g.players[0].trash = (trash(4)).into_iter().map(Into::into).collect();
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000); // no +2000
    }

    #[test]
    fn no_bonus_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &JUNK, &HOST]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.players[0].battle.push(stack_of(1, &["ST6-11", "T-HOST"]));
        g.players[0].trash = (trash(5)).into_iter().map(Into::into).collect();
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000); // [Your Turn] only
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +2000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tST6-11` record.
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
        let reg = Registry::new(vec![&CARD, &JUNK, &HOST, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST6-11", "T-HOST"]));
        g.players[0].trash = (trash(5)).into_iter().map(Into::into).collect();
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 13000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
