//! BT22-046 Gargomon（ガルゴモン） — Digimon / Green·Yellow / Lv.4 / DP 6000 / play 5 / Champion / Vaccine /
//!   [Beastkin][CS].
//! Digivolve: Green·Yellow Lv.3: Cost 3 (two single-colour OR lines, §4-24). [Special Digivolution
//!   Condition] [Digivolve] Lv.3 w/[CS] trait: Cost 2.
//! [Effect]
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer card with the [CS] trait
//!     from your hand without paying the cost.
//! [Inherited] [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_046::PLAY_TAMER_GATE;

/// A Tamer card with the [CS] trait (the free-play candidate).
fn cs_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && crate::card_query::catalog::bt22_046::TRAIT_EXACT_1.matches(&d)
}

/// The number of Tamers the controller has in play (their battle-area Tamer instances).
fn your_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

/// `[When Digivolving]`: if ≤1 Tamer, you may play 1 [CS] Tamer from hand for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    if your_tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], cs_tamer, &PLAY_TAMER_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT22-046",
    name: "ガルゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::CS],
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
            "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer card with the [CS] trait from your hand without paying the cost.",
            "【進化時】自分のテイマーが1体以下なら、自分の手札から、特徴に「CS」を持つテイマーカード1枚をコストを支払わずに登場できる。",
            "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張擁有「CS」特徵的馴獸師卡不需耗費消耗值即可登場。",
            "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张拥有“CS”特征的驯兽师卡牌。",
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

    static CS_TAMER: CardDef = CardDef {
        number: "T-CST",
        name: "CyberTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    // A plain green Lv.3 source: it matches ONLY Gargomon's green Lv.3 digivolve line (no [CS]
    // trait), so the digivolve is forced — a green [CS] source would ALSO match the Lv.3-w/[CS]
    // line and make the engine raise a `ChooseMode` (which cost line) these tests don't drive.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "テリアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(3) && r.cost == 2)
        );
    }

    // [When Digivolving] with 0 Tamers: play a [CS] Tamer from hand for free.
    #[test]
    fn when_digivolving_plays_cs_tamer_free() {
        let reg = Registry::new(vec![&CARD, &CS_TAMER, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // a green Lv.3 source (single digivolve line)
        g.players[0].hand = vec!["BT22-046".into(), "T-CST".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CST")),
            "the [CS] Tamer was played for free"
        );
    }

    // With 2 Tamers already in play, the box does nothing.
    #[test]
    fn no_play_with_two_tamers() {
        let reg = Registry::new(vec![&CARD, &CS_TAMER, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].battle.push(inst(2, &["T-CST"]));
        g.players[0].battle.push(inst(3, &["T-CST"]));
        g.players[0].hand = vec!["BT22-046".into(), "T-CST".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "no offer with 2 Tamers");
        let c = e.committed();
        // The box did nothing: no extra Tamer entered play (still Gargomon + the 2 pre-existing
        // Tamers) and the [CS] Tamer is still in hand (alongside the §8-1-3 digivolve draw).
        assert_eq!(
            c.players[0].battle.len(),
            3,
            "no Tamer was played from hand"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-CST".to_string()),
            "the Tamer stayed in hand"
        );
    }

    #[test]
    fn inherited_plus_1000() {
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-046", "T-SRC"])); // Gargomon buried → inherited live
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000 + 1000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 2000 + 1000);
    }
}
