//! ST7-07 RizeGreymon（ライズグレイモン） — digimon / red / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine / [Cyborg].
//! Digivolve: colors red; cost 3; level 4.
//! Effect: 【登場時】DP5000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st7_07::DELETE_5000;

fn on_play_delete_5000(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_5000,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST7-07",
    name: "ライズグレイモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
            "[On Play] Delete 1 of your opponent's Digimon with 5000 DP or less.",
            "【登場時】DP5000以下の相手のデジモン1体を消滅させる。",
            "【登場時】消滅對方1隻DP值5000以下的數碼寶貝。",
            "【登场时】消灭对方1只DP不高于5000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_delete_5000(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_deletes_a_5000_or_less_digimon_only() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST7-07".into()];
        g.players[1].battle.push(stack_of(10, &["T-SM"])); // 5000 ⇒ eligible
        g.players[1].battle.push(stack_of(11, &["T-BG"])); // 6000 ⇒ not eligible
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Sole ≤5000 opponent (iid 10) is the forced [On Play] delete target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let opp = &e.committed().players[1].battle;
        assert!(!opp.iter().any(|i| i.iid == 10)); // 5000 deleted (forced single target)
        assert!(opp.iter().any(|i| i.iid == 11)); // 6000 survives
    }
}
