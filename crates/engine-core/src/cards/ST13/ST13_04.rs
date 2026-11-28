//! ST13-04 Duramon（デュラモン） — Red Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Weapon]/[Legend-Arms],
//! Vaccine.
//! Digivolve: cost 3 from a Lv.4 Red OR Black.
//! Effect: [Your Turn] When this Digimon would digivolve into a card in your hand that's black or
//!         has [Legend-Arms] in its traits, reduce the digivolution cost by 1.
//! Inherited: [End of Your Turn] You may DNA digivolve this Digimon and one of your other Digimon
//!            in play into a Digimon card in your hand for its DNA digivolve cost.
//! Security: (none)
//!
//! - The `[Your Turn]` cost cut is the `digivolve_cost_mods` mechanism (a discount on the SOURCE's
//!   top card, applied inside `Sim::digivolve_costs`); `applies` runs on the TARGET hand card —
//!   black colour OR [Legend-Arms] trait (`common::black_or_legend_arms`). Sibling: ST10-04.
//! - The inherited `[End of Your Turn]` DNA digivolve reuses `common::end_of_turn_granted_dna`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST13-04",
    name: "デュラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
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
        },
        DigivolveReq {
            colors: &[Color::Black],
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
        },
    ],
    traits: &[crate::TypeTrait::WEAPON, crate::TypeTrait::LEGEND_ARMS],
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
            "[End of Your Turn] You may DNA digivolve this Digimon and one of your other Digimon in play into a Digimon card in your hand for its DNA digivolve cost.",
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
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: Some(DigivolveOrigin::Hand),
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: |d| black_or_legend_arms(&d, &crate::card_query::catalog::st13_04::TRAIT_EXACT_1),
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A black Lv.6 to digivolve onto Duramon (target is black → discounted by 1). Its digivolve
    // req accepts a RED Lv.5 source so Duramon (red Lv.5) is a legal base.
    static BLACK6: CardDef = CardDef {
        number: "T-BLACK6",
        name: "Black6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A red NON-black, non-Legend-Arms Lv.6 (no discount).
    static RED6: CardDef = CardDef {
        number: "T-RED6",
        name: "Red6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn digivolve_memory_delta(target: &str) -> i32 {
        let reg = Registry::new(vec![&CARD, &BLACK6, &RED6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["ST13-04"])); // Duramon is the source (top)
        g.players[0].hand = vec![target.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        10 - e.committed().memory
    }

    #[test]
    fn black_target_is_discounted_by_one() {
        // Black6 digivolve cost 4 − 1 (Duramon's [Your Turn] discount) = 3 paid.
        assert_eq!(digivolve_memory_delta("T-BLACK6"), 3);
    }

    #[test]
    fn non_black_non_legend_arms_target_is_not_discounted() {
        // Red6 (no black / no Legend-Arms) → full cost 4.
        assert_eq!(digivolve_memory_delta("T-RED6"), 4);
    }

    // ── The inherited `[End of Your Turn]` granted DNA digivolve ──

    /// The host Duramon sits under: a red Lv.6, the left DNA source.
    static RED6_HOST: CardDef = CardDef {
        number: "T-R6H",
        name: "Red6Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    /// The other friendly Digimon — the right DNA source.
    static BLACK4: CardDef = CardDef {
        number: "T-B4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    /// The DNA-capable hand card the pair merges into (cost 0 — memory stays observable).
    static DNAMON: CardDef = CardDef {
        number: "T-DNA",
        name: "Dnamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(14),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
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
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    /// Inherited box: at the end of p0's turn Duramon (a digivolution card) offers to DNA
    /// digivolve its host and one other friendly Digimon into a hand card.
    #[test]
    fn inherited_end_of_turn_dna_digivolves_host_and_partner() {
        let reg = Registry::new(vec![&CARD, &RED6_HOST, &BLACK4, &DNAMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0; // §6-6-4: the handover is postponed, so the result stays observable
        g.next_iid = 100; // the merged instance must not reuse a source iid
        g.players[0].battle.push(stack_of(1, &["ST13-04", "T-R6H"]));
        g.players[0].battle.push(stack_of(2, &["T-B4"]));
        g.players[0].hand = vec!["T-DNA".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-2-3 draw
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            // The activation gate, then the single window: target + host + partner.
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1, 2,
            ]))))],
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DNA"))
            .expect("the DNA-digivolved Digimon is on the field");
        assert!(dna.stack().iter().any(|c| c == "ST13-04"));
        assert!(dna.stack().iter().any(|c| c == "T-B4"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-DNA"));
    }

    /// Declining the gate leaves both Digimon exactly where they were.
    #[test]
    fn inherited_end_of_turn_dna_can_be_declined() {
        let reg = Registry::new(vec![&CARD, &RED6_HOST, &BLACK4, &DNAMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["ST13-04", "T-R6H"]));
        g.players[0].battle.push(stack_of(2, &["T-B4"]));
        g.players[0].hand = vec!["T-DNA".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[Answer::Bool(false)]);
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(c.players[0].battle.iter().any(|i| i.iid == 2));
        assert!(c.players[0].hand.iter().any(|x| x == "T-DNA"));
    }
}
