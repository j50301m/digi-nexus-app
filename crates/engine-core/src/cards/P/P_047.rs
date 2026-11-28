//! P-047 AeroVeedramon Zero（エアロブイドラモン ゼロ） — digimon, blue, play 8.
//! Ultimate / Vaccine / Lv.5 / DP 7000 / 聖竜型.
//! Digivolve: blue Lv.4: Cost 3.
//! Effect: 【進化時】自分のデッキの上から3枚破棄する。その後、自分のテイマーがいるなら、このターンの間、このデジモンをDP+3000。
//! Inherited: 【アタック時】自分のトラッシュから、デジタマカード以外のカード3枚を好きな順番でデッキの下に戻すことで、このターンの間、このデジモンをDP+2000。
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_047::*;
fn tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_field_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer())
    })
}
fn digivolve(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, _| {
            Ok(if tamer(ctx) {
                match ctx.self_iid.clone() {
                    Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                        iid,
                        delta: 3000,
                        duration: Duration::ThisTurn,
                    }]),
                    None => Outcome::Nothing,
                }
            } else {
                Outcome::Nothing
            })
        },
    ))
}
static INHERITED: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: false,
        accept: |d| d.printed_card_type() != CardType::DigiEgg,
        count: CostCardCount::Exact(3),
        prompt: &RETURN_PICK,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(match ctx.self_iid.clone() {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: 2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        })
    }),
});
pub static CARD: CardDef = CardDef {
    number: "P-047",
    name: "エアロブイドラモン ゼロ",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(8),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    traits: &[TypeTrait::HOLY_DRAGON],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Trash the top 3 cards of your deck. Then, if you have a Tamer in play, this Digimon gets +3000 DP for the turn.",
                "【進化時】自分のデッキの上から3枚破棄する。その後、自分のテイマーがいるなら、このターンの間、このデジモンをDP+3000。",
                "【進化時】從我方卡組最上面廢除3張卡片。之後，若場上存在我方馴獸師，在這個回合，此數碼寶貝的DP值+3000。",
                "【进化时】丢弃我方卡组最上方的3张卡牌。此后，当我方的场上存在驯兽师时，本回合中，此数码宝贝的DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may place 3 non-Digi-Egg cards from your trash at the bottom of your deck in any order to have this Digimon get +2000 DP for the turn.",
                "【アタック時】自分のトラッシュから、デジタマカード以外のカード3枚を好きな順番でデッキの下に戻すことで、このターンの間、このデジモンをDP+2000。",
                "【攻擊時】從我方廢卡區中，將3張數碼蛋卡以外的卡片，依任意順序放回卡組下面，並在這個回合，此數碼寶貝的DP值+2000。",
                "【攻击时】可从我方的废弃区中，将3张除数码蛋卡牌以外的卡牌自选顺序放回到卡组最下方，本回合中，此数码宝贝的DP+2000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| digivolve(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &INHERITED,
            },
        ),
    ],
    ..CardDef::EMPTY
};
#[cfg(test)]
mod tests {
    use super::*;
    // Artificial support cards isolate the authored effect while public actions execute normally.
    static FILL: CardDef = CardDef {
        number: "T-P-LATE-FILL",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-P-LATE-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-P-PAY-BASE",
        name: "Base",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST, &BASE]);
        Registry::new(cards)
    }
    fn inst(iid: u32, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|s| s.to_string()).collect())
    }
    fn game() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 20];
            p.security = vec![FILL.number.into(); 5];
        }
        g
    }
    fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), r);
        let result = e.resume(a.clone());
        assert_eq!(restored.resume(a), result);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(restored.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(restored.events()).unwrap()
        );
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.committed(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(restored.committed(), seat, r).unwrap())
                    .unwrap()
            );
        }
        *e = restored;
        result
    }
    fn drive<'a>(e: &mut Engine<'a>, r: &'a Registry, mut step: StepResult, accept: bool) {
        for _ in 0..40 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return;
            }
            let raw =
                if matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) && !accept {
                    Answer::Optional(None)
                } else {
                    match e.decision().unwrap().kind.selection_kind() {
                        DecisionKind::Confirm => Answer::Bool(true),
                        DecisionKind::YesNo => Answer::Bool(accept),
                        DecisionKind::ChooseMode { .. } => Answer::Number(0),
                        DecisionKind::ChoosePendingEffect { options } => {
                            Answer::Number(options.len() as i32)
                        }
                        DecisionKind::ChooseCards { min, .. } => {
                            Answer::Indices((0..usize::from(*min)).collect())
                        }
                        DecisionKind::ChooseDigimon { options, min, .. } => {
                            Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                        }
                        DecisionKind::OrderCards {
                            selected,
                            constraints,
                            ..
                        } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                        other => panic!("unexpected {other:?}"),
                    }
                };
            step = answer(e, r, raw);
        }
        panic!("did not finish: {:?}", e.decision());
    }
    fn execute<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action, accept: bool) {
        assert!(crate::legal_actions(e.committed(), r).unwrap().contains(&a));
        let s = e.act(a);
        drive(e, r, s, accept);
    }

    #[test]
    fn ordinary_mill_can_be_short_and_tamer_bonus_still_resolves_after_the_draw_bonus() {
        let r = registry();
        for (count, tamer, expected) in [
            (1, true, 10000),
            (3, true, 10000),
            (4, true, 10000),
            (3, false, 7000),
        ] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![FILL.number.into(); count];
            g.players[0].battle = vec![inst(1, &[BASE.number])];
            if tamer {
                g.players[0].battle.push(inst(2, &["BT1-086"]));
            }
            let mut e = Engine::new(g, &r);
            execute(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                false,
            );
            assert_eq!(crate::effective_dp(e.committed(), &r, 1), expected);
            assert_eq!(
                e.committed().players[0].trash.len(),
                count.saturating_sub(1).min(3)
            );
            assert_eq!(e.committed().players[0].hand.len(), 1);
        }
    }
    #[test]
    fn inherited_full_cost_gets_dp_and_triggers_each_other_return_observer_once() {
        let r = registry();
        let mut g = game();
        g.memory = 5;
        g.players[0].battle = vec![
            inst(1, &[CARD.number, HOST.number]),
            inst(2, &["P-048"]),
            inst(3, &["P-048"]),
        ];
        g.players[0].trash = vec![
            FILL.number.into(),
            "ST2-13".into(),
            "BT1-085".into(),
            "ST1-01".into(),
        ];
        let mut e = Engine::new(g, &r);
        execute(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            true,
        );
        assert_eq!(crate::effective_dp(e.committed(), &r, 1), 8000);
        assert_eq!(e.committed().memory, 7);
        assert_eq!(e.committed().players[0].trash.len(), 1);
        assert_eq!(e.committed().players[0].deck.len(), 23);
    }
    #[test]
    fn inherited_partial_or_declined_by_cost_cannot_get_the_dp_bonus() {
        let r = registry();
        for (count, accept) in [(2, true), (3, false)] {
            let mut g = game();
            g.players[0].battle = vec![inst(1, &[CARD.number, HOST.number])];
            g.players[0].trash = vec![FILL.number.into(); count];
            let mut e = Engine::new(g, &r);
            execute(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
                accept,
            );
            assert_eq!(crate::effective_dp(e.committed(), &r, 1), 6000);
            assert_eq!(e.committed().players[0].trash.len(), count);
        }
    }
}
