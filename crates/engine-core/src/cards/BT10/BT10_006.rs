//! BT10-006 Tokomon（トコモン） — Purple Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Opponent's Turn] When an effect trashes this digivolution card, ＜Draw 1＞.
//! Security: (none)
//!
//! M1: the egg's printed `[Opponent's Turn]` IS its inherited box — a
//! `When::ThisDigivolutionCardTrashed` SELF-IN-TRASH reactor (`ActiveAt::Inherited`). When an effect
//! trashes THIS just-trashed digivolution card, ＜Draw 1＞. Q1931: fires whether YOUR own or your
//! opponent's effect did the trashing (the M1 choke only fires `by_effect`, so a battle/§17/DpZero
//! leave never reaches here). The reactor runs with `iid: None` (the card no longer has a board
//! instance) and reads the [`Event::ThisDigivolutionCardTrashed`] `owner` to scope "your" deck for
//! the draw. Gated to the OPPONENT's turn.

use crate::cards::prelude::*;

fn on_self_trashed(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { owner, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let owner = *owner;
    // [Opponent's Turn]: the owner's effect-trashed under-card draws only on the OWNER's opponent's
    // turn (i.e. when it is NOT the owner's turn).
    if ctx.game.turn() == owner {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: owner,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-006",
    name: "トコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Opponent's Turn]",
            "【相手のターン】",
            "【對方回合】",
            "【对方的回合】",
        )),
        text: PromptText::new(
            "[Opponent's Turn] When an effect trashes this digivolution card, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【相手のターン】このカードが効果で進化元から破棄されたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【對方回合】此張卡片因效果而從進化元中被廢除時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【对方的回合】当此卡牌因效果从进化源中被丢弃时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::ThisDigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_self_trashed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A card whose [Main] effect trashes the bottom digivolution card of a chosen Digimon
    // (`Op::TrashBottomDigivolution`, by_effect) — the choke that emits ThisDigivolutionCardTrashed.
    static PEELER: CardDef = CardDef {
        number: "T-PEEL",
        name: "Peelmon",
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
                    let t = ctx.pick_digimon(crate::FilterData::any_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashBottomDigivolution {
                                iid: ctx.game.test_reference(iid),
                                count: Declared::Fixed(1),
                            },
                        ]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q1931: on the OWNER's opponent's turn, an opponent's effect trashing Tokomon (the bottom
    // digivolution card) → the owner ＜Draw 1＞.
    #[test]
    fn opponent_effect_trash_draws_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &PEELER, &HOST]);
        let mut g = Game::new();
        // p1's turn (the OWNER p0's opponent's turn). p1 trashes p0's Tokomon under-card.
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5; // p1's side
        g.next_iid = 20;
        // p0's Digimon with Tokomon at the bottom (a digivolution card).
        g.players[0].battle.push(inst(1, &["BT10-006", "T-HOST"]));
        g.players[0].deck = vec!["T-HOST".into(); 3];
        g.players[1].battle.push(inst(2, &["T-PEEL"]));
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Tokomon trashed out from under p0's Digimon.
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT10-006"),
            "Tokomon trashed"
        );
        assert_eq!(
            c.players[0].hand.len(),
            before + 1,
            "owner drew 1 (Q1931, opponent's effect)"
        );
    }
}
