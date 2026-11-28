//! EX5-013 Zhuqiaomon ACE（スーツェーモンACE） — digimon / red·purple / Lv.6 / DP 12000 / play 7 / Mega / Virus / [Holy Bird]·[Four Sovereigns].
//! Digivolve: colors red·purple; cost 4; level 5.
//! Effect: [特殊進化] 〔進化〕特徴に「デーヴァ」を持つLv.5:コスト3
//! ［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）【進化時】【アタック時】［ターンに1回］DP6000以下のデジモン1体か特徴に「デーヴァ」を持つデジモン1体を消滅させることで、ターン終了まで、このデジモンは≪Sアタック+1≫を得る。【消滅時】最もDPの高い相手のデジモン1体を消滅させる。
//! [特別ルール] ≪オーバーフロー《-4》≫（バトルエリアかカードの下から、それ以外の場所に送られる場合、メモリー-4）
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_013::COST_GATE;
use crate::decision::prompt::catalog::ex5_013::COST_PICK;
use crate::decision::prompt::catalog::ex5_013::HIGHEST_DP_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX5-013");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// A field Digimon that has the [Deva] trait OR whose EFFECTIVE DP is 6000 or less.
fn deva_or_le6000(ctx: &Ctx, iid: Iid) -> bool {
    let deva = top_card_def(ctx.game, ctx.registry, &iid)
        .is_some_and(|d| crate::card_query::catalog::ex5_013::TRAIT_EXACT_1.matches(&d));
    deva || ctx.dp(&iid) <= CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())
}

/// `[When Digivolving][When Attacking][OPT]`: by deleting 1 Digimon (either side) with [Deva] or DP
/// ≤ 6000, this Digimon gains ＜Security A. +1＞ for the turn (Q3550: may hit your own).
const COST_DELETE_THEN_SEC_ATTACK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(_me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            let cands: Vec<Iid> = ctx
                .all_digimons(Filter::any_digimon())
                .into_iter()
                .filter(|i| deva_or_le6000(ctx, i.clone()))
                .collect();
            if cands.is_empty() {
                return Vec::new(); // cost unpayable / declined → OPT preserved
            }
            cands
        },
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        }]))
    }),
});

