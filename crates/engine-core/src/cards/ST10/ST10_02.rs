//! ST10-02 Salamon（プロットモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mammal], Vaccine.
//! Digivolve: cost 0 from a Lv.2 Yellow OR Purple.
//! Effect: (none)
//! Inherited: [End of Your Turn] You may DNA digivolve this Digimon and one of your other
//!            Digimon in play into a Digimon card in your hand by paying its DNA digivolve cost.
//! Security: (none)
//!
//! The inherited `[End of Your Turn]` granted DNA digivolution is identical to ST9-08 Wormmon's;
//! both reuse the shared `cards::common::end_of_turn_granted_dna` body (do not re-implement).
//! The data's single `colors:[yellow,purple]` digivolve line is encoded as two alternative
//! `DigivolveReq` lines (a Yellow line + a Purple line) — the established convention, see
//! ST9_05.rs (`colors:[blue,green]` → Blue line + Green line).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST10-02",
    name: "プロットモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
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
        DigivolveReq {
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

    // The host that Salamon sits under (a yellow Lv.4 — a DNA source).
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
    static PURPLE4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A DNA-capable Lv.5 hand card (yellow Lv.4 + purple Lv.4, cost 0).
    static DNAMON: CardDef = CardDef {
        number: "T-DNA",
        name: "Dnamon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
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
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn end_of_turn_offers_a_dna_digivolve() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &PURPLE4, &DNAMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0; // §6-6-4: turn end is postponed (stays p0), so we can observe the result
        g.next_iid = 100; // the DNA-merged instance must not reuse a manual source iid
        // Salamon (iid 1) sits under a yellow Lv.4 host; a purple Lv.4 is the other source (iid 2).
        g.players[0].battle.push(stack_of(1, &["ST10-02", "T-Y4"]));
        g.players[0].battle.push(stack_of(2, &["T-P4"]));
        g.players[0].hand = vec!["T-DNA".into()]; // DNA-capable target
        g.players[0].deck = vec!["T-FILL".into()]; // §8-2-3 draw
        let mut e = Engine::new(g, &reg);
        // AdvancePhase offers the target and both DNA materials in one optional choice.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        // The ONE DNA window: [target, host top (fixed slot), the other source].
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        // Both sources were consumed into a single new Dnamon (host iid 1 + iid 2 gone).
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DNA"))
            .expect("DNA-digivolved Dnamon on the field");
        // The merged stack carries Salamon (a digivolution card of the new Digimon).
        assert!(dna.stack().iter().any(|c| c == "ST10-02"));
        assert!(dna.stack().iter().any(|c| c == "T-P4")); // the other source's card too
        assert!(!c.players[0].hand.iter().any(|x| x == "T-DNA")); // left the hand
    }
}
