//! EX4-041 DeadlyAxemon（デッドリーアックスモン） — Black Digimon, Lv.4, DP 4000, play cost 4, Champion, [Dark Animal]/[Twilight],
//! Virus.
//! Digivolve: Black/Blue Lv.3: Cost 3 (§4-24 dual-colour = two single-colour OR lines).
//! Effect: [On Play] By trashing 1 card with the [Blue Flare] or [Twilight] trait in your hand,
//!         ＜Draw 2＞. (Draw 2 cards from your deck.)
//!         [On Deletion] Reveal the top card of your deck. If that card has the [Blue Flare] or
//!         [Twilight] trait, add it to your hand. Trash the rest.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)

use crate::card_query::catalog::ex4_041 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_041::TRASH_GATE;
use crate::decision::prompt::catalog::ex4_041::TRASH_PICK;

fn blue_flare_or_twilight(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::PRINTED_1) || c.matches_trait(&query::PRINTED_2)
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    reveal_add_one_trash_rest(ctx, 1, blue_flare_or_twilight)
}

pub static CARD: CardDef = CardDef {
    number: "EX4-041",
    name: "デッドリーアックスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_ANIMAL, crate::TypeTrait::TWILIGHT],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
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
                "[On Play] By trashing 1 card with the [Blue Flare] or [Twilight] trait in your hand, ＜Draw 2＞. (Draw 2 cards from your deck.)",
                "【登場時】自分の手札から特徴に「ブルーフレア」か「トワイライト」を持つカード1枚を破棄することで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
                "【登場時】從我方手牌中，廢除1張擁有「Blue Flare」或「Twilight」特徵的卡片，《2抽》（從我方的卡組中抽取2張卡片）。",
                "【登场时】可从我方手牌中丢弃1张拥有“蓝色闪耀”或“黑军”特征的卡牌，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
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
                "[On Deletion] Reveal the top card of your deck. If that card has the [Blue Flare] or [Twilight] trait, add it to your hand. Trash the rest.",
                "【消滅時】自分のデッキの上から1枚オープンする。そのカードが特徴に「ブルーフレア」か「トワイライト」を持つカードなら、手札に加える。残りは破棄する。",
                "【消滅時】從我方卡組最上面翻開1張卡片。若該卡片擁有「Blue Flare」或「Twilight」特徵，加入手牌。廢除其餘卡片。",
                "【消灭时】翻开我方卡组最上方的1张卡牌。若该卡牌为拥有“蓝色闪耀”或“黑军”特征的卡牌，则加入手牌。剩余的卡牌丢弃。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                    |_, d| blue_flare_or_twilight(&d),
                    &TRASH_GATE,
                    &TRASH_PICK,
                )),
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

    static TWI_HAND: CardDef = CardDef {
        number: "T-TWI",
        name: "Twimon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TWILIGHT],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: opt in, trash a [Twilight] hand card and draw 2.
    // A Tamer whose [Main] deletes instance 1 — the [On Deletion] trigger.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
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

    // [On Deletion] (effect index 1): reveal the top card; a [Twilight] one is added to hand.
    #[test]
    fn on_deletion_reveals_and_adds_twilight() {
        let reg = Registry::new(vec![&CARD, &TWI_HAND, &PLAIN, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-041"]));
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        g.players[0].deck = vec!["T-PLN".into(), "T-TWI".into()]; // tail = deck top
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Indices(vec![0])], // add the revealed [Twilight] card
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "DeadlyAxemon was deleted"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-TWI".to_string()],
            "the revealed [Twilight] card was added to hand"
        );
        assert_eq!(c.players[0].deck.len(), 1, "…off the deck");
    }

    #[test]
    fn on_play_trashes_twilight_draws_two() {
        let reg = Registry::new(vec![&CARD, &TWI_HAND, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].hand = vec!["EX4-041".into(), "T-TWI".into()];
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Started with EX4-041 + T-TWI in hand; played EX4-041, trashed T-TWI, drew 2 → hand has 2.
        assert_eq!(c.players[0].hand.len(), 2);
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TWI"),
            "the Twilight card was trashed"
        );
    }

    // Inherited [All Turns]: the host gets +1000 DP while DeadlyAxemon is a digivolution card.
    #[test]
    fn inherited_grants_host_plus_1000() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        // Host (T-PLN, 3000) over buried EX4-041 → +1000 → 4000.
        g.players[0].battle.push(inst(1, &["EX4-041", "T-PLN"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
    }
}
