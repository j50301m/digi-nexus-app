//! BT4-074 Darkdramon（ダークドラモン） — Black Digimon, Lv.6, DP 11000, play cost 13, Mega, [Cyborg]/[D-Brigade], Virus.
//! Digivolve: cost 3 from a Lv.5 Black.
//! Effect: ＜Rush＞ (This Digimon can attack the turn it comes into play.)
//!         [On Play] Return up to 5 Digimon cards with [D-Brigade] in their types from your trash to
//!         the top of your deck in any order, and for each card you return this way, gain 2 memory.
//! Inherited: (none)
//! Security: (none)
//! JA effect: ≪速攻≫（このデジモンは登場したターンでもアタックできる）【登場時】自分のトラッシュから、
//!            特徴に「D-ブリガード」を持つデジモンカード5枚までを、好きな順番でデッキの上に戻すことで、
//!            戻したカード1枚ごとにメモリーを+2する。
//!
//! - ＜Rush＞: printed `Property::Rush` icon (§16-15).
//! - `[On Play]` (M5): "up to 5" is a mass pick (min 0, no yes/no gate, decision-UX rule) over the
//!   controller's TRASH Digimon cards with the [D-Brigade] trait. Returns the chosen cards to the
//!   deck TOP (`Op::ReturnTrashToDeck`, keyed by original trash indices) and gains 2 memory PER
//!   card returned (`GainMemory { delta: 2*N }`). No matching trash card ⇒ the pick is skipped.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_074::RETURN_PICK;

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: false,
        accept: |d| {
            d.printed_card_type() == CardType::Digimon
                && crate::card_query::catalog::bt4_074::TRAIT_EXACT_1.matches(&d)
        },
        count: CostCardCount::UpTo(5),
        prompt: &RETURN_PICK,
        position: CostPlacementPosition::Top,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let p = ctx.controller;
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let applied = paid.applied();
        {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 2 * applied.count(0) as i32,
            }]))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT4-074",
    name: "ダークドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(13),
    form: Form::Mega,
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::D_BRIGADE],
    properties: &[Property::Rush],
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
            "[On Play] Return up to 5 Digimon cards with [D-Brigade] in their types from your trash to the top of your deck in any order, and for each card you return this way, gain 2 memory.",
            "【登場時】自分のトラッシュから、特徴に「D-ブリガード」を持つデジモンカード5枚までを、好きな順番でデッキの上に戻すことで、戻したカード1枚ごとにメモリーを+2する。",
            "【登場時】從我方廢卡區中，將至多5張擁有「D-旅團」特徵的數碼寶貝依任意順序放回卡組上面，每放回1張卡片記憶體+2。",
            "【登场时】可从我方的废弃区中，将最多5张拥有“D-旅团”特征的数码宝贝卡牌自选顺序放回到卡组最上方，每放回1张卡牌内存值+2。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DBRIG: CardDef = CardDef {
        number: "T-DBR",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play]: return 2 [D-Brigade] cards from trash to deck top → +4 memory; a non-[D-Brigade]
    // trash card is not eligible.
    #[test]
    fn on_play_returns_dbrigade_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &DBRIG, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // pay 13, then return two cards to gain 4
        g.next_iid = 20;
        g.players[0].hand = vec!["BT4-074".into()];
        g.players[0].trash = vec!["T-DBR".into(), "T-PLN".into(), "T-DBR".into()]; // idx 0,2 eligible
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::PlayFromHand { player: 0, idx: 0 })
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(
                &mut e,
                Action::PlayFromHand { player: 0, idx: 0 }
            ),
            StepResult::AwaitDecision
        );
        // Pick both eligible candidates (positions 0 and 1 of the 2-candidate list).
        assert_eq!(
            crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        // Both D-Brigade cards left the trash; the non-eligible filler stays.
        assert_eq!(c.players[0].trash, vec!["T-PLN".to_string()]);
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-DBR").count(),
            2
        );
        // Pay 13 from 10, then gain 4 for the two actually returned cards.
        assert_eq!(c.memory, 1);
    }
}
