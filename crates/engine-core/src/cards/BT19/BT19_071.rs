//! BT19-071 Beelzemon（ベルゼブモン） — Digimon / Purple / Lv.6 / DP 11000 / play 11 / Mega / Virus /
//!   [Demon Lord]/[Seven Great Demon Lords].
//! Digivolve: Purple Lv.5: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Trash the top 2 cards of your deck. Then, this Digimon gains
//!     ＜Blocker＞ until the end of your opponent's turn.
//!   [All Turns] [Once Per Turn] When effects trash from your deck, delete 1 of your opponent's level
//!     5 or lower Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: none.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_071::DELETE_PICK;

// effect[0]/[1] [On Play]/[When Digivolving]: mill 2, then gain ＜Blocker＞ until opp turn end.
fn mill_then_blocker(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::TrashTopDeck {
            player: ctx.controller,
            n: 2,
        },
        Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Blocker,
            duration: until_their_turn_end(ctx),
        },
    ]))
}

// effect[2] [All Turns][OPT]: when effects trash from your deck, delete 1 opp Lv≤5 Digimon.
fn on_deck_trashed(ctx: &Ctx) -> RunResult {
    let Event::DeckTrashed { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player != ctx.controller {
        return Ok(Outcome::Nothing); // "your deck" — scope to the controller's own deck
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(5),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT19-071",
    name: "ベルゼブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Trash the top 2 cards of your deck. Then, this Digimon gains ＜Blocker＞ until the end of your opponent's turn.",
                "【登場時】【進化時】自分のデッキの上から2枚破棄する。その後、相手のターン終了まで、このデジモンは≪ブロッカー≫を得る。",
                "【登場時】【進化時】從我方卡組最上面廢除2張卡片。之後，在對方回合結束前，此數碼寶貝獲得《格擋》。",
                "【登场时】【进化时】丢弃我方卡组最上方的2张卡牌。此后，直到对方的回合结束为止，此数码宝贝获得《阻挡者》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When effects trash from your deck, delete 1 of your opponent's level 5 or lower Digimon.",
                "【お互いのターン】[ターンに1回]自分のデッキが効果で破棄されたとき、Lv.5以下の相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］我方卡組因效果而廢除時，消滅對方1隻Lv.5以下的數碼寶貝。",
                "【双方的回合】[每回合1次]当我方的卡组因效果被丢弃时，消灭对方1只等级不高于Lv.5的数码宝贝。",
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
                run: |ctx| mill_then_blocker(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mill_then_blocker(ctx),
            },
        ),
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_deck_trashed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An actor whose [Main] mills 1 from the controller's own deck (drives the deck-trash reactor).
    static MILLER: CardDef = CardDef {
        number: "T-MILL",
        name: "Millermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashTopDeck {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_line_and_reactor_is_opt() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(5) && r.cost == 3)
        );
        let reactor = CARD
            .effects
            .iter()
            .find(|e| e.when == When::WhenTrashedFromDeck)
            .expect("the deck-trash reactor");
        assert!((reactor.uses_per_turn == 1), "[All Turns][Once Per Turn]");
        assert_eq!(reactor.active_at, ActiveAt::Top, "printed top-box reactor");
    }

    // [On Play]: play Beelzemon → mill 2, gain ＜Blocker＞, and (off the same mill) delete an opp Lv≤5.
    #[test]
    fn on_play_mills_gains_blocker_and_deletes_le5() {
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 11; // hard-play Beelzemon (cost 11) → 11-11=0
        g.next_iid = 40;
        g.players[0].hand = vec!["BT19-071".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()]; // ≥2 to mill
        g.players[1].battle.push(inst(10, &["T-OPP5"])); // Lv.5 → deletable
        g.players[1].battle.push(inst(11, &["T-OPP6"])); // Lv.6 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only Lv≤5 are legal targets"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count(),
            2,
            "milled exactly 2"
        );
        assert!(
            crate::has_keyword(c, &reg, 40, Property::Blocker),
            "Beelzemon gained ＜Blocker＞"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opp Lv.5 was deleted off the mill"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the opp Lv.6 survived"
        );
    }

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    // effect[1] [When Digivolving]: same mill-then-blocker body, driven by a real digivolve action.
    #[test]
    fn when_digivolving_mills_gains_blocker_and_deletes_le5() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP5, &OPP6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 11;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S5"])); // Lv.5 purple digivolve source
        g.players[0].hand = vec!["BT19-071".into()];
        // deck top→bottom: §8-1-3 draw + 2 milled + a floor filler.
        g.players[0].deck = vec![
            "T-FILL".into(), // bottom
            "T-FILL".into(), // milled offset 1
            "T-FILL".into(), // milled offset 0
            "T-FILL".into(), // §8-1-3 digivolve draw (the very top)
        ];
        g.players[1].battle.push(inst(10, &["T-OPP5"])); // Lv.5 → deletable
        g.players[1].battle.push(inst(11, &["T-OPP6"])); // Lv.6 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only Lv≤5 are legal targets"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count() >= 2,
            "milled at least 2"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "Beelzemon gained ＜Blocker＞ via [When Digivolving]"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opp Lv.5 was deleted off the mill"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the opp Lv.6 survived"
        );
    }

    // [All Turns] reactor: an EXTERNAL effect mills your deck → Beelzemon deletes an opp Lv≤5.
    #[test]
    fn reactor_fires_on_external_deck_mill() {
        let reg = Registry::new(vec![&CARD, &MILLER, &OPP5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-071"])); // Beelzemon already on field
        g.players[0].battle.push(inst(2, &["T-MILL"])); // the miller
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the miller milled 1"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the reactor deleted the opp Lv.5"
        );
    }
}
