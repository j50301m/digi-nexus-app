//! BT5-046 Terriermon Assistant（テリアモン助手） — Green Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Beast],
//! Vaccine.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [Main] ＜Digi-Burst 1＞ (Trash 1 of this Digimon's digivolution cards to activate the
//!         effect below.)・Reveal the top card of your deck. Add it to your hand if it's a green
//!         Digimon card. Otherwise, place it at the bottom of your deck.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_046::BURST_GATE;

const MAIN_BURST: CostClause = CostClause {
    clause: CostClauseId::DigiBurst,
    offer: CostOffer::Optional(&BURST_GATE),
    payment: CostPlan::One(CostPart::DigiBurst {
        count: 1,
        may_decline: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // Add to hand iff the revealed top is a green Digimon, else deck bottom.
        Ok(Outcome::reveal(
            ctx.controller,
            1,
            RevealRemainder::DeckBottom,
            move |ctx, batch| {
                let reveal = ctx.revealed(&batch);
                let to_hand_offsets = revealed_offsets_where(&reveal, |d| {
                    d.is_digimon_card() && d.has_color(Color::Green)
                });
                Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(to_hand_offsets)],
                    rest: RevealRemainder::DeckBottom,
                }]))
            },
        ))
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT5-046",
    name: "テリアモン助手",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    properties: &[Property::DigiBurst(1)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Main]",
            "【メイン】",
            "【主要】",
            "【主要】",
        )),
        text: PromptText::new(
            "[Main] ＜Digi-Burst 1＞ (Trash 1 of this Digimon's digivolution cards to activate the effect below.)・Reveal the top card of your deck. Add it to your hand if it's a green Digimon card. Otherwise, place it at the bottom of your deck.",
            "【メイン】≪デジバースト1≫（このデジモンの進化元を、選んで1枚破棄することで、以下の効果を発揮する）・自分のデッキの上から1枚オープンする。そのカードが緑のデジモンカードなら手札に加える。残ったカードはデッキの下に戻す。",
            "【主要】《數碼爆裂1》（選擇並廢除1張此數碼寶貝的進化元卡，發揮以下的效果）・從我方卡組最上面翻開1張卡片。若是綠色的數碼寶貝卡則將其加入手牌。其餘卡片放回卡組下面。",
            "【主要】≪数码爆裂1≫（可选择并丢弃此数码宝贝的1张进化源，并发动以下效果）\n・翻开我方卡组最上方的1张卡牌。若翻开的卡牌为绿色数码宝贝卡牌时将其加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid
                    .clone()
                    .clone()
                    .is_some_and(|me| trashable_digivolution_card_count(ctx, me) >= 1)
            })),
            stages: &EffectStage::By(MAIN_BURST),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static GREEN_DGM: CardDef = CardDef {
        number: "T-GD",
        name: "GreenDgm",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_DGM: CardDef = CardDef {
        number: "T-RD",
        name: "RedDgm",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Top card is a green Digimon → trashed 1 digivolution card AND added the revealed green Digimon.
    #[test]
    fn green_top_added_to_hand() {
        let reg = Registry::new(vec![&CARD, &UNDER, &GREEN_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack(1, &["T-UND", "BT5-046"]));
        g.players[0].deck = vec!["T-GD".into()]; // top = last
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // burst gate
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["BT5-046".to_string()],
            "burst-cost trashed"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GD"),
            "green Digimon added to hand"
        );
    }

    // Top card is a red Digimon → it goes to the bottom of the deck (not the hand).
    #[test]
    fn non_green_top_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &UNDER, &RED_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack(1, &["T-UND", "BT5-046"]));
        g.players[0].deck = vec!["T-RD".into(), "T-RD".into()]; // top = last
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // burst gate
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-RD"),
            "red top NOT added to hand"
        );
        assert_eq!(
            c.players[0].deck.first().map(|s| s.as_str()),
            Some("T-RD"),
            "revealed top to bottom"
        );
    }

    // §15-7-4: declining the burst gate trashes no digivolution card and reveals nothing.
    #[test]
    fn declining_the_burst_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &UNDER, &GREEN_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack(1, &["T-UND", "BT5-046"]));
        g.players[0].deck = vec!["T-GD".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack().len(),
            2,
            "no digivolution card was trashed"
        );
        assert!(c.players[0].hand.is_empty(), "nothing added to hand");
        assert_eq!(c.players[0].deck.len(), 1, "the deck is untouched");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the [Main] is still declarable"
        );
    }
}
