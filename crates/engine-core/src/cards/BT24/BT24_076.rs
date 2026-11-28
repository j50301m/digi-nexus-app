//! BT24-076 WarGrowlmon（メガログラウモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Cyborg]/[Dark Dragon] (rule) / [Dark Dragon] Type.
//! Digivolve: Purple Lv.4: Cost 3.
//! [Effect]
//!   {Trash} [Main] If you have 4 or fewer cards in your hand, play this card with the play cost
//!     reduced by 2.
//!   [On Play] [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon.
//!   (Rule) Trait: Has [Dark Dragon] Type.
//! [Inherited]
//!   [On Deletion] You may play 1 level 4 or lower [Dark Dragon] or [Evil Dragon] trait Digimon
//!     card from your trash without paying the cost.
//! [Security] (none)
//! Q&A: Q5653 — a {Trash} effect can be triggered/activated ONLY while its card is in the trash.
//!
//! - effect[0] `{Trash}[Main]` (M13 `Action::ActivateTrashMain`, `ActiveAt::Trash` +
//!   `When::Main`, BT20-096 sibling): player-DECLARABLE from the trash (Q5653). Condition "≤4 cards
//!   in hand"; the body PLAYS this same trash copy (self-locates its index) with the play cost
//!   reduced by 2 — `Op::PlayCardFromZone { Zone::Trash, self_idx, discount: 2 }` (NOT free — the
//!   §4-1 economy still applies to the remaining cost; §7-1-3 floored at 0). `trigger_on_play: true`
//!   so the resulting play fires this card's own `[On Play]` (effect[1]). No decision here — the
//!   pick/delete belongs to the `[On Play]` that fires from the play.
//! - effect[1..2] `[On Play]`/`[When Digivolving]`: delete 1 opponent ≤Lv.4 Digimon (one body on
//!   two entries; skipped without a target).
//! - `(Rule) Trait: Has [Dark Dragon]` → `rule_traits: ["魔竜型"]` (surfaces via
//!   `base_traits`; NOT a printed trait, so kept separate).
//! - inherited `[On Deletion]` (`ActiveAt::Inherited`): "you may play 1 …" — a labeled yes/no gate
//!   then a mandatory pick over the ≤Lv.4 [Dark Dragon]/[Evil Dragon] Digimon in the trash, played
//!   free (`play_one_card_from_zones_gated`, common helper).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_076::ON_DELETION_GATE;
use crate::decision::prompt::catalog::bt24_076::TRASH_MAIN_DELETE;

