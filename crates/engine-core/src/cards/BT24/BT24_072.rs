//! BT24-072 SkullGreymon（スカルグレイモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Undead]/[Titan]/[TS].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Demon]/[TS] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] By trashing 1 card in your hand, until your opponent's turn
//!     ends, 1 of your Digimon with the [Demon], [Shaman] or [Titan] trait gains ＜Blocker＞ and
//!     ＜Retaliation＞.
//! [Inherited] [Your Turn] While this Digimon is [Titamon] or has the [Titan] trait, it gains
//!   ＜Security A. +1＞.
//! [Security] (none)
//! Q&A: none published for this card.

use crate::card_query::catalog::bt24_072 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_072::COST_GATE;
use crate::decision::prompt::catalog::bt24_072::COST_PICK;
use crate::decision::prompt::catalog::bt24_072::GRANT_PICK;
use crate::decision::prompt::catalog::bt24_072::PLAY_GATE;

/// "[Demon], [Shaman] or [Titan] trait" — the keyword-grant recipient predicate.
fn demon_shaman_titan(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt24_072::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt24_072::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt24_072::TRAIT_EXACT_3.matches(&d)
}

/// "level 4 or lower [Demon] or [Titan] trait Digimon card" — the trash play candidate.
fn demon_titan_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::bt24_072::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt24_072::TRAIT_EXACT_3.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: by trashing 1 hand card → grant ＜Blocker＞＜Retaliation＞
/// until the opponent's turn ends.
fn grant_recipients(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| demon_shaman_titan(&d))
        })
        .collect()
}

const ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let dur = until_their_turn_end(ctx);

            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let recipients = grant_recipients(ctx);
            if recipients.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(recipients, 1, 1, &GRANT_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![target.clone()],
                    keyword: Kw::Blocker,
                    duration: dur.clone(),
                },
                Op::GrantKeyword {
                    targets: vec![target],
                    keyword: Kw::Retaliation,
                    duration: dur,
                },
            ]))
        }),
    }),
};

/// `[On Deletion]`: gated free play of a Lv.≤4 [Demon]/[Titan] Digimon from the trash.
fn on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], demon_titan_le4, &PLAY_GATE)
}

