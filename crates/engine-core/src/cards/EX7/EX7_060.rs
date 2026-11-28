//! EX7-060 Nidhoggmon（ニーズヘッグモン） — Digimon / Purple / Lv.6 / DP 11000 / play 11 / Mega / Virus / [Dark Dragon].
//! Digivolve: Purple Lv.5: Cost 3.
//! [Effect]
//!   [Trash] [Main] If you have 4 or fewer cards in your hand, play this card from your trash with the
//!     play cost reduced by 4.
//!   ＜Blocker＞
//!   [On Deletion] You may play 1 level 5 or lower Digimon card with the [Dark Dragon] or [Evil
//!     Dragon] trait from your trash without paying the cost.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//!
//! - effect[0] `[Trash][Main]` (`When::Main` + `ActiveAt::Trash`, player-DECLARABLE via
//!   `Action::ActivateTrashMain`, the BT20-096 idiom): condition "≤4 cards in hand"; then play THIS
//!   card FROM THE TRASH with the play cost reduced by 4 (`Op::PlayCardFromZone { zone: Trash,
//!   index: <this card's own trash index>, free: false, discount: 4, trigger_on_play: true }`). NOT
//!   free — the reduced remainder is still paid (§4-1 economy), so `[On Play]` (none here) would fire.
//! - properties ＜Blocker＞ (`Property::Blocker`, §16-1 engine-fixed).
//! - effect[1] `[On Deletion]`: optional "you may play 1 ≤Lv.5 [Dark Dragon]/[Evil Dragon] Digimon
//!   from your trash without paying the cost" (`play_one_card_from_zones_gated`, trash-only).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_060::PLAY_TRASH_GATE;

/// A ≤Lv.5 Digimon with the [Dark Dragon] or [Evil Dragon] trait (the `[On Deletion]` trash-play target).
fn dark_or_evil_dragon_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && (crate::card_query::catalog::ex7_060::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex7_060::TRAIT_EXACT_2.matches(&d))
}

