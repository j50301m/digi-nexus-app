//! BT21-024 Cyberdramon（サイバードラモン） — Digimon / Red / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine / [Cyborg].
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: [On Play] [When Digivolving] If your opponent has 5 or fewer security cards, they place 1
//!         card from their hand as the bottom security card. Then, trash their top security card.
//!         (Rule) Trait: Has [Dragonkin] Type.
//! Inherited: [Your Turn] This Digimon gets +4000 DP.
//! Security: (none)
//! Q&A: Q4534 — the "trash their top security card" happens EVEN IF the "≤5 security → place from hand"
//!      gate fails. Split into a gated place + an UNCONDITIONAL trash.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_024::PLACE_PROMPT;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    let opp_sec = ctx.game.security_len(opp);
    // "If your opponent has 5 or fewer security cards, they place 1 card from their hand as the bottom
    // security card." — the opponent chooses (mandatory when they hold ≥1 card).
    if opp_sec <= 5 {
        let opp_hand = ctx.game.hand_len(opp);
        if opp_hand > 0 {
            let picks = ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, 1, 1, &PLACE_PROMPT)?;
            if let Some(&index) = picks.first() {
                ops.push(Op::PlaceHandCardOnSecurityTopFacedown {
                    player: opp,
                    index,
                    bottom: true,
                    face_up: false,
                });
            }
        }
    }
    // "Then, trash their top security card." — UNCONDITIONAL (Q4534), even if the ≤5 gate failed.
    ops.push(Op::TrashSecurityTop { player: opp, n: 1 });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-024",
    name: "サイバードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    rule_traits: &["竜人型"], // (Rule) Trait: Has [Dragonkin] Type.
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] If your opponent has 5 or fewer security cards, they place 1 card from their hand as the bottom security card. Then, trash their top security card.",
            "【登場時】【進化時】相手のセキュリティが5枚以下なら、相手は自身の手札1枚をセキュリティの下に置く。その後、相手のセキュリティを上から1枚破棄する。",
            "【登場時】【進化時】若對方安全區卡片在5張以下，對方將1張自身的手牌放置在安全區下面。之後，從對方安全區最上面廢除1張卡片。",
            "【登场时】【进化时】若对方持有的安防卡牌不多于5张，则对方将其1张手牌置于其安防区的最下方。此后，丢弃对方安防区最上方的1张卡牌。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(4000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SECTOP: CardDef = CardDef {
        number: "T-ST",
        name: "SecTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HC",
        name: "Handmon",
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

    // ≤5 security: opponent places a hand card at the BOTTOM, then their TOP security is trashed.
    #[test]
    fn opp_places_bottom_then_top_trashed() {
        let reg = Registry::new(vec![&CARD, &FILLER, &SECTOP, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-024".into()];
        // opponent: 2 security (top = SECTOP), 1 hand card.
        g.players[1].security = vec!["T-FILL".into(), "T-ST".into()]; // tail = top
        g.players[1].hand = vec!["T-HC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // opp places its hand card
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The hand card moved to the BOTTOM of security (index 0); the old top (SECTOP) was trashed.
        assert_eq!(
            c.players[1].security.first().map(|s| s.card.as_str()),
            Some("T-HC"),
            "placed at the bottom"
        );
        assert!(
            !c.players[1].security.iter().any(|s| s.card == "T-ST"),
            "old top security trashed"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-ST"),
            "old top is in the trash"
        );
        assert!(
            c.players[1].hand.is_empty(),
            "opponent placed their hand card"
        );
    }

    // [When Digivolving]: same body driven by an actual digivolve (separate effect slot from [On Play]).
    #[test]
    fn when_digivolving_opp_places_bottom_then_top_trashed() {
        static SOURCE: CardDef = CardDef {
            number: "T-SRC24",
            name: "Sourcemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SOURCE, &FILLER, &SECTOP, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC24"]));
        g.players[0].hand = vec!["BT21-024".into()];
        g.players[0].deck = vec!["T-SRC24".into()]; // §8-1-3 digivolve draw
        g.players[1].security = vec!["T-FILL".into(), "T-ST".into()]; // tail = top
        g.players[1].hand = vec!["T-HC".into()];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].security.first().map(|s| s.card.as_str()),
            Some("T-HC"),
            "placed at the bottom on digivolve"
        );
        assert!(
            !c.players[1].security.iter().any(|s| s.card == "T-ST"),
            "old top security trashed"
        );
    }

    // >5 security: NO place (gate fails), but the top security is STILL trashed (Q4534).
    #[test]
    fn trash_happens_even_when_gate_fails() {
        let reg = Registry::new(vec![&CARD, &FILLER, &SECTOP, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-024".into()];
        // opponent: 6 security (>5), top = SECTOP; a hand card they would NOT place.
        g.players[1].security = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-ST".into(), // top
        ];
        g.players[1].hand = vec!["T-HC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].hand,
            vec!["T-HC".to_string()],
            "no place — the gate (>5) failed"
        );
        assert_eq!(
            c.players[1].security.len(),
            5,
            "the top security was still trashed (6 → 5)"
        );
        assert!(
            !c.players[1].security.iter().any(|x| x == "T-ST"),
            "the old top is gone"
        );
    }

    // (Rule) Trait: counts as [Dragonkin] in addition to its printed [Cyborg] type.
    #[test]
    fn rule_trait_dragonkin() {
        assert!(CARD.rule_traits.contains(&"竜人型"));
        assert!(
            test_base_traits(&CARD).any(|t| t == "竜人型"),
            "[Dragonkin] via rule trait"
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "サイボーグ型"),
            "printed [Cyborg] type"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 4000);
    }
}
