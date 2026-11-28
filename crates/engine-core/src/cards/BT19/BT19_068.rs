//! BT19-068 Shademon（シェイドモン） — Digimon / Purple·Black / Lv.4 / DP 4000 / play 5 / Champion / Virus /
//!   [Unidentified]/[Twilight].
//! Digivolve: Purple·Black Lv.3: Cost 3 (the two single-colour OR lines of the dual-colour cost-area
//!   requirement, §4-24 — NEVER one `&[Purple,Black]` AND line).
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Twilight] or [Composite]
//!     trait among them to the hand. Trash the rest.
//!   [On Deletion] You may play 1 [Nene Amano] from your trash without paying the cost. Then, ＜Save＞.
//!   (Rule) Trait: Has [Composite] Type.
//! [Special Play Condition] DigiXros -2: [Nene Amano]
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3130 — you MAY then place this card under the [Nene Amano] you just played with the "then"
//!   ＜Save＞ part (i.e. ＜Save＞ resolves AFTER the play, and the just-played Nene is a valid host).

use crate::card_query::catalog::bt19_068 as query;
use crate::cards::prelude::*;

/// "[Nene Amano]" — the named Tamer card (alias-aware exact name).
fn is_nene(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_NENE_AMANO.matches(&d)
}

/// A card with the [Twilight] or [Composite] trait (rule-trait aware — [Composite] is a (Rule) trait).
fn twilight_or_composite(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::TRAIT_EXACT_TWILIGHT) || c.matches_trait(&query::TRAIT_EXACT_COMPOSITE)
}

// effect[0] [On Play]: reveal top 3, add 1 [Twilight]/[Composite] to hand, trash the rest.
fn on_play_reveal(ctx: &Ctx) -> RunResult {
    reveal_add_one_trash_rest(ctx, 3, twilight_or_composite)
}

// effect[1] [On Deletion]: "You may play 1 [Nene Amano] from your trash without paying the cost."
fn on_deletion_play_nene(ctx: &Ctx) -> RunResult {
    let play = pick_free_play_from_zones_step(ctx, &[Zone::Trash], is_nene)?;
    match play {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            Ok(ops_or_nothing(
                save_on_deletion_step(ctx)?.into_iter().collect(),
            ))
        })),
        None => Ok(ops_or_nothing(
            save_on_deletion_step(ctx)?.into_iter().collect(),
        )),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT19-068",
    name: "シェイドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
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
    ],
    traits: &[crate::TypeTrait::UNIDENTIFIED, crate::TypeTrait::TWILIGHT],
    rule_traits: &["合成型"],
    // DigiXros -2: 1 [Nene Amano] (the Tamer placed under as a material), cost reduced by 2.
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            name: crate::NameRequirement::Exact(&["天野ネネ"]),
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Twilight] or [Composite] trait among them to the hand. Trash the rest.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「トワイライト」/「合成型」を持つカード1枚を手札に加える。残りは破棄する。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「Twilight」/「合成型」特徵的卡片加入手牌。廢除其餘卡片。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“黑军”/“合成型”特征的卡牌加入手牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Nene Amano] from your trash without paying the cost. Then, ＜Save＞.",
                "【消滅時】自分のトラッシュから、「天野ネネ」1枚をコストを支払わずに登場できる。その後、≪セーブ≫。",
                "【消滅時】從我方廢卡區中，1張「天野寧寧」不需耗費消耗值即可登場。之後，《儲存》。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张“天野音音”。此后，《保存》。",
            ),
        },
    ],
    effects: &[
        // effect[0]: [On Play] reveal-add.
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_reveal(ctx),
            },
        ),
        // effect[1]: [On Deletion] the conditional optional play.
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_nene(ctx),
            },
        ),
    ],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NENE: CardDef = CardDef {
        number: "T-NENE",
        name: "天野ネネ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TWILIGHT_CARD: CardDef = CardDef {
        number: "T-TWI",
        name: "Twilightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::TWILIGHT],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 [Main] effect that deletes iid 1 (drives the [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal top 3, add the [Twilight] card, trash the rest.
    #[test]
    fn on_play_reveals_and_adds_twilight() {
        let reg = Registry::new(vec![&CARD, &TWILIGHT_CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-068".into()];
        // Deck top 3 (top = last): Twilight card on top, two plains beneath.
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-TWI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Preserve the default order of unrelated pending effects.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TWI"),
            "the [Twilight] card was added to hand"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-PLN").count(),
            2,
            "the rest were trashed"
        );
    }

    // Q3130: [On Deletion] play [Nene Amano] from trash free, THEN ＜Save＞ Shademon under that very Nene.
    #[test]
    fn on_deletion_plays_nene_then_saves_under_it() {
        let reg = Registry::new(vec![&CARD, &NENE, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50; // the free-played Nene gets a fresh iid
        g.players[0].battle.push(inst(1, &["BT19-068"])); // Shademon (the deletion target)
        g.players[0].battle.push(inst(2, &["T-DEL"])); // the deleter
        g.players[0].trash = vec!["T-NENE".into()]; // [Nene Amano] in trash to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseDigimon { min: 0, .. }
            ) {
                assert!(
                    e.game().players[0].battle.iter().any(|inst| inst
                        .stack()
                        .last()
                        .map(String::as_str)
                        == Some("T-NENE"))
                );
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Preserve the default order of unrelated pending effects.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon {
                    options, min: 0, ..
                } => e.answer_choice(Answer::Iids(vec![options[0]])),
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Shademon left the field"
        );
        let nene = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-NENE"))
            .expect("Nene played");
        assert!(
            nene.stack().iter().any(|x| x == "BT19-068"),
            "Shademon ＜Save＞d under the just-played [Nene Amano] (Q3130)"
        );
    }
}