/// `[On Deletion]` "Delete 1 of your opponent's highest DP Digimon."
fn on_deletion_delete_highest_dp(ctx: &Ctx) -> RunResult {
    delete_one_highest_opponent(
        ctx,
        // Ruling 57 invariant A (§2-5-3 / Q6480 / Q6267): a DP-LESS Digimon has no DP, so it
        // neither sets nor ties the extreme — `NoDP` is not `DP(0)`.
        |ctx, i| ctx.dp(&i),
        &HIGHEST_DP_PICK,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX5-013",
    name: "スーツェーモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed "Red·Purple Lv.5 cost 4" = §4-24 OR → two single-colour lines.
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
        // [Special Digivolution Condition] Lv.5 w/[Deva] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["デーヴァ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_BIRD,
        crate::TypeTrait::FOUR_SOVEREIGNS,
    ],
    also_named: &["スーツェーモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand}[Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Delete 1 of your opponent's highest DP Digimon.",
                "【消滅時】最もDPの高い相手のデジモン1体を消滅させる。",
                "【消滅時】消滅對方1隻DP值最高的數碼寶貝。《數據溢位《-4》》（若從戰鬥區或卡片下面被送到其他的區域時，記憶體-4）",
                "【消灭时】消灭对方1只DP最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][When Attacking][Once Per Turn]",
                "【進化時】【アタック時】［ターンに1回］",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving][When Attacking][Once Per Turn] By deleting 1 Digimon with the [Deva] trait or 6000 DP or less, this Digimon gains ＜Security A. +1＞ for the turn.",
                "【進化時】【アタック時】［ターンに1回］DP6000以下のデジモン1体か特徴に「デーヴァ」を持つデジモン1体を消滅させることで、ターン終了まで、このデジモンは≪Sアタック+1≫を得る。",
                "【進化時】【攻擊時】［每回合1次］消滅1隻DP值6000以下的數碼寶貝或1隻擁有「十二神將」特徵的數碼寶貝，在回合結束前，此數碼寶貝獲得《S攻擊+1》。",
                "【进化时】【攻击时】[每回合1次]可消灭1只DP不高于6000的数码宝贝或1只拥有“十二神将”特征的数码宝贝，直到回合结束为止，此数码宝贝获得《安防攻击+1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &COST_DELETE_THEN_SEC_ATTACK_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_delete_highest_dp(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A vanilla [Deva] Ultimate — a valid box2 delete target regardless of DP.
    static DEVA: CardDef = CardDef {
        number: "T-DEVA",
        name: "Devamon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000), // >6000 → only eligible via the [Deva] trait
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
        ..CardDef::EMPTY
    };
    // A small non-Deva Digimon (≤6000 DP) — eligible via the DP clause.
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A big non-Deva Digimon (>6000 DP) — NOT eligible for box2.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE_LOW: CardDef = CardDef {
        number: "T-FLOW",
        name: "FoeLow",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // box2 [When Attacking]: delete a small (≤6000) opponent Digimon → self gains ＜Sec A. +1＞.
    // Revert-proof: without the GrantKeyword op, has_keyword(SecurityAttack(1)) would be false.
    #[test]
    fn attacking_deletes_and_gains_security_attack() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-013"], false)); // Zhuqiaomon (attacker)
        g.players[1].security = vec![SecCard::down("T-BIG".into())];
        g.players[1].battle.push(inst(10, &["T-SMALL"], false)); // ≤6000 → deletable cost target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10),
                        "the ≤6000 opponent is an eligible cost target"
                    );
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the small Digimon was deleted"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "Zhuqiaomon gained ＜Security A. +1＞ for the turn"
        );
    }

    // box2 candidate set is BOTH sides + trait-OR-DP: a [Deva] with >6000 DP qualifies via the trait,
    // a >6000 non-Deva does not.
    #[test]
    fn cost_candidates_are_deva_or_le6000_either_side() {
        let reg = Registry::new(vec![&CARD, &DEVA, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-013"], false));
        g.players[0].battle.push(inst(2, &["T-DEVA"], false)); // your OWN [Deva] (Q3550 eligible)
        g.players[1].security = vec![SecCard::down("T-BIG".into())];
        g.players[1].battle.push(inst(10, &["T-BIG"], false)); // >6000, non-Deva → NOT eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&2), "your own [Deva] is eligible (Q3550)");
                    assert!(!options.contains(&10), "the >6000 non-Deva is NOT eligible");
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 2),
            "own [Deva] deleted as the cost"
        );
    }

    // effect[0] {Hand}[Counter] ＜Blast Digivolve＞: during the opponent's attack, Zhuqiaomon ACE
    // digivolves out of hand onto the Lv.5 [Deva] source for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &DEVA, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3; // memory on the turn player's side (§6-1-4)
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-DEVA"], false)); // the Lv.5 [Deva] blast source
        g.players[0].hand = vec!["EX5-013".into()];
        g.players[0].security = vec![SecCard::down("T-BIG".into())]; // 1 check → 1 window
        g.players[1].battle.push(inst(20, &["T-BIG"], false)); // the attacker
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            // Only the counter window is raised: nothing on this board has [Deva] or ≤6000 DP once
            // Zhuqiaomon has replaced the source, so its [When Digivolving] cost gate never opens.
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX5-013"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // [On Deletion]: deleting Zhuqiaomon deletes 1 of the opponent's HIGHEST DP Digimon (11000 > 4000).
    #[test]
    fn on_deletion_deletes_highest_dp_opponent() {
        let reg = Registry::new(vec![&CARD, &DELETER, &FOE_LOW, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-013"], false));
        g.players[0].battle.push(inst(9, &["T-DEL"], false));
        g.players[1].battle.push(inst(10, &["T-FLOW"], false)); // 4000
        g.players[1].battle.push(inst(11, &["T-BIG"], false)); // 11000 (highest)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "highest-DP (11000) opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lower-DP (4000) opponent stays"
        );
    }
}
