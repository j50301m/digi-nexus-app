//! BT12-042 RizeGreymon（ライズグレイモン） — Yellow/Red Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Cyborg], Vaccine.
//! Digivolve: Yellow/Red Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 3 from [GeoGreymon]
//!         [When Digivolving] If you have a yellow or red Tamer in play, gain 1 memory.
//!         [All Turns][Once Per Turn] When one of your Tamers is deleted, place 1 [Marcus Damon] from
//!           your trash on top of your security stack face down.
//! Inherited: [All Turns][Once Per Turn] When one of your Tamers is deleted, place 1 [Marcus Damon]
//!            from your trash on top of your security stack face down.
//! Security: (none)
//!
//! - digivolve: the printed Yellow/Red Lv.4 cost-4 line PLUS the special line `[Digivolve] 3 from
//!   [GeoGreymon]` (bare-bracket name → `name_exact`, §2-3-1, alias-aware).
//! - effect[1] `[When Digivolving]`: if you have a yellow OR red Tamer in play → gain 1 memory.
//! - effect[2] (printed) AND effect[3] (inherited) are the SAME body (`When::OnAnyDeletion`): on ANY
//!   turn, when one of YOUR Tamers is deleted (`Event::Deleted`, owner == controller, deleted top is a
//!   Tamer), find a [Marcus Damon] copy in your trash and place it on top of your security stack face
//!   down (`Op::ToSecurityFromTrash { top: true }`). `[Once Per Turn]` (each box has its own OPT key).

use crate::card_query::catalog::bt12_042 as query;
use crate::cards::prelude::*;

fn controls_yellow_or_red_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
            d.is_tamer() && (d.has_color(Color::Yellow) || d.has_color(Color::Red))
        })
    })
}

