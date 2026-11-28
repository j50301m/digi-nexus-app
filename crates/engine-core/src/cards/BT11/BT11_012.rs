//! BT11-012 Shoutmon X3（シャウトモンX3） — Red/Yellow Digimon, Lv.4, DP 6000, play cost 7, Champion,
//!         [Composite]/[Xros Heart], Data.
//! Digivolve: Red Lv.3: Cost 3 / Yellow Lv.3: Cost 3.
//! Effect: ＜Material Save 2＞ (When this Digimon would be deleted, you may place 2 cards in this
//!           Digimon's DigiXros requirements from this Digimon's digivolution cards under 1 of your
//!           Tamers.)
//!         [Start of Your Turn] By deleting this Digimon, gain 1 memory.
//!         [On Play] Reveal the top 3 cards of your deck. Add 2 cards with [Xros Heart] and/or
//!           [Blue Flare] in their traits among them to your hand. Place the rest at the bottom of
//!           your deck in any order.
//!         [Special Play Condition] DigiXros -2: [Shoutmon] × [Ballistamon] × [Dorulumon]
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: 2-colour line = TWO single-colour OR lines (Red Lv.3 cost 3 / Yellow Lv.3 cost 3).
//!
//! - `[On Play]`: reveal top 3, add UP TO 2 cards with [Xros Heart] and/or [Blue Flare] in their
//!   traits — a single mass group (Q2056: add as many as possible, so min = min(candidates, 2),
//!   max 2). Rest → deck bottom.
//!
//! - DigiXros -2: [Shoutmon] × [Ballistamon] × [Dorulumon] (three named max-1 slots).
//!
//! References: Q2057, §15-7-2.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_012::GROUP_XROS_HEART_OR_BLUE_FLARE;

// §16-21 activation gate. The keyword's number is part of the keyword's printed name, not a
// promise about the board: the pick that follows is locked to min(x, matching), so a stack
// holding fewer still saves what it has.
use crate::decision::prompt::catalog::bt11_012::MAT_SAVE_GATE;
use crate::decision::prompt::catalog::bt11_012::MAT_SAVE_PROMPT;
use crate::decision::prompt::catalog::bt11_012::REVEAL_PICK;
use crate::decision::prompt::catalog::bt11_012::SELF_DELETE_GATE;

fn material_save_2(ctx: &ActivationCtx) -> RunResult {
    material_save(ctx, 2, &MAT_SAVE_GATE, &MAT_SAVE_PROMPT)
}

fn xros_heart_or_blue_flare(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt11_012::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt11_012::TRAIT_EXACT_2.matches(&d)
}

