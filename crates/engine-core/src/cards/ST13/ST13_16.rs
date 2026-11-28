//! ST13-16 Legend-Arms Alliance（矛盾共闘） — Black/Red Option, play cost 4, [Legend-Arms].
//! Effect: [Main] You may play 1 Digimon card with [Legend-Arms] in its traits and a play cost of
//!         7 or less in your hand without paying its memory cost. Then, place this card in your
//!         Battle Area.
//!         [Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You
//!         can't activate this effect the turn this card enters play.)
//!         ・Reveal the top 4 cards of your deck. Place those cards on the top or bottom of your
//!         deck in any order.
//! Inherited: (none)
//! Security: [Security] You may play 1 Digimon card with [Legend-Arms] in its traits and a play
//!           cost of 7 or less in your hand without paying its memory cost. Then, place this card in
//!           your Battle Area.
//!
//! - In-battle ＜Delay＞ pays the trash cost before revealing, then asks destination and order.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st13_16::PLAY_LEGEND_ARMS;

fn play_then_place(ctx: &ActivationCtx) -> RunResult {
    let mut ops = match play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |d| legend_arms_digimon_le7(&d, &crate::card_query::catalog::st13_16::TRAIT_EXACT_1),
        &PLAY_LEGEND_ARMS,
    )? {
        Outcome::Sequence(v) => v,
        _ => Vec::new(), // declined / no candidate — the place still happens
    };
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

