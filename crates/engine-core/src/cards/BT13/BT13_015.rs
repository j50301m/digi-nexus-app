//! BT13-015 RizeGreymon（ライズグレイモン） — Digimon / Red,Yellow / Lv.5 / DP 7000 / play 7 / digivolve Red,Yellow 4 from Lv.4
//! Traits: Cyborg · Form Ultimate · Attribute Vaccine
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] 3 from [GeoGreymon]
//!   [When Digivolving] You may play 1 [Marcus Damon] from your hand without paying the cost.
//!   [All Turns][Once Per Turn] When one of your red or yellow Tamers is deleted, place 1 [Marcus
//!     Damon] from your trash on top of your security stack face down.
//! [Inherited] [All Turns][Once Per Turn] When one of your red or yellow Tamers is deleted, place 1
//!   [Marcus Damon] from your trash on top of your security stack face down.
//! [Security] (none)
//! Q&A: Q2274 — when a red/yellow [Marcus Damon] is deleted, you MAY place THAT just-deleted [Marcus
//!   Damon] from the trash onto your security (it is in the trash by the time the trigger resolves).
//!   The deletion reactor reads the broadcast `Event::Deleted { top, owner }` to gate "your red/yellow
//!   Tamer"; the placement uses `Op::ToSecurityFromTrash { top: true }`. "place 1 [Marcus Damon]" is a
//!   forced pick once a [Marcus Damon] is in the trash (a single optional-by-availability mandatory).

use crate::card_query::catalog::bt13_015 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_015::PLACE_SEC_PICK;
use crate::decision::prompt::catalog::bt13_015::PLAY_MARCUS_GATE;
use crate::decision::prompt::catalog::bt13_015::PLAY_MARCUS_PICK;

// [When Digivolving]: you may play 1 [Marcus Damon] from your hand for free.
fn when_digivolving_play_marcus(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::PRINTED_1.matches(&d))
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_MARCUS_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .map(|&i| ctx.game.own_hand()[i].clone())
            .collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_MARCUS_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

