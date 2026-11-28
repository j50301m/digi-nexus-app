//! BT2-018 Volcanicdramon（ヴォルケニックドラモン） — digimon / red / Lv.6 / DP 10000 / play 11 / Mega / Virus / [Earth Dragon].
//! Digivolve: colors red; cost 3; level 5.
//! Effect: ≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）【登場時】DP4000以下の相手のデジモン全てを消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn on_play_delete_all(ctx: &Ctx) -> RunResult {
    let ops: Vec<Op> = Simultaneous::Delete {
        targets: ctx.all_digimons(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
        ),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT2-018",
    name: "ヴォルケニックドラモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::EARTH_DRAGON],
    properties: &[Property::SecurityAttack(1)],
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
            "[On Play] Delete all of your opponent's Digimon with 4000 DP or less.",
            "【登場時】DP4000以下の相手のデジモン全てを消滅させる。",
            "【登場時】消滅對方全體DP值4000以下的數碼寶貝。",
            "【登场时】消灭对方所有DP不高于4000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_delete_all(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_deletes_all_weak_opponents() {
        let reg = Registry::new(vec![&CARD, &WEAK, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 11;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT2-018".into()];
        g.players[1].battle = vec![
            inst(10, &["T-WEAK"]),
            inst(11, &["T-WEAK"]),
            inst(12, &["T-BIG"]),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 11));
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the 7000 one survives"
        );
    }
}
