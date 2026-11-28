//! ST9-08 Wormmon（ワームモン） — Green Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Larva], Free.
//! Digivolve: cost 0 from a Lv.2 Green or Blue.
//! Effect: (none)
//! Inherited: [End of Your Turn] You may DNA digivolve this Digimon and one of your other
//!            Digimon in play into a Digimon card in your hand by paying its DNA digivolve cost.
//! Security: (none)
//!
//! C: a granted DNA digivolution offered at end of your turn. As an inherited effect, "this
//! Digimon" is the carrying Digimon (`self_iid`). The player may combine it with one other
//! friendly Digimon into a DNA-capable hand card, paying its `DnaReq` cost — emitted as
//! `Op::DnaDigivolve`, which the engine re-validates (no-op if the chosen pair doesn't satisfy
//! the card's `[DNA Digivolve]` requirement). The effect only pre-filters to DNA-capable hand
//! cards and other friendly Digimon — it does NOT re-implement the requirement match.

use crate::cards::prelude::*;

// Inherited `[End of Your Turn]` DNA-digivolve, shared with ST10-02 / ST10-04 via the single
// `cards::common::end_of_turn_granted_dna` body.

pub static CARD: CardDef = CardDef {
    number: "ST9-08",
    name: "ワームモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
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
        },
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
    ],
    traits: &[crate::TypeTrait::LARVA],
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

    // The host that Wormmon sits under (a green Lv.4 — a DNA source).
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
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
    // A DNA-capable Lv.5 hand card (blue Lv.4 + green Lv.4, cost 0).
    static PAIL: CardDef = CardDef {
        number: "T-PAIL",
        name: "Pailmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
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
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn end_of_turn_offers_a_dna_digivolve() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &BLUE4, &PAIL, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0; // §6-6-4: turn end is postponed (stays p0), so we can observe the result
        g.next_iid = 100; // the DNA-merged instance must not reuse a manual source iid
        // Wormmon (iid 1) sits under a green Lv.4 host; a blue Lv.4 is the other source (iid 2).
        g.players[0].battle.push(stack_of(1, &["ST9-08", "T-G4"]));
        g.players[0].battle.push(stack_of(2, &["T-B4"]));
        g.players[0].hand = vec!["T-PAIL".into()]; // DNA-capable target
        g.players[0].deck = vec!["T-FILL".into()]; // §8-2-3 draw
        let mut e = Engine::new(g, &reg);
        // AdvancePhase fires [End of Your Turn]; the granted DNA digivolve asks yes/no first.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        // Say yes; then the ONE DNA window — options [T-PAIL (target), host top T-G4 (the
        // fixed slot), T-B4 (the other source)] — answered with one grouped pick.

        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        // Both sources were consumed into a single new Pailmon (host iid 1 + iid 2 gone).
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-PAIL"))
            .expect("DNA-digivolved Pailmon on the field");
        // The merged stack carries Wormmon (a digivolution card of the new Digimon).
        assert!(dna.stack().iter().any(|c| c == "ST9-08"));
        assert!(dna.stack().iter().any(|c| c == "T-B4")); // the other source's card too
        assert!(!c.players[0].hand.iter().any(|x| x == "T-PAIL")); // left the hand
    }

    #[test]
    fn declining_does_nothing() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &BLUE4, &PAIL, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["ST9-08", "T-G4"]));
        g.players[0].battle.push(stack_of(2, &["T-B4"]));
        g.players[0].hand = vec!["T-PAIL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1)); // unchanged
        assert!(c.players[0].battle.iter().any(|i| i.iid == 2));
        assert!(c.players[0].hand.iter().any(|x| x == "T-PAIL"));
    }
}
