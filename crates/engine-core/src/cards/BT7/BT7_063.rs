//! BT7-063 DarkKnightmon（ダークナイトモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Dark Knight], Virus.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: [On Play] You may place 1 [SkullKnightmon] and/or 1 [DeadlyAxemon] from your hand and/or
//!         trash in this Digimon's digivolution cards in any order.
//!         [All Turns] When this Digimon is deleted, you may play 1 [SkullKnightmon] and/or 1
//!         [DeadlyAxemon] from this Digimon's digivolution cards suspended without paying their
//!         memory costs.
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt7_063 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_063::ON_PLAY_DA_PICK;
use crate::decision::prompt::catalog::bt7_063::ON_PLAY_PLACE;
use crate::decision::prompt::catalog::bt7_063::ON_PLAY_SK_PICK;
use crate::decision::prompt::catalog::bt7_063::PLAY_BOTH_GATE;
use crate::decision::prompt::catalog::bt7_063::PLAY_ONE_GATE;
use crate::decision::prompt::catalog::bt7_063::PLAY_PICK;

fn is_skullknightmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d)
}
fn is_deadlyaxemon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_2.matches(&d)
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<_> = [
        (CardZone::Hand, ctx.game.own_hand()),
        (CardZone::Trash, ctx.game.trash(p)),
    ]
    .into_iter()
    .flat_map(|(zone, cards)| {
        cards
            .iter()
            .enumerate()
            .map(move |(index, card)| (zone, index, card.clone()))
    })
    .filter(|(_, _, card)| {
        ctx.registry
            .get(card)
            .is_some_and(|d| is_skullknightmon(d) || is_deadlyaxemon(d))
    })
    .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let groups = [
        (
            &ON_PLAY_SK_PICK,
            is_skullknightmon as fn(LiveCard<'_>) -> bool,
        ),
        (&ON_PLAY_DA_PICK, is_deadlyaxemon),
    ]
    .into_iter()
    .map(|(prompt, accept)| {
        PromptGroup::selection(
            prompt,
            cands
                .iter()
                .enumerate()
                .filter_map(|(i, (_, _, card))| {
                    ctx.registry.get(card).is_some_and(accept).then_some(i)
                })
                .collect(),
            (0, 1),
        )
    })
    .collect();
    let chosen = ctx.for_ordered_placement(
        ctx.pick_grouped_or_none_prompt(
            cands.iter().map(|(_, _, card)| card.clone()).collect(),
            groups,
            cands.iter().map(|(zone, _, _)| *zone).collect(),
            &ON_PLAY_PLACE,
        ),
        &[],
    )?;
    let cards = chosen
        .into_iter()
        .filter_map(|i| cands.get(i))
        .map(|(zone, index, _)| match zone {
            CardZone::Hand => UnderCardPlacement::Hand {
                index: *index,
                bottom: true,
            },
            _ => UnderCardPlacement::Trash {
                player: p,
                index: *index,
                bottom: true,
            },
        })
        .collect();
    Ok(Outcome::Sequence(
        Simultaneous::PlaceCardsUnder {
            order: PlacementOrder::Selected,
            host: me,
            cards,
        }
        .into_ops(),
    ))
}

