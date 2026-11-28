//! BT18-038 ArkhaiAngemon（アルケーエンジェモン） — Digimon / Yellow / Lv.5 / DP 6000 / play 6 / digivolve Yellow 3 from Lv.4 /
//!   Ultimate / Vaccine / [Principality].
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Angel] trait: Cost 3
//! [Effect] [On Play] [On Deletion] You may place 1 Digimon card with the [Angel], [Archangel] or
//!   [Three Great Angels] trait from your hand as the bottom security card. Then, if you have 4 or more
//!   security cards, add your top security card to the hand.
//!   (Rule) Trait: Has [Angel] Type.
//! [Inherited] [On Deletion] ＜Recovery +1 ≪Deck≫＞ (Place the top card of your deck as your top security card.)
//! [Security] (none)
//!
//! - digivolve: the printed Yellow Lv.4 cost-3 line PLUS the special line `Lv.4 w/[Angel] trait: Cost 3`
//!   (a trait-scoped `DigivolveReq { traits: ["天使型"], level: 4 }`).
//! - effect[0]/[1] `[On Play]`+`[On Deletion]` (same run): "you may place 1 [Angel]/[Archangel]/[Three
//!   Great Angels] Digimon from your hand as the BOTTOM security card" — labeled yes/no gate, then a
//!   pick (`Op::PlaceHandCardOnSecurityTopFacedown { bottom: true, face_up: false }`). "Then, if you
//!   have 4 or more security cards, add your TOP security card to the hand" — read the post-place
//!   security count and `Op::MoveToHand { Security, [top index] }` when ≥4.
//! - `rule_traits: [Angel]` ((Rule) Trait — observed by trait filters / digivolve "Lv.4 w/[Angel]").
//! - inherited `[On Deletion]` ＜Recovery +1 ≪Deck≫＞ (`Op::ToSecurityFromDeck { n: 1 }`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_038::PLACE_PICK;

/// "a Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait" (hand-card def read).
fn angel_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt18_038::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt18_038::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt18_038::TRAIT_EXACT_3.matches(&d))
}

fn play_or_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let hand_cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(angel_digimon))
        .map(|(i, _)| i)
        .collect();
    let mut ops: Vec<Op> = Vec::new();
    // "You may place 1 …" — labeled gate, then a pick (only offered when a candidate exists).
    if !hand_cands.is_empty() {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        if let Some(&sel) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first()
            && let Some(&index) = hand_cands.get(sel)
        {
            ops.push(Op::PlaceHandCardOnSecurityTopFacedown {
                player: p,
                index,
                bottom: true,
                face_up: false,
            });
        }
    }
    if ops.is_empty() {
        then_add_top(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| then_add_top(ctx)))
    }
}

fn then_add_top(ctx: &Ctx) -> RunResult {
    let sec_len = ctx.game.security_len(ctx.controller);
    Ok(if sec_len >= 4 {
        Outcome::Sequence(vec![Op::MoveToHand {
            player: ctx.controller,
            zone: CardZone::Security,
            indices: vec![sec_len - 1],
        }])
    } else {
        Outcome::Nothing
    })
}

fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    // ＜Recovery +1 ≪Deck≫＞ — place the top card of the deck as the top security card.
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-038",
    name: "アルケーエンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition]: Lv.4 w/[Angel] trait, cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["天使型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PRINCIPALITY],
    rule_traits: &["天使型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] You may place 1 Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait from your hand as the bottom security card. Then, if you have 4 or more security cards, add your top security card to the hand.",
                "【登場時】【消滅時】自分の手札から、特徴に「天使型」/「大天使型」/「三大天使」を持つデジモンカード1枚をセキュリティの下に置ける。その後、自分のセキュリティが4枚以上なら、自分のセキュリティを上から1枚手札に加える。",
                "【登場時】【消滅時】從我方手牌中，可將1張擁有「天使型」/「大天使型」/「三大天使」特徵的數碼寶貝卡放置在安全區下面。之後，若我方安全區卡片有4張以上，從我方安全區最上面將1張卡片加入手牌。",
                "【登场时】【消灭时】可以从我方的手牌中，将1张拥有“天使型”/“大天使型”/“三大天使”特征的数码宝贝卡牌置于安防区最下方。此后，若我方持有4张或更多安防卡牌，则将我方安防区最上方的1张卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Recovery +1 ≪Deck≫＞ (Place the top card of your deck as your top security card.)",
                "【消滅時】≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）",
                "【消滅時】《復活+1《卡組》》（從我方卡組最上面將1張卡片放置在安全區上面）",
                "【消灭时】《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）",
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
                run: |ctx| play_or_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_or_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEL_HAND: CardDef = CardDef {
        number: "T-AH",
        name: "Angelhandmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ARCHANGEL],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Angel]-trait source (satisfies the special "Lv.4 w/[Angel]: Cost 3" line).
    static ANGEL_SRC: CardDef = CardDef {
        number: "T-AS",
        name: "Angelsrcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red], // non-yellow → only the [Angel]-trait line (not the colour line) applies
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn sec(card: &str) -> SecCard {
        SecCard::down((card.to_string()).into())
    }

    // [On Play]: place an [Archangel] from hand at the bottom of security; with ≥4 after, add the top to hand.
    #[test]
    fn on_play_places_bottom_and_adds_top_when_four() {
        let reg = Registry::new(vec![&CARD, &ANGEL_HAND, &PLAIN, &ANGEL_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-038".into(), "T-AH".into()]; // ArkhaiAngemon + the [Archangel]
        // 3 security cards; after the bottom-place it becomes 4 → the top is added to hand.
        g.players[0].security = vec![sec("T-PLN"), sec("T-PLN"), sec("T-AS")];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The [Archangel] is now the BOTTOM security card (index 0).
        assert_eq!(
            c.players[0]
                .security
                .first()
                .map(|s| s.card.number().clone()),
            Some("T-AH".to_string()),
            "[Archangel] placed at the bottom of security"
        );
        // The original top ("T-AS") was added to hand (security ended ≥4 after the place).
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-AS"),
            "the top security card was added to hand"
        );
    }

    // [On Play]: with only 2 security after the place (< 4), the top is NOT added to hand.
    #[test]
    fn on_play_no_add_below_four() {
        let reg = Registry::new(vec![&CARD, &ANGEL_HAND, &PLAIN, &ANGEL_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-038".into(), "T-AH".into()];
        g.players[0].security = vec![sec("T-AS")]; // 1 → 2 after place (< 4)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the place added 1 (now 2, < 4)"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-AS"),
            "no top-to-hand add below 4 security"
        );
    }

    // effect[1] [On Deletion]: same body, driven via a real deletion (not [On Play]).
    #[test]
    fn on_deletion_places_bottom_and_adds_top_when_four() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL2",
            name: "Deletermon2",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ANGEL_HAND, &PLAIN, &ANGEL_SRC, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's deleter acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-038"]));
        g.players[0].hand = vec!["T-AH".into()]; // the [Archangel] to place
        g.players[0].security = vec![sec("T-PLN"), sec("T-PLN"), sec("T-AS")];
        g.players[1].battle.push(inst(20, &["T-DEL2"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .security
                .first()
                .map(|s| s.card.number().clone()),
            Some("T-AH".to_string()),
            "[Archangel] placed at the bottom of security from [On Deletion]"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-AS"),
            "the top security card was added to hand (≥4 after the place)"
        );
    }

    // Special digivolve line: a Lv.4 [Angel]-trait (non-yellow) source can digivolve into ArkhaiAngemon for 3.
    #[test]
    fn special_angel_trait_digivolve_line() {
        let reg = Registry::new(vec![&CARD, &ANGEL_SRC, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-AS"])); // a Lv.4 [Angel] (red) source
        g.players[0].hand = vec!["BT18-038".into()];
        g.players[0].deck = vec!["T-PLN".into()]; // §8-1-3 draw
        let actions = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            actions.iter().any(|a| matches!(
                a,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }
            )),
            "the Lv.4 [Angel]-trait line offers a digivolve onto ArkhaiAngemon"
        );
    }

    // Inherited [On Deletion]: ＜Recovery +1＞ places the deck top as the top security card.
    #[test]
    fn inherited_recovery_on_deletion() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &DELETER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // opponent's deleter acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 30;
        // ArkhaiAngemon buried under a host → its inherited [On Deletion] box is live.
        g.players[0].battle.push(inst(1, &["BT18-038", "T-HOST"]));
        g.players[0].deck = vec!["T-PLN".into()];
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1＞ added a security card on deletion"
        );
    }
    #[test]
    fn declining_place_still_adds_existing_fourth_security() {
        let reg = Registry::new(vec![&CARD, &ANGEL_HAND, &PLAIN, &ANGEL_SRC]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.players[0].hand = vec![CARD.number.into(), ANGEL_HAND.number.into()];
        g.players[0].security = vec![
            sec(PLAIN.number),
            sec(PLAIN.number),
            sec(PLAIN.number),
            sec(ANGEL_SRC.number),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseCards { min: 0, .. }
        ));
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        assert_eq!(e.game().players[0].security.len(), 3);
        assert_eq!(
            e.game().players[0].hand,
            vec![ANGEL_HAND.number.to_string(), ANGEL_SRC.number.to_string()]
        );
    }
}
