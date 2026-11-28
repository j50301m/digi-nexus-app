//! ST6-06 Garurumon（ガルルモン） — Purple Digimon, Lv.4, DP 4000, play cost 4, Champion, [Beast], Virus.
//! Digivolve: cost 2 from a Lv.3 Purple.
//! Effect: (none)
//! Inherited: [When Attacking] Trigger ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash
//!   1 card in your hand.
//! Security: (none)
//!
//! Same inherited `[When Attacking]` draw-then-trash as ST6-03 Gabumon — the deck's top card
//! (what `<Draw 1>` takes) is listed alongside the hand so the just-drawn card is trashable;
//! `Op::Draw` pushes it to the END of the hand, matching the candidate index.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST6-06",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Champion,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Trigger ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.",
            "【アタック時】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分の手札を1枚破棄する。",
            "【攻擊時】《1抽》（從我方的卡組中抽取1張卡片）。之後，廢除我方1張手牌。",
            "【攻击时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，丢弃我方的1张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| draw_one_then_trash_one(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        stack_of(iid, &[card])
    }

    #[test]
    fn digivolves_from_purple_lv3_for_cost_two() {
        let reg = Registry::new(vec![&CARD, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "T-LV3"));
        g.players[0].hand.push("ST6-06".into());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 3); // 5 − 2
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-LV3", "ST6-06"]
        );
    }

    #[test]
    fn inherited_when_attacking_draws_then_trashes() {
        let reg = Registry::new(vec![&CARD, &TOP, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST6-06", "T-TOP"]));
        g.players[0].hand = vec!["T-OPT".into()];
        g.players[0].deck = vec!["T-TOP".into()];
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // trash the existing card
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-TOP".to_string()]); // drew T-TOP, trashed T-OPT
        assert!(c.players[0].deck.is_empty());
    }
}
