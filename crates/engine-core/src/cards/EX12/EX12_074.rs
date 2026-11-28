//! EX12-074 Genshi Continent & Ashino Island（ゲンシ大陸＆アシノ島） — Option / White / use cost 3 /
//!   [Shambala]/[SW]/[TB].
//! [Effect]
//!   ＜Use Req. ([Shambala] trait)＞ (Specified cards let you ignore color requirements.)
//!   {Security} [Your Turn] [Once Per Turn] When one of your [Shambala] trait Digimon attacks,
//!     it may digivolve into a [Shambala] trait Digimon card in the hand with the cost reduced
//!     by 1.
//!   [Main] Add your bottom security card to the hand and place this card face up as the bottom
//!     security card. Then, you may play 1 [Shambala] trait card from your hand with the cost
//!     reduced by 3.
//! [Security]
//!   [Security] You may play 1 play cost 5 or lower [Shambala] trait card from your hand or
//!     trash without paying the cost.
//! Q&A: Q6892, Q6893-6896.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_074::ATTACK_GATE;
use crate::decision::prompt::catalog::ex12_074::ATTACK_PICK;

use crate::decision::prompt::catalog::ex12_074::PLAY_PICK;
use crate::decision::prompt::catalog::ex12_074::SEC_GATE;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::ex12_074::TRAIT_EXACT_1.matches(card)
}

/// `{Security}[Your Turn][OPT]` (NEW-7 face-up-security sweep): your [Shambala] attacker may
/// digivolve into a [Shambala] Digimon hand card at line cost −1.
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::ex12_074::TRAIT_EXACT_1),
    )
    .contains(&attacker)
}

