//! ST21-14 Believe in Our Friendship（友情を信じて） — Purple Option, play cost 3, [ADVENTURE].
//! Effect: While you have a Digimon or Tamer with the [ADVENTURE] trait on the field, you can
//!         ignore this card's color requirements.
//!         [Main] Reveal the top 3 cards of your deck. Add 1 card with the [ADVENTURE] trait
//!         among them to the hand. Return the rest to the bottom of the deck. Then, place this
//!         card in the battle area.
//!         [Main] ＜Delay＞ (By trashing this card after the placing turn, activate the effect.)
//!         ・Gain 2 memory.
//! Inherited: (none)
//! Security: [Security] Place this card in the battle area.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st21_14::ADD_PICK;

fn adventure_digimon_or_tamer(d: &FieldCard<'_>) -> bool {
    (d.is_digimon() || d.is_tamer())
        && adventure(d, &crate::card_query::catalog::st21_14::TRAIT_EXACT_1)
}

fn use_requirement(card: &FieldCard<'_>) -> bool {
    adventure_digimon_or_tamer(card)
}

/// On-use `[Main]` / not the ＜Delay＞: reveal 3, add 1 [ADVENTURE] card (any type), rest to
/// the deck bottom, then place this card in the battle area.
fn main_reveal_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &revealed,
                |argument_0| {
                    adventure(
                        argument_0,
                        &crate::card_query::catalog::st21_14::TRAIT_EXACT_1,
                    )
                },
                &ADD_PICK,
            )?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(to_hand_offsets)],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}

use crate::decision::prompt::catalog::st21_14::DELAY_GATE;

