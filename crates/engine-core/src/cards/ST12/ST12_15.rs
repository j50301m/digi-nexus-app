//! ST12-15 From Master to Disciple（師弟の旅路） — Red Option, play cost 2, traits: [Royal Knight] (a TRAIT —
//! `world.digimoncard.com/images/cardlist/card/ST12-15.png` prints it on the trait line under the
//! name; an Option has no attribute row).
//! Effect: [Main] Reveal the top 3 cards of your deck. Add 1 card with [Huckmon] or [Sistermon] in
//!         its name or [Royal Knight] in its traits among them to your hand. Trash the rest. Then,
//!         place this card in your Battle Area.
//!         [Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You
//!         can't activate this effect the turn this card enters play.)
//!         ・The next time one of your Digimon would digivolve this turn, reduce the digivolution
//!         cost by 1.
//! Inherited: (none)
//! Security: [Security] Reveal 3 cards from the top of your deck. Add 1 card with [Huckmon] or
//!           [Sistermon] in its name or [Royal Knight] in its traits among them to your hand. Trash
//!           the rest. Then, place this card in your Battle Area.
//!
//! References: §16-17.

use crate::cards::prelude::*;

/// On-use `[Main]` / `[Security]`: reveal-add then place this Option in the battle area.
fn reveal_then_place(ctx: &Ctx) -> RunResult {
    reveal_add_one_trash_rest_then(
        ctx,
        3,
        |argument_0| {
            huckmon_sistermon_or_rk(
                argument_0,
                &crate::card_query::catalog::st12_15::NAME_CONTAINS_1,
                &crate::card_query::catalog::st12_15::NAME_CONTAINS_2,
                &crate::card_query::catalog::st12_15::TRAIT_EXACT_1,
            )
        },
        |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
    )
}

use crate::decision::prompt::catalog::st12_15::DELAY_GATE;

