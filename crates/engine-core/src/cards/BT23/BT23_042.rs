//! BT23-042 Waspmon（ワスプモン） — Digimon / Green·Black / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Cyborg]/[X Antibody]/[Royal Base]/[CS].
//! Digivolve: Green·Black Lv.3: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.3
//!   w/[Royal Base]/[CS] trait: Cost 2.
//! [Effect]
//!   {Security} [All Turns] All of your [Royal Base] trait Digimon get +1000 DP.
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer card with [Royal Base]
//!     in its text from your hand without paying the cost.
//!   (Rule) Trait: Has [Insectoid] Type.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//!
//! Q&A references: Q5303, Q5301.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_042::PLAY_GATE;

/// "All of your [Royal Base] trait Digimon" — the {Security} grant recipients.
fn rb_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt23_042::TRAIT_EXACT_1.matches(&d)
}

/// "1 Tamer card with [Royal Base] in its text" (Q5303 → the Q5301 text definition).
fn rb_text_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && crate::card_query::catalog::bt23_042::TEXT_ROYALBASE.matches(&d)
}

/// `[When Digivolving]`: if you have 1 or fewer Tamers, optionally play a [Royal Base]-text Tamer
/// from the hand for free.
fn when_digivolving_play_tamer(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "If you have 1 or fewer Tamers" — battle-area instances whose active top is a Tamer.
    let tamer_count = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count();
    if tamer_count > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], rb_text_tamer, &PLAY_GATE)
}
pub static CARD: CardDef = CardDef {
    number: "BT23-042",
    name: "ワスプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Royal Base]/[CS] trait: Cost 2 — two OR lines.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
        crate::TypeTrait::CS,
    ],
    rule_traits: &["昆虫型"],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-3",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer card with [Royal Base] in its text from your hand without paying the cost.",
            "【進化時】自分のテイマーが1体以下なら、自分の手札から、「ローヤルベース」の記述があるテイマーカード1枚をコストを支払わずに登場できる。",
            "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張有記載「皇家基地」的馴獸師卡不需耗費消耗值即可登場。",
            "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张记述有“皇家基地”的驯兽师卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_play_tamer(ctx),
        },
    )],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(rb_field_digimon),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.3 base to digivolve Waspmon from.
    static G3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Tamer named "Royal Base Command" — has_royal_base_in_text via the name-contains arm.
    static RBTAMER: CardDef = CardDef {
        number: "T-RBT",
        name: "ローヤルベース Command",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain Tamer (occupies a Tamer slot, is NOT a play candidate).
    static PLAINT: CardDef = CardDef {
        number: "T-PLT",
        name: "Plaintamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static RBD: CardDef = CardDef {
        number: "T-RBD",
        name: "Rbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn traits_lines_and_rule_type() {
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "canonical hyphenated trait"
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "昆虫型"),
            "(Rule) Insectoid joins traits"
        );
        assert!(
            CARD.digivolve
                .iter()
                .all(|r| r.colors.len() <= 1 && r.traits.len() <= 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ローヤルベース"] && r.cost == 2)
        );
    }

    // [When Digivolving] with exactly 1 Tamer: play the [Royal Base]-text Tamer for free.
    #[test]
    fn digivolving_with_one_tamer_plays_rb_tamer_free() {
        let reg = Registry::new(vec![&CARD, &G3, &RBTAMER, &PLAINT]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-G3"]));
        g.players[0].battle.push(inst(2, &["T-PLT"])); // 1 Tamer → the gate is met
        g.players[0].hand = vec!["BT23-042".into(), "T-RBT".into()];
        g.players[0].deck = vec!["T-G3".into(); 2]; // §8-1-3 bonus draw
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RBT")),
            "the [Royal Base]-text Tamer was played for free"
        );
        assert_eq!(c.memory, 7, "only the digivolve cost 3 was paid (10 → 7)");
    }

    // Gate: with 2 Tamers the play is not offered at all.
    #[test]
    fn digivolving_with_two_tamers_no_offer() {
        let reg = Registry::new(vec![&CARD, &G3, &RBTAMER, &PLAINT]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-G3"]));
        g.players[0].battle.push(inst(2, &["T-PLT"]));
        g.players[0].battle.push(inst(3, &["T-PLT"])); // 2 Tamers → gate fails
        g.players[0].hand = vec!["BT23-042".into(), "T-RBT".into()];
        g.players[0].deck = vec!["T-G3".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RBT".to_string()),
            "2 Tamers → the free play never offered"
        );
    }

    // {Security}: face UP in security → your [Royal Base] Digimon +1000; face down → nothing.
    #[test]
    fn security_faceup_grants_rb_plus_1000() {
        let reg = Registry::new(vec![&CARD, &RBD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].security = vec![SecCard::up(("BT23-042".to_string()).into())];
        g.players[0].battle.push(inst(1, &["T-RBD"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 1000,
            "[Royal Base] +1000"
        );
        g.players[0].security[0].faceup = false;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "face down → no grant"
        );
    }

    // Inherited [All Turns]: the carrier gets +1000 while BT23-042 is a digivolution card.
    #[test]
    fn inherited_plus_1000_dp() {
        let reg = Registry::new(vec![&CARD, &RBD]);
        let mut g = Game::new();
        g.turn = 1; // [All Turns]
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-042", "T-RBD"]));
        // 4000 (top) + 1000 (inherited) — the {Security} persistent is NOT live from the stack.
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 1000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000 + 1000);
    }
}
