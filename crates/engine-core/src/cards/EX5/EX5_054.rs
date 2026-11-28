//! EX5-054 MetalEtemon（メタルエテモン） — Digimon / Black·Yellow / Lv.6 / DP 12000 / play 12 / Mega / Virus /
//!   [Cyborg].
//! Digivolve: Black·Yellow Lv.5: Cost 4 (§4-24 dump row `["black","yellow"]` = TWO single-colour OR
//!   lines). [Special Digivolution Condition] [Digivolve] Lv.5 w/[Etemon]/[Sukamon] in name: Cost 3.
//! [Effect]
//!   [On Play][When Digivolving] Delete 1 of your opponent's play cost 3 or lower Digimon or Tamers.
//!     For each card with [Etemon] or [Sukamon] in its name in your trash, add 1 to the maximum play
//!     cost this effect can choose.
//!   [Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, by placing 1 card with
//!     [Etemon] or [Sukamon] in its name from your hand on top of your security stack, you may switch
//!     the target of attack to this Digimon or the player.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3646, Q3647, §15-7, §2-3-1-3.

use crate::card_query::catalog::ex5_054 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_054::DELETE_PICK;
use crate::decision::prompt::catalog::ex5_054::PLACE_GATE;
use crate::decision::prompt::catalog::ex5_054::PLACE_PICK;

use crate::decision::prompt::catalog::ex5_054::SWITCH_MODE;
// Switch-target mode labels from the card text (EN/JA/zh-Hant/zh-Hans).
use crate::decision::prompt::catalog::ex5_054::MODE_THE_PLAYER;
use crate::decision::prompt::catalog::ex5_054::MODE_THIS_DIGIMON;

/// "[Etemon] or [Sukamon] in its name" (§2-3-1-3, alias-aware `name_contains`).
fn etemon_or_sukamon(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d) || query::PRINTED_2.matches(&d)
}