// [All Turns][OPT] (printed + inherited): when one of your red/yellow Tamers is deleted, place 1
// [Marcus Damon] from your trash on top of your security stack face down.
fn on_red_yellow_tamer_deleted(ctx: &Ctx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.as_ref().is_some_and(|f| {
                f.is_tamer && (f.colors.contains(&Color::Red) || f.colors.contains(&Color::Yellow))
            })
    }) {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    // "place 1 [Marcus Damon] from your trash …" — a forced pick once one is in the trash.
    let marcus: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::PRINTED_1.matches(&d))
        })
        .map(|(i, _)| i)
        .collect();
    if marcus.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = marcus
        .iter()
        .map(|&i| ctx.game.trash(p)[i].clone())
        .collect();
    let Some(&pos) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &PLACE_SEC_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&index) = marcus.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
        player: p,
        index,
        top: true,
        face_up: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-015",
    name: "ライズグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] 3 from [GeoGreymon] (bare bracket = exact name).
        DigivolveReq {
            name_exact: Some("ジオグレイモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] You may play 1 [Marcus Damon] from your hand without paying the cost.",
                "【進化時】自分の手札から、「大門大」1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌中，1張「大門大」不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张“大门大”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When one of your red or yellow Tamers is deleted, place 1 [Marcus Damon] from your trash on top of your security stack face down.",
                "【お互いのターン】[ターンに1回]赤か黄の自分のテイマーが消滅したとき、自分のトラッシュから、「大門大」1枚を自分のセキュリティの上に裏向きで置く。",
                "【雙方回合】［每回合1次］我方紅色或黃色馴獸師消滅時，從我方廢卡區中，1張「大門大」背面朝上放置在我方安全區上。",
                "【双方的回合】[每回合1次]当我方的红色或黄色驯兽师被消灭时，从我方的废弃区中，将1张“大门大”正面朝下置于我方安防区的最上方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When one of your red or yellow Tamers is deleted, place 1 [Marcus Damon] from your trash on top of your security stack face down.",
                "【お互いのターン】[ターンに1回]赤か黄の自分のテイマーが消滅したとき、自分のトラッシュから、「大門大」1枚を自分のセキュリティの上に裏向きで置く。",
                "【雙方回合】［每回合1次］我方紅色或黃色馴獸師消滅時，從我方廢卡區中，1張「大門大」背面朝上放置在我方安全區上。",
                "【双方的回合】[每回合1次]当我方的红色或黄色驯兽师被消灭时，从我方的废弃区中，将1张“大门大”正面朝下置于我方安防区的最上方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_play_marcus(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_red_yellow_tamer_deleted(ctx),
            },
        ),
        // Inherited [All Turns][OPT]: same reactor while buried.
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_red_yellow_tamer_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GEOGREYMON: CardDef = CardDef {
        number: "T-GEO",
        name: "ジオグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static MARCUS: CardDef = CardDef {
        number: "T-MARC",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Special digivolve [Digivolve] 3 from [GeoGreymon]; [When Digivolving] plays Marcus free.
    #[test]
    fn special_digivolve_from_geogreymon_plays_marcus() {
        let reg = Registry::new(vec![&CARD, &GEOGREYMON, &MARCUS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5; // the [GeoGreymon] line costs 3
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GEO"])); // a GeoGreymon source
        g.players[0].hand = vec!["BT13-015".into(), "T-MARC".into()];
        g.players[0].deck = vec!["T-MARC".into()]; // §8-1-3 draw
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Two qualifying digivolve lines (cost 3 [GeoGreymon] special condition vs cost 4
                // standard): pick label index 0 = the cost-3 GeoGreymon line under test.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5 - 3, "the [GeoGreymon] line cost 3");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MARC")),
            "Marcus was played for free"
        );
    }

    // [All Turns][OPT]: deleting your red/yellow Tamer places a [Marcus Damon] from trash to security.
    #[test]
    fn deleting_tamer_places_marcus_to_security() {
        // A test-only Option that deletes a chosen field instance (to delete the Tamer by an effect).
        fn delete_first_tamer(ctx: &Ctx) -> RunResult {
            let p = ctx.controller;
            let iid = ctx.game.battle(p).find_map(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .filter(|d| d.is_tamer())
                    .map(|_| i.iid())
            });
            match iid {
                Some(iid) => Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid,
                }])),
                None => Ok(crate::OutcomeData::Nothing),
            }
        }
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killer",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_first_tamer(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MARCUS, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-015"])); // RizeGreymon on field → printed box live
        g.players[0].battle.push(inst(2, &["T-MARC"])); // a Marcus Damon Tamer to be deleted
        g.players[0].hand = vec!["T-KILL".into()];
        g.players[0].trash = vec!["T-MARC".into()]; // a [Marcus Damon] in the trash to place
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // A [Marcus Damon] moved from the trash onto the security stack top.
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-MARC"),
            "a [Marcus Damon] placed on the security top"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "security grew by 1"
        );
    }

    // Inherited [All Turns][OPT] (box #2): the SAME reactor while RizeGreymon is BURIED under a
    // top card (not the printed box's own #1, live only while it is the top of its own stack).
    #[test]
    fn inherited_deleting_tamer_places_marcus_to_security() {
        fn delete_first_tamer(ctx: &Ctx) -> RunResult {
            let p = ctx.controller;
            let iid = ctx.game.battle(p).find_map(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .filter(|d| d.is_tamer())
                    .map(|_| i.iid())
            });
            match iid {
                Some(iid) => Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid,
                }])),
                None => Ok(crate::OutcomeData::Nothing),
            }
        }
        static KILLER15B: CardDef = CardDef {
            number: "T-KILLB",
            name: "KillerB",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_first_tamer(ctx),
            })],
            ..CardDef::EMPTY
        };
        static TOP15: CardDef = CardDef {
            number: "T-TOP15",
            name: "T-TOP15",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP15, &MARCUS, &KILLER15B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // Buried, so ONLY the inherited box (#2) is live — the printed box (#1) is not.
        g.players[0].battle.push(inst(1, &["BT13-015", "T-TOP15"]));
        g.players[0].battle.push(inst(2, &["T-MARC"])); // a Marcus Damon Tamer to be deleted
        g.players[0].hand = vec!["T-KILLB".into()];
        g.players[0].trash = vec!["T-MARC".into()]; // a [Marcus Damon] in the trash to place
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-MARC"),
            "a [Marcus Damon] placed on the security top"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "security grew by 1"
        );
    }
}
