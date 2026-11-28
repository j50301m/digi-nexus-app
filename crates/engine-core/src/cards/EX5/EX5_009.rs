//! EX5-009 Indramon（インダラモン） — Digimon / Red / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Holy Beast]/[Deva].
//! Digivolve: (none printed — played, or via effects.)
//! [Effect]
//!   [On Play] ＜Draw 1＞. Then, you may play 1 [Deva] trait Digimon card without the same name as
//!     the cards in your battle area or trash from your hand to an empty space in your breeding area
//!     without paying the cost.
//!   [On Deletion] ＜Draw 1＞
//! [Inherited]
//!   [Your Turn] While this Digimon has the [Four Sovereigns] or [God Beast] trait, it gains
//!     ＜Security A. +1＞.
//! [Security] (none)
//!
//! Q&A references: Q3531, Q3532, Q3533, Q3535.

use crate::cards::prelude::*;

/// Inherited `[Your Turn]`: while the carrier's active top has [Four Sovereigns] or [God Beast],
/// grant ＜Security A. +1＞. Static-trait read → `DpAndKeyword` (recursion-safe).
fn inherited_four_sov_god_beast_sec_attack_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        crate::card_query::catalog::ex5_009::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex5_009::TRAIT_EXACT_2.matches(&d)
    })
}

/// `[On Deletion]` ＜Draw 1＞.
fn on_deletion_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-009",
    name: "インダラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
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
                "[On Deletion] ＜Draw 1＞",
                "【消滅時】≪1ドロー≫",
                "【消滅時】《1抽》",
                "【消灭时】《抽1张卡》",
            ),
        },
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
                "[On Play] ＜Draw 1＞. Then, you may play 1 [Deva] trait Digimon card without the same name as the cards in your battle area or trash from your hand to an empty space in your breeding area without paying the cost.",
                "【登場時】≪1ドロー≫。その後、自分の手札から、自分のバトルエリアとトラッシュに同じ名称のカードがない、特徴に「デーヴァ」を持つデジモンカード1枚を、空いている自分の育成エリアにコストを支払わずに登場できる。",
                "【登場時】《1抽》。之後，從我方手牌中，1張在我方戰鬥區和廢卡區中沒有相同名稱、擁有「十二神將」特徵的數碼寶貝卡不需耗費消耗值即可在我方育成區空位登場。",
                "【登场时】《抽1张卡》。此后，可以从我方的手牌中，不支付费用将1张与我方战斗区和废弃区中的卡牌不同名称，且拥有“十二神将”特征的数码宝贝卡牌登场到我方空闲的养成区中。",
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
                run: |ctx| {
                    deva_draw_then_breed(ctx, &crate::card_query::catalog::ex5_009::TRAIT_EXACT_3)
                },
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_draw(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_four_sov_god_beast_sec_attack_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Deva] Digimon — the breed candidate for the NEW-2 positive path.
    static DEVA: CardDef = CardDef {
        number: "T-DEVA",
        name: "Devamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
        ..CardDef::EMPTY
    };
    // A [Four Sovereigns] top the inherited grant reads when Indramon is buried.
    static FOUR_SOV: CardDef = CardDef {
        number: "T-4SOV",
        name: "Sovereignmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::FOUR_SOVEREIGNS],
        ..CardDef::EMPTY
    };
    // A Main-phase helper that deletes iid 1 to drive Indramon's [On Deletion].
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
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
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: draws 1 (breeding non-empty → the optional breed is skipped).
    #[test]
    fn on_play_draws_one() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-009".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].breeding.push(inst(9, &["T-FILL"])); // breeding non-empty → no breed play
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        // played Indramon (−1 from hand) + drew 1 = same count as before.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "＜Draw 1＞ from [On Play]"
        );
    }

    // NEW-2 positive breed path: breeding EMPTY + an eligible [Deva] in hand → gate yes → the
    // [Deva] is played to the breeding area. Revert-proof for `deva_draw_then_breed`'s play half.
    #[test]
    fn on_play_breeds_a_deva_into_empty_breeding() {
        let reg = Registry::new(vec![&CARD, &DEVA, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-009".into(), "T-DEVA".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // breeding empty; T-DEVA's name ("Devamon") is not on the field or in the trash → eligible.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                .breeding
                .iter()
                .any(|i| i.stack_top().is_some_and(|s| s == "T-DEVA")),
            "the [Deva] Digimon was played to the empty breeding area"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-DEVA"),
            "…and left the hand"
        );
    }

    // Name-exclusion (Q3531/Q3532): a same-name card in the trash makes the hand [Deva] ineligible
    // → no breed (still ＜Draw 1＞). Revert-proof for the exclusion set.
    #[test]
    fn breed_excludes_a_same_name_deva_in_trash() {
        let reg = Registry::new(vec![&CARD, &DEVA, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-009".into(), "T-DEVA".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].trash = vec!["T-DEVA".into()]; // same name ("Devamon") already present → excluded
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            // TYPED dispatch (not a blanket Bool): if the exclusion were removed, T-DEVA becomes an
            // eligible candidate → the yes/no gate + the ChooseCards pick fire, this answers them, the
            // breed HAPPENS, and the `breeding.is_empty()` assertion below fails — so the test is
            // genuinely revert-sensitive for the name-exclusion (a blanket Bool would busy-loop on the
            // ChooseCards pick, leave the action uncommitted, and pass on the pre-action state).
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
            c.players[0].breeding.is_empty(),
            "the same-name [Deva] is excluded → no breed play"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DEVA"),
            "the excluded [Deva] stayed in hand"
        );
    }

    // [On Deletion]: deleting Indramon draws 1.
    #[test]
    fn on_deletion_draws_one() {
        let reg = Registry::new(vec![&CARD, &DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-009"]));
        g.players[0].battle.push(inst(9, &["T-DEL"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "[On Deletion] ＜Draw 1＞"
        );
    }

    // Inherited: while buried under a [Four Sovereigns] top on your turn, grant ＜Security A. +1＞.
    #[test]
    fn inherited_sec_attack_while_four_sovereigns() {
        let reg = Registry::new(vec![&CARD, &FOUR_SOV, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-009", "T-4SOV"])); // Indramon buried under Four Sov
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "[Four Sovereigns] carrier gains ＜Security A. +1＞ on your turn"
        );
        // A non-Four-Sov / non-God-Beast top does NOT grant it.
        *g.players[0].battle[0].stack_mut() = vec!["EX5-009".into(), "T-FILL".into()];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "no grant without [Four Sovereigns]/[God Beast]"
        );
    }

    // [Your Turn]-scoped: no grant on the opponent's turn.
    #[test]
    fn inherited_sec_attack_off_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &FOUR_SOV]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-009", "T-4SOV"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "[Your Turn] grant is off on the opponent's turn"
        );
    }
}
