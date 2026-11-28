//! BT14-076 SkullGreymon（スカルグレイモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Undead].
//!   digivolve Purple 3 from Lv.4 · [Special Digivolution Condition] Lv.4 w/[Greymon] in name: Cost 3.
//! [Effect] [When Digivolving] By trashing 1 card in your hand, delete 1 of your Digimon with the
//!   lowest level and 1 of your opponent's Digimon with the lowest level.
//!   [On Deletion] You may play 1 [Agumon] from your trash without paying the cost. If you have a
//!   Tamer with [Tai Kamiya] in its name, that Digimon gains ＜Rush＞ for the turn.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2446 — with only THIS Digimon, the [When Digivolving] deletes itself (it is the lowest-level
//!   "your Digimon"); the "By trashing" cost is optional, so you can decline. Q2447 — you may pay the
//!   cost even when the opponent has no Digimon (the opponent-delete just does nothing).
//!
//! - effect[0] `[When Digivolving]`: §15-7 cost = trash 1 hand. Then delete 1 lowest-level OWN Digimon
//!   (ties → labeled pick) AND 1 lowest-level OPPONENT Digimon (ties → labeled pick). Each side resolves
//!   independently (an empty side just deletes nothing).
//!
//! - effect[1] `[On Deletion]`: optional play of 1 [Agumon] from trash (gated yes/no). If a
//!   [Tai Kamiya] Tamer is in play after that play completes, the actual played Digimon gains
//!   ＜Rush＞ for the turn. A failed play grants nothing.

use crate::card_query::catalog::bt14_076 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_076::COST_GATE;
use crate::decision::prompt::catalog::bt14_076::COST_TRASH;
use crate::decision::prompt::catalog::bt14_076::DELETE_OPP;
use crate::decision::prompt::catalog::bt14_076::DELETE_OWN;
use crate::decision::prompt::catalog::bt14_076::PLAY_AGUMON;
use crate::decision::prompt::catalog::bt14_076::PLAY_PICK;

/// "[Agumon]" — by name (alias-aware).
fn is_agumon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_AGUMON.matches(&d)
}

/// The lowest-level Digimon iids on a side (the tied set, for the player to pick among).
fn lowest_level_iids(ctx: &Ctx, opponent: bool) -> Vec<Iid> {
    let pool = if opponent {
        ctx.all_digimons(Filter::opponent_digimon())
    } else {
        ctx.all_digimons(Filter::your_digimon())
    };
    let min = CardNumber::lowest(pool.iter().map(|iid| {
        top_card_def(ctx.game, ctx.registry, iid)
            .map_or(CardNumber::ABSENT, |d| d.effective_level())
    }));

    if !min.exists() {
        return Vec::new();
    };
    pool.into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .map_or(CardNumber::ABSENT, |d| d.effective_level())
                == min
        })
        .collect()
}

const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let hand_empty = ctx.game.own_hand().is_empty();
        if hand_empty {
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
            prompt: &COST_TRASH,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let own = lowest_level_iids(ctx, false);
            let selected = ctx.pick_from_iids_prompt(own, 1, 1, &DELETE_OWN)?;
            if selected.is_empty() {
                return delete_opponent(ctx);
            }
            Ok(Outcome::then_sequence(
                selected.into_iter().map(|iid| Op::Delete { iid }).collect(),
                |ctx, _| delete_opponent(ctx),
            ))
        }),
    }),
};

