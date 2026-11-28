//! BT25-048 Bearmon（ベアモン） — Digimon / Green / Lv.3 / DP 2000 / play 3 / Rookie / Vaccine /
//!   [Beast]/[Iliad]/[TS].
//! Digivolve: Green Lv.2: Cost 0 / Black Lv.2: Cost 0 (printed dual-colour line).
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a green [TS] trait Digimon card, reduce
//!     the cost by 1.
//! [Inherited] [All Turns] [Once Per Turn] When this Digimon wins a battle, ＜Draw 1＞.
//! [Security] (none)
//! JA: 【自分のターン】このデジモンが特徴「TS」を持つ緑のデジモンカードに進化するとき、
//!     支払うコスト-1。
//!     【お互いのターン】[ターン1回]このデジモンがバトルに勝ったとき、≪1ドロー≫。
//! Q&A: Q6316 — does NOT trigger in the breeding area (gated below). Q6317 — triggers when the
//!     battle is won (loser deleted, then the effect activates). Q6318 — a Security-Digimon
//!     battle win ALSO triggers it. Q6319 — simultaneous with the loser's on-deletion effects
//!     (turn player first). Q6320 — the loser's would-be-deleted/would-leave prevents go first.
//!     Q6321 — triggers EVEN IF the loser's deletion was prevented.
//!
//! - digivolve lines: the printed dual-colour "Green/Black Lv.2: Cost 0" = TWO single-colour OR
//!   lines (the recurring BT8/BT14/BT17 rule), plus the colour-free [TS] special line.
//!
//! References: Q6317-21, Q6337, §1-3-9, §13-1-8-3, §3-4-7-3, §8-1.

use crate::cards::prelude::*;

/// "into a green [TS] trait Digimon card" — the window's digivolve-INTO predicate. "green" =
/// the card's printed colour set contains green (dual-colour targets qualify).
fn into_green_ts_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Green)
        && crate::card_query::catalog::bt25_048::TRAIT_EXACT_1.matches(&d)
}

/// Inherited `[All Turns][OPT]`: when this Digimon wins a battle (at the WIN DETERMINATION —
/// a Security-Digimon battle win / a prevented loser deletion count, D1), ＜Draw 1＞ (mandatory).
fn inherited_win_draws(ctx: &Ctx) -> RunResult {
    let Event::BattleWinDetermined { winner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(winner) {
        return Ok(Outcome::Nothing); // "THIS Digimon" (defensive — the emit is subject-keyed)
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-048",
    name: "ベアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // The printed dual-colour "Green/Black Lv.2: Cost 0" line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[TS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["TS"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターン1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When this Digimon wins a battle, ＜Draw 1＞.",
            "【お互いのターン】[ターン1回]このデジモンがバトルに勝ったとき、≪1ドロー≫。",
            "【雙方回合】［每回合1次］此數碼寶貝在對戰中獲勝時，《1抽》。",
            "【双方的回合】[每回合1次]当此数码宝贝在战斗中胜利时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenBattleWinDetermined,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_win_draws(ctx),
        },
    )],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_green_ts_digimon,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A GREEN [TS] Lv.4 whose line accepts a green Lv.3 for 2 — the discount target.
    static GREEN_TS: CardDef = CardDef {
        number: "T-GTS",
        name: "Greentsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ILIAD, crate::TypeTrait::TS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A YELLOW [TS] Lv.4 (wrong colour) — no discount.
    static YELLOW_TS: CardDef = CardDef {
        number: "T-YTS",
        name: "Yellowtsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TS],
        digivolve: &[DigivolveReq {
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    // Into a GREEN [TS] Digimon card: the line's cost 2 is reduced to 1 — mandatory, no pause.
    #[test]
    fn digivolve_into_green_ts_costs_one_less() {
        let reg = Registry::new(vec![&CARD, &GREEN_TS, &YELLOW_TS, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-048"], false));
        g.players[0].hand = vec!["T-GTS".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle,
            "mandatory + cost-free — the window never pauses"
        );
        assert_eq!(e.committed().memory, 10 - 1, "paid 2 − 1 = 1");
    }

    // Into a non-green [TS] card: the window never opens — the full line cost is paid.
    #[test]
    fn non_green_target_pays_full_cost() {
        let reg = Registry::new(vec![&CARD, &GREEN_TS, &YELLOW_TS, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-048"], false));
        g.players[0].hand = vec!["T-YTS".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 10 - 2, "no discount — full 2 paid");
    }

    // Inherited win-battle draw: Bearmon buried under a surviving winner → ＜Draw 1＞ on the win.
    #[test]
    fn inherited_win_battle_draws() {
        let reg = Registry::new(vec![&CARD, &FILL, &FOE]);
        let mut g = base();
        // Bearmon buried under a bigger host — the winner survives and carries the box.
        g.players[0]
            .battle
            .push(inst(1, &["BT25-048", "T-FILL"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(5, &["T-FOE"], true)); // suspended 1000-DP target
        g.players[1].battle.push(inst(6, &["T-FOE"], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(5),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 5),
            "the battle was won"
        );
        assert_eq!(c.players[0].hand.len(), 1, "＜Draw 1＞ fired on the win");
        assert_eq!(c.players[0].deck.len(), 2);
    }
}