/// Inherited `[Your Turn]`: while this Digimon is [Titamon] or has [Titan], ＜Security A. +1＞.
fn inherited_titan_sec_attack_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        d.matches_name(&query::PRINTED_1)
            || crate::card_query::catalog::bt24_072::TRAIT_EXACT_3.matches(&d)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT24-072",
    name: "スカルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["鬼人型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::UNDEAD,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing 1 card in your hand, until your opponent's turn ends, 1 of your Digimon with the [Demon], [Shaman] or [Titan] trait gains ＜Blocker＞ and ＜Retaliation＞.",
                "【登場時】【進化時】自分の手札1枚を破棄することで、相手のターン終了まで、特徴に「鬼人型」/「神人型」/「タイタン族」を持つ自分のデジモン1体は≪ブロッカー≫と≪道連れ≫を得る。",
                "【登場時】【進化時】廢除我方手牌1張，在對方回合結束前，我方1隻擁有「鬼人型」/「神人型」/「泰坦族」特徵的數碼寶貝獲得《格擋》和《同行》。",
                "【登场时】【进化时】可丢弃我方的1张手牌，直到对方的回合结束为止，我方1只拥有“鬼人型”/“神人型”/“泰坦族”特征的数码宝贝获得《阻挡者》和《同归于尽》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower [Demon] or [Titan] trait Digimon card from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「鬼人型」/「タイタン族」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「鬼人型」/「泰坦族」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“鬼人型”/“泰坦族”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_titan_sec_attack_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Demon] trait Digimon — a grant recipient AND a trash-play candidate.
    static DEMON4: CardDef = CardDef {
        number: "T-DEM4",
        name: "Demon4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DEMON],
        ..CardDef::EMPTY
    };
    // Lv.5 [Demon] — a recipient but NOT a Lv.≤4 play candidate.
    static DEMON5: CardDef = CardDef {
        number: "T-DEM5",
        name: "Demon5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::DEMON],
        ..CardDef::EMPTY
    };
    // Named exactly "Titamon" (no [Titan] trait) — the inherited name-half gate.
    static TITAMON: CardDef = CardDef {
        number: "T-TITA",
        name: "タイタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // Purple Lv.4 digivolve target for the printed line (cost 3).
    static HOST4: CardDef = CardDef {
        number: "T-HOST4",
        name: "Host4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Neither the name nor the trait — the inherited gate must stay closed.
    static PLAIN6: CardDef = CardDef {
        number: "T-PLN6",
        name: "Plain6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines() {
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "printed purple + two special trait lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(4) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors.is_empty() && r.traits == ["鬼人型"] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors.is_empty() && r.traits == ["TS"] && r.cost == 3)
        );
    }

    // [On Play] cost paid: the hand card is trashed and the [Demon] Digimon gains
    // ＜Blocker＞ + ＜Retaliation＞ that survive into the opponent's turn.
    #[test]
    fn on_play_cost_grants_blocker_and_retaliation() {
        let reg = Registry::new(vec![&CARD, &DEMON4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-DEM4"]));
        g.players[0].hand = vec!["BT24-072".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // The recipient pick: the [Demon] Digimon (iid 1) or SkullGreymon itself ([Titan]).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].trash.len(), 1, "the hand cost was paid");
        assert!(crate::has_keyword(c, &reg, 1, Property::Blocker));
        assert!(crate::has_keyword(c, &reg, 1, Property::Retaliation));
    }

    // Declining the "by" gate: nothing happens (§15-7 both-or-neither).
    #[test]
    fn on_play_decline_no_cost_no_grant() {
        let reg = Registry::new(vec![&CARD, &DEMON4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-DEM4"]));
        g.players[0].hand = vec!["BT24-072".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(c.players[0].trash.is_empty(), "no cost paid");
        assert!(!crate::has_keyword(c, &reg, 1, Property::Blocker));
    }

    // [On Deletion]: plays a Lv.≤4 [Demon]/[Titan] Digimon from the trash for free
    // (the Lv.5 [Demon] is never offered).
    #[test]
    fn on_deletion_plays_le4_demon_or_titan_from_trash() {
        // Drive the deletion through a battle: p1 attacker with more DP.
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DEMON4, &DEMON5, &FILLER, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their attacker battles into SkullGreymon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5; // p0-signed: on p1's side, so p1's turn is live
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-072"]));
        g.players[0].trash = vec!["T-DEM5".into(), "T-DEM4".into()];
        g.players[1].battle.push(inst(10, &["T-BIG"]));
        g.players[0].battle[0].suspended = true; // attackable (§11-2-7-1)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-DEM4".to_string()],
                        "only the Lv.≤4 [Demon]"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DEM4")),
            "the Lv.4 [Demon] was played from the trash"
        );
    }

    // Inherited [Your Turn]: ＜Security A. +1＞ only while the top is [Titamon]-named (or [Titan])
    // AND it is the owner's turn.
    #[test]
    fn inherited_sec_attack_gates_on_name_and_turn() {
        let reg = Registry::new(vec![&CARD, &TITAMON, &PLAIN6]);
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-072", "T-TITA"]));
        g.players[0].battle.push(inst(2, &["BT24-072", "T-PLN6"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "top named Titamon → +1"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "plain top → no grant"
        );
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "[Your Turn] only"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into SkullGreymon pays the hand cost and grants ＜Blocker＞+＜Retaliation＞.
    #[test]
    fn when_digivolving_cost_grants_blocker_and_retaliation() {
        let reg = Registry::new(vec![&CARD, &HOST4, &DEMON4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-HOST4"]));
        g.players[0].battle.push(inst(2, &["T-DEM4"]));
        g.players[0].hand = vec!["BT24-072".into(), "T-FILL".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(crate::has_keyword(c, &reg, 2, Property::Blocker));
        assert!(crate::has_keyword(c, &reg, 2, Property::Retaliation));
    }
}
