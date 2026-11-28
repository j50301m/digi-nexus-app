//! BT19-060 Strikedramon（ストライクドラモン） — Black Digimon / Lv.4 / DP 5000 / play cost 5 / Champion / Vaccine /
//!   [Dragonkin].
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Ryo Akiyama] from your
//!           hand without paying the cost.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)

use crate::card_query::catalog::bt19_060 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_060::PLAY_RYO_GATE;

/// "1 [Ryo Akiyama]" — a card NAMED Ryo Akiyama (§A7 alias-aware), the free-play candidate.
fn ryo_akiyama(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// `[When Digivolving]`: if ≤1 Tamer, optionally play 1 [Ryo Akiyama] from hand for free.
fn play_ryo_if_few(ctx: &ActivationCtx) -> RunResult {
    // "If you have 1 or fewer Tamers" — the controller's battle-area Tamer tops (a face-down
    // instance is not a Tamer in play).
    let tamer_count = ctx
        .game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count();
    if tamer_count > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], ryo_akiyama, &PLAY_RYO_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT19-060",
    name: "ストライクドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Ryo Akiyama] from your hand without paying the cost.",
            "【進化時】自分のテイマーが1体以下なら、自分の手札から、「秋山遼」1枚をコストを支払わずに登場できる。",
            "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「秋山遼」不需耗費消耗值即可登場。",
            "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“秋山辽”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| play_ryo_if_few(ctx),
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

    static RYO: CardDef = CardDef {
        number: "T-RYO",
        name: "秋山遼",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Plaintamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "モノドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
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

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    // [When Digivolving] with ≤1 Tamer: the gate offers; [Ryo Akiyama] enters for FREE.
    #[test]
    fn digivolving_with_few_tamers_plays_ryo_free() {
        let reg = Registry::new(vec![&CARD, &RYO, &BASE, &FILLER]);
        let mut g = base_game();
        // 1 Tamer already (≤1 → allowed).
        g.players[0].battle.push(inst(5, &["T-RYO"]));
        g.players[0].battle.push(inst(1, &["T-BASE"])); // the Lv.3 digivolve source
        g.players[0].hand = vec!["BT19-060".into(), "T-RYO".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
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
        // Two Ryo on the field now (the pre-existing one + the freshly played one).
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-RYO"))
                .count(),
            2,
            "[Ryo Akiyama] was played from hand for free"
        );
        assert_eq!(
            c.memory,
            10 - 2,
            "only the digivolve cost 2 was paid (Ryo was free)"
        );
    }

    // 2 Tamers already on the field: the condition fails — no gate at all.
    #[test]
    fn two_tamers_blocks_the_offer() {
        let reg = Registry::new(vec![&CARD, &RYO, &PLAIN_TAMER, &BASE, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(5, &["T-RYO"]));
        g.players[0].battle.push(inst(6, &["T-PT"]));
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT19-060".into(), "T-RYO".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "2 Tamers → no decision offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RYO".to_string()),
            "Ryo stayed in hand"
        );
    }

    // No [Ryo Akiyama] in hand: nothing to play — silent skip.
    #[test]
    fn no_ryo_in_hand_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &RYO, &BASE, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT19-060".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no [Ryo Akiyama] candidate → no decision"
        );
    }

    // Inherited [All Turns] +1000 DP: active on either player's turn.
    #[test]
    fn inherited_dp_all_turns() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.next_iid = 30;
        // top = Fillmon (3000), under = Strikedramon → +1000 always.
        g.players[0].battle.push(inst(1, &["BT19-060", "T-FILL"]));
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000, "+1000 on your turn");
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "+1000 on the opponent's turn too"
        );
    }
}
