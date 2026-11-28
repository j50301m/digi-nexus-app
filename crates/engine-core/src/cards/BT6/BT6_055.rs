//! BT6-055 Junkmon（ジャンクモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Puppet], Virus.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [On Deletion] Gain 1 memory.
//! Security: (none)
//!
//! Inherited `[On Deletion]` (`When::OnDeletion`, `ActiveAt::Inherited`): when the carrier (the
//! Digimon Junkmon sits under) is deleted, gain 1 memory (`Op::GainMemory { 1 }`). A flat gain, no
//! decision. As an inherited box it fires only when Junkmon is a BURIED digivolution card.

use crate::cards::prelude::*;

fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-055",
    name: "ジャンクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Gain 1 memory.",
            "【消滅時】メモリーを+1する。",
            "【消滅時】記憶體+1。",
            "【消灭时】内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 carrier over Junkmon (so the inherited box is live) that gets deleted.
    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    fn delete_one(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    // Colourless test Option so §4-22 imposes no field-colour requirement (the BT4-091 idiom) —
    // p0 has no field Digimon here, so a coloured Use requirement would block the whole action.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killer",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_one(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited [On Deletion]: deleting the carrier (with Junkmon buried) gains the OWNER 1 memory.
    // Junkmon is p1's (the carrier's controller); p0 deletes it → p1 gains 1.
    #[test]
    fn inherited_gains_memory_on_carrier_deletion() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &KILLER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // 0 on p0's side
        g.next_iid = 20;
        g.players[0].hand = vec!["T-KILL".into()];
        // p1's carrier with Junkmon buried (the deletion target).
        g.players[1].battle.push(inst(10, &["BT6-055", "T-CARRY"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        // p1 gained 1 memory → memory shifts -1 on the p0-signed scale (option cost 0).
        assert_eq!(
            e.committed().memory,
            -1,
            "Junkmon's owner (p1) gained 1 memory"
        );
    }
}
