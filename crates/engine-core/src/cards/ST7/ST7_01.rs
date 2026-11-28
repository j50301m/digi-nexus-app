//! ST7-01 Gigimon（ギギモン） — Red Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When an opponent's Digimon is deleted, this
//!            Digimon gets +2000 DP for the turn.
//! Security: (none)

use crate::cards::prelude::*;

fn gigimon_buff(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if opponent_digimon_deleted_on_your_turn(ctx) {
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: me,
            delta: 2000,
            duration: Duration::ThisTurn,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST7-01",
    name: "ギギモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Red],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに１回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When an opponent's Digimon is deleted, this Digimon gets +2000 DP for the turn.",
            "【自分のターン】［ターンに１回］相手のデジモンが消滅したとき、このターンの間、このデジモンのDPを+2000する。",
            "【我方回合】［每回合1次］對方的數碼寶貝消滅時，在這個回合，此數碼寶貝的DP值+2000。",
            "【我方的回合】[每回合1次]当对方的数码宝贝被消灭时，本回合中，此数码宝贝DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| gigimon_buff(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier Digimon sitting over Gigimon (Gigimon is the digivolution card below).
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VICTIM: CardDef = CardDef {
        number: "T-VICT",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 0-cost Option that deletes 1 opponent Digimon (drives a real deletion event).
    fn kill(ctx: &Ctx) -> RunResult {
        Ok(
            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(iid),
                }]),
                None => crate::OutcomeData::Nothing,
            },
        )
    }
    static KILL: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| kill(ctx),
        })],
        ..CardDef::EMPTY
    };
    // Deletes every opponent battle instance regardless of card type — lets the test delete a
    // Tamer (which `Filter::opponent_digimon()` would never target).
    fn kill_all_opp(ctx: &Ctx) -> RunResult {
        let opp = if ctx.controller == 0 { 1 } else { 0 };
        let ops = ctx
            .game
            .battle(opp)
            .map(|i| crate::OpData::Delete { iid: i.iid() })
            .collect();
        Ok(crate::OutcomeData::Sequence(ops))
    }
    static KILLALL: CardDef = CardDef {
        number: "T-KILLALL",
        name: "KillAllmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| kill_all_opp(ctx),
        })],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn has_dp_buff(inst: &Instance, delta: i32) -> bool {
        inst.buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Dp(d) if d == delta))
    }

    #[test]
    fn carrier_gets_plus_2000_when_opponent_digimon_deleted_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &VICTIM, &KILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST7-01", "T-CARR"])); // Gigimon under carrier
        g.players[0].hand = vec!["T-KILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-VICT"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Sole opponent Digimon (iid 10) is the forced [Delete] target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(e.committed().players[1].battle.len(), 0); // victim deleted
        let carrier = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier present");
        assert!(has_dp_buff(carrier, 2000)); // inherited trigger fired
    }

    /// "When an opponent's **Digimon** is deleted" must NOT fire when an opponent's TAMER is
    /// deleted (§4-3-1: a Tamer is not a Digimon). Guards the card-type gate in the shared
    /// `opponent_digimon_deleted_on_your_turn` predicate.
    #[test]
    fn no_trigger_when_opponent_tamer_is_deleted() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &TAMER, &KILLALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST7-01", "T-CARR"])); // Gigimon under carrier
        g.players[0].hand = vec!["T-KILLALL".into()];
        g.players[1].battle.push(stack_of(10, &["T-TMR"])); // opponent's only field card: a Tamer
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].battle.len(), 0); // Tamer deleted
        let carrier = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier present");
        assert!(!has_dp_buff(carrier, 2000)); // a Tamer deletion is not a Digimon deletion
    }
}