fn when_digivolving_gain_memory(ctx: &Ctx) -> RunResult {
    if controls_yellow_or_red_tamer(ctx) {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

// Shared by the printed [All Turns] box AND the inherited box: when one of YOUR Tamers is deleted,
// place 1 [Marcus Damon] from your trash onto your security stack TOP face down.
fn on_tamer_deleted_place_marcus(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if !ctx
        .event
        .deletions()
        .iter()
        .any(|m| m.owner == ctx.controller && m.facts.as_ref().is_some_and(|f| f.is_tamer))
    {
        return Ok(Outcome::Nothing);
    }
    let Some(index) = ctx.game.trash(p).iter().position(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| query::PRINTED_1.matches(&d))
    }) else {
        return Ok(Outcome::Nothing); // no Marcus in trash → no-op
    };
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
        player: p,
        index,
        top: true,
        face_up: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-042",
    name: "ライズグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 3 from [GeoGreymon]
        DigivolveReq {
            cost: 3,
            name_exact: Some("ジオグレイモン"),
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
                "[When Digivolving] If you have a yellow or red Tamer in play, gain 1 memory.",
                "【進化時】黄か赤の自分のテイマーがいるとき、メモリー＋1。",
                "【進化時】場上存在我方黃色或紅色馴獸師時，記憶體+1。",
                "【进化时】当我方的场上存在黄色或红色驯兽师时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When one of your Tamers is deleted, place 1 [Marcus Damon] from your trash on top of your security stack face down.",
                "【お互いのターン】［ターンに1回］自分のテイマーが消滅したとき、自分のトラッシュから、「大門大」1枚を自分のセキュリティの上に裏向きで置く。",
                "【雙方回合】［每回合1次］我方馴獸師消滅時，從我方廢卡區中，1張「大門大」背面朝上放置在我方安全區上。",
                "【双方的回合】[每回合1次]当我方的驯兽师被消灭时，从我方的废弃区中，将1张“大门大”正面朝下置于我方安防区最上方。",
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
                "[All Turns][Once Per Turn] When one of your Tamers is deleted, place 1 [Marcus Damon] from your trash on top of your security stack face down.",
                "【お互いのターン】[ターンに1回]自分のテイマーが消滅したとき、自分のトラッシュから、「大門大」1枚を自分のセキュリティの上に裏向きで置く。",
                "【雙方回合】［每回合1次］我方馴獸師消滅時，從我方廢卡區中，1張「大門大」背面朝上放置在我方安全區上。",
                "【双方的回合】[每回合1次]当我方的驯兽师被消灭时，从我方的废弃区中，将1张“大门大”正面朝下置于我方的安防区最上方。",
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
                run: |ctx| when_digivolving_gain_memory(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_tamer_deleted_place_marcus(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_tamer_deleted_place_marcus(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW_TAMER: CardDef = CardDef {
        number: "T-YT",
        name: "YellowTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static MARCUS: CardDef = CardDef {
        number: "T-MARC",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GEO: CardDef = CardDef {
        number: "T-GEO",
        name: "ジオグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Main] card that deletes a chosen field card (drives the Event::Deleted broadcast).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
                    let f = crate::FilterData::your_digimon().card_type(None);
                    let t = ctx.pick_digimon(f, false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A red Lv.6 that only a RED Lv.5 may digivolve into.
    static RED6: CardDef = CardDef {
        number: "T-R6",
        name: "Red6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 1,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // The card prints a yellow-to-red name plate and two Digivolve Cost circles, one yellow and one
    // red — it is a DUAL-colour card, and the file listed only yellow because the `_P1` face does.
    // A card's own colours are what other cards' colour requirements read. Drop `Color::Red` from
    // `colors` to fail.
    #[test]
    fn rizegreymon_is_a_red_source_too() {
        let reg = Registry::new(vec![&CARD, &RED6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-042"]));
        g.players[0].hand = vec!["T-R6".into()];
        g.players[0].deck = vec!["T-R6".into()]; // §8-1-3 bonus draw source
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }),
            "a red Lv.5 requirement accepts RizeGreymon"
        );
    }

    #[test]
    fn special_digivolve_from_geogreymon() {
        let special = CARD
            .digivolve
            .iter()
            .find(|r| r.name_exact == Some("ジオグレイモン"))
            .expect("special line");
        assert_eq!(special.cost, 3);
    }

    // [When Digivolving] with a yellow Tamer in play → +1 memory.
    //
    // GEO (mono-yellow Lv.4) now satisfies BOTH the split colour line (yellow, cost 4) AND
    // the named [GeoGreymon] special line (cost 3) — pre-split, GEO lacked Red so the AND-encoded
    // colour line rejected it and only the cost-3 line ever applied, so this test's answer loop never
    // needed to handle a cost `ChooseMode`. It does now: a bare `Answer::Bool` fed to a `ChooseMode`
    // decision is not consumed, so the unguarded `while AwaitDecision` loop spun forever until this
    // fix. Picks the cheaper line (index 0 of the sorted-distinct costs [3, 4]) to keep the original
    // memory arithmetic.
    #[test]
    fn when_digivolving_gains_memory_with_tamer() {
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER, &GEO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GEO"])); // GeoGreymon to digivolve from
        g.players[0].battle.push(inst(2, &["T-YT"])); // yellow Tamer in play
        g.players[0].hand = vec!["BT12-042".into()];
        g.players[0].deck = vec!["T-GEO".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| &d.kind) {
                Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "the digivolve must resolve, not hang on decisions"
        );
        // 3 - 3 (digivolve cost) + 1 (When Digivolving) = 1.
        assert_eq!(
            e.committed().memory,
            1,
            "+1 memory from the yellow Tamer in play"
        );
    }

    // Regression: "a yellow or red Tamer in play" is the Tamer's CURRENT colour. A
    // printed-blue Tamer an effect made yellow (§2-2 gained colour, Q1728) IS a yellow Tamer — the
    // memory fires. (The printed read answered "blue" and gained nothing.)
    #[test]
    fn when_digivolving_gains_memory_with_a_tamer_that_is_yellow_only_by_effect() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BT",
            name: "BlueTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &GEO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GEO"]));
        let mut tamer = inst(2, &["T-BT"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT12-042".into()];
        g.players[0].deck = vec!["T-GEO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| &d.kind) {
                Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "the Tamer is yellow NOW ⇒ 3 − 3 + 1"
        );
    }

    // [All Turns] (printed): a yellow Tamer of yours is deleted → place a [Marcus Damon] from trash on
    // security top, face down.
    #[test]
    fn tamer_deleted_places_marcus_on_security() {
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER, &MARCUS, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-042"])); // RizeGreymon (printed box)
        g.players[0].battle.push(inst(2, &["T-YT"])); // the yellow Tamer to delete
        g.players[0].battle.push(inst(3, &["T-DEL"])); // deleter
        g.players[0].trash = vec!["T-MARC".into()]; // a Marcus in trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let opts: Vec<crate::Iid> = e
                .decision()
                .and_then(|d| match d.kind.selection_kind() {
                    DecisionKind::ChooseDigimon { options, .. } => Some(options.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            r = if opts.contains(&2) {
                e.answer_choice(Answer::Iids(vec![2])) // delete the yellow Tamer
            } else if !opts.is_empty() {
                e.answer_choice(Answer::Iids(opts.into_iter().take(1).collect()))
            } else {
                e.answer_choice(Answer::Bool(true))
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-MARC"),
            "Marcus placed on the security TOP"
        );
        assert!(
            c.players[0].security.last().is_some_and(|s| !s.faceup),
            "placed face down"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-MARC"),
            "Marcus left the trash"
        );
    }

    // effect[2] inherited (same body): a Tamer of yours is deleted → place a Marcus from trash on
    // security top face down. RizeGreymon must be buried (ActiveAt::Inherited fires only then).
    #[test]
    fn inherited_tamer_deleted_places_marcus_on_security() {
        static TOPMON: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER, &MARCUS, &DELETER, &TOPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-042", "T-TOP"])); // RizeGreymon buried under a top
        g.players[0].battle.push(inst(2, &["T-YT"])); // the yellow Tamer to delete
        g.players[0].battle.push(inst(3, &["T-DEL"])); // deleter
        g.players[0].trash = vec!["T-MARC".into()]; // a Marcus in trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let opts: Vec<crate::Iid> = e
                .decision()
                .and_then(|d| match d.kind.selection_kind() {
                    DecisionKind::ChooseDigimon { options, .. } => Some(options.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            r = if opts.contains(&2) {
                e.answer_choice(Answer::Iids(vec![2])) // delete the yellow Tamer
            } else if !opts.is_empty() {
                e.answer_choice(Answer::Iids(opts.into_iter().take(1).collect()))
            } else {
                e.answer_choice(Answer::Bool(true))
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-MARC"),
            "Marcus placed on the security TOP via the inherited box"
        );
        assert!(
            c.players[0].security.last().is_some_and(|s| !s.faceup),
            "placed face down"
        );
    }
}
