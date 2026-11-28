//! BT12-064 Tuwarmon（ツワーモン） — Black Digimon, Lv.4, DP 6000, play cost 5, Champion, Virus, [Mutant]/[Xros Heart].
//! Digivolve: Black Lv.3: Cost 3 / Black Lv.4: Cost 1.
//! [Effect] [Special Digivolution Condition] [Digivolve] 3 from Lv.3 w/＜Save＞ in text
//!          [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's level 5 or lower Digimon. For
//!            every 2 cards in this Digimon's digivolution cards, add 1 to the maximum level you can
//!            choose with this effect.
//!          [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.) Then, place 1
//!            Digimon card with ＜Save＞ in its text from your trash under 1 of your Tamers.
//! [Inherited] [Opponent's Turn] While this Digimon has ＜Save＞ in its text, it gains ＜Blocker＞.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_064::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt12_064::SAVE_TRASH_PICK;
use crate::decision::prompt::catalog::bt12_064::SAVE_TRASH_TAMER_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "level 5 or lower" + "for every 2 cards in this Digimon's digivolution cards, add 1 to the max".
    let under = digivolution_card_count(ctx.game, me);
    let max_level = 5u8.saturating_add((under / 2) as u8);
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(max_level),
        false,
        &DEDIGIVOLVE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 1,
    }]))
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    match save_on_deletion_step(ctx)? {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            place_save_text_under_tamer(
                ctx,
                &SAVE_TRASH_PICK,
                &SAVE_TRASH_TAMER_PICK,
                &crate::card_query::catalog::bt12_064::SAVE_TEXT,
            )
        })),
        None => place_save_text_under_tamer(
            ctx,
            &SAVE_TRASH_PICK,
            &SAVE_TRASH_TAMER_PICK,
            &crate::card_query::catalog::bt12_064::SAVE_TEXT,
        ),
    }
}

