//! BT2-076 Pumpkinmon（パンプモン） — Purple Digimon, Lv.5, DP 6000, play cost 6, Ultimate, [Puppet], Data.
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: [On Deletion] Trigger ＜Draw 2＞. (Draw 2 cards from your deck.) Then trash 1 card
//!            from your hand.
//! Security: (none)
//!
//! Inherited `[On Deletion]` (`When::OnDeletion`, live while Pumpkinmon is a digivolution card under
//! the deleted Digimon): the SAME ＜Draw 2＞-then-trash-1 body printed on BT2-069 Gabumon — the draw
//! is step 1, the trash picks from the hand it produced.

use crate::cards::prelude::*;

fn draw_two_then_trash_one(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _applied| {
            let ops = trash_one_in_hand(ctx)?;
            Ok(if ops.is_empty() {
                Outcome::Nothing
            } else {
                Outcome::Sequence(ops)
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-076",
    name: "パンプモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::PUPPET],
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
            "[On Deletion] Trigger ＜Draw 2＞. (Draw 2 cards from your deck.) Then trash 1 card from your hand.",
            "【消滅時】≪2ドロー≫（自分のデッキからカードを2枚引く）。その後、自分の手札を1枚破棄する。",
            "【消滅時】《2抽》（從我方的卡組中抽取2張卡片）。之後，廢除我方1張手牌。",
            "【消灭时】《抽2张卡》（从我方的卡组上方抽取2张卡牌）。此后，丢弃我方的1张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| draw_two_then_trash_one(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static D1: CardDef = CardDef {
        number: "T-D1",
        name: "Deck1mon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static D2: CardDef = CardDef {
        number: "T-D2",
        name: "Deck2mon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static H1: CardDef = CardDef {
        number: "T-H1",
        name: "Hand1mon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn deletion_draws_two_then_trashes_one() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &TOP, &D1, &D2, &H1]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle = vec![inst(1, &["T-ATK"], false)];
        g.players[1].battle = vec![inst(2, &["BT2-076", "T-TOP"], true)];
        g.players[1].hand = vec!["T-H1".into()];
        g.players[1].deck = vec!["T-D2".into(), "T-D1".into()]; // last = top = T-D1
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        // candidates: [T-H1, T-D1, T-D2]; trash index 2 = T-D2 (the second drawn card).
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "Pumpkinmon-carrier deleted"
        );
        assert_eq!(
            c.players[1].hand.len(),
            2,
            "1 (orig) + 2 (drawn) - 1 (trashed)"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-D2"),
            "the chosen drawn card was trashed"
        );
    }

    // §3-1-2-2-1 / §3-2-2 (A−): the trash pick reads the hand ＜Draw 2＞ produced, never the deck.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &D1, &D2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-D2".into(), "T-D1".into()];
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT2-076".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            draw_two_then_trash_one(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-trash shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 2 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an empty hand has nothing to trash; the deck top 2 are not candidates"
        );
    }
}
