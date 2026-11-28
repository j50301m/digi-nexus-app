//! BT18-085 Zanbamon（ザンバモン） — Digimon / Purple / Lv.6 / DP 12000 / play cost 12 / Mega / Virus / [Wizard].
//! Digivolve: Purple Lv.5: Cost 4.
//! Effect: When any of your Digimon would digivolve into this card, reduce the digivolution cost by 1
//!           for each color in your opponent's trash.
//!         [Your Turn] For every 2 colors in your opponent's trash, this Digimon gains ＜Security A.
//!           +1＞ and gets +2000 DP.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// Distinct PRINTED colours among the cards in `player`'s trash.
fn trash_colors<'g>(
    game: impl BoardRead<'g>,
    registry: impl RegistryRead<'g>,
    player: Pid,
) -> Vec<Color> {
    let registry = registry.read_registry();

    let mut colors: Vec<Color> = Vec::new();
    for c in game.trash(player) {
        if let Some(d) = registry.get(c) {
            for col in d.printed_colors() {
                if !colors.contains(col) {
                    colors.push(*col);
                }
            }
        }
    }
    colors
}

/// `When::WouldDigivolve`: when one of YOUR Digimon would digivolve into THIS card, reduce the cost by
/// 1 per distinct colour in the opponent's trash.
fn would_digivolve_reduce(ctx: &IncomingDigivolutionCtx) -> RunResult {
    if !your_digimon_is_digivolving(ctx) {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    let n = trash_colors(ctx.game, ctx.registry, opp).len() as i32;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(n)))
}
pub static CARD: CardDef = CardDef {
    number: "BT18-085",
    name: "ザンバモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-registration-0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: None,
        text: PromptText::new(
            "When any of your Digimon would digivolve into this card, reduce the digivolution cost by 1 for each color in your opponent's trash.",
            "自分のデジモンがこのカードに進化するとき、相手のトラッシュのカードの色1色ごとに、支払う進化コスト-1。",
            "我方數碼寶貝進化成這張卡片時，對方廢卡區的卡片每有1種顏色，耗費進化消耗值-1。",
            "当我方的数码宝贝将要进化成此卡牌时，对方废弃区中的卡牌每有1种颜色，需支付的进化费用-1。",
        ),
    }],
    effects: &[Effect::incoming_digivolution(IncomingDigivolutionBox {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| would_digivolve_reduce(ctx),
    })],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_colors(&trash_colors(pctx.game, pctx.registry, 1 - pctx.controller))
                    .pairs()
                    .nonzero()
            },
            grants: &[
                CountedModifier::SecurityAttack(1),
                CountedModifier::Dp(2000),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN: CardDef = CardDef {
        number: "T-GREEN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YELLOW: CardDef = CardDef {
        number: "T-YELLOW",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: 4 distinct opp-trash colours → 2 pairs → +SecA.2 and +4000 DP.
    #[test]
    fn your_turn_grants_per_two_trash_colors() {
        let reg = Registry::new(vec![&CARD, &RED, &BLUE, &GREEN, &YELLOW]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-085"]));
        g.players[1].trash = vec![
            "T-RED".into(),
            "T-BLUE".into(),
            "T-GREEN".into(),
            "T-YELLOW".into(),
        ];
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000 + 4000,
            "2 pairs → +4000 DP"
        );
        // SecurityAttack value sums to +2 (the security_check_count reads it via collect_modifiers).
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Keyword(Property::SecurityAttack(2))),
            "2 pairs → ＜Security A. +2＞"
        );
        // On the OPPONENT's turn the [Your Turn] grant is off.
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "no buff on the opponent's turn"
        );
    }

    // [Your Turn]: only 1 colour in opp trash → 0 pairs → no grant.
    #[test]
    fn one_color_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-085"]));
        g.players[1].trash = vec!["T-RED".into(), "T-RED".into()]; // 1 distinct colour
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "1 colour < 2 → no DP buff"
        );
    }

    // WouldDigivolve: reduce cost by 1 per distinct opp-trash colour when digivolving into Zanbamon.
    // The proof is the memory PAID, not that the digivolve happened — a digivolve is legal at any
    // memory (§6-5: memory simply crosses over), so "it went through" would pass unreduced too.
    #[test]
    fn would_digivolve_reduces_cost_per_trash_color() {
        let reg = Registry::new(vec![&CARD, &SRC, &RED, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // a purple Lv.5 source
        g.players[0].hand = vec!["BT18-085".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        // 2 distinct colours in the opponent's trash → cost reduced by 2 (4 → 2).
        g.players[1].trash = vec!["T-RED".into(), "T-BLUE".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-085"),
            "Zanbamon is now the top card"
        );
        assert_eq!(c.memory, 4, "cost 4 − 2 colours = 2 paid (6 → 4)");
    }

    // Same board with an EMPTY opponent trash: 0 colours → no reduction → the full cost 4 is paid.
    #[test]
    fn would_digivolve_no_reduction_without_trash_colors() {
        let reg = Registry::new(vec![&CARD, &SRC, &RED, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT18-085".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 2, "no colours → full cost 4 (6 → 2)");
    }
}
