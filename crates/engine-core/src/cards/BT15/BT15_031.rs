//! BT15-031 MetalSeadramon（メタルシードラモン） — Digimon / Blue / Lv.6 / DP 11000 / play 11 / digivolve Blue 3 from Lv.5
//! Traits: Cyborg · Dark Masters · Form Mega · Attribute Data
//! [Effect]
//!   [On Play] [When Attacking] Return 1 of your opponent's level 5 or lower Digimon to the hand.
//!   [Your Turn] This Digimon can only digivolve into white Digimon.
//!   [End of Opponent's Turn] Delete this Digimon. Then, you may play 1 Digimon card with the
//!     [Dark Masters] trait, other than [MetalSeadramon], from your hand without paying the cost.
//! [Inherited] ＜Blocker＞
//! [Security] (none)
//!
//! Q&A references: Q2514.

use crate::card_query::catalog::bt15_031 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_031::BOUNCE_PICK;

fn into_white(d: LiveCard<'_>) -> bool {
    d.is_digimon_card() && d.printed_colors().contains(&Color::White)
}

/// "1 Digimon card with the [Dark Masters] trait, other than [MetalSeadramon]."
fn other_dark_masters_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt15_031::TRAIT_EXACT_1.matches(&d)
        && !query::NAME_EXACT_METALSEADRAMON.matches(&d)
}

fn on_play_or_attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(5),
            false,
            &BOUNCE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid }]),
            None => Outcome::Nothing,
        },
    )
}

fn end_of_opponent_turn(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete { iid: me }],
        |ctx, _| play_one_card_from_zones_step(ctx, &[Zone::Hand], other_dark_masters_digimon),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-031",
    name: "メタルシードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::DARK_MASTERS],
    digivolve_into: Some(DigivolveIntoRestriction {
        turn: TurnScope::YourTurn,
        accept: into_white,
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking]",
                "【登場時】【アタック時】",
                "【登場時】【攻擊時】",
                "【登场时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] Return 1 of your opponent's level 5 or lower Digimon to the hand.",
                "【登場時】【アタック時】Lv.5以下の相手のデジモン1体を手札に戻す。",
                "【登場時】【攻擊時】Lv.5以下の將對方1隻的數碼寶貝放回手牌。",
                "【登场时】【攻击时】将对方1只等级不高于Lv.5的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] Delete this Digimon. Then, you may play 1 Digimon card with the [Dark Masters] trait, other than [MetalSeadramon], from your hand without paying the cost.",
                "【相手のターン終了時】このデジモンを消滅させる。その後、自分の手札から、「メタルシードラモン」以外の特徴に「ダークマスターズ」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【對方回合結束時】消滅此數碼寶貝。之後，從我方手牌中，1張「鋼鐵海龍獸」以外擁有「黑暗四天王」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【对方的回合结束时】消灭此数码宝贝。此后，可以从我方的手牌中，不支付费用登场1张“金属海龙兽”以外的拥有“黑暗四天王”特征的数码宝贝卡牌。",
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
                run: |ctx| on_play_or_attacking(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_attacking(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_opponent_turn(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static DM: CardDef = CardDef {
        number: "T-DM",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::DARK_MASTERS],
        ..CardDef::EMPTY
    };
    static WHITE6: CardDef = CardDef {
        number: "T-W6",
        name: "Whitemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(20),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static NONWHITE7: CardDef = CardDef {
        number: "T-N7",
        name: "Nonwhitemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(20),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: bounce an opp Lv.5; the Lv.6 is not eligible.
    #[test]
    fn on_play_bounces_le5() {
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-031".into()];
        g.players[1].battle.push(inst(20, &["T-O5"]));
        g.players[1].battle.push(inst(21, &["T-O6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut bounce_opts: Option<Vec<crate::Iid>> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    bounce_opts = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            bounce_opts
                .as_ref()
                .is_some_and(|o| o.contains(&20) && !o.contains(&21)),
            "only the Lv.≤5 opponent is offered"
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 20),
            "the Lv.5 was bounced"
        );
    }

    // [When Attacking]: same bounce-1-Lv≤5 effect, fired by declaring an attack.
    #[test]
    fn when_attacking_bounces_le5() {
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-031"]));
        g.players[1].battle.push(inst(20, &["T-O5"]));
        g.players[1].security = vec![];
        g.players[1].deck = vec!["T-O5".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 20),
            "the Lv.5 opponent was bounced by [When Attacking]"
        );
    }

    // [Your Turn] only-digivolve-white: a non-white Lv.7 line is suppressed; a white one works.
    #[test]
    fn only_digivolves_into_white() {
        let reg = Registry::new(vec![&CARD, &WHITE6, &NONWHITE7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-031"])); // MetalSeadramon as the source top
        g.players[0].hand = vec!["T-N7".into()]; // a non-white Lv.7 (Blue Lv.6 line)
        g.players[0].deck = vec!["T-W6".into(); 2];
        let mut e = Engine::new(g, &reg);
        // Non-white target: the only-white restriction suppresses the line → illegal → no-op.
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["BT15-031".to_string()],
            "the non-white digivolve was suppressed"
        );
    }

    // [End of Opponent's Turn]: delete self, then free-play another [Dark Masters] Digimon.
    #[test]
    fn eot_deletes_self_and_plays_dark_masters() {
        for play in [false, true] {
            let reg = Registry::new(vec![&CARD, &DM]);
            let mut g = Game::new();
            g.turn = 1; // the OPPONENT's turn (p1); MetalSeadramon's controller is p0
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 0; // p1 ends their Main → handover fires [End of Opponent's Turn] for p0
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &["BT15-031"]));
            g.players[0].hand = vec!["T-DM".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        assert!(
                            !e.game().players[0].battle.iter().any(|i| i.iid == 1),
                            "self deletion resolves before the independent play question"
                        );
                        assert_eq!(e.game().players[0].trash, vec!["BT15-031"]);
                        e.answer_choice(Answer::Indices(if play { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            let c = e.committed();
            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 1),
                "MetalSeadramon deleted itself"
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-DM")),
                play,
                "the independent play follows its own answer"
            );
            assert_eq!(
                c.players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == &"T-DM".to_string()),
                !play
            );
            assert_eq!(r, StepResult::Idle);
        }
    }
}
