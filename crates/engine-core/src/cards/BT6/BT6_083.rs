//! BT6-083 Eosmon（エオスモン） — White Digimon, Lv.4, DP 4000, play cost 4, Champion, [Unknown] type, Unknown.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: [On Play] You may play 1 white Tamer card with a play cost of 4 or less from your hand
//!         without paying its memory cost. Then, your opponent may play 1 Tamer card from their hand
//!         without paying its memory cost.
//! Inherited: [When Attacking] You may play 1 white Tamer card with a play cost of 4 or less from
//!            your hand without paying its memory cost.
//! Security: (none)
//!
//! - effect[0] `[On Play]`: TWO sequential "you may play a Tamer free" clauses.
//!   (i) YOUR play: 1 white Tamer cost≤4 from your hand for free — the standard
//!   `play_one_card_from_zones_gated` (labeled gate then pick).
//!   (ii) M6 cross-seat: "your opponent may play 1 Tamer from THEIR hand for free." The OPPONENT is
//!   the chooser AND the owner, so `Ctx::pick_zone_cards_for_prompt(opp, opp, Hand, Tamer, 0, 1)`
//!   routes the `Decision` to the opponent's seat with NO info leak (they pick from their own
//!   hand). The chosen index → `Op::PlayCardFromZone { player: opp, free: true }`. Q1469: the two
//!   are INDEPENDENT — even if you decline (i), the opponent may still do (ii).
//! - Inherited `[When Attacking]`: clause (i) only — you-may play 1 white Tamer cost≤4 from hand free.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_083::OPP_PLAY_GATE;
use crate::decision::prompt::catalog::bt6_083::YOUR_PLAY_GATE;

/// "a white Tamer card with a play cost of 4 or less" — the controller's free-play filter.
fn white_tamer_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && d.printed_colors().contains(&Color::White)
        && d.is_play_cost_at_most(4)
}

/// (i) "you may play 1 white Tamer cost≤4 from your hand for free" — shared by `[On Play]` and the
/// inherited `[When Attacking]`.
fn your_white_tamer(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], white_tamer_le4, &YOUR_PLAY_GATE)
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    match pick_free_play_from_zones_gated(ctx, &[Zone::Hand], white_tamer_le4, &YOUR_PLAY_GATE)? {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            opponent_tamer(ctx)
        })),
        None => opponent_tamer(ctx),
    }
}