/// `[Trash][Main]`: if you have ≤4 cards in hand, play THIS card from your trash at cost −4.
fn trash_main(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    // "If you have 4 or fewer cards in your hand."
    if ctx.game.hand_len(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    }
    // This card must be in the trash to activate its {Trash} effect — locate its own trash index.
    let Some(index) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: me,
        zone: Zone::Trash,
        index,
        payment: Payment::PrintedCost { discount: 4 }, // "with the play cost reduced by 4" — a discount, NOT a free play
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

/// `[On Deletion]`: you may play 1 ≤Lv.5 [Dark Dragon]/[Evil Dragon] Digimon from your trash free.
fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        dark_or_evil_dragon_le5,
        &PLAY_TRASH_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX7-060",
    name: "ニーズヘッグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Trash] [Main]",
                "[トラッシュ]【メイン】",
                "［廢卡區］【主要】",
                "[废弃区]【主要】",
            )),
            text: PromptText::new(
                "[Trash] [Main] If you have 4 or fewer cards in your hand, play this card from your trash with the play cost reduced by 4.＜Blocker＞",
                "[トラッシュ]【メイン】自分の手札が4枚以下なら、自分のトラッシュから、このカードを支払う登場コスト-4で登場させる。≪ブロッカー≫",
                "［廢卡區］【主要】若我方手牌在4張卡片以下，從我方廢卡區中，這張卡片耗費登場消耗值-4即可登場。《格擋》",
                "[废弃区]【主要】若我方持有的手牌不多于4张，则从我方的废弃区中，以需支付的登场费用-4登场此卡牌。\n《阻挡者》",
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
                "[On Deletion] You may play 1 level 5 or lower Digimon card with the [Dark Dragon] or [Evil Dragon] trait from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「魔竜型」/「邪竜型」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「魔龍型」/「邪龍型」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“魔龙型”/“邪龙型”特征且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_main(ctx),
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
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ≤Lv.5 [Dark Dragon] Digimon (the [On Deletion] trash-play target).
    static DD5: CardDef = CardDef {
        number: "T-DD5",
        name: "DarkDragon5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DARK_DRAGON],
        ..CardDef::EMPTY
    };
    // A non-dragon (control: never a target).
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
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
        g.memory = 5;
        g.next_iid = 60;
        g
    }

    // The `[Trash][Main]` is player-DECLARABLE end-to-end: `legal_actions` surfaces
    // `ActivateTrashMain` for the trash copy (≤4 hand), and acting it plays this card from the trash
    // at cost −4 (11 - 4 = 7 memory).
    #[test]
    fn trash_main_declarable_plays_self_at_discount_4() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.memory = 7; // exactly enough for the discounted cost (11 - 4)
        g.players[0].hand = vec!["T-FILL".into()]; // ≤4 hand
        g.players[0].trash = vec!["EX7-060".into()];
        let action = Action::ActivateTrashMain {
            player: 0,
            trash_idx: 0,
        };
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action),
            "legal_actions surfaces the {{Trash}}[Main] activation"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(action);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle, "the activation resolves");
        let c = e.committed();
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX7-060"),
            "this card left the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX7-060")),
            "…and entered the battle area"
        );
        assert_eq!(c.memory, 0, "paid the reduced cost 11 - 4 = 7");
    }

    // REVERT-PROOF for the ≤4-hand condition + the discount: 5 cards in hand → the logic does nothing.
    #[test]
    fn trash_main_skipped_with_more_than_four_in_hand() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["T-FILL".into(); 5]; // 5 > 4
        g.players[0].trash = vec!["EX7-060".into()];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX7-060".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 0 },
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            matches!(trash_main(&ctx).expect("runs"), crate::OutcomeData::Nothing),
            "skipped with >4 cards in hand"
        );
    }

    // The trash_main body directly: ≤4 hand → play THIS from trash at discount 4 (not free).
    #[test]
    fn trash_main_logic_plays_self_discounted() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].trash = vec!["T-FILL".into(), "EX7-060".into()]; // this card at trash index 1
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX7-060".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 0 },
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        )
        .test_from_trash(1);
        match trash_main(&ctx).expect("runs") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::PlayCardFromZone {
                        zone: Zone::Trash,
                        index: 1,
                        payment: Payment::PrintedCost { discount: 4 },
                        ..
                    }
                )),
                "plays this card from its own trash index at discount 4, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // The [On Deletion] candidate predicate admits a ≤Lv.5 dragon and rejects a non-dragon.
    #[test]
    fn on_deletion_predicate_admits_le5_dragon_only() {
        assert!(
            dark_or_evil_dragon_le5(LiveCard::loose(&DD5)),
            "the ≤Lv.5 dragon is a valid target"
        );
        assert!(
            !dark_or_evil_dragon_le5(LiveCard::loose(&PLAIN)),
            "a non-dragon is NOT a target"
        );
    }

    // [On Deletion]: accepting the gate plays a ≤Lv.5 [Dark Dragon] Digimon from trash for free.
    #[test]
    fn on_deletion_plays_le5_dragon_from_trash() {
        let reg = Registry::new(vec![&CARD, &DD5, &PLAIN]);
        let mut g = base_game();
        g.players[0].trash = vec!["T-DD5".into(), "T-PL".into()];
        // Gate yes, pick the (only) dragon candidate.
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX7-060".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 1,
                    top: "EX7-060".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match on_deletion(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::PlayCardFromZone {
                        payment: Payment::WithoutPaying,
                        zone: Zone::Trash,
                        ..
                    }
                )),
                "plays the ≤Lv.5 dragon from trash for free, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Box coverage: the same `[On Deletion]` (effect[1]) driven through `Engine` —
    // Nidhoggmon (11000) declares an attack into a 15000 defender and loses. The siblings build a
    // `Ctx` by hand, so the box never executed inside a run.
    #[test]
    fn on_deletion_through_engine_plays_le5_dragon() {
        static HUGE: CardDef = CardDef {
            number: "T-HUGE",
            name: "Hugemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(14),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DD5, &PLAIN, &HUGE]);
        let mut g = base_game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX7-060"]));
        g.players[0].trash = vec!["T-DD5".into(), "T-PL".into()];
        let mut foe = inst(10, &["T-HUGE"]);
        foe.suspended = true; // §11-2-6
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Nidhoggmon lost the battle and was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DD5")),
            "the ≤Lv.5 [Dark Dragon] was played from the trash"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PL".to_string()),
            "the non-dragon trash card stays"
        );
        assert_eq!(c.memory, 3, "the trash play was free");
    }

    // [On Deletion]: declining the gate plays nothing.
    #[test]
    fn on_deletion_declined_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &DD5]);
        let mut g = base_game();
        g.players[0].trash = vec!["T-DD5".into()];
        let answers = [Answer::Optional(None)];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX7-060".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 1,
                    top: "EX7-060".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                on_deletion(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "declining the gate plays nothing"
        );
    }
}