fn inherited_blocker_while_save_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|card| crate::card_query::catalog::bt12_064::SAVE_TEXT.matches(&card))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-064",
    prints_save: true,
    name: "ツワーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 3 from a Lv.3 w/＜Save＞ in text.
        DigivolveReq {
            level: Some(3),
            cost: 3,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT, crate::TypeTrait::XROS_HEART],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.) Then, place 1 Digimon card with ＜Save＞ in its text from your trash under 1 of your Tamers.",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）。その後、自分のトラッシュから、≪セーブ≫の記述があるデジモンカード1枚を自分のテイマーの下に置く。",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）。之後，從我方廢卡區中，將1張有記載《儲存》的數碼寶貝卡放置在我方馴獸師下面。",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）。此后，从我方的废弃区中，将1张记述有《保存》的数码宝贝卡牌置于我方驯兽师的下方。",
            ),
        },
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
                "[When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's level 5 or lower Digimon. For every 2 cards in this Digimon's digivolution cards, add 1 to the maximum level you can choose with this effect.",
                "【進化時】Lv.5以下の相手のデジモン1体を≪退化1≫する。このデジモンの進化元2枚ごとに、この効果で選べるLv.+1。",
                "【進化時】將對方1隻Lv.5以下的數碼寶貝《退化1》。此數碼寶貝每有2張進化元卡，使用此效果可以選擇的Lv.+1。",
                "【进化时】将对方1只等级不高于Lv.5的数码宝贝《退化1》。此数码宝贝每持有2张进化源，通过此效果可以选择的Lv.+1。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_blocker_while_save_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {

    /// A top whose OWN 【消滅時】≪セーブ≫ is printed in its main box. §4-23-3: it has ＜Save＞ in
    /// its text even while nothing can make that box act.
    static SAVE_TOP: CardDef = CardDef {
        number: "T-SAVETOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top whose ＜Save＞ is printed only in its OWN inherited box — the case §4-23-3 names.
    /// The engine keeps ONE `prints_save` flag per card, so at this level it is the same fact as
    /// [`SAVE_TOP`]; both are here because the rule lists them separately.
    static SAVE_TOP_INHERITED: CardDef = CardDef {
        number: "T-SAVEINH",
        name: "Saveinhmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top that prints no ＜Save＞ anywhere.
    static NO_SAVE_TOP: CardDef = CardDef {
        number: "T-NOSAVE",
        name: "Nosavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_LV4: CardDef = CardDef {
        number: "T-F4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_LV3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_LV6: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    #[test]
    fn three_digivolve_lines_incl_save() {
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD));
        assert_eq!(CARD.digivolve.len(), 3);
        assert_eq!(CARD.digivolve[0].level, Some(3));
        assert_eq!(CARD.digivolve[1].level, Some(4));
        assert_eq!(CARD.digivolve[1].cost, 1);
        assert!(CARD.digivolve[2].prints_save);
        assert_eq!(CARD.digivolve[2].cost, 3);
    }

    // [When Digivolving]: with no under-cards, max level = 5 → a Lv.4 foe is ＜De-Digivolve 1＞'d, a
    // Lv.6 foe is NOT eligible.
    #[test]
    fn dedigivolves_level5_or_lower_base_cap() {
        let reg = Registry::new(vec![&CARD, &BASE3, &FOE_LV4, &FOE_LV3, &FOE_LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // A Lv.3 base → digivolve into Tuwarmon (cost 3). After digivolve, the stack has 1 under-card
        // (the base) → under_count = 1 → max_level = 5 + 0 = 5.
        g.players[0].battle.push(inst(1, &["T-B3"]));
        g.players[0].hand = vec!["BT12-064".into()];
        g.players[0].deck = vec!["T-B3".into(); 3];
        g.players[1].battle.push(inst(10, &["T-F3", "T-F4"])); // a Lv.4 top over a Lv.3 (eligible)
        g.players[1].battle.push(inst(11, &["T-F6"])); // a Lv.6 (NOT eligible at cap 5)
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
                // The Lv.4 foe (iid 10) is the only ≤5 eligible target.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The Lv.4 foe was ＜De-Digivolve 1＞'d → it is now the Lv.3.
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            foe.stack(),
            vec!["T-F3".to_string()],
            "Lv.4 foe de-digivolved to Lv.3"
        );
    }

    // dynamic cap: with 2+ under-cards (under_count >= 2), max_level = 6 → a Lv.6 foe becomes eligible.
    #[test]
    fn dynamic_max_level_extends_with_undercards() {
        let reg = Registry::new(vec![&CARD, &FOE_LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        // Tuwarmon already on the field with 2 under-cards (under_count = 2 → +1 max level = 6).
        g.players[0]
            .battle
            .push(inst(1, &["T-F6", "T-F6", "BT12-064"]));
        // The pick filter for this card's [When Digivolving] uses max_level(5 + 2/2 = 6).
        let cap = {
            let under = crate::cards::common::digivolution_card_count(&g, 1);
            5u8.saturating_add((under / 2) as u8)
        };
        assert_eq!(cap, 6, "2 under-cards → max level 6");
        // A Lv.6 opponent is now within the De-Digivolve filter.
        g.players[1].battle.push(inst(10, &["T-F6"]));
        let eligible = crate::FilterData::opponent_digimon()
            .max_level(cap)
            .legal(&g, &reg, 0);
        assert!(
            eligible.contains(&10),
            "Lv.6 foe eligible at the extended cap"
        );
    }

    // effect[1] [On Deletion]: ＜Save＞ Tuwarmon under a Tamer, then place a ＜Save＞-text Digimon from
    // trash too.
    #[test]
    fn on_deletion_saves_and_places_save_text_from_trash() {
        static SAVE_DGM: CardDef = CardDef {
            number: "T-SD",
            name: "Savedgm",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            prints_save: true,
            ..CardDef::EMPTY
        };
        static TAMER: CardDef = CardDef {
            number: "T-TAM",
            name: "Tammon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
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
        let reg = Registry::new(vec![&CARD, &SAVE_DGM, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-064"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[0].trash = vec!["T-SD".into()];
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the selected Tamer destination");
                    e.answer_choice(Answer::Indices(vec![0, host]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert!(
            tamer.stack().iter().any(|x| x == "BT12-064"),
            "Tuwarmon Saved under the Tamer"
        );
        assert!(
            tamer.stack().iter().any(|x| x == "T-SD"),
            "trash ＜Save＞-text Digimon placed under the Tamer"
        );
    }

    // inherited [Opponent's Turn]: a ＜Save＞-text carrier gains ＜Blocker＞.
    #[test]
    fn inherited_blocker_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-064", "BT12-064"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "＜Save＞ carrier gains ＜Blocker＞ on opp turn"
        );
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "off on your turn"
        );
    }
    /// §4-23-2: "this Digimon has ＜Save＞ in its text" is its TOP card's own print. The ＜Save＞
    /// on a buried digivolution card is that card's; the top's own — whether printed in its main
    /// box or in its own inherited box (§4-23-3) — is the Digimon's.
    #[test]
    fn the_carriers_top_decides_whether_it_has_save_in_its_text() {
        let granted = |top: &str| {
            let reg = Registry::new(vec![&CARD, &SAVE_TOP, &SAVE_TOP_INHERITED, &NO_SAVE_TOP]);
            let mut g = Game::new();
            g.turn = 1;
            g.next_iid = 30;
            g.players[0].battle.push(Instance::new(
                1,
                vec![
                    "T-SAVETOP".to_string(),
                    "BT12-064".to_string(),
                    top.to_string(),
                ],
            ));
            crate::has_keyword(&g, &reg, 1, Property::Blocker)
        };
        assert!(
            !granted("T-NOSAVE"),
            "a ＜Save＞ printer is buried under it, and that is the buried card's text"
        );
        assert!(
            granted("T-SAVETOP"),
            "the top prints ＜Save＞ in its own box"
        );
        assert!(
            granted("T-SAVEINH"),
            "and in its own inherited box (§4-23-3) counts too"
        );
    }
}