/// In-battle `<Delay>` payload: trash this Option (the activation cost), then a one-shot
/// "next digivolve this turn costs 1 less".
const DELAY_PAYLOAD_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: paying the ＜Delay＞ trash is the player's choice — the gate is the run's first
        // question.

        // §16-17: trashing this Option is the ＜Delay＞ activation cost.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|_ctx, _| {
            Ok(Outcome::Sequence(vec![Op::AddNextDigivolveDiscount {
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST12-15",
    name: "師弟の旅路",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    // [Royal Knight] is a TRAIT here, not an attribute — the printed card has no
    // Form/Attribute/Digi-Type strip and puts it on the trait line under the name. The field is
    // load-bearing for this card's own reveal-add, which says "add 1 CARD with … [Royal Knight] in
    // its traits" — card, not Digimon — so a second copy of itself among the three revealed is a
    // legal pick.
    traits: &[crate::TypeTrait::ROYAL_KNIGHT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Reveal 3 cards from the top of your deck. Add 1 card with [Huckmon] or [Sistermon] in its name or [Royal Knight] in its traits among them to your hand. Trash the rest. Then, place this card in your Battle Area.",
                "【セキュリティ】自分のデッキの上から3枚オープンする。その中の名称に「ハックモン」か「シスタモン」を含むか特徴に「ロイヤルナイツ」を持つカード1枚を手札に加える。残りは破棄する。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「哈克獸」或「修女獸」或擁有「皇家騎士」特徵的卡片加入手牌。廢除其餘卡片。之後，將此卡片放置在戰鬥區。",
                "【安防】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“哈克兽”或“修女兽”，或拥有“皇家骑士”特征的卡牌加入手牌，剩余的卡牌丢弃。此后，将此卡牌置于战斗区。",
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 card with [Huckmon] or [Sistermon] in its name or [Royal Knight] in its traits among them to your hand. Trash the rest. Then, place this card in your Battle Area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の名称に「ハックモン」か「シスタモン」を含むか特徴に「ロイヤルナイツ」を持つカード1枚を手札に加える。残りは破棄する。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「哈克獸」或「修女獸」或擁有「皇家騎士」特徵的卡片加入手牌。廢除其餘卡片。之後，將此卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“哈克兽”或“修女兽”，或拥有“皇家骑士”特征的卡牌加入手牌，剩余的卡牌丢弃。此后，将此卡牌置于战斗区。",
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
                "[Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You can't activate this effect the turn this card enters play.)・The next time one of your Digimon would digivolve this turn, reduce the digivolution cost by 1.",
                "【メイン】≪ディレイ≫（バトルエリアのこのカードを破棄することで、以下の効果を発揮する。この効果はこのカードを置いたターンには発揮できない）・このターンの間、次に自分のデジモンが進化するとき、支払う進化コスト-1。",
                "【主要】《延遲》（廢除戰鬥區的此張卡片，發揮以下的效果。此效果在放置的回合無法發揮）・此回合內，我方要進化數碼寶貝時，耗費進化消耗值-1。",
                "【主要】《延迟》（可从战斗区中丢弃此卡牌，并发动以下效果。此效果不能在放置此卡牌的回合中发动）\n·本回合中，当下次我方的数码宝贝将要进化时，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        // On-use [Main] (Hand): reveal-add + place in battle.
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_then_place(ctx),
        }),
        // In-battle <Delay> [Main] (Top): trash this + next-digivolve discount.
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
        // [Security]: same reveal-add + place in battle.
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_then_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED3: CardDef = CardDef {
        number: "T-RED3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED4: CardDef = CardDef {
        number: "T-RED4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    static NON: CardDef = CardDef {
        number: "T-NON",
        name: "Nonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A minimal DNA-digivolve Lv.4 (two Lv.3 sources, cost 5) to verify the Delay discount applies
    // to AND is consumed by a DNA digivolution too (§16-17 "would digivolve" = any digivolution).
    static DNA4: CardDef = CardDef {
        number: "T-DNA4",
        name: "Dna4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: None,
                level: Some(3),
            },
            right: DnaSourceSpec {
                color: None,
                level: Some(3),
            },
            cost: 5,
        }],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &RED3, &RED4, &NON, &DNA4])
    }

    #[test]
    fn delay_discount_applies_to_and_is_consumed_by_a_dna_digivolve() {
        // The one-shot ＜Delay＞ discount must also reduce a DNA digivolution (not just standard),
        // and be consumed by it (so it can't leak to a later digivolve).
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_digivolve_discount = 2; // as if a ＜Delay＞ payload had run earlier this turn
        g.players[0].battle.push(stack_of(1, &["T-RED3"])); // two Lv.3 DNA sources
        g.players[0].battle.push(stack_of(2, &["T-RED3"]));
        g.next_iid = 100;
        g.players[0].hand = vec!["T-DNA4".into()];
        let mut e = Engine::new(g, &reg);
        // DNA cost 5 − 2 (discount) = 3 paid (memory 10 → 7).
        assert_eq!(
            e.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::OrderCards { .. }
        ));
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 7); // paid 3, not 5
        assert_eq!(c.next_digivolve_discount, 0); // consumed
    }

    // The reveal-add says "1 CARD with … [Royal Knight] in its traits", and this card prints
    // [Royal Knight] on its own trait line — so a second copy among the three revealed is a legal
    // pick. Load-bearing: empty this card's `traits` and the reveal offers nothing, exactly as the
    // all-[T-NON] case above.
    #[test]
    fn a_revealed_second_copy_of_itself_is_addable_on_its_own_royal_knight_trait() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-RED3"])); // red field card for the colour req
        g.next_iid = 100;
        g.players[0].hand = vec!["ST12-15".into()];
        // Top 3: two blanks and a second copy of this very Option.
        g.players[0].deck = vec!["T-NON".into(), "ST12-15".into(), "T-NON".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut asked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
                DecisionKind::ChooseCards { options, .. }
                    if options.iter().any(|c| c == "ST12-15") =>
                {
                    asked = true;
                    let idx = options
                        .iter()
                        .position(|c| c == "ST12-15")
                        .expect("just matched");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            asked,
            "the revealed second copy must be offered as a candidate"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "ST12-15"),
            "the revealed copy was added to hand on its own [Royal Knight] trait"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-NON").count(),
            2,
            "the two non-matching revealed cards were trashed"
        );
    }

    #[test]
    fn using_it_places_the_option_in_battle_and_locks_it_this_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-RED3"])); // red field card for the colour req
        g.next_iid = 100; // the placed Option instance gets a fresh iid (≠ the manual iid 1)
        g.players[0].hand = vec!["ST12-15".into()];
        g.players[0].deck = vec!["T-NON".into(), "T-NON".into(), "T-NON".into()]; // no match → no pick
        let mut e = Engine::new(g, &reg);
        // Reveal 3 (no Huckmon/Sistermon/RK → nothing added, all trashed), then the Option lands
        // in the battle area — no decision.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let opt = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("ST12-15"))
            .expect("the Option should be in the battle area");
        assert!(opt.played_this_turn); // §16-17 same-turn lockout flag
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-NON").count(),
            3
        );
        // The ＜Delay＞ can't be activated the turn it entered play.
        let opt_iid = opt.iid;
        assert!(
            !legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: opt_iid })
        );
    }

    // §16-17 gate precision: the lockout is "the turn this card ENTERED the battle area",
    // not `played_this_turn` — that flag only clears at the controller's own unsuspend
    // phase, so on the owner's very next turn (and for any placement made during the
    // opponent's turn) the Option still carries `played_this_turn = true`. The ＜Delay＞
    // MUST be activatable then. Load-bearing: revert `can_activate_main`'s gate to
    // `played_this_turn` and this fails.
    #[test]
    fn delay_is_activatable_next_turn_even_while_played_this_turn_is_still_set() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2; // one turn after the placement below
        g.memory = 5;
        // Real post-placement state: entered on turn 1, flag not yet cleared.
        let mut opt = stack_of(1, &["ST12-15"]).with_effect_placement();
        opt.played_this_turn = true;
        opt.entered_turn = 1;
        g.players[0].battle.push(opt);
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "a ＜Delay＞ placed on an earlier turn must be activatable despite the stale flag"
        );
    }

    #[test]
    fn delay_activation_discounts_the_next_digivolve_once() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        // The Option already sits in the battle area from a PRIOR turn (lockout cleared).
        g.players[0]
            .battle
            .push(stack_of(1, &["ST12-15"]).with_effect_placement());
        g.players[0].battle.push(stack_of(2, &["T-RED3"])); // a Lv.3 to digivolve
        g.players[0].hand = vec!["T-RED4".into()]; // digivolve cost 2 from Lv.3 red
        let mut e = Engine::new(g, &reg);
        // Activate the ＜Delay＞ → the Option is trashed and a one-shot discount is set.
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // the ＜Delay＞ gate
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 1)); // Option trashed
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|x| x == "ST12-15")
        );
        // Digivolve T-RED4 onto the Lv.3 → cost 2 − 1 = 1 paid (memory 10 → 9).
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 9); // paid 1, not 2
        assert_eq!(c.next_digivolve_discount, 0); // consumed by that digivolve
    }

    #[test]
    fn security_places_the_option_in_battle() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p0 attacks the player; p1's revealed [Security] = this card → reveal-add + place in p1's
        // battle area (not trashed).
        g.players[0].battle.push(stack_of(1, &["T-RED3"]));
        g.next_iid = 100; // the placed Option instance gets a fresh iid (≠ the manual iid 1)
        g.players[1].security = vec!["ST12-15".into()];
        g.players[1].deck = vec!["T-NON".into(), "T-NON".into(), "T-NON".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("ST12-15"))
        );
        assert!(!c.players[1].trash.iter().any(|x| x == "ST12-15")); // placed, not trashed
    }

    // §15-7-4: declining the gate leaves the Option in the battle area and sets no discount.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST12-15"]).with_effect_placement());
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
        assert_eq!(c.next_digivolve_discount, 0, "no discount was set");
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ can still be declared"
        );
    }
}
