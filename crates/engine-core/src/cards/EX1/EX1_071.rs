//! EX1-071 Win Rate: 60%! Q3258–Q3264: match the digivolving Digimon's colours.
//! For DNA, either source's colour qualifies; breeding is excluded.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_071::WINDOW_GATE;
use crate::decision::prompt::catalog::ex1_071::WINDOW_PICK;

static MAIN: EffectStage = EffectStage::NextDigivolution(&NextDigivolutionCost {
    clause: CostClauseId::By(0),
    color: None,
    reduce: 4,
    gate: &WINDOW_GATE,
    pick: &WINDOW_PICK,
    cost: DigisorptionCost::TrashHandDigimonMatchingColor,
});

pub static CARD: CardDef = CardDef {
    number: "EX1-071",
    name: "しょうりつ60％！",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(2),
    color_waiver: Some(tamer_color_waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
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
                "[Main] The next time one of your Digimon digivolves this turn, you may trash 1 Digimon card in your hand of the same color as the digivolving Digimon to reduce the memory cost of the digivolution by 4.",
                "【メイン】このターンの間、次に自分のデジモンが進化するとき、自分の手札から、進化するデジモンと同じ色のデジモンカード1枚を破棄することで、支払う進化コストを-4する。",
                "【主要】此回合內，我方要進化數碼寶貝時，從我方手牌中，廢除1張和進化的數碼寶貝顏色相同的數碼寶貝卡，耗費進化消耗值-4。",
                "【主要】本回合中，当下次我方的数码宝贝将要进化时，可从我方的手牌中丢弃1张与将要进化的数码宝贝颜色相同的数码宝贝卡牌，并使需支付的进化费用-4。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A green Lv.3 source + a green Lv.4 hand card to digivolve into, plus a green hand card to trash.
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static INTO4: CardDef = CardDef {
        number: "T-INTO4",
        name: "Into4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 6,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static GREEN_TRASHABLE: CardDef = CardDef {
        number: "T-GREEN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    /// A second green hand Digimon, so the pick has two candidates and the chosen presented index
    /// has to map back to the right hand slot.
    static GREEN_OTHER: CardDef = CardDef {
        number: "T-GREEN2",
        name: "Green2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    /// A Tamer in play is what makes the White Option usable off-colour (§4-22 waiver).
    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Tamerman",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &SRC3,
            &INTO4,
            &GREEN_TRASHABLE,
            &GREEN_OTHER,
            &TAMER,
        ])
    }

    /// p0 controls a Tamer (the colour waiver) and a green Lv.3 to digivolve; hand holds the
    /// Option, the Lv.4 to digivolve into, and a green Digimon to pay the −4 with.
    fn window_board() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].battle.push(inst(2, &["T-TAMER"]));
        g.players[0].hand = vec![
            "EX1-071".into(),
            "T-INTO4".into(),
            "T-GREEN".into(),
            "T-GREEN2".into(),
        ];
        g.players[0].deck = vec!["T-GREEN".into()]; // §8-1-3 digivolve draw
        g
    }

    // §4-22: the White Option is usable with no White in play, because a Tamer is on the field.
    // Its [Main] registers the window; the next digivolve then trashes a matching-colour hand
    // Digimon to pay −4 (cost 6 → 2).
    #[test]
    fn use_option_then_trashes_matching_colour_card_for_minus_four() {
        let reg = reg();
        let mut e = Engine::new(window_board(), &reg);
        let before = e.committed().memory;
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert!(
            e.committed().next_digisorption_window.is_some(),
            "[Main] registered the one-shot window"
        );
        assert_eq!(e.committed().memory, before - 2, "the Option's own cost");
        // Digivolve T-SRC3 (green) → T-INTO4 (now hand idx 0), base cost 6.
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Bool(true),       // pay the −4
                Answer::Indices(vec![1]), // the SECOND green Digimon in hand
            ],
        );
        let c = e.committed();
        assert_eq!(c.memory, before - 2 - 2, "cost 6 − 4 = 2 paid");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-GREEN2"),
            "the chosen matching-colour hand card was trashed as the cost"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GREEN"),
            "the presented index mapped back to the right hand slot"
        );
        assert!(
            c.next_digisorption_window.is_none(),
            "the one-shot window was consumed"
        );
    }

    // Declining the window's gate still consumes it (single shot) and charges the full cost.
    #[test]
    fn declining_the_window_pays_the_full_cost_and_still_consumes_it() {
        let reg = reg();
        let mut e = Engine::new(window_board(), &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        let before = e.committed().memory;
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert_eq!(c.memory, before - 6, "full cost 6");
        // Only the used Option itself is in the trash — no hand Digimon was paid.
        assert_eq!(c.players[0].trash, vec!["EX1-071".to_string()]);
        assert!(c.next_digisorption_window.is_none());
    }

    // [Security]: the checked card is added to its owner's hand (§4 security effect).
    #[test]
    fn security_returns_this_card_to_owner_hand() {
        static ATK: CardDef = CardDef {
            number: "T-ATK",
            name: "Attackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-ATK"]));
        g.players[1].security = vec!["EX1-071".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.players[1].hand, vec!["EX1-071".to_string()]);
        assert!(c.players[1].security.is_empty());
        assert!(
            !c.players[1].trash.iter().any(|x| x == "EX1-071"),
            "it went to hand, not the trash"
        );
    }

    // A DNA digivolve also consumes the window; the trashed card may match EITHER source's colour
    // (Q3263 — union). Green Lv.4 + Blue Lv.4 → DNA Lv.5 (cost 5); trash a Blue card for −4 → pay 1.
    static DNA_G4: CardDef = CardDef {
        number: "T-DNAG4",
        name: "DnaG4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DNA_B4: CardDef = CardDef {
        number: "T-DNAB4",
        name: "DnaB4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DNA_INTO: CardDef = CardDef {
        number: "T-DNA5",
        name: "Dna5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            cost: 5,
        }],
        ..CardDef::EMPTY
    };
    static BLUE_TRASHABLE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    /// Off-colour for both DNA sources — never a candidate for the −4 cost.
    static RED_FILLER: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn dna_digivolve_consumes_window_union_colour() {
        let reg = Registry::new(vec![
            &CARD,
            &DNA_G4,
            &DNA_B4,
            &DNA_INTO,
            &BLUE_TRASHABLE,
            &RED_FILLER,
            &TAMER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-DNAG4"])); // green source
        g.players[0].battle.push(inst(2, &["T-DNAB4"])); // blue source
        g.players[0].battle.push(inst(3, &["T-TAMER"])); // §4-22 colour waiver
        g.players[0].hand = vec![
            "EX1-071".into(),
            "T-DNA5".into(),
            "T-RED".into(),
            "T-BLUE".into(),
        ];
        g.players[0].deck = vec!["T-BLUE".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        let before = e.committed().memory;
        // DNA digivolve sources [1,2] into T-DNA5 (now hand idx 0), base cost 5. Only T-BLUE is a
        // candidate (T-RED shares no colour with either source), so no pick pause follows the gate.
        act_scripted(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
            &[Answer::Bool(true)],
        );
        let c = e.committed();
        assert_eq!(c.memory, before - 1, "DNA cost 5 − 4 = 1 paid");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BLUE"),
            "a Blue card (matching the blue source) was trashed for the −4 (Q3263 union)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RED"),
            "the off-colour hand Digimon was never a candidate"
        );
        assert!(
            c.next_digisorption_window.is_none(),
            "the window was consumed"
        );
    }
}
