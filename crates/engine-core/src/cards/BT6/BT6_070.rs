//! BT6-070 Elecmon（エレキモン） — Purple Digimon, Lv.3, DP 2000, play cost 4, Rookie, [Mammal], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [On Deletion] Delete 1 of your opponent's level 3 Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! effect[0] `[On Deletion]` (`When::OnDeletion`): delete 1 opponent **level-3** Digimon — a
//! mandatory labeled pick (forced when one), `Op::Delete`. "level 3" is exact, not "or lower".

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_070::DELETE_LV3;

fn on_deletion_delete_lv3(ctx: &Ctx) -> RunResult {
    // "level 3" is EXACT — `max_level(3)` would include Lv.1/2, so post-filter to == 3.
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(3).min_level(3),
        false,
        &DELETE_LV3,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-070",
    name: "エレキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::MAMMAL],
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
            "[On Deletion] Delete 1 of your opponent's level 3 Digimon.",
            "【消滅時】Lv.3の相手のデジモン1体を消滅させる。",
            "【消滅時】消滅對方1隻Lv.3的數碼寶貝。",
            "【消灭时】消灭对方1只Lv.3的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_delete_lv3(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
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

    // [On Deletion]: when Elecmon is deleted by p1's effect, p0 deletes 1 of p1's level-3 Digimon.
    // The level-4 Digimon is not a legal target.
    #[test]
    fn on_deletion_deletes_one_opponent_lv3() {
        let reg = Registry::new(vec![&CARD, &OPP_LV3, &OPP_LV4, &KILL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's effect kills Elecmon
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.players[0].battle.push(stack_of(1, &["BT6-070"]));
        g.players[1].battle.push(stack_of(10, &["T-LV3"]));
        g.players[1].battle.push(stack_of(11, &["T-LV4"]));
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![1])); // delete Elecmon
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10])); // the only Lv.3 target
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.4 opponent untouched"
        );
    }
}
