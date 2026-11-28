//! BT6-060 Deputymon（リボルモン） — Black Digimon, Lv.4, DP 4000, play cost 5, Champion, [Mutant], Vaccine.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with [Three Musketeers]
//!         in its type and/or 1 Option card with a memory cost of 7 among them to your hand. Trash
//!         the remaining cards.
//!         [Your Turn] This Digimon can digivolve into a Digimon card with [Three Musketeers] in its
//!         type from your hand for a memory cost of 6, ignoring its digivolution requirements.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1453, Q1454.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt6_060::GROUP_THREE_MUSKETEERS_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt6_060::GROUP_COST7_OPTION;

use crate::decision::prompt::catalog::bt6_060::REVEAL_PROMPT;

/// "a Digimon card with [Three Musketeers] in its type" — the M2 predicate (reveal-add AND the
/// `digivolve_grants` target). A trait/type read, alias-irrelevant (traits are not aliased).
///
/// Q3831: the EX7-010 field grant does not apply to a revealed or hand card.
fn is_three_musketeers_type(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && crate::card_query::catalog::bt6_060::TRAIT_EXACT_1.matches(d)
}

/// "an Option card with a memory cost of 7" — the second reveal-add group.
fn cost7_option(ctx: &Ctx, d: &impl CardFacts) -> bool {
    d.is_option_card()
        && ctx
            .option_use_cost(ctx.controller, CardZone::Deck, d)
            .equal_to(7)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = deck top = the last `Vec` element; a reveal position IS the deck offset.
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_THREE_MUSKETEERS_DIGIMON.clone()),
                    eligible: eligible_where(&is_three_musketeers_type),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_COST7_OPTION.clone()),
                    eligible: eligible_where(&|d| cost7_option(ctx, d)),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::Trash,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-060",
    name: "リボルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::MUTANT],
    digivolve_grants: &[DigivolveGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        into_name: "", // unused — the predicate identifies the target (M2)
        into_pred: Some(|d| is_three_musketeers_type(&d)),
        cost: 6,
        condition: |_| true,
    }],
    effect_texts: &[EffectText {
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
            "[On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with [Three Musketeers] in its type and/or 1 Option card with a memory cost of 7 among them to your hand. Trash the remaining cards.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「三銃士」を持つデジモンカードと使用コスト7のオプションカード1枚ずつを手札に加える。残ったカードは破棄する。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中擁有「三槍手」特徵的數碼寶貝卡和消耗值7的行動卡各1張加入手牌。廢除其餘卡片。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“三枪手”特征的数码宝贝卡牌和1张费用为7的选项卡牌加入手牌。剩余的卡牌丢弃。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Three Musketeers]-TYPE Digimon with a normally-unsatisfiable printed line (Lv.6, exact
    // name "Nobody") — only the M2 predicate grant can bring it up.
    static MUSK_TARGET: CardDef = CardDef {
        number: "T-MUSK",
        name: "Musketeermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("Nobody"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    // A cost-7 Option (the second reveal group).
    static OPT7: CardDef = CardDef {
        number: "T-OPT7",
        name: "Sevenmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A plain filler Digimon (matches neither group — trashed).
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn revealed_add_cannot_skip_available_categories() {
        let reg = Registry::new(vec![&CARD, &MUSK_TARGET, &OPT7, &FILLER]);
        for owner in [0, 1] {
            for (top, chosen) in [
                (["T-FILL", "T-FILL", "T-FILL", "T-FILL"], vec![]),
                (["T-MUSK", "T-FILL", "T-FILL", "T-FILL"], vec![0]),
                (["T-OPT7", "T-FILL", "T-FILL", "T-FILL"], vec![0]),
                (["T-MUSK", "T-OPT7", "T-FILL", "T-FILL"], vec![0, 1]),
                (["T-MUSK", "T-MUSK", "T-OPT7", "T-OPT7"], vec![0, 2]),
            ] {
                let mut game = main_game();
                game.turn = owner;
                game.memory = if owner == 0 { 8 } else { -8 };
                game.players[owner].hand = vec![CARD.number.into()];
                game.players[owner].deck = top.iter().rev().map(|c| (*c).into()).collect();
                let mut engine = Engine::new(game, &reg);
                let result = engine.act(Action::PlayFromHand {
                    player: owner,
                    idx: 0,
                });
                if chosen.is_empty() {
                    assert_eq!(result, StepResult::Idle);
                    assert!(engine.committed().players[owner].hand.is_empty());
                    assert_eq!(engine.committed().players[owner].trash.len(), 4);
                    continue;
                }
                assert_eq!(result, StepResult::AwaitDecision);
                let decision = engine.decision().unwrap().clone();
                assert_eq!(decision.chooser, owner);
                let tape = serde_json::to_string(&engine.snapshot()).unwrap();
                let mut restored = Engine::restore(serde_json::from_str(&tape).unwrap(), &reg);
                assert_eq!(restored.decision(), Some(&decision));
                for invalid in [vec![], vec![99], vec![chosen[0], chosen[0]]] {
                    assert_eq!(
                        restored.resume(Answer::Indices(invalid)),
                        StepResult::AwaitDecision
                    );
                    assert_eq!(restored.decision(), Some(&decision));
                    assert_eq!(serde_json::to_string(&restored.snapshot()).unwrap(), tape);
                }
                if chosen.len() == 2 {
                    assert_eq!(
                        restored.resume(Answer::Indices(vec![chosen[0]])),
                        StepResult::AwaitDecision
                    );
                    assert_eq!(restored.decision(), Some(&decision));
                }
                assert_eq!(
                    engine.resume(Answer::Indices(chosen.clone())),
                    StepResult::Idle
                );
                assert_eq!(
                    restored.resume(Answer::Indices(chosen.clone())),
                    StepResult::Idle
                );
                assert_eq!(
                    serde_json::to_value(restored.committed()).unwrap(),
                    serde_json::to_value(engine.committed()).unwrap()
                );
                assert_eq!(restored.events(), engine.events());
                let cards = &engine.committed().players[owner];
                assert_eq!(cards.hand.len(), chosen.len());
                assert_eq!(cards.trash.len(), 4 - chosen.len());
                for index in chosen {
                    assert!(cards.hand.iter().any(|card| card.number() == top[index]));
                }
            }
        }
    }

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g
    }

    // [On Play]: reveal 4 (a Three-Musketeers Digimon + a cost-7 Option among them) → add both, trash
    // the rest. Real action: play Deputymon from hand.
    #[test]
    fn on_play_adds_both_then_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &MUSK_TARGET, &OPT7, &FILLER]);
        let mut g = main_game();
        g.next_iid = 30;
        g.players[0].hand = vec!["BT6-060".into()];
        // deck top→down (4 revealed): MUSK(o0), OPT7(o1), FILLER(o2), FILLER(o3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-OPT7".into(), // offset 1
            "T-MUSK".into(), // offset 0 = top
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MUSK".to_string()),
            "added the Three Musketeers Digimon"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OPT7".to_string()),
            "added the cost-7 Option"
        );
        // The two fillers were trashed (not deck-bottomed).
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count(),
            2,
            "rest trashed"
        );
    }

    // M2: the `[Your Turn]` predicate grant offers the [Three Musketeers]-type hand card at the fixed
    // cost 6, ignoring its printed Lv.6 / exact-name line. Real action: digivolve.
    #[test]
    fn predicate_grant_digivolves_at_cost_six() {
        let reg = Registry::new(vec![&CARD, &MUSK_TARGET, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, "BT6-060")); // Deputymon top, your turn
        g.players[0].hand = vec!["T-MUSK".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // One qualifying line (the grant) → forced; the §8-1-3 draw may follow but never pauses here.
        let mut r = r;
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert_eq!(
            inst.stack_top().map(String::as_str),
            Some("T-MUSK"),
            "digivolved into the [Three Musketeers]-type card via the M2 grant"
        );
        // memory 6 − 6 (grant cost) = 0 (the §8-1-3 draw moves no memory).
        assert_eq!(c.memory, 0, "paid the fixed grant cost 6");
    }

    // M2: a non-[Three Musketeers] hand card is NOT offered by the grant (its printed Lv.6 line can't
    // apply to a Lv.4 Deputymon either) → the digivolution is illegal (no-op).
    #[test]
    fn predicate_grant_rejects_non_musketeers() {
        // A plain Lv.6 hand Digimon (no Three Musketeers trait, printed Lv.5 line) — not a legal
        // target for a Lv.4 source and not offered by the grant.
        static PLAIN6: CardDef = CardDef {
            number: "T-PL6",
            name: "Plain6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            digivolve: &[DigivolveReq {
                colors: &[Color::Black],
                level: Some(5),
                cost: 3,
                traits: &[],
                trait_fragments: &[],
                name: None,
                name_exact: None,
                under_name: None,
                prints_save: false,
                source_play_cost: None,
                in_text: None,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN6]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, "BT6-060"));
        g.players[0].hand = vec!["T-PL6".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "no qualifying line → no-op");
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["BT6-060".to_string()],
            "unchanged"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PL6".to_string()),
            "hand card stays"
        );
    }
}
