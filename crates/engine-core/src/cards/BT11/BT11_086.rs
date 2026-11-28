//! BT11-086 Mervamon（メルヴァモン） — Purple Digimon, Lv.6, DP 12000, play cost 11, Mega, [Shaman]/[Xros Heart],
//! Virus.
//! Digivolve: Purple/Black Lv.5: Cost 4.
//! Effect: When you would play this card, you can also place cards from your trash in digivolution
//!         cards for a DigiXros.
//!         [On Play][When Digivolving] You may play 1 purple level 4 or lower Digimon card or 1 level
//!         4 or lower Digimon card with [Xros Heart] in its traits from your trash without paying the
//!         cost. If DigiXrosing, add 1 to the number of cards you play with this effect.
//!         [All Turns] All of your Digimon with [Xros Heart] in their traits or with ＜Retaliation＞
//!         gain ＜Rush＞ and ＜Blocker＞.
//!         [Special Play Condition] DigiXros -3: 1 Digimon card w/[Xros Heart] in traits
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q2111.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_086::PLAY_GATE;
use crate::decision::prompt::catalog::bt11_086::PLAY_PICK;

/// Eligible trash play target: a Digimon that is (purple AND ≤Lv.4) OR ([Xros Heart] trait AND ≤Lv.4).
fn trash_play_eligible(d: LiveCard<'_>) -> bool {
    if d.printed_card_type() != CardType::Digimon {
        return false;
    }
    let le4 = d.printed_level().matches(|lv| lv <= 4);
    le4 && (d.printed_colors().contains(&Color::Purple)
        || crate::card_query::catalog::bt11_086::TRAIT_EXACT_1.matches(&d))
}

/// [Xros Heart]-trait field Digimon (the trait half of the mass grant recipient).
fn xros_heart_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt11_086::TRAIT_EXACT_1.matches(&d)
}

