//! BT11-081 MadLeomon: Armed Mode（マッドレオモン：アームドモード） — Purple Digimon, Lv.4, DP 5000, play cost 6, Champion, [Undead]/
//! [Bagra Army], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: [Opponent's Turn][Once Per Turn] When an effect adds cards to your opponent's hand, by
//!         trashing 1 of this Digimon's digivolution cards, ＜Draw 2＞. (Draw 2 cards from your deck.)
//!         [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//!         [Special Play Condition] DigiXros -2: [MadLeomon] × 1 Digimon card w/[Bagra Army] in
//!         traits
//! Inherited: [Opponent's Turn] When an effect trashes this card from digivolution cards, gain 1
//!            memory.
//! Security: (none)
//!
//! Boxes:
//!
//! - DigiXros -2: TWO max-1 slots — a [MadLeomon]-named card AND a [Bagra Army]-trait Digimon card
//!   (cost reduction 2 per material placed).
//!
//! References: Q1998, Q1999, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_081::TRASH_GATE;

static OPPONENT_HAND_GREW_DRAW_TWO_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::CardAddedToHand { player, count } = ctx.event.clone() else {
            return false;
        };

        if player == ctx.controller {
            return false;
        }
        if count == 0 {
            return false; // nothing was added
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashSelfDigivolution {
            count: 1,
            prompt: &crate::ctx::CHOSEN_TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
        }),
    }),
};

