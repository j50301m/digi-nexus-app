//! EX10-006 Agumon（アグモン） — Digimon / Red·Black / Lv.3 / DP 1000 / play cost 3 / Rookie / Virus / [Reptile].
//! Number: EX10-006 · Name: Agumon · Card Type: Digimon · Colour: Red, Black · Level: 3 · DP: 1000 ·
//!   Cost: 3 · Attribute: Virus · Form: Rookie · Traits: [Reptile].
//! Digivolve:
//!   [Special Digivolution Condition] [Digivolve] [Koromon]: Cost 0
//!   (printed cost-area) Red/Black Lv.2: Cost 1  →  TWO single-colour OR lines (§4-24: a Red Lv.2 OR a
//!   Black Lv.2 source; NOT one source that must be both colours).
//! [Effect]
//!   [Start of Your Main Phase] You may return 1 [Virus] trait Digimon card with [Greymon] in its name
//!   from your trash to the hand.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)

use crate::card_query::catalog::ex10_006 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_006::RETURN_GATE;
use crate::decision::prompt::catalog::ex10_006::RETURN_PICK;

/// `[Start of Your Main Phase]`: you may return 1 [Virus] Digimon card with [Greymon] in name from
/// trash to hand.
fn start_of_main_return(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let matching: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::ex10_006::TRAIT_EXACT_1.matches(&d)
                    && query::NAME_CONTAINS_GREYMON.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if matching.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "you may" gate first.
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let options: Vec<CardId> = matching.iter().map(|(_, c)| c.clone()).collect();
        let chosen = ctx.pick_from_cards_prompt(options, 1, 1, &RETURN_PICK)?;
        let indices: Vec<usize> = chosen
            .iter()
            .filter_map(|&j| matching.get(j).map(|(i, _)| *i))
            .collect();
        if indices.is_empty() {
            return Ok(Outcome::Nothing);
        }
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-006",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // SDC: [Digivolve][Koromon]: Cost 0 — a BARE bracket (§2-3-1-2 exact name), and the face
        // carries no level/colour half, so neither is gated here.
        DigivolveReq {
            cost: 0,
            name_exact: Some("コロモン"),
            ..DigivolveReq::EMPTY
        },
        // Printed Red/Black Lv.2 cost-1 line → two mono-colour OR reqs.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Start of Your Main Phase]",
            "【自分のメインフェイズ開始時】",
            "【我方主要階段開始時】",
            "【我方的主要阶段开始时】",
        )),
        text: PromptText::new(
            "[Start of Your Main Phase] You may return 1 [Virus] trait Digimon card with [Greymon] in its name from your trash to the hand.",
            "【自分のメインフェイズ開始時】自分のトラッシュから、名称に「グレイモン」を含み特徴に「ウィルス種」を持つデジモンカード1枚を手札に戻せる。",
            "【我方主要階段開始時】從我方廢卡區中，可將1張名稱含有「暴龍獸」擁有「病毒種」特徵的數碼寶貝卡放回手牌。",
            "【我方的主要阶段开始时】可以从我方的废弃区中，将1张名称中包含“暴龙兽”且拥有“病毒种”特征的数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::StartOf(Phase::Main),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| start_of_main_return(ctx),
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

    static KOROMON: CardDef = CardDef {
        number: "EX10-002",
        name: "コロモン",
        card_type: CardType::DigiEgg,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Virus] Digimon card with [Greymon] in name (the return target).
    static GREYMON_V: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Virus,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    // A [Greymon]-name card that is NOT [Virus] (attribute gate fails).
    static GREYMON_D: CardDef = CardDef {
        number: "T-GREYD",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Data,
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A [Virus] Digimon WITHOUT [Greymon] in name (name gate fails).
    static VIRUS_NOTGREY: CardDef = CardDef {
        number: "T-VNG",
        name: "デビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        attribute: Attribute::Virus,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The under-card host (for the inherited DP grant test): a Lv.4 top over Agumon.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX10-006");
        assert_eq!(CARD.colors, &[Color::Red, Color::Black]);
        assert_eq!(CARD.attribute.as_trait(), ["ウィルス種"]);
        assert_eq!(CARD.level, 3);
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "SDC [Koromon] + Red Lv.2 + Black Lv.2 (OR-split)"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.name_exact == Some("コロモン") && d.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.colors == [Color::Red] && d.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.colors == [Color::Black] && d.cost == 1)
        );
        assert_eq!(CARD.persistent.len(), 1, "inherited [All Turns] +1000 DP");
        assert!(matches!(CARD.persistent[0].active_at, ActiveAt::Inherited));
    }

    // SDC: digivolves from a [Koromon] for cost 0.
    #[test]
    fn digivolves_from_koromon_for_cost_0() {
        let reg = Registry::new(vec![&CARD, &KOROMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX10-002"])); // a Koromon on the field
        g.players[0].hand = vec!["EX10-006".into()];
        g.players[0].deck = vec!["T-HOST".into()]; // §8-1-3 bonus draw
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                })
        );
        let mut e = Engine::new(g, &reg);
        // A Koromon source matches BOTH the SDC [Koromon]:0 line and the printed Lv.2 cost-1 line,
        // so the engine asks which cost to pay — pick the SDC (cost 0) mode.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "cost 0 → memory unchanged");
    }

    // [Start of Your Main Phase]: return a [Virus] [Greymon]-name card from trash; the non-Virus and
    // non-Greymon trash cards stay put.
    #[test]
    fn start_of_main_returns_virus_greymon() {
        let reg = Registry::new(vec![&CARD, &GREYMON_V, &GREYMON_D, &VIRUS_NOTGREY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX10-006"]));
        g.players[0].trash = vec!["T-GREY".into(), "T-GREYD".into(), "T-VNG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
            c.players[0].hand.iter().any(|x| x == "T-GREY"),
            "the [Virus] [Greymon] returned to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-GREYD"),
            "the non-[Virus] [Greymon] stays"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-VNG"),
            "the non-[Greymon] [Virus] stays"
        );
    }

    // Inherited [All Turns] +1000 DP: Agumon buried under a host adds +1000 to the carrier's DP.
    #[test]
    fn inherited_grants_plus_1000_dp() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        // Host (4000 DP) over Agumon (inherited box live) → +1000 → 5000.
        g.players[0].battle.push(inst(1, &["EX10-006", "T-HOST"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "carrier gains +1000 from Agumon inherited"
        );
        // A bare host (no Agumon under it) stays at 4000.
        g.players[0].battle.push(inst(2, &["T-HOST"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            4000,
            "no inherited grant without Agumon"
        );
    }
    /// The `[Special Digivolution Condition]` bracket is BARE, so it is a §2-3-1-2 EXACT
    /// name (`name_exact`), never the §2-3-1-3 "in its name" contains field. The SDC prints no level half either, so the level gate that used to ride this line is gone.
    ///
    /// Both fixtures are off-colour and off-level for the printed line, so the special line is the
    /// only one that can accept them — which is what makes the second assertion mean "the name
    /// criterion rejected it" and not "some other line happened not to match".
    #[test]
    fn special_line_reads_an_exact_name_not_a_contains() {
        static EXACT_SRC: CardDef = CardDef {
            number: "T-EX",
            name: "コロモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(2),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static CONTAINS_SRC: CardDef = CardDef {
            number: "T-CT",
            name: "コロモンster",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(2),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EXACT_SRC, &CONTAINS_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-EX"]));
        g.players[0].battle.push(inst(2, &["T-CT"]));
        g.players[0].hand = vec!["EX10-006".into()];
        g.players[0].deck = vec!["T-EX".into(), "T-EX".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "an exact [Koromon] satisfies the bare bracket"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "[Koromonster] only CONTAINS the bracketed name, so no line accepts it"
        );
    }
}
