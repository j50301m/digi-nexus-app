//! EX11-034 QueenBeemon（クイーンビーモン） — Digimon / Green·Black / Lv.6 / DP 12000 / play cost 12 / Mega / Virus /
//!   [Cyborg]/[X Antibody]/[Royal Base]/[LIBERATOR].
//! Digivolve: Green·Black Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Royal Base] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may place 1 [Royal Base] trait
//!     card from your hand or trash face up as the top or bottom security card. Then, delete up to 8
//!     play cost's total worth of your opponent's Digimon. For each of your face-up security cards,
//!     add 2 to this effect's play cost maximum.
//!   [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 card with [Royal Base] in its
//!     text from your hand. For each of your face-up security cards, reduce this effect's paid play
//!     cost by 1.
//!   (Rule) Trait: Has [Insectoid] Type.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q1785, Q5851, Q5852, Q5853, Q5854, Q5855, Q5856, §15-14-1, §7-1-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_034::PLAY_PICK;

use crate::decision::prompt::catalog::ex11_034::PLAY_GATE;

use crate::decision::prompt::catalog::ex11_034::DELETE_PICK;

use crate::decision::prompt::catalog::ex11_034::MODE_BOTTOM;
use crate::decision::prompt::catalog::ex11_034::MODE_TOP;
use crate::decision::prompt::catalog::ex11_034::TOP_BOTTOM_MODE;

use crate::decision::prompt::catalog::ex11_034::PLACE_PICK;

/// A [Royal Base] trait card (any card type — the box says "card", not "Digimon").
fn royal_base_trait_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex11_034::TRAIT_EXACT_1.matches(&d)
}

/// The controller's face-up security count.
fn faceup_security_count(ctx: &Ctx) -> usize {
    ctx.game.security_face_up(ctx.controller).count()
}

/// Box 1 `[On Play][When Digivolving][When Attacking][Once Per Turn]` (ONE
/// `WhenPlayedDigivolvingOrAttacking` box, one §15-14-1 key): optionally place 1 [Royal Base] card
/// from hand/trash face up as top/bottom security, then delete up to (8 + 2×face-up) play cost worth
/// of the opponent's Digimon.
fn place_rb_then_delete(ctx: &Ctx) -> RunResult {
    // The [When Attacking] arm is subject-keyed; gate defensively on the attacker being self.
    if let Event::Attacking { iid, .. } = ctx.event.clone()
        && ctx.self_iid.clone() != Some(iid)
    {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let delete = |ctx: &Ctx| -> RunResult {
        let cap = 8 + 2 * faceup_security_count(ctx) as i32;
        let victims =
            ctx.pick_sum_capped_play_cost_prompt(Filter::opponent_digimon(), cap, &DELETE_PICK)?;
        Ok(if victims.is_empty() {
            Outcome::Nothing
        } else {
            Outcome::Sequence(Simultaneous::Delete { targets: victims }.into_ops())
        })
    };
    // (trash/hand candidate) as (from_hand, index-in-zone, card).
    let mut cands: Vec<(bool, usize, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(royal_base_trait_card) {
                cands.push((true, i, c.clone()));
            }
        }
        for (i, c) in ctx.game.trash(p).iter().enumerate() {
            if ctx.registry.get(c).is_some_and(royal_base_trait_card) {
                cands.push((false, i, c.clone()));
            }
        }
    }
    // (a) OPTIONAL place — labeled yes/no gate, then the source pick, then top/bottom.
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
        let zones: Vec<CardZone> = cands
            .iter()
            .map(|&(from_hand, _, _)| {
                if from_hand {
                    CardZone::Hand
                } else {
                    CardZone::Trash
                }
            })
            .collect();
        if let Some(&pos) = ctx
            .pick_from_cards_zoned_prompt(opts, zones, 0, 1, &PLACE_PICK)?
            .first()
            && let Some(&(from_hand, idx, _)) = cands.get(pos)
        {
            let top = ctx.pick_mode_prompt(&[&MODE_TOP, &MODE_BOTTOM], &TOP_BOTTOM_MODE)? == 0;
            let place = if from_hand {
                Op::PlaceHandCardOnSecurityTopFacedown {
                    player: p,
                    index: idx,
                    bottom: !top,
                    face_up: true,
                }
            } else {
                Op::ToSecurityFromTrash {
                    player: p,
                    index: idx,
                    top,
                    face_up: true,
                }
            };
            return Ok(Outcome::then_sequence(vec![place], move |ctx, _| {
                delete(ctx)
            }));
        }
    }
    delete(ctx)
}

