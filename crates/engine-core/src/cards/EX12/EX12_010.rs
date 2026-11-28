//! EX12-010 Greymon（グレイモン） — Digimon / Red·Black / Lv.4 / DP 5000 / play cost 5 / Champion / Vaccine /
//!   [Dinosaur]/[ME]/[VB].
//! Digivolve: Red·Black 3 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Agumon] in name or w/[ME]/[VB] trait: Cost 2
//! [Effect]
//!   ＜Raid＞
//!   [On Play] [When Digivolving] You may return 1 Digimon card with [Greymon] in its name or the
//!   [ME] or [VB] trait from your trash to the hand.
//! [Inherited Effect]
//!   ＜Raid＞ (When this Digimon attacks, you may change the attack target to 1 of your opponent's
//!   unsuspended Digimon with the highest DP.)
//! [Security] (none)
//!
//! Q&A references: Q6735.

use crate::card_query::catalog::ex12_010 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_010::RETURN_GATE;
use crate::decision::prompt::catalog::ex12_010::RETURN_PICK;

/// A DIGIMON card with [Greymon] in its name (§2-3-1-3 contains) or the [ME] or [VB] trait.
fn greymon_name_or_me_vb_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_CONTAINS_GREYMON.matches(&d)
            || (crate::card_query::catalog::ex12_010::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::ex12_010::TRAIT_EXACT_2.matches(&d)))
}

/// `[On Play]`/`[When Digivolving]`: you may return 1 matching Digimon card from the trash to
/// the hand (labeled gate → mandatory pick; skipped silently with no candidate).
fn return_one_from_trash(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(greymon_name_or_me_vb_digimon)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&picked) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((trash_idx, _)) = cands.get(picked).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![trash_idx],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-010",
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24: the printed Red·Black Lv.3 line = two single-colour OR lines (cost 3).
        DigivolveReq {
            colors: &[Color::Red],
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
        // SDC "Lv.3 w/[Agumon] in name or w/[ME]/[VB] trait: Cost 2" — one line per alternative,
        // each carrying the Lv.3 bound (Q6735-family).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("アグモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["ME"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["VB"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DINOSAUR,
        crate::TypeTrait::ME,
        crate::TypeTrait::VB,
    ],
    properties: &[Property::Raid],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] You may return 1 Digimon card with [Greymon] in its name or the [ME] or [VB] trait from your trash to the hand.",
            "【登場時】【進化時】自分のトラッシュから、名称に「グレイモン」を含むか特徴「ME」/「VB」を持つデジモンカード1枚を手札に戻せる。",
            "【登場時】【進化時】從我方廢卡區中，可將1張名稱包含「暴龍獸」或擁有「ME」/「VB」特徵的數碼寶貝卡放回手牌。",
            "【登场时】【进化时】可以从我方的废弃区中，将1张名称中包含“暴龙兽”或拥有“ME”/“VB”特征的数码宝贝卡牌放回到手牌中。",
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
                run: |ctx| return_one_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_one_from_trash(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        // [Inherited] ＜Raid＞ — active while a digivolution card, any turn.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Raid)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Greymon]-NAMED Digimon trash card (name-contains match; no [ME]/[VB]).
    static MG: CardDef = CardDef {
        number: "T-MG",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A [Greymon]-named TAMER — excluded by the "Digimon card" gate.
    static GREY_TAMER: CardDef = CardDef {
        number: "T-GTAMER",
        name: "グレイモン Fan",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A plain Lv.3 Red Digimon named "Agumon" (no [ME]/[VB]) — the SDC name line at cost 2
    // beats the standard Red line at cost 3.
    static AGU: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [VB]-trait Digimon trash card (trait-alternative return target).
    static VB: CardDef = CardDef {
        number: "T-VB",
        name: "Vbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX12-010");
        assert_eq!(CARD.colors, &[Color::Red, Color::Black]);
        assert_eq!(
            CARD.digivolve.len(),
            5,
            "2 §4-24 colour lines + 3 SDC alternative lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("アグモン") && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ME"] && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["VB"] && r.cost == 2)
        );
        assert!(
            CARD.properties.contains(&Property::Raid),
            "printed ＜Raid＞"
        );
        assert_eq!(
            CARD.effects.len(),
            2,
            "[On Play] + [When Digivolving] share the body"
        );
        assert_eq!(CARD.persistent.len(), 1, "the inherited ＜Raid＞ grant");
    }

    // [On Play]: returns the [Greymon]-NAMED Digimon from the trash (name-contains); the
    // Greymon-named TAMER is not a candidate ("Digimon card" gate).
    #[test]
    fn on_play_returns_greymon_named_digimon_not_tamer() {
        let reg = Registry::new(vec![&CARD, &MG, &GREY_TAMER, &FILL]);
        let mut g = base_game();
        g.memory = 5;
        g.players[0].hand = vec!["EX12-010".into()];
        g.players[0].trash = vec!["T-GTAMER".into(), "T-MG".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Only T-MG is offered (the Tamer fails the Digimon-card gate) → index 0 = T-MG.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MG"),
            "MetalGreymon returned to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-GTAMER"),
            "the Greymon-named Tamer stays in the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-MG"),
            "T-MG left the trash"
        );
    }

    // SDC + [When Digivolving]: digivolving from a plain "Agumon" Lv.3 rides the name-contains
    // SDC line at cost 2 (not the standard cost-3 colour line); the return then fires on the
    // [VB]-trait trash card.
    #[test]
    fn sdc_from_agumon_costs_two_and_when_digivolving_returns_vb() {
        let reg = Registry::new(vec![&CARD, &AGU, &VB, &FILL]);
        let mut g = base_game();
        g.memory = 2; // exactly the SDC cost — the cost-3 colour line could not be paid
        g.players[0].battle.push(inst(1, &["T-AGU"]));
        g.players[0].hand = vec!["EX12-010".into()];
        g.players[0].trash = vec!["T-VB".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The Red source satisfies BOTH the cost-3 colour line and the cost-2 SDC name
                // line → a ChooseMode over the sorted deduped costs ["2", "3"]; 0 = the SDC cost.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let top = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .and_then(|i| i.stack_top())
            .map(String::as_str);
        assert_eq!(top, Some("EX12-010"), "digivolved onto Agumon");
        assert_eq!(crate::memory_from(c, 0), 0, "paid the SDC cost 2 (2 → 0)");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VB"),
            "the [VB] card returned to hand"
        );
        assert!(c.players[0].trash.is_empty(), "trash emptied by the return");
    }

    // Declining the gate → nothing returned ("You may …").
    #[test]
    fn declined_gate_returns_nothing() {
        let reg = Registry::new(vec![&CARD, &MG, &FILL]);
        let mut g = base_game();
        g.memory = 5;
        g.players[0].hand = vec!["EX12-010".into()];
        g.players[0].trash = vec!["T-MG".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MG"),
            "T-MG stays in the trash"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "nothing returned when declined"
        );
    }
    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Raid);
    }
}
