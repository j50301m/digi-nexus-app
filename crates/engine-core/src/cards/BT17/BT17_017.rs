//! BT17-017 AncientGreymon（エンシェントグレイモン） — Red/Purple Digimon / Lv.6 / DP 12000 / play cost 12 / Mega / Vaccine /
//!   [Ancient Dragon]/[Ten Warriors].
//! Digivolve: Red/Purple Lv.5: Cost 4.
//! Effect: ＜Security A. +1＞
//!         [On Play] [When Digivolving] Delete 1 of your opponent's Digimon with as much or less DP as
//!           this Digimon.
//!         [On Deletion] Return 1 Tamer card and 1 [Hybrid] trait Digimon card from your trash to the
//!           hand. Then, you may play 1 Tamer card from your hand without paying the cost.
//!         [Special Play Condition] DigiXros -3: [Agunimon]×[BurningGreymon]
//! Inherited: (none)
//! Security: (none)
//! Q&A:
//!   (SCOPE) Q2714 — "with as much or less DP as this Digimon" reads this Digimon's CURRENT effective
//!     DP (a snapshot); there is no cap-bonus interaction. `ctx.dp(me)`.
//!
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (BT16-011 idiom): delete 1 opponent Digimon whose
//!   effective DP ≤ THIS Digimon's effective DP — MANDATORY when a target exists.
//!
//! - DigiXros -3: [Agunimon] × [BurningGreymon] (two named max-1 slots, cost −3 per material). This is
//!   an ALTERNATIVE play (the printed digivolve line still applies normally).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_017::DELETE_PICK;
use crate::decision::prompt::catalog::bt17_017::RETURN_HYBRID_PICK;
use crate::decision::prompt::catalog::bt17_017::RETURN_TAMER_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "Delete 1 of your opponent's Digimon with as much or less DP as this Digimon." (Q2714: a
    // snapshot of this Digimon's effective DP.) Mandatory when a target exists.
    let cap = ctx.dp(&me);
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_dp(cap),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

fn is_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
}

fn hybrid_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt17_017::TRAIT_EXACT_1.matches(&d)
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "Return 1 Tamer card and 1 [Hybrid] trait Digimon card from your trash to the hand." Two
    // independent mandatory returns of DISTINCT cards (a Tamer index can't be reused as a Hybrid).
    let tamer_cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_tamer))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // Collect BOTH return indices into ONE `Op::MoveToHand` — it removes high→low in a single op, so
    // the indices stay valid. Two SEPARATE single-index ops would shift each other (removing the lower
    // Tamer index makes the later Hybrid index stale → it would grab the wrong card).
    let mut return_idxs: Vec<usize> = Vec::new();
    let mut used_tamer: Option<usize> = None;
    if !tamer_cands.is_empty() {
        let opts: Vec<CardId> = tamer_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_TAMER_PICK)?
            .first()
            && let Some(&(idx, _)) = tamer_cands.get(pos)
        {
            used_tamer = Some(idx);
            return_idxs.push(idx);
        }
    }
    let hybrid_cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != used_tamer) // distinct from the returned Tamer
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(hybrid_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !hybrid_cands.is_empty() {
        let opts: Vec<CardId> = hybrid_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_HYBRID_PICK)?
            .first()
            && let Some(&(idx, _)) = hybrid_cands.get(pos)
        {
            return_idxs.push(idx);
        }
    }
    if !return_idxs.is_empty() {
        ops.push(Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: return_idxs,
        });
    }
    if ops.is_empty() {
        play_tamer_after_return(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            play_tamer_after_return(ctx)
        }))
    }
}

fn play_tamer_after_return(ctx: &Ctx) -> RunResult {
    play_one_card_from_zones_step(ctx, &[Zone::Hand], is_tamer)
}

