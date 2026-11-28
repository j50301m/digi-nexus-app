//! BT11-001 Yokomon（ピョコモン） — Red Digi-Egg, Lv.2, In-Training, [Bulb].
//! Effect: (none)
//! Inherited: [On Deletion] If you have a red Tamer in play, ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)
//!
//! The egg's printed `[On Deletion]` IS its inherited box (`ActiveAt::Inherited`, a self-trigger on
//! the carrier when it is deleted — fires only while Yokomon is a live digivolution card). Gate: the
//! controller has a red Tamer in play → ＜Draw 1＞. A red Tamer = a battle-area Tamer-top whose
//! printed colours include red (a 2-colour red Tamer counts).

use crate::cards::prelude::*;

fn on_deletion_cond_draw(ctx: &Ctx) -> RunResult {
    // "If you have a red Tamer in play" — a battle-area Tamer top of the controller that is red.
    let has_red_tamer = ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Red))
    });
    if has_red_tamer {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT11-001",
    name: "ピョコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BULB],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If you have a red Tamer in play, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【消滅時】赤の自分のテイマーがいるとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【消滅時】場上存在我方紅色馴獸師時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【消灭时】当我方的场上存在红色驯兽师时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_cond_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "BlueTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// An external [Main] deleter of a chosen Digimon, to fire the carrier's [On Deletion].
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
                    let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn run_with_tamer(tamer: &'static str) -> usize {
        run_with_tamer_inst(inst(2, &[tamer]))
    }

    fn run_with_tamer_inst(tamer: Instance) -> usize {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RED_TAMER, &BLUE_TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 acts (deletes p0's carrier)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // p0: a carrier over a buried Yokomon (the inherited box) + a Tamer of the test colour.
        g.players[0].battle.push(inst(1, &["BT11-001", "T-CAR"]));
        g.players[0].battle.push(tamer);
        g.players[0].deck = vec!["T-CAR".into(); 3];
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        e.committed().players[0].hand.len()
    }

    #[test]
    fn draws_when_red_tamer_in_play() {
        assert_eq!(
            run_with_tamer("T-RT"),
            1,
            "[On Deletion] with a red Tamer drew 1"
        );
    }

    #[test]
    fn no_draw_without_red_tamer() {
        assert_eq!(run_with_tamer("T-BT"), 0, "no red Tamer → no draw");
    }

    // Regression: "a red Tamer in play" is the Tamer's CURRENT colour. A printed-blue
    // Tamer an effect made red (§2-2 gained colour, Q1728) IS a red Tamer — the draw fires. (The
    // printed read answered "blue" and drew nothing.)
    #[test]
    fn draws_when_the_tamer_is_red_only_by_effect() {
        let mut tamer = inst(2, &["T-BT"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        assert_eq!(
            run_with_tamer_inst(tamer),
            1,
            "the Tamer is red NOW ⇒ drew 1"
        );
    }
}