fn play_from_trash(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    // Only the actual DigiXros play receives the extra slot (Q2111).
    let digixrosed = ctx.event.digixros_material_count().is_some_and(|n| n > 0);
    let cap = if digixrosed { 2usize } else { 1usize };
    // Eligible cards in the trash.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(trash_play_eligible))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        // Q2111: when DigiXrosing (cap 2) and ≥2 eligible, you play 2 OR none (min == cap); otherwise
        // play up to `cap` (min 1, since the gate was accepted). Effective min = min(eligible, cap).
        let n = cands.len().min(cap);
        let min = n as u8;
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let picked = ctx.for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, min, n as u8, &PLAY_PICK),
        )?;
        if picked.is_empty() {
            return Ok(Outcome::Nothing);
        }
        // Map to trash indices and play each free; emit in DESCENDING index order so each removal keeps
        // the lower indices valid (`Op::PlayCardFromZone` removes by index).
        let mut indices: Vec<usize> = picked
            .iter()
            .filter_map(|&j| cands.get(j).map(|(i, _)| *i))
            .collect();
        indices.sort_unstable_by(|a, b| b.cmp(a));
        let ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
            sources: indices
                .into_iter()
                .map(|index| PlaySource::Zone {
                    player: p,
                    zone: Zone::Trash,
                    index,
                })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops();
        Ok(Outcome::Sequence(ops))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-086",
    name: "メルヴァモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SHAMAN, crate::TypeTrait::XROS_HEART],
    // M8: "when you would play this card, you may also place cards from your trash for a
    // DigiXros" — permits trash materials on this card's player `Action::DigiXros`.
    properties: &[Property::TrashDigiXrosMaterials],
    // DigiXros -3: 1 [Xros Heart]-trait Digimon material slot.
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            traits: &["クロスハート"],
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 3,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] You may play 1 purple level 4 or lower Digimon card or 1 level 4 or lower Digimon card with [Xros Heart] in its traits from your trash without paying the cost. If DigiXrosing, add 1 to the number of cards you play with this effect.",
            "【登場時】【進化時】自分のトラッシュから、紫のLv.4以下のデジモンカードか特徴に「クロスハート」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。デジクロスしていたとき、この効果で登場させる枚数+1。",
            "【登場時】【進化時】從我方廢卡區中，1張紫色Lv.4以下的數碼寶貝卡或擁有「Xros Heart」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。進行數碼合體時，使用此效果可以登場的卡片張數+1。",
            "【登场时】【进化时】可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌或拥有“Xros Heart”特征且等级不高于Lv.4的数码宝贝卡牌。当进行了数码合体时，通过此效果登场的张数+1。",
        ),
    }],
    effects: &[
        // Mervamon's OWN `[On Play]` and `[When Digivolving]` — two SELF-events (NOT the broadcast
        // `WhenPlayedOrYouDigivolve`, which would re-fire when Mervamon plays a Digimon from the trash
        // and that play broadcasts `AnyPlayed`). `When::OnPlay`/`When::WhenDigivolving` are
        // subject-keyed to Mervamon, so the effect fires exactly once on its own entry.
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_from_trash(ctx),
            },
        ),
    ],
    persistent: &[
        // (a) [Xros Heart]-trait field Digimon gain ＜Rush＞ + ＜Blocker＞.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(xros_heart_field_digimon),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[
                    Modifier::Keyword(Property::Rush),
                    Modifier::Keyword(Property::Blocker),
                ],
            },
        },
        // (b) ＜Retaliation＞ Digimon gain ＜Rush＞ + ＜Blocker＞ (reads the effective keyword).
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::KeywordGate {
                reads: Property::Retaliation,
                grants: &[Property::Rush, Property::Blocker],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE_LV4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static XROS_LV4: CardDef = CardDef {
        number: "T-XH4",
        name: "XrosHeart4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static RETAL_MON: CardDef = CardDef {
        number: "T-RET",
        name: "Retmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Retaliation],
        ..CardDef::EMPTY
    };
    static PLAIN_MON: CardDef = CardDef {
        number: "T-PLN",
        name: "Plnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] (NOT DigiXrosed): play exactly 1 eligible Digimon from trash for free.
    #[test]
    fn digivolving_plays_one_from_trash() {
        let reg = Registry::new(vec![&CARD, &PURPLE_LV4, &XROS_LV4, &SRC5, &PLAIN_MON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // the digivolve source (purple Lv.5)
        g.players[0].hand = vec!["BT11-086".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
        g.players[0].trash = vec!["T-P4".into(), "T-XH4".into()]; // two eligible targets
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, .. } => {
                    // not DigiXrosed → cap 1 (min 1, max 1): play exactly one.
                    assert_eq!(min, 1, "digivolve (not DigiXros) plays exactly 1");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .filter(|i| {
                matches!(
                    i.stack_top().map(String::as_str),
                    Some("T-P4") | Some("T-XH4")
                )
            })
            .count();
        assert_eq!(played, 1, "exactly 1 played from trash (not DigiXrosed)");
    }

    // [All Turns] mass grant: a friendly [Xros Heart] Digimon AND a friendly ＜Retaliation＞ Digimon
    // both gain ＜Rush＞ + ＜Blocker＞; a plain Digimon gains nothing.
    #[test]
    fn grants_rush_and_blocker_to_xros_heart_and_retaliation() {
        let reg = Registry::new(vec![&CARD, &XROS_LV4, &RETAL_MON, &PLAIN_MON]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-086"])); // Mervamon (top → its grant live; itself [Xros Heart])
        g.players[0].battle.push(inst(2, &["T-XH4"])); // a friendly [Xros Heart] Digimon
        g.players[0].battle.push(inst(3, &["T-RET"])); // a friendly ＜Retaliation＞ Digimon
        g.players[0].battle.push(inst(4, &["T-PLN"])); // a plain Digimon
        g.players[1].battle.push(inst(10, &["T-XH4"])); // an OPPONENT [Xros Heart] — not granted
        for &iid in &[2u32, 3] {
            crate::persistent_test_support::assert_keyword_outcome(
                &g,
                &reg,
                iid,
                Property::Rush,
                true,
            );
            assert!(
                crate::has_keyword(&g, &reg, iid, Property::Rush),
                "iid {iid} gains ＜Rush＞"
            );
            crate::persistent_test_support::assert_keyword_outcome(
                &g,
                &reg,
                iid,
                Property::Blocker,
                true,
            );
            assert!(
                crate::has_keyword(&g, &reg, iid, Property::Blocker),
                "iid {iid} gains ＜Blocker＞"
            );
        }
        assert!(
            !crate::has_keyword(&g, &reg, 4, Property::Rush),
            "plain Digimon gets nothing"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 10, Property::Rush),
            "opponent gets nothing"
        );
        // Mervamon itself ([Xros Heart] trait) also gains them.
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "Mervamon itself gains ＜Blocker＞"
        );
    }

    // DigiXros -3: 1 [Xros Heart] material → cost 11 − 3 = 8, and the resulting Mervamon (DigiXrosed)
    // may play 2 from trash (Q2111: 2 or none) when ≥2 eligible exist.
    #[test]
    fn digixros_then_plays_two_from_trash() {
        let reg = Registry::new(vec![&CARD, &XROS_LV4, &PURPLE_LV4, &PLAIN_MON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-086".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
        g.players[0].battle.push(inst(1, &["T-XH4"])); // the [Xros Heart] DigiXros material
        g.players[0].trash = vec!["T-P4".into(), "T-XH4".into()]; // two eligible trash targets
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![crate::XrosMaterialData::Battle(1)],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, max, .. } => {
                    // DigiXrosed → cap 2 with ≥2 eligible: min 2, max 2 (Q2111 "2 or none").
                    assert_eq!(
                        (min, max),
                        (2, 2),
                        "DigiXrosed with ≥2 eligible: play exactly 2"
                    );
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            before - c.memory,
            8,
            "DigiXros -3 ×1: 11 − 3 = 8 memory paid"
        );
        let played = c.players[0]
            .battle
            .iter()
            .filter(|i| {
                matches!(
                    i.stack_top().map(String::as_str),
                    Some("T-P4") | Some("T-XH4")
                ) && i.stack().len() == 1 // freshly played (not the material under Mervamon)
            })
            .count();
        assert_eq!(
            played, 2,
            "both eligible trash Digimon played (DigiXrosed +1)"
        );
    }

    // M8: the `Property::TrashDigiXrosMaterials` flag lets a PLAYER `Action::DigiXros` of
    // Mervamon draw its [Xros Heart] material FROM THE TRASH (every other card hard-rejects a trash
    // material on the action path).
    #[test]
    fn player_digixros_uses_trash_material() {
        let reg = Registry::new(vec![&CARD, &XROS_LV4, &PLAIN_MON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-086".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
        // The [Xros Heart] material lives in the TRASH (index 0) — only Mervamon's flag permits it.
        g.players[0].trash = vec!["T-XH4".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![crate::XrosMaterialData::Trash(0)],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // The [On Play] trash-play half: no further eligible trash cards remain, so decline.
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            before - c.memory,
            8,
            "DigiXros -3 → cost 8 memory paid, using the trash material"
        );
        // Mervamon is on the field with the [Xros Heart] trash card placed as a digivolution card.
        let merva = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT11-086"));
        assert!(
            merva.is_some_and(|i| i.stack().contains(&"T-XH4".to_string())),
            "trash material placed under Mervamon"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "the trash material left the trash"
        );
    }

    // Negative: a card WITHOUT `TrashDigiXrosMaterials` still hard-rejects a trash material on the
    // player action path (the flag is per-card, not a global widening).
    #[test]
    fn plain_digixros_card_still_rejects_trash_material() {
        // A DigiXros card with the SAME req but no trash-material flag.
        static PLAIN_XROS: CardDef = CardDef {
            number: "T-PX",
            name: "PlainXrosmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(11),
            traits: &[crate::TypeTrait::XROS_HEART],
            digixros: &[XrosReq {
                materials: &[XrosMaterialSpec {
                    card_type: Some(CardType::Digimon),
                    traits: &["クロスハート"],
                    ..XrosMaterialSpec::EMPTY
                }],
                cost_reduction: 3,
                distinct_numbers: false,
                distinct_names: false,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN_XROS, &XROS_LV4, &PLAIN_MON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["T-PX".into()];
        g.players[0].trash = vec!["T-XH4".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![crate::XrosMaterialData::Trash(0)],
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory, before,
            "no DigiXros happened (trash material rejected)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PX".to_string()),
            "the Xros card stays in hand"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-XH4".to_string()),
            "the trash material untouched"
        );
    }
}
