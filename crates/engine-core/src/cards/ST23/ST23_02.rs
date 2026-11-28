//! ST23-02 Liollmon（レオルモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Holy Beast]
//! [Glowing Dawn][BEATBREAK], Vaccine.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[Glowing Dawn] trait: Cost 0
//!         [Your Turn] When this Digimon would digivolve into a Digimon card with the
//!         [Glowing Dawn] trait, reduce the cost by 1.
//! Inherited: ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top
//!            security card, it isn't deleted.)
//! Security: (none)
//! JA effect: [特殊進化] 〔進化〕特徴「グローイングドーン」を持つLv.2:コスト0
//!            【自分のターン】このデジモンが特徴「グローイングドーン」を持つデジモンカードに
//!            進化するとき、支払うコスト-1。
//! JA inherited: ≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から
//!               1枚破棄することで、消滅しない）

use crate::cards::prelude::*;

/// "into a Digimon card with the [Glowing Dawn] trait" — the cost-cut predicate over the
/// digivolve-INTO hand card.
fn into_gd_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && glowing_dawn(&d, &crate::card_query::catalog::st23_02::TRAIT_EXACT_1)
}

pub static CARD: CardDef = CardDef {
    number: "ST23-02",
    name: "レオルモン",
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
        // [Special Digivolution Condition]: Lv.2 w/[Glowing Dawn] trait: Cost 0 (colourless).
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["グローイングドーン"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_gd_digimon,
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Glowing Dawn] Lv.4 hand card (printed line: yellow Lv.3, cost 3) — discounted to 2.
    static GD4: CardDef = CardDef {
        number: "T-GD4",
        name: "GDFourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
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
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // The same line WITHOUT the trait — full cost.
    static NGD4: CardDef = CardDef {
        number: "T-NGD4",
        name: "Plainfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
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
    // A GREEN Lv.2 with the [Glowing Dawn] trait — only the trait line accepts it.
    static GGD2: CardDef = CardDef {
        number: "T-GGD2",
        name: "GreenGDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // A green Lv.2 WITHOUT the trait — neither line accepts it (wrong colour, no trait).
    static G2: CardDef = CardDef {
        number: "T-G2",
        name: "Greentwomon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };
    static UP4: CardDef = CardDef {
        number: "T-UP4",
        name: "Upfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
        Registry::new(vec![&CARD, &GD4, &NGD4, &GGD2, &G2, &UP4, &FILLER])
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

    // [Your Turn] declarative cost mod: digivolving THIS top into a [Glowing Dawn] Digimon
    // pays the printed line (3) − 1 = 2.
    #[test]
    fn digivolve_into_gd_costs_one_less() {
        let reg = registry();
        let g = game(&["ST23-02"], &["T-GD4"]);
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
            Some("T-GD4")
        );
    }

    // Digivolving into a card WITHOUT the trait pays the full printed cost.
    #[test]
    fn no_discount_into_non_gd() {
        let reg = registry();
        let g = game(&["ST23-02"], &["T-NGD4"]);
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

    // The [Special Digivolution Condition] trait line is the cross-colour entry: Liollmon
    // digivolves onto a GREEN Lv.2 [Glowing Dawn] for 0 — and NOT onto a traitless green Lv.2
    // (the standard line wants yellow, the trait line wants [Glowing Dawn]).
    #[test]
    fn trait_line_accepts_cross_colour_gd_base_only() {
        let reg = registry();
        let g = game(&["T-GGD2"], &["ST23-02"]);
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
            vec!["T-GGD2", "ST23-02"],
            "the trait line accepted the cross-colour base"
        );
        assert_eq!(c.memory, 10, "trait line cost 0");

        let g2 = game(&["T-G2"], &["ST23-02"]);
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
            vec!["T-G2"],
            "no line accepts a traitless green Lv.2 — no-op"
        );
        assert_eq!(c2.memory, 10, "nothing paid");
    }

    // ＜Barrier＞ is INHERITED-only: granted to the host while ST23-02 is a digivolution
    // card; ST23-02 as the battle-area TOP has no Barrier (the printed side has no icon).
    #[test]
    fn barrier_is_inherited_only() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["ST23-02", "T-UP4"]));
        g.players[0].battle.push(inst(2, &["ST23-02"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "the host gains the inherited ＜Barrier＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Barrier),
            "no Barrier as the top card"
        );
    }
}
