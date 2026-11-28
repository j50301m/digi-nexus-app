//! ST6-03 Gabumon（ガブモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Reptile], Virus.
//! Digivolve: cost 0 from a Lv.2 Purple.
//! Effect: (none)
//! Inherited: [When Attacking] Trigger ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash
//!   1 card in your hand.
//! Security: (none)
//!
//! Inherited `[When Attacking]` "draw, then trash from the NOW-larger hand". The pure-run
//! model resolves all `pick_*` BEFORE any op applies, so the just-drawn card isn't in the
//! hand at pick time. We make it trashable by listing the deck's top card (what `<Draw 1>`
//! will take) alongside the current hand: `Op::Draw` pushes the drawn card to the END of the
//! hand, matching the candidate order, so the chosen index maps directly to the post-draw
//! hand position for `Op::TrashFromHand`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST6-03",
    name: "ガブモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Rookie,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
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
    traits: &[crate::TypeTrait::REPTILE],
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
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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

    #[test]
    fn inherited_when_attacking_draws_then_trashes_a_hand_card() {
        let reg = Registry::new(vec![&CARD, &TOP, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Gabumon inherited under a Lv.4 attacker.
        g.players[0].battle.push(stack_of(1, &["ST6-03", "T-TOP"]));
        g.players[0].hand = vec!["T-OPT".into()]; // 1 existing hand card
        g.players[0].deck = vec!["T-TOP".into()]; // 1 to draw
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        // Attacking the player fires the inherited draw-then-trash; 2 candidates ⇒ a choice.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // Trash candidate 0 (the existing hand card "T-OPT").
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-TOP".to_string()]); // drew T-TOP, trashed T-OPT
        assert!(c.players[0].deck.is_empty());
        assert!(c.players[0].trash.iter().any(|x| x == "T-OPT"));
    }

    #[test]
    fn can_trash_the_just_drawn_card() {
        let reg = Registry::new(vec![&CARD, &TOP, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST6-03", "T-TOP"]));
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
        // Trash candidate 1 (the just-drawn "T-TOP") — proves the drawn card is trashable.
        assert_eq!(e.answer_choice(Answer::Indices(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-OPT".to_string()]); // kept the original, trashed the draw
        assert!(c.players[0].trash.iter().any(|x| x == "T-TOP"));
    }
}
