//! BT13-078 Phascomon（ファスコモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / digivolve Purple 0 from Lv.2
//! Traits: Dark Animal · Form Rookie · Attribute Virus
//! [Effect] [On Deletion] ＜Draw 1＞ (Draw 1 card from your deck.) Then, trash 1 card in your hand.
//! [Inherited] [End of Opponent’s Turn][Once Per Turn] ＜Draw 1＞. Then, trash 1 card in your hand.
//! [Security] (none)
//!
//! - `[On Deletion]` and inherited `[End of Opponent's Turn][OPT]` share the same body: ＜Draw 1＞ then
//!   trash 1 card in hand. The shared `common::draw_one_then_trash_one` helper carries the prompt
//!   (draw, then a forced pick of 1 from the post-draw hand). The inherited box is `[Once Per Turn]`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT13-078",
    name: "ファスコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Draw 1＞ (Draw 1 card from your deck.) Then, trash 1 card in your hand.",
                "【消滅時】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分の手札を1枚破棄する。",
                "【消滅時】《1抽》（從我方的卡組中抽取1張卡片）。之後，廢除我方手牌1張。",
                "【消灭时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn][Once Per Turn]",
                "【相手のターン終了時】[ターンに1回]",
                "【對方回合結束時】［每回合1次］",
                "【对方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn][Once Per Turn] ＜Draw 1＞. Then, trash 1 card in your hand.",
                "【相手のターン終了時】[ターンに1回]≪1ドロー≫。その後、自分の手札を1枚破棄する。",
                "【對方回合結束時】［每回合1次］《1抽》。之後，廢除我方手牌1張。",
                "【对方的回合结束时】[每回合1次]《抽1张卡》。此后，丢弃我方的1张手牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A unique hand-only marker so the box's "trash 1 from hand" is unambiguous.
    static MARK: CardDef = CardDef {
        number: "T-MARK",
        name: "Markmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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

    // [On Deletion]: ＜Draw 1＞ then trash 1.
    #[test]
    fn on_deletion_draws_then_trashes() {
        let reg = Registry::new(vec![&CARD, &FILL, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-078"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let before_deck = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), before_deck - 1, "drew 1");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "trashed 1 from hand"
        );
    }

    // Inherited [End of Opponent's Turn][OPT]: ＜Draw 1＞ then trash 1. The box fires at p1's
    // turn-end (while p0 is the non-turn player); then p1 hands over and p0's own Draw phase draws
    // 1 more — so p0's deck shrinks by 2 across the resolution (1 box draw + 1 turn-start draw).
    #[test]
    fn inherited_end_of_opp_turn_draws_then_trashes() {
        let reg = Registry::new(vec![&CARD, &FILL, &MARK]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn ending
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        // Phascomon buried under a carrier so its inherited box is live for p0.
        g.players[0].battle.push(inst(1, &["BT13-078", "T-FILL"]));
        // The only hand card is a unique marker, so the box's "trash 1 from hand" must trash it.
        g.players[0].hand = vec!["T-MARK".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
        ];
        let before_deck = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        // Advance p1's turn to its end → the [End of Opponent's Turn] box fires for p0.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // 1 box draw + 1 p0 turn-start draw.
        assert_eq!(
            c.players[0].deck.len(),
            before_deck - 2,
            "inherited box drew 1 (+ turn-start draw)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MARK"),
            "the box trashed 1 card from hand"
        );
    }
}
