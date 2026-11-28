//! EX11-023 Kaguyamon（カグヤモン） — Digimon / Yellow·Purple / Lv.6 / DP 12000 / play cost 12 / Mega / Data /
//!   [Puppet]/[LIBERATOR].
//! Digivolve: Yellow·Purple Lv.5: Cost 4.
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.5 w/[Puppet] trait: Cost 3
//! [Effect]
//!   ＜Alliance＞ ＜Scapegoat＞
//!   [When Digivolving] [End of Opponent's Turn] [Once Per Turn] Delete 1 of your opponent's Digimon
//!     with the lowest level.
//!   [All Turns] [Once Per Turn] When other Digimon are deleted, you may play 1 level 4 or lower
//!     [Puppet] trait Digimon card from your trash without paying the cost.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! (no official Q&A)
//!
//! - digivolve: printed Yellow·Purple Lv.5 line = §4-24 two single-colour OR lines (cost 4); the SDC
//!   "Lv.5 w/[Puppet] trait: Cost 3" = one trait line (no colour gate).
//!
//! References: §16-24, §16-32.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_023::LOWEST_PICK;
use crate::decision::prompt::catalog::ex11_023::PLAY_GATE;

/// The `delete_one_lowest_opponent` level metric: the target's EFFECTIVE level, existence
/// preserved. Ruling 57 invariant A (§2-9-2 "no Lv. / Lv.- IS no level" + **Q2807** + **Q3796**):
/// a LEVEL-LESS Digimon has no level, so it neither sets nor ties the level extreme, and with no
/// levelled Digimon on the board there is no lowest level at all. The previous `i32::MAX` sentinel
/// was right only while a levelled rival existed — with none, every candidate tied at the sentinel
/// and ALL of them read as "lowest".
fn level_metric(ctx: &Ctx, iid: Iid) -> CardNumber<i32> {
    ctx.level(&iid)
}

/// `[When Digivolving]`/`[End of Opponent's Turn][Once Per Turn]`: delete 1 of the opponent's
/// lowest-level Digimon.
fn delete_lowest(ctx: &Ctx) -> RunResult {
    delete_one_lowest_opponent(ctx, level_metric, &LOWEST_PICK)
}

/// "level 4 or lower [Puppet] trait Digimon card" (the trash-play candidate predicate).
fn level4_or_lower_puppet(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::ex11_023::TRAIT_EXACT_1.matches(&d)
}