/// The opponent's battle-area Digimon OR Tamers whose EFFECTIVE play cost ≤ `cap` (a face-down
/// instance is neither in play). "Digimon or Tamer" is the card-type OR `Filter` can't express.
fn opponent_digimon_or_tamer_max_cost(ctx: &Ctx, cap: i32) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        // Q843: a card with NO play cost is outside the play-cost order, so it
        // never satisfies a "play cost N or less" bound.
        .filter(|i| {
            ctx.game
                .effective_play_cost(ctx.registry, &i.iid())
                .matches(|c| c <= cap)
        })
        .map(|i| i.iid())
        .collect()
}

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent Digimon/Tamer with cost ≤ (3 + trashed
/// [Etemon]/[Sukamon] name count).
fn on_play_delete(ctx: &Ctx) -> RunResult {
    let bonus = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .filter(|c| ctx.registry.get(c).is_some_and(etemon_or_sukamon))
        .count();
    let cap = 3i32.saturating_add(bonus as i32);
    let cands = opponent_digimon_or_tamer_max_cost(ctx, cap);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// `[Opponent's Turn][Once Per Turn]`: when an opponent's Digimon attacks, place an [Etemon]/[Sukamon]
/// hand card on top of security (cost), then optionally switch the attack to this Digimon or the player.
static WHEN_OPPONENT_ATTACKS_REDIRECT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.game.turn() != ctx.controller
            && matches!(ctx.event.clone(), Event::Attacking { .. })
            && ctx.self_iid.clone().is_some()
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardOnSecurity {
            sources: CostCardSources::Hand,
            accept: etemon_or_sukamon,
            prompt: &PLACE_PICK,
            top: true,
            face_up: false,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let mut ops: Vec<Op> = Vec::new();
            // Q3646: the cost is paid; the switch itself is a further "may" — decline keeps only the cost.
            if let Some(choice) = ctx
                .pick_optional_mode_prompt(&[&MODE_THIS_DIGIMON, &MODE_THE_PLAYER], &SWITCH_MODE)?
            {
                let target = if choice == 0 {
                    AttackTarget::Digimon(me)
                } else {
                    AttackTarget::Player
                };
                ops.push(Op::SwitchAttackTarget { target });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX5-054",
    name: "メタルエテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Printed "Black·Yellow Lv.5 cost 4" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Black],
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
        // [Special Digivolution Condition] Lv.5 w/[Etemon]/[Sukamon] in name: Cost 3 (two name lines).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("エテモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("スカモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Delete 1 of your opponent's play cost 3 or lower Digimon or Tamers. For each card with [Etemon] or [Sukamon] in its name in your trash, add 1 to the maximum play cost this effect can choose.",
                "【登場時】【進化時】登場コスト3以下の相手のデジモン/テイマー1体を消滅させる。自分のトラッシュの名称に「エテモン」/「スカモン」を含むカード1枚ごとに、この効果で選べる登場コストの上限+1。",
                "【登場時】【進化時】消滅對方1隻登場消耗值3以下的數碼寶貝/馴獸師。我方廢卡區中每有1張名稱包含「悟空獸」/「大便獸」的卡片，使用此效果可以選擇的登場消耗值上限+1。",
                "【登场时】【进化时】消灭对方1只登场费用不高于3的数码宝贝/驯兽师。我方废弃区中每有1张名称中包含“猿猴兽”/“大便兽”的卡牌，通过此效果可以选择的登场费用上限+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】［ターンに1回］",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, by placing 1 card with [Etemon] or [Sukamon] in its name from your hand on top of your security stack, you may switch the target of attack to this Digimon or the player.",
                "【相手のターン】［ターンに1回］相手のデジモンがアタックしたとき、自分の手札から、名称に「エテモン」/「スカモン」を含むカード1枚を自分のセキュリティの上に置くことで、アタックの対象をこのデジモンかプレイヤーに変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，從我方手牌中，將1張名稱包含「悟空獸」/「大便獸」的卡片放置在我方安全區上面，攻擊對象可以變為此數碼寶貝或玩家。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可从我方的手牌中，将1张名称中包含“猿猴兽”/“大便兽”的卡牌置于我方安防区最上方，并可以将攻击对象变更为此数码宝贝或玩家。",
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
                run: |ctx| on_play_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_delete(ctx),
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WHEN_OPPONENT_ATTACKS_REDIRECT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A card whose name contains [Etemon] — a trash-count card AND a hand-cost card.
    static ETE: CardDef = CardDef {
        number: "T-ETE",
        name: "エテモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-F4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A cost-5 opponent Tamer — targetable only once the cap climbs to ≥5.
    static TAMER5: CardDef = CardDef {
        number: "T-TM5",
        name: "Tamer5",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The p1 attacker (5000 DP) — loses a redirected battle to MetalEtemon (12000).
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(5) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(5) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("エテモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("スカモン") && r.cost == 3)
        );
    }

    // [On Play] base cap 3 (empty trash): deletes a cost-3 opponent Digimon; a cost-4 stays.
    #[test]
    fn on_play_base_cap_deletes_cost3() {
        let reg = Registry::new(vec![&CARD, &FOE3, &FOE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 20;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-054".into()];
        g.players[1].battle.push(inst(10, &["T-F3"])); // cost 3 → targetable at cap 3
        g.players[1].battle.push(inst(11, &["T-F4"])); // cost 4 → not targetable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(!options.contains(&11), "cost-4 is above the base cap");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-3 opponent Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "cost-4 opponent Digimon stays"
        );
    }

    // A Black Lv.5 body named neither [Etemon] nor [Sukamon]: it matches ONLY the printed Black
    // Lv.5 line, so the digivolve asks no line-choice question of its own.
    static SRC_LV5: CardDef = CardDef {
        number: "T-B5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): the same base-cap delete off a real Black Lv.5
    // digivolution — an empty trash keeps the cap at the printed 3.
    #[test]
    fn when_digivolving_base_cap_deletes_cost3() {
        let reg = Registry::new(vec![&CARD, &FOE3, &FOE4, &SRC_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].hand = vec!["EX5-054".into()];
        g.players[0].deck = vec!["T-B5".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-F3"])); // play cost 3 → within the base cap
        g.players[1].battle.push(inst(11, &["T-F4"])); // play cost 4 → above it
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-3 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-4 opponent stays (empty trash ⇒ cap 3)"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            6 - 4,
            "the Black Lv.5 line cost 4"
        );
    }

    // [On Play] dynamic cap: 2 [Etemon]-named cards in trash lift the cap to 5, so a cost-5 opponent
    // TAMER becomes deletable. Revert-proof: without the +2 trash bonus, cost-5 is above cap 3.
    #[test]
    fn on_play_dynamic_cap_deletes_cost5_tamer() {
        let reg = Registry::new(vec![&CARD, &ETE, &TAMER5, &FOE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 20;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-054".into()];
        g.players[0].trash = vec!["T-ETE".into(), "T-ETE".into()]; // 2 Etemon-named → cap 3+2 = 5
        g.players[1].battle.push(inst(10, &["T-TM5"])); // Tamer cost 5 → targetable at cap 5
        g.players[1].battle.push(inst(11, &["T-F4"])); // Digimon cost 4 → also a candidate, not chosen
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10),
                        "cost-5 Tamer is in-cap once trash lifts it to 5"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-5 opponent Tamer deleted"
        );
    }

    // [Opponent's Turn] redirect: place an [Etemon] hand card on security, switch the attack (aimed at
    // the player) onto MetalEtemon → the 5000 attacker loses the battle to the 12000 Mega and is
    // deleted; no security check consumed the defender's stack. Revert-proof: without
    // `SwitchAttackTarget` the attack hits the player and the attacker survives.
    #[test]
    fn opponent_attack_redirected_to_this_digimon() {
        let reg = Registry::new(vec![&CARD, &ETE, &ATK]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3; // p1's turn
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-054"])); // MetalEtemon on the defender's field
        g.players[0].hand = vec!["T-ETE".into()]; // the [Etemon] cost card
        g.players[0].security = vec![SecCard::down("T-ETE".into())]; // 1 security (attack-player legal)
        g.players[1].battle.push(inst(2, &["T-ATK"])); // the 5000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The switch-target mode: 0 = "This Digimon".
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // The [Etemon] cost-card pick (the only option).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Both gates (place cost / switch) = yes.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the redirected 5000 attacker lost to the 12000 Mega"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "MetalEtemon survived the redirected attack"
        );
        // The [Etemon] card was placed on top of security (cost paid) and no §13 check popped a card.
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the cost card was added; no security check consumed the stack"
        );
        assert_eq!(
            c.players[0]
                .security
                .last()
                .map(|s| s.card.number().clone()),
            Some("T-ETE".to_string()),
            "cost card on top"
        );
    }

    // A weak suspended p0 Digimon — the opponent's declared (Digimon) attack target for the decline
    // test. Attacking a Digimon means no §13 security check consumes the placed cost card.
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    // [Opponent's Turn] Q3646: place the cost card but DECLINE the switch → the attack proceeds
    // against its DECLARED Digimon target (not redirected onto MetalEtemon), and the cost card is on
    // security. Revert-proof for the "decline" branch: were the switch forced, iid 3 would survive
    // (the attack would hit MetalEtemon instead).
    #[test]
    fn may_place_cost_yet_decline_switch() {
        let reg = Registry::new(vec![&CARD, &ETE, &ATK, &WEAK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-054"])); // MetalEtemon (never battles here)
        let mut weak = inst(3, &["T-WEAK"]);
        weak.suspended = true; // a legal Digimon attack target
        g.players[0].battle.push(weak);
        g.players[0].hand = vec!["T-ETE".into()];
        g.players[1].battle.push(inst(2, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(3),
        });
        let mut placed_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) && (!placed_gate) {
                placed_gate = true; // first gate: place the cost → yes
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo if !placed_gate => {
                    placed_gate = true; // first gate: place the cost → yes
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseMode {
                    decline: Some(decline),
                    ..
                } => e.answer_choice(Answer::Number(decline as i32)), // second gate: decline the switch
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The cost card was placed even though the switch was declined (Q3646); no check consumed it.
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-ETE"),
            "the cost card is on security (placed even without a switch)"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "the [Etemon] cost card left the hand"
        );
        // The declared target (the weak 1000 Digimon) took the attack and was deleted; the attack was
        // NOT redirected onto MetalEtemon (which stays untouched).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the declared 1000 target lost the battle"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "MetalEtemon was not the target (switch declined)"
        );
    }
}
