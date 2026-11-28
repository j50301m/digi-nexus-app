//! BT20-051 Raptordramon（ラプタードラモン） — Digimon / Black·Yellow / Lv.4 / DP 6000 / play cost 5 / Champion /
//!   Vaccine / [Cyborg]·[X Antibody]·[Chronicle].
//! Digivolve: BlackYellow 3 from Lv.3 (an OR — a black OR a yellow Lv.3 source, cost 3 each).
//! [Special Digivolution Condition] [Digivolve] [Dorumon] or Lv.3 w/[Chronicle] trait: Cost 2.
//! [Effect]
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Kota Domoto] from your hand
//!     without paying the cost.
//! [Inherited]
//!   [Opponent's Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A: (no official Q&A).

use crate::card_query::catalog::bt20_051 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_051::PLAY_KOTA_GATE;

/// "[Kota Domoto]" — name-CONTAINS, alias-aware (includes a "Kota Domoto & …" Tamer).
fn is_kota_domoto(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// The controller's battle-area Tamer count ("1 or fewer Tamers"). Excludes face-down cards.
fn tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    if tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing); // "If you have 1 or fewer Tamers"
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_kota_domoto, &PLAY_KOTA_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT20-051",
    name: "ラプタードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR lines (NOT &[Black, Yellow]).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Dorumon]: Cost 2 (bare-bracket = exact name).
        DigivolveReq {
            name_exact: Some("ドルモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Chronicle] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["クロニクル"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::CHRONICLE,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Kota Domoto] from your hand without paying the cost.",
            "【進化時】自分のテイマーが1体以下なら、自分の手札から、「堂本コータ」1枚をコストを支払わずに登場できる。",
            "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「堂本光太」不需耗費消耗值即可登場。",
            "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“堂本光太”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK3: CardDef = CardDef {
        number: "T-B3",
        name: "Black3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static KOTA: CardDef = CardDef {
        number: "T-KOTA",
        name: "堂本コータ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OTAM",
        name: "Othertamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_colour_and_xantibody_and_special_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND-colour line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ドルモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["クロニクル"] && r.cost == 2)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "[X Antibody] type → X-Antibody trait (hyphen)"
        );
    }

    // [When Digivolving] with 0 Tamers → may play [Kota Domoto] from hand for free.
    #[test]
    fn digivolving_plays_kota_when_few_tamers() {
        let reg = Registry::new(vec![&CARD, &BLACK3, &KOTA, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3"])); // black Lv.3 source
        g.players[0].hand = vec!["BT20-051".into(), "T-KOTA".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-KOTA")),
            "[Kota Domoto] played from hand as a Tamer"
        );
        // The digivolve paid 3 (black line); the Kota play was FREE (no extra memory).
        assert_eq!(
            mem_before - c.memory,
            3,
            "only the digivolve cost was paid; Kota was free"
        );
    }

    // The ≤1-Tamer gate: with 2 Tamers already in play, the [When Digivolving] does nothing.
    #[test]
    fn digivolving_skips_when_two_tamers() {
        let reg = Registry::new(vec![&CARD, &BLACK3, &KOTA, &OTHER_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3"]));
        g.players[0].battle.push(inst(2, &["T-KOTA"])); // Tamer #1
        g.players[0].battle.push(inst(3, &["T-OTAM"])); // Tamer #2 → 2 Tamers (> 1)
        g.players[0].hand = vec!["BT20-051".into(), "T-KOTA".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut any_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                any_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(!any_gate, "no Kota play offered with 2 Tamers in play");
    }

    // inherited [Opponent's Turn] +2000 DP — active only on the opponent's turn.
    #[test]
    fn inherited_grants_2000_only_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-051", "T-FILL"])); // Raptordramon as a digivolution card
        g.turn = 1; // opponent's turn
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000 + 2000,
            "+2000 on the opponent's turn"
        );
        g.turn = 0; // your turn
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000,
            "no bonus on your turn"
        );
    }
}
