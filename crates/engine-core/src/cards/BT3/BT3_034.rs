//! BT3-034 Lopmon（ロップモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Beast], Data.
//! Digivolve: Lv.2 Yellow: Cost 0.
//! Effect: [On Play] Look at the top card of your security stack. You may add that card to your
//!         hand to trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//! Inherited: (none)
//! Security: (none)
//!
//! Privately inspect the top card in place before asking the optional add-to-hand cost.
//! The draw follows only the actual move; an empty security stack needs no acknowledgement.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_034::ADD_GATE;

use crate::decision::prompt::catalog::bt3_034::LOOK;

static ON_PLAY_PEEK_SECURITY_STAGES: EffectStage = EffectStage::Then {
    run: |_, _| {
        Ok(vec![Op::InspectOwnTop {
            zone: CardZone::Security,
            prompt: LOOK.clone(),
        }])
    },
    next: &ADD_AFTER_LOOK_STAGES,
};

static ADD_AFTER_LOOK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&ADD_GATE),
    payment: CostPlan::One(CostPart::AddOwnSecurityTopToHand),
    benefit: &EffectStage::Process(|ctx, _| {
        {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT3-034",
    name: "ロップモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::BEAST],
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
            "[On Play] Look at the top card of your security stack. You may add that card to your hand to trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【登場時】自分のセキュリティの内容を上から1枚確認する。そのカードを手札に加えることで、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【登場時】從最上面確認1張我方安全區卡片的內容。將該張卡片加入手牌，並《1抽》（從我方的卡組中抽取1張卡片）。",
            "【登场时】确认我方安防区最上方的1张卡牌内容。可将该卡牌加入手牌，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_PEEK_SECURITY_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DECKCARD: CardDef = CardDef {
        number: "T-DECK",
        name: "Deckmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play] yes-gate: the top security card moves to hand AND ＜Draw 1＞ pulls the deck top.
    #[test]
    fn add_top_security_and_draw() {
        let reg = Registry::new(vec![&CARD, &SEC, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT3-034".into()];
        g.players[0].security = vec!["T-SEC".into()];
        g.players[0].deck = vec!["T-DECK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        let inspection = e.decision().unwrap().prompt.inspection.as_ref().unwrap();
        assert_eq!(inspection.cards.len(), 1);
        assert_eq!(inspection.cards[0].card, "T-SEC");
        assert!(!inspection.cards[0].unavailable);
        r = e.answer_choice(Answer::Indices(vec![]));
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "top security card removed"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SEC".to_string()),
            "security card added to hand"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DECK".to_string()),
            "＜Draw 1＞ pulled the deck top"
        );
    }

    // Declining the gate keeps the security stack and draws nothing.
    #[test]
    fn declining_does_nothing() {
        let reg = Registry::new(vec![&CARD, &SEC, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT3-034".into()];
        g.players[0].security = vec!["T-SEC".into()];
        g.players[0].deck = vec!["T-DECK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        let saved = serde_json::to_string(&e.snapshot()).unwrap();
        e = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert!(
            e.decision().unwrap().prompt.inspection.is_some(),
            "invalid ACK retains inspection"
        );
        r = e.answer_choice(Answer::Indices(vec![]));
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].security, vec!["T-SEC".to_string()]);
        assert_eq!(c.players[0].deck, vec!["T-DECK".to_string()]);
    }

    // Empty security ⇒ no prompt, no draw (do-what-you-can).
    #[test]
    fn empty_security_skips() {
        let reg = Registry::new(vec![&CARD, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT3-034".into()];
        g.players[0].deck = vec!["T-DECK".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no security ⇒ no decision"
        );
        assert_eq!(e.committed().players[0].deck, vec!["T-DECK".to_string()]);
    }
    #[test]
    fn empty_deck_still_allows_adding_the_inspected_security() {
        let reg = Registry::new(vec![&CARD, &SEC]);
        let mut game = Game::new();
        game.turn = 0;
        game.phase = Phase::Main;
        game.turn_count = 1;
        game.memory = 5;
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].security = vec![SEC.number.into()];
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![])),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(engine.committed().players[0].hand, [SEC.number]);
        assert!(engine.committed().players[0].security.is_empty());
        assert!(engine.committed().players[0].deck.is_empty());
    }
}