/// Box 2 `[When Digivolving][When Attacking][Once Per Turn]` (ONE `WhenDigivolvingOrAttacking` box,
/// one §15-14-1 key): optionally play 1 [Royal Base]-in-text card from hand with the paid play cost
/// reduced by 1 per face-up security card.
fn play_rb_in_text(ctx: &ActivationCtx) -> RunResult {
    // The [When Attacking] arm is subject-keyed; gate defensively on the attacker being self.
    if let Event::Attacking { iid, .. } = ctx.event.clone()
        && ctx.self_iid.clone() != Some(iid)
    {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    // "[Royal Base] in its text" (Q5856) = the curated predicate — a typed `CardFilter` can't express
    // it, so the hand candidate list is built inline (EX9-047 idiom).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|card| {
                crate::card_query::catalog::ex11_034::TEXT_ROYALBASE.matches(&card)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(hand_index, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index: hand_index,
            payment: Payment::PrintedCost {
                discount: faceup_security_count(ctx) as i32,
            }, // reduce by 1 per face-up security card
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-034",
    name: "クイーンビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Royal Base] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
        crate::TypeTrait::LIBERATOR,
    ],
    rule_traits: &["昆虫型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may place 1 [Royal Base] trait card from your hand or trash face up as the top or bottom security card. Then, delete up to 8 play cost's total worth of your opponent's Digimon. For each of your face-up security cards, add 2 to this effect's play cost maximum.",
                "【登場時】【進化時】【アタック時】[ターンに1回]自分の手札/トラッシュから、特徴に「ローヤルベース」を持つカード1枚をセキュリティの上か下に表向きで置ける。その後、登場コスト合計8まで、相手のデジモンを消滅させる。自分の表向きのセキュリティ1枚ごとに、この効果の登場コスト上限+2。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方手牌/廢卡區中，可將1張擁有「皇家基地」特徵的卡片正面朝上放置在安全區上面或下面。之後，消滅對方合計在登場消耗值8以內的數碼寶貝。我方安全區每有1張正面朝上的卡片，此效果的登場消耗值上限+2。",
                "【登场时】【进化时】【攻击时】[每回合1次]可以从我方的手牌/废弃区中，将1张拥有“皇家基地”特征的卡牌正面朝上置于安防区最上方或最下方。此后，消灭对方登场费用合计最多为8的数码宝贝。我方每持有1张正面朝上的安防卡牌，此效果的登场费用上限+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may play 1 card with [Royal Base] in its text from your hand. For each of your face-up security cards, reduce this effect's paid play cost by 1.",
                "【進化時】【アタック時】[ターンに1回]自分の手札から、「ローヤルベース」の記述があるカード1枚を登場できる。自分の表向きのセキュリティ1枚ごとに、この効果で支払う登場コスト-1。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌中，1張有記載「皇家基地」的卡片可以登場。我方安全區每有1張正面朝上的卡片，以此效果耗費登場消耗值-1。",
                "【进化时】【攻击时】[每回合1次]可以从我方的手牌中，登场1张记述有“皇家基地”的卡牌。我方每持有1张正面朝上的安防卡牌，通过此效果需支付的登场费用-1。",
            ),
        },
    ],
    effects: &[
        // Box 1 — [On Play][When Digivolving][When Attacking][Once Per Turn] (ONE box, one OPT key).
        Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| place_rb_then_delete(ctx),
            },
        ),
        // Box 2 — [When Digivolving][When Attacking][Once Per Turn] (a SEPARATE box, its own OPT key).
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| play_rb_in_text(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Royal Base] trait card (a place-into-security candidate and, via number, a [Royal Base]-text
    // card too — BT18-044 is in the `has_royal_base_in_text` allowlist).
    static RB_CARD: CardDef = CardDef {
        number: "BT18-044",
        name: "ファンビーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    // An opponent Digimon with a small play cost (a delete target).
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Green Lv.5 base for the digivolve line.
    static G5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 12;
        g.next_iid = 40;
        g
    }

    #[test]
    fn royal_base_egg_returns_to_egg_deck_without_increasing_delete_limit() {
        let egg = crate::cards::card("EX11-003").unwrap();
        let reg = Registry::new(vec![&CARD, egg, &RB_CARD, &OPP, &G5]);
        for top in [true, false] {
            let mut g = base();
            g.memory = 10;
            g.players[0].battle.push(inst(1, &[CARD.number]));
            g.players[0].trash = vec![egg.number.into()];
            g.players[0].egg_deck = vec![egg.number.into()];
            g.players[0].security = vec![RB_CARD.number.into()];
            let mut target = inst(10, &[G5.number]);
            target.suspended = true;
            g.players[1].battle.push(target);
            g.players[1].battle.push(inst(11, &[OPP.number]));
            g.ensure_card_ids();
            let copy =
                serde_json::to_value(&g.players[0].trash[0]).unwrap()["identity"]["cid"].clone();
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            });
            let mut saw_delete = false;
            for _ in 0..30 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                result = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChooseMode { .. } => {
                        e.answer_choice(Answer::Number(if top { 0 } else { 1 }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    DecisionKind::ChooseDigimonSumCapped { dp_cap, .. } => {
                        assert_eq!(
                            dp_cap, 8,
                            "a redirected egg must not increase the limit to 10"
                        );
                        assert_eq!(e.game().players[0].security.len(), 1);
                        saw_delete = true;
                        e.answer_choice(Answer::Iids(vec![11]))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert!(saw_delete);
            assert_eq!(result, StepResult::Idle);
            let side = &e.committed().players[0];
            assert!(side.trash.is_empty());
            assert_eq!(
                serde_json::to_value(&side.egg_deck[0]).unwrap()["identity"]["cid"],
                copy
            );
            assert_eq!(side.security.len(), 1);
            assert!(!side.security[0].faceup);
        }
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "昆虫型"),
            "(Rule) Insectoid joins traits"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ローヤルベース"] && r.cost == 3)
        );
        assert!(royal_base_trait_card(LiveCard::loose(&RB_CARD)));
        assert!(
            crate::TextRef::test_family(crate::TextFamily::RoyalBase).matches(&RB_CARD),
            "BT18-044 is a [Royal Base]-text card"
        );
    }

    // Box 1 [On Play]: place a [Royal Base] card from hand face up as top security, then delete an
    // opponent Digimon within the play-cost cap (8 + 2×face-up).
    #[test]
    fn on_play_places_rb_faceup_and_deletes() {
        let reg = Registry::new(vec![&CARD, &RB_CARD, &OPP, &G5]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-034".into(), "BT18-044".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // play cost 5 ≤ cap 8
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut answered_place = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // do the place
                DecisionKind::ChooseCards { .. } if !answered_place => {
                    answered_place = true;
                    e.answer_choice(Answer::Indices(vec![0])) // the [Royal Base] card
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // top
                DecisionKind::ChooseDigimonSumCapped { .. } => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].security.iter().any(|s| s.faceup),
            "a [Royal Base] card was placed face up in security"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Digimon (play cost 5 ≤ 8 + 2×1) was deleted"
        );
    }

    // Box 2 [When Digivolving]: play a [Royal Base]-text card from hand with the paid cost reduced by
    // 1 per face-up security card (here 1 face-up → BT18-044 cost 3 − 1 = 2 paid).
    #[test]
    fn play_rb_in_text_discounts_by_faceup() {
        let reg = Registry::new(vec![&CARD, &RB_CARD, &G5]);
        let mut g = base();
        g.memory = 2; // exactly enough for cost 3 − 1 = 2
        g.players[0].battle.push(inst(1, &["T-G5"]));
        g.players[0].hand = vec!["EX11-034".into(), "BT18-044".into()];
        g.players[0].security = vec![SecCard::up(("T-G5".to_string()).into())]; // 1 face-up card
        g.players[0].deck = vec!["T-G5".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                // Both boxes fire on digivolving (Q5851) and each opens with a YesNo gate. DECLINE box
                // 1's place gate (so it does NOT consume BT18-044 into security) but ACCEPT box 2's play
                // gate — distinguished by the per-card prompt label.
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let is_play_gate = d
                        .prompt
                        .label
                        .as_ref()
                        .is_some_and(|l| l == PLAY_GATE.text());
                    e.answer_choice(Answer::Bool(is_play_gate))
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimonSumCapped { .. } => {
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-044")),
            "the [Royal Base]-text card was played (cost reduced by the face-up count)"
        );
    }
}
