//! ST24-08 Lalamon（ララモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Vegetation]
//! [DATA SQUAD], Data.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[DATA SQUAD] trait: Cost 0
//!         [Your Turn] When this Digimon would digivolve into a Digimon card with the
//!         [DATA SQUAD] trait, reduce the cost by 1.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//! JA effect: [特殊進化] 〔進化〕特徴「セイバーズ」を持つLv.2:コスト0
//!            【自分のターン】このデジモンが特徴「セイバーズ」を持つデジモンカードに
//!            進化するとき、支払うコスト-1。
//! JA inherited: 【お互いのターン】このデジモンをDP+1000。

use crate::cards::prelude::*;

/// "into a Digimon card with the [DATA SQUAD] trait" — the cost-cut predicate over the
/// digivolve-INTO hand card.
fn into_ds_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::st24_08::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "ST24-08",
    name: "ララモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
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
        // [Special Digivolution Condition]: Lv.2 w/[DATA SQUAD] trait: Cost 0 (colourless).
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["セイバーズ"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::DATA_SQUAD],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_ds_digimon,
    }],
    persistent: &[Persistent {
        // [Inherited] [All Turns] This Digimon gets +1000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [DATA SQUAD] Lv.4 hand card (printed line: green Lv.3, cost 3) — discounted to 2.
    static DS4: CardDef = CardDef {
        number: "T-DS4",
        name: "DSFourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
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
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // The same line WITHOUT the trait — full cost.
    static NDS4: CardDef = CardDef {
        number: "T-NDS4",
        name: "Plainfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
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
        ..CardDef::EMPTY
    };
    // A PURPLE Lv.2 with the [DATA SQUAD] trait — only the trait line accepts it.
    static PDS2: CardDef = CardDef {
        number: "T-PDS2",
        name: "PurpleDSmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A purple Lv.2 WITHOUT the trait — neither line accepts it.
    static P2: CardDef = CardDef {
        number: "T-P2",
        name: "Purpletwomon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };
    // A Lv.4 green top for the inherited-DP test.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &DS4, &NDS4, &PDS2, &P2, &TOP, &FILLER])
    }

    fn game(source: &[&str], hand: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, source)];
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g
    }

    // [Your Turn] declarative cost mod: digivolving THIS top into a [DATA SQUAD] Digimon
    // pays the printed line (3) − 1 = 2.
    #[test]
    fn digivolve_into_ds_costs_one_less() {
        let reg = registry();
        let g = game(&["ST24-08"], &["T-DS4"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle // one qualifying (discounted) line ⇒ forced
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "paid 3 − 1 = 2");
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-DS4")
        );
    }

    // Digivolving into a card WITHOUT the trait pays the full printed cost.
    #[test]
    fn no_discount_into_non_ds() {
        let reg = registry();
        let g = game(&["ST24-08"], &["T-NDS4"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 10 - 3, "full cost 3, no discount");
    }

    // The [Special Digivolution Condition] trait line is the cross-colour entry: Lalamon
    // digivolves onto a PURPLE Lv.2 [DATA SQUAD] for 0 — and NOT onto a traitless purple
    // Lv.2 (the standard line wants green, the trait line wants [DATA SQUAD]).
    #[test]
    fn trait_line_accepts_cross_colour_ds_base_only() {
        let reg = registry();
        let g = game(&["T-PDS2"], &["ST24-08"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["T-PDS2", "ST24-08"],
            "the trait line accepted the cross-colour base"
        );
        assert_eq!(c.memory, 10, "trait line cost 0");

        let g2 = game(&["T-P2"], &["ST24-08"]);
        let mut e2 = Engine::new(g2, &reg);
        assert_eq!(
            e2.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c2 = e2.committed();
        assert_eq!(
            c2.players[0].battle[0].stack(),
            vec!["T-P2"],
            "no line accepts a traitless purple Lv.2 — no-op"
        );
        assert_eq!(c2.memory, 10, "nothing paid");
    }

    // Inherited [All Turns] +1000 DP: granted to the host on BOTH turns (ja 【お互いの
    // ターン】); Lalamon as the battle-area TOP grants nothing (the printed side has no DP
    // box effect).
    #[test]
    fn inherited_dp_applies_on_both_turns() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["ST24-08", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["ST24-08"]));
        g.turn = 0;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "4000 + 1000 (yours)"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            2000,
            "no self-buff as top"
        );
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "4000 + 1000 (opponent's turn too — [All Turns])"
        );
    }
}
