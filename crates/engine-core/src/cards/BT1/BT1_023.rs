//! BT1-023 SkullGreymon（スカルグレイモン） — Red Lv.5 Digimon, DP 7000, play cost 7, Ultimate, [Undead], Virus.
//! Digivolve: cost 3 from a Lv.4 Red.
//! Effect: [On Play] Delete 1 of your opponent's Digimon with ＜Blocker＞.
//! Inherited: (none)
//! Security: (none)
//!
//! [On Play]: a MANDATORY pick of 1 opponent Digimon that HAS ＜Blocker＞
//! (`Filter::opponent_digimon().has_keyword(Property::Blocker)`, min 1; forced if one, skipped
//! if none), then `Op::Delete`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_023::DELETE_BLOCKER;

fn delete_blocker(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().has_keyword(Property::Blocker),
        false,
        &DELETE_BLOCKER,
    )?
    else {
        return Ok(Outcome::Nothing); // no opponent Blocker → nothing to delete
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-023",
    name: "スカルグレイモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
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
    traits: &[crate::TypeTrait::UNDEAD],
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
            "[On Play] Delete 1 of your opponent's Digimon with ＜Blocker＞.",
            "【登場時】≪ブロッカー≫を持つ相手のデジモン1体を消滅させる。",
            "【登場時】消滅對方1隻持有《格擋》的數碼寶貝。",
            "【登场时】消灭对方1只拥有《阻挡者》效果的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_blocker(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn deletes_the_opponent_blocker() {
        let reg = Registry::new(vec![&CARD, &BLOCKER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["BT1-023".into()];
        g.players[1].battle.push(on_field(10, "T-BLK")); // the only <Blocker>
        g.players[1].battle.push(on_field(11, "T-PLN")); // not a valid target
        let mut e = Engine::new(g, &reg);
        // [On Play] pauses to pick the opponent <Blocker> to delete (§: a forced single
        // target is still shown/confirmed).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // blocker deleted
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11)); // non-blocker safe
    }

    #[test]
    fn no_op_when_no_opponent_blocker() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["BT1-023".into()];
        g.players[1].battle.push(on_field(11, "T-PLN"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 11)); // untouched
    }
}
