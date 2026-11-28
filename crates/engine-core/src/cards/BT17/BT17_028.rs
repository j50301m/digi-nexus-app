//! BT17-028 AncientGarurumon（エンシェントガルルモン） — Digimon / Blue,Yellow / Lv.6 / DP 12000 / play 12 / digivolve
//!   Blue,Yellow 4 from Lv.5 / Mega / Data / [Ancient Animal]/[Ten Warriors].
//! Effect: [On Play] [When Digivolving] Return 1 of your opponent's Digimon with the lowest level
//!           to the hand.
//!         [Your Turn] [Once Per Turn] When an effect adds cards to your or your opponent's hand,
//!           your opponent adds the top card of their security stack to the hand.
//!         [On Deletion] You may return 1 Tamer card and 1 [Hybrid] trait Digimon card from your
//!           trash to the hand. Then, you may play 1 Tamer card from your hand without paying the
//!           cost.
//!         [Special Play Condition] DigiXros -3: [Lobomon]×[KendoGarurumon]
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2774 — the [Your Turn] box does NOT trigger off the digivolution bonus (a digivolve's
//!   §8-1-3 draw is not "an effect adds cards to a hand"). Q2776 — the [On Deletion] box may play
//!   a Tamer even if you return NOTHING from the trash (the two halves are independent "you may").
//!
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]`: return 1 opponent Digimon with the LOWEST
//!   printed level (a tie is a real pick among the minimum-level set; an unlevelled opponent Digimon
//!   §2-9 can't be "lowest level") to the hand.
//! - effect[2] `[Your Turn][Once Per Turn]` (`When::CardAddedToEitherHand`, N7 this spec): when an
//!   effect adds cards to YOUR or YOUR OPPONENT'S hand, your opponent adds their security top to the
//!   hand. One box, both directions, one OPT key (Q2774: the digivolve bonus is not such an effect).
//! - effect[3] `[On Deletion]`: TWO independent "you may" (Q2776) — (a) return up to 1 Tamer AND up
//!   to 1 [Hybrid]-trait Digimon from your trash to the hand in one optional grouped choice,
//!   THEN (b) you may play 1 Tamer from hand for free.
//! - `digixros` DigiXros -3: [Lobomon]×[KendoGarurumon] (two name slots, each max 1, -3 per card).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_028::BOUNCE_LOWEST;
use crate::decision::prompt::catalog::bt17_028::GROUP_HYBRID;
use crate::decision::prompt::catalog::bt17_028::GROUP_TAMER;
use crate::decision::prompt::catalog::bt17_028::RETURN_GATE;

use crate::decision::prompt::catalog::bt17_028::PLAY_TAMER_PICK;

// [On Play] [When Digivolving]: return 1 opponent Digimon with the lowest level to the hand.
fn return_lowest_level(ctx: &Ctx) -> RunResult {
    let min_level = CardNumber::lowest(
        ctx.all_digimons(Filter::opponent_digimon())
            .into_iter()
            .map(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
            }),
    );
    let lvl = min_level;
    if !lvl.exists() {
        return Ok(Outcome::Nothing); // no levelled opponent Digimon
    };
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(lvl).max_level(lvl),
        false,
        &BOUNCE_LOWEST,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
}

// [Your Turn][Once Per Turn] (When::CardAddedToEitherHand): when an effect adds cards to your or
// your opponent's hand, your opponent adds their security top to the hand.
fn either_hand_grew(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::CardAddedToHand { .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let opp = 1 - ctx.controller;
    // "your opponent adds the top card of their security stack to the hand." Skip on an empty
    // security stack (no top to move). The security TOP is the LAST element (BT14-084 idiom);
    // `Op::MoveToHand{Security}` moves it to the opponent's hand and fires SecurityRemoved.
    let Some(top) = ctx.game.security_len(opp).checked_sub(1) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: opp,
        zone: CardZone::Security,
        indices: vec![top],
    }]))
}

// [On Deletion]: (a) you may return 1 Tamer + 1 [Hybrid] Digimon from trash to hand; then (b) you
// may play 1 Tamer from hand for free. The two halves are independent (Q2776).
fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // (a) return up to 1 Tamer + up to 1 [Hybrid] Digimon from trash.
    {
        let tamer: Vec<usize> = ctx
            .game
            .trash(p)
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry
                    .get(c)
                    .is_some_and(|d| d.printed_card_type() == CardType::Tamer)
            })
            .map(|(i, _)| i)
            .collect();
        let hybrid: Vec<usize> = ctx
            .game
            .trash(p)
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry.get(c).is_some_and(|d| {
                    d.printed_card_type() == CardType::Digimon
                        && crate::card_query::catalog::bt17_028::TRAIT_EXACT_1.matches(&d)
                })
            })
            .map(|(i, _)| i)
            .collect();
        let mut candidates = tamer.clone();
        candidates.extend(hybrid.iter().copied());
        let groups = vec![
            PromptGroup {
                label: GroupLabel::Text(GROUP_TAMER.clone()),
                eligible: (0..tamer.len()).collect(),
                min: 1,
                max: 1,
            },
            PromptGroup {
                label: GroupLabel::Text(GROUP_HYBRID.clone()),
                eligible: (tamer.len()..candidates.len()).collect(),
                min: 1,
                max: 1,
            },
        ];
        let selected = ctx.pick_grouped_or_none_prompt(
            candidates
                .iter()
                .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                .collect(),
            groups,
            vec![CardZone::Trash; candidates.len()],
            &RETURN_GATE,
        )?;
        let indices: Vec<usize> = selected
            .into_iter()
            .filter_map(|choice| candidates.get(choice).copied())
            .collect();
        if !indices.is_empty() {
            ops.push(Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices,
            });
        }
    }
    if ops.is_empty() {
        return play_tamer_after_return(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        play_tamer_after_return(ctx)
    }))
}

fn play_tamer_after_return(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // (b) you may play 1 Tamer card from hand for free (Q2776: independent of part (a)).
    {
        let tamers: Vec<usize> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry
                    .get(c)
                    .is_some_and(|d| d.printed_card_type() == CardType::Tamer)
            })
            .map(|(i, _)| i)
            .collect();
        if !tamers.is_empty() {
            let opts: Vec<CardId> = tamers
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            if let Some(&pos) = ctx
                .for_play(
                    p,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_TAMER_PICK),
                )?
                .first()
                && let Some(&index) = tamers.get(pos)
            {
                ops.push(Op::PlayCardFromZone {
                    payment: Payment::WithoutPaying,
                    player: p,
                    zone: Zone::Hand,
                    index,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                });
            }
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT17-028",
    name: "エンシェントガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ANCIENT_ANIMAL,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    digixros: &[XrosReq {
        // DigiXros -3: [Lobomon]×[KendoGarurumon] — two name slots (each max 1), -3 per placed card.
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ヴォルフモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ガルムモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 3,
        distinct_numbers: false,
        distinct_names: false,
    }],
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
                "[On Play] [When Digivolving] Return 1 of your opponent's Digimon with the lowest level to the hand.",
                "【登場時】【進化時】最もLv.の低い相手のデジモン1体を手札に戻す。",
                "【登場時】【進化時】將對方1隻Lv.最低的數碼寶貝放回手牌。",
                "【登场时】【进化时】将对方1只Lv.数值最低的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may return 1 Tamer card and 1 [Hybrid] trait Digimon card from your trash to the hand. Then, you may play 1 Tamer card from your hand without paying the cost.",
                "【消滅時】自分のトラッシュから、テイマーカードと特徴に「ハイブリッド体」を持つデジモンカード1枚ずつを手札に戻せる。その後、自分の手札から、テイマーカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，可將馴獸師卡和擁有「混合體」特徵的數碼寶貝卡各1張放回手牌。之後，從我方手牌中，1張馴獸師卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，将1张驯兽师卡牌和1张拥有“混合体”特征的数码宝贝卡牌放回到手牌中。此后，可以从我方的手牌中，不支付费用登场1张驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When an effect adds cards to your or your opponent's hand, your opponent adds the top card of their security stack to the hand.",
                "【自分のターン】[ターンに1回]効果で自分/相手の手札が増えたとき、相手は相手のセキュリティを上から1枚手札に加える。",
                "【我方回合】［每回合1次］我方/對方因效果而增加手牌時，對方從對方安全區最上面將1張卡片加入手牌。",
                "【我方的回合】[每回合1次]当我方/对方的手牌因效果而增加时，对方将其安防区最上方的1张卡牌加入手牌。",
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
                run: |ctx| return_lowest_level(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_lowest_level(ctx),
            },
        ),
        Effect::new(
            When::CardAddedToEitherHand,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| either_hand_grew(ctx),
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

    static SRC_LV5: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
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
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    // A draw-1 Option, to drive the [Your Turn] CardAddedToEitherHand box (your hand grows).
    static DRAW_OPT: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawopt",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: bounce the LOWEST-level opponent Digimon (the Lv.3, not the Lv.5).
    #[test]
    fn returns_lowest_level_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC_LV5, &OPP3, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT17-028".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3];
        g.players[1].battle.push(inst(8, &["T-OPP3"])); // Lv.3 — the lowest
        g.players[1].battle.push(inst(9, &["T-OPP5"])); // Lv.5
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
                    assert_eq!(options, vec![8], "only the Lv.3 (lowest) is a candidate");
                    e.answer_choice(Answer::Iids(vec![8]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 8),
            "the Lv.3 was returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the Lv.5 stays"
        );
    }

    // box0 [On Play] (same body as box1 [When Digivolving], but via a normal hand play): bounce the
    // LOWEST-level opponent Digimon.
    #[test]
    fn on_play_returns_lowest_level_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP3, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-028".into()];
        g.players[1].battle.push(inst(8, &["T-OPP3"])); // Lv.3 — the lowest
        g.players[1].battle.push(inst(9, &["T-OPP5"])); // Lv.5
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![8])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 8),
            "the Lv.3 was returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the Lv.5 stays"
        );
    }

    // [Your Turn][OPT]: when your hand grows from an effect, the opponent mills their security top.
    #[test]
    fn either_hand_grow_mills_opponent_security() {
        let reg = Registry::new(vec![&CARD, &DRAW_OPT, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-028"]));
        g.players[0].hand = vec!["T-DRAW".into()];
        g.players[0].deck = vec!["T-OPP3".into(); 3];
        g.players[1].security = vec!["T-OPP3".into(), "T-OPP3".into()];
        let opp_sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            opp_sec_before - 1,
            "the opponent added their security top to hand"
        );
    }

    // [On Deletion]: return a Tamer + a [Hybrid] Digimon from trash, then play a Tamer from hand free.
    #[test]
    fn on_deletion_returns_and_plays_tamer() {
        // A test-only Option that deletes the chosen opponent Digimon (to trigger AncientGarurumon's
        // [On Deletion] from p1's side).
        fn delete_first_opp(ctx: &Ctx) -> RunResult {
            let iid = ctx
                .all_digimons(crate::FilterData::opponent_digimon())
                .into_iter()
                .next();
            Ok(match iid {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }]),
                None => crate::OutcomeData::Nothing,
            })
        }
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killer",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_first_opp(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &HYBRID, &KILLER, &OPP3]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 deletes p0's AncientGarurumon
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3; // p1's side
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-028"])); // p0's AncientGarurumon (the deletion victim)
        g.players[0].trash = vec!["T-TAM".into(), "T-HYB".into()]; // a Tamer + a Hybrid in trash
        g.players[0].hand = vec![]; // the returned Tamer is the only play candidate
        // p1 fields a RED Digimon so the red KILLER Option meets its §4-22 colour requirement.
        g.players[1].battle.push(inst(50, &["T-OPP3"]));
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&PLAY_TAMER_PICK) {
                assert!(
                    e.game().players[0]
                        .hand
                        .iter()
                        .any(|card| card.number() == &"T-TAM".to_string())
                );
                assert!(
                    e.game().players[0]
                        .hand
                        .iter()
                        .any(|card| card.number() == &"T-HYB".to_string())
                );
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // delete target
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    allow_none: true, ..
                } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The Tamer + Hybrid left the trash (returned to hand), then a Tamer was played from hand.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAM")),
            "a Tamer was played from hand for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-HYB"),
            "the [Hybrid] Digimon was returned from trash"
        );
    }
}
