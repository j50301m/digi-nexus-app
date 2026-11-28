//! ST10-11 Bastemon（バステモン） — Purple Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Beastkin], Virus.
//! Digivolve: 3 from a Lv.4 Purple.
//! Effect: [On Play] Delete 1 of your opponent's level 3 Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Play]`: a mandatory pick of one opponent Digimon whose level is exactly 3
//! (`min_level(3).max_level(3)`), then `Op::Delete`. `false` = mandatory pick — it
//! auto-resolves to `None` (no-op) when the opponent controls no Lv.3 Digimon.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st10_11::DELETE_LV3;

fn on_play_delete(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &DELETE_LV3,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST10-11",
    name: "バステモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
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
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Delete 1 of your opponent's level 3 Digimon.",
            "【登場時】Lv.3の相手のデジモン1体を消滅させる。",
            "【登場時】消滅對方1隻Lv.3的數碼寶貝。",
            "【登场时】消灭对方1只Lv.3的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_delete(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Levelthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Levelfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_deletes_only_the_level_three() {
        // The opponent has one Lv.3 (deletable) and one Lv.4 (out of range). The lone Lv.3
        // target is confirmed via a forced single-option prompt.
        let reg = Registry::new(vec![&CARD, &L3, &L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6; // pay Bastemon's play cost 6
        g.players[0].hand = vec!["ST10-11".into()];
        g.players[1].battle.push(stack_of(10, &["T-L3"]));
        g.players[1].battle.push(stack_of(11, &["T-L4"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // Lv.3 deleted
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11)); // Lv.4 survives
    }
}