fn inherited_trashed_gain_memory(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { owner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() == owner {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: owner,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-081",
    prints_save: true,
    name: "マッドレオモン：アームドモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::BAGRA_ARMY],
    // DigiXros -2: [MadLeomon] × 1 Digimon card w/[Bagra Army] in traits (two max-1 slots).
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["マッドレオモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                card_type: Some(CardType::Digimon),
                traits: &["バグラ軍"],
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
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an effect trashes this card from digivolution cards, gain 1 memory.",
                "【相手のターン】このカードが効果で進化元から破棄されたとき、メモリー+1。",
                "【對方回合】此張卡片因效果而從進化元中被廢除時，記憶體+1。",
                "【对方的回合】当此卡牌因效果而从进化源中被丢弃时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When an effect adds cards to your opponent's hand, by trashing 1 of this Digimon's digivolution cards, ＜Draw 2＞. (Draw 2 cards from your deck.)",
                "【相手のターン】[ターンに1回]効果で相手の手札が増えたとき、このデジモンの進化元を、選んで1枚破棄することで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
                "【對方回合】［每回合1次］對方因效果而增加手牌時，選擇並廢除1張此數碼寶貝的進化元卡，並《2抽》（從我方的卡組中抽取2張卡片）。",
                "【对方的回合】[每回合1次]当对方的手牌因效果而增加时，可选择并丢弃此数码宝贝的1张进化源，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OpponentCardAddedToHand,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &OPPONENT_HAND_GREW_DRAW_TWO_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
        Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_trashed_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 [On Play] Digimon whose effect grows p1's OWN hand by 2 (an effect hand-add → M8 fires on
    // p0's MadLeomon as the OPPONENT-side reactor).
    static GROWER: CardDef = CardDef {
        number: "T-GROW",
        name: "Growmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 2,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MADLEO: CardDef = CardDef {
        number: "T-ML",
        name: "マッドレオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static BAGRA: CardDef = CardDef {
        number: "T-BG",
        name: "バグラモン-ish",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn]: p1's effect adds 2 to p1's hand → p0's MadLeomon trashes 1 under-card →
    // p0 draws 2.
    // An under-card that guards ITSELF from effect-trashing while it sits in a
    // digivolution stack ([X Antibody]'s inherited clause, `UnderCardGuard::NameIs`).
    static GUARDED_UNDER: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                    &const { crate::NameRef::test_exact("X抗体") },
                ))]
            }),
        }],
        ..CardDef::EMPTY
    };

    // §15-7-2 / §15-7-3 (Q2006 / Q1923): the sole digivolution card is guarded, so the
    // "by trashing 1 of this Digimon's digivolution cards" cost was NOT performed ⇒ no draw.
    #[test]
    fn a_guarded_digivolution_card_withholds_the_draw() {
        let reg = Registry::new(vec![&CARD, &GUARDED_UNDER, &GROWER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(stack(1, &["T-XAB", "BT11-081"]));
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].hand = vec!["T-GROW".into()];
        g.players[1].deck = vec!["T-FILL".into(); 5];
        let p0_hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        let ml = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("MadLeomon survives");
        assert_eq!(
            ml.stack().len(),
            2,
            "the guarded digivolution card was NOT trashed"
        );
        assert_eq!(
            c.players[0].hand.len(),
            p0_hand_before,
            "§15-7-3: the cost was not performed ⇒ no draw"
        );
    }

    #[test]
    fn opponent_hand_add_draws_two_by_trashing_under() {
        let reg = Registry::new(vec![&CARD, &UNDER, &GROWER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's (the opponent's) turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 50;
        // p0's MadLeomon WITH a digivolution card (the trash cost material).
        g.players[0].battle.push(stack(1, &["T-UND", "BT11-081"]));
        g.players[0].deck = vec!["T-FILL".into(); 5]; // p0's draw fuel
        g.players[1].hand = vec!["T-GROW".into()];
        g.players[1].deck = vec!["T-FILL".into(); 5];
        let p0_hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            )); // opt into the trash-cost draw
        }
        let c = e.committed();
        // p0 drew 2.
        assert_eq!(
            c.players[0].hand.len(),
            p0_hand_before + 2,
            "MadLeomon's controller drew 2"
        );
        // the under-card cost was paid (MadLeomon back to a 1-card stack).
        let ml = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(ml.stack().len(), 1, "the under-card trash cost was paid");
    }

    // DigiXros -2: [MadLeomon] × [Bagra Army] → cost 6 − 4 = 2.
    #[test]
    fn digixros_two_materials_reduces_cost() {
        let reg = Registry::new(vec![&CARD, &MADLEO, &BAGRA, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-081".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].battle.push(stack(1, &["T-ML"])); // the [MadLeomon] material
        g.players[0].battle.push(stack(2, &["T-BG"])); // the [Bagra Army] material
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![]));
        }
        assert_eq!(
            before - e.committed().memory,
            2,
            "DigiXros -2 ×2: 6 − 4 = 2 paid"
        );
    }

    static DELETER81: CardDef = CardDef {
        number: "T-DEL81",
        name: "Deletermon81",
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

    // [On Deletion] <Save>: may place this card under one of your Tamers.
    #[test]
    fn on_deletion_save_places_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER81]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(stack(1, &["BT11-081"]));
        g.players[0].battle.push(stack(2, &["T-TM"]));
        g.players[0].battle.push(stack(3, &["T-DEL81"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(tamer.stack().iter().any(|x| x == "BT11-081"));
    }

    // inherited [Opponent's Turn] `When::ThisDigivolutionCardTrashed` (M1): buried under a host;
    // an EFFECT deletes the whole stack on the OWNER's opponent's turn → gain 1 memory.
    #[test]
    fn inherited_gains_memory_when_trashed_by_effect_on_opponents_turn() {
        static HOST81: CardDef = CardDef {
            number: "T-HOST81",
            name: "Hostmon81",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        static DEL81B: CardDef = CardDef {
            number: "T-DEL81B",
            name: "Delmon81B",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashBottomDigivolution {
                                iid: ctx.game.test_reference(1),
                                count: Declared::Fixed(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST81, &DEL81B]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(stack(1, &["BT11-081", "T-HOST81"]));
        g.players[1].battle.push(stack(9, &["T-DEL81B"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(c.players[0].trash.iter().any(|x| x == "BT11-081"));
        assert_eq!(c.memory, 1, "p0 gained 1 memory");
    }
}