static START_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SELF_DELETE_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        }),
    }),
};

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, xros_heart_or_blue_flare);
            // "Add 2 …" — mandatory-as-available (Q2056): pick exactly min(available, 2).
            let n = eligible.len().min(2) as u8;
            let to_hand_offsets = if n == 0 {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_XROS_HEART_OR_BLUE_FLARE.clone()),
                        eligible,
                        min: n,
                        max: n,
                    }],
                    &REVEAL_PICK,
                )?
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-012",
    name: "シャウトモンX3",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COMPOSITE, crate::TypeTrait::XROS_HEART],
    properties: &[Property::MaterialSave(2)],
    // DigiXros -2: [Shoutmon] × [Ballistamon] × [Dorulumon] — three named max-1 slots.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["シャウトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["バリスタモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ドルルモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] By deleting this Digimon, gain 1 memory.",
                "【自分のターン開始時】このデジモンを消滅させることで、メモリー+1。",
                "【我方回合開始時】消滅此數碼寶貝，記憶體+1。",
                "【我方的回合开始时】可消灭此数码宝贝，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 2 cards with [Xros Heart] and/or [Blue Flare] in their traits among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「クロスハート」か「ブルーフレア」を持つカード2枚を手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中2張擁有「Xros Heart」或「Blue Flare」特徵的卡片加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中2张拥有“Xros Heart”或“蓝色闪耀”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Material Save 2＞ (When this Digimon would be deleted, you may place 2 cards in this Digimon's DigiXros requirements from this Digimon's digivolution cards under 1 of your Tamers.)",
                "≪マテリアルセーブ2≫（このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカード2枚を自分のテイマー1体の下に置ける）",
                "《儲存資料2》（此數碼寶貝將消滅時，可將在此數碼寶貝的數碼合體條件中的2張進化元卡放置在我方1隻馴獸師下面）",
                "《素材保存2》（当此数码宝贝将要被消灭时，可以将此数码宝贝的数码合体条件中的2张进化源卡牌置于我方1张驯兽师的下方）",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| material_save_2(ctx),
            },
        ),
        Effect::staged(
            When::StartOf(Phase::Unsuspend),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_TURN_STAGES,
            },
        ),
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHOUTMON: CardDef = CardDef {
        number: "T-SH",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static BALLISTA: CardDef = CardDef {
        number: "T-BA",
        name: "バリスタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static XH_CARD: CardDef = CardDef {
        number: "T-XH",
        name: "XrosHeartmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static BF_CARD: CardDef = CardDef {
        number: "T-BF",
        name: "Blueフレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 → add the [Xros Heart] AND the [Blue Flare] card (2 of them); filler to bottom.
    #[test]
    fn on_play_adds_two_xros_heart_or_blue_flare() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &XH_CARD, &BF_CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-012".into()];
        // revealed offsets 0..3: XH(o0), BF(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-BF".into(), "T-XH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Indices(vec![0, 1])); // add both eligible
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XH".to_string()),
            "[Xros Heart] added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BF".to_string()),
            "[Blue Flare] added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "filler to deck bottom"
        );
    }

    // [Start of Your Turn]: opt in → delete self, gain 1 memory. (Rig per BT10-088: phase set to
    // Unsuspend, then AdvancePhase fires the [Start of Your Turn] box.)
    #[test]
    fn start_of_turn_self_delete_gains_memory() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SH", "BT11-012"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // opt into the self-delete
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "Shoutmon X3 deleted itself"
        );
        assert_eq!(c.memory, 1, "gained 1 memory");
    }

    // §15-7-2: this Digimon can't be deleted by effects ⇒ the "by deleting this Digimon"
    // cost was not executed ⇒ NO memory is gained.
    #[test]
    fn an_undeletable_self_withholds_the_memory() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        let mut me = inst(1, &["T-SH", "BT11-012"]);
        me.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(me);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(guard < 10, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the self-delete cost was blocked"
        );
        assert_eq!(
            c.memory, 0,
            "§15-7-2: the cost was not executed ⇒ no memory"
        );
    }

    // [Start of Your Turn]: declining (Q2057 optional) keeps it alive, no memory.
    #[test]
    fn start_of_turn_optional_decline() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SH", "BT11-012"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "declined → still alive"
        );
        assert_eq!(c.memory, 0, "no memory gained on decline");
    }

    // DigiXros -2 with all three materials → cost 7 − 6 = 1.
    #[test]
    fn digixros_three_materials_reduces_cost() {
        static DORULU: CardDef = CardDef {
            number: "T-DO",
            name: "ドルルモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &BALLISTA, &DORULU, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-012".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].battle.push(inst(1, &["T-SH"]));
        g.players[0].battle.push(inst(2, &["T-BA"]));
        g.players[0].battle.push(inst(3, &["T-DO"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
                crate::XrosMaterialData::Battle(3),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![]));
        }
        assert_eq!(
            before - e.committed().memory,
            1,
            "DigiXros -2 ×3: 7 − 6 = 1 paid"
        );
    }

    static DELETER12: CardDef = CardDef {
        number: "T-DEL12",
        name: "Deletermon12",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    // <Material Save 2>: WouldBeDeletedSelf — with two DigiXros materials underneath and a Tamer in
    // play, deleting this Digimon offers saving up to 2 materials under the Tamer.
    #[test]
    fn material_save_places_digixros_materials_under_tamer() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &BALLISTA, &TAMER, &DELETER12]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-SH", "T-BA", "BT11-012"]));
        g.players[0].battle.push(inst(2, &["T-TM"]));
        g.players[0].battle.push(inst(3, &["T-DEL12"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-SH") && tamer.stack().iter().any(|x| x == "T-BA"),
            "both DigiXros materials saved under the Tamer"
        );
    }
}
