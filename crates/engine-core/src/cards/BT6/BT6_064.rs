//! BT6-064 Mamemon（マメモン） — Black Digimon, Lv.5, DP 6000, play cost 7, Ultimate, [Mutant], Data.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: ＜Decoy (Black)＞ (When one of your other black Digimon would be deleted by an
//!         opponent's effect, you may delete this Digimon to prevent that deletion.)
//!         [On Deletion] Delete 1 of your opponent's Digimon with a play cost of 7 or less.
//! Inherited: (none)
//! Security: (none)
//!
//! - A5 (§16-18): a printed ＜Decoy (Black)＞ icon — `Property::Decoy { colors: &[Color::Black] }`
//!   (top-only `properties` entry; the engine's would-be-deleted path runs the poll).
//! - effect[0] `[On Deletion]` (`When::OnDeletion`): delete 1 opponent Digimon with play cost ≤7 —
//!   a mandatory labeled pick (forced when one), `Op::Delete`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_064::DELETE_LE7;

fn on_deletion_delete_le7(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(7),
        false,
        &DELETE_LE7,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-064",
    name: "マメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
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
    traits: &[crate::TypeTrait::MUTANT],
    properties: &[Property::Decoy {
        colors: &[Color::Black],
        traits: &[],
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Delete 1 of your opponent's Digimon with a play cost of 7 or less.",
            "【消滅時】登場コスト7以下の相手のデジモン1体を消滅させる。",
            "【消滅時】消滅對方1隻登場消耗值7以下的數碼寶貝。",
            "【消灭时】消灭对方1只登场费用不高于7的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_delete_le7(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_LE7: CardDef = CardDef {
        number: "T-OPP7",
        name: "Opp7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OPP8",
        name: "Opp8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A colourless [Main] "delete 1 of your opponent's Digimon" — to delete Mamemon by effect.
    static KILL: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(t),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: when Mamemon is deleted (by p1's effect on p1's turn), p0 deletes 1 of p1's
    // play-cost-≤7 Digimon. The cost-8 Digimon is not a legal target.
    #[test]
    fn on_deletion_deletes_one_opponent_le7() {
        let reg = Registry::new(vec![&CARD, &OPP_LE7, &OPP_BIG, &KILL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's effect kills Mamemon
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // memory on p1's side
        g.players[0].battle.push(stack_of(1, &["BT6-064"]));
        g.players[1].battle.push(stack_of(10, &["T-OPP7"]));
        g.players[1].battle.push(stack_of(11, &["T-OPP8"]));
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        // p1 uses the kill option → delete Mamemon (iid 1).
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![1]));
        // [On Deletion] now offers p0 the ≤7 target (iid 10 only — iid 11 is cost 8).
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-7 opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "cost-8 opponent untouched"
        );
    }
}
