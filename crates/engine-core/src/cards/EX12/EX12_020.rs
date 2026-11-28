//! EX12-020 Gasamon（ガサモン） — Digimon / Blue / Lv.3 / DP 2000 / play 3 / Rookie / Virus /
//!   [Mollusk]/[Shambala]/[TB].
//! Digivolve: Blue Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Shambala] trait: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with the [TB] trait,
//!     reduce the cost by 1.
//! [Inherited Effect]
//!   [When Attacking] [Once Per Turn] If your hand has 7 or fewer cards, ＜Draw 1＞.
//! [Security] (none)
//! Q&A:
//!   Q6751 — the [Your Turn] effect does NOT trigger for a breeding-area digivolve (effects do
//!     not trigger in the breeding area). Upheld by the §3-4-7-3 gate inside `for_each_digivolve_cost_mod` / `Reader::digivolve_price`,
//!     so a breeding Gasamon pays the full line cost — regression-tested below.
//!
//! - inherited `[When Attacking][Once Per Turn]`: if ≤7 hand cards, ＜Draw 1＞ (mandatory, no
//!   gate; reads the LIVE hand at activation — the EX8-018 idiom).
//! - the `[Your Turn]` cost reducer is the DECLARATIVE `digivolve_cost_mods` (ST10-04) rather than
//!   an imperative `When::WouldDigivolve` responder: widened that Σ from the standard §8-1
//!   line pricing to all eleven paid digivolve paths, which was the only thing the responder form
//!   still bought. Migrating gains the drag preview (the quote now shows the discounted line) and
//!   drops the hand-written gates: "this Digimon" is implicit because the Σ is scanned per
//!   digivolve SOURCE, `[Your Turn]` is `TurnScope::YourTurn`, and the §3-4-7-3 breeding exclusion
//!   plus the §1-3-9 floor live inside the shared pricing answer.

use crate::cards::prelude::*;

/// Inherited `[When Attacking][Once Per Turn]`: if ≤7 hand cards, ＜Draw 1＞ (mandatory).
fn inherited_attack_draw(ctx: &Ctx) -> RunResult {
    let hand_ok = ctx.game.hand_len(ctx.controller) <= 7;
    if !hand_ok {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-020",
    name: "ガサモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // SDC: Lv.2 w/[Shambala] trait (no colour gate).
        DigivolveReq {
            level: Some(2),
            traits: &["シャンバラ"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MOLLUSK,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::TB,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターン1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] If your hand has 7 or fewer cards, ＜Draw 1＞.",
            "【アタック時】[ターン1回]自分の手札が7枚以下なら、≪1ドロー≫。",
            "【攻擊時】［每回合1次］若我方手牌在7張卡片以下，《1抽》。",
            "【攻击时】[每回合1次]若我方持有的手牌不多于7张，则《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_attack_draw(ctx),
        },
    )],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: |d| {
            d.printed_card_type() == CardType::Digimon
                && crate::card_query::catalog::ex12_020::TRAIT_EXACT_1.matches(&d)
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [TB]-trait Lv.4 with a Blue Lv.3 cost-2 line — the discounted digivolve target.
    static TB4: CardDef = CardDef {
        number: "T-TB4",
        name: "Tbfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::TB],
        ..CardDef::EMPTY
    };
    // A non-[TB] Lv.4 with the same line — no discount.
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plainfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // Battle-area digivolve into a [TB] Digimon card: 2 − 1 = 1 paid. A non-[TB] target of the
    // same line pays the full 2 (the trait gate is real).
    #[test]
    fn battle_digivolve_into_tb_costs_one_less() {
        let reg = Registry::new(vec![&CARD, &TB4, &PLAIN4, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-020"]));
        g.players[0].hand = vec!["T-TB4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["EX12-020", "T-TB4"]);
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 1,
            "[TB] target: 2 − 1 = 1 paid"
        );
        // Non-[TB] target: full cost.
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-020"]));
        g.players[0].hand = vec!["T-PL4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            5 - 2,
            "non-[TB]: full 2 paid"
        );
    }

    // Q6751: a BREEDING-area Gasamon digivolving into the [TB] card pays the FULL cost — effects
    // do not trigger in the breeding area.
    #[test]
    fn q6751_breeding_digivolve_pays_full_cost() {
        let reg = Registry::new(vec![&CARD, &TB4, &FILL]);
        let mut g = base_game();
        g.players[0].breeding.push(inst(1, &["EX12-020"]));
        g.players[0].hand = vec!["T-TB4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].breeding.first().map(|i| i.stack().to_vec()),
            Some(vec!["EX12-020".to_string(), "T-TB4".to_string()]),
            "digivolved in breeding"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 2,
            "Q6751: no −1 in the breeding area"
        );
    }

    // Inherited [When Attacking][OPT]: hand ≤7 → mandatory ＜Draw 1＞.
    #[test]
    fn inherited_draws_when_hand_small() {
        let reg = Registry::new(vec![&CARD, &TB4, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-020", "T-TB4"]));
        g.players[0].hand = vec!["T-FILL".into(); 3];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 4, "drew 1 (3 + 1)");
    }
}
