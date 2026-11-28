//! BT8-020 Patamon（パタモン） — Blue Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Mammal], Data.
//! Digivolve: Blue Lv.2: Cost 0 / Yellow Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [End of Your Turn] You may DNA digivolve this Digimon and one of your other Digimon
//!            in play into a Digimon card in your hand by paying its DNA digivolve cost.
//! Security: (none)
//!
//! Inherited `[End of Your Turn]` granted DNA digivolution — the SAME box printed on ST9-08
//! Wormmon / ST10-02 / ST10-04, authored once in `common::end_of_turn_granted_dna`. As an
//! inherited effect "this Digimon" = the carrying instance (`self_iid`); the player may combine
//! it with one OTHER friendly Digimon into a DNA-capable hand card, paying its `DnaReq` cost
//! (Q1708: resolves at the end of YOUR turn, before it becomes the opponent's). Q1709/Q1710: the
//! digivolution requirements are NOT ignored — the helper pre-filters to DNA-capable hand cards
//! (`!d.dna.is_empty()`) and `Op::DnaDigivolve` re-validates the chosen pair, so an illegal pair
//! is a no-op (the §[DNA Digivolve] match is never bypassed).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-020",
    name: "パタモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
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
        },
        DigivolveReq {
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
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[End of Your Turn]",
            "【自分のターン終了時】",
            "【我方回合結束時】",
            "【我方的回合结束时】",
        )),
        text: PromptText::new(
            "[End of Your Turn] You may DNA digivolve this Digimon and one of your other Digimon in play into a Digimon card in your hand by paying its DNA digivolve cost.",
            "【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにコストを支払ってジョグレス進化できる。",
            "【我方回合結束時】使用此數碼寶貝和我方其他數碼寶貝，耗費消耗值即可合體進化成手牌中的數碼寶貝卡。",
            "【我方的回合结束时】可以支付费用，将此数码宝贝和我方的其它数码宝贝合步进化成手牌中的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| end_of_turn_granted_dna(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The blue Lv.4 host Patamon sits under (a DNA source).
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static YELLOW4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A DNA-capable Lv.5 hand card (blue Lv.4 + yellow Lv.4, cost 0) — Silphymon-shaped.
    static DNAMON: CardDef = CardDef {
        number: "T-DNA",
        name: "Dnamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn end_of_turn_offers_a_dna_digivolve() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &YELLOW4, &DNAMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0; // §6-6-4: turn end is postponed (stays p0), so we can observe the result
        g.next_iid = 100; // the DNA-merged instance must not reuse a manual source iid
        // Patamon (iid 1) sits under a blue Lv.4 host; a yellow Lv.4 is the other source (iid 2).
        g.players[0].battle.push(stack_of(1, &["BT8-020", "T-B4"]));
        g.players[0].battle.push(stack_of(2, &["T-Y4"]));
        g.players[0].hand = vec!["T-DNA".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        // The ONE DNA window: [target, host top (fixed slot), the other source].

        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        // Both sources merged into the new Dnamon; Patamon rides along as a digivolution card.
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DNA"))
            .expect("DNA-digivolved Dnamon on the field");
        assert!(dna.stack().iter().any(|c| c == "BT8-020"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-DNA"));
    }

    #[test]
    fn declining_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &YELLOW4, &DNAMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["BT8-020", "T-B4"]));
        g.players[0].battle.push(stack_of(2, &["T-Y4"]));
        g.players[0].hand = vec!["T-DNA".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1)); // unchanged
        assert!(c.players[0].hand.iter().any(|x| x == "T-DNA"));
    }
}