use crate::decision::prompt::catalog::st13_16::DELAY_GATE;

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
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::then_sequence(
                vec![Op::BeginReveal {
                    player: ctx.controller,
                    n: 4,
                }],
                |ctx, applied| {
                    let Some(batch) = applied.reveal_batch(0) else {
                        return Ok(Outcome::Nothing);
                    };
                    return_owned_revealed_top_or_bottom(ctx, batch)
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST13-16",
    name: "矛盾共闘",
    card_type: CardType::Option,
    colors: &[Color::Black, Color::Red],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LEGEND_ARMS],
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
                "[Security] You may play 1 Digimon card with [Legend-Arms] in its traits and a play cost of 7 or less in your hand without paying its memory cost. Then, place this card in your Battle Area.",
                "【セキュリティ】自分の手札から、特徴に「Legend-Arms」を持つ登場コスト7以下のデジモンカード1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方手牌中，1張擁有「Legend-Arms」特徵且登場消耗值7以下的數碼寶貝卡不需耗費消耗值即可登場。之後，將此卡片放置在戰鬥區。",
                "【安防】可以从我方的手牌中，不支付费用登场1张拥有“Legend-Arms”特征的登场费用不高于7的数码宝贝卡牌。此后，将此卡牌置于战斗区。",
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
                "[Main] You may play 1 Digimon card with [Legend-Arms] in its traits and a play cost of 7 or less in your hand without paying its memory cost. Then, place this card in your Battle Area.",
                "【メイン】自分の手札から、特徴に「Legend-Arms」を持つ登場コスト7以下のデジモンカード1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌中，1張擁有「Legend-Arms」特徵且登場消耗值7以下的數碼寶貝卡不需耗費消耗值即可登場。之後，將此卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌中，不支付费用登场1张拥有“Legend-Arms”特征的登场费用不高于7的数码宝贝卡牌。此后，将此卡牌置于战斗区。",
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
                "[Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You can't activate this effect the turn this card enters play.)・Reveal the top 4 cards of your deck. Place those cards on the top or bottom of your deck in any order.",
                "【メイン】≪ディレイ≫（バトルエリアのこのカードを破棄することで、以下の効果を発揮する。この効果はこのカードを置いたターンには発揮できない）・自分のデッキの上から4枚オープンする。オープンしたカードは好きな順番でデッキの上か下だけに戻す。",
                "【主要】《延遲》（廢除戰鬥區的此張卡片，發揮以下的效果。此效果在放置的回合無法發揮）・從我方卡組最上面翻開4張卡片。翻開的卡片可依任意順序只放回卡組的上面或下面。",
                "【主要】《延迟》（可从战斗区中丢弃此卡牌，并发动以下效果。此效果不能在放置此卡牌的回合中发动）\n·翻开我方卡组最上方的4张卡牌。翻开的卡牌自选顺序仅放回卡组的最上方或最下方。",
            ),
        },
    ],
    effects: &[
        // On-use [Main] (Hand): play-then-place.
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| play_then_place(ctx),
        }),
        // In-battle ＜Delay＞ [Main] (Top): trash this + reveal 4.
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
        // [Security]: same play-then-place.
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_then_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A black+red field Digimon to satisfy the option's colour requirement.
    static BR: CardDef = CardDef {
        number: "T-BR",
        name: "BlackRedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Legend-Arms Digimon ≤7 to play from hand for free.
    static LA7: CardDef = CardDef {
        number: "T-LA7",
        name: "LegendArms7",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &BR, &LA7, &FILLER])
    }

    #[test]
    fn main_plays_a_legend_arms_from_hand_then_places_itself() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-BR"])); // colour requirement (black+red)
        g.players[0].hand = vec!["ST13-16".into(), "T-LA7".into()];
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        // [Main] offers the optional "play 1 [Legend-Arms] ≤7" → gate then pick it.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Gate: accept the "Play 1 Legend-Arms ≤7?" yes/no, then pick the sole candidate.

        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let p0 = &e.committed().players[0];
        assert!(
            p0.battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LA7")),
            "the Legend-Arms Digimon was played for free"
        );
        let opt = p0
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("ST13-16"))
            .expect("the Option was placed in the battle area");
        assert!(opt.played_this_turn); // §16-17 same-turn ＜Delay＞ lockout
    }

    #[test]
    fn delay_returns_top_four_to_either_end_and_trashes_itself() {
        for top in [false, true] {
            let reg = reg();
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 1;
            g.memory = 10;
            // The Option sits in the battle area from a PRIOR turn (lockout cleared).
            g.players[0]
                .battle
                .push(stack_of(1, &["ST13-16"]).with_effect_placement());
            // deck tail = top; top 4 = LA7, FILL, FILL, FILL (offsets 0..3).
            g.players[0].deck = vec![
                "T-BR".into(),
                "T-FILL".into(),
                "T-FILL".into(),
                "T-FILL".into(),
                "T-LA7".into(),
            ];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                act_with_reveal_order(&mut e, Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.answer_choice(Answer::Bool(true)),
                StepResult::AwaitDecision
            ); // the ＜Delay＞ gate
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseRevealedRoles { .. }
            ));
            let ordered = vec![0, 1, 2, 3];
            let destinations = if top {
                vec![ordered, vec![]]
            } else {
                vec![vec![], ordered]
            };
            assert_eq!(
                e.answer_choice(Answer::RoleIndices(destinations)),
                StepResult::Idle
            );
            let p0 = &e.committed().players[0];
            assert!(p0.battle.iter().all(|i| i.iid != 1)); // Option trashed
            assert!(p0.trash.iter().any(|x| x == "ST13-16"));
            // The untouched fifth card stays above bottom returns and below top returns.
            assert_eq!(p0.deck.len(), 5);
            assert_eq!(
                p0.deck.last().map(|card| card.as_str()),
                Some(if top { "T-LA7" } else { "T-BR" })
            );
        }
    }

    #[test]
    fn security_plays_a_legend_arms_then_places_itself() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p0 attacks the player; p1's revealed [Security] = this card.
        g.players[0].battle.push(stack_of(1, &["T-BR"])); // p0 attacker
        g.players[1].hand = vec!["T-LA7".into()];
        g.players[1].security = vec!["ST13-16".into()];
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // The [Security] play-from-hand gate (yes/no) then the pick (p1).
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(crate::card_test_choices::first_complete_selection(
            &e.decision().unwrap().kind,
        )); // accept the gate
        while r == StepResult::AwaitDecision {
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

            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let p1 = &e.committed().players[1];
        assert!(
            p1.battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LA7")),
            "the Legend-Arms Digimon was played from p1's hand by the [Security]"
        );
        assert!(
            p1.battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST13-16")),
            "the Option was placed in p1's battle area"
        );
    }

    // §15-7-4: declining the gate leaves the Option in play and reveals nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST13-16"]).with_effect_placement());
        g.players[0].deck = vec![
            "T-BR".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-LA7".into(),
        ];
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
        assert_eq!(
            c.players[0].deck.last().map(|card| card.as_str()),
            Some("T-LA7"),
            "the deck was never revealed"
        );
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ can still be declared"
        );
    }
}