/// In-battle ＜Delay＞ payload: trash this Option (the activation cost), then gain 2 memory.
const DELAY_PAYLOAD_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // On USE this second [Main] runs with `self_iid == None` (the Option isn't a field
        // instance yet) — the ST12-15 self-guard makes it a no-op there.
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: paying the ＜Delay＞ trash is the player's choice — the gate is the
        // run's first question.

        // §16-17: trashing this Option is the ＜Delay＞ activation cost.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST21-14",
    name: "友情を信じて",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::ADVENTURE],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將這張卡片放置在戰鬥區。",
                "【安防】此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Reveal the top 3 cards of your deck. Add 1 card with the [ADVENTURE] trait among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴に「アドベンチャー」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「大冒險」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“大冒险”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞ (By trashing this card after the placing turn, activate the effect.)・Gain 2 memory.",
                "【メイン】≪ディレイ≫（置いた次のターン以降にこのカードを破棄することで、効果を発揮する）・メモリー+2。",
                "【主要】《延遲》（在放置後的下一個回合之後廢除此張卡片，即可發揮效果）・記憶體+2。",
                "【主要】《延迟》（在放置的下个回合或之后，可丢弃此卡牌，并发动效果）\n·内存值+2。",
            ),
        },
    ],
    effects: &[
        // On-use [Main] (Hand): reveal-add + place in battle.
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_reveal_then_place(ctx),
        }),
        // In-battle ＜Delay＞ [Main] (Top): trash this + gain 2 memory.
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PAYLOAD_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A non-purple [ADVENTURE] Tamer: satisfies ONLY the waiver, never the purple colour req.
    static ADVTAMER: CardDef = CardDef {
        number: "T-ADVT",
        name: "Adventure Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // Two distinct [ADVENTURE] cards in the reveal (one a Tamer — "1 card", any type).
    static ADVA: CardDef = CardDef {
        number: "T-ADVA",
        name: "Adv-A-mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static ADVB: CardDef = CardDef {
        number: "T-ADVB",
        name: "Adv-B-Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A trait-less card: must NOT be offered by the add.
    static NON: CardDef = CardDef {
        number: "T-NON",
        name: "Nonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static PLAIN3: CardDef = CardDef {
        number: "T-PLN3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &ADVTAMER, &ADVA, &ADVB, &NON, &PLAIN3, &FILLER])
    }

    // Waiver on (a red [ADVENTURE] Tamer, no purple field card) → the purple Option is
    // usable. The [Main]: only the [ADVENTURE] cards are offered (the trait-less card is
    // not), the chosen one goes to the hand, the REST go to the deck BOTTOM preserving the
    // revealed top→bottom order, the Option lands in the battle area, and its ＜Delay＞ is
    // §16-17-locked this turn.
    #[test]
    fn main_adds_one_adventure_rest_to_bottom_and_places_in_battle() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-ADVT"));
        g.players[0].hand = vec!["ST21-14".into()];
        // Vec order = bottom → top: the reveal sees T-ADVB (offset 0), T-ADVA (1), T-NON (2).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-NON".into(),
            "T-ADVA".into(),
            "T-ADVB".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(
                &mut e,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }
            ),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("decision");
        assert_eq!(d.prompt.label.as_ref(), Some(ADD_PICK.text()));
        match d.kind.selection_kind() {
            DecisionKind::ChooseCards {
                options, min, max, ..
            } => {
                assert_eq!(
                    options,
                    &vec!["T-ADVB".to_string(), "T-ADVA".to_string()],
                    "only [ADVENTURE] cards are offered — the trait-less one is not"
                );
                assert_eq!((*min, *max), (1, 1), "the add is mandatory");
            }
            other => panic!("expected ChooseCards, got {other:?}"),
        }
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![1])),
            StepResult::Idle
        ); // take T-ADVA
        let c = e.committed();
        assert_eq!(c.memory, 2, "use cost 3 paid");
        assert_eq!(c.players[0].hand, vec!["T-ADVA".to_string()]);
        assert_eq!(
            c.players[0].deck,
            vec![
                "T-NON".to_string(),
                "T-ADVB".to_string(),
                "T-FILL".to_string()
            ],
            "the rest went to the deck bottom in revealed top→bottom order"
        );
        let opt = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("ST21-14"))
            .expect("the Option should be in the battle area");
        assert_eq!(opt.entered_turn, 1, "§16-17: the placing turn is recorded");
        assert!(!c.players[0].trash.iter().any(|x| x == "ST21-14"));
        // §16-17 same-turn lock (engine-side, `can_activate_main`): not activatable now.
        assert!(
            !legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: opt.iid }),
            "the ＜Delay＞ can't be activated the turn this card entered play"
        );
    }

    // No [ADVENTURE] card and no purple field card → the colour requirement stands; the use
    // is a no-op.
    #[test]
    fn no_waiver_without_adventure_card_cannot_use() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-PLN3")); // red, trait-less
        g.players[0].hand = vec!["ST21-14".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "the use was a no-op");
        assert_eq!(c.memory, 5, "nothing paid");
    }

    // A turn after placement, `ActivateMain` runs the ＜Delay＞: the Option is trashed and
    // 2 memory are gained.
    #[test]
    fn delay_activation_gains_two_memory_and_trashes_the_option() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        // Placed on a PRIOR turn (entered_turn 0 != turn_count 1 → the lock is open).
        g.players[0]
            .battle
            .push(inst(1, "ST21-14").with_effect_placement());
        let mut e = Engine::new(g, &reg);
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // the ＜Delay＞ gate
        let c = e.committed();
        assert_eq!(c.memory, 7, "gained 2 memory");
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(c.players[0].trash.iter().any(|x| x == "ST21-14"));
    }

    // C-3 cross-card regression: with the opponent's ST21-02 Gomamon on the field, the
    // ＜Delay＞'s +2 is an OPTION-sourced gain → the G1 lock suppresses it. The activation
    // cost (trashing the Option) still happened — only the gain is blocked.
    #[test]
    fn delay_gain_is_blocked_by_opponents_gomamon_lock() {
        let st21_02 = crate::cards::card("ST21-02").expect("ST21-02 registered");
        let reg = Registry::new(vec![&CARD, st21_02]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0]
            .battle
            .push(inst(1, "ST21-14").with_effect_placement());
        g.players[1].battle.push(inst(9, "ST21-02")); // the gainer's opponent holds the lock
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // the ＜Delay＞ gate
        let c = e.committed();
        assert_eq!(c.memory, 5, "the non-Tamer effect gain is suppressed");
        assert!(
            c.players[0].trash.iter().any(|x| x == "ST21-14"),
            "the Option was still trashed"
        );
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
    }

    // [Security]: the revealed card lands in its owner's battle area (no reveal-add — the
    // box differs from the [Main]; not trashed).
    #[test]
    fn security_places_in_battle() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-PLN3"));
        g.players[1].security = vec!["ST21-14".into()];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST21-14")),
            "placed in p1's battle area"
        );
        assert!(!c.players[1].trash.iter().any(|x| x == "ST21-14"));
        assert_eq!(
            c.players[1].deck.len(),
            3,
            "the [Security] box has no reveal"
        );
    }

    // §15-7-4: declining the gate leaves the Option in the battle area and pays nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        // Placed on a PRIOR turn (entered_turn 0 != turn_count 1 → the lock is open).
        g.players[0]
            .battle
            .push(inst(1, "ST21-14").with_effect_placement());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in the battle area"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "ST21-14"));
        assert_eq!(c.memory, 5, "no memory gained");
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ can still be declared"
        );
    }
}