fn would_be_deleted(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(instance) = ctx.game.instance(&host) else {
        return Ok(Outcome::Nothing);
    };
    let candidates = |accept: fn(LiveCard<'_>) -> bool| -> Vec<(usize, CardId)> {
        instance
            .under_cards_with_ids(ctx.registry)
            .filter(|(_, _source_id, card)| accept(*card))
            .map(|(index, source_id, _card)| (index, source_id.to_string()))
            .collect()
    };
    let skulls = candidates(is_skullknightmon);
    let axes = candidates(is_deadlyaxemon);
    if skulls.is_empty() && axes.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Q1623: both names present means both or neither.
    let gate = if !skulls.is_empty() && !axes.is_empty() {
        &PLAY_BOTH_GATE
    } else {
        &PLAY_ONE_GATE
    };
    ctx.activate_selection(gate, |ctx| {
        let mut sources = Vec::new();
        for candidates in [skulls, axes] {
            if candidates.is_empty() {
                continue;
            }
            let locations: Vec<_> = candidates
                .iter()
                .map(|&(position, _)| (host.clone(), position))
                .collect();
            if let Some(card) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Under,
                    ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
                )?
                .first()
                .cloned()
            {
                sources.push(PlaySource::Under { card });
            }
        }
        Ok(Outcome::Sequence(
            Simultaneous::PlayWithoutPaying {
                sources,
                trigger_on_play: true,
                enters_suspended: true,
                then_grant: None,
            }
            .into_ops(),
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-063",
    name: "ダークナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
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
    traits: &[crate::TypeTrait::DARK_KNIGHT],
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
                "[On Play] You may place 1 [SkullKnightmon] and/or 1 [DeadlyAxemon] from your hand and/or trash in this Digimon's digivolution cards in any order.",
                "【登場時】自分の手札かトラッシュから、「スカルナイトモン」と「デッドリーアックスモン」1枚ずつを好きな順番でこのデジモンの進化元に置ける。",
                "【登場時】從我方的手牌或廢卡區中，可以將「骷髏騎士獸」和「致命巨斧獸」各1張依任意順序放置在此數碼寶貝的進化元。",
                "【登场时】可以从我方的手牌或废弃区中，将1张“骷髅骑士兽”和1张“致命巨斧兽”自选顺序置于此数码宝贝的进化源中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon is deleted, you may play 1 [SkullKnightmon] and/or 1 [DeadlyAxemon] from this Digimon's digivolution cards suspended without paying their memory costs.",
                "【お互いのターン】このデジモンが消滅するとき、このデジモンの進化元から、「スカルナイトモン」と「デッドリーアックスモン」1枚ずつをコストを支払わずにレスト状態で登場できる。",
                "【雙方回合】此數碼寶貝將消滅時，從此數碼寶貝的進化元，「骷髏騎士獸」和「致命巨斧獸」各1張不需耗費消耗值即可以休息狀態登場。",
                "【双方的回合】当此数码宝贝将要被消灭时，可以从此数码宝贝的进化源中，不支付费用登场1张休息状态的“骷髅骑士兽”和1张休息状态的“致命巨斧兽”。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SK: CardDef = CardDef {
        number: "T-SK",
        name: "スカルナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DA: CardDef = CardDef {
        number: "T-DA",
        name: "デッドリーアックスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: place a SkullKnightmon from hand AND a DeadlyAxemon from trash under DarkKnightmon
    // (Q1622 — mix hand/trash).
    #[test]
    fn on_play_places_from_hand_and_trash() {
        let reg = Registry::new(vec![&CARD, &SK, &DA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        // DarkKnightmon already on the field (skip the digivolve; drive its [On Play] via a fresh play).
        g.players[0].hand = vec!["BT7-063".into(), "T-SK".into()];
        g.players[0].trash = vec!["T-DA".into()];
        g.memory = 10;
        g.players[0].trash.push("T-DA".into());
        g.ensure_card_ids();
        let hand_copy =
            serde_json::to_value(&g.players[0].hand[1]).unwrap()["identity"]["cid"].clone();
        let trash_copy =
            serde_json::to_value(&g.players[0].trash[1]).unwrap()["identity"]["cid"].clone();
        let unchosen_copy =
            serde_json::to_value(&g.players[0].trash[0]).unwrap()["identity"]["cid"].clone();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision().unwrap().prompt.selection_order, vec![0, 1, 2]);
        assert_eq!(
            e.resume(Answer::Indices(vec![2, 0])),
            StepResult::Idle,
            "one answer chooses both source copies and their placement order"
        );
        let c = e.committed();
        let dk = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT7-063"))
            .expect("ダークナイトモン");
        assert!(
            dk.stack().contains(&"T-SK".to_string()),
            "SkullKnightmon placed under"
        );
        assert!(
            dk.stack().contains(&"T-DA".to_string()),
            "DeadlyAxemon placed under"
        );
        assert_eq!(
            dk.slots()
                .iter()
                .take(2)
                .map(|slot| serde_json::to_value(&slot.card).unwrap()["identity"]["cid"].clone())
                .collect::<Vec<_>>(),
            vec![hand_copy, trash_copy],
            "bottom-to-top order preserves the chosen physical copies"
        );
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .map(|card| serde_json::to_value(card).unwrap()["identity"]["cid"].clone())
                .collect::<Vec<_>>(),
            vec![unchosen_copy]
        );
        assert!(c.players[0].hand.is_empty());
    }

    // Q1623: both or neither, before deletion.
    #[test]
    fn would_be_deleted_plays_both_suspended_for_free() {
        let reg = Registry::new(vec![&CARD, &SK, &DA, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (p1 attacks); DarkKnightmon belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.cant_play_from_trash_by_effect = Some(0);
        g.next_iid = 20;
        // p0's DarkKnightmon (7000) over [SkullKnightmon, DeadlyAxemon] digivolution cards.
        let dk = stack_of(1, &["T-SK", "T-DA", "BT7-063"], true); // suspended → a valid attack target
        g.players[0].battle.push(dk);
        // p1's big attacker deletes it in battle.
        let mut atk = stack_of(10, &["T-FOE"], false);
        atk.entered_turn = 0;
        g.players[1].battle.push(atk);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // DarkKnightmon is gone; both SkullKnightmon and DeadlyAxemon are back on p0's field,
        // suspended, played for free.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "DarkKnightmon deleted"
        );
        let sk = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-SK"));
        let da = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DA"));
        assert!(
            sk.is_some_and(|i| i.suspended),
            "SkullKnightmon played suspended"
        );
        assert!(
            da.is_some_and(|i| i.suspended),
            "DeadlyAxemon played suspended"
        );
        assert_eq!(
            c.memory, 0,
            "played for free (no memory change from the plays)"
        );
    }

    // Declined materials follow their host to the trash.
    #[test]
    fn would_be_deleted_decline_plays_neither() {
        let reg = Registry::new(vec![&CARD, &SK, &DA, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-SK", "T-DA", "BT7-063"], true));
        let mut atk = stack_of(10, &["T-FOE"], false);
        atk.entered_turn = 0;
        g.players[1].battle.push(atk);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-SK".to_string()),
            "SkullKnightmon stays in trash"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-DA".to_string()),
            "DeadlyAxemon stays in trash"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SK"))
        );
    }
}