fn delete_opponent(ctx: &Ctx) -> RunResult {
    let targets = lowest_level_iids(ctx, true);
    let selected = ctx.pick_from_iids_prompt(targets, 1, 1, &DELETE_OPP)?;
    Ok(ops_or_nothing(
        selected.into_iter().map(|iid| Op::Delete { iid }).collect(),
    ))
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Candidate [Agumon]s in the trash.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_agumon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_AGUMON, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.into_iter().nth(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: p,
                zone: Zone::Trash,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }],
            move |ctx, applied| {
                let played = applied.played();
                if played.is_empty()
                    || !controls_field_card(ctx.game, ctx.registry, p, |d| {
                        d.is_tamer() && d.matches_name(&query::NAME_CONTAINS_2)
                    })
                {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                    targets: played,
                    keyword: Kw::Rush,
                    duration: Duration::ThisTurn,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-076",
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
        // [Special Digivolution Condition] Lv.4 w/[Greymon] in name: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By trashing 1 card in your hand, delete 1 of your Digimon with the lowest level and 1 of your opponent's Digimon with the lowest level.",
                "【進化時】自分の手札を1枚破棄することで、最もLv.の低い自分のデジモン1体と最もLv.の低い相手のデジモン1体を消滅させる。",
                "【進化時】廢除我方手牌1張，並消滅我方1隻Lv.最低的數碼寶貝和對方1隻Lv.最低的數碼寶貝。",
                "【进化时】可丢弃我方的1张手牌，并消灭我方1只Lv.最低的数码宝贝和对方1只Lv.最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Agumon] from your trash without paying the cost. If you have a Tamer with [Tai Kamiya] in its name, that Digimon gains ＜Rush＞ for the turn.",
                "【消滅時】自分のトラッシュから、「アグモン」1枚をコストを支払わずに登場できる。名称に「八神太一」を含む自分のテイマーがいるなら、ターン終了まで、そのデジモンは≪速攻≫を得る。",
                "【消滅時】從我方廢卡區中，1張「亞古獸」不需耗費消耗值即可登場。若場上存在我方名稱包含「八神太一」的馴獸師，在回合結束前，該數碼寶貝獲得《速攻》。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张“亚古兽”。若我方场上存在名称中包含“八神太一”的驯兽师，则直到回合结束为止，该数码宝贝获得《速攻》效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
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

    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LOW_OWN: CardDef = CardDef {
        number: "T-LOWO",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LOW_OPP: CardDef = CardDef {
        number: "T-LOWP",
        name: "Lowoppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HIGH_OPP: CardDef = CardDef {
        number: "T-HIGHP",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: trash 1 hand → delete the lowest-level Digimon on each side.
    #[test]
    fn digivolving_deletes_lowest_each_side() {
        let reg = Registry::new(vec![
            &CARD, &GREYMON, &LOW_OWN, &LOW_OPP, &HIGH_OPP, &FILLER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GREY"])); // the Greymon source (Lv.4 w/[Greymon])
        g.players[0].battle.push(inst(2, &["T-LOWO"])); // own lowest (Lv.3)
        g.players[0].hand = vec!["BT14-076".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-LOWP"])); // opp lowest (Lv.3)
        g.players[1].battle.push(inst(11, &["T-HIGHP"])); // opp Lv.6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Purple") && labels[1].en.contains("Greymon"))
        );
        r = e.answer_choice(Answer::Number(0)); // Choose the printed colour condition.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let i = options.iter().position(|c| c == "T-FILL").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&10) {
                        assert!(
                            !e.game().players[0].battle.iter().any(|i| i.iid == 2),
                            "own deletion completes before the opponent's target is selected"
                        );
                    }
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "own lowest (Lv.3) deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp lowest (Lv.3) deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp Lv.6 survives"
        );
    }

    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static KILLER: CardDef = CardDef {
        number: "T-KILL76",
        name: "Killmon76",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    // [On Deletion]: opt in, play [Agumon] from trash without paying its cost.
    #[test]
    fn on_deletion_plays_agumon_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — they attack
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-076"]));
        g.players[0].battle[0].suspended = true;
        g.players[0].trash = vec!["T-AGU".into()];
        g.players[1].battle.push(inst(20, &["T-KILL76"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-AGU"),
            "Agumon left the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AGU")),
            "Agumon was played to the battle area"
        );
    }
}