pub static CARD: CardDef = CardDef {
    number: "BT17-017",
    name: "エンシェントグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ANCIENT_DRAGON,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    properties: &[Property::SecurityAttack(1)],
    // [Special Play Condition] DigiXros -3: [Agunimon] × [BurningGreymon] — two named max-1 slots.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["アグニモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ヴリトラモン"]),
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with as much or less DP as this Digimon.",
                "【登場時】【進化時】このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Return 1 Tamer card and 1 [Hybrid] trait Digimon card from your trash to the hand. Then, you may play 1 Tamer card from your hand without paying the cost.",
                "【消滅時】自分のトラッシュから、テイマーカードと特徴に「ハイブリッド体」を持つデジモンカード1枚ずつを手札に戻す。その後、自分の手札から、テイマーカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，將馴獸師卡和擁有「混合體」特徵的數碼寶貝卡各1張放回手牌。之後，從我方手牌中，1張馴獸師卡不需耗費消耗值即可登場。",
                "【消灭时】从我方的废弃区中，将1张驯兽师卡牌和1张拥有“混合体”特征的数码宝贝卡牌放回到手牌中。此后，可以从我方的手牌中，不支付费用登场1张驯兽师卡牌。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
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

    static SOURCE5: CardDef = CardDef {
        number: "T-S5",
        name: "RedPurple5",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE_EQ: CardDef = CardDef {
        number: "T-FE",
        name: "Foe12mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000), // == own DP (deletable: "as much or less")
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE_BIG: CardDef = CardDef {
        number: "T-FB",
        name: "Foe13mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000), // > own DP (not deletable)
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HYBRID: CardDef = CardDef {
        number: "T-HY",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static AGUNIMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BURNING: CardDef = CardDef {
        number: "T-BG",
        name: "ヴリトラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_security_attack_plus_one() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-017"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "＜Security A. +1＞"
        );
    }

    // [On Play]/[When Digivolving]: delete an opponent with DP ≤ own (12000); the 13000 survives.
    #[test]
    fn digivolving_deletes_le_own_dp() {
        let reg = Registry::new(vec![&CARD, &SOURCE5, &FOE_EQ, &FOE_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT17-017".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FE"])); // == 12000 (deletable)
        g.players[1].battle.push(inst(11, &["T-FB"])); // 13000 (not deletable)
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the == 12000 opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 13000 opponent survives"
        );
    }

    // box0 [On Play] (same delete body as box1 [When Digivolving], but via a normal hand play):
    // delete an opponent with DP ≤ own printed DP (12000).
    #[test]
    fn on_play_deletes_le_own_dp() {
        let reg = Registry::new(vec![&CARD, &FOE_EQ, &FOE_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-017".into()];
        g.players[1].battle.push(inst(10, &["T-FE"])); // == 12000 (deletable)
        g.players[1].battle.push(inst(11, &["T-FB"])); // 13000 (not deletable)
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the == 12000 opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 13000 opponent survives"
        );
    }

    // [On Deletion]: return 1 Tamer + 1 [Hybrid] from trash; then play a hand Tamer for free.
    #[test]
    fn on_deletion_returns_and_plays_tamer() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(15),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER, &TAMER, &HYBRID]);
        for (return_cards, accept) in [(true, true), (true, false), (false, true)] {
            let mut g = Game::new();
            g.turn = 1; // opponent's turn — they attack & delete AncientGreymon
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 0;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT17-017"]));
            g.players[0].battle.last_mut().unwrap().suspended = true; // a legal attack target
            if return_cards {
                g.players[0].trash = vec!["T-TMR".into(), "T-HY".into()];
            } else {
                g.players[0].hand = vec!["T-TMR".into()];
            }
            g.players[1].battle.push(inst(2, &["T-ATK"]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1),
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseCards { min: 1, .. } => {
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        assert!(
                            e.game().players[0].hand.iter().any(|card| card == "T-TMR"),
                            "the optional play question follows the actual returns"
                        );
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            // Both a Tamer and a [Hybrid] were returned to hand (and one Tamer free-played to the field).
            assert_eq!(
                c.players[0].hand.iter().any(|x| x == "T-HY"),
                return_cards,
                "the [Hybrid] returned to hand"
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-TMR")),
                accept,
                "a Tamer was free-played from hand on deletion"
            );
            assert_eq!(
                c.players[0].hand.iter().any(|card| card == "T-TMR"),
                !accept
            );
            // Both RETURNED cards left the trash — only the deleted AncientGreymon itself remains there.
            assert!(
                !c.players[0]
                    .trash
                    .iter()
                    .any(|x| x == "T-TMR" || x == "T-HY"),
                "returned cards left trash"
            );
            assert_eq!(
                c.players[0].trash,
                vec!["BT17-017".to_string()],
                "only the deleted Digimon is in trash"
            );
        }
    }

    // DigiXros -3: [Agunimon] × [BurningGreymon] → play cost 12 − 6 = 6.
    #[test]
    fn digixros_reduces_cost() {
        let reg = Registry::new(vec![&CARD, &AGUNIMON, &BURNING]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-017".into()];
        g.players[0].battle.push(inst(1, &["T-AGU"]));
        g.players[0].battle.push(inst(2, &["T-BG"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(before - c.memory, 6, "DigiXros -3 ×2: 12 − 6 = 6 paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-017")),
            "AncientGreymon DigiXros-played"
        );
    }
}
