//! P-023 Patamon's Confession（パタモンの告白） — option, yellow, play 0.
//! Effect: 【メイン】自分の「高石タケル」がいるとき、自分の「パタモン」1体を自分のセキュリティの下に裏向きで置く。そのデジモンの進化元は破棄する。
//! Inherited: none
//! Security: 【セキュリティ】このカードを手札に加える。

use crate::card_query::catalog::p_023 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_023::*;
fn controls(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_field_top(ctx.registry, &i.iid())
            .is_some_and(|d| query::TAMER.matches(&d))
    })
}
fn targets(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| ctx.matches_name(i, &query::DIGIMON))
        .collect()
}
fn main(ctx: &Ctx) -> RunResult {
    if !controls(ctx) {
        return Ok(Outcome::Nothing);
    };
    let Some(iid) = ctx
        .pick_from_iids_prompt(targets(ctx), 1, 1, &PLACE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::FieldToSecurity {
        iid,
        top: false,
        face_up: false,
    }]))
}
pub static CARD: CardDef = CardDef {
    number: "P-023",
    name: "パタモンの告白",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(0),
    effect_texts: &[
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
                "[Main] If you have [T.K. Takaishi] in play, place 1 of your [Patamon] at the bottom of your security stack face down. Trash that Digimon's digivolution cards.",
                "【メイン】自分の「高石タケル」がいるとき、自分の「パタモン」1体を自分のセキュリティの下に裏向きで置く。そのデジモンの進化元は破棄する。",
                "【主要】場上存在我方的「高石岳」時，將我方1隻「巴達獸」背面朝上放置在我方安全區下。廢除該數碼寶貝的進化元。",
                "【主要】当我方场上存在\"高石岳\"时，将我方1只\"巴达兽\"正面朝下置于安防区最下方。丢弃该数码宝贝的所有进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to your hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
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
    fn exact_patamon_top_moves_to_security_bottom_and_all_sources_go_to_trash() {
        let r = registry();
        let mut g = game();
        g.memory = 5;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle = vec![
            inst(1, &["BT1-087"]),
            inst(2, &[FILL.number, BASE.number, "ST3-04"]),
        ];
        let mut e = Engine::new(g, &r);
        let before = serde_json::to_value(e.committed()).unwrap();
        execute(
            &mut e,
            &r,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            true,
        );
        let after = serde_json::to_value(e.committed()).unwrap();
        assert_eq!(
            after["players"][0]["security"][0]["card"]["identity"]["cid"]
                .as_u64()
                .expect("physical card CID"),
            before["players"][0]["battle"][1]["stack"][2]["card"]["identity"]["cid"]
                .as_u64()
                .expect("physical card CID")
        );
        assert!(!e.committed().players[0].security[0].faceup);
        assert_eq!(e.committed().players[0].battle.len(), 1);
        let trash = e.committed().players[0]
            .trash
            .iter()
            .map(|c| c.as_str())
            .collect::<Vec<_>>();
        assert!(trash.contains(&FILL.number));
        assert!(trash.contains(&BASE.number));
        assert!(trash.contains(&CARD.number));
        let trash_ids: Vec<_> = after["players"][0]["trash"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["identity"]["cid"].as_u64().unwrap())
            .collect();
        for position in 0..2 {
            assert!(trash_ids.contains(&before["players"][0]["battle"][1]["stack"][position]["card"]["identity"]["cid"].as_u64().unwrap()));
        }
        assert_eq!(e.committed().memory, 5);
    }
    #[test]
    fn no_tamer_wrong_side_or_no_patamon_still_allows_legal_use_but_moves_nothing() {
        let r = registry();
        for scenario in 0..3 {
            let mut g = game();
            g.memory = 5;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle = vec![
                inst(1, &[FILL.number]),
                inst(2, &[if scenario == 2 { FILL.number } else { "ST3-04" }]),
            ];
            if scenario == 1 {
                g.players[1].battle = vec![inst(3, &["BT1-087"])];
            }
            if scenario == 2 {
                g.players[0].battle.push(inst(3, &["BT1-087"]));
            }
            let mut e = Engine::new(g, &r);
            let before = e.committed().players[0].battle.len();
            execute(
                &mut e,
                &r,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
                true,
            );
            assert_eq!(e.committed().players[0].security.len(), 5);
            assert_eq!(e.committed().players[0].battle.len(), before);
            assert_eq!(e.committed().memory, 5);
        }
    }
    #[test]
    fn real_security_check_returns_the_same_option_to_hand() {
        let r = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -5;
        g.players[1].battle = vec![inst(10, &[HOST.number])];
        g.players[0].security = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        let before = serde_json::to_value(e.committed()).unwrap();
        execute(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            false,
        );
        let after = serde_json::to_value(e.committed()).unwrap();
        assert_eq!(
            after["players"][0]["hand"][0]["identity"]["cid"]
                .as_u64()
                .expect("physical card CID"),
            before["players"][0]["security"][0]["card"]["identity"]["cid"]
                .as_u64()
                .expect("physical card CID")
        );
        assert!(e.committed().players[0].battle.is_empty());
    }
}