fn faceup_attack_digivolve_discounted(ctx: &ActivationCtx) -> RunResult {
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &attacker,
            CardZone::Hand,
            &crate::effect_evolution::catalog::ex12_074::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::ex12_074::TRAIT_EXACT_1.matches(&d)
            },
        )
        .into_iter()
        .filter_map(|i| ctx.game.own_hand().get(i).cloned().map(|c| (i, c)))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&ATTACK_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pick) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &ATTACK_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_index, _)) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: attacker,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::ex12_074::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Main]`: the bottom-security cycle, THEN a gated optional play of 1 [Shambala] hand card
/// at cost −3 (Q6892: an empty stack skips only the add).
fn main_cycle_then_play(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.game.security_len(ctx.controller) > 0 {
        ops.push(Op::MoveToHand {
            player: ctx.controller,
            zone: CardZone::Security,
            indices: vec![0], // index 0 = the bottom of the stack (`Vec` tail = top)
        });
    }
    ops.push(Op::PlaceThisCardFaceUpOnSecurityBottom);
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        main_play_shambala(ctx)
    }))
}

fn main_play_shambala(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // ("play" — an Option can't be played, §7-1/§9-1, so only Digimon/Tamer cards qualify.)
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() != CardType::Option
                    && crate::card_query::catalog::ex12_074::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&pick) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?
            .first()
            && let Some((index, _)) = cands.get(pick).cloned()
        {
            ops.push(Op::PlayCardFromZone {
                payment: Payment::PrintedCost { discount: 3 },
                player: ctx.controller,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

/// `[Security]`: free play of 1 play-cost-≤5 [Shambala] card from hand OR trash.
fn security_play_shambala(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |d| {
            d.printed_card_type() != CardType::Option
                && d.is_play_cost_at_most(5)
                && crate::card_query::catalog::ex12_074::TRAIT_EXACT_1.matches(&d)
        },
        &SEC_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX12-074",
    name: "ゲンシ大陸＆アシノ島",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
    traits: &[
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
        crate::TypeTrait::TB,
    ],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Add your bottom security card to the hand and place this card face up as the bottom security card. Then, you may play 1 [Shambala] trait card from your hand with the cost reduced by 3.",
                "【メイン】自分のセキュリティを下から1枚手札に加え、このカードをセキュリティの下に表向きで置く。その後、自分の手札から、特徴「シャンバラ」を持つカード1枚を支払うコスト-3で登場できる。",
                "【主要】從我方安全區最下面將1張卡片加入手牌、將這張卡片正面朝上放置在安全區下面。之後，從我方手牌中，1張擁有「香巴拉」特徵的卡片耗費登場消耗值-3即可登場。",
                "【主要】将我方安防区最下方的1张卡牌加入手牌，并将此卡牌正面朝上置于安防区的最下方。此后，可以从我方的手牌中，以需支付的费用-3登场1张拥有“香巴拉”特征的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 play cost 5 or lower [Shambala] trait card from your hand or trash without paying the cost.",
                "【セキュリティ】自分の手札/トラッシュから、特徴「シャンバラ」を持つ登場コスト5以下のカード1枚をコストを支払わず登場できる。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「香巴拉」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“香巴拉”特征且登场费用不高于5的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Security} [Your Turn] [Once Per Turn]",
                "{セキュリティ}【自分のターン】[ターン1回]",
                "｛安全區｝【我方回合】［每回合1次］",
                "{安防}【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "{Security} [Your Turn] [Once Per Turn] When one of your [Shambala] trait Digimon attacks, it may digivolve into a [Shambala] trait Digimon card in the hand with the cost reduced by 1.",
                "{セキュリティ}【自分のターン】[ターン1回]特徴「シャンバラ」を持つ自分のデジモンがアタックしたとき、そのデジモンを手札の特徴「シャンバラ」を持つデジモンカードに支払うコスト-1で進化できる。",
                "｛安全區｝【我方回合】［每回合1次］我方擁有「香巴拉」特徵的數碼寶貝攻擊時，該數碼寶貝可以耗費消耗值-1進化成手牌中擁有「香巴拉」特徵的數碼寶貝卡。",
                "{安防}【我方的回合】[每回合1次]当我方拥有“香巴拉”特征的数码宝贝进行攻击时，可以将该数码宝贝以需支付的费用-1进化成手牌中拥有“香巴拉”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        // {Security}[Your Turn][OPT]: the NEW-7 face-up-security attack trigger.
        Effect::new(
            When::WhenYouAttack,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Security,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                run: |ctx| faceup_attack_digivolve_discounted(ctx),
            },
        ),
        // On-use [Main] (Hand): the bottom-security cycle + the discounted play.
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_cycle_then_play(ctx),
        }),
        // [Security]: free play of 1 play-cost-≤5 [Shambala] card from hand or trash.
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_shambala(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A lv.4 [Shambala] White attacker (also the ＜Use Req.＞ waiver source).
    static SHAM4: CardDef = CardDef {
        number: "T-SHAM474",
        name: "T-SHAM474",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SHAMBALA],
        ..CardDef::EMPTY
    };
    // The lv.5 [Shambala] digivolve target: printed White Lv.4 line, cost 3 (→ 2 after the -1).
    static SHAM5: CardDef = CardDef {
        number: "T-SHAM574",
        name: "T-SHAM574",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::SHAMBALA],
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static VAN: CardDef = CardDef {
        number: "T-VAN74",
        name: "T-VAN74",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // {Security}[Your Turn][OPT]: a face-up copy + a [Shambala] attack → the ATTACKER
    // digivolves into the [Shambala] hand card at line cost −1, mid-attack.
    #[test]
    fn faceup_attack_digivolves_attacker_at_minus_one() {
        let reg = Registry::new(vec![&CARD, &SHAM4, &SHAM5, &VAN]);
        let mut g = game();
        g.players[0].battle.push(inst(2, &["T-SHAM474"]));
        g.players[0].security = vec![SecCard::up("EX12-074".into())];
        g.players[0].hand = vec!["T-SHAM574".into()];
        g.players[0].deck = vec!["T-VAN74".into(); 3]; // the §8-1-3 digivolve draw
        g.players[1].security = vec!["T-VAN74".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        let atk = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(
            atk.stack_top().map(String::as_str),
            Some("T-SHAM574"),
            "the attacker digivolved mid-attack"
        );
        assert_eq!(crate::memory_from(c, 0), 10 - 2, "line cost 3 − 1 = 2 paid");
    }

    // [Main]: bottom security → hand, this card face up at the bottom, THEN the gated play
    // of a [Shambala] card at cost −3.
    #[test]
    fn main_cycles_then_plays_shambala_discounted() {
        let reg = Registry::new(vec![&CARD, &SHAM4, &VAN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SHAM474"])); // the ＜Use Req.＞ waiver source
        g.players[0].hand = vec!["EX12-074".into(), "T-SHAM474".into()];
        g.players[0].security = vec![
            SecCard::down("T-VAN74".into()), // bottom (index 0) — the one added to hand
            SecCard::down("T-VAN74".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 2);
        let bottom = &c.players[0].security[0];
        assert_eq!(
            bottom.card, "EX12-074",
            "this card became the bottom security card"
        );
        assert!(bottom.faceup, "placed FACE UP (Q6893 — it stays revealed)");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VAN74"),
            "the ex-bottom security card was added to the hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-SHAM474"))
                .count()
                >= 2,
            "the [Shambala] hand card was played"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            10 - 3 - 1,
            "use cost 3 + play cost 4 − 3 = 1"
        );
    }

    // The bottom security card joins the hand before the optional play is asked; declining keeps it.
    #[test]
    fn main_no_play_keeps_the_fresh_security_red_in_hand() {
        let red = crate::cards::card("EX12-006").expect("real Shambala Red card");
        let reg = Registry::new(vec![&CARD, red, &SHAM4, &VAN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SHAM474"])); // the ＜Use Req.＞ waiver source
        g.players[0].hand = vec!["EX12-074".into()];
        g.players[0].security = vec![
            SecCard::down("EX12-006".into()), // bottom: joins hand before the play decision
            SecCard::down("T-VAN74".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_play_gate = false;
        for _ in 0..8 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision");
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { min: 0, .. }
                    if d.prompt.label.as_ref() == Some(&PLAY_PICK) =>
                {
                    saw_play_gate = true;
                    assert_eq!(e.game().players[0].security.len(), 2);
                    assert!(e.game().players[0].security[0].faceup);
                    assert!(e.game().players[0].hand.iter().any(|c| c == "EX12-006"));
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(
            saw_play_gate,
            "the newly added [Shambala] card made the play optional"
        );
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|card| card == "EX12-006"));
        assert!(c.players[0].security[0].faceup);
        assert_eq!(
            crate::memory_from(c, 0),
            10 - 3,
            "declining the play pays no extra cost"
        );
    }

    // [Security]: checked on the opponent's attack → free play of a play-cost-≤5 [Shambala]
    // card from the TRASH.
    #[test]
    fn security_plays_shambala_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &SHAM4, &VAN]);
        let mut g = game();
        g.turn = 1; // the opponent's turn — p1 attacks p0
        g.memory = 0;
        g.players[1].battle.push(inst(1, &["T-VAN74"]));
        g.players[0].security = vec!["EX12-074".into()];
        g.players[0].trash = vec!["T-SHAM474".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SHAM474")),
            "the [Shambala] card was played from the trash for free"
        );
        assert_eq!(crate::memory_from(c, 0), 0, "free — no memory paid");
    }
}