fn opponent_tamer(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // (ii) M6: "your opponent may play 1 Tamer card from their hand for free." The opponent chooses
    // from their OWN hand (chooser == owner == opp → no leak). Independent of (i) (Q1469).
    let opp = 1 - ctx.controller;
    let chosen = ctx.for_play(
        opp,
        CardZone::Hand,
        ctx.pick_zone_cards_for_prompt(
            opp,
            opp,
            CardZone::Hand,
            CardFilter::any().card_type(CardType::Tamer),
            0,
            1,
            &OPP_PLAY_GATE,
        ),
    )?;
    if let Some(&idx) = chosen.first() {
        ops.push(Op::PlayCardFromZone {
            player: opp,
            zone: Zone::Hand,
            index: idx,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-083",
    name: "エオスモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    attribute: Attribute::Unknown,
    colors: &[Color::White],
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may play 1 white Tamer card with a play cost of 4 or less from your hand without paying its memory cost. Then, your opponent may play 1 Tamer card from their hand without paying its memory cost.",
                "【登場時】自分の手札から、白の登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。その後、相手は相手の手札からテイマーカード1枚をコストを支払わずに登場できる。",
                "【登場時】從我方手牌中，1張白色登場消耗值4以下的馴獸師卡不需耗費消耗值即可登場。之後，對方可從對方的手牌中使1張馴獸師卡不需耗費消耗值即可登場。",
                "【登场时】可以从我方的手牌中，不支付费用登场1张登场费用不高于4的白色驯兽师卡牌。此后，对方可以从其手牌中不支付费用登场1张驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may play 1 white Tamer card with a play cost of 4 or less from your hand without paying its memory cost.",
                "【アタック時】自分の手札から、白の登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】從我方手牌中，1張白色登場消耗值4以下的馴獸師卡不需耗費消耗值即可登場。",
                "【攻击时】可以从我方的手牌中，不支付费用登场1张登场费用不高于4的白色驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| your_white_tamer(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WHITE_TAMER: CardDef = CardDef {
        number: "T-WT",
        name: "Whitemon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Oppmon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue], // any colour — "1 Tamer" (no colour/cost limit on the opponent's)
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.3 green to digivolve Eosmon FROM in the inherited-box test (so Eosmon is buried).
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g
    }

    // M6: [On Play] — you play your white Tamer free, THEN the opponent plays their Tamer free (the
    // cross-seat decision routes to seat 1). Real action: play Eosmon from hand.
    #[test]
    fn on_play_then_opponent_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &WHITE_TAMER, &OPP_TAMER, &FILLER]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT6-083".into(), "T-WT".into()]; // Eosmon + a white Tamer to play
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].hand = vec!["T-OT".into()]; // the opponent's Tamer
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // First pause = YOUR gate (chooser 0). Opt in, pick the white Tamer; then the opponent pick
        // (chooser 1).
        let mut r = r;
        let mut saw_opp_chooser = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            if d.chooser == 1 {
                saw_opp_chooser = true;
                assert!(
                    e.game().players[0]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().map(String::as_str) == Some(WHITE_TAMER.number)),
                    "own play finishes before the opponent chooses"
                );
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_opp_chooser,
            "the opponent (seat 1) was the chooser for clause (ii)"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-WT")),
            "your white Tamer was played for free"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OT")),
            "the opponent's Tamer was played to their field for free"
        );
    }

    // Q1469: even if YOU decline your own clause, the opponent may still play a Tamer.
    #[test]
    fn opponent_plays_even_when_you_decline() {
        let reg = Registry::new(vec![&CARD, &WHITE_TAMER, &OPP_TAMER, &FILLER]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT6-083".into(), "T-WT".into()]; // a white Tamer you COULD play
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].hand = vec!["T-OT".into()];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        for _ in 0..8 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision");
            let (chooser, kind) = (d.chooser, d.kind.selection_kind().clone());
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline your own clause
                DecisionKind::ChooseCards { ref options, .. } if chooser == 0 => {
                    assert!(matches!(d.kind, DecisionKind::Optional { .. }));
                    assert_eq!(options, &["T-WT"]);
                    e.answer_choice(Answer::Optional(None))
                }
                // the opponent's pick (chooser 1) — choose their Tamer
                DecisionKind::ChooseCards { ref options, .. } if chooser == 1 => {
                    assert_eq!(options, &["T-OT"]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-WT")),
            "you declined → your Tamer stays in hand"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OT")),
            "the opponent's Tamer was still played (Q1469 independent)"
        );
    }

    // Inherited [When Attacking]: Eosmon buried under a top → its inherited box lets you play a white
    // Tamer free (no opponent clause). Drive via a real attack.
    #[test]
    fn inherited_when_attacking_plays_white_tamer_free() {
        let reg = Registry::new(vec![&CARD, &WHITE_TAMER, &UNDER, &FILLER]);
        let mut g = main_game();
        g.next_iid = 30;
        // Eosmon is a digivolution card under a Lv.5 top (so the INHERITED box fires).
        g.players[0].battle.push(on_field(1, &["BT6-083", "T-UND"])); // top = a green Lv.3? use a top with no [When Attacking]
        g.players[0].hand = vec!["T-WT".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut answered_gate = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!answered_gate) {
                answered_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo if !answered_gate => {
                    answered_gate = true;
                    e.answer_choice(Answer::Bool(true)) // opt into the inherited free play
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-WT")),
            "the inherited box played a white Tamer for free"
        );
    }
}