/// effect[0] `{Trash}[Main]`: with ≤4 cards in hand, play THIS trash copy with the play cost −2.
fn trash_main(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    // "If you have 4 or fewer cards in your hand."
    if ctx.game.hand_len(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    }
    // Q5653: this card must still sit in the trash to activate a {Trash} effect. Locate its own copy
    // (identical copies are interchangeable — same id, same play).
    let Some(idx) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: me,
        zone: Zone::Trash,
        index: idx,
        payment: Payment::PrintedCost { discount: 2 },
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

/// effect[1..2] `[On Play]`/`[When Digivolving]`: delete 1 opponent ≤Lv.4 Digimon.
fn delete_le_lv4(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(4),
            false,
            &TRASH_MAIN_DELETE,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// "level 4 or lower [Dark Dragon] or [Evil Dragon] trait Digimon" — the inherited replay predicate.
fn dark_or_evil_dragon_le4(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::bt24_076::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt24_076::TRAIT_EXACT_2.matches(&d))
}

/// inherited `[On Deletion]`: you may play 1 ≤Lv.4 [Dark Dragon]/[Evil Dragon] Digimon from trash free.
fn on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        dark_or_evil_dragon_le4,
        &ON_DELETION_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT24-076",
    name: "メガログラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    rule_traits: &["魔竜型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Trash} [Main]",
                "{トラッシュ}【メイン】",
                "｛廢卡區｝【主要】",
                "{废弃区}【主要】",
            )),
            text: PromptText::new(
                "{Trash} [Main] If you have 4 or fewer cards in your hand, play this card with the play cost reduced by 2.",
                "{トラッシュ}【メイン】自分の手札が4枚以下なら、このカードを支払う登場コスト-2で登場させる。",
                "｛廢卡區｝【主要】若我方手牌在4張卡片以下，使這張卡片耗費登場消耗值-2登場。",
                "{废弃区}【主要】若我方持有的手牌不多于4张，则以需支付的登场费用-2登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon.",
                "【登場時】【進化時】Lv.4以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻Lv.4以下的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower [Dark Dragon] or [Evil Dragon] trait Digimon card from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「魔竜型」/「邪竜型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「魔龍型」/「邪龍型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“魔龙型”/“邪龙型”特征且等级不高于Lv.4的数码宝贝卡牌。",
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
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_le_lv4(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_le_lv4(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A ≤Lv.4 [Dark Dragon] trash replay candidate.
    static DDRAGON: CardDef = CardDef {
        number: "T-DD",
        name: "DarkDragonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DARK_DRAGON],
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
    // A p1 [Main] driver deleting the fixed iid 1 by effect (the inherited [On Deletion]
    // Engine-driven driver — pure `Ctx::new` calls don't leave trace attribution).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &PURPLE, &OPP3, &OPP5, &DDRAGON, &FILL])
    }

    #[test]
    fn data_lines() {
        assert!(
            test_base_traits(&CARD).any(|t| t == "魔竜型"),
            "(Rule) Dark Dragon trait"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(4) && r.cost == 3)
        );
    }

    // M13 {Trash}[Main]: with ≤4 hand, ActivateTrashMain plays this card from the trash with the
    // play cost −2 (pays 5 of 7), then its [On Play] deletes a ≤Lv.4 opponent Digimon.
    #[test]
    fn trash_main_plays_self_discounted_and_on_play_deletes() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // enough for cost 7 − 2 = 5
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PUR"])); // §4-22 purple field card
        g.players[0].hand = vec!["T-FILL".into()]; // ≤4 hand
        g.players[0].trash = vec!["BT24-076".into()];
        g.players[1].battle.push(inst(2, &["T-OPP3"])); // ≤Lv.4 → a delete target
        g.players[1].battle.push(inst(3, &["T-OPP5"])); // Lv.5 → NOT a target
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
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&2) && !options.contains(&3),
                        "only the ≤Lv.4 is targetable"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-076")),
            "WarGrowlmon was played from the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT24-076"),
            "left the trash"
        );
        assert_eq!(c.memory, 0, "paid 5 (cost 7 − 2)");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the ≤Lv.4 opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the Lv.5 survived"
        );
    }

    // Revert-proof for the ≤4-hand gate: 5 cards in hand → the {Trash}[Main] is not surfaced/runs.
    #[test]
    fn trash_main_gated_by_hand_over_four() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["T-FILL".into(); 5]; // 5 > 4
        g.players[0].trash = vec!["BT24-076".into()];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("BT24-076".into()),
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

    // [When Digivolving]: delete 1 opponent ≤Lv.4 Digimon.
    #[test]
    fn when_digivolving_deletes_le_lv4() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PUR"])); // the Lv.4 to digivolve
        g.players[0].hand = vec!["BT24-076".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(2, &["T-OPP3"]));
        g.players[1].battle.push(inst(3, &["T-OPP5"]));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the ≤Lv.4 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the Lv.5 survives"
        );
    }

    // Inherited [On Deletion]: play a ≤Lv.4 [Dark Dragon] Digimon from trash free (a non-matching
    // trash card is never a candidate).
    #[test]
    fn inherited_on_deletion_plays_dark_dragon_from_trash() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        // A host carrying WarGrowlmon as a buried digivolution card; deleting it fires the inherited box.
        g.players[0].battle.push(inst(1, &["BT24-076", "T-OPP5"])); // top T-OPP5 (Lv.5), under WarGrowlmon
        g.players[0].trash = vec!["T-DD".into(), "T-FILL".into()]; // only T-DD matches
        // The inherited run ignores the event (it plays from trash); drive it directly with a
        // placeholder event (a real [On Deletion] enqueue carries the full Event::Deleted payload).
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT24-076".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnDeletion,
            Some(PrintedOn::inherited("BT24-076".into())),
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let out = on_deletion_play(&ctx).expect("runs");
        let crate::OutcomeData::Sequence(ops) = out else {
            panic!("expected ops")
        };
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::PlayCardFromZone {
                    payment: Payment::WithoutPaying,
                    zone: Zone::Trash,
                    ..
                }
            )),
            "plays the ≤Lv.4 [Dark Dragon] card from the trash for free"
        );
    }

    // Box coverage: the inherited [On Deletion] box (effect[3]), driven end-to-end
    // through the engine — an effect deletes the buried host and the trash free-play resolves.
    #[test]
    fn inherited_on_deletion_engine_driven_plays_dark_dragon_from_trash() {
        let reg = Registry::new(vec![&CARD, &OPP5, &DDRAGON, &FILL, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 50;
        // WarGrowlmon buried under a Lv.5 top; p1 deletes the whole stacked instance by effect.
        g.players[0].battle.push(inst(1, &["BT24-076", "T-OPP5"]));
        g.players[0].trash = vec!["T-DD".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(20, &["T-OPP5"])); // §4-22 red source
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DD")),
            "the ≤Lv.4 [Dark Dragon] was played from the trash for free"
        );
    }
}
