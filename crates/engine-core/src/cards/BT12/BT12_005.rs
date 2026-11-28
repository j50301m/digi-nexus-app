//! BT12-005 Kozenimon（コゼニモン） — Black Digi-Egg, Lv.2, In-Training, [Mutant].
//! [Effect] (none)
//! [Inherited] [Your Turn][Once Per Turn] When you play a Digimon with ＜Save＞ in its text, ＜Draw 1＞.
//! [Security] (none)
//!
//! References: §4-23-1.

use crate::cards::prelude::*;

fn on_save_digimon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "When YOU play …"
        }
        // "≪セーブ≫の記述がある自分のデジモンが登場したとき" — the subject is a DIGIMON, and
        // §4-23-2: its text is its TOP card's print.
        if !top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.is_digimon()) {
            return false;
        }
        if !crate::card_query::catalog::bt12_005::SAVE_TEXT.matches_top(ctx.game, ctx.registry, iid)
        {
            return false;
        }
        true
    })
}

fn on_save_digimon_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-005",
    name: "コゼニモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you play a Digimon with ＜Save＞ in its text, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】[ターンに1回]≪セーブ≫の記述がある自分のデジモンが登場したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］我方有記載《儲存》的數碼寶貝登場時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】[每回合1次]当我方记述有《保存》的数码宝贝登场时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(on_save_digimon_played_trigger)),
            run: |ctx| on_save_digimon_played(ctx),
        },
    )],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SAVEMON: CardDef = CardDef {
        number: "T-SAVE",
        name: "Savermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static PLAINMON: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Playing a ＜Save＞-printing Digimon → ＜Draw 1＞.
    #[test]
    fn playing_save_digimon_draws() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &SAVEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-005", "T-CAR"]));
        g.players[0].hand = vec!["T-SAVE".into()];
        g.players[0].deck = vec!["T-CAR".into(), "T-CAR".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].hand.len(),
            1,
            "drew 1 (Save Digimon)"
        );
    }

    // Playing a non-＜Save＞ Digimon → no draw.
    #[test]
    fn playing_plain_digimon_no_draw() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &PLAINMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-005", "T-CAR"]));
        g.players[0].hand = vec!["T-PLAIN".into()];
        g.players[0].deck = vec!["T-CAR".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 0, "no draw (plain)");
    }

    /// A Tamer that prints ＜Save＞: the sentence's subject is a Digimon, so playing it draws
    /// nothing even though the top read is satisfied.
    static SAVE_TAMER: CardDef = CardDef {
        number: "T-SAVETAM",
        name: "Savertamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        prints_save: true,
        ..CardDef::EMPTY
    };

    /// The sentence's subject is a DIGIMON. Driven at the box itself, because the engine's
    /// `AnyPlayed` broadcast is Digimon-gated at every site today — this card no longer leans on
    /// that invariant to answer its own condition.
    #[test]
    fn a_save_printing_tamer_is_not_the_digimon_the_sentence_asks_about() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &SAVE_TAMER, &SAVEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-005", "T-CAR"]));
        g.players[0].battle.push(inst(2, &["T-SAVETAM"]));
        g.players[0].battle.push(inst(3, &["T-SAVE"]));
        let run = |iid: crate::Iid| {
            let ctx = (Ctx::test_new(
                &g,
                &reg,
                Some(1),
                Some("BT12-005".into()),
                0,
                crate::LiveEvent::CardsPlayed {
                    members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                        iid,
                        player: 0,
                        card: CardId::new(),
                        from_zone: None,
                        by_effect: false,
                        by_decode: false,
                        material_count: None,

                        facts: None,

                        is_digimon: true,
                        is_tamer: false,
                    })],
                },
                When::WhenPlayed,
                None,
                None,
                None,
                &[],
                0,
            ))
            .test_activation();
            {
                let effect = CARD
                    .effects
                    .iter()
                    .find(|effect| effect.when == When::WhenPlayed)
                    .unwrap();
                let Some(EffectCondition::AtTrigger(qualifies)) = effect.condition else {
                    panic!("expected an event-time condition");
                };
                if qualifies(&ctx) {
                    effect.test_run(&ctx).expect("no pause")
                } else {
                    crate::OutcomeData::Nothing
                }
            }
        };
        assert!(
            matches!(run(2), crate::OutcomeData::Nothing),
            "a Tamer that prints ＜Save＞ is not 「自分のデジモン」"
        );
        assert!(
            matches!(run(3), crate::OutcomeData::Sequence(_)),
            "the ＜Save＞-printing Digimon still draws"
        );
    }

    /// One free material slot, so a DigiXros can put any card underneath the played top.
    const ONE_ANY: &[XrosMaterialSpec] = &[XrosMaterialSpec {
        ..XrosMaterialSpec::EMPTY
    }];
    static XROS_PLAIN: CardDef = CardDef {
        number: "T-XPLAIN",
        name: "Xrosplainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(1),
        digixros: &[XrosReq {
            materials: ONE_ANY,
            cost_reduction: 1,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..CardDef::EMPTY
    };
    static XROS_SAVE: CardDef = CardDef {
        number: "T-XSAVE",
        name: "Xrossavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(1),
        prints_save: true,
        digixros: &[XrosReq {
            materials: ONE_ANY,
            cost_reduction: 1,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..CardDef::EMPTY
    };

    /// DigiXros through the real entry: the materials become digivolution cards of the played
    /// Digimon, so a ＜Save＞ down there is that card's text and not the played Digimon's (§4-23-2).
    #[test]
    fn a_digixros_reads_the_played_top_not_its_materials() {
        fn play(top: &'static CardDef, material: &str) -> usize {
            let reg = Registry::new(vec![&CARD, &CARRIER, &SAVEMON, &PLAINMON, top]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT12-005", "T-CAR"]));
            g.players[0].hand = vec![
                (top.number.to_string()).into(),
                (material.to_string()).into(),
            ];
            g.players[0].deck = vec!["T-CAR".into(), "T-CAR".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: vec![crate::XrosMaterialData::Hand(1)],
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 15 {
                guard += 1;
                r = e.answer_choice(Answer::Bool(true));
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert!(
                c.players[0].battle.iter().any(|i| i.iid == 30),
                "the DigiXros card was played"
            );
            c.players[0].hand.len()
        }
        assert_eq!(
            play(&XROS_PLAIN, "T-SAVE"),
            0,
            "the ＜Save＞ went under as a digivolution card, so the played Digimon has none in its text"
        );
        assert_eq!(
            play(&XROS_SAVE, "T-PLAIN"),
            1,
            "the played top prints ＜Save＞ → ＜Draw 1＞"
        );
    }
}