/// `[All Turns][Once Per Turn]` `When::OnAnyDeletion`: when OTHER Digimon are deleted, you may play 1
/// level-≤4 [Puppet] Digimon from your trash for free.
fn on_other_deleted(ctx: &ActivationCtx) -> RunResult {
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    play_one_card_from_zones_gated(ctx, &[Zone::Trash], level4_or_lower_puppet, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX11-023",
    name: "カグヤモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24: the printed Yellow·Purple Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Puppet] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["パペット型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Alliance, Property::Scapegoat],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [End of Opponent's Turn] [Once Per Turn]",
                "【進化時】【相手のターン終了時】[ターンに1回]",
                "【進化時】【對方回合結束時】［每回合1次］",
                "【进化时】【对方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [End of Opponent's Turn] [Once Per Turn] Delete 1 of your opponent's Digimon with the lowest level.",
                "【進化時】【相手のターン終了時】[ターンに1回]最もLv.の低い相手のデジモン1体を消滅させる。",
                "【進化時】【對方回合結束時】［每回合1次］消滅對方1隻Lv.最低的數碼寶貝。",
                "【进化时】【对方的回合结束时】[每回合1次]消灭对方1只Lv.数值最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When other Digimon are deleted, you may play 1 level 4 or lower [Puppet] trait Digimon card from your trash without paying the cost.",
                "【お互いのターン】[ターンに1回]他のデジモンが消滅したとき、自分のトラッシュから、特徴に「パペット型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］其他數碼寶貝消滅時，從我方廢卡區中，1張擁有「玩偶型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当其它的数码宝贝被消灭时，可以从我方的废弃区中，不支付费用登场1张拥有“玩偶型”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| delete_lowest(ctx),
        };
        &[
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::EndOfOpponentTurn),
            Effect::new(
                When::OnAnyDeletion,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| on_other_deleted(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Puppet] Lv.3 Digimon (trash-play candidate).
    static PUPPET3: CardDef = CardDef {
        number: "T-PUP3",
        name: "Puppet3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A Lv.5 [Puppet] base to digivolve Kaguyamon from.
    static PUPPET5: CardDef = CardDef {
        number: "T-PUP5",
        name: "Puppet5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // Opponent Digimon at different levels (for the lowest-level pick).
    static OPP_L3: CardDef = CardDef {
        number: "T-O3",
        name: "OppLo",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_L5: CardDef = CardDef {
        number: "T-O5",
        name: "OppHi",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Alliance));
        assert!(CARD.properties.contains(&Property::Scapegoat));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["パペット型"] && r.cost == 3)
        );
    }

    // A p0 Tamer whose [Main] deletes iid 5 — an "other Digimon was deleted" driver.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(5),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [End of Opponent's Turn] (effect index 1): the same lowest-level delete on the OTHER window.
    // The empty trash keeps effect[2] silent, so the deletion this causes asks nothing.
    #[test]
    fn end_of_opponent_turn_deletes_lowest_level_opponent() {
        let reg = Registry::new(vec![&CARD, &PUPPET5, &OPP_L3, &OPP_L5]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — it is theirs to end
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-023"]));
        g.players[0].deck = vec!["T-PUP3".into(); 3];
        g.players[1].battle.push(inst(10, &["T-O3"])); // level 3 — the lowest
        g.players[1].battle.push(inst(11, &["T-O5"])); // level 5
        g.players[1].deck = vec!["T-O3".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[]);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-level opponent Digimon was deleted as their turn ended"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the higher-level one stays"
        );
        assert_eq!(c.turn, 0, "the turn did pass");
    }

    // [All Turns][OPT] (effect index 2), through the Engine: another Digimon dying lets Kaguyamon
    // play a level-≤4 [Puppet] out of the trash for free.
    #[test]
    fn other_deletion_plays_puppet_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &PUPPET3, &PUPPET5, &OPP_L3, &OPP_L5, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-023"]));
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        g.players[0].battle.push(inst(5, &["T-O3"])); // the bystander the Tamer deletes
        g.players[0].trash = vec!["T-PUP3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // T-PUP3 out of the trash
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "the bystander was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PUP3")),
            "the trash [Puppet] entered play"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-PUP3"),
            "…leaving the trash"
        );
        assert_eq!(c.memory, 5, "the play was free");
    }

    // [When Digivolving]: delete 1 of the opponent's LOWEST-level Digimon.
    #[test]
    fn when_digivolving_deletes_lowest_level_opponent() {
        let reg = Registry::new(vec![&CARD, &PUPPET5, &OPP_L3, &OPP_L5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PUP5"]));
        g.players[0].hand = vec!["EX11-023".into()];
        g.players[1].battle.push(inst(10, &["T-O3"])); // level 3 (lowest)
        g.players[1].battle.push(inst(11, &["T-O5"])); // level 5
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
                // The digivolve cost-line choice (PUPPET5 matches both the Yellow Lv.5 line and the
                // cheaper Lv.5 [Puppet] line → distinct costs prompt a ChooseMode) needs a Number.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "lowest-level opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the higher-level opponent stays"
        );
    }

    // [All Turns][OPT]: when ANOTHER Digimon is deleted → may play a level-≤4 [Puppet] from trash free.
    #[test]
    fn on_other_deleted_plays_puppet_from_trash() {
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let reg = Registry::new(vec![&CARD, &PUPPET3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-023"]));
        g.players[0].trash = vec!["T-PUP3".into()];
        g.players[1].battle.push(inst(5, &["T-PUP3"]));
        let facts = crate::state::CardAtEvent::capture(&g, &reg, 5);
        g.players[1].battle.pop();
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-023".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 5, // some OTHER Digimon was deleted
                    top: "T-PUP3".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts,
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match on_other_deleted(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::PlayCardFromZone {
                        payment: Payment::WithoutPaying,
                        zone: Zone::Trash,
                        ..
                    }
                )),
                "plays a level-≤4 [Puppet] from trash for free, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [All Turns][OPT] negative: SELF being the deleted Digimon does NOT trigger the box.
    #[test]
    fn self_deletion_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &PUPPET3]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-023"]));
        g.players[0].trash = vec!["T-PUP3".into()];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-023".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 1, // SELF was the one deleted
                    top: "EX11-023".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(matches!(
            on_other_deleted(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }
}
